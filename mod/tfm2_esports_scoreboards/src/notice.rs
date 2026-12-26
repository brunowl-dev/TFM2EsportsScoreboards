//! Aviso de Morgard ou Serpen morto: um por placar (pedido do autor), cada um com arte, lugar e entrada próprios, sempre a partir do
//! lado do time que matou. O painel sai de trás da barra em tiras (o jogo não recorta nem gira imagens), o monstro vira pedra, uma
//! linha atravessa o painel e o pinta na cor do time, e um raio de luz corre no contorno dele e muda a cor da moldura. O Worlds fica
//! com o aviso original (`classic`). Depois da morte do Morgard, entra o Power Play. A arte vem do tools/make_notices.py.
//!
//! `frame` faz a conta inteira de um quadro sem chamar o jogo: o tools/make_notice_preview.py mostra os avisos com ela.

use std::f32::consts::PI;
use std::sync::{LazyLock, Mutex};

use mod_api_stable::StableClient;

use crate::lang::say;
use crate::slain::{self, Monster, BEAM, SOFT, TRAIL};
use crate::theme::{self, crisp, font, put, put_at, set, show, title_font, Theme};
use crate::{buff, lock, log_line, SIDES};

/// Filha do `blue_bar`, criada antes da barra: fica atrás dela.
const ROOT: &str = "ingame.header.blue_bar.sb_notice";
/// O palco: a largura da barra, da linha de cima dela até antes da lista de abates do jogo (`ingame.kills`, y=141), que não pode ser
/// movida nem coberta (pedidos do autor). Todo `x` daqui conta a partir da ponta do time que matou.
const W: f32 = 1300.0;
const Y: f32 = theme::ROW1;
const H: f32 = 98.0;
/// No meio, a linha de baixo da barra cobre o painel até aqui.
const UNDER: f32 = theme::HEIGHT - Y;
const STRIP: f32 = 26.0;
const STRIPS: usize = 25;
const PANEL: f32 = STRIP * STRIPS as f32;
/// Janela do monstro.
const FACE: f32 = 160.0;
/// Pedacinhos que cada aviso anima do seu jeito.
const BITS: usize = 24;

/// Momentos, em segundos: o monstro aparece, o símbolo da liga dá lugar aos textos, o monstro morre, o buff entra no lugar do
/// título, e o painel vai embora.
const APPEAR: f32 = 0.55;
const NAMES: f32 = 1.05;
const DIE: f32 = 1.3;
const SWEEP: f32 = 0.9;
/// O raio do contorno sai com a linha no meio do caminho e fecha a volta depois dela.
const RAY: f32 = 0.3;
const RAY_TIME: f32 = 1.0;
/// Pedaços do raio, no total.
const DOTS: usize = 40;
const SWAP: f32 = 3.5;
const LEAVE: f32 = 5.3;
pub const TIME: f32 = 5.9;
const IDLE_FRAME: f32 = 0.16;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Style {
    Worlds,
    Msi,
    Lck,
    Lpl,
    Lec,
    Lcs,
    Lcp,
    Cblol,
    West,
    East,
    Scrim,
}

#[derive(Clone, Copy, PartialEq)]
enum Place {
    /// Da ponta do time até o meio.
    Side,
    /// No meio da tela, com o monstro do lado do time.
    Middle,
    /// No meio, com o monstro no centro e os textos dos dois lados.
    Core,
    /// A caixa do aviso original.
    Box,
    /// Um cartão em cada ponta.
    Tips,
}

impl Style {
    fn of(id: &str) -> Style {
        match id {
            "worlds" => Style::Worlds,
            "msi" => Style::Msi,
            "lck" => Style::Lck,
            "lpl" => Style::Lpl,
            "lec" => Style::Lec,
            "lcs" => Style::Lcs,
            "lcp" => Style::Lcp,
            "cblol" => Style::Cblol,
            "chwest" => Style::West,
            "cheast" => Style::East,
            _ => Style::Scrim,
        }
    }

    fn place(self) -> Place {
        match self {
            Style::Worlds => Place::Box,
            Style::Lck | Style::Cblol => Place::Core,
            Style::Lcs | Style::West => Place::Middle,
            Style::Lpl => Place::Tips,
            _ => Place::Side,
        }
    }

    fn strips(self) -> usize {
        if self == Style::Worlds { 0 } else { STRIPS }
    }
}

impl Place {
    /// `x` da tira `k` parada.
    fn home(self, k: usize) -> f32 {
        let x = k as f32 * STRIP;
        match self {
            Place::Side | Place::Box => x,
            Place::Middle | Place::Core => x + PANEL / 2.0,
            Place::Tips => if k < 13 { x } else { x + W - PANEL },
        }
    }

    fn window(self) -> f32 {
        match self {
            // O painel para onde a linha de baixo da barra acaba.
            Place::Middle => PANEL / 2.0 + 16.0,
            Place::Core => PANEL / 2.0 + 244.0,
            _ => 0.0,
        }
    }

    /// A janela fica embaixo do meio da barra, com menos altura.
    fn low(self) -> bool {
        matches!(self, Place::Middle | Place::Core)
    }
}

/// Alinhamento dos textos, a partir da ponta do time.
#[derive(Clone, Copy)]
enum Align {
    Near,
    Center,
    Far,
}

/// Um texto parado: retângulo, tamanho máximo e alinhamento.
type Slot = ((f32, f32, f32, f32), u32, Align);

/// Nome do time, título e as linhas do buff. Quando o buff ocupa o lugar do título, o título sai.
fn slots(place: Place) -> (Slot, Slot, Vec<Slot>) {
    let start = place.window() + FACE + if place == Place::Middle { 8.0 } else { 10.0 };
    match place {
        Place::Side | Place::Middle => {
            let line = ((start, 62.0, 468.0, 25.0), 20, Align::Near);
            (((start, 27.0, 440.0, 36.0), 36, Align::Near), line, vec![line])
        }
        Place::Core => {
            // 196: o texto acaba antes dos recortes das pontas.
            let (left, right, w) = (PANEL / 2.0 + 38.0, start, 196.0);
            let half = |x, align| ((x, 61.0, w, 25.0), 20, align);
            (((left, 28.0, w, 33.0), 36, Align::Far), ((right, 28.0, w, 33.0), 24, Align::Near), vec![half(left, Align::Far), half(right, Align::Near)])
        }
        Place::Box => {
            let x = BOX_X + 118.0;
            (((x, 4.0, BOX_W - 132.0, 23.0), 24, Align::Near), ((x, 26.0, BOX_W - 132.0, 21.0), 20, Align::Near), vec![((BOX_X + 38.0, 4.0, BOX_W - 48.0, 18.0), 20, Align::Center)])
        }
        Place::Tips => {
            let (x, w) = (W - 300.0, 284.0);
            (((x, 6.0, w, 34.0), 36, Align::Center), ((x, 48.0, w, 25.0), 20, Align::Center), vec![((x, 40.0, w, 23.0), 20, Align::Center), ((x, 64.0, w, 23.0), 20, Align::Center)])
        }
    }
}

/// Divide o texto do buff em `n` linhas, na vírgula mais perto do meio.
fn split(text: &str, n: usize) -> Vec<String> {
    let cut = text.match_indices(", ").map(|(i, _)| i).min_by_key(|i| (2 * i).abs_diff(text.len()));
    match cut {
        Some(i) if n == 2 => vec![text[..i].into(), text[i + 2..].into()],
        _ => vec![text.into()],
    }
}

/// O que não muda durante um aviso.
struct Scene {
    style: Style,
    /// Id das imagens: o do visual, ou `user`.
    art: &'static str,
    monster: Monster,
    s: usize,
    /// Cor do painel e da moldura, só para o do jogador.
    base: [&'static str; 2],
    accent: &'static str,
    /// Texto e tamanho de cada um.
    name: (u32, String),
    title: (u32, String),
    buff: Vec<(u32, String)>,
    logo: bool,
    symbol: bool,
    /// Contornos por onde o raio corre, no palco.
    paths: Vec<Vec<(f32, f32)>>,
}

impl Scene {
    fn new(t: &Theme, monster: Monster, s: usize, name: &str, buff: &str) -> Scene {
        let style = Style::of(t.id);
        let (a, b, lines) = slots(style.place());
        let title = say(monster.look().title);
        // Nos lugares apertados, sempre a condensada.
        let narrow = style.place() == Place::Core;
        let fit = |text: &str, w, size, big: bool| if narrow { theme::fit_narrow(text, w, size) } else if big { theme::fit_title(text, w, size) } else { theme::fit(text, w, size) };
        Scene {
            style,
            art: if style == Style::Scrim && t.id != "scrim" { "user" } else { t.id },
            monster,
            s,
            base: [t.panel, t.line],
            accent: t.accent[s],
            name: fit(name, a.0 .2, a.1, true),
            title: fit(title, b.0 .2, b.1, true),
            buff: if buff.is_empty() { Vec::new() } else { split(buff, lines.len()).iter().zip(&lines).map(|(text, l)| fit(text, l.0 .2, l.1, false)).collect() },
            logo: false,
            symbol: t.hd && style != Style::Worlds,
            paths: paths(style),
        }
    }
}

/// Por onde o raio corre, um ponto a cada pixel do desenho (tools/make_notices.py): da ponta do time até a outra; do meio para as
/// duas pontas nos simétricos; e em volta de cada cartão.
fn paths(style: Style) -> Vec<Vec<(f32, f32)>> {
    let id = format!("{style:?}").to_lowercase();
    let Some(line) = include_str!("notices.tsv").lines().find_map(|l| l.strip_prefix(&format!("{id}\t"))) else { return Vec::new() };
    let place = style.place();
    let mut all: Vec<Vec<(f32, f32)>> = line
        .split('\t')
        .enumerate()
        .map(|(card, path)| {
            let left = if card == 1 { place.home(STRIPS - 1) - (PANEL - STRIP) } else { place.home(0) };
            path.split(' ').filter_map(|p| p.split_once(',')).filter_map(|(x, y)| Some((left + x.parse::<f32>().ok()?, y.parse().ok()?))).collect()
        })
        .collect();
    if place == Place::Core {
        let half = all[0].len() / 2;
        let far = all[0].split_off(half);
        all[0].reverse();
        all.push(far);
    }
    all
}

/// Até onde o raio andou num contorno de `points` pontos. No fim, o rastro inteiro já saiu.
fn head(k: f32, points: usize, dots: usize) -> f32 {
    smooth(k) * (points + dots * 2) as f32
}

/// Um raio em todos os contornos: branco na ponta, na cor `hex` atrás, e sumindo.
fn ray(scene: &Scene, k: f32, hex: &str, all: &mut Vec<Draw>) {
    if k <= 0.0 || k >= 1.0 {
        return;
    }
    let dots = DOTS / scene.paths.len().max(1);
    for (p, path) in scene.paths.iter().enumerate() {
        let front = head(k, path.len(), dots) as usize;
        for i in 0..dots {
            let Some((x, y)) = front.checked_sub(i * 2).and_then(|n| path.get(n)) else { continue };
            let fade = 1.0 - i as f32 / dots as f32;
            all.push(Draw { node: format!("ray{}", p * dots + i), rect: (*x, *y, 4.0, 4.0), color: color(&theme::blend(hex, "#ffffff", fade * fade), fade), tag: None, text: None });
        }
    }
}

/// Como um nó fica num quadro.
#[derive(Clone, PartialEq, Debug)]
struct Draw {
    node: String,
    rect: (f32, f32, f32, f32),
    /// "#rrggbbaa".
    color: String,
    /// `rect_tag` das imagens que mudam.
    tag: Option<String>,
    /// Texto, propriedades da fonte e alinhamento ("Left", "Center" ou "Right").
    text: Option<(String, String, &'static str)>,
}

fn part(time: f32, from: f32, length: f32) -> f32 {
    ((time - from) / length).clamp(0.0, 1.0)
}

/// Rápido no começo, suave no fim.
fn out(k: f32) -> f32 {
    1.0 - (1.0 - k).powi(3)
}

/// Passa um pouco do lugar e volta.
fn over(k: f32) -> f32 {
    1.0 + 2.7 * (k - 1.0).powi(3) + 1.7 * (k - 1.0).powi(2)
}

fn smooth(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}

/// Sorteio fixo, de 0 a 1.
fn dice(n: usize) -> f32 {
    ((n as f32 * 12.9898).sin() * 43758.547).rem_euclid(1.0)
}

fn color(hex: &str, alpha: f32) -> String {
    format!("{}{:02x}", &hex[..7], (alpha.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Uma tira na entrada, no segundo `c`: quanto falta para o lugar dela e se aparece. Tudo parado em `APPEAR`. A saída é a entrada
/// de trás para a frente. Nunca desce do lugar: embaixo está a lista de abates.
fn strip(style: Style, k: usize, c: f32) -> (f32, f32, f32) {
    let (n, x) = (k as f32, k as f32 * STRIP);
    let mid = (n - 12.0).abs();
    let fall = |k: f32| -H * (1.0 - out(k));
    match style {
        Style::Worlds => (0.0, 0.0, 0.0),
        // Cinco lâminas voando do lado do time, a de longe primeiro.
        Style::Msi => {
            let k = out(part(c, (4 - k / 5) as f32 * 0.07, 0.26));
            (-(PANEL + 60.0) * (1.0 - k), 0.0, 1.0)
        }
        // Um V que cai com a ponta no meio.
        Style::Lck => (0.0, fall(part(c, mid * 0.02, 0.28)), 1.0),
        // Duas lanternas que caem e quicam, a do time primeiro.
        Style::Lpl => {
            let k = part(c, if k < 13 { 0.0 } else { 0.13 }, 0.4);
            let bounce = if k < 0.55 { 1.0 - (k / 0.55).powi(2) } else { 0.22 * (PI * (k - 0.55) / 0.45).sin() };
            (0.0, -H * bounce, 1.0)
        }
        // As barras de um equalizador.
        Style::Lec => {
            let k = part(c, 0.0, 0.54);
            let beat = 46.0 * (c * 17.0 + n * 1.9).sin().abs() * (1.0 - k);
            (0.0, (fall(part(c, dice(k as usize + 3) * 0.1, 0.2)) - beat).max(-H), 1.0)
        }
        // Entra de uma vez, passa do ponto e volta.
        Style::Lcs => (-(PANEL * 1.5) * (1.0 - over(part(c, 0.0, 0.45))), 0.0, 1.0),
        // Uma onda que vem do lado do time.
        Style::Lcp => {
            let k = part(c, n * 0.012, 0.25);
            (0.0, fall(k) * 0.999 - 26.0 * (PI * part(c, n * 0.012 + 0.08, 0.18)).sin(), 1.0)
        }
        // Pega fogo do meio para fora.
        Style::Cblol => {
            let k = part(c, mid * 0.022 + dice(k + 5) * 0.08, 0.2);
            (0.0, -34.0 * (1.0 - out(k)), if k > 0.0 && k < 1.0 { 0.4 + 0.6 * dice(k.to_bits() as usize % 97) } else { k })
        }
        // Um portão: cai fechado no meio e abre para os lados.
        Style::West => {
            let k = smooth(part(c, 0.2, 0.33));
            ((12.0 * STRIP - x) * (1.0 - k), fall(part(c, 0.0, 0.18)), 1.0)
        }
        // Um pergaminho que se desenrola.
        Style::East => (0.0, 0.0, if x < scroll(c) { 1.0 } else { 0.0 }),
        // Um monitor ligando.
        Style::Scrim => {
            let on = dice(k * 7 + 1) * 0.32;
            (0.0, 0.0, if c < on { 0.0 } else if c < on + 0.12 { [0.9, 0.2, 0.7, 0.35][(c * 40.0) as usize % 4] } else { 1.0 })
        }
    }
}

/// Até onde o pergaminho já abriu.
fn scroll(c: f32) -> f32 {
    PANEL * smooth(part(c, 0.0, 0.5))
}

/// O relógio da entrada: na saída, ele volta.
fn clock(time: f32) -> f32 {
    time.min((TIME - time) * APPEAR / (TIME - LEAVE)).clamp(0.0, APPEAR)
}

/// Quadro do monstro. None = já se desfez.
fn face(monster: Monster, size: &str, t: f32) -> Option<String> {
    let look = monster.look();
    let (id, (frames, each)) = (format!("{}{size}", look.id), look.dead);
    if t < DIE {
        return Some(format!("{id}_idle_{}", (t / IDLE_FRAME) as usize % 4));
    }
    let n = ((t - DIE) / each) as usize;
    (n < frames).then(|| format!("{id}_dead_{n}"))
}

/// Quando o monstro acaba de se desfazer e a cor do time começa a tomar o painel.
fn sweep_start(monster: Monster) -> f32 {
    let (frames, each) = monster.look().dead;
    DIE + frames as f32 * each
}

/// Um pedacinho: retângulo, cor e transparência.
type Bit = ((f32, f32, f32, f32), String, f32);

/// O enfeite de cada liga, atrás dos textos.
fn bit(scene: &Scene, i: usize, time: f32) -> Option<Bit> {
    let (n, a, b) = (i as f32, dice(i + 1), dice(i + 50));
    let stage = scene.style.place();
    let left = stage.home(0);
    let glow = part(time, APPEAR, 0.3) * part(LEAVE - time, 0.0, 0.2);
    let x = left + 8.0 + a * (PANEL - 24.0);
    // Sobe ou desce sem parar, cada um no seu tempo.
    let loops = |seconds: f32| ((time + b * seconds) / seconds).fract();
    let bit: Bit = match scene.style {
        // Riscos de velocidade.
        Style::Msi => {
            let k = loops(0.9 + a * 0.5);
            ((left + k * (PANEL - 90.0), 30.0 + (n * 11.0) % 62.0, 40.0 + 40.0 * b, 2.0), if i % 3 == 0 { "#ffffff" } else { scene.accent }.into(), (PI * k).sin() * 0.3 * glow)
        }
        // Luzes de palco que varrem os dois lados.
        Style::Lck if i < 8 => {
            let k = loops(2.4);
            ((left + 50.0 + (n * 83.0 + k * 60.0) % (PANEL - 120.0), 0.0, 6.0 + 8.0 * a, H - 4.0), "#a58bff".into(), (PI * k).sin() * 0.16 * glow)
        }
        // Faíscas vermelhas e douradas caindo das lanternas.
        Style::Lpl => {
            let k = loops(1.2 + a);
            let x = if i % 2 == 0 { a * 310.0 } else { W - 312.0 + a * 296.0 } + 6.0;
            ((x, 6.0 + k * 80.0, 2.0, 4.0), if i % 3 == 0 { "#ffcf6a" } else { "#ff5a46" }.into(), (1.0 - k) * 0.55 * glow)
        }
        // O equalizador continua tocando, baixinho.
        Style::Lec => {
            let tall = (6.0 + 34.0 * (time * (3.0 + 2.0 * a) + n * 1.3).sin().abs() * (0.4 + 0.6 * b)).round();
            ((left + 172.0 + n * 19.0, 88.0 - tall, 11.0, tall), "#2ee0c8".into(), 0.2 * glow)
        }
        // Três faixas que atravessam o painel junto com ele e na troca do texto.
        Style::Lcs if i < 3 => {
            let k = part(time, 0.3 + n * 0.06, 0.4).max(0.0) + part(time, SWAP - 0.2 + n * 0.06, 0.4);
            let k = if k > 1.0 { k - 1.0 } else { k };
            ((left + 6.0 + k * (PANEL - 90.0), 0.0, 26.0, H - 4.0), ["#e23c4c", "#ffffff", "#3f86e8"][i].into(), (PI * k).sin() * 0.5)
        }
        // Bolhas.
        Style::Lcp => {
            let (k, size) = (loops(1.8 + a), [2.0, 4.0, 6.0][i % 3]);
            ((x + (k * 7.0 + n).sin() * 8.0, H - 18.0 - k * 72.0, size, size), if i % 4 == 0 { "#ffb27a" } else { "#8fdcff" }.into(), (PI * k).sin() * 0.45 * glow)
        }
        // Brasas subindo das labaredas do desenho, e muitas quando pega fogo.
        Style::Cblol => {
            let burst = (1.0 - part(time, 0.3, 0.9)).max((PI * part(time, sweep_start(scene.monster), 0.9)).sin());
            let (k, size) = (loops(0.6 + 0.6 * a), [6.0, 4.0, 4.0, 2.0][i % 4]);
            let hot = if k < 0.25 { "#fff0a8" } else if k < 0.6 { "#ffa733" } else { "#ff5a1f" };
            let x = left + 46.0 + (n * 23.6 + a * 14.0) % 548.0 + (k * 8.0 + n).sin() * 5.0;
            ((x, H - 12.0 - k * (34.0 + 42.0 * b), size, size), hot.into(), (1.0 - k) * (0.5 + 0.5 * burst) * part(time, 0.1, 0.2) * part(LEAVE + 0.3 - time, 0.0, 0.3))
        }
        // Faíscas de metal quando o portão bate, e poeira depois.
        Style::West => {
            let k = part(time, 0.5, 0.6 + 0.4 * a);
            let from = if i % 2 == 0 { left + 6.0 } else { left + PANEL - 12.0 };
            let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
            ((from + dir * k * (30.0 + 150.0 * b), (50.0 - 26.0 * (PI * k).sin() * a + 40.0 * k * k).min(H - 6.0), 4.0, 2.0), "#ffc36b".into(), if k > 0.0 { 1.0 - k } else { 0.0 })
        }
        // Pétalas de cerejeira.
        Style::East => {
            let k = loops(2.0 + a);
            let x = left + (a * PANEL + k * 120.0) % (PANEL - 20.0) + 6.0;
            ((x, 4.0 + k * 84.0, if (k * 6.0) as i32 % 2 == 0 { 6.0 } else { 4.0 }, 4.0), if i % 3 == 0 { "#ffe3ec" } else { "#ff9dbb" }.into(), (PI * k).sin() * 0.6 * glow)
        }
        // Falhas de sinal, na entrada e na troca do texto.
        Style::Scrim if i < 10 => {
            let noisy = (0.01..0.6).contains(&time) || (SWAP - 0.05..SWAP + 0.2).contains(&time) || time > LEAVE;
            let roll = dice(i * 31 + (time * 24.0) as usize);
            ((left + 6.0 + roll * 560.0, 4.0 + dice(i + (time * 24.0) as usize * 7) * 86.0, 20.0 + 50.0 * b, 4.0), if i % 2 == 0 { "#8ef0da" } else { scene.accent }.into(), if noisy { 0.6 * roll } else { 0.0 })
        }
        _ => return None,
    };
    (bit.2 > 0.0).then_some(bit)
}

/// As primeiras letras de um texto sendo digitado.
fn typed(text: &str, k: f32) -> String {
    text.chars().take((text.chars().count() as f32 * k).ceil() as usize).collect()
}

/// Um quadro inteiro do aviso, na ordem em que os nós se cobrem. O que não está aqui fica escondido.
fn frame(scene: &Scene, time: f32) -> Vec<Draw> {
    let mut all = Vec::with_capacity(160);
    if !(0.0..TIME).contains(&time) {
        return all;
    }
    if scene.style == Style::Worlds {
        return classic(scene, time);
    }
    let (style, stage, s, c) = (scene.style, scene.style.place(), scene.s, clock(time));
    let plain = |node: String, rect, color| Draw { node, rect, color, tag: None, text: None };
    let look = scene.monster.look();
    let (start, bright) = (sweep_start(scene.monster), theme::blend(&theme::readable(scene.accent), "#ffffff", 0.6));
    // De qual ponta a cor do time vem: do meio nos simétricos, e do lado do time nos outros.
    let reach = |x: f32| match stage {
        Place::Core => (x - W / 2.0).abs() * 2.0,
        Place::Tips => x * 0.5,
        _ => x - stage.home(0),
    };
    // A pintura vai logo atrás da linha, que passa das bordas para não parar em cima delas.
    let line = smooth(part(time, start, SWEEP)) * (PANEL + STRIP);
    let turn = part(time, start + RAY, RAY_TIME);
    let (wild, own) = (theme::darken(look.colors[0], 0.25), theme::darken(scene.accent, 0.42));
    let rim = theme::readable(scene.accent);
    for k in 0..style.strips() {
        let (dx, dy, alpha) = strip(style, k, c);
        let home = stage.home(k);
        let (x, y) = ((home + dx).round(), dy.round());
        if x < 0.0 || alpha <= 0.0 || y <= -H {
            continue;
        }
        let tag = |art: &str| Some(format!("{art}{}_{k}", if s == 1 { "_r" } else { "" }));
        let rect = (x, y, STRIP, H);
        let paint = part(line, reach(home + if home > W / 2.0 && stage == Place::Core { 0.0 } else { STRIP }) - STRIP, STRIP);
        let team = theme::blend(&wild, &own, paint);
        let base = if scene.art == "user" { scene.base[0] } else { "#ffffff" };
        all.push(Draw { tag: tag(scene.art), ..plain(format!("base{k}"), rect, color(base, alpha)) });
        all.push(Draw { tag: tag(&format!("{}_tint", if scene.art == "user" { "scrim" } else { scene.art })), ..plain(format!("tint{k}"), rect, color(&team, alpha)) });
        // A moldura muda de cor quando o raio passa pela tira.
        let passed = scene.paths.iter().any(|p| {
            p.iter().position(|(x, _)| (*x - home - STRIP / 2.0).abs() <= STRIP / 2.0).is_some_and(|n| turn > 0.0 && head(turn, p.len(), DOTS / scene.paths.len()) >= n as f32 + 6.0)
        });
        let edge = if passed { Some(rim.as_str()) } else if scene.art == "user" { Some(scene.base[1]) } else { None };
        if let Some(edge) = edge {
            all.push(Draw { tag: tag(&format!("{}_line", scene.art)), ..plain(format!("line{k}"), rect, color(edge, alpha)) });
        }
    }
    for i in 0..BITS {
        if let Some(((x, y, w, h), hex, alpha)) = bit(scene, i, time) {
            all.push(plain(format!("bit{i}"), (x.round(), y.round(), w.round(), h.round()), color(&hex, alpha)));
        }
    }

    // Janela: o monstro, e depois o logo do time. Some e aparece num clarão.
    let gone = 1.0 - part(time, LEAVE - 0.15, 0.15);
    if time >= APPEAR && gone > 0.0 {
        let (y, h) = if stage.low() { (UNDER + 2.0, 68.0) } else { (2.0, 94.0) };
        // Cabe inteiro na janela, sem encostar na moldura.
        let (logo, top) = if stage.low() { (46.0, 32.0) } else { (66.0, 12.0) };
        let shown = part(time, start, 0.15);
        let x = stage.window();
        if scene.logo && shown > 0.0 {
            all.push(plain("logo".into(), (x + (FACE - logo) / 2.0, top, logo, logo), color("#ffffff", shown * gone)));
        }
        if let Some(tag) = face(scene.monster, if stage.low() { "_low" } else { "" }, time) {
            // O monstro treme ao morrer.
            let shake = if (DIE..DIE + 0.3).contains(&time) { ((time * 90.0).sin() * 3.0).round() } else { 0.0 };
            all.push(Draw { tag: Some(tag), ..plain("face".into(), (x + 5.0 + shake, y, 150.0, h), color("#ffffff", gone)) });
        }
        let edge = if scene.art == "user" { scene.base[1] } else { "#ffffff" };
        all.push(Draw { tag: Some(format!("{}_over{}", scene.art, if s == 1 { "_r" } else { "" })), ..plain("over".into(), (x, 0.0, FACE, H), color(edge, gone)) });
        // O fio da janela muda de cor junto com a moldura.
        if scene.paths.iter().any(|p| turn > 0.0 && head(turn, p.len(), DOTS / scene.paths.len()) >= if stage == Place::Core { 45.0 } else { 90.0 }) {
            all.push(Draw { tag: Some(format!("{}_line_over{}", scene.art, if s == 1 { "_r" } else { "" })), ..plain("rim".into(), (x, 0.0, FACE, H), color(&rim, gone)) });
        }
        let flash = (1.0 - part(time, APPEAR, 0.25)).max(if time >= start { 1.0 - part(time, start, 0.35) } else { 0.0 });
        if flash > 0.0 {
            all.push(plain("flash".into(), (x + 6.0, y + 2.0, FACE - 12.0, h - 6.0), color(if time < DIE { "#ffffff" } else { &bright }, flash * 0.85)));
        }
    }

    // A linha, fina e com um rastro leve: vai até o contorno de baixo, e uma em cada metade ou cartão.
    if line > 0.0 && line < PANEL + STRIP {
        let fronts = match stage {
            Place::Core => vec![W / 2.0 - line / 2.0, W / 2.0 + line / 2.0],
            Place::Tips => vec![line * 2.0],
            _ => vec![stage.home(0) + line],
        };
        for (i, x) in fronts.iter().enumerate() {
            let Some(low) = scene.paths.iter().flatten().filter(|p| (p.0 - x).abs() <= 1.0).map(|p| p.1).reduce(f32::max) else { continue };
            let back = if stage == Place::Core && i == 0 { BEAM } else { -TRAIL };
            all.push(plain(format!("trail{i}"), ((x + back).round().max(0.0), 0.0, TRAIL, low), format!("#ffffff{}", SOFT[1])));
            all.push(plain(format!("beam{i}"), (x.round(), 0.0, BEAM, low), format!("{}{}", &bright[..7], SOFT[0])));
        }
    }

    // O raio passa duas vezes: na cor do monstro, e depois na do time, mudando a moldura.
    ray(scene, part(time, APPEAR - 0.1, 0.9), look.colors[2], &mut all);
    ray(scene, turn, &rim, &mut all);

    // O símbolo da liga abre o aviso e dá lugar aos textos.
    let (name, title, lines) = slots(stage);
    let sting = part(time, APPEAR - 0.1, 0.12) * (1.0 - part(time, NAMES - 0.12, 0.12));
    if scene.symbol && sting > 0.0 {
        let middle = if stage == Place::Core { [name.0 .0 + 48.0, title.0 .0 + 48.0] } else { [name.0 .0 + name.0 .2 / 2.0 - 60.0; 2] };
        for (i, x) in middle.iter().enumerate().take(if stage == Place::Core { 2 } else { 1 }) {
            let y = if stage == Place::Tips { 20.0 } else { UNDER + 9.0 };
            all.push(plain(format!("symbol{i}"), (*x, y, 120.0, 51.0), color("#ffffff", sting)));
        }
    }

    let mut write = |node: &str, slot: &Slot, (size, text): &(u32, String), big: bool, hex: &str, enter: f32, leave: f32| {
        let k = part(time, enter, 0.35);
        let alpha = part(time, enter, 0.2) * part(leave - time, 0.0, 0.12);
        if alpha <= 0.0 || text.is_empty() {
            return;
        }
        let ((x, y, w, h), _, align) = *slot;
        // Cada liga escreve do seu jeito.
        let (dx, dy, text) = match style {
            Style::Scrim | Style::Lec => (0.0, 0.0, typed(text, k)),
            Style::Msi | Style::Lcs => (-50.0 * (1.0 - out(k)), 0.0, text.clone()),
            Style::Lcp => (0.0, 4.0 * (time * 6.0).sin() * (1.0 - k), text.clone()),
            Style::Lck | Style::West => (if matches!(align, Align::Far) { 30.0 } else { -30.0 } * (1.0 - out(k)), 0.0, text.clone()),
            _ => (0.0, -10.0 * (1.0 - out(k)), text.clone()),
        };
        let align = match (align, s) {
            (Align::Center, _) => "Center",
            (Align::Near, 0) | (Align::Far, 1) => "Left",
            _ => "Right",
        };
        let rect = ((x + dx).round(), (y + dy).round(), w, crisp(*size, h));
        let face = if stage == Place::Core { theme::narrow_font(*size) } else if big { title_font(*size) } else { font(*size) };
        all.push(Draw { text: Some((text, face, align)), ..plain(node.into(), rect, color(hex, alpha)) });
    };
    let end = LEAVE - 0.03;
    let ink = theme::blend(look.colors[2], &bright, part(time, start + 0.2, 0.4));
    write("name", &name, &scene.name, true, "#f4f4f4", NAMES, end);
    // Com lugar para os dois, o título fica.
    let swap = if scene.buff.is_empty() || stage == Place::Core { end } else { SWAP };
    write("title", &title, &scene.title, true, &ink, NAMES + 0.12, swap);
    for (i, (slot, text)) in lines.iter().zip(&scene.buff).enumerate() {
        write(&format!("buff{i}"), slot, text, false, &bright, SWAP + 0.1 * i as f32, end);
    }

    // Luzes por cima de tudo.
    match style {
        Style::Msi => {
            // Um corte de luz quando a última lâmina chega.
            let k = part(time, 0.42, 0.4);
            all.push(plain("light0".into(), ((k * (PANEL - 70.0)).round(), 0.0, 24.0, H - 4.0), color("#ffffff", (PI * k).sin() * 0.45)));
        }
        Style::East if c < 0.52 => {
            // Cobre a tira que ainda não chegou inteira.
            let x = scroll(c).clamp(0.0, PANEL - STRIP).round();
            all.push(plain("light0".into(), (x, 0.0, STRIP, H - 2.0), "#ffd0deff".into()));
            all.push(plain("light1".into(), (x + 6.0, 0.0, 4.0, H - 2.0), "#e25c80ff".into()));
        }
        Style::Scrim if (NAMES..end).contains(&time) && (time * 3.0) as i32 % 2 == 0 => {
            all.push(plain("light0".into(), (PANEL - 30.0, 34.0, 10.0, 22.0), color(scene.base[1], 1.0)));
        }
        _ => {}
    }
    all.retain(|d| !d.color.ends_with("00") && d.rect.2 > 0.0);
    all
}

/// Caixa do aviso original, um pouco mais larga: até onde a linha de baixo da barra é reta.
const BOX_W: f32 = 600.0;
const BOX_H: f32 = 50.0;
const BOX_X: f32 = (W - BOX_W) / 2.0;
/// Caixa do buff, encostada embaixo dela.
const BUFF_H: f32 = 26.0;
/// Faixa da cor do time e quadro do monstro.
const BAND: f32 = 6.0;
const BOX_FACE: (f32, f32) = (100.0, 42.0);

/// O aviso original, que o autor quis manter no Worlds: a caixa desce de trás da barra, a do buff desce de trás dela, a linha revela o
/// logo e pinta as duas, e um raio contorna cada uma.
fn classic(scene: &Scene, time: f32) -> Vec<Draw> {
    let (mut all, accent, colors) = (Vec::new(), scene.accent, scene.monster.look().colors);
    let plain = |node: &str, (x, y, w, h): (f32, f32, f32, f32), color: String| Draw { node: node.into(), rect: (BOX_X + x, y, w, h), color, tag: None, text: None };
    let (start, bright) = (sweep_start(scene.monster), theme::blend(&theme::readable(accent), "#ffffff", 0.6));
    let hidden = (1.0 - part(time, 0.0, 0.35)).powi(3) + part(time, LEAVE + 0.2, TIME - LEAVE - 0.2).powi(3);
    let y = (UNDER - 2.0 - BOX_H * hidden).round();
    let line = (smooth(part(time, start, 1.1)) * BOX_W).round();
    let k = part(time, start + 0.6, 1.1);
    let rays = |prefix: &str, y: f32, h: f32, all: &mut Vec<Draw>| {
        for (i, ((x, up, w, tall), hex)) in slain::ray(k, (BOX_W, h), accent).into_iter().enumerate() {
            all.push(plain(&format!("{prefix}{i}"), (x, y + up, w, tall), hex));
        }
    };
    let text = |node: &str, (rect, _, align): &Slot, y: f32, (size, text): &(u32, String), big: bool, hex: &str| {
        let align = match (align, scene.s) {
            (Align::Center, _) => "Center",
            (_, 0) => "Left",
            _ => "Right",
        };
        let face = if big { title_font(*size) } else { font(*size) };
        Draw { node: node.into(), rect: (rect.0, y + rect.1, rect.2, crisp(*size, rect.3)), color: color(hex, 1.0), tag: None, text: Some((text.clone(), face, align)) }
    };
    // Quanto da caixa uma linha já pintou, a partir de `from`: pintura, rastro e linha.
    let wipe = |names: [&str; 3], from: f32, to: f32, y: f32, h: f32, fill: &str, all: &mut Vec<Draw>| {
        let x = line.clamp(from, to);
        let on = if x < to { 1.0 } else { 0.0 };
        all.push(plain(names[0], (from, y, x - from, h), color(fill, 1.0)));
        for (node, wide, soft) in [(names[1], TRAIL, SOFT[1]), (names[2], BEAM, SOFT[0])] {
            let left = (x - wide * on).max(from);
            all.push(plain(node, (left, y, x - left, h), format!("{}{soft}", &bright[..7])));
        }
    };
    let (name, title, gains) = slots(Place::Box);
    let mix = |a: &str, b: &str, slot: &Slot| theme::blend(a, b, part(line, slot.0 .0 - BOX_X, slot.0 .2));

    // A do buff, atrás.
    let drop = smooth(part(time, 0.5, 0.4).min(part(LEAVE + 0.2 - time, 0.0, 0.4)));
    if let (true, Some(gain)) = (drop > 0.0, scene.buff.first()) {
        let y = (y + BOX_H - BUFF_H + (BUFF_H - 2.0) * drop).round();
        all.push(plain("low_edge", (0.0, y, BOX_W, BUFF_H), "#06070bff".into()));
        all.push(plain("low_frame", (2.0, y + 2.0, BOX_W - 4.0, BUFF_H - 4.0), color(colors[0], 1.0)));
        all.push(plain("low_painted", (2.0, y + 2.0, slain::painted_at(k, BOX_W, BUFF_H), BUFF_H - 4.0), color(accent, 1.0)));
        all.push(plain("low_back", (4.0, y + 4.0, BOX_W - 8.0, BUFF_H - 8.0), color(colors[1], 1.0)));
        wipe(["low_team", "low_trail", "low_beam"], 4.0, BOX_W - 4.0, y + 4.0, BUFF_H - 8.0, &theme::darken(accent, 0.6), &mut all);
        let shine = part(time, 1.0, 0.5);
        all.push(plain("low_shine", (4.0 + (shine * (BOX_W - 48.0)).round(), y + 4.0, 40.0, BUFF_H - 8.0), color("#ffffff", (PI * shine).sin() * 0.44)));
        all.push(Draw { tag: Some(scene.monster.look().id.into()), ..plain("icon", (12.0, y + 4.0, 22.0, 18.0), color(&theme::blend(colors[2], &bright, part(line, 0.0, 40.0)), 1.0)) });
        all.push(text("gain", &gains[0], y, gain, false, &mix(colors[2], &bright, &gains[0])));
        rays("low_ray", y, BUFF_H, &mut all);
    }

    all.push(plain("box_edge", (0.0, y, BOX_W, BOX_H), "#06070bff".into()));
    all.push(plain("box_frame", (2.0, y + 2.0, BOX_W - 4.0, BOX_H - 4.0), color(colors[0], 1.0)));
    all.push(plain("box_painted", (2.0, y + 2.0, slain::painted_at(k, BOX_W, BOX_H), BOX_H - 4.0), color(accent, 1.0)));
    all.push(plain("box_back", (4.0, y + 4.0, BOX_W - 8.0, BOX_H - 8.0), "#14131fff".into()));
    all.push(plain("box_band", (0.0, y, BAND, BOX_H), color(accent, 1.0)));
    let (inside, tall) = (y + 4.0, BOX_FACE.1);
    wipe(["box_team", "trail0", "beam0"], BAND, BOX_W - 4.0, inside, tall, &theme::darken(accent, 0.6), &mut all);
    if scene.logo {
        all.push(plain("logo", (BAND + 31.0, y + 6.0, 38.0, 38.0), "#ffffffff".into()));
    }
    // A tampa é o fundo do monstro e esconde o logo até a linha passar.
    let from = line.clamp(BAND, BAND + BOX_FACE.0);
    all.push(plain("cover", (from, inside, BAND + BOX_FACE.0 - from, tall), color(colors[1], 1.0)));
    if let Some(tag) = face(scene.monster, "_box", time) {
        all.push(Draw { tag: Some(tag), ..plain("face", (BAND, inside, BOX_FACE.0, tall), "#ffffffff".into()) });
    }
    rays("ray", y, BOX_H, &mut all);
    all.push(text("name", &name, y, &scene.name, true, "#f4f4f4"));
    all.push(text("title", &title, y, &scene.title, true, &mix(colors[2], &bright, &title)));
    all.retain(|d| d.rect.2 > 0.0 && d.rect.3 > 0.0 && !d.color.ends_with("00"));
    let place = |d: &Draw| nodes().iter().position(|n| n.0 == d.node);
    all.sort_by_key(place);
    all
}

/// Todos os nós, na ordem em que se cobrem.
fn nodes() -> &'static [(String, &'static str)] {
    static NODES: LazyLock<Vec<(String, &'static str)>> = LazyLock::new(|| {
        let mut all: Vec<(String, &'static str)> = Vec::new();
        let mut add = |kind: &'static str, ids: &[&str]| all.extend(ids.iter().map(|id| (id.to_string(), kind)));
        let many = |name: &str, n: usize| (0..n).map(|i| format!("{name}{i}")).collect::<Vec<_>>();
        add("color", &["low_edge", "low_frame", "low_painted", "low_back", "low_team", "low_trail", "low_beam", "low_shine"]);
        add("icon", &["icon"]);
        add("label", &["gain"]);
        add("color", &many("low_ray", 18).iter().map(String::as_str).collect::<Vec<_>>());
        add("color", &["box_edge", "box_frame", "box_painted", "box_back", "box_band", "box_team"]);
        for k in 0..STRIPS {
            add("strip", &[&format!("base{k}"), &format!("tint{k}"), &format!("line{k}")]);
        }
        add("color", &many("bit", BITS).iter().map(String::as_str).collect::<Vec<_>>());
        add("image", &["logo"]);
        add("color", &["cover"]);
        add("face", &["face"]);
        add("strip", &["over", "rim"]);
        add("color", &["flash", "trail0", "beam0", "trail1", "beam1"]);
        add("color", &many("ray", DOTS).iter().map(String::as_str).collect::<Vec<_>>());
        add("image", &["symbol0", "symbol1"]);
        add("label", &["name", "title", "buff0", "buff1"]);
        add("color", &["light0", "light1"]);
        all
    });
    &NODES
}

pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    let children: String = nodes()
        .iter()
        .map(|(id, kind)| {
            let sheet = |name: &str| format!(r#"sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/{name}";"#);
            let (kind, rest) = match *kind {
                "strip" => ("image", sheet("notices") + r#" rect_tag: "scrim_0";"#),
                "face" => ("image", sheet("monsters") + r#" rect_tag: "morgard_idle_0";"#),
                "icon" => ("image", sheet("icons") + r#" rect_tag: "morgard";"#),
                "label" => ("label", r#"@"asset/base/style/main#bold_label"; align_y: Center; text: "";"#.into()),
                kind => (kind, String::new()),
            };
            format!("#{id}:{kind} {{ {rest} visible: false; ignore_event: true; }}\n")
        })
        .collect();
    let source = format!("sb_notice:empty {{ x: {}px; y: {Y}px; width: {W}px; height: {H}px; visible: false; ignore_event: true;\n{children}}}", 960.0 - W / 2.0);
    log_line(&format!("aviso de monstro: {}", ctx.ui_spawn_source("ingame.header.blue_bar", &source)));
}

static SCENE: Mutex<Option<Scene>> = Mutex::new(None);

/// Prepara o aviso para o time do lado `s`, com o nome completo dele ou, sem ele, o que está no topo.
pub fn start(ctx: &mut StableClient<'_>, t: &Theme, monster: Monster, s: usize, name: Option<&str>, logo: Option<&str>) {
    theme::forget();
    // A lista fica onde o jogo a põe; o log confere se o aviso não chega nela.
    log_line(&format!("lista de abates: {:?}, aviso ate y={}", ctx.ui_node_rect("ingame.kills"), Y + H));
    let name = name.map(String::from).or_else(|| ctx.ui_text(&format!("ingame.header.sb_name_{}", SIDES[s]))).unwrap_or_default();
    let mut scene = Scene::new(t, monster, s, &name, &buff::text(ctx, monster, s));
    // Os logos do jogo são sprites pequenos: só os do save ficam bem suavizados.
    let linear = theme::smooth(t) && logo.is_some_and(|l| l.starts_with("custom:"));
    let node = format!("{ROOT}.logo");
    set(ctx, &node, &format!("sample_linear: {linear};"));
    scene.logo = logo.is_some_and(|l| ctx.ui_set_team_logo(&node, l));
    if scene.symbol {
        for i in 0..2 {
            set(ctx, &format!("{ROOT}.symbol{i}"), &theme::hd_image(t, "symbol"));
        }
    }
    log_line(&format!("{} morto por {} ({name}) logo={logo:?} {} aviso={:?}", monster.look().id, SIDES[s], scene.logo, scene.style));
    // O `team_logo` liga o nó.
    for (id, _) in nodes() {
        show(ctx, &format!("{ROOT}.{id}"), false);
    }
    *lock(&SCENE) = Some(scene);
}

/// Um quadro, `time` segundos depois do começo. Em `TIME`, some.
pub fn draw(ctx: &mut StableClient<'_>, time: f32) {
    let guard = lock(&SCENE);
    let Some(scene) = guard.as_ref() else { return };
    let all = frame(scene, time);
    for d in &all {
        let path = format!("{ROOT}.{}", d.node);
        let mut extra = format!("color: {};", d.color);
        if let Some(tag) = &d.tag {
            extra += &format!(r#" rect_tag: "{tag}";"#);
        }
        if let Some((text, face, align)) = &d.text {
            extra += &format!(" align_x: {align}; {face}");
            theme::write(ctx, &path, text);
        }
        put_at(ctx, &path, scene.s, d.rect, &extra);
        show(ctx, &path, true);
    }
    for (id, _) in nodes() {
        if !all.iter().any(|d| d.node == *id) {
            show(ctx, &format!("{ROOT}.{id}"), false);
        }
    }
    put(ctx, ROOT, &format!("visible: {};", time < TIME));
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONSTERS: [Monster; 2] = [Monster::Morgard, Monster::Serpen];
    const BUFFS: [&str; 2] = ["MINIONS: 40 AD, 200+200% HP, 20% AS/MS", "3% AD/AP/ARMOR/MR, 1% MOVE SPEED"];

    fn scenes() -> Vec<Scene> {
        let mut custom = theme::builtin()[0].clone();
        custom.id = "user_1";
        let themes = theme::builtin().into_iter().chain([custom]);
        themes.flat_map(|t| (0..4).map(move |i| Scene { logo: true, ..Scene::new(&t, MONSTERS[i % 2], i / 2, "Hanwha Life Esports", BUFFS[i % 2]) })).collect()
    }

    #[test]
    fn never_reaches_the_kill_feed() {
        // `y` do #kills no ingame.ui e no ingame_c.ui do jogo.
        assert!(Y + H < 141.0);
        for scene in scenes() {
            for i in 0..=(TIME * 60.0) as u32 {
                for d in frame(&scene, i as f32 / 60.0) {
                    let (x, y, w, h) = d.rect;
                    assert!(y + h <= H && x >= 0.0 && x + w <= W, "{:?} {i} {d:?}", scene.style);
                }
            }
        }
    }

    #[test]
    fn starts_and_ends_hidden_and_stands_still_in_between() {
        for scene in scenes() {
            // Escondido = atrás da barra, transparente ou fora da ponta do time.
            assert!(frame(&scene, 0.0).iter().all(|d| d.node.starts_with("light") || d.rect.1 + d.rect.3 <= UNDER), "{:?}", scene.style);
            assert!(frame(&scene, TIME).is_empty());
            for k in 0..scene.style.strips() {
                let (dx, dy, alpha) = strip(scene.style, k, APPEAR);
                assert!(dx.abs() < 0.5 && dy.abs() < 0.5 && alpha == 1.0, "{:?} {k} {dx} {dy} {alpha}", scene.style);
            }
            assert!(sweep_start(scene.monster) + RAY + RAY_TIME <= SWAP + 0.1);
        }
    }

    #[test]
    fn every_league_has_its_own_and_every_image_exists() {
        let themes = theme::builtin();
        let styles: Vec<_> = themes.iter().map(|t| Style::of(t.id)).collect();
        assert!(scenes().iter().all(|s| (s.style == Style::Worlds) == s.paths.is_empty()));
        assert!(styles.iter().enumerate().all(|(i, s)| !styles[..i].contains(s)));
        let index = [include_str!("../aseprite_resources/ui/notices#data.sprite_sheet"), include_str!("../aseprite_resources/ui/monsters#data.sprite_sheet")].concat() + include_str!("../aseprite_resources/ui/icons#data.sprite_sheet");
        let known: std::collections::HashSet<&str> = index.split('"').collect();
        let ids: Vec<String> = nodes().iter().map(|(id, _)| id.clone()).collect();
        for scene in scenes() {
            for i in 0..(TIME * 30.0) as u32 {
                let all = frame(&scene, i as f32 / 30.0);
                // Na ordem dos nós: é ela que diz o que cobre o quê no jogo.
                let order: Vec<_> = all.iter().filter_map(|d| ids.iter().position(|id| *id == d.node)).collect();
                assert!(order.windows(2).all(|w| w[0] < w[1]), "{:?} {:?}", scene.style, all.iter().map(|d| &d.node).collect::<Vec<_>>());
                for d in all {
                    assert!(ids.contains(&d.node) && d.tag.as_ref().map_or(true, |t| known.contains(t.as_str())), "{d:?}");
                }
            }
        }
    }

    #[test]
    fn buff_is_split_near_the_middle() {
        assert_eq!(split(BUFFS[1], 2), ["3% AD/AP/ARMOR/MR", "1% MOVE SPEED"]);
        assert_eq!((split(BUFFS[1], 1).len(), split("3% AD", 2).len()), (1, 1));
    }

    /// Os quadros de todos os avisos para o tools/make_notice_preview.py: `cargo test dump_notices -- --ignored`, com NOTICES=<arquivo>.
    #[test]
    #[ignore]
    fn dump_notices() {
        let Ok(path) = std::env::var("NOTICES") else { return };
        let mut out = String::new();
        for line in std::fs::read_to_string(format!("{path}.in")).unwrap().lines() {
            let c: Vec<&str> = line.split('\t').collect();
            // `user_1`: um placar do jogador, com cores que nenhum nosso tem.
            let mine = Theme { id: "user_1", panel: "#2a1020ff", line: "#ffb000ff", hd: false, ..theme::builtin()[0].clone() };
            let mut t = theme::builtin().into_iter().chain([mine]).find(|t| t.id == c[0]).unwrap();
            let s: usize = c[1].parse().unwrap();
            t.accent[s] = c[4].to_string().leak();
            crate::lang::choose(t.id, c[5] == "1");
            theme::use_fonts(&t, c[7] == "1");
            let monster = MONSTERS[c[2].parse::<usize>().unwrap()];
            let scene = Scene { logo: true, ..Scene::new(&t, monster, s, c[3], c[6]) };
            for i in 0..(TIME * 30.0) as u32 {
                for d in frame(&scene, i as f32 / 30.0) {
                    let (x, y, w, h) = d.rect;
                    let (text, font, align) = d.text.unwrap_or_default();
                    out += &format!("{}\t{i}\t{}\t{x}\t{y}\t{w}\t{h}\t{}\t{}\t{text}\t{font}\t{align}\n", c[0], d.node, d.color, d.tag.unwrap_or_default());
                }
            }
        }
        theme::use_fonts(&theme::builtin()[0], true);
        crate::lang::choose("worlds", false);
        std::fs::write(path, out).unwrap();
    }
}
