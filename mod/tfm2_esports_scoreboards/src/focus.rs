//! Bloco do canto esquerdo na visão ampla: o jogador em foco e o logo do evento.
//!
//! A API não diz quem a câmera do jogo segue. O foco vem do que o usuário escolhe: clique no
//! botão do jogador ou a tecla dele (F1 a F10). Na câmera automática é uma estimativa: a rota com
//! mais ação naquele momento (abates e vida perdida).

use std::sync::Mutex;

use mod_api_stable::{LaneV1, SkillSlotV1, StableClient, StableSim, UiEventKindV1};

use crate::theme::{parse_gold, set, Theme};
use crate::series;
use crate::{lock, log_line, FACE_PX, GAME_SCALE, LANES, SIDES};

/// [lado, rota] escolhido pelo usuário; None = câmera automática.
static FOCUS: Mutex<Option<(usize, usize)>> = Mutex::new(None);

/// Dados de um campeão em um segundo da partida.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Snap {
    hp: usize,
    hp_max: usize,
    level: usize,
    gold: usize,
    kda: (usize, usize, usize),
    /// AD, AP, defesa, resistência mágica, velocidade, crítico.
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
        slot.gold = p.gold();
        slot.kda = (p.kills(), p.deaths(), p.assists());
        if let Some(c) = p.champion() {
            let s = c.stat();
            (slot.hp, slot.hp_max) = c.hp();
            slot.stats = [s.attack, s.magic_power, s.defence, s.magic_resistance, s.move_speed, s.crit_chance];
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

/// Ouro de cada time na tela. O topo arredonda para centenas; a simulação tem o valor exato, usado
/// só quando bate com o topo (não está documentado se `gold` desconta o que foi gasto).
pub fn team_gold(ctx: &StableClient<'_>) -> Option<[f32; 2]> {
    let second = screen_second(ctx);
    let mut out = [0.0; 2];
    for (s, side) in SIDES.iter().enumerate() {
        let shown = parse_gold(&ctx.ui_text(&format!("ingame.header.{side}_stat.gold.value"))?)?;
        let exact = lock(&SNAPS).get(second).map(|n| n[s].iter().map(|p| p.gold).sum::<usize>() as f32);
        out[s] = exact.filter(|e| (e - shown).abs() <= 250.0).unwrap_or(shown);
    }
    Some(out)
}

#[derive(Default)]
pub struct Block {
    placed: bool,
    shown: Option<bool>,
    /// (lado, rota, segundo) escritos por último.
    written: Option<(usize, usize, usize)>,
    face: Option<String>,
    bar_w: f32,
}

const ROOT: &str = "ingame.sb_focus";
/// Altura do bloco: passa do topo das câmeras para o quadro do evento ter a proporção das transmissões.
const BLOCK_H: f32 = 257.0;
/// Onde começa o quadro do evento e a proporção da imagem dele (make_logos.ps1).
const TILE_Y: f32 = 129.0;
const TILE_RATIO: f32 = 720.0 / 262.0;
const HP_W: f32 = 148.0;
const SKILL_PX: f32 = 30.0;
/// Campeões com ícones em `skill_icon` do jogo; os de outros mods ficam com uma letra.
const SKILL_ICONS: &str = include_str!("skill_icons.txt");
const SKILL_LETTERS: [&str; 3] = ["1", "2", "R"];
/// Imagem de cada item de `Snap::stats` no jogo.
const STAT_ICONS: [&str; 6] = ["ad_0", "ap_0", "armor_0", "magic resistance_0", "speed_0", ""];

pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    let label = |id: &str, x: f32, y: f32, w: f32, h: f32, size: u32, align: &str| {
        format!(
            r#"#{id}:label {{ @"asset/base/style/main#bold_label"; x: {x}px; y: {y}px; width: {w}px; height: {h}px; size: {size}; align_x: {align}; align_y: Center; text: ""; ignore_event: true; }} "#
        )
    };
    let mut body = String::new();
    for (i, icon) in STAT_ICONS.iter().enumerate() {
        let (x, y) = (232.0 + 62.0 * (i % 2) as f32, 34.0 + 20.0 * (i / 2) as f32);
        // O jogo não tem ícone de crítico.
        body += &if icon.is_empty() {
            label("crit", x - 2.0, y, 20.0, 20.0, 10, "Left")
        } else {
            format!(r#"#i{i}:image {{ x: {x}px; y: {}px; width: 14px; height: 14px; source: "asset/base/ui/banpick/champion_stat_icon"; rect_tag: "{icon}"; ignore_event: true; }} "#, y + 3.0)
        };
        body += &label(&format!("s{i}"), x + 19.0, y, 42.0, 20.0, 14, "Left");
    }
    for i in 0..3 {
        body += &format!(
            r##"#k{i}:color {{ x: {}px; y: 95px; width: {SKILL_PX}px; height: {SKILL_PX}px; color: #1b1d26ff; ignore_event: true;
      #letter:label {{ @"asset/base/style/main#bold_label"; width: 100%; height: 100%; size: 15; align_x: Center; align_y: Center; color: #9a9a9aff; text: "{}"; ignore_event: true; }}
      #icon:image {{ width: 100%; height: 100%; visible: false; sample_linear: false; source: "asset/base/aseprite_resources/UI_aseprite/skill_icon"; rect_tag: "knight_0"; ignore_event: true; }}
      #shade:color {{ width: 100%; height: 0px; color: #000000b8; ignore_event: true; }}
      #cd:label {{ @"asset/base/style/main#bold_label"; width: 100%; height: 100%; size: 16; outline: 1; outline_color: #000000ff; align_x: Center; align_y: Center; text: ""; ignore_event: true; }}
    }} "##,
            8.0 + 34.0 * i as f32,
            SKILL_LETTERS[i]
        );
    }
    let source = format!(
        r##"sb_focus:empty {{ z: 50; visible: false; ignore_event: true; width: 360px; height: {BLOCK_H}px;
  #bg:color {{ width: 100%; height: 100%; color: #050506ff; ignore_event: true; }}
  #data:color {{ x: 0px; y: 30px; width: 100%; height: 98px; color: #0b0c10ff; ignore_event: true; }}
  #symbol:image {{ x: 8px; y: 4px; width: 44px; height: 22px; sample_linear: true; ignore_event: true; source: "asset/{mod_id}/aseprite_resources/ui/logos"; rect_tag: "worlds_s"; }}
  {event} {game}
  #face:color {{ x: 8px; y: 34px; width: 56px; height: 56px; color: #263cbfff; ignore_event: true;
    #icon:image {{ anchor_x: 0.5; pivot_x: 0.5; anchor_y: 0.5; pivot_y: 0.5; width: 56px; height: 56px; sample_linear: false; ignore_event: true; }}
    #level:label {{ @"asset/base/style/main#bold_label"; width: 53px; height: 55px; size: 15; outline: 2; outline_color: #000000ff; align_x: Right; align_y: Bottom; text: ""; ignore_event: true; }}
  }}
  #hp:color {{ x: 72px; y: 34px; width: {HP_W}px; height: 24px; color: #12301fff; ignore_event: true;
    #bar:color {{ width: 0px; height: 100%; color: #2fae57ff; ignore_event: true; }}
    #value:label {{ @"asset/base/style/main#bold_label"; width: 100%; height: 100%; size: 14; align_x: Center; align_y: Center; text: ""; ignore_event: true; }}
  }}
  {name} {kda} {body}
  #logo:image {{ anchor_x: 0.5; pivot_x: 0.5; y: {TILE_Y}px; sample_linear: true; ignore_event: true; source: "asset/{mod_id}/aseprite_resources/ui/logos"; rect_tag: "worlds"; }}
}}"##,
        event = label("event", 58.0, 2.0, 150.0, 26.0, 17, "Left"),
        game = label("game", 212.0, 2.0, 140.0, 26.0, 15, "Right"),
        name = label("name", 72.0, 61.0, HP_W, 28.0, 18, "Left"),
        kda = label("kda", 232.0, 95.0, 120.0, SKILL_PX, 17, "Left"),
    );
    log_line(&format!("bloco de foco: {}", ctx.ui_spawn_source("ingame", &source)));
    ctx.ui_set_text(&format!("{ROOT}.crit"), "CR");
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

pub fn apply_theme(ctx: &mut StableClient<'_>, t: &Theme, mod_id: &str) {
    set(ctx, &format!("{ROOT}.bg"), &format!("color: {};", t.head));
    set(ctx, &format!("{ROOT}.data"), &format!("color: {};", t.panel));
    for (node, tag) in [("logo", t.id.to_string()), ("symbol", format!("{}_s", t.id))] {
        let image = format!(r#"source: "asset/{mod_id}/aseprite_resources/ui/logos"; rect_tag: "{tag}";"#);
        set(ctx, &format!("{ROOT}.{node}"), &image);
    }
    for node in ["event", "game", "name", "kda", "hp.value"] {
        set(ctx, &format!("{ROOT}.{node}"), &t.font());
    }
    // O nome encosta no símbolo, que tem largura diferente em cada liga.
    let symbol = match t.id {
        "lck" => 44.0,
        "lpl" => 38.0,
        "worlds" | "msi" => 22.0,
        _ => 15.0,
    };
    set(ctx, &format!("{ROOT}.event"), &format!("x: {}px;", 8.0 + symbol + 6.0));
    ctx.ui_set_text(&format!("{ROOT}.event"), t.event);
}

/// Largura e altura do quadro do evento em um bloco com `w` de largura.
fn tile(w: f32) -> (f32, f32) {
    let h = (BLOCK_H - TILE_Y - 3.0).min((w - 16.0) / TILE_RATIO);
    (h * TILE_RATIO, h)
}

impl Block {
    /// Da borda da tela até a câmera azul (`x0` a `x1`), encostado na barra de baixo.
    pub fn place(&mut self, ctx: &mut StableClient<'_>, (x0, x1): (f32, f32), bottom: f32) {
        self.placed = true;
        let w = x1 - x0;
        set(ctx, ROOT, &format!("x: {x0}px; y: {}px; width: {w}px; height: {BLOCK_H}px;", bottom - BLOCK_H));
        let (lw, lh) = tile(w);
        set(ctx, &format!("{ROOT}.logo"), &format!("width: {lw}px; height: {lh}px;"));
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
            set(ctx, &format!("{data}.face"), &format!("color: {};", t.side[s]));
            self.face = None;
        }
        self.written = Some((s, l, second));
        let who = champ(s, l);
        if self.face != who {
            let known = who.as_deref().filter(|c| SKILL_ICONS.lines().any(|l| l == *c));
            for i in 0..3 {
                let icon = format!("{data}.k{i}.icon");
                if let Some(c) = known {
                    set(ctx, &icon, &format!(r#"source: "asset/base/aseprite_resources/UI_aseprite/skill_icon"; rect_tag: "{c}_{i}";"#));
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
        ctx.ui_set_text(&format!("{data}.name"), &name(s, l).unwrap_or_default());
        ctx.ui_set_text(&format!("{data}.face.level"), &snap.level.to_string());
        ctx.ui_set_text(&format!("{data}.kda"), &format!("{} / {} / {}", snap.kda.0, snap.kda.1, snap.kda.2));
        let game = series::game_number().map(|n| format!("GAME {n}")).unwrap_or_default();
        ctx.ui_set_text(&format!("{data}.game"), &game);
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
    fn skill_overlay_follows_the_cooldown() {
        let skill = |unlocked, left| Skill { unlocked, left, full: 600 }.overlay();
        assert_eq!(skill(false, 0), (1.0, "".into()));
        assert_eq!(skill(true, 0), (0.0, "".into()));
        assert_eq!(skill(true, 300), (0.5, "5".into()));
        assert_eq!(skill(true, 1), (0.05, "1".into()));
        assert_eq!(Skill { unlocked: true, left: 90, full: 0 }.overlay(), (1.0, "2".into()));
    }

    #[test]
    fn event_tile_fits_the_block() {
        // Largura com 6 e com 4 itens.
        for w in [360.0, 421.0] {
            let (tw, th) = tile(w);
            assert!(tw <= w && TILE_Y + th <= BLOCK_H && th > 120.0, "{tw}x{th}");
        }
    }

    #[test]
    fn reads_game_clock() {
        assert_eq!(clock_seconds("04:11"), Some(251));
        assert_eq!(clock_seconds(" 00:00 "), Some(0));
        assert_eq!(clock_seconds(""), None);
    }
}
