//! TFM2 Esports Scoreboards: placar da partida no estilo das transmissões de LoL.
//!
//! `theme` cuida dos visuais e do topo; `focus`, do bloco do jogador em foco; `stack`, dos botões e
//! janelas do jogo; aqui ficam as
//! câmeras dos jogadores, que trocam de rota sozinhas, e o ciclo da tela da partida.
//! O que acontece vai para %APPDATA%\TFM2EsportsScoreboards\mod.log.

mod buff;
mod focus;
mod intro;
mod lang;
mod logos;
mod notice;
mod opening;
mod parts;
mod patch;
mod powerplay;
mod series;
mod slain;
mod stack;
mod theme;
mod timer;
mod white;

use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use parts::Part;
use theme::{set, Theme, THEMES};

use mod_api_stable::{
    declare_stable_mod, RecordKindV1, SimOriginKindV1, StableClient, StableExtension, StableHost,
    StableMatchHook, StableMod, StableSim,
};

const MOD_ID: &str = "tfm2_esports_scoreboards";
const LANES: [&str; 5] = ["top", "jungle", "mid", "bottom", "support"];
const SIDES: [&str; 2] = ["blue", "red"];
/// Tempo de cada rota na câmera quando ninguém está em foco.
const CAM_TIME: Duration = Duration::from_secs(8);
/// Enquanto os nomes da partida não aparecem na tela, tenta de novo neste intervalo.
const RETRY: Duration = Duration::from_secs(2);
/// Nó nosso dentro do header, vazio, que existe com qualquer parte desligada: se sumiu, o jogo montou uma tela nova.
const MARKER: &str = "ingame.header.blue_bar.sb_mark";
/// Intervalo para reler o config.ini, os nomes e a vantagem de ouro.
const REFRESH: Duration = Duration::from_millis(500);
/// De quanto em quanto se olha se um monstro morreu.
const WATCH: Duration = Duration::from_millis(100);
const PANEL: &str = "ingame.wide_data.player_info";
const BOTTOM_BAR: &str = "ingame.wide_bottom";
/// A moldura do minimapa cobre o fim da barra de baixo. Ela não está no layout: medida no print.
const MAP_OVERLAP: f32 = 10.0;
/// Altura da faixa com o nome, por cima da foto.
const NAME_H: f32 = 34.0;
/// Lado do rosto do campeão no sprite do jogo, em pixels.
const FACE_PX: f32 = 14.0;
/// Escala em que o jogo guarda a posição do rosto: em outra, o recorte pega o corpo.
const GAME_SCALE: f32 = 2.0;
/// Meio ciclo da animação do campeão (sobe / desce um pixel do sprite).
const BOB_TIME: Duration = Duration::from_millis(450);

fn init(host: &StableHost) -> StableMod {
    // THEMES é lido aqui, e não na primeira partida: ver o comentário dele.
    let game = host.game_version();
    // O mesmo vale para as folhas brancas.
    let white = white::SHEETS.len();
    log_line(&format!(
        "==== init: {} visuais, mod {}, jogo {}.{}.{}, API {}, {white} logos brancos",
        THEMES.len(),
        env!("CARGO_PKG_VERSION"),
        game.major,
        game.minor,
        game.patch,
        host.abi_level()
    ));
    let mut decl = StableMod::new(MOD_ID);
    decl.set_extension(Client::default());
    decl.set_match_hook(ChampionWatcher);
    decl
}

declare_stable_mod!(init);

fn data_dir() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default().join("TFM2EsportsScoreboards")
}

fn log_line(msg: &str) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("mod.log")) {
        let _ = writeln!(f, "{msg}");
    }
}

/// Mods ativos, do `mods.json` do jogo, para o log. A API não informa quais são.
fn active_mods() -> Option<String> {
    let json = std::fs::read_to_string(std::env::current_exe().ok()?.parent()?.join("config/game/mods.json")).ok()?;
    enabled_mods(&json)
}

fn enabled_mods(json: &str) -> Option<String> {
    let list = json.split_once("\"enabled_mods\"")?.1.split_once('[')?.1.split_once(']')?.0;
    Some(list.split(',').map(|id| id.trim().trim_matches('"')).collect::<Vec<_>>().join(", "))
}

fn config() -> String {
    std::fs::read_to_string(data_dir().join("config.ini")).unwrap_or_default()
}

/// O que muda com a partida aberta: visual escolhido no exe, se a fonte é a 8-bit, se os textos vão no idioma da liga e se os lados são
/// sempre azul e vermelho e se os logos dos times são brancos.
fn read_config() -> (usize, bool, bool, bool, Option<String>) {
    let config = config();
    (theme::theme_index(&config), theme::wants_pixel(&config), lang::wants_local(&config), theme::wants_sides(&config), white::wanted(&config).then(white::chosen))
}

/// Só para teste: com este arquivo na pasta do log, o lado vermelho finge não ter fotos.
fn test_no_photo() -> bool {
    data_dir().join("teste_sem_foto.txt").exists()
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// ================================================================ campeões (só leitura)

type Champions = [[Option<String>; 5]; 2];
/// Campeão de cada [lado][rota] da partida na tela.
static CHAMPIONS: Mutex<Champions> = Mutex::new([const { [const { None }; 5] }; 2]);

struct ChampionWatcher;

/// Origens de simulação já vistas, um bit para cada (31 = o jogo não informa). Sem nenhuma linha `simulacao:` no log, o jogo não chamou o mod.
static ORIGINS: AtomicU32 = AtomicU32::new(0);

fn log_origin(sim: &StableSim<'_>) {
    let kind = sim.sim_origin().map(|o| o.kind);
    let bit = 1u32 << kind.unwrap_or(31).min(31);
    if ORIGINS.fetch_or(bit, Ordering::Relaxed) & bit == 0 {
        log_line(&format!("simulacao: origem={:?} codigo={kind:?}", kind.and_then(SimOriginKindV1::from_code)));
    }
}

fn is_screen_sim(sim: &StableSim<'_>) -> bool {
    sim.sim_origin().is_some_and(|o| is_on_screen(o.kind))
}

/// Replay conta: o jogo abre a mesma tela de partida para ele.
fn is_on_screen(kind: u32) -> bool {
    use SimOriginKindV1::{ClientMatchView, ClientReplay, ClientSpectate};
    matches!(SimOriginKindV1::from_code(kind), Some(ClientMatchView | ClientSpectate | ClientReplay))
}

impl StableMatchHook for ChampionWatcher {
    fn on_match_start(&self, sim: &mut StableSim<'_>) {
        log_origin(sim);
        if is_screen_sim(sim) {
            *lock(&CHAMPIONS) = Default::default();
            focus::reset();
            timer::reset();
            buff::reset();
        }
    }

    fn on_match_tick(&self, sim: &mut StableSim<'_>, _rng_seed: u64) {
        if sim.is_end() && is_screen_sim(sim) {
            series::finish(sim);
        }
        // Uma vez por segundo de jogo basta.
        if sim.tick() % 60 != 1 || !is_screen_sim(sim) {
            return;
        }
        focus::record(sim);
        timer::record(sim);
        buff::record(sim);
        series::record(sim);
        let mut champs = lock(&CHAMPIONS);
        if champs.iter().flatten().all(Option::is_some) {
            return;
        }
        for p in (0..sim.player_count()).filter_map(|i| sim.player_at(i)) {
            let (Some(lane), Some(champ)) = (p.lane(), p.champion()) else { continue };
            if let Some(slot) = champs.get_mut(p.team()).and_then(|t| t.get_mut(lane as usize)) {
                *slot = champ.name();
            }
        }
    }
}

// ================================================================ cliente

#[derive(Clone, Debug, PartialEq)]
struct Player {
    name: String,
    /// "custom:custom_athlete_face/0"; None = sem foto na database.
    photo: Option<String>,
}

type Players = [[Option<Player>; 5]; 2];

#[derive(Default)]
struct State {
    /// Jogadores da partida por [lado][rota]; None = ainda não identificados.
    players: Option<Players>,
    /// Sigla e nome de cada time, para o topo.
    tags: [Option<String>; 2],
    teams: [Option<String>; 2],
    /// Time do lado azul da tela.
    left_team: Option<usize>,
    series: Option<series::Series>,
    theme: usize,
    pixel: bool,
    local: bool,
    /// Azul e vermelho no lugar das cores dos times.
    sides: bool,
    /// Logos dos times todos brancos, com a tabela das imagens que o jogador escolheu.
    white: Option<String>,
    /// "PATCH 26.3". Vazio = ainda não lido.
    patch: String,
    refreshed: Option<Instant>,
    watched: Option<Instant>,
    /// Últimos textos escritos no topo (time de cada lado) e quantidade de sets.
    header_text: [String; 2],
    set_slots: [usize; 2],
    rows_painted: bool,
    rows_pixel: bool,
    item_slots: [[usize; 5]; 2],
    stack: stack::Stack,
    block: focus::Block,
    /// O visual com as cores dos times. None = azul e vermelho.
    dyed: Option<&'static Theme>,
    /// Cores que o jogador escolheu no seletor, por time.
    team_colors: String,
    power: powerplay::PowerPlay,
    timer: timer::Timer,
    perf: Perf,
    intro: intro::Intro,
    auto: focus::Auto,
    /// Lado do jogador em foco (a rota é `lane`).
    side: usize,
    /// Posição original do chat e se ele está na da visão ampla.
    chat_home: Option<Rect>,
    chat_wide: bool,
    /// Mensagens do chat que já não seguram o mouse.
    chat_lines: Vec<String>,
    /// Onde começa a coluna dos jogadores na visão ampla.
    column_top: Option<f32>,
    last_try: Option<Instant>,
    lane: usize,
    lane_since: Option<Instant>,
    cams_visible: Option<bool>,
    /// Painel e barra de baixo na última vez em que as câmeras foram posicionadas.
    measured: Option<(Rect, Rect)>,
    cams: Option<[Rect; 2]>,
    /// Câmeras mostrando o campeão (sem foto), que precisam de animação.
    champ_shown: [bool; 2],
    bob: bool,
    bob_since: Option<Instant>,
}

/// x, y, largura, altura.
type Rect = (f32, f32, f32, f32);

/// Câmeras coladas nos dois lados do painel, do topo dele até a barra de baixo. Medir o painel
/// (em vez de fixar valores) cobre mods que o alargam, como o de 6 itens, e o `ingame_c`.
/// None = o jogo ainda não calculou o layout ou não há espaço.
fn cam_rects(panel: Rect, bar: Rect) -> Option<[Rect; 2]> {
    let (px, py, pw, _) = panel;
    if pw <= 0.0 || bar.2 <= 0.0 {
        return None;
    }
    // Em pixels inteiros, para as letras ficarem nítidas também no `ingame_c`.
    let (left, right, top) = (px.round(), (px + pw).round(), py.round());
    let h = bar.1.round() - top;
    // Sem vãos: a azul tem a largura até o fim da barra de baixo, que é a que deixa o bloco no
    // tamanho certo; a vermelha para onde começa o minimapa.
    let w = ((bar.0 + bar.2).round() - right).min(left);
    (w >= 70.0 && h >= 60.0).then(|| [(left - w, top, w, h), (right, top, w - MAP_OVERLAP, h)])
}

/// Escala inteira do rosto do campeão (pixel art) que cabe acima da faixa do nome.
fn face_scale(cam: Rect) -> f32 {
    (cam.2.min(cam.3 - NAME_H) / FACE_PX).floor().max(1.0)
}

#[derive(Default)]
struct Client {
    st: Mutex<State>,
}

impl StableExtension for Client {
    fn post_update(&self, ctx: &mut StableClient<'_>, dt_micros: u64) {
        let start = Instant::now();
        self.step(ctx);
        if !ctx.ui_exists("ingame.header") {
            return;
        }
        let mut st = lock(&self.st);
        let slain = st.power.announcing();
        if let Some(text) = st.perf.add(dt_micros, start.elapsed(), slain) {
            log_line(&text);
        }
    }
}

impl Client {
    fn step(&self, ctx: &mut StableClient<'_>) {
        logos::watch(ctx);
        series::watch_result(ctx);
        if !ctx.ui_exists("ingame.header") {
            return;
        }
        let mut st = lock(&self.st);
        if !ctx.ui_exists(MARKER) {
            let (theme, pixel, local, sides, white) = read_config();
            parts::choose(&config());
            *st = State { theme, pixel, local, sides, white, team_colors: logos::chosen(), ..State::default() };
            build(ctx);
            intro::Intro::hide(ctx);
            apply_theme(ctx, &mut st);
        }
        focus::read_keys(ctx);
        if st.refreshed.map_or(true, |t| t.elapsed() >= REFRESH) {
            st.refreshed = Some(Instant::now());
            refresh(ctx, &mut st);
        }
        // O que acontece na partida não pode esperar o `refresh`.
        if st.watched.map_or(true, |t| t.elapsed() >= WATCH) {
            st.watched = Some(Instant::now());
            let t = st.look();
            if Part::Top.on() {
                st.power.update(ctx, t);
            }
        }
        if Part::Timer.on() {
            st.timer.update(ctx);
        }
        // As câmeras ficam dos lados do painel de baixo, que só existe na visão ampla.
        let wide = ctx.ui_visible("ingame.wide_data").unwrap_or(false) && ctx.ui_visible(PANEL).unwrap_or(false);
        if wide && st.intro.can_measure() {
            place_cams(ctx, &mut st);
        }
        let wide_open = ctx.ui_visible("ingame.wide_data").unwrap_or(false);
        let t = st.look();
        st.intro.step(ctx, t, wide_open);
        st.power.step(ctx, t);
        let power_play = st.power.active();
        if Part::Timer.on() {
            st.timer.step(ctx, power_play);
        }
        let show = wide && st.cams.is_some();
        if st.cams_visible != Some(show) {
            st.cams_visible = Some(show);
            for side in SIDES {
                ctx.ui_set_visible(&format!("ingame.sb_cam_{side}"), show && Part::Cams.on());
            }
            ctx.ui_set_visible("ingame.wide_data.sb_lines", show && Part::Panel.on());
            log_line(&format!("cameras visiveis: {show}"));
        }
        let block = show && Part::Focus.on();
        st.block.show(ctx, block);
        st.block.rotate(ctx, t);
        move_chat(ctx, &mut st, block);
        if st.players.is_none() {
            if st.last_try.is_some_and(|t| t.elapsed() < RETRY) {
                return;
            }
            st.last_try = Some(Instant::now());
            find_players(ctx, &mut st);
            if st.players.is_some() {
                focus::listen(ctx);
                st.patch = patch::read(ctx);
                st.header_text = Default::default();
                // Agora se sabe quem joga: as cores dos times.
                apply_theme(ctx, &mut st);
            }
        }
        if st.players.is_none() || !show {
            return;
        }
        animate_champs(ctx, &mut st);
        follow(ctx, &mut st);
        {
            let t = st.look();
            let State { block, players, lane, side, .. } = &mut *st;
            let name = |s: usize, l: usize| players.as_ref()?[s][l].as_ref().map(|p| p.name.clone());
            let champ = |s: usize, l: usize| lock(&CHAMPIONS)[s][l].clone();
            block.update(ctx, t, (*side, *lane), name, champ);
        }
    }
}

/// Quanto o mod custa por quadro, para saber pelo log se uma queda de FPS é dele.
#[derive(Default)]
struct Perf {
    /// Sem e com o aviso de monstro na tela: quadros, tempo do jogo, tempo do mod e o pior quadro do mod.
    parts: [(u32, Duration, Duration, Duration); 2],
}

impl Perf {
    const EVERY: Duration = Duration::from_secs(20);

    /// Soma um quadro. Devolve o resumo a cada `EVERY` de jogo.
    fn add(&mut self, dt_micros: u64, cost: Duration, slain: bool) -> Option<String> {
        let part = &mut self.parts[usize::from(slain)];
        *part = (part.0 + 1, part.1 + Duration::from_micros(dt_micros), part.2 + cost, part.3.max(cost));
        if self.parts[0].1 + self.parts[1].1 < Self::EVERY {
            return None;
        }
        let [calm, slain] = std::mem::take(&mut self.parts).map(|(n, time, cost, worst)| {
            let n = n.max(1) as f32;
            format!("{:.0} fps, mod {:.2} ms por quadro (pior {:.1} ms)", n / time.as_secs_f32().max(0.001), cost.as_secs_f32() * 1000.0 / n, worst.as_secs_f32() * 1000.0)
        });
        Some(format!("perf: {calm}; com aviso: {slain}"))
    }
}

impl State {
    fn look(&self) -> &'static Theme {
        self.dyed.unwrap_or(&THEMES[self.theme])
    }

    /// Cores dos times: as escolhidas no seletor ou as dos logos. Os placares do jogador ficam com as que ele escolheu.
    fn dye(&mut self) {
        let base = &THEMES[self.theme];
        let colors = if base.is_custom() || self.sides { None } else { logos::pair(&self.team_colors, &self.teams, &self.power.logos, base.side.map(theme::rgb)) };
        self.dyed = colors.map(|c| &*Box::leak(Box::new(base.dye(c))));
        log_line(&format!("cores dos times: {colors:?}"));
    }
}

/// Escolhe a rota das câmeras: a do jogador em foco, com o adversário direto do outro lado. Sem
/// ninguém em foco, reveza as rotas.
fn follow(ctx: &mut StableClient<'_>, st: &mut State) {
    let (side, lane) = match (st.auto.target(ctx), st.lane_since) {
        (Some(target), _) => target,
        (None, Some(t)) if t.elapsed() < CAM_TIME => return,
        (None, Some(_)) => (0, (st.lane + 1) % LANES.len()),
        (None, None) => (0, st.lane),
    };
    let redraw = lane != st.lane || st.lane_since.is_none();
    (st.side, st.lane) = (side, lane);
    st.lane_since = Some(Instant::now());
    if redraw {
        show_lane(ctx, st);
    }
}

fn cam_source(side: &str, color: &str) -> String {
    // A borda do lado do painel é a do próprio painel.
    let outer = usize::from(side == "red");
    // z alto: acima dos painéis do jogo. ignore_event: não rouba o clique do mapa.
    // fit_width encolhe o label até o texto: quem centraliza o nome é a âncora, não o align_x.
    // Posição e tamanho: place_cams. O fundo é um filho porque a cor na raiz não apareceu no jogo.
    format!(
        r##"sb_cam_{side}:empty {{
  z: 50; width: 180px; height: 183px; visible: false; ignore_event: true;
  #bg:color {{ width: 100%; height: 100%; color: #000000ff; ignore_event: true; }}
  #photo:image {{ anchor_x: 0.5; pivot_x: 0.5; anchor_y: 1; pivot_y: 1; width: 180px; height: 180px; sample_linear: false; ignore_event: true; }}
  #champ:empty {{
    anchor_x: 0.5; pivot_x: 0.5; width: 140px; height: 140px; visible: false; ignore_event: true;
    #icon:image {{ anchor_x: 0.5; pivot_x: 0.5; anchor_y: 0.5; pivot_y: 0.5; width: 140px; height: 140px; sample_linear: false; ignore_event: true; }}
  }}
  #strip:color {{
    anchor_y: 1; pivot_y: 1; width: 100%; height: {NAME_H}px; color: #000000d9; ignore_event: true;
    #name:label {{ @"asset/base/style/main#bold_label"; anchor_x: 0.5; pivot_x: 0.5; width: 100%; height: 30px; size: 20; align_x: Center; align_y: Center; fit_width: true; text: ""; ignore_event: true; }}
    #bar:color {{ anchor_y: 1; pivot_y: 1; width: 100%; height: 4px; color: {color}; ignore_event: true; }}
  }}
  #top:color {{ width: 100%; height: 2px; color: #00000000; ignore_event: true; }}
  #outer:color {{ anchor_x: {outer}; pivot_x: {outer}; width: 2px; height: 100%; color: #00000000; ignore_event: true; }}
}}"##
    )
}

/// Reposiciona as câmeras quando o painel muda de lugar ou de tamanho.
fn place_cams(ctx: &mut StableClient<'_>, st: &mut State) {
    let (Some(mut panel), Some(bar)) = (ctx.ui_node_rect(PANEL), ctx.ui_node_rect(BOTTOM_BAR)) else { return };
    let away = st.intro.away();
    panel.1 -= away;
    // Largura 0 = primeiro quadro depois de aparecer: o jogo ainda não calculou o layout.
    if panel.2 <= 0.0 || bar.2 <= 0.0 || st.measured == Some((panel, bar)) {
        return;
    }
    st.measured = Some((panel, bar));
    st.cams = cam_rects(panel, bar);
    log_line(&format!("painel={panel:?} barra={bar:?} cameras={:?}", st.cams));
    let Some(cams) = st.cams else { return };
    st.intro.start_bottom(panel, &cams, stack::EDGE);
    for (side, cam) in SIDES.iter().zip(cams) {
        let (x, y, w, h) = cam;
        let (photo, face) = (w.min(h), face_scale(cam) * FACE_PX);
        let root = format!("ingame.sb_cam_{side}");
        ctx.ui_set_properties(&root, &format!("x: {x}px; y: {y}px; width: {w}px; height: {h}px;"));
        ctx.ui_set_properties(&format!("{root}.photo"), &format!("width: {photo}px; height: {photo}px;"));
        ctx.ui_set_properties(
            &format!("{root}.champ"),
            &format!("y: {}px; width: {face}px; height: {face}px;", h - NAME_H - face),
        );
    }
    let (blue_x, y, _, h) = cams[0];
    st.block.place(ctx, blue_x, y + h);
    if Part::Buttons.on() {
        st.column_top = place_buttons(ctx, away, blue_x, cams[1], y + h);
    } else if Part::Focus.on() {
        st.column_top = lift_buttons(ctx, away, y + h);
    }
    if Part::Panel.on() {
        place_lines(ctx, panel, y, h);
    }
    // O ícone do campeão depende do tamanho: redesenha a rota atual.
    if st.lane_since.is_some() && st.players.is_some() {
        show_lane(ctx, st);
    }
}

/// Com os botões do jogo, só sobe a coluna o que falta para o bloco do foco, que acaba em `bottom`, não cobrir a câmera automática.
/// Devolve onde a coluna começa.
fn lift_buttons(ctx: &mut StableClient<'_>, away: f32, bottom: f32) -> Option<f32> {
    let [auto, column] = ["auto", "camera_buttons"].map(|n| format!("ingame.wide_data.{n}"));
    let (Some(a), Some(c)) = (ctx.ui_node_rect(&auto).filter(|r| r.3 > 0.0), ctx.ui_node_rect(&column).filter(|r| r.3 > 0.0)) else { return None };
    let up = focus::overlap(a.1 - away + a.3, bottom);
    for (path, y) in [(auto, a.1), (column, c.1)] {
        set(ctx, &path, &format!("y: {}px;", y - away - up));
    }
    log_line(&format!("botoes do jogo: auto={a:?} coluna={c:?} sobem {up}"));
    Some(c.1 - away - up)
}

/// Devolve onde a coluna começa.
fn place_buttons(ctx: &mut StableClient<'_>, away: f32, blue_x: f32, red_cam: Rect, bottom: f32) -> Option<f32> {
    let auto = ctx.ui_node_rect("ingame.wide_data.auto");
    // Os botões têm a largura do que está embaixo deles, o bloco e o minimapa, e a câmera automática fica
    // entre eles e a faixa do patch. A coluna sobe o que faltar para ela caber.
    let buttons = ctx.ui_node_rect("ingame.wide_data.camera_buttons").filter(|r| r.3 > 0.0)?;
    let top = buttons.1 - away;
    let screen = 2.0 * buttons.0 + buttons.2;
    let widths = stack::widths(blue_x, screen - red_cam.0 - red_cam.2);
    let auto_y = top + buttons.3 + 2.0;
    let up = if Part::Focus.on() { focus::overlap(auto_y + stack::AUTO_H, bottom) } else { 0.0 };
    set(ctx, "ingame.wide_data.auto", &format!("y: {}px; width: {}px;", (auto_y - up).round(), widths[0]));
    let wide = screen - 2.0 * stack::EDGE;
    set(ctx, "ingame.wide_data.camera_buttons", &format!("x: {}px; y: {}px; width: {wide}px;", stack::EDGE, top - up));
    for lane in LANES {
        set(ctx, &format!("ingame.wide_data.camera_buttons.{lane}"), &format!("width: {wide}px;"));
        for (side, w) in SIDES.iter().zip(widths) {
            set(ctx, &format!("ingame.wide_data.camera_buttons.{lane}.{side}_player"), &format!("width: {w}px;"));
        }
    }
    log_line(&format!("botoes: auto={auto:?} coluna={buttons:?} larguras={widths:?} sobem {up}"));
    Some(top - up)
}

/// Divisórias e moldura do painel. `y` e `h` = os das câmeras.
fn place_lines(ctx: &mut StableClient<'_>, panel: Rect, y: f32, h: f32) {
    // O painel tem 194 px de altura no `ingame` e é ampliado por igual no `ingame_c`.
    let k = panel.3 / 194.0;
    for i in 0..4 {
        let line_y = panel.1 + (42.5 + 36.0 * i as f32) * k;
        set(
            ctx,
            &format!("ingame.wide_data.sb_lines.l{i}"),
            &format!("x: {}px; y: {line_y}px; width: {}px; height: 1px;", panel.0, panel.2),
        );
    }
    // Moldura do painel: em cima e dos dois lados, encostada na das câmeras.
    let (px, pw) = (panel.0, panel.2);
    for (i, x, w, h) in [(6, px, pw, 2.0), (7, px, 2.0, h), (8, px + pw - 2.0, 2.0, h)] {
        set(ctx, &format!("ingame.wide_data.sb_lines.l{i}"), &format!("x: {x}px; y: {y}px; width: {w}px; height: {h}px;"));
    }
    for (i, dx) in [(4, -46.0), (5, 46.0)] {
        let x = panel.0 + panel.2 / 2.0 + dx * k;
        set(ctx, &format!("ingame.wide_data.sb_lines.l{i}"), &format!("x: {x}px; y: {y}px; width: 1px; height: {h}px;"));
    }
}

/// O campeão "respira": desce e sobe um pixel do sprite, por trás da faixa do nome.
fn animate_champs(ctx: &mut StableClient<'_>, st: &mut State) {
    let Some(cams) = st.cams else { return };
    if st.champ_shown == [false; 2] || st.bob_since.is_some_and(|t| t.elapsed() < BOB_TIME) {
        return;
    }
    st.bob_since = Some(Instant::now());
    st.bob = !st.bob;
    for (s, side) in SIDES.iter().enumerate() {
        if st.champ_shown[s] {
            let scale = face_scale(cams[s]);
            let y = cams[s].3 - NAME_H - scale * FACE_PX + if st.bob { scale } else { 0.0 };
            ctx.ui_set_properties(&format!("ingame.sb_cam_{side}.champ"), &format!("y: {y}px;"));
        }
    }
}

/// Cria os nossos nós numa tela de partida recém-montada.
fn build(ctx: &mut StableClient<'_>) {
    log_line("---- tela de partida nova");
    log_line(&format!("mods ativos: {}", active_mods().unwrap_or_else(|| "lista nao encontrada".into())));
    theme::forget();
    log_line(&format!("marca: {}", ctx.ui_spawn_source("ingame.header.blue_bar", "sb_mark:empty { width: 0px; height: 0px; ignore_event: true; }")));
    if Part::Top.on() {
        notice::spawn(ctx, MOD_ID);
        theme::spawn_header(ctx, MOD_ID);
        series::spawn(ctx);
        opening::spawn(ctx);
        powerplay::spawn(ctx, MOD_ID);
        timer::spawn(ctx, MOD_ID);
    }
    for (side, color) in [("blue", "#5b73ffff"), ("red", "#ef6471ff")] {
        log_line(&format!("camera {side}: {}", ctx.ui_spawn_source("ingame", &cam_source(side, color))));
    }
    focus::spawn(ctx, MOD_ID);
    // Divisórias do painel de rotas (4 entre as rotas e 2 ao lado da diferença de ouro) e a moldura (3).
    let lines: String =
        (0..9).map(|i| format!("#l{i}:color {{ width: 0px; height: 0px; color: #302d28ff; ignore_event: true; }} ")).collect();
    let ok = ctx.ui_spawn_source(
        "ingame.wide_data",
        &format!("sb_lines:empty {{ width: 100%; height: 100%; visible: false; ignore_event: true; {lines} }}"),
    );
    log_line(&format!("divisorias: {ok}"));
}

/// Logos dos times no topo. O branco é filho do logo do jogo, que fica transparente: assim o acompanha na abertura.
fn paint_logos(ctx: &mut StableClient<'_>, st: &mut State) {
    for (s, side) in SIDES.iter().enumerate() {
        let node = format!("ingame.header.{side}_info.logo");
        let logo = st.power.logos[s].as_deref();
        let image = st.white.as_ref().and_then(|table| white::image(table, st.teams[s].as_deref(), logo));
        if st.white.is_some() {
            log_line(&format!("logo branco {side}: {logo:?} {image:?}"));
        }
        ctx.ui_set_visible(&format!("{node}.sb_white"), image.is_some());
        set(ctx, &node, if image.is_some() { "color: #ffffff00;" } else { "color: #ffffffff;" });
        if let Some(image) = &image {
            set(ctx, &format!("{node}.sb_white"), image);
        }
        // Os avisos seguem o topo.
        st.power.white[s] = image;
    }
}

/// Aplica o visual escolhido. Também serve para trocar com a partida aberta.
fn apply_theme(ctx: &mut StableClient<'_>, st: &mut State) {
    st.dye();
    let t = st.look();
    log_line(&format!("visual: {} ({}) 8-bit={} idioma da liga={}", t.id, t.event, st.pixel, st.local));
    theme::use_fonts(t, st.pixel);
    lang::choose(t.id, st.local, lang::player(ctx));
    if Part::Top.on() {
        theme::apply_header(ctx, t, MOD_ID);
        paint_logos(ctx, st);
        powerplay::apply_theme(ctx, t);
    }
    focus::apply_theme(ctx, t);
    focus::write_patch(ctx, if st.patch.is_empty() { patch::NONE } else { &st.patch });
    theme::forget();
    if Part::Panel.on() {
        set(ctx, PANEL, &format!("color: {}; rounding: Uniform {{ rounding: 0; }}", t.panel));
        set(ctx, BOTTOM_BAR, &format!("color: {};", t.panel));
        set(ctx, "ingame.player_info", &format!("color: {};", t.panel));
    }
    for (s, side) in SIDES.iter().enumerate() {
        set(ctx, &format!("ingame.sb_cam_{side}.strip.bar"), &format!("color: {};", t.side[s]));
        set(ctx, &format!("ingame.sb_cam_{side}.strip.name"), &theme::font(24));
        for edge in ["top", "outer"] {
            set(ctx, &format!("ingame.sb_cam_{side}.{edge}"), &format!("color: {};", t.line));
        }
    }
    for i in 0..9 {
        // As divisórias internas são mais apagadas que a moldura.
        let alpha = if i < 6 { "60" } else { "ff" };
        set(ctx, &format!("ingame.wide_data.sb_lines.l{i}"), &format!("color: {}{alpha};", &t.line[..7]));
    }
    st.header_text = Default::default();
    st.set_slots = [0; 2];
    st.series = None;
    st.rows_painted = false;
    st.rows_pixel = false;
    // Redesenha as câmeras: o tamanho do nome depende da fonte.
    st.lane_since = None;
    st.item_slots = Default::default();
    st.block.repaint();
    if Part::Buttons.on() {
        st.stack.repaint(ctx, t);
    }
}

/// O que muda devagar: visual escolhido no exe, nomes dos times, vantagem de ouro e sets.
fn refresh(ctx: &mut StableClient<'_>, st: &mut State) {
    let (theme, pixel, local, sides, white) = read_config();
    let team_colors = logos::chosen();
    if (theme, pixel, local, sides, &white, &team_colors) != (st.theme, st.pixel, st.local, st.sides, &st.white, &st.team_colors) {
        (st.theme, st.pixel, st.local, st.sides, st.white, st.team_colors) = (theme, pixel, local, sides, white, team_colors);
        apply_theme(ctx, st);
    }
    let t = st.look();
    if Part::Panel.on() {
        refresh_panel(ctx, st, t);
    }
    if Part::Buttons.on() {
        st.stack.update(ctx, t);
    }
    if Part::Top.on() {
        refresh_header(ctx, st, t);
    }
}

fn refresh_panel(ctx: &mut StableClient<'_>, st: &mut State, t: &Theme) {
    if !st.rows_painted {
        st.rows_painted = theme::paint_rows(ctx, t);
    }
    // O mod de 6 itens mexe nas posições quando põe os quadrados dele: mede de novo.
    if theme::paint_items(ctx, t, &mut st.item_slots) {
        st.rows_pixel = false;
    }
    if !st.rows_pixel && st.cams.is_some() {
        st.rows_pixel = theme::pixel_rows(ctx);
    }
    theme::draw_diffs(ctx, t);
}

fn refresh_header(ctx: &mut StableClient<'_>, st: &mut State, t: &Theme) {
    for (s, side) in SIDES.iter().enumerate() {
        let label = ctx.ui_text(&format!("ingame.header.{side}_info.team_name")).unwrap_or_default();
        if label != st.header_text[s] {
            let (name, sub) = theme::split_name(&label, st.teams[s].as_deref(), st.tags[s].as_deref());
            theme::write_name(ctx, t, s, &name, &sub);
            st.header_text[s] = label;
        }
        let sets = format!("ingame.header.{side}_info.team_name.sets");
        let slots = ctx.ui_child_names(&sets);
        if slots.len() != st.set_slots[s] {
            st.set_slots[s] = slots.len();
            let h = series::box_height(slots.len());
            for slot in slots {
                set(ctx, &format!("{sets}.{slot}"), &format!("width: 9px; height: {h}px;"));
            }
        }
    }
    if let (None, Some(left)) = (st.series, st.left_team) {
        st.series = series::read(ctx, left, &st.teams);
        if let Some(series) = st.series {
            series::draw(ctx, t, series);
        }
    }
    let gold = |side: &str| ctx.ui_text(&format!("ingame.header.{side}_stat.gold.value")).unwrap_or_default();
    let lead = theme::gold_lead(&gold("blue"), &gold("red"));
    for (s, side) in SIDES.iter().enumerate() {
        let text = lead.as_ref().filter(|(ahead, _)| *ahead == s).map(|(_, text)| text);
        ctx.ui_set_visible(&format!("ingame.header.sb_lead_{side}"), text.is_some());
        if let Some(text) = text {
            theme::write_lead(ctx, s, text);
        }
    }
}

/// Na visão ampla, o bloco do jogador em foco cobre o chat: ele vai para o espaço entre os botões de
/// tempo e os dos jogadores, e volta ao lugar ao sair dela. O jogo não aceita mudar o x.
fn move_chat(ctx: &mut StableClient<'_>, st: &mut State, wide: bool) {
    if st.chat_home.is_none() {
        st.chat_home = ctx.ui_node_rect("ingame.chat_list").filter(|r| r.3 > 0.0);
    }
    let Some((x, y, _, h)) = st.chat_home else { return };
    if st.chat_wide != wide {
        st.chat_wide = wide;
        let below = ctx.ui_node_rect("ingame.time_control").map_or(100.0, |r| r.1 + r.3).max(100.0) + 8.0;
        let place = if wide {
            format!("y: {below}px; height: {}px; ignore_event: true;", chat_height(below, st.column_top, h))
        } else {
            format!("x: {x}px; y: {y}px; height: {h}px;")
        };
        set(ctx, "ingame.chat_list", &place);
        log_line(&format!("chat: {place}"));
    }
    // A altura não corta as mensagens: elas também não podem segurar o mouse em cima dos botões.
    let lines = if wide { ctx.ui_child_names("ingame.chat_list") } else { Vec::new() };
    if lines != st.chat_lines {
        for line in lines.iter().filter(|l| !st.chat_lines.contains(l)) {
            for node in ["", ".icon_slot", ".text"] {
                ctx.ui_set_properties(&format!("ingame.chat_list.{line}{node}"), "ignore_event: true;");
            }
        }
        st.chat_lines = lines;
    }
}

/// Altura do chat entre `below` e a coluna dos jogadores: por cima dela, ele cobria o ícone do perfil do primeiro.
fn chat_height(below: f32, column_top: Option<f32>, home: f32) -> f32 {
    column_top.map_or(home, |top| (top - below - 4.0).clamp(0.0, home))
}

/// O nome mais longo de `names` que aparece como palavra inteira em `label`
/// ("GEN Kiin", "Lv.2 Kiin (F1)"). Devolve o índice.
fn longest_name(label: &str, names: &[String]) -> Option<usize> {
    let edge = |c: Option<char>| c.map_or(true, |c| !c.is_alphanumeric());
    let mut best: Option<usize> = None;
    for (i, raw) in names.iter().enumerate() {
        let name = raw.trim();
        if name.is_empty() || best.is_some_and(|b| names[b].trim().len() >= name.len()) {
            continue;
        }
        let whole = label.match_indices(name).any(|(at, _)| {
            edge(label[..at].chars().next_back()) && edge(label[at + name.len()..].chars().next())
        });
        if whole {
            best = Some(i);
        }
    }
    best
}

/// O texto é o nome do time, que pode ter liga e seed depois ("T1 LCK #3").
fn is_team(text: &str, name: &str) -> bool {
    text.strip_prefix(name).is_some_and(|r| r.is_empty() || r.starts_with(char::is_whitespace))
}

/// Time de um lado do placar.
fn side_team(ctx: &StableClient<'_>, side: &str, teams: &[(usize, String)]) -> Option<usize> {
    let text = ctx.ui_text(&format!("ingame.header.{side}_info.team_name"))?;
    let text = text.trim();
    teams
        .iter()
        .filter(|(_, n)| is_team(text, n))
        .max_by_key(|(_, n)| n.len())
        .map(|(id, _)| *id)
}

/// Identifica os times e os jogadores da partida. Deixa `players` vazio se a tela não está pronta.
fn find_players(ctx: &mut StableClient<'_>, st: &mut State) {
    let t0 = Instant::now();
    let labels: Vec<Vec<String>> = SIDES
        .iter()
        .map(|side| {
            LANES
                .iter()
                .map(|lane| {
                    ctx.ui_text(&format!("ingame.player_detail.data.{lane}.{side}_player.name")).unwrap_or_default()
                })
                .collect()
        })
        .collect();
    if labels.iter().flatten().any(|l| l.trim().is_empty()) {
        return;
    }
    let teams: Vec<(usize, String)> = ctx
        .team_ids()
        .into_iter()
        .filter_map(|id| Some((id, ctx.team_name(id)?.trim().to_string())))
        .filter(|(_, n)| !n.is_empty())
        .collect();
    let team_of_side = [side_team(ctx, "blue", &teams), side_team(ctx, "red", &teams)];
    let mut roster: [Vec<(usize, String)>; 2] = Default::default();
    for id in ctx.athlete_ids() {
        // Pelo nome primeiro: ler o time de cada atleta do save custava 400 ms de tela parada.
        let name = ctx.athlete_name(id).unwrap_or_default();
        if name.trim().is_empty() || !labels.iter().flatten().any(|l| l.contains(name.trim())) {
            continue;
        }
        let team = ctx.record_get_i64(RecordKindV1::Athlete, id, "contract.InContract.team_id");
        for (s, t) in team_of_side.iter().enumerate() {
            if t.is_some() && team == t.map(|t| t as i64) {
                roster[s].push((id, name.clone()));
            }
        }
    }
    let no_photo = test_no_photo();
    let mut out: Players = Default::default();
    for (s, side) in SIDES.iter().enumerate() {
        let names: Vec<String> = roster[s].iter().map(|(_, n)| n.clone()).collect();
        for (l, lane) in LANES.iter().enumerate() {
            let label = &labels[s][l];
            let found = longest_name(label, &names);
            if st.tags[s].is_none() {
                st.tags[s] = found.and_then(|i| tag_of(label, &names[i]));
            }
            let athlete = found.map(|i| roster[s][i].0);
            // Nome do save: o label da tela pode ter a tag do EsportsNames ("GEN Kiin").
            let name = found.map_or(label, |i| &names[i]).trim().to_string();
            let photo = athlete
                .and_then(|id| ctx.record_get_string(RecordKindV1::Athlete, id, "face.custom_image"))
                .filter(|p| p.starts_with("custom:") && !(no_photo && s == 1));
            log_line(&format!("{side} {lane}: {label:?} atleta={athlete:?} foto={photo:?}"));
            out[s][l] = Some(Player { name, photo });
        }
    }
    for (s, team) in team_of_side.iter().enumerate() {
        st.teams[s] = team.and_then(|id| teams.iter().find(|(t, _)| *t == id)).map(|(_, n)| n.clone());
        st.power.names[s] = st.teams[s].clone();
        if st.tags[s].is_none() {
            st.tags[s] = st.teams[s].as_deref().map(own_tag);
        }
        st.power.logos[s] = team.and_then(|id| ctx.record_get_string(RecordKindV1::Team, id, "logo"));
    }
    st.left_team = team_of_side[0];
    log_line(&format!("times {:?} siglas {:?}, jogadores em {} ms", st.teams, st.tags, t0.elapsed().as_millis()));
    st.players = Some(out);
}

/// A sigla que o EsportsNames põe antes do nome: "GEN Kiin" = "GEN".
fn tag_of(label: &str, name: &str) -> Option<String> {
    let tag = label.trim().strip_suffix(name.trim())?.trim();
    (!tag.is_empty()).then(|| tag.to_string())
}

/// A sigla de um time sem o EsportsNames: a da nossa lista de times reais ou as 4 primeiras letras do nome, como ele faz.
fn own_tag(team: &str) -> String {
    let listed = include_str!("tags.tsv").lines().filter_map(|l| l.split_once('\t')).find(|(name, _)| name.to_lowercase() == team.trim().to_lowercase());
    let tag: String = match listed {
        Some((_, tag)) => tag.into(),
        None => team.chars().filter(|c| c.is_alphanumeric()).take(4).collect::<String>().to_uppercase(),
    };
    // Nome só de símbolos: melhor ele do que nada.
    if tag.is_empty() { team.into() } else { tag }
}

/// Mostra a rota atual nas duas câmeras: a foto do jogador ou, sem foto, o campeão dele.
fn show_lane(ctx: &mut StableClient<'_>, st: &mut State) {
    let (Some(players), Some(cams)) = (&st.players, st.cams) else { return };
    for (s, side) in SIDES.iter().enumerate() {
        let Some(player) = &players[s][st.lane] else { continue };
        let cam = format!("ingame.sb_cam_{side}");
        let photo = player.photo.as_ref().is_some_and(|p| ctx.ui_set_team_logo(&format!("{cam}.photo"), p));
        let champ = lock(&CHAMPIONS)[s][st.lane].clone();
        let scale = face_scale(cams[s]);
        let face = scale * FACE_PX;
        let icon_path = format!("{cam}.champ.icon");
        let crop = FACE_PX * GAME_SCALE;
        let icon = !photo
            && champ.as_ref().is_some_and(|c| ctx.ui_set_champion_icon(&icon_path, c, crop, crop, GAME_SCALE));
        if icon {
            // Amplia depois do recorte, porque ele redefine o tamanho do nó.
            ctx.ui_set_properties(&icon_path, &format!("width: {face}px; height: {face}px;"));
        }
        st.champ_shown[s] = icon;
        ctx.ui_set_visible(&format!("{cam}.photo"), photo);
        ctx.ui_set_visible(&format!("{cam}.champ"), icon);
        let (size, name) = theme::fit(&player.name.to_uppercase(), cams[s].2 - 12.0, 24);
        // Em câmera de largura ímpar, o centro cai em meio pixel.
        let x = (cams[s].2 % 2.0) / 2.0;
        set(ctx, &format!("{cam}.strip.name"), &format!("x: {x}px; height: {}px; {}", theme::crisp(size, 30.0), theme::font(size)));
        ctx.ui_set_text(&format!("{cam}.strip.name"), &name);
        log_line(&format!(
            "camera {side} {}: {} foto={photo} campeao={champ:?} icone={icon} escala={scale} rect={:?} rect_icone={:?}",
            LANES[st.lane],
            player.name,
            ctx.ui_node_rect(&cam),
            ctx.ui_node_rect(&icon_path)
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_ends_above_the_players() {
        // `ingame` e `ingame_c`: a coluna começa em 379 e perto de 296.
        for (below, top, home) in [(108.0, 379.0, 300.0), (128.0, 290.0, 210.6)] {
            assert!(below + chat_height(below, Some(top), home) < top);
        }
        assert_eq!(chat_height(108.0, None, 300.0), 300.0);
    }

    #[test]
    fn cams_fit_beside_any_panel() {
        let bar = (0.0, 1024.0, 1570.0, 56.0);
        // Jogo puro (4 itens), mod de 6 itens e ingame_c.
        for (panel, bar) in [
            ((616.0, 841.0, 689.0, 194.0), bar),
            ((555.0, 841.0, 810.0, 194.0), bar),
            ((512.15, 759.8, 895.7, 252.2), (0.0, 1012.0, 1570.0, 68.0)),
        ] {
            let [blue, red] = cam_rects(panel, bar).unwrap();
            assert!(blue.0 >= 0.0 && blue.0 + blue.2 <= panel.0 + 0.5, "{blue:?}");
            assert!(red.0 >= panel.0 + panel.2 - 0.5 && red.0 + red.2 <= bar.2, "{red:?}");
            assert!(blue.2 >= 140.0 && blue.1 + blue.3 <= bar.1, "{blue:?}");
            // Sem vãos com o painel e o minimapa.
            assert!((blue.0 + blue.2 - panel.0).abs() < 1.0 && (red.0 + red.2 - (bar.2 - MAP_OVERLAP)).abs() < 1.0);
            assert!((blue.0 - focus::BLOCK_W).abs() < 2.0, "o bloco perde a proporção: {blue:?}");
            assert!(face_scale(red) * FACE_PX <= red.3 - NAME_H);
        }
        assert_eq!(cam_rects((0.0, 0.0, 0.0, 0.0), bar), None);
    }

    #[test]
    fn perf_sums_up_every_twenty_seconds() {
        let mut perf = Perf::default();
        let cost = Duration::from_micros(500);
        assert!((0..1999).all(|_| perf.add(10_000, cost, false).is_none()));
        assert!(perf.add(10_000, cost, false).unwrap().starts_with("perf: 100 fps, mod 0.50 ms por quadro (pior 0.5 ms)"));
        assert_eq!(perf.parts[0].0, 0);
    }

    #[test]
    fn replays_are_on_screen_and_presims_are_not() {
        assert_eq!([0, 1, 2, 3, 4, 5].map(is_on_screen), [false, false, true, true, true, false]);
    }

    #[test]
    fn reads_only_the_enabled_mods() {
        let json = r#"{ "enabled_mods": ["a_mod", "b"], "known_workshop_mods": ["c"] }"#;
        assert_eq!(enabled_mods(json).as_deref(), Some("a_mod, b"));
        assert_eq!(enabled_mods("{}"), None);
    }

    #[test]
    fn tag_comes_from_the_label() {
        assert_eq!(tag_of("GEN Kiin", "Kiin "), Some("GEN".into()));
        assert_eq!(tag_of("Kiin", "Kiin"), None);
    }

    #[test]
    fn teams_have_tags_without_the_other_mod() {
        let tags = ["Hanwha Life Esports", "gen.g", "MAWAI Esports", "T1", "한화생명 이스포츠", "!?"].map(own_tag);
        assert_eq!(tags, ["HLE", "GEN", "MAWA", "T1", "한화생명", "!?"]);
        assert!(include_str!("tags.tsv").lines().all(|l| l.split_once('\t').is_some_and(|(name, tag)| !name.is_empty() && (1..=4).contains(&tag.chars().count()))));
    }

    #[test]
    fn finds_whole_name_with_tag_or_level() {
        let names: Vec<String> = ["Vi", "Viper", "Junhao "].iter().map(|s| s.to_string()).collect();
        assert_eq!(longest_name("BLG Viper", &names), Some(1));
        assert_eq!(longest_name("Lv.2 Junhao (F1)", &names), Some(2));
        assert_eq!(longest_name("Vi", &names), Some(0));
        assert_eq!(longest_name("Vision", &names), None);
    }
}
