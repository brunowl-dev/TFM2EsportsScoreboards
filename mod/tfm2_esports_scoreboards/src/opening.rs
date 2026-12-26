//! Abertura do topo: duas pontas, uma azul e uma vermelha, caem juntas no meio da tela e se afastam. A barra se
//! forma entre elas, e cada número ou nome cai no lugar quando a ponta passa por ele.
//! O jogo não corta imagens: a barra crescendo são recortes prontos no índice dela (ver tools/make_bars.py).

use mod_api_stable::StableClient;

use crate::theme::{self, place, Theme};
use crate::{log_line, SIDES};

/// Fim de cada etapa: as pontas caem, abrem a placa do meio, param e correm até o fim da barra.
const FALL: f32 = 0.2;
const PLATE: f32 = 0.45;
const HOLD: f32 = 0.55;
const RUN: f32 = 1.2;
/// Queda de cada peça, e a ponta virando a faixa do time.
const DROP: f32 = 0.3;
const SETTLE: f32 = 0.15;
pub const TIME: f32 = RUN + DROP;

/// Sem as cores dos times. Iguais em todos os visuais, a pedido do autor.
pub const COLORS: [&str; 2] = ["#3f6bff", "#f0404f"];

/// Metade da placa do meio, na tela.
const PLATE_W: f32 = 88.0;
const TIP_W: f32 = 20.0;
/// Largura da faixa do time nas pontas da barra.
const BAND_W: f32 = 6.0;
const TRAIL_W: f32 = 70.0;
/// Altura da linha de cima, a única que chega às pontas.
const TOP_H: f32 = 40.0;
/// Fora da tela.
const HIDDEN: f32 = -300.0;
/// Quanto cada recorte da barra cresce para cada lado, na tela, e quantos são.
const STEP: f32 = 10.0;
pub const STEPS: u32 = 64;

/// Movimento de 0 a 1, rápido no começo e suave no fim.
fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Distância do meio da tela até o fim de cada ponta.
fn edge(t: f32, half: f32) -> f32 {
    let plate = TIP_W + (PLATE_W - TIP_W) * ease((t - FALL) / (PLATE - FALL));
    if t < HOLD { plate.round() } else { (PLATE_W + (half - PLATE_W) * ease((t - HOLD) / (RUN - HOLD))).round() }
}

/// Quando a ponta chega a `distance` do meio.
fn passes(distance: f32, half: f32) -> f32 {
    let x = ((distance - PLATE_W) / (half - PLATE_W)).clamp(0.0, 1.0);
    HOLD + (RUN - HOLD) * (1.0 - (1.0 - x).cbrt())
}

/// De que altura uma peça cai. As da linha de baixo não podem passar por cima da de cima.
fn fall_from(y: f32) -> f32 {
    if y == theme::ROW1 { 10.0 } else { TOP_H }
}

/// Recorte da barra que cabe entre as pontas. None = a barra inteira.
fn step(edge: f32, half: f32) -> Option<u32> {
    (edge < half).then(|| ((edge / STEP) as u32).clamp(1, STEPS))
}

pub fn spawn(ctx: &mut StableClient<'_>) {
    for (s, side) in SIDES.iter().enumerate() {
        let (inner, color) = (1 - s, COLORS[s]);
        // O rastro fica do lado de dentro da ponta e o brilho, na frente.
        let ok = ctx.ui_spawn_source(
            "ingame.header",
            &format!(
                r##"sb_tip_{side}:color {{ visible: false; ignore_event: true; color: {color}ff;
  #trail:color {{ anchor_x: {inner}; pivot_x: {inner}; width: 0px; height: 100%; color: {color}60; ignore_event: true; }}
  #lit:color {{ anchor_x: {s}; pivot_x: {s}; width: 4px; height: 100%; color: #ffffffff; ignore_event: true; }} }}"##
            ),
        );
        log_line(&format!("ponta {side}: {ok}"));
    }
}

pub fn apply_theme(ctx: &mut StableClient<'_>, t: &Theme) {
    for (side, color) in SIDES.iter().zip(t.accent) {
        theme::set(ctx, &format!("ingame.header.sb_tip_{side}"), &format!("color: {color}ff;"));
        theme::set(ctx, &format!("ingame.header.sb_tip_{side}.trail"), &format!("color: {color}60;"));
    }
}

/// Um quadro, `t` segundos depois do começo. Em `TIME`, tudo está no lugar final.
pub fn draw(ctx: &mut StableClient<'_>, t: &Theme, time: f32) {
    let half = t.width / 2.0;
    let edge = edge(time, half);
    let fall = ((ease(time / FALL) - 1.0) * theme::HEIGHT).round();

    let bar = "ingame.header.blue_bar.sb_bar";
    let (reach, image) = match step(edge, half).filter(|_| t.steps) {
        Some(n) => (n as f32 * STEP, theme::image(t, "bar", Some(n))),
        None => (half, theme::image(t, "bar", None)),
    };
    // Enquanto as pontas caem, não há barra.
    let y = if time < FALL { HIDDEN } else { 0.0 };
    ctx.ui_set_properties(bar, &format!("x: {}px; y: {y}px; width: {}px; {image}", 960.0 - reach, reach * 2.0));

    theme::draw_symbol(ctx, t, if time < FALL { 0.0 } else { reach });

    // A cor dos times só acende com a barra inteira no lugar.
    theme::draw_dye(ctx, t, (time - RUN) / DROP);
    let settle = ((time - RUN) / SETTLE).clamp(0.0, 1.0);
    for (s, side) in SIDES.iter().enumerate() {
        let tip = format!("ingame.header.sb_tip_{side}");
        let h = if edge < theme::low_row(t) { theme::HEIGHT } else { TOP_H };
        let w = (TIP_W + (BAND_W - TIP_W) * settle).round();
        place(ctx, &tip, s, (960.0 - edge, fall, w, h), "");
        // Só depois da placa do meio, para não pintar o símbolo.
        let trail = if settle > 0.0 { 0.0 } else { (edge - PLATE_W - TIP_W).clamp(0.0, TRAIL_W) };
        let trail_x = if s == 0 { trail } else { -trail };
        ctx.ui_set_properties(&format!("{tip}.trail"), &format!("x: {trail_x}px; width: {trail}px;"));
        ctx.ui_set_visible(&tip, settle < 1.0);
    }

    let has_sub = SIDES.map(|side| ctx.ui_text(&format!("ingame.header.sb_sub_{side}")).is_some_and(|s| !s.is_empty()));
    for (path, distance, y) in theme::pieces(t, has_sub) {
        let since = time - passes(distance, half);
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
        assert_eq!((edge(0.0, half), edge(FALL, half), edge(PLATE, half), edge(HOLD, half)), (TIP_W, TIP_W, PLATE_W, PLATE_W));
        assert_eq!((edge(RUN, half), edge(TIME, half)), (half, half));
        let mut last = 0.0;
        for i in 0..150 {
            let e = edge(i as f32 / 100.0, half);
            assert!(e >= last);
            last = e;
            // A ponta sempre cobre o fim do recorte.
            if let Some(n) = step(e, half) {
                let reach = n as f32 * STEP;
                assert!(reach <= e && reach >= e - TIP_W, "{e} {reach}");
            }
        }
    }

    #[test]
    fn pieces_appear_behind_the_tip_and_end_in_time() {
        for t in theme::THEMES.iter() {
            let half = t.width / 2.0;
            for (path, distance, _) in theme::pieces(t, [true, false]) {
                assert!(distance <= half, "{path}");
                let at = passes(distance, half);
                assert!(edge(at, half) + 1.0 >= distance && at + DROP <= TIME, "{path}");
            }
        }
    }
}
