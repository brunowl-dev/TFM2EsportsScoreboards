//! Aviso de Morgard ou Serpen morto, como o do Barão nas transmissões: uma faixa sai de trás da barra com o
//! monstro, que vira pedra e se desfaz, e o nome do time. No fim ela volta para trás da
//! barra; depois da do Morgard, entra o Power Play.

use mod_api_stable::StableClient;

use crate::theme::{self, crisp, place, set, title_font, Theme};
use crate::{log_line, SIDES};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Monster {
    Morgard,
    Serpen,
}

struct Look {
    id: &'static str,
    title: &'static str,
    /// Moldura, fundo do monstro e letra.
    colors: [&'static str; 3],
    /// Quadros da morte e a duração de cada um.
    dead: (usize, f32),
}

impl Monster {
    fn look(self) -> Look {
        match self {
            Monster::Morgard => Look { id: "morgard", title: "SLAYED THE MORGARD", colors: ["#7a3fc0ff", "#2a1a48ff", "#c08cffff"], dead: (13, 0.09) },
            Monster::Serpen => Look { id: "serpen", title: "SLAYED THE SERPEN", colors: ["#3c8f42ff", "#16301dff", "#8fe08aff"], dead: (8, 0.13) },
        }
    }
}

/// Filha do `blue_bar`, criada antes da barra: fica atrás dela.
const ROOT: &str = "ingame.header.blue_bar.sb_slain";
const W: f32 = 560.0;
const H: f32 = 112.0;
/// No lugar, encostada embaixo da barra.
const X: f32 = 960.0 - W / 2.0;
const Y: f32 = theme::HEIGHT - 2.0;
/// Quadro do monstro (tools/make_monsters.py) e a faixa da cor do time ao lado dele.
const FACE: (f32, f32) = (191.0, 104.0);
const BAND: f32 = 6.0;
const TEXT_X: f32 = BAND + FACE.0 + 12.0;
const TEXT_W: f32 = W - TEXT_X - 14.0;

/// Fim de cada etapa: desce, o monstro respira, morre, e a faixa vai embora.
const DROP: f32 = 0.35;
const IDLE: f32 = 2.3;
const LEAVE: f32 = 3.6;
pub const TIME: f32 = 3.95;
const IDLE_FRAME: f32 = 0.16;

pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    let label = |id: &str| format!(r#"#{id}:label {{ @"asset/base/style/main#bold_label"; align_y: Center; text: ""; ignore_event: true; }}"#);
    let source = format!(
        r##"sb_slain:empty {{ x: {X}px; width: {W}px; height: {H}px; visible: false; ignore_event: true;
  #edge:color {{ width: 100%; height: 100%; color: #06070bff; ignore_event: true; }}
  #frame:color {{ x: 2px; y: 2px; width: {}px; height: {}px; color: #7a3fc0ff; ignore_event: true; }}
  #bg:color {{ x: 4px; y: 4px; width: {}px; height: {}px; color: #14131fff; ignore_event: true; }}
  #in:empty {{ width: 100%; height: 100%; ignore_event: true;
    #back:color {{ color: #2a1a48ff; ignore_event: true; }}
    #band:color {{ color: #ffffffff; ignore_event: true; }}
    #line:color {{ color: #7a3fc0ff; ignore_event: true; }}
    #face:image {{ sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/monsters"; rect_tag: "morgard_idle_0"; ignore_event: true; }}
    {} {}
  }}
}}"##,
        W - 4.0,
        H - 4.0,
        W - 8.0,
        H - 8.0,
        label("name"),
        label("title"),
    );
    log_line(&format!("aviso de monstro: {}", ctx.ui_spawn_source("ingame.header.blue_bar", &source)));
}

/// Quadro do monstro. None = já se desfez.
fn face(monster: Monster, t: f32) -> Option<String> {
    let Look { id, dead: (frames, each), .. } = monster.look();
    if t < IDLE {
        return Some(format!("{id}_idle_{}", (t / IDLE_FRAME) as usize % 4));
    }
    let n = ((t - IDLE) / each) as usize;
    (n < frames).then(|| format!("{id}_dead_{n}"))
}

/// `y` da faixa: desce rápido e para suave; na saída, o contrário.
fn top(t: f32) -> f32 {
    let hidden = (1.0 - (t / DROP).clamp(0.0, 1.0)).powi(3) + ((t - LEAVE) / (TIME - LEAVE)).clamp(0.0, 1.0).powi(3);
    (Y - H * hidden).round()
}

/// Prepara a faixa do monstro para o time do lado `s`, com o nome que está no topo.
pub fn start(ctx: &mut StableClient<'_>, t: &Theme, monster: Monster, s: usize) {
    let look = monster.look();
    let name = ctx.ui_text(&format!("ingame.header.sb_name_{}", SIDES[s])).unwrap_or_default();
    log_line(&format!("{} morto por {} ({name})", look.id, SIDES[s]));
    let (size, name) = theme::fit_title(&name, TEXT_W, 36);
    let align = if s == 0 { "Left" } else { "Right" };
    let inside = |node: &str| format!("{ROOT}.in.{node}");
    place(ctx, &inside("band"), s, (0.0, 0.0, BAND, H), &format!("color: {};", t.side[s]));
    place(ctx, &inside("back"), s, (BAND, 4.0, FACE.0, FACE.1), &format!("color: {};", look.colors[1]));
    place(ctx, &inside("face"), s, (BAND, 4.0, FACE.0, FACE.1), "");
    place(ctx, &inside("line"), s, (TEXT_X, 59.0, TEXT_W, 2.0), &format!("color: {};", look.colors[0]));
    set(ctx, &format!("{ROOT}.frame"), &format!("color: {};", look.colors[0]));
    place(ctx, &inside("name"), s, (TEXT_X, 14.0, TEXT_W, crisp(size, 42.0)), &format!("align_x: {align}; color: #f4f4f4ff; {}", title_font(size)));
    place(ctx, &inside("title"), s, (TEXT_X, 66.0, TEXT_W, 25.0), &format!("align_x: {align}; color: {}; {}", look.colors[2], title_font(24)));
    ctx.ui_set_text(&inside("name"), &name);
    ctx.ui_set_text(&inside("title"), look.title);
}

/// Um quadro, `time` segundos depois do começo. Em `TIME`, some.
pub fn draw(ctx: &mut StableClient<'_>, monster: Monster, time: f32) {
    set(ctx, ROOT, &format!("y: {}px;", top(time)));
    let tag = face(monster, time);
    ctx.ui_set_visible(&format!("{ROOT}.in.face"), tag.is_some());
    if let Some(tag) = tag {
        set(ctx, &format!("{ROOT}.in.face"), &format!(r#"rect_tag: "{tag}";"#));
    }
    ctx.ui_set_visible(ROOT, time < TIME);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comes_from_behind_the_bar_and_goes_back() {
        assert!(top(0.0) + H <= theme::HEIGHT && top(TIME) + H <= theme::HEIGHT);
        assert_eq!((top(DROP), top(LEAVE)), (Y, Y));
    }

    #[test]
    fn every_frame_is_in_the_sheet() {
        let index = include_str!("../aseprite_resources/ui/monsters#data.sprite_sheet");
        for monster in [Monster::Morgard, Monster::Serpen] {
            for i in 0..(TIME * 100.0) as u32 {
                assert!(face(monster, i as f32 / 100.0).map_or(true, |f| index.contains(&format!("\"{f}\""))));
            }
            // Termina de se desfazer antes de a faixa ir embora.
            assert_eq!(face(monster, LEAVE), None);
        }
    }
}
