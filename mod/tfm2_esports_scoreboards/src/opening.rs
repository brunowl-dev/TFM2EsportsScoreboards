//! Abertura do topo: no meio da tela cresce uma linha de luz de cada time. As duas se afastam e a linha de cima da
//! barra se forma entre elas, com a cor de cada time vindo atrás da sua; cada número ou nome cai no lugar quando a luz
//! passa. Só depois a linha de baixo desce, com o tempo, os Serpens e os Morgards.
//! O jogo não corta imagens: a barra crescendo são recortes prontos no índice dela (ver tools/make_bars.py).

use mod_api_stable::StableClient;

use crate::theme::{self, place, Theme};
use crate::{log_line, SIDES};

/// Fim de cada etapa: as linhas crescem, correm até o fim da barra, e a linha de baixo desce.
const GROW: f32 = 0.22;
const RUN: f32 = 1.05;
const LOW: f32 = RUN + 0.35;
/// Queda de cada peça, e quanto as linhas levam para se apagar.
const DROP: f32 = 0.3;
const FADE: f32 = 0.35;
pub const TIME: f32 = LOW + DROP;

/// Usadas só até o visual ser aplicado.
pub const COLORS: [&str; 2] = ["#3f6bff", "#f0404f"];

const TIP_W: f32 = 6.0;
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

/// Quando a linha chega a `distance` do meio.
fn passes(distance: f32, half: f32) -> f32 {
    let (mut from, mut to) = (GROW, RUN);
    for _ in 0..12 {
        let middle = (from + to) / 2.0;
        if edge(middle, half) < distance { from = middle } else { to = middle }
    }
    to
}

/// Quando uma peça começa a cair. As da linha de baixo, com ela já quase toda para fora, do meio para os lados.
fn starts(distance: f32, y: f32, half: f32) -> f32 {
    if y == theme::ROW1 { LOW - 0.15 + 0.15 * distance / half } else { passes(distance, half) }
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
    ease((t - RUN) / (LOW - RUN))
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
        log_line(&format!("ponta {side}: {ok}"));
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
    ctx.ui_set_visible(under, t.steps && time > RUN && time < LOW);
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

    let has_sub = SIDES.map(|side| ctx.ui_text(&format!("ingame.header.sb_sub_{side}")).is_some_and(|s| !s.is_empty()));
    for (path, distance, y) in theme::pieces(t, has_sub) {
        let since = time - starts(distance, y, half);
        let y = if since < 0.0 { HIDDEN } else { (y - fall_from(y) * (1.0 - ease(since / DROP))).round() };
        ctx.ui_set_properties(&path, &format!("y: {y}px;"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_from_the_middle_to_the_ends() {
        let half = 650.0;
        assert_eq!((edge(0.0, half), edge(GROW, half), edge(RUN, half), edge(TIME, half)), (TIP_W, TIP_W, half, half));
        assert_eq!((low(RUN), low(LOW)), (0.0, 1.0));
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
    fn pieces_appear_behind_the_line_and_end_in_time() {
        for t in theme::THEMES.iter() {
            let half = t.width / 2.0;
            assert_eq!(half, STEPS as f32 * STEP);
            for (path, distance, y) in theme::pieces(t, [true, false]) {
                assert!(distance <= half, "{path}");
                let at = starts(distance, y, half);
                assert!(edge(at, half) + 1.0 >= distance && at + DROP <= TIME, "{path}");
                // Os números de baixo só aparecem depois de a barra abrir até os lados.
                assert!(y != theme::ROW1 || at > RUN, "{path}");
            }
        }
    }
}
