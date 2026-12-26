//! Abertura do topo: no meio da tela cresce uma linha de luz de cada time. As duas se afastam e a linha de cima da
//! barra se forma entre elas, com a cor de cada time vindo atrás da sua; cada número ou nome cai no lugar quando a luz
//! passa. Só depois a linha de baixo desce, com uma luz na borda; no lugar, um raio de cada time sai do meio, contorna a
//! moldura dela e sobe pelas pontas, e o tempo, os Morgards e os Serpens aparecem quando ele passa.
//! O jogo não corta imagens: a barra crescendo são recortes prontos no índice dela (ver tools/make_bars.py).

use mod_api_stable::StableClient;

use crate::theme::{self, place, Theme};
use crate::{log_line, SIDES};

/// Fim de cada etapa: as linhas crescem, correm até o fim da barra, e a linha de baixo desce.
const GROW: f32 = 0.22;
const RUN: f32 = 1.05;
/// A linha de baixo só começa a descer 1 s depois de a de cima abrir (pedido do autor).
const PAUSE: f32 = RUN + 1.0;
const LOW: f32 = PAUSE + 0.45;
/// O raio da linha de baixo.
const RAY: f32 = LOW - 0.1;
const RAY_TIME: f32 = 1.0;
/// Queda de cada peça, e quanto as linhas levam para se apagar.
const DROP: f32 = 0.3;
const FADE: f32 = 0.35;
pub const TIME: f32 = RAY + RAY_TIME;

/// Usadas só até o visual ser aplicado.
pub const COLORS: [&str; 2] = ["#3f6bff", "#f0404f"];

const TIP_W: f32 = 6.0;
/// Pedaços do raio, do fundo para a frente: nome, comprimento, quanto têm de branco e transparência. E a grossura:
/// um pixel a mais que a moldura.
const LIGHTS: [(&str, f32, f32, &str); 3] = [("haze", 200.0, 0.0, "60"), ("tail", 110.0, 0.0, "ff"), ("head", 30.0, 0.35, "ff")];
const LIGHT_H: f32 = 3.0;
/// Onde a moldura de baixo fica, e os degraus das pontas: 6, de 4 px de altura e 2 de lado (tools/make_bars.py).
const FRAME_Y: f32 = theme::HEIGHT - 4.0;
const STAIRS: usize = 6;
const STAIR: (f32, f32) = (2.0, 4.0);
/// Fora da tela.
const HIDDEN: f32 = -300.0;
/// Quanto cada recorte da barra cresce para cada lado, na tela, e quantos são.
const STEP: f32 = 10.0;
pub const STEPS: u32 = 65;

/// Movimento de 0 a 1, rápido no começo e suave no fim.
fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Distância do meio da tela até o fim de cada linha: sai e chega devagar.
fn edge(t: f32, half: f32) -> f32 {
    let k = ((t - GROW) / (RUN - GROW)).clamp(0.0, 1.0);
    (TIP_W + (half - TIP_W) * k * k * (3.0 - 2.0 * k)).round()
}

/// Distância do meio até a moldura no canto de baixo, com a mesma conta do tools/make_bars.py.
fn corner(half: f32) -> f32 {
    half - 2.0 * (92.0 + ((half - 450.0) * 3.0 / 8.0).floor() + STAIRS as f32)
}

/// Quanto o raio de baixo já andou a partir do meio. No fim, o rastro inteiro sumiu nas pontas.
fn ray(t: f32, half: f32) -> f32 {
    let k = ((t - RAY) / RAY_TIME).clamp(0.0, 1.0);
    ((corner(half) + STAIRS as f32 * STAIR.1 + LIGHTS[0].1) * k * k * (3.0 - 2.0 * k)).round()
}

/// Quando uma peça começa a cair: quando a luz da linha dela chega lá.
fn starts(distance: f32, y: f32, half: f32) -> f32 {
    let (light, mut from, mut to): (fn(f32, f32) -> f32, f32, f32) = if y == theme::ROW1 { (ray, RAY, TIME) } else { (edge, GROW, RUN) };
    for _ in 0..12 {
        let middle = (from + to) / 2.0;
        if light(middle, half) < distance { from = middle } else { to = middle }
    }
    to
}

/// De que altura uma peça cai. As da linha de baixo não podem passar por cima da de cima.
fn fall_from(y: f32) -> f32 {
    if y == theme::ROW1 { 6.0 } else { theme::ROW1 }
}

/// Recorte da linha de cima que cabe entre as luzes.
fn step(edge: f32) -> u32 {
    ((edge / STEP) as u32).clamp(1, STEPS)
}

/// Quanto da linha de baixo já saiu de trás da de cima.
fn low(t: f32) -> f32 {
    ease((t - PAUSE) / (LOW - PAUSE))
}

pub fn spawn(ctx: &mut StableClient<'_>) {
    for (s, side) in SIDES.iter().enumerate() {
        let ok = ctx.ui_spawn_source(
            "ingame.header",
            &format!(
                r##"sb_tip_{side}:color {{ visible: false; ignore_event: true; color: {}ff;
  #lit:color {{ anchor_x: {s}; pivot_x: {s}; width: 2px; height: 100%; color: #ffffffff; ignore_event: true; }} }}"##,
                COLORS[s]
            ),
        );
        let stairs: String = (0..STAIRS).map(|i| format!("#s{i}:color {{ visible: false; ignore_event: true; }} ")).collect();
        let source = format!(
            r##"sb_low_{side}:empty {{ width: 100%; ignore_event: true; #drop:color {{ visible: false; ignore_event: true; }}
  #haze:color {{ visible: false; ignore_event: true; }} #tail:color {{ visible: false; ignore_event: true; }} #head:color {{ visible: false; ignore_event: true; }} {stairs} }}"##
        );
        log_line(&format!("ponta {side}: {ok} raio: {}", ctx.ui_spawn_source("ingame.header", &source)));
    }
}

/// Um quadro, `time` segundos depois do começo. Em `TIME`, tudo está no lugar final.
pub fn draw(ctx: &mut StableClient<'_>, t: &Theme, time: f32) {
    let half = t.width / 2.0;
    let edge = edge(time, half);

    // Enquanto as linhas crescem, não há barra. A de baixo sai de trás da de cima, e no fim as duas viram a imagem inteira.
    let bar = "ingame.header.blue_bar.sb_bar";
    let (reach, h, part) = if t.steps && time < LOW { (step(edge) as f32 * STEP, theme::ROW1, format!("_{}", step(edge))) } else { (half, theme::HEIGHT, String::new()) };
    let y = if time < GROW { HIDDEN } else { 0.0 };
    ctx.ui_set_properties(bar, &format!("x: {}px; y: {y}px; width: {}px; height: {h}px; {}", 960.0 - reach, reach * 2.0, theme::image(t, "bar", &part)));
    let under = "ingame.header.blue_bar.sb_low";
    ctx.ui_set_visible(under, t.steps && time > PAUSE && time < LOW);
    let low_h = theme::HEIGHT - theme::ROW1;
    ctx.ui_set_properties(under, &format!("y: {}px;", (theme::ROW1 - low_h * (1.0 - low(time))).round()));

    let shown = if time < GROW { 0.0 } else { edge };
    theme::draw_symbol(ctx, t, shown);
    // A cor do time vem atrás da linha e para já no lugar final. Nos do jogador, ela já está na barra: a que veio se apaga.
    let fade = 1.0 - ((time - RUN) / FADE).clamp(0.0, 1.0);
    theme::draw_dye(ctx, t, shown, if t.dyed { 1.0 } else { fade });

    let grown = (theme::ROW1 * ease(time / GROW)).round();
    let alpha = (255.0 * fade) as u8;
    for (s, side) in SIDES.iter().enumerate() {
        let tip = format!("ingame.header.sb_tip_{side}");
        place(ctx, &tip, s, (960.0 - edge, ((theme::ROW1 - grown) / 2.0).round(), TIP_W, grown), &format!("color: {}{alpha:02x};", t.accent[s]));
        ctx.ui_set_properties(&format!("{tip}.lit"), &format!("color: #ffffff{alpha:02x};"));
        ctx.ui_set_visible(&tip, fade > 0.0);
    }

    draw_low_lights(ctx, t, time);

    let has_sub = SIDES.map(|side| ctx.ui_text(&format!("ingame.header.sb_sub_{side}")).is_some_and(|s| !s.is_empty()));
    for (path, distance, y) in theme::pieces(t, has_sub) {
        let since = time - starts(distance, y, half);
        let y = if since < 0.0 { HIDDEN } else { (y - fall_from(y) * (1.0 - ease(since / DROP))).round() };
        ctx.ui_set_properties(&path, &format!("y: {y}px;"));
    }
}

/// A luz que desce com a linha de baixo e se apaga, e o raio que contorna a moldura dela.
fn draw_low_lights(ctx: &mut StableClient<'_>, t: &Theme, time: f32) {
    let half = t.width / 2.0;
    let (corner, front) = (corner(half), ray(time, half));
    let glow = 1.0 - ((time - LOW) / FADE).clamp(0.0, 1.0);
    let y = (FRAME_Y - (theme::HEIGHT - theme::ROW1) * (1.0 - low(time))).round();
    for (s, side) in SIDES.iter().enumerate() {
        let color = &t.accent[s][..7];
        let node = |n: &str| format!("ingame.header.sb_low_{side}.{n}");
        // `from` e `to` = distâncias do meio da tela.
        let mut show = |n: &str, (from, to): (f32, f32), y: f32, h: f32, color: &str| {
            place(ctx, &node(n), s, (960.0 - to, y, (to - from).max(0.0), h), &format!("color: {color};"));
            ctx.ui_set_visible(&node(n), to > from);
        };
        let falling = t.steps && time > PAUSE && glow > 0.0;
        show("drop", (0.0, if falling { corner } else { 0.0 }), y, 2.0, &format!("{color}{:02x}", (200.0 * glow) as u8));
        let tint = |white: f32, alpha: &str| format!("{}{alpha}", &theme::blend(color, "#ffffff", white)[..7]);
        for (part, length, white, alpha) in LIGHTS {
            show(part, ((front - length).clamp(0.0, corner), front.min(corner)), FRAME_Y, LIGHT_H, &tint(white, alpha));
        }
        for i in 0..STAIRS {
            // De baixo para cima. O pedaço mais da frente que alcança o degrau dá a cor.
            let behind = front - corner - i as f32 * STAIR.1;
            let lit = LIGHTS.iter().rev().find(|(_, length, ..)| behind > 0.0 && behind <= *length);
            let x = corner + i as f32 * STAIR.0;
            let (white, alpha) = lit.map_or((0.0, "00"), |l| (l.2, l.3));
            show(&format!("s{i}"), (x - 2.0, if lit.is_some() { x + 1.0 } else { 0.0 }), FRAME_Y - 2.0 - i as f32 * STAIR.1, STAIR.1, &tint(white, alpha));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_from_the_middle_to_the_ends() {
        let half = 650.0;
        assert_eq!((edge(0.0, half), edge(GROW, half), edge(RUN, half), edge(TIME, half)), (TIP_W, TIP_W, half, half));
        assert_eq!((low(PAUSE), low(LOW)), (0.0, 1.0));
        let mut last = 0.0;
        for i in 0..200 {
            let e = edge(i as f32 / 100.0, half);
            assert!(e >= last);
            last = e;
            // Entre o recorte e a linha só há o que o `body` do theme.rs cobre.
            assert!((0.0..STEP).contains(&(e - step(e) as f32 * STEP)) || e < STEP, "{e}");
        }
    }

    #[test]
    fn ray_leaves_nothing_behind() {
        assert_eq!((corner(650.0), ray(RAY, 650.0)), (304.0, 0.0));
        assert_eq!(ray(TIME, 650.0) - LIGHTS[0].1, 304.0 + STAIRS as f32 * STAIR.1);
        assert!(PAUSE < RAY && ray(LOW, 650.0) < 45.0, "os números esperam a linha descer");
    }

    #[test]
    fn pieces_appear_behind_the_line_and_end_in_time() {
        for t in theme::THEMES.iter() {
            let half = t.width / 2.0;
            assert_eq!(half, STEPS as f32 * STEP);
            for (path, distance, y) in theme::pieces(t, [true, false]) {
                assert!(distance <= half, "{path}");
                let at = starts(distance, y, half);
                let light = if y == theme::ROW1 { ray(at, half) } else { edge(at, half) };
                assert!(light + 1.0 >= distance && at + DROP <= TIME, "{path}");
                // Os números de baixo só aparecem depois de a barra abrir até os lados.
                assert!(y != theme::ROW1 || at > PAUSE, "{path}");
            }
        }
    }
}
