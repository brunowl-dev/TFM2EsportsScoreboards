//! Bloco do canto esquerdo na visão ampla: o jogador em foco e o logo do evento.
//!
//! A API não diz quem a câmera do jogo segue. O foco vem do que o usuário escolhe: clique no
//! botão do jogador ou a tecla dele (F1 a F10). Na câmera automática é uma estimativa: a rota com
//! mais ação naquele momento (abates e vida perdida).

use std::sync::Mutex;
use std::time::Instant;

use mod_api_stable::{LaneV1, SkillSlotV1, StableClient, StableSim, UiEventKindV1};

use crate::theme::{self, crisp, fit, font, logo, parse_gold, put, set, title_font, Theme};
use crate::lang::say;
use crate::{patch, lock, log_line, FACE_PX, GAME_SCALE, LANES, SIDES};

/// [lado, rota] escolhido pelo usuário; None = câmera automática.
static FOCUS: Mutex<Option<(usize, usize)>> = Mutex::new(None);

/// Dados de um campeão em um segundo da partida.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Snap {
    hp: usize,
    hp_max: usize,
    level: usize,
    kda: (usize, usize, usize),
    /// AD, AP, defesa, resistência mágica, velocidade de ataque (% da normal), velocidade.
    stats: [usize; 6],
    /// Habilidade 1, habilidade 2 e ultimate.
    skills: [Skill; 3],
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Skill {
    /// false = o campeão ainda não tem nível para ela.
    unlocked: bool,
    /// Recarga que falta e a completa, em tiques (60 por segundo).
    left: usize,
    full: usize,
}

impl Skill {
    /// Parte do ícone coberta pela sombra (0 a 1) e o número por cima dele.
    fn overlay(self) -> (f32, String) {
        match self {
            Skill { unlocked: false, .. } => (1.0, String::new()),
            Skill { left: 0, .. } => (0.0, String::new()),
            Skill { left, full, .. } => ((left as f32 / full.max(left) as f32).max(0.05), left.div_ceil(60).to_string()),
        }
    }
}

type Second = [[Snap; 5]; 2];
/// Um item por segundo de partida. A simulação roda à frente da tela, então a tela procura pelo
/// relógio do placar.
static SNAPS: Mutex<Vec<Second>> = Mutex::new(Vec::new());

pub fn reset() {
    lock(&SNAPS).clear();
}

/// Chamar uma vez por segundo de jogo.
pub fn record(sim: &StableSim<'_>) {
    let mut now = Second::default();
    for p in (0..sim.player_count()).filter_map(|i| sim.player_at(i)) {
        let Some(lane): Option<LaneV1> = p.lane() else { continue };
        let Some(slot) = now.get_mut(p.team()).and_then(|t| t.get_mut(lane as usize)) else { continue };
        slot.level = p.level();
        slot.kda = (p.kills(), p.deaths(), p.assists());
        if let Some(c) = p.champion() {
            let s = c.stat();
            (slot.hp, slot.hp_max) = c.hp();
            slot.stats = [s.attack, s.magic_power, s.defence, s.magic_resistance, c.attack_speed_mult(), s.move_speed];
            for (skill, id) in slot.skills.iter_mut().zip([SkillSlotV1::Skill, SkillSlotV1::Skill2, SkillSlotV1::Ult]) {
                if let Some(c) = c.cooldown(id) {
                    // Com cargas, a habilidade só está em recarga quando não sobra nenhuma.
                    let left = if c.charges > 0 { 0 } else { c.remaining.max(c.next_charge_ticks) };
                    *skill = Skill { unlocked: c.unlocked, left, full: c.cooltime };
                }
            }
        }
    }
    let second = sim.tick() / 60;
    let mut snaps = lock(&SNAPS);
    if snaps.len() <= second {
        snaps.resize(second + 1, now.clone());
    }
    snaps[second] = now;
}

/// "04:11" = 251.
pub fn clock_seconds(text: &str) -> Option<usize> {
    let (m, s) = text.trim().split_once(':')?;
    Some(m.parse::<usize>().ok()? * 60 + s.parse::<usize>().ok()?)
}

/// Segundos de jogo em que a estimativa não troca de rota, para as câmeras não piscarem.
const HOLD: usize = 5;
/// Perda de vida (fração do total) a partir da qual conta como ação.
const MIN_ACTION: f32 = 0.12;

/// [lado, rota] com mais ação perto do segundo `t`. Um abate vale mais que qualquer troca de dano.
fn action_at(snaps: &[Second], t: usize) -> Option<(usize, usize)> {
    let mut score = [[0f32; 5]; 2];
    for pair in snaps.get(t.saturating_sub(2)..snaps.len().min(t + 3))?.windows(2) {
        for s in 0..2 {
            for l in 0..5 {
                let (a, b) = (&pair[0][s][l], &pair[1][s][l]);
                score[s][l] += a.hp.saturating_sub(b.hp) as f32 / a.hp_max.max(1) as f32;
                score[s][l] += 2.0 * b.kda.0.saturating_sub(a.kda.0) as f32;
            }
        }
    }
    let lane = (0..5).max_by(|&a, &b| (score[0][a] + score[1][a]).total_cmp(&(score[0][b] + score[1][b])))?;
    (score[0][lane] + score[1][lane] >= MIN_ACTION).then(|| (usize::from(score[1][lane] > score[0][lane]), lane))
}

/// Estimativa em uso e o segundo em que começou.
#[derive(Default)]
pub struct Auto(Option<((usize, usize), usize)>);

impl Auto {
    fn step(&mut self, snaps: &[Second], t: usize) -> Option<(usize, usize)> {
        if let Some((target, since)) = self.0 {
            // t < since = o usuário voltou no tempo.
            if t >= since && t < since + HOLD {
                return Some(target);
            }
        }
        self.0 = action_at(snaps, t).map(|target| (target, t));
        self.0.map(|(target, _)| target)
    }

    /// [lado, rota] em foco: a escolha do usuário ou a estimativa. None = nada acontecendo.
    pub fn target(&mut self, ctx: &StableClient<'_>) -> Option<(usize, usize)> {
        let chosen = *lock(&FOCUS);
        chosen.or_else(|| self.step(&lock(&SNAPS), screen_second(ctx)))
    }
}

pub fn screen_second(ctx: &StableClient<'_>) -> usize {
    ctx.ui_text("ingame.header.game_time.value").and_then(|t| clock_seconds(&t)).unwrap_or(0)
}

/// Ouro total de um time, como o topo mostra (em centenas). O `gold` da simulação não serve: é a
/// carteira do jogador, que diminui quando ele compra um item.
pub fn team_gold(ctx: &StableClient<'_>, side: &str) -> Option<f32> {
    parse_gold(&ctx.ui_text(&format!("ingame.header.{side}_stat.gold.value"))?)
}

#[derive(Default)]
pub struct Block {
    placed: bool,
    shown: Option<bool>,
    /// (lado, rota, segundo) escritos por último.
    written: Option<(usize, usize, usize)>,
    face: Option<String>,
    bar_w: f32,
    /// Quando o logo do evento e os patrocinadores começaram a se revezar.
    since: Option<Instant>,
}

/// Segundos de cada logo embaixo da ficha, e quanto leva para um se apagar ou acender.
const TURN: f32 = 8.0;
const FADE: f32 = 0.3;

/// O logo na tela aos `t` segundos, com `n` patrocinadores: evento, um patrocinador, evento, outro... None = o do evento.
/// O segundo valor é quanto está aceso.
fn turn(t: f32, n: usize) -> (Option<usize>, f32) {
    if n == 0 {
        return (None, 1.0);
    }
    let (i, at) = ((t / TURN) as usize, t % TURN);
    let lit = ((at / FADE).min((TURN - at) / FADE)).clamp(0.0, 1.0);
    ((i % 2 == 1).then_some(i / 2 % n), if t < FADE { 1.0 } else { lit })
}

const ROOT: &str = "ingame.sb_focus";
/// Tamanho do bloco: 175x128 pixels de arte, com 2 da tela por pixel. A largura é a que sobra ao
/// lado das câmeras nos três layouts do jogo.
pub const BLOCK_W: f32 = 350.0;
const BLOCK_H: f32 = 256.0;
/// Faixa do patch, em cima do bloco.
const PATCH_H: f32 = 28.0;
/// Onde termina a ficha do jogador e começa o logo.
const LOGO_Y: f32 = 128.0;
const HP_W: f32 = 264.0;
const SKILL_PX: f32 = 48.0;
/// Campeões com ícones no jogo e, depois de um tab, a folha de quem não está na `skill_icon`; os de outros mods ficam com uma letra.
const SKILL_ICONS: &str = include_str!("skill_icons.txt");

/// Folha dos ícones de um campeão.
fn icon_sheet(champion: &str) -> Option<&'static str> {
    let mut all = SKILL_ICONS.lines().map(|l| l.split_once('\t').unwrap_or((l, "skill_icon")));
    all.find(|(c, _)| *c == champion).map(|(_, sheet)| sheet)
}
const SKILL_LETTERS: [&str; 3] = ["1", "2", "R"];
/// Ícone nosso de cada item de `Snap::stats`.
const STAT_ICONS: [&str; 6] = ["ad", "ap", "armor", "mr", "as", "speed"];

/// Barra em pixel art: luz em cima, sombra embaixo e uma divisão a cada décimo.
fn bar(id: &str, y: f32, h: f32, colors: [&str; 4], text: u32, align: &str) -> String {
    let [back, light, main, dark] = colors;
    let ticks: String = (1..10)
        .map(|i| format!("#t{i}:color {{ x: {}px; width: 2px; height: {}px; color: #00000050; ignore_event: true; }} ", (HP_W / 10.0 * i as f32).round(), h / 2.0))
        .collect();
    format!(
        r##"#{id}:color {{ x: 76px; y: {y}px; width: {HP_W}px; height: {h}px; color: {back}; ignore_event: true;
    #bar:color {{ width: 0px; height: 100%; color: {main}; ignore_event: true;
      #light:color {{ width: 100%; height: 2px; color: {light}; ignore_event: true; }}
      #dark:color {{ y: {}px; width: 100%; height: 4px; color: {dark}; ignore_event: true; }} }}
    {ticks}
    #value:label {{ @"asset/base/style/main#bold_label"; {} x: 6px; width: {}px; height: {}px; outline: 1; outline_color: #000000ff; align_x: {align}; align_y: Center; text: ""; ignore_event: true; }}
  }} "##,
        h - 4.0,
        font(text),
        HP_W - 12.0,
        crisp(text, h),
    )
}

pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    let label = |id: &str, x: f32, y: f32, w: f32, h: f32, size: u32, align: &str, color: &str| {
        format!(
            r#"#{id}:label {{ @"asset/base/style/main#bold_label"; {} x: {x}px; y: {y}px; width: {w}px; height: {h}px; align_x: {align}; align_y: Center; color: {color}; text: ""; ignore_event: true; }} "#,
            font(size)
        )
    };
    let mut body = bar("hp", 34.0, 22.0, ["#1c2a22ff", "#8fe08aff", "#3fae55ff", "#2b7f45ff"], 20, "Center");
    body += &bar("ult", 58.0, 14.0, ["#1a2338ff", "#8fc4ffff", "#3f7fe0ff", "#2b58a8ff"], 10, "Left");
    for i in 0..3 {
        // Moldura de 2 px em volta do ícone, que tem 24x24 e aparece no dobro.
        body += &format!(
            r##"#k{i}:color {{ x: {}px; y: 76px; width: {SKILL_PX}px; height: {SKILL_PX}px; color: #0a0b11ff; ignore_event: true;
    #letter:label {{ @"asset/base/style/main#bold_label"; {} width: 100%; height: 49px; align_x: Center; align_y: Center; color: #8a8fa6ff; text: "{}"; ignore_event: true; }}
    #icon:image {{ width: 100%; height: 100%; visible: false; sample_linear: false; source: "asset/base/aseprite_resources/UI_aseprite/skill_icon"; rect_tag: "knight_0"; ignore_event: true; }}
    #shade:color {{ width: 100%; height: 0px; color: #06070bb8; ignore_event: true; }}
    #cd:label {{ @"asset/base/style/main#bold_label"; {} width: 100%; height: 49px; outline: 2; outline_color: #000000ff; align_x: Center; align_y: Center; text: ""; ignore_event: true; }}
    #e0:color {{ width: 100%; height: 2px; ignore_event: true; }}
    #e1:color {{ y: {e}px; width: 100%; height: 2px; ignore_event: true; }}
    #e2:color {{ width: 2px; height: 100%; ignore_event: true; }}
    #e3:color {{ x: {e}px; width: 2px; height: 100%; ignore_event: true; }}
  }} "##,
            10.0 + 52.0 * i as f32,
            font(24),
            SKILL_LETTERS[i],
            font(24),
            e = SKILL_PX - 2.0,
        );
    }
    for (i, icon) in STAT_ICONS.iter().enumerate() {
        let (x, y) = (166.0 + 60.0 * (i / 2) as f32, 77.0 + 24.0 * (i % 2) as f32);
        body += &format!(
            r#"#i{i}:image {{ x: {x}px; y: {}px; width: 16px; height: 16px; sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/icons"; rect_tag: "{icon}"; ignore_event: true; }} "#,
            y + 2.0
        );
        body += &label(&format!("s{i}"), x + 20.0, y, 40.0, 23.0, 20, "Left", "#e6e8f0ff");
    }
    let source = format!(
        r##"sb_focus:empty {{ z: 50; visible: false; ignore_event: true; width: {BLOCK_W}px; height: {BLOCK_H}px;
  #bg:color {{ width: 100%; height: 100%; color: #12131cff; ignore_event: true; }}
  #logo:image {{ y: {LOGO_Y}px; width: 100%; height: {}px; sample_linear: false; ignore_event: true; source: "asset/{mod_id}/aseprite_resources/ui/logos"; rect_tag: "worlds"; }}
  #face:color {{ x: 10px; y: 10px; width: 60px; height: 60px; color: #263cbfff; ignore_event: true;
    #in:color {{ x: 2px; y: 2px; width: 56px; height: 56px; color: #0a0b1180; ignore_event: true; }}
    #icon:image {{ anchor_x: 0.5; pivot_x: 0.5; anchor_y: 0.5; pivot_y: 0.5; width: 56px; height: 56px; sample_linear: false; ignore_event: true; }}
    #badge:color {{ x: 36px; y: 38px; width: 24px; height: 22px; color: #0a0b11ff; ignore_event: true; }}
    #level:label {{ @"asset/base/style/main#bold_label"; {} x: 36px; y: 38px; width: 24px; height: 23px; align_x: Center; align_y: Center; color: #ffd35aff; text: ""; ignore_event: true; }}
  }}
  {name} {kda} {body}
  #patch:color {{ y: -{PATCH_H}px; width: 100%; height: {PATCH_H}px; color: #12131cff; ignore_event: true;
    #line:color {{ width: 100%; height: 2px; ignore_event: true; }}
    #text:label {{ @"asset/base/style/main#bold_label"; y: 2px; width: 100%; height: {}px; align_x: Center; align_y: Center; color: #f2f3f8ff; text: "{}"; ignore_event: true; }}
  }}
  #f0:color {{ width: 100%; height: 2px; ignore_event: true; }}
  #f1:color {{ y: {}px; width: 100%; height: 2px; ignore_event: true; }}
  #team:color {{ y: 2px; width: 4px; height: {}px; ignore_event: true; }}
}}"##,
        BLOCK_H - LOGO_Y,
        font(20),
        crisp(20, PATCH_H - 2.0),
        patch::NONE,
        LOGO_Y,
        LOGO_Y - 2.0,
        name = label("name", 76.0, 6.0, 170.0, 27.0, 24, "Left", "#f2f3f8ff"),
        kda = label("kda", 240.0, 6.0, 100.0, 27.0, 20, "Right", "#ffd35aff"),
    );
    log_line(&format!("bloco de foco: {}", ctx.ui_spawn_source("ingame", &source)));
}

/// Escuta os botões de câmera. Chamar uma vez por partida: os botões são recriados com a tela.
pub fn listen(ctx: &mut StableClient<'_>) {
    *lock(&FOCUS) = None;
    for layout in ["wide_data", "center_data"] {
        for (l, lane) in LANES.iter().enumerate() {
            for (s, side) in SIDES.iter().enumerate() {
                let path = format!("ingame.{layout}.camera_buttons.{lane}.{side}_player");
                on_click(ctx, &path, Some((s, l)));
            }
        }
    }
    for auto in ["ingame.wide_data.auto", "ingame.option_buttons.auto"] {
        on_click(ctx, auto, None);
    }
}

fn on_click(ctx: &mut StableClient<'_>, path: &str, target: Option<(usize, usize)>) {
    let ok = ctx.ui_exists(path)
        && ctx.ui_register_path_events(path, move |ctx| {
            if ctx.ui_current_event().is_some_and(|e| e.kind == Some(UiEventKindV1::Click)) {
                log_line(&format!("clique: {target:?}"));
                *lock(&FOCUS) = target;
            }
        });
    if !ok {
        log_line(&format!("botao sem escuta: {path}"));
    }
}

/// Teclas de câmera. A tecla de cada jogador sai do texto do botão ("Lv.2 Kiin (F1)"), porque
/// F1 a F5 são sempre do time do usuário, que pode ser o vermelho.
pub fn read_keys(ctx: &mut StableClient<'_>) {
    for event in ctx.input_events() {
        if event.kind != Some(mod_api_stable::InputEventKindV1::KeyPressed) {
            continue;
        }
        if event.key == "R" {
            *lock(&FOCUS) = None;
        } else if event.key.len() > 1 && event.key.starts_with('F') {
            let mark = format!("({})", event.key);
            for (l, lane) in LANES.iter().enumerate() {
                for (s, side) in SIDES.iter().enumerate() {
                    let path = format!("ingame.wide_data.camera_buttons.{lane}.{side}_player.text");
                    if ctx.ui_text(&path).is_some_and(|t| t.contains(&mark)) {
                        *lock(&FOCUS) = Some((s, l));
                    }
                }
            }
        }
    }
}

pub fn apply_theme(ctx: &mut StableClient<'_>, t: &Theme) {
    for node in ["bg", "patch"] {
        set(ctx, &format!("{ROOT}.{node}"), &format!("color: {};", t.panel));
    }
    set(ctx, &format!("{ROOT}.patch.text"), &title_font(20));
    set(ctx, &format!("{ROOT}.logo"), &logo(t));
    let skill_edges = (0..3).flat_map(|k| (0..4).map(move |e| format!("k{k}.e{e}")));
    for node in ["f0", "f1", "patch.line"].map(String::from).into_iter().chain(skill_edges) {
        set(ctx, &format!("{ROOT}.{node}"), &format!("color: {};", t.line));
    }
    // A fonte do nome depende do tamanho dele: ver `update`.
    for (node, size) in [("hp.value", 20), ("ult.value", 10), ("kda", 20), ("face.level", 20)] {
        set(ctx, &format!("{ROOT}.{node}"), &font(size));
    }
    for i in 0..3 {
        set(ctx, &format!("{ROOT}.k{i}.letter"), &font(24));
        set(ctx, &format!("{ROOT}.k{i}.cd"), &font(24));
    }
    for i in 0..STAT_ICONS.len() {
        set(ctx, &format!("{ROOT}.s{i}"), &font(20));
    }
}

pub fn write_patch(ctx: &mut StableClient<'_>, text: &str) {
    ctx.ui_set_text(&format!("{ROOT}.patch.text"), &text.replace("PATCH", say("PATCH")));
}

/// Quanto subir algo que termina em `end` para não ficar atrás do bloco, que vai até `bottom`.
pub fn overlap(end: f32, bottom: f32) -> f32 {
    (end + 5.0 - (bottom - BLOCK_H - PATCH_H)).max(0.0).ceil()
}

/// Afasta o bloco `x` pixels do canto da tela.
pub fn slide(ctx: &mut StableClient<'_>, x: f32) {
    ctx.ui_set_properties(ROOT, &format!("x: {x}px;"));
}

impl Block {
    /// Do canto da tela até a câmera azul (`right`), encostado na barra de baixo.
    pub fn place(&mut self, ctx: &mut StableClient<'_>, right: f32, bottom: f32) {
        self.placed = true;
        set(ctx, ROOT, &format!("x: 0px; y: {}px; width: {right}px; height: {BLOCK_H}px;", bottom - BLOCK_H));
    }

    pub fn show(&mut self, ctx: &mut StableClient<'_>, visible: bool) {
        // A ficha que o jogo abre ao clicar em um campeão usa o mesmo canto: ela tem prioridade.
        let visible =
            visible && self.placed && !ctx.ui_visible("ingame.champion_tooltip").unwrap_or(false);
        if self.shown != Some(visible) {
            self.shown = Some(visible);
            ctx.ui_set_visible(ROOT, visible);
        }
    }

    /// A cada quadro: reveza o logo do evento e os patrocinadores da liga.
    pub fn rotate(&mut self, ctx: &mut StableClient<'_>, t: &Theme) {
        if self.shown != Some(true) {
            return;
        }
        let time = self.since.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
        let (sponsor, lit) = turn(time, theme::sponsor_count(t));
        let image = sponsor.map_or_else(|| logo(t), |n| theme::sponsor(t, n));
        put(ctx, &format!("{ROOT}.logo"), &format!("{image} color: #ffffff{:02x};", (lit * 255.0) as u8));
    }

    pub fn repaint(&mut self) {
        self.written = None;
    }

    /// `target`: [lado, rota] a mostrar.
    pub fn update(
        &mut self,
        ctx: &mut StableClient<'_>,
        t: &Theme,
        target: (usize, usize),
        name: impl Fn(usize, usize) -> Option<String>,
        champ: impl Fn(usize, usize) -> Option<String>,
    ) {
        if self.shown != Some(true) {
            return;
        }
        let (s, l) = target;
        let data = ROOT;
        let second = screen_second(ctx);
        let snap = {
            let snaps = lock(&SNAPS);
            snaps.get(second.min(snaps.len().saturating_sub(1))).map(|n| n[s][l].clone())
        };
        let Some(snap) = snap else { return };

        // Vida: a barra do botão de câmera é ao vivo; os dados da simulação, um por segundo.
        let button = format!("ingame.wide_data.camera_buttons.{}.{}_player.hp_bg", LANES[l], SIDES[s]);
        let live = match (ctx.ui_node_rect(&button), ctx.ui_node_rect(&format!("{button}.hp_bar"))) {
            (Some(bg), Some(bar)) if bg.2 > 0.0 => (bar.2 / bg.2).clamp(0.0, 1.0),
            _ => snap.hp as f32 / snap.hp_max.max(1) as f32,
        };
        let bar_w = (live * HP_W).round();
        let changed = self.written != Some((s, l, second));
        if changed || bar_w != self.bar_w {
            self.bar_w = bar_w;
            set(ctx, &format!("{data}.hp.bar"), &format!("width: {bar_w}px;"));
            let hp = (live * snap.hp_max as f32).round();
            ctx.ui_set_text(&format!("{data}.hp.value"), &format!("{hp} / {}", snap.hp_max));
        }
        if !changed {
            return;
        }
        if self.written.map(|w| (w.0, w.1)) != Some((s, l)) {
            log_line(&format!("foco: {} {} {snap:?}", SIDES[s], LANES[l]));
            for node in ["face", "team"] {
                set(ctx, &format!("{data}.{node}"), &format!("color: {};", t.side[s]));
            }
            self.face = None;
        }
        self.written = Some((s, l, second));
        let who = champ(s, l);
        if self.face != who {
            let known = who.as_deref().and_then(|c| Some((c, icon_sheet(c)?)));
            for i in 0..3 {
                let icon = format!("{data}.k{i}.icon");
                if let Some((c, sheet)) = known {
                    set(ctx, &icon, &format!(r#"source: "asset/base/aseprite_resources/UI_aseprite/{sheet}"; rect_tag: "{c}_{i}";"#));
                }
                ctx.ui_set_visible(&icon, known.is_some());
                ctx.ui_set_visible(&format!("{data}.k{i}.letter"), known.is_none());
            }
            if let Some(c) = &who {
                let icon = format!("{data}.face.icon");
                let crop = FACE_PX * GAME_SCALE;
                if ctx.ui_set_champion_icon(&icon, c, crop, crop, GAME_SCALE) {
                    set(ctx, &icon, "width: 56px; height: 56px;");
                }
            }
            self.face = who;
        }
        let (size, who) = fit(&name(s, l).unwrap_or_default(), 160.0, 24);
        set(ctx, &format!("{data}.name"), &format!("height: {}px; {}", crisp(size, 26.0), font(size)));
        ctx.ui_set_text(&format!("{data}.name"), &who);
        ctx.ui_set_text(&format!("{data}.face.level"), &snap.level.to_string());
        ctx.ui_set_text(&format!("{data}.kda"), &format!("{}/{}/{}", snap.kda.0, snap.kda.1, snap.kda.2));
        // O TFM2 não tem mana: a barra azul é a carga da ultimate.
        let (wait, text) = snap.skills[2].overlay();
        let text = match snap.skills[2] {
            Skill { unlocked: false, .. } => say("ULT LV.5").to_string(),
            Skill { left: 0, .. } => say("ULT READY").to_string(),
            _ => format!("{} {text}s", say("ULT")),
        };
        set(ctx, &format!("{data}.ult.bar"), &format!("width: {}px;", ((1.0 - wait) * HP_W).round()));
        ctx.ui_set_text(&format!("{data}.ult.value"), &text);
        for (i, skill) in snap.skills.iter().enumerate() {
            let (shade, text) = skill.overlay();
            set(ctx, &format!("{data}.k{i}.shade"), &format!("height: {}px;", (shade * SKILL_PX).round()));
            ctx.ui_set_text(&format!("{data}.k{i}.cd"), &text);
        }
        for (i, value) in snap.stats.iter().enumerate() {
            ctx.ui_set_text(&format!("{data}.s{i}"), &value.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_game_champion_has_its_icon_sheet() {
        assert_eq!((icon_sheet("harpooner"), icon_sheet("hammerer"), icon_sheet("de_outro_mod")), (Some("harpooner_skill_icon"), Some("skill_icon"), None));
    }

    #[test]
    fn auto_follows_the_action() {
        let mut calm = Second::default();
        calm.iter_mut().flatten().for_each(|p| (p.hp, p.hp_max) = (1000, 1000));
        let mut snaps = vec![calm; 30];
        assert_eq!(action_at(&snaps, 10), None);
        assert_eq!(action_at(&snaps, 500), None);
        // Troca de dano no mid aos 10 s; abate do vermelho no bottom aos 12 s.
        snaps[10..].iter_mut().for_each(|n| n[0][2].hp = 700);
        snaps[12..].iter_mut().for_each(|n| n[1][3].kda.0 = 1);
        assert_eq!(action_at(&snaps, 9), Some((0, 2)));
        assert_eq!(action_at(&snaps, 12), Some((1, 3)));
        let mut auto = Auto::default();
        assert_eq!(auto.step(&snaps, 8), Some((0, 2)));
        assert_eq!(auto.step(&snaps, 12), Some((0, 2)), "segura a rota");
        assert_eq!(auto.step(&snaps, 13), Some((1, 3)));
        assert_eq!(auto.step(&snaps, 25), None);
    }

    #[test]
    fn sponsors_take_turns_with_the_event() {
        let shown = |i: usize| turn(TURN * i as f32 + TURN / 2.0, 3);
        assert_eq!([0, 1, 2, 3, 4, 5, 6, 7].map(|i| shown(i).0), [None, Some(0), None, Some(1), None, Some(2), None, Some(0)]);
        assert!((0..8).all(|i| shown(i).1 == 1.0) && turn(TURN, 3).1 == 0.0);
        assert_eq!((turn(0.0, 3), turn(TURN * 1.5, 0)), ((None, 1.0), (None, 1.0)));
    }

    #[test]
    fn skill_overlay_follows_the_cooldown() {
        let skill = |unlocked, left| Skill { unlocked, left, full: 600 }.overlay();
        assert_eq!(skill(false, 0), (1.0, "".into()));
        assert_eq!(skill(true, 0), (0.0, "".into()));
        assert_eq!(skill(true, 300), (0.5, "5".into()));
        assert_eq!(skill(true, 1), (0.05, "1".into()));
        assert_eq!(Skill { unlocked: true, left: 90, full: 0 }.overlay(), (1.0, "2".into()));
    }

    #[test]
    fn buttons_make_room_for_the_patch() {
        // Fim da coluna de botões + 2 + a câmera automática.
        let end = 710.0 + 2.0 + crate::stack::AUTO_H;
        assert_eq!(overlap(end, 1024.0), 3.0, "os jogadores ficam no meio da tela");
        assert_eq!(overlap(end - 3.0, 1024.0), 0.0, "medir de novo não sobe outra vez");
    }

    #[test]
    fn reads_game_clock() {
        assert_eq!(clock_seconds("04:11"), Some(251));
        assert_eq!(clock_seconds(" 00:00 "), Some(0));
        assert_eq!(clock_seconds(""), None);
    }
}
