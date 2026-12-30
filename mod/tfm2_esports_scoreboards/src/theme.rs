//! Visuais (themes.tsv) e o topo do placar. As cores saem da tabela; a barra e os logos, das
//! imagens geradas em tools/. Tudo em pixels fixos: serve igual para `ingame` e `ingame_c`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{LazyLock, Mutex, RwLock};

use mod_api_stable::StableClient;

use crate::logos::Rgb;
use crate::parts::Part;
use crate::{log_line, LANES, SIDES};

/// Fora do vetor de cores por lado: azul = 0, vermelho = 1.
#[derive(Clone)]
pub struct Theme {
    pub id: &'static str,
    pub event: &'static str,
    pub width: f32,
    pub tag: [&'static str; 2],
    pub num: [&'static str; 2],
    pub icon: [&'static str; 2],
    pub side: [&'static str; 2],
    pub lead: [&'static str; 2],
    pub lead_bg: [&'static str; 2],
    pub panel: &'static str,
    pub line: &'static str,
    /// Quadrados da série: contorno e fundo do vazio. O vencido é da cor do time.
    pub slot: &'static str,
    pub slot_bg: &'static str,
    /// Fontes dos textos comuns e do topo (siglas, placar e números), sem a 8-bit.
    pub fonts: [&'static Face; 2],
    /// A imagem tem os recortes da abertura. Os placares do jogador só depois de o exe os refazer.
    pub steps: bool,
    /// Há logos em alta resolução, usados com as fontes lisas.
    pub hd: bool,
    /// "#rrggbb" de cada lado nas animações.
    pub accent: [&'static str; 2],
    /// A barra é a sem lados, com a cor por cima (`sb_dye`). Nos do jogador, os lados já estão na imagem.
    pub dyed: bool,
}

impl Theme {
    /// O mesmo visual com as cores dos times no lugar das dos lados. O que é igual nos dois lados fica como está.
    /// Os textos não são liberados: são poucos bytes, uma vez por partida.
    pub fn dye(&self, colors: [Rgb; 2]) -> Theme {
        let hex = |c: Rgb| -> &'static str { format!("#{:02x}{:02x}{:02x}ff", c[0], c[1], c[2]).leak() };
        let side = colors.map(hex);
        let soft = colors.map(|c| hex(mix(c, [255; 3], 0.45)));
        let pick = |own: [&'static str; 2], new: [&'static str; 2]| if own[0] == own[1] { own } else { new };
        Theme {
            side,
            accent: side.map(|c| &c[..7]),
            tag: pick(self.tag, soft),
            num: pick(self.num, soft),
            icon: pick(self.icon, soft),
            lead: [WHITE; 2],
            lead_bg: colors.map(|c| hex(mix(c, DARK, 1.0 - 0.7 * tone(c)))),
            dyed: true,
            ..self.clone()
        }
    }

    pub fn is_custom(&self) -> bool {
        self.id.starts_with(USER)
    }
}

const DARK: Rgb = [6, 7, 11];

fn mix(a: Rgb, b: Rgb, k: f32) -> Rgb {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k).round() as u8)
}

/// Quanto usar de uma cor atrás de textos claros: 1 no azul e no vermelho padrão, menos nas mais claras.
fn tone([r, g, b]: Rgb) -> f32 {
    (125.0 / (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32).max(1.0)).min(1.0)
}

pub fn rgb(hex: &str) -> Rgb {
    [1, 3, 5].map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0))
}

/// Uma cor virando outra aos poucos, `k` de 0 a 1.
pub fn blend(from: &str, to: &str, k: f32) -> String {
    let k = k.clamp(0.0, 1.0);
    let [r, g, b] = mix(rgb(from), rgb(to), k * k * (3.0 - 2.0 * k));
    format!("#{r:02x}{g:02x}{b:02x}ff")
}

/// Uma cor escurecida, para fundo de texto claro.
pub fn darken(color: &str, k: f32) -> String {
    let [r, g, b] = mix(rgb(color), DARK, k);
    format!("#{r:02x}{g:02x}{b:02x}ff")
}

/// A cor de um time clara o bastante para ser letra no fundo escuro, ou fundo de letra escura.
pub fn readable(color: &str) -> String {
    let [r, g, b] = rgb(color);
    let light = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;
    let [r, g, b] = mix([r, g, b], [255; 3], ((105.0 - light) / (255.0 - light)).max(0.0));
    format!("#{r:02x}{g:02x}{b:02x}ff")
}

/// Fonte lisa de uma liga. As mesmas do EsportsDraft.
pub struct Face {
    pub name: &'static str,
    /// Tamanho em relação ao da 8-bit, para os números caberem nos mesmos espaços. Repetido no seletor.
    scale: f32,
    /// Largura das letras em relação às da 8-bit do mesmo tamanho.
    wide: f32,
}

static FACES: [Face; 4] = [
    Face { name: "barlow", scale: 0.92, wide: 1.06 },
    Face { name: "barlow_condensed", scale: 1.05, wide: 0.82 },
    Face { name: "bebas_neue", scale: 1.1, wide: 0.7 },
    Face { name: "encode_expanded", scale: 0.7, wide: 1.33 },
];
/// Fontes dos placares criados antes de haver escolha.
const DEFAULT_FONTS: [&str; 2] = ["barlow", "barlow_condensed"];

pub(crate) fn face(name: &str) -> Option<&'static Face> {
    FACES.iter().find(|f| f.name == name)
}

/// Fontes em uso: textos comuns e topo. None = a 8-bit.
static CURRENT: RwLock<Option<[&'static Face; 2]>> = RwLock::new(None);

pub fn use_fonts(t: &Theme, pixel: bool) {
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = (!pixel).then_some(t.fonts);
}

fn current(title: bool) -> Option<&'static Face> {
    CURRENT.read().unwrap_or_else(|e| e.into_inner()).map(|f| f[usize::from(title)])
}

/// Tamanho de verdade, em pixels. Menor que 10 não dá para ler.
fn pixels(face: Option<&Face>, size: u32) -> u32 {
    face.map_or(size, |f| ((size as f32 * f.scale).round() as u32).max(10))
}

/// Fonte para um tamanho, sempre dado na medida da 8-bit, que só fica nítida em múltiplos do desenho
/// dela: 10 ou 12.
pub fn font(size: u32) -> String {
    font_of(current(false), size)
}

/// O mesmo, para o topo.
pub fn title_font(size: u32) -> String {
    font_of(current(true), size)
}

/// Para textos longos em lugares apertados: com as lisas, sempre a condensada.
pub fn narrow_font(size: u32) -> String {
    font_of(current(false).and_then(|_| face("barlow_condensed")), size)
}

fn font_of(face: Option<&Face>, size: u32) -> String {
    let name = face.map_or(if size % 10 == 0 { "pixel10" } else { "pixel12" }, |f| f.name);
    format!(r#"size: {}; font: "asset/{}/font/set/{name}";"#, pixels(face, size), crate::MOD_ID)
}

/// Altura de label que deixa a letra nítida: o jogo centraliza as fontes grandes meio pixel fora nas
/// alturas pares, e as de 10 e 12 nas ímpares (medido nos prints da v0.4.0).
pub fn crisp(size: u32, height: f32) -> f32 {
    let h = height.round() as u32;
    (if (h % 2 == 1) == (size >= 20) { h } else { h + 1 }) as f32
}

/// Os do mod, seguidos dos criados pelo jogador no exe. Lidos uma vez, ao abrir o jogo: é quando ele
/// carrega as imagens, e um visual não pode apontar para uma que ele não conhece.
pub static THEMES: LazyLock<Vec<Theme>> = LazyLock::new(|| {
    let mut themes = parse(include_str!("themes.tsv"));
    // Sem as cores dos times, a barra sem lados recebe as do visual.
    themes.iter_mut().for_each(|t| t.dyed = true);
    if let Ok(text) = std::fs::read_to_string(crate::data_dir().join("custom.tsv")) {
        let text: &'static str = text.leak();
        let dir = text.lines().next().unwrap_or_default();
        let mut custom = parse_custom(text, |dir, id| Path::new(dir).join(format!("{id}#sheet.png")).exists());
        for t in &mut custom {
            let index = std::fs::read_to_string(Path::new(dir).join(format!("{}#data.sprite_sheet", t.id)));
            t.hd = Path::new(dir).join(format!("{}_hd#data.sprite_sheet", t.id)).exists();
            t.steps = index.is_ok_and(|i| i.contains("\"bar_low\""));
        }
        themes.extend(custom);
    }
    themes
});

/// Uma linha por visual, depois do cabeçalho. Pula as que têm coluna faltando ou cor inválida.
fn parse(table: &'static str) -> Vec<Theme> {
    let is_color = |c: &str| c.len() == 9 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit());
    table
        .lines()
        .skip(1)
        .filter_map(|l| {
            let mut c: Vec<&'static str> = l.split('\t').collect();
            if c.len() == 21 {
                c.extend(DEFAULT_FONTS);
            }
            let c: [&'static str; 23] = c.try_into().ok()?;
            if !c[3..21].iter().all(|c| is_color(c)) {
                return None;
            }
            Some(Theme {
                id: c[0],
                event: c[1],
                width: c[2].parse().ok()?,
                tag: [c[3], c[4]],
                num: [c[5], c[6]],
                icon: [c[7], c[8]],
                side: [c[9], c[10]],
                lead: [c[11], c[12]],
                lead_bg: [c[13], c[14]],
                panel: c[15],
                line: c[16],
                // c[17] e c[18], a cor dos mapas vencidos, não valem mais: é a do time.
                slot: c[19],
                slot_bg: c[20],
                fonts: [face(c[21])?, face(c[22])?],
                steps: true,
                hd: true,
                accent: [c[9], c[10]].map(|c| &c[..7]),
                dyed: false,
            })
        })
        .collect()
}

/// Os visuais do mod, para os testes.
#[cfg(test)]
pub fn builtin() -> Vec<Theme> {
    parse(include_str!("themes.tsv"))
}

/// custom.tsv: no lugar do cabeçalho, a pasta onde o exe gravou as imagens.
fn parse_custom(text: &'static str, has_image: impl Fn(&str, &str) -> bool) -> Vec<Theme> {
    let dir = text.lines().next().unwrap_or_default();
    let mut themes = parse(text);
    themes.retain(|t| {
        let number = t.id.strip_prefix(USER).unwrap_or_default();
        !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) && t.width == 1300.0 && has_image(dir, t.id)
    });
    themes
}

/// Começo do id dos visuais criados pelo jogador.
const USER: &str = "user_";

/// Imagem de um visual: `bar` ou `logo`. Os do jogador têm um arquivo cada. `part` = recorte da abertura, ou nada.
pub fn image(t: &Theme, kind: &str, part: &str) -> String {
    let (file, tag) = if t.id.starts_with(USER) { (t.id.to_string(), kind) } else { (format!("{kind}s{}", if t.dyed && kind == "bar" { "_plain" } else { "" }), t.id) };
    format!(r#"source: "asset/{}/aseprite_resources/ui/{file}"; rect_tag: "{tag}{part}";"#, crate::MOD_ID)
}

/// Logos em alta resolução: só com as fontes lisas.
pub fn smooth(t: &Theme) -> bool {
    t.hd && current(false).is_some()
}

pub fn hd_image(t: &Theme, kind: &str) -> String {
    let (file, tag) = if t.id.starts_with(USER) { (t.id.to_string(), kind) } else { (format!("{kind}s"), t.id) };
    format!(r#"sample_linear: true; source: "asset/{}/aseprite_resources/ui/{file}_hd"; rect_tag: "{tag}";"#, crate::MOD_ID)
}

/// Logo do evento, no bloco do jogador em foco.
pub fn logo(t: &Theme) -> String {
    if smooth(t) { hd_image(t, "logo") } else { format!("sample_linear: false; {}", image(t, "logo", "")) }
}

/// Patrocinadores de cada liga no mundo real, em 2026 (tools/make_sponsors.ps1).
const SPONSORS: &str = include_str!("sponsors.tsv");

pub fn sponsor_count(t: &Theme) -> usize {
    if !Part::Sponsors.on() {
        return 0;
    }
    SPONSORS.lines().filter_map(|l| l.split_once('\t')).find(|(id, _)| *id == t.id).map_or(0, |(_, brands)| brands.split(',').count())
}

/// O patrocinador `n` da liga, no lugar do logo do evento.
pub fn sponsor(t: &Theme, n: usize) -> String {
    let (linear, file) = if smooth(t) { (true, "sponsors_hd") } else { (false, "sponsors") };
    format!(r#"sample_linear: {linear}; source: "asset/{}/aseprite_resources/ui/{file}"; rect_tag: "{}_{n}";"#, crate::MOD_ID, t.id)
}

/// Símbolo liso no meio da barra. Ela já traz o pixelado: um pedaço de placa igual ao dela o cobre.
/// `reach` = até onde a barra vai, a partir do meio (ver `opening`).
pub fn draw_symbol(ctx: &mut StableClient<'_>, t: &Theme, reach: f32) {
    let root = "ingame.header.blue_bar.sb_symbol";
    let show = smooth(t) && reach > 0.0;
    ctx.ui_set_visible(root, show);
    if !show {
        return;
    }
    let half = reach.min(SYMBOL_W / 2.0);
    ctx.ui_set_properties(root, &format!("x: {}px; width: {}px; color: {};", 960.0 - half, half * 2.0, t.line));
    ctx.ui_set_properties(&format!("{root}.plate"), &format!("color: {};", plate(t.panel)));
    ctx.ui_set_visible(&format!("{root}.img"), reach >= SYMBOL_W / 2.0);
}

/// `x` da metade da barra do lado `s`, de largura `half`, com a ponta de fora a `reach` do meio da tela.
fn dye_x(s: usize, reach: f32, half: f32) -> f32 {
    if s == 0 { 960.0 - reach } else { 960.0 + reach - half }
}

/// A cor de cada time na barra aberta até `reach` do meio, com força de 0 a 1.
pub fn draw_dye(ctx: &mut StableClient<'_>, t: &Theme, reach: f32, k: f32) {
    // Nunca entra na placa do meio.
    let glow = (reach - 100.0).clamp(0.0, 332.0);
    for (s, side) in SIDES.iter().enumerate() {
        let root = format!("ingame.header.blue_bar.sb_dye_{side}");
        ctx.ui_set_visible(&root, reach > 0.0 && k > 0.0);
        ctx.ui_set_properties(&root, &format!("x: {}px;", dye_x(s, reach, t.width / 2.0)));
        ctx.ui_set_visible(&format!("{root}.body"), reach < t.width / 2.0);
        ctx.ui_set_properties(&format!("{root}.glow"), &format!("width: {glow}px;"));
        ctx.ui_set_properties(&format!("{root}.glow"), &format!("color: {}{:02x};", t.accent[s], (255.0 * k.clamp(0.0, 1.0) * tone(rgb(t.accent[s]))) as u8));
    }
}

/// Cor da placa do meio: a mesma conta do tools/make_bars.py.
fn plate(panel: &str) -> String {
    let c = |i: usize, black: f32| {
        let v = u8::from_str_radix(&panel[i..i + 2], 16).unwrap_or(0) as f32;
        (v + (black - v) * 0.45).round_ties_even() as u8
    };
    format!("#{:02x}{:02x}{:02x}ff", c(1, 6.0), c(3, 7.0), c(5, 11.0))
}

/// `theme=<id>` do config.ini, gravado pelo exe. Sem arquivo ou com id desconhecido: o primeiro.
pub fn theme_index(config: &str) -> usize {
    config
        .lines()
        .filter_map(|l| l.trim_start_matches('\u{feff}').split_once('='))
        .find(|(k, _)| k.trim() == "theme")
        .and_then(|(_, v)| THEMES.iter().position(|t| t.id == v.trim()))
        .unwrap_or(0)
}

/// Fonte 8-bit em qualquer visual, a não ser que o jogador a desligue no exe.
pub fn wants_pixel(config: &str) -> bool {
    !config.lines().filter_map(|l| l.trim_start_matches('\u{feff}').split_once('=')).any(|(k, v)| k.trim() == "pixel" && v.trim() == "0")
}

/// Azul e vermelho em toda partida, no lugar das cores dos times.
pub fn wants_sides(config: &str) -> bool {
    config.lines().filter_map(|l| l.trim_start_matches('\u{feff}').split_once('=')).any(|(k, v)| k.trim() == "sides" && v.trim() == "1")
}

/// Aplica propriedades e registra no log só o que o jogo recusou.
pub fn set(ctx: &mut StableClient<'_>, path: &str, props: &str) {
    if !ctx.ui_set_properties(path, props) {
        log_line(&format!("recusado {path}: {props}"));
    }
}

/// Posiciona um nó a `x` pixels da borda de fora do lado dele (espelha o vermelho).
pub fn place(ctx: &mut StableClient<'_>, path: &str, side: usize, r: (f32, f32, f32, f32), extra: &str) {
    set(ctx, path, &rect(side, r, extra));
}

fn rect(side: usize, (x, y, w, h): (f32, f32, f32, f32), extra: &str) -> String {
    let x = if side == 0 { x.round() } else { -x.round() };
    format!("anchor_x: {side}; pivot_x: {side}; anchor_y: 0; pivot_y: 0; x: {x}px; y: {y}px; width: {w}px; height: {h}px; {extra}")
}

/// O que as animações escreveram por último em cada nó: num quadro em que ele não muda, o jogo não é chamado.
/// Só para nós nossos, porque o jogo mexe nos dele. `forget` depois de escrever neles por outro caminho.
static DRAWN: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);

pub fn forget() {
    crate::lock(&DRAWN).clear();
}

/// true = `value` é diferente do último em `key`.
fn changed(key: &str, value: &str) -> bool {
    let mut drawn = crate::lock(&DRAWN);
    match drawn.get_mut(key) {
        Some(last) if last == value => return false,
        Some(last) => *last = value.into(),
        None => {
            drawn.insert(key.into(), value.into());
        }
    }
    true
}

/// `set` para usar a cada quadro.
pub fn put(ctx: &mut StableClient<'_>, path: &str, props: &str) {
    if changed(path, props) {
        set(ctx, path, props);
    }
}

/// `place` para usar a cada quadro.
pub fn put_at(ctx: &mut StableClient<'_>, path: &str, side: usize, r: (f32, f32, f32, f32), extra: &str) {
    put(ctx, path, &rect(side, r, extra));
}

/// `ui_set_text` para usar a cada quadro.
pub fn write(ctx: &mut StableClient<'_>, path: &str, text: &str) {
    if changed(&format!("{path} text"), text) {
        ctx.ui_set_text(path, text);
    }
}

/// `ui_set_visible` para usar a cada quadro.
pub fn show(ctx: &mut StableClient<'_>, path: &str, visible: bool) {
    if changed(&format!("{path} visible"), if visible { "1" } else { "0" }) {
        ctx.ui_set_visible(path, visible);
    }
}

/// Placar de abates e relógio: brancos em todas as transmissões.
const WHITE: &str = "#f4f4f4ff";
pub const ROW1: f32 = 40.0;
const STAT_Y: f32 = 4.0;
const KILL_Y: f32 = 3.0;
const LOGO_X: f32 = 26.0;
const LOGO_Y: f32 = 4.0;
const SUB_Y: f32 = 24.0;
/// Os sets do jogo são filhos do nome original, que fica 300 px acima da tela.
const SETS_Y: f32 = 303.0;
pub const HEIGHT: f32 = 66.0;
pub const NAME_X: f32 = 64.0;
/// Espaço do símbolo do meio da barra.
const SYMBOL_W: f32 = 80.0;
/// Caixa da vantagem, a partir do ícone do ouro.
const LEAD_X: f32 = 92.0;
const LEAD_W: f32 = 56.0;
/// Distância do ícone ao número.
const STAT_X: f32 = 28.0;

pub fn name_width(t: &Theme) -> f32 {
    138.0 + extra(t) * 0.7
}

/// Sobra de cada lado em relação à barra comum, de 900 px.
fn extra(t: &Theme) -> f32 {
    t.width / 2.0 - 450.0
}

fn tower_x(t: &Theme) -> f32 {
    204.0 + extra(t) * 0.75
}

fn gold_x(t: &Theme) -> f32 {
    266.0 + extra(t) * 0.8
}

/// O ouro fica um pouco para fora da coluna do Morgard, para a vantagem caber ao lado dele.
fn top_gold_x(t: &Theme) -> f32 {
    gold_x(t) - 14.0
}

/// `y` e altura do nome, que sobe quando há linha de baixo.
fn name_place(has_sub: bool) -> (f32, f32) {
    if has_sub { (1.0, 24.0) } else { (4.0, 32.0) }
}

/// O que cai no lugar na abertura: caminho, distância do meio até a borda de fora e `y` final.
pub fn pieces(t: &Theme, has_sub: [bool; 2]) -> Vec<(String, f32, f32)> {
    let half = t.width / 2.0;
    let h = "ingame.header";
    let mut all = vec![(format!("{h}.game_time"), 45.0, ROW1)];
    for (side, has_sub) in SIDES.iter().zip(has_sub) {
        all.extend([
            (format!("{h}.{side}_stat.kill"), 76.0 + extra(t) * 0.1, KILL_Y),
            (format!("{h}.{side}_stat.gold"), half - top_gold_x(t), STAT_Y),
            (format!("{h}.{side}_stat.morgard"), half - gold_x(t), ROW1),
            (format!("{h}.{side}_stat.tower"), half - tower_x(t), STAT_Y),
            (format!("{h}.{side}_stat.serpen"), half - tower_x(t), ROW1),
            (format!("{h}.sb_name_{side}"), half - NAME_X, name_place(has_sub).0),
            (format!("{h}.sb_sub_{side}"), half - NAME_X, SUB_Y),
            (format!("{h}.{side}_info.logo"), half - LOGO_X, LOGO_Y),
            (format!("{h}.{side}_info.team_name.sets"), half - 10.0, SETS_Y),
            (format!("{h}.sb_sets_{side}"), half - 9.0, crate::series::TOP),
        ]);
    }
    all
}

/// Cria os nós próprios do topo. A barra é filha do `blue_bar`, o primeiro nó do header, para
/// ser desenhada atrás de tudo.
pub fn spawn_header(ctx: &mut StableClient<'_>, mod_id: &str) {
    let ok = ctx.ui_spawn_source(
        "ingame.header.blue_bar",
        &format!(
            r#"sb_low:image {{ visible: false; height: {}px; sample_linear: false; ignore_event: true; source: "asset/{mod_id}/aseprite_resources/ui/bars"; rect_tag: "worlds"; }}"#,
            HEIGHT - ROW1
        ),
    );
    log_line(&format!("linha de baixo: {ok}"));
    let ok = ctx.ui_spawn_source(
        "ingame.header.blue_bar",
        &format!(
            r#"sb_bar:image {{ width: 900px; height: {HEIGHT}px; sample_linear: false; ignore_event: true; source: "asset/{mod_id}/aseprite_resources/ui/bars"; rect_tag: "worlds"; }}"#
        ),
    );
    log_line(&format!("barra: {ok}"));
    // Cor do time por cima da barra sem lados: o degradê, a faixa da ponta e a luz e a sombra dela.
    for side in SIDES {
        let ok = ctx.ui_spawn_source(
            "ingame.header.blue_bar",
            &format!(
                r##"sb_dye_{side}:empty {{ visible: false; ignore_event: true;
  #body:color {{ visible: false; ignore_event: true; }}
  #glow:image {{ sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/glow"; rect_tag: "worlds"; ignore_event: true; }}
  #tip:color {{ ignore_event: true; }} #light:color {{ color: #ffffff59; ignore_event: true; }} #dark:color {{ color: #06070b59; ignore_event: true; }} }}"##
            ),
        );
        log_line(&format!("cor do time {side}: {ok}"));
    }
    let ok = ctx.ui_spawn_source(
        "ingame.header.blue_bar",
        &format!(
            r##"sb_symbol:color {{ visible: false; y: 2px; height: 36px; color: #000000ff; ignore_event: true;
  #plate:color {{ y: 2px; width: 100%; height: 32px; color: #000000ff; ignore_event: true; }}
  #img:image {{ width: {SYMBOL_W}px; height: 34px; sample_linear: true; ignore_event: true; source: "asset/{mod_id}/aseprite_resources/ui/symbols_hd"; rect_tag: "worlds"; }} }}"##
        ),
    );
    log_line(&format!("simbolo: {ok}"));
    for side in SIDES {
        let ok = ctx.ui_spawn_source(
            &format!("ingame.header.{side}_info.logo"),
            &format!(r#"sb_white:image {{ visible: false; width: 100%; height: 100%; ignore_event: true; source: "asset/{mod_id}/aseprite_resources/ui/team_logos_white"; rect_tag: "0_0"; }}"#),
        );
        log_line(&format!("logo branco {side}: {ok}"));
        for (name, size) in [("name", 20), ("sub", 12)] {
            ctx.ui_spawn_source(
                "ingame.header",
                &format!(r#"sb_{name}_{side}:label {{ @"asset/base/style/main#bold_label"; size: {size}; align_y: Center; text: ""; ignore_event: true; }}"#),
            );
        }
        ctx.ui_spawn_source(
            "ingame.header",
            &format!(
                r##"sb_lead_{side}:empty {{ visible: false; ignore_event: true;
  #bg:color {{ width: 100%; height: 100%; color: #00000000; ignore_event: true; }}
  #t:label {{ @"asset/base/style/main#bold_label"; width: 100%; height: 100%; size: 11; align_x: Center; align_y: Center; text: ""; ignore_event: true; }} }}"##
            ),
        );
    }
}

pub fn apply_header(ctx: &mut StableClient<'_>, t: &Theme, mod_id: &str) {
    let h = "ingame.header";
    let bar_x = 960.0 - t.width / 2.0;
    let half = t.width / 2.0;
    let e = extra(t);
    set(ctx, h, "color: #00000000;");
    set(ctx, &format!("{h}.blue_bar"), "color: #00000000;");
    set(ctx, &format!("{h}.red_bar"), "color: #00000000;");
    set(
        ctx,
        &format!("{h}.blue_bar.sb_bar"),
        &format!(
            "x: {bar_x}px; y: 0px; width: {}px; height: {HEIGHT}px; {}",
            t.width,
            image(t, "bar", "")
        ),
    );
    ctx.ui_set_visible(&format!("{h}.blue_bar.sb_low"), false);
    if t.steps {
        set(ctx, &format!("{h}.blue_bar.sb_low"), &format!("x: {bar_x}px; width: {}px; {}", t.width, image(t, "bar", "_low")));
    }
    for (s, side) in SIDES.iter().enumerate() {
        let root = format!("{h}.blue_bar.sb_dye_{side}");
        // Sempre a partir da esquerda: o `blue_bar` do jogo tem 4 px, e ancorada à direita dele a cor ia parar no canto da tela.
        place(ctx, &root, 0, (dye_x(s, half, half), 0.0, half, ROW1), "");
        let tag = if s == 0 { "" } else { "_r" };
        // As mesmas posições do tools/make_bars.py, no dobro.
        let id = if t.dyed { t.id } else { "lec" };
        let glow = format!(r#"rect_tag: "{id}{tag}";"#);
        // Cobre o vão entre o recorte da barra e a linha de luz, na abertura.
        place(ctx, &format!("{root}.body"), s, (0.0, 2.0, 14.0, ROW1 - 4.0), &format!("color: {};", t.panel));
        place(ctx, &format!("{root}.glow"), s, (8.0, 4.0, 332.0, 32.0), &glow);
        place(ctx, &format!("{root}.tip"), s, (2.0, 2.0, 4.0, 36.0), &format!("color: {};", t.side[s]));
        place(ctx, &format!("{root}.light"), s, (2.0, 2.0, 4.0, 2.0), "");
        place(ctx, &format!("{root}.dark"), s, (2.0, 36.0, 4.0, 2.0), "");
    }
    draw_dye(ctx, t, half, if t.dyed { 1.0 } else { 0.0 });
    if smooth(t) {
        set(ctx, &format!("{h}.blue_bar.sb_symbol.img"), &hd_image(t, "symbol"));
    }
    draw_symbol(ctx, t, half);
    // O jogo volta a mostrar as espadas a cada quadro: ficam fora da tela.
    set(ctx, &format!("{h}.battle"), "y: -300px;");
    set(ctx, &format!("{h}.game_time"), &format!("y: {ROW1}px; width: 90px; height: 25px; color: #00000000;"));
    set(ctx, &format!("{h}.game_time.value"), &format!("color: {WHITE}; {}", title_font(20)));

    for (s, side) in SIDES.iter().enumerate() {
        let (near, far) = if s == 0 { ("Left", "Right") } else { ("Right", "Left") };
        let info = format!("{h}.{side}_info");
        place(ctx, &info, s, (bar_x, 0.0, half, HEIGHT), "");
        place(ctx, &format!("{info}.logo"), s, (LOGO_X, LOGO_Y, 32.0, 32.0), "");
        // O nome original sai da tela (o nosso usa a sigla), mas não some: os sets são filhos dele
        // e o EsportsNames lê o texto.
        place(ctx, &format!("{info}.team_name"), s, (0.0, -300.0, 300.0, 40.0), "");
        place(ctx, &format!("{info}.team_name.sets"), s, (10.0, SETS_Y, 8.0, 34.0), "child_type: TopToBottom { spacing: 2px; }");

        let stat = format!("{h}.{side}_stat");
        place(ctx, &stat, s, (bar_x, 0.0, half, HEIGHT), "");
        // Os ícones têm 9 pixels de altura e aparecem no dobro.
        for (name, x, y, icon, size, w) in [
            ("tower", tower_x(t), STAT_Y, 16.0, 24, 28.0),
            ("gold", top_gold_x(t), STAT_Y, 18.0, 24, 62.0),
            ("serpen", tower_x(t), ROW1, 22.0, 20, 28.0),
            ("morgard", gold_x(t), ROW1, 22.0, 20, 28.0),
        ] {
            let height = 25.0;
            place(ctx, &format!("{stat}.{name}"), s, (x, y, w + STAT_X, height), "");
            place(
                ctx,
                &format!("{stat}.{name}.icon"),
                s,
                (0.0, 2.0, icon, 18.0),
                &format!(
                    r#"color: {}; sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/icons"; rect_tag: "{name}";"#,
                    t.icon[s]
                ),
            );
            place(
                ctx,
                &format!("{stat}.{name}.value"),
                s,
                (STAT_X, 0.0, w, height),
                &format!("align_x: {near}; color: {}; {}", t.num[s], title_font(size)),
            );
        }
        place(
            ctx,
            &format!("{stat}.kill"),
            s,
            (half - 76.0 - e * 0.1, KILL_Y, 50.0, 35.0),
            &format!("align_x: {far}; color: {WHITE}; {}", title_font(36)),
        );

        // Aviso do Morgard: fora da tela, porque o powerplay.rs mostra o nosso.
        place(ctx, &format!("{h}.{side}_morgard_buff"), s, (bar_x - 220.0, -300.0, 210.0, 32.0), "");
        place(
            ctx,
            &format!("{h}.sb_lead_{side}"),
            s,
            (bar_x + top_gold_x(t) + LEAD_X, 6.0, LEAD_W, 22.0),
            "",
        );
        set(ctx, &format!("{h}.sb_lead_{side}.bg"), &format!("color: {};", t.lead_bg[s]));
        set(ctx, &format!("{h}.sb_lead_{side}.t"), &format!("color: {};", t.lead[s]));
    }
}

/// Vantagem de ouro do lado `s`, na caixa ao lado do ouro dele.
pub fn write_lead(ctx: &mut StableClient<'_>, s: usize, text: &str) {
    let path = format!("ingame.header.sb_lead_{}.t", SIDES[s]);
    let size = lead_size(current(true), text);
    set(ctx, &path, &format!("height: {}px; {}", crisp(size, 22.0), title_font(size)));
    ctx.ui_set_text(&path, text);
}

/// Na 8-bit cada letra tem metade do tamanho: "+2.8K" cabe em 20, "+12.4K" não.
fn lead_size(face: Option<&Face>, text: &str) -> u32 {
    if face.is_none() && text.len() <= 5 { 20 } else { fit_in(face, text, LEAD_W - 2.0, 20).0 }
}

/// Nome (sigla ou nome inteiro) e linha de baixo (liga e seed, se houver).
pub fn write_name(ctx: &mut StableClient<'_>, t: &Theme, s: usize, name: &str, sub: &str) {
    let bar_x = 960.0 - t.width / 2.0;
    let w = name_width(t);
    let side = SIDES[s];
    let align = if s == 0 { "Left" } else { "Right" };
    let (y, h) = name_place(!sub.is_empty());
    let (size, name) = fit_in(current(true), name, w, 24);
    let path = format!("ingame.header.sb_name_{side}");
    place(ctx, &path, s, (bar_x + NAME_X, y, w, crisp(size, h)), &format!("align_x: {align}; color: {}; {}", t.tag[s], title_font(size)));
    ctx.ui_set_text(&path, &name);
    let path = format!("ingame.header.sb_sub_{side}");
    let (size, sub) = fit(sub, w, 12);
    place(ctx, &path, s, (bar_x + NAME_X, SUB_Y, w, 14.0), &format!("align_x: {align}; color: #c8cad6ff; {}", font(size)));
    ctx.ui_set_text(&path, &sub);
}

/// Largura do texto em letras de meia altura, por estimativa: as da fonte pixelada têm metade do
/// tamanho dela; as largas e as orientais, mais.
fn text_width(face: Option<&Face>, text: &str, size: u32) -> f32 {
    let wide = face.map_or(1.0, |f| f.wide);
    let em: f32 = text.chars().map(|c| if c >= '\u{1100}' {
        // As orientais vêm da Noto em qualquer visual.
        wide.max(1.0)
    } else if ('\u{e31}'..='\u{e4e}').contains(&c) && !('\u{e32}'..='\u{e33}').contains(&c) && !('\u{e3f}'..='\u{e46}').contains(&c) {
        // Sinais tailandeses, em cima ou embaixo da letra.
        0.0
    } else if c >= '\u{370}' {
        // Cirílico e tailandês: também da Noto, fora da 8-bit.
        if face.is_some() { 0.7 } else { 0.6 }
    } else if "MWmw@%".contains(c) { 0.85 * wide } else { 0.55 * wide }).sum();
    em * pixels(face, size) as f32
}

/// Maior tamanho até `max` em que o texto cabe em uma linha. Se nem no menor couber, corta com "...".
pub fn fit(text: &str, width: f32, max: u32) -> (u32, String) {
    fit_in(current(false), text, width, max)
}

/// O mesmo, com a fonte do topo.
pub fn fit_title(text: &str, width: f32, max: u32) -> (u32, String) {
    fit_in(current(true), text, width, max)
}

/// O mesmo, com a `narrow_font`.
pub fn fit_narrow(text: &str, width: f32, max: u32) -> (u32, String) {
    fit_in(current(false).and_then(|_| face("barlow_condensed")), text, width, max)
}

pub(crate) fn fit_in(face: Option<&Face>, text: &str, width: f32, max: u32) -> (u32, String) {
    // As lisas ficam boas em qualquer tamanho.
    for size in (10..=max).rev().filter(|s| face.is_some() || [36, 24, 20, 12, 10].contains(s)) {
        if text_width(face, text, size) <= width {
            return (size, text.to_string());
        }
    }
    let mut cut: Vec<char> = text.chars().collect();
    while !cut.is_empty() && text_width(face, &(cut.iter().collect::<String>() + "..."), 10) > width {
        cut.pop();
    }
    (10, cut.into_iter().collect::<String>().trim_end().to_string() + "...")
}

/// "T1 LCK #3" com o time "T1" = ("T1", "LCK #3"). A sigla, se houver, substitui o nome.
pub fn split_name(label: &str, team: Option<&str>, tag: Option<&str>) -> (String, String) {
    let label = label.trim();
    // Em copas o jogo escreve "<time> <liga> #<seed>". Sem saber o time, corta nas duas últimas partes.
    let seed = || {
        let (head, seed) = label.rsplit_once(char::is_whitespace)?;
        seed.strip_prefix('#')?.parse::<u32>().ok()?;
        let (name, _) = head.trim_end().rsplit_once(char::is_whitespace)?;
        Some(&label[name.len()..])
    };
    let (base, sub) = match team.and_then(|t| label.strip_prefix(t)).or_else(seed) {
        Some(rest) => (&label[..label.len() - rest.len()], rest.trim()),
        None => (label, ""),
    };
    // O jogo deixa espaço duplo entre a liga e o seed.
    let sub = sub.split_whitespace().collect::<Vec<_>>().join(" ");
    (tag.unwrap_or(base).trim().to_string(), sub)
}

/// "24.9K" = 24900.
pub fn parse_gold(s: &str) -> Option<f32> {
    let s = s.trim();
    match s.strip_suffix(['K', 'k']) {
        Some(n) => n.trim().parse::<f32>().ok().map(|v| v * 1000.0),
        None => s.parse().ok(),
    }
}

/// Lado na frente em ouro e o texto da vantagem ("+2.8K").
pub fn gold_lead(blue: &str, red: &str) -> Option<(usize, String)> {
    let diff = parse_gold(blue)? - parse_gold(red)?;
    // O placar só mostra centenas: menos que isso é arredondamento.
    (diff.abs() >= 99.0).then(|| (usize::from(diff < 0.0), format!("+{:.1}K", diff.abs() / 1000.0)))
}

/// Painéis de rotas da visão ampla e da normal.
const PANELS: [&str; 2] = ["ingame.wide_data.player_info", "ingame.player_info"];

/// Cor de fundo dos campeões nos dois painéis de rotas. false = as linhas ainda não existem.
pub fn paint_rows(ctx: &mut StableClient<'_>, t: &Theme) -> bool {
    if !PANELS.iter().all(|p| ctx.ui_exists(&format!("{p}.support.red_player.champion"))) {
        return false;
    }
    for p in PANELS {
        for lane in LANES {
            for (s, side) in SIDES.iter().enumerate() {
                set(ctx, &format!("{p}.{lane}.{side}_player.champion"), &format!("color: {};", t.side[s]));
            }
        }
    }
    true
}

/// Diferença de ouro de cada rota: número e seta na cor do time que está na frente. O jogo pinta o dele sempre de azul ou vermelho, o que
/// confundia com as cores dos times: ele sai da tela, mas continua dizendo o valor e, pela seta visível, quem está na frente.
pub fn draw_diffs(ctx: &mut StableClient<'_>, t: &Theme) {
    for p in PANELS {
        if !ctx.ui_visible(p).unwrap_or(false) {
            continue;
        }
        for lane in LANES {
            let diff = format!("{p}.{lane}.diff");
            let (game, own) = (format!("{diff}.gold_diff"), format!("{diff}.sb_diff"));
            let (Some(area), Some(text)) = (ctx.ui_node_rect(&diff).filter(|r| r.2 > 0.0), ctx.ui_text(&game)) else { continue };
            if !ctx.ui_exists(&own) {
                let arrow = |side: &str, anchor: usize| {
                    format!(
                        r#"#{side}:image {{ anchor_x: {anchor}; pivot_x: {}; anchor_y: 0.5; pivot_y: 0.5; y: 0.5px; width: 8px; height: 14px; visible: false; sample_linear: false; source: "asset/{}/aseprite_resources/ui/icons"; rect_tag: "up_{side}"; ignore_event: true; }}"#,
                        1 - anchor,
                        crate::MOD_ID
                    )
                };
                let source = format!(
                    r#"sb_diff:label {{ @"asset/base/style/main#bold_label"; align_x: Center; align_y: Center; text: ""; ignore_event: true; {} {} }}"#,
                    arrow("blue", 0),
                    arrow("red", 1)
                );
                // Sem o nosso, o do jogo fica onde está.
                if !ctx.ui_spawn_source(&diff, &source) {
                    log_line(&format!("diferenca de ouro recusada em {diff}"));
                    continue;
                }
                set(ctx, &game, "y: -3000px;");
            }
            let ahead = leader(SIDES.map(|side| ctx.ui_visible(&format!("{game}.{side}_up")).unwrap_or(false)));
            let color = ahead.map_or("#c8cad6ff".into(), |s| readable(t.accent[s]));
            let (x, y, w, h) = recenter(area, area, 60.0);
            put(ctx, &own, &format!("x: {x}px; y: {y}px; width: {w}px; height: {h}px; color: {color}; {}", font(20)));
            write(ctx, &own, &text);
            for (s, side) in SIDES.iter().enumerate() {
                put(ctx, &format!("{own}.{side}"), &format!("color: {color};"));
                show(ctx, &format!("{own}.{side}"), ahead == Some(s));
            }
        }
    }
}

/// Lado da única seta visível. Nenhuma, ou as duas = empate.
fn leader(arrows: [bool; 2]) -> Option<usize> {
    (arrows[0] != arrows[1]).then_some(usize::from(arrows[1]))
}

/// Itens da visão ampla em quadrados escuros com moldura. O jogo cria os quadrados depois do painel:
/// `painted` guarda quantos cada jogador tinha. true = algum mudou.
pub fn paint_items(ctx: &mut StableClient<'_>, t: &Theme, painted: &mut [[usize; 5]; 2]) -> bool {
    let mut changed = false;
    for (s, side) in SIDES.iter().enumerate() {
        for (l, lane) in LANES.iter().enumerate() {
            let items = format!("ingame.wide_data.player_info.{lane}.{side}_player.items");
            let slots = ctx.ui_child_names(&items);
            if slots.len() == painted[s][l] {
                continue;
            }
            painted[s][l] = slots.len();
            changed = true;
            for slot in slots {
                if ctx.ui_exists(&format!("{items}.{slot}.bg")) {
                    set(ctx, &format!("{items}.{slot}"), &format!("color: {};", t.line));
                    set(ctx, &format!("{items}.{slot}.bg"), "color: #0b0c12ff;");
                }
            }
        }
    }
    changed
}

/// Fonte pixelada nos números do painel de rotas, com cada label no pixel inteiro. O mod de 6 itens
/// muda as posições: parte das medidas da tela. false = o painel ainda não foi montado.
pub fn pixel_rows(ctx: &mut StableClient<'_>) -> bool {
    let p = "ingame.wide_data.player_info";
    let mut moves = Vec::new();
    for lane in LANES {
        let row = format!("{p}.{lane}");
        let labels = [("blue_player", "kda", 90.0), ("red_player", "kda", 90.0), ("blue_player.cs", "value", 62.0), ("red_player.cs", "value", 62.0)];
        for (parent, label, w) in labels {
            let parent = format!("{row}.{parent}");
            let path = format!("{parent}.{label}");
            match (ctx.ui_node_rect(&parent), ctx.ui_node_rect(&path)) {
                (Some(a), Some(b)) if a.2 > 0.0 && b.2 > 0.0 => moves.push((path, recenter(a, b, w))),
                _ => return false,
            }
        }
    }
    for (path, (x, y, w, h)) in moves {
        set(
            ctx,
            &path,
            &format!("anchor_x: 0; pivot_x: 0; anchor_y: 0; pivot_y: 0; x: {x}px; y: {y}px; width: {w}px; height: {h}px; {}", font(20)),
        );
    }
    true
}

type Rect = (f32, f32, f32, f32);

/// Posição, dentro de `parent`, de um label de largura `w` com o mesmo centro de `label`, começando
/// em um pixel inteiro da tela.
fn recenter(parent: Rect, label: Rect, w: f32) -> Rect {
    let h = 29.0;
    let x = (label.0 + (label.2 - w) / 2.0).round();
    let y = (label.1 + (label.3 - h) / 2.0).round();
    (x - parent.0, y - parent.1, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_is_complete() {
        let table = include_str!("themes.tsv");
        let themes = parse(table);
        assert_eq!((themes.len(), table.lines().count() - 1), (11, 11));
        let bars = include_str!("../aseprite_resources/ui/bars#data.sprite_sheet");
        let logos = include_str!("../aseprite_resources/ui/logos#data.sprite_sheet");
        let hd = [include_str!("../aseprite_resources/ui/logos_hd#data.sprite_sheet"), include_str!("../aseprite_resources/ui/symbols_hd#data.sprite_sheet")];
        assert_eq!(plate("#ffffffff"), "#8f8f91ff");
        for t in &themes {
            assert!(hd.iter().all(|i| i.contains(&format!("\"{}\"", t.id))), "{}", t.id);
            let tag = format!("\"{}\"", t.id);
            assert!([format!("_{}", crate::opening::STEPS), "_low".into()].iter().all(|p| bars.contains(&format!("\"{}{p}\"", t.id))));
            assert!(bars.contains(&tag) && logos.contains(&tag), "sem imagem: {}", t.id);
            // Não encosta nos botões de tempo do jogo, que vão até x=301.
            assert!(960.0 - t.width / 2.0 >= 305.0, "{}", t.id);
            // Nome, torres e ouro não se sobrepõem.
            let e = extra(t);
            assert!(NAME_X + name_width(t) <= 204.0 + e * 0.75);
            // A torre com um dígito, o ouro, a vantagem e a placa do meio.
            assert!(tower_x(t) + STAT_X + 14.0 <= top_gold_x(t) && LEAD_X >= STAT_X + 62.0);
            assert!(top_gold_x(t) + LEAD_X + LEAD_W <= t.width / 2.0 - 88.0, "{}", t.id);
        }
    }

    #[test]
    fn every_sponsor_has_an_image() {
        let brands = include_str!("../aseprite_resources/ui/brands#data.sprite_sheet");
        let sheets = [include_str!("../aseprite_resources/ui/sponsors#data.sprite_sheet"), include_str!("../aseprite_resources/ui/sponsors_hd#data.sprite_sheet")];
        let themes = parse(include_str!("themes.tsv"));
        for t in &themes {
            assert_eq!([0, 1].map(|n| brands.contains(&format!("\"{}_{n}\"", t.id))), [0, 1].map(|n| sponsor_count(t) > n));
            assert!((0..sponsor_count(t)).all(|n| sheets.iter().all(|s| s.contains(&format!("\"{}_{n}\"", t.id)))), "{}", t.id);
        }
        let with = themes.iter().filter(|t| sponsor_count(t) > 0).count();
        assert_eq!((with, sponsor_count(&themes[0])), (SPONSORS.lines().count(), 0));
    }

    #[test]
    fn each_side_of_the_bar_gets_its_color() {
        assert_eq!((dye_x(0, 650.0, 650.0), dye_x(1, 650.0, 650.0)), (310.0, 960.0));
        // Na abertura, as duas pontas de fora andam juntas.
        assert_eq!((dye_x(0, 100.0, 650.0), dye_x(1, 100.0, 650.0) + 650.0), (860.0, 1060.0));
    }

    #[test]
    fn gold_lead_is_large() {
        assert_eq!((lead_size(None, "+2.8K"), lead_size(None, "+12.4K")), (20, 12));
        assert!(lead_size(face("bebas_neue"), "+12.4K") >= 18);
        assert_eq!((readable("#f0404f"), readable("#000000")), ("#f0404fff".into(), "#696969ff".into()));
    }

    #[test]
    fn the_visible_arrow_is_the_leader() {
        assert_eq!([[true, false], [false, true], [false, false], [true, true]].map(leader), [Some(0), Some(1), None, None]);
    }

    #[test]
    fn still_nodes_are_written_once() {
        assert!(changed("teste.a", "x: 1px;") && !changed("teste.a", "x: 1px;"));
        assert!(changed("teste.a", "x: 2px;") && changed("teste.b", "x: 2px;") && changed("teste.a", "x: 1px;"));
    }

    #[test]
    fn labels_land_on_whole_pixels() {
        assert_eq!((crisp(20, 22.0), crisp(24, 25.0), crisp(36, 34.0)), (23.0, 25.0, 35.0));
        assert_eq!((crisp(10, 14.0), crisp(12, 11.0)), (14.0, 12.0));
        // KDA do jogo puro (68x28 em x=104) dentro de um jogador em 626,851.
        let (x, y, w, _) = recenter((626.0, 851.0, 272.0, 30.0), (730.0, 852.0, 68.0, 28.0), 90.0);
        assert_eq!((x, w), (93.0, 90.0));
        assert_eq!((y + 851.0).fract(), 0.0);
    }

    #[test]
    fn fonts_are_in_the_mod() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("font");
        for f in FACES.iter().map(|f| f.name).chain(["pixel10", "pixel12"]) {
            let set = std::fs::read_to_string(root.join(format!("set/{f}.font_set"))).unwrap();
            let file = f.replace("pixel", "fusion_pixel_");
            assert!(set.contains(&format!("\"asset/{}/font/{file}\"", crate::MOD_ID)) && root.join(format!("{file}.ttf")).exists(), "{f}");
        }
        assert!(font_of(None, 24).contains("size: 24;") && font_of(None, 24).contains("pixel12"));
        assert!(font_of(face("encode_expanded"), 20).contains("size: 14;"));
        assert_eq!(pixels(face("encode_expanded"), 10), 10);
        assert!(wants_pixel("") && wants_pixel("theme=lck\r\npixel=1\r\n") && !wants_pixel("theme=lck\r\npixel=0\r\n"));
        assert!(!wants_sides("") && !wants_sides("sides=0") && wants_sides("theme=lck\r\nsides=1\r\n"));
    }

    #[test]
    fn old_custom_themes_get_default_fonts() {
        let old: String = include_str!("themes.tsv").lines().take(2).map(|l| l.split('\t').take(21).collect::<Vec<_>>().join("\t") + "\n").collect();
        let themes = parse(old.leak());
        assert_eq!(themes[0].fonts.map(|f| f.name), DEFAULT_FONTS);
        assert!(parse(include_str!("themes.tsv").replace("barlow", "arial").leak()).len() < 11);
    }

    #[test]
    fn config_picks_theme() {
        assert_eq!(THEMES[theme_index("\u{feff}theme = lck\r\n")].id, "lck");
        assert_eq!(theme_index(""), 0);
        assert_eq!(theme_index("theme=nada"), 0);
    }

    #[test]
    fn custom_themes_need_valid_colors_and_image() {
        let row = include_str!("themes.tsv").lines().nth(1).unwrap().strip_prefix("scrim").unwrap();
        let text = format!(
            "C:\\ui\r\nuser_1{row}\r\nuser_2{}\r\nuser_3{row}\r\nuser_x{row}\r\nworlds{row}\r\nuser_4\tcurta\r\n",
            row.replace("#5b73ffff", "#5bé3fff")
        );
        let themes = parse_custom(text.leak(), |dir, id| dir == "C:\\ui" && id != "user_3");
        assert_eq!(themes.iter().map(|t| t.id).collect::<Vec<_>>(), ["user_1"]);
        assert!(image(&themes[0], "bar", "_3").ends_with(r#"ui/user_1"; rect_tag: "bar_3";"#));
        assert!(image(&parse(include_str!("themes.tsv"))[0], "logo", "").ends_with(r#"ui/logos"; rect_tag: "scrim";"#));
        assert!(parse_custom("", |_, _| true).is_empty());
    }

    #[test]
    fn names_and_gold() {
        let s = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(split_name("T1", Some("T1"), None), s("T1", ""));
        assert_eq!(split_name("KaBuM! IDL  #6", Some("KaBuM! IDL"), Some("KBM")), s("KBM", "#6"));
        assert_eq!(split_name("MAWAI Esports CBLOL #3", Some("MAWAI Esports"), None), s("MAWAI Esports", "CBLOL #3"));
        assert_eq!(split_name("Time X", None, None), s("Time X", ""));
        assert_eq!(gold_lead("38.0K", "35.2K"), Some((0, "+2.8K".into())));
        assert_eq!(gold_lead("980", "1.3K"), Some((1, "+0.3K".into())));
        assert_eq!(gold_lead("1.3K", "1.3K"), None);
        assert_eq!(gold_lead("?", "1.3K"), None);
        // Copas, sem o EsportsNames.
        assert_eq!(split_name("Hanwha Life Esports LCK #2", None, None), s("Hanwha Life Esports", "LCK #2"));
        assert_eq!(split_name("T1 LCK #1", None, Some("T1")), s("T1", "LCK #1"));
    }

    #[test]
    fn long_names_never_leave_their_space() {
        let w = 146.0;
        assert_eq!(fit("T1", w, 24), (24, "T1".into()));
        assert_eq!(fit("LCK #1", w, 12), (12, "LCK #1".into()));
        for name in ["Hanwha Life Esports", "Movistar KOI", "Team Secret Whales", "Anyone's Legend", "MMMMMMMMMMMMMMMMMMMMMMMMM", "Um Time Com Nome Realmente Muito Comprido", "한화생명 이스포츠 챌린저스"] {
            let (size, text) = fit(name, w, 24);
            assert!(text_width(None, &text, size) <= w, "{name}: {size} {text}");
            for f in &FACES {
                let (size, text) = fit_in(Some(f), name, w, 24);
                assert!(text_width(Some(f), &text, size) <= w, "{} {name}: {size} {text}", f.name);
            }
        }
        assert_eq!(fit("Hanwha Life Esports", w, 24).1, "Hanwha Life Esports");
    }
}
