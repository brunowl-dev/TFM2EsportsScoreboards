//! Os monstros dos avisos (`notice`) e o raio de luz que contorna o quadro do Power Play.

use mod_api_stable::StableClient;

use crate::theme::{self, put_at, show};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Monster {
    Morgard,
    Serpen,
}

pub struct Look {
    pub id: &'static str,
    pub title: &'static str,
    /// Moldura, fundo do monstro e letra.
    pub colors: [&'static str; 3],
    /// Quadros da morte e a duração de cada um.
    pub dead: (usize, f32),
}

impl Monster {
    pub fn look(self) -> Look {
        match self {
            Monster::Morgard => Look { id: "morgard", title: "SLAYED THE MORGARD", colors: ["#7a3fc0ff", "#2a1a48ff", "#c08cffff"], dead: (13, 0.07) },
            Monster::Serpen => Look { id: "serpen", title: "SLAYED THE SERPEN", colors: ["#3c8f42ff", "#16301dff", "#8fe08aff"], dead: (8, 0.11) },
        }
    }
}

/// Grossura da linha de luz e do rastro dela.
pub const BEAM: f32 = 2.0;
pub const TRAIL: f32 = 14.0;
/// Discretos (pedido do autor): quanto a linha e o rastro cobrem.
pub const SOFT: [&str; 2] = ["b0", "18"];
/// Pedaços do raio, do fundo para a frente: nome, comprimento, quanto têm de branco e transparência.
const LIGHTS: [(&str, f32, f32, &str); 3] = [("haze", 190.0, 0.0, "60"), ("tail", 100.0, 0.0, "ff"), ("head", 30.0, 0.35, "ff")];
/// Cobre a borda preta e a moldura.
const LIGHT_H: f32 = 4.0;

/// Vai de 0 a 1, começando e terminando suave.
fn ease(t: f32) -> f32 {
    let k = t.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Quanto o raio de uma caixa de altura `h` já andou, com `k` de 0 a 1. Sai do meio do lado do time, por cima e
/// por baixo, e só acaba quando o rastro inteiro some no ponto de encontro.
fn front(k: f32, w: f32, h: f32) -> f32 {
    ((w + h + LIGHTS[0].1) * ease(k)).round()
}

/// Largura da moldura já pintada: vai atrás do raio, e o outro lado só depois que as duas pontas se encontram.
fn painted(front: f32, w: f32, h: f32) -> f32 {
    if front >= w + h { w - 4.0 } else { (front - h / 2.0 - 2.0).clamp(0.0, w - 6.0) }
}

/// Os três pedaços da luz de cima: sobe pelo lado do time, atravessa e desce até o meio do outro lado.
fn light(front: f32, length: f32, w: f32, h: f32) -> [(f32, f32, f32, f32); 3] {
    let half = h / 2.0;
    let piece = |start: f32, size: f32| {
        let from = (front - length - start).clamp(0.0, size).round();
        (from, (front - start).clamp(0.0, size).round() - from)
    };
    let (up, across, down) = (piece(0.0, half), piece(half, w), piece(half + w, half));
    [(0.0, half - up.0 - up.1, LIGHT_H, up.1), (across.0, 0.0, across.1, LIGHT_H), (w - LIGHT_H, down.0, LIGHT_H, down.1)]
}

/// Os nós do raio, por cima do resto da caixa.
pub fn lights() -> String {
    LIGHTS
        .iter()
        .flat_map(|(part, ..)| (0..6).map(move |i| format!("#{part}{i}:color {{ visible: false; width: 0px; height: 0px; ignore_event: true; }} ")))
        .collect()
}

/// Os 18 pedaços do raio de uma caixa, com a cor de cada um.
pub fn ray(k: f32, (width, h): (f32, f32), color: &str) -> Vec<((f32, f32, f32, f32), String)> {
    let front = front(k, width, h);
    LIGHTS
        .iter()
        .flat_map(|(_, length, white, alpha)| {
            let color = format!("{}{alpha}", &theme::blend(color, "#ffffff", *white)[..7]);
            let up = light(front, *length, width, h);
            up.into_iter().chain(up.map(|(x, y, w, tall)| (x, h - y - tall, w, tall))).map(move |r| (r, color.clone()))
        })
        .collect()
}

/// Largura da moldura que esse raio já pintou.
pub fn painted_at(k: f32, w: f32, h: f32) -> f32 {
    painted(front(k, w, h), w, h)
}

/// Um quadro do raio numa caixa de largura e altura `size`: `frame` é a moldura pintada, `parent` tem os `lights`,
/// e `inset` é quanto tirar da grossura do raio, por fora.
pub fn draw_ray(ctx: &mut StableClient<'_>, frame: &str, parent: &str, s: usize, (width, h): (f32, f32), inset: f32, k: f32, color: &str) {
    let front = front(k, width, h);
    put_at(ctx, frame, s, (2.0, 2.0, painted(front, width, h), h - 4.0), &format!("color: {color}ff;"));
    for (part, length, white, alpha) in LIGHTS {
        let color = theme::blend(color, "#ffffff", white);
        for (i, (x, y, w, tall)) in light(front, length, width, h).into_iter().enumerate() {
            let (left, up) = (x.max(inset), y.max(inset));
            let (x, y, w, tall) = (left, up, (x + w).min(width - inset) - left, (y + tall).min(h - inset) - up);
            for (n, y) in [(i, y), (i + 3, h - y - tall)] {
                let node = format!("{parent}.{part}{n}");
                put_at(ctx, &node, s, (x, y, w.max(0.0), tall.max(0.0)), &format!("color: {}{alpha};", &color[..7]));
                show(ctx, &node, w > 0.0 && tall > 0.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_goes_around_each_box_and_ends() {
        for (w, h) in [(512.0, 50.0), (210.0, 62.0)] {
            assert_eq!((painted(front(-1.0, w, h), w, h), painted(front(1.0, w, h), w, h)), (0.0, w - 4.0));
            // A moldura vai atrás da ponta do raio, e as duas pontas se encontram no meio do outro lado.
            assert_eq!(light(h / 2.0 + 100.0, 30.0, w, h)[1], (70.0, 0.0, 30.0, LIGHT_H));
            assert_eq!(painted(h / 2.0 + 100.0, w, h), 100.0 - 2.0);
            assert_eq!(light(w + h, 10.0, w, h)[2], (w - LIGHT_H, h / 2.0 - 10.0, LIGHT_H, 10.0));
            // O rastro opaco cobre o outro lado até ele ser pintado, e no fim não sobra luz.
            assert!(LIGHTS[1].1 >= h / 2.0);
            assert!(LIGHTS.iter().all(|(_, length, ..)| light(front(1.0, w, h), *length, w, h).iter().all(|(_, _, wide, tall)| *wide == 0.0 || *tall == 0.0)));
        }
    }
}
