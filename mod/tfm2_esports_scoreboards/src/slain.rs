//! Aviso de Morgard ou Serpen morto, como o do Barão nas transmissões: uma faixa sai de trás da barra com o
//! monstro, que vira pedra e se desfaz, e o nome do time. No quadro onde ele estava, o
//! logo do time se monta bloco por bloco, e um clarão na cor do time fecha a montagem. No fim ela volta para trás da
//! barra; depois da do Morgard, entra o Power Play.

use mod_api_stable::StableClient;

use crate::opening::COLORS;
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
const DROP: f32 = 0.5;
const IDLE: f32 = 2.4;
const LEAVE: f32 = 6.2;
pub const TIME: f32 = 6.7;
const IDLE_FRAME: f32 = 0.16;
/// Lado do logo no quadro do monstro e quantos blocos ele tem por lado.
const LOGO: f32 = 96.0;
const TILES: usize = 8;
/// Quanto o logo leva para se montar e quanto cada bloco fica aceso.
const BUILD: f32 = 1.1;
const LIT: f32 = 0.2;
const FLASH: f32 = 0.7;
/// Fundo do quadro do monstro depois de o logo se montar: a cor do time, escura para um logo da mesma cor aparecer.
const DARK: [&str; 2] = ["#101a3aff", "#2e1016ff"];

pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    // O jogo não recorta imagens: são tampas da cor do fundo, que saem uma por uma.
    let size = LOGO / TILES as f32;
    let tiles: String = (0..TILES * TILES)
        .map(|i| format!("#t{i}:color {{ x: {}px; y: {}px; width: {size}px; height: {size}px; visible: false; ignore_event: true; }} ", (i % TILES) as f32 * size, (i / TILES) as f32 * size))
        .collect();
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
    #paint:color {{ width: 0px; color: #ffffffff; ignore_event: true; }}
    #logo:empty {{ visible: false; ignore_event: true;
      #img:image {{ width: 100%; height: 100%; sample_linear: false; visible: false; ignore_event: true; }}
      {tiles}
    }}
    #flash:color {{ color: #ffffff00; ignore_event: true; }}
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

/// Quando o monstro acaba de se desfazer e o logo começa a se montar.
fn build_start(monster: Monster) -> f32 {
    let (frames, each) = monster.look().dead;
    IDLE + frames as f32 * each
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tile {
    Covered,
    Lit,
    Open,
}

/// Bloco `i` do logo, `t` segundos depois do começo da montagem: de baixo para cima, fora de ordem em cada altura.
fn tile(i: usize, t: f32) -> Tile {
    let (col, row) = (i % TILES, i / TILES);
    let last = (TILES - 1) as f32;
    let turn = 0.65 * (TILES - 1 - row) as f32 / last + 0.35 * ((col * 5 + row * 3) % TILES) as f32 / last;
    let on = turn * (BUILD - LIT);
    if t < on {
        Tile::Covered
    } else if t < on + LIT {
        Tile::Lit
    } else {
        Tile::Open
    }
}

/// `y` da faixa: desce rápido e para suave; na saída, o contrário.
fn top(t: f32) -> f32 {
    let hidden = (1.0 - (t / DROP).clamp(0.0, 1.0)).powi(3) + ((t - LEAVE) / (TIME - LEAVE)).clamp(0.0, 1.0).powi(3);
    (Y - H * hidden).round()
}

/// Prepara a faixa do monstro para o time do lado `s`, com o nome que está no topo.
pub fn start(ctx: &mut StableClient<'_>, t: &Theme, monster: Monster, s: usize, logo: Option<&str>) {
    let look = monster.look();
    let name = ctx.ui_text(&format!("ingame.header.sb_name_{}", SIDES[s])).unwrap_or_default();
    let align = if s == 0 { "Left" } else { "Right" };
    let inside = |node: &str| format!("{ROOT}.in.{node}");
    // Os logos do jogo são sprites pequenos: só os do save ficam bem suavizados.
    let linear = theme::smooth(t) && logo.is_some_and(|l| l.starts_with("custom:"));
    set(ctx, &inside("logo.img"), &format!("sample_linear: {linear};"));
    let filled = logo.is_some_and(|l| ctx.ui_set_team_logo(&inside("logo.img"), l));
    ctx.ui_set_visible(&inside("logo"), filled);
    ctx.ui_set_visible(&inside("logo.img"), false);
    for i in 0..TILES * TILES {
        ctx.ui_set_visible(&inside(&format!("logo.t{i}")), false);
    }
    place(ctx, &inside("logo"), s, (BAND + ((FACE.0 - LOGO) / 2.0).round(), 4.0 + (FACE.1 - LOGO) / 2.0, LOGO, LOGO), "");
    log_line(&format!("{} morto por {} ({name}) logo={logo:?} {filled}", look.id, SIDES[s]));
    let (size, name) = theme::fit_title(&name, TEXT_W, 36);
    place(ctx, &inside("band"), s, (0.0, 0.0, BAND, H), &format!("color: {};", t.side[s]));
    for node in ["back", "flash"] {
        place(ctx, &inside(node), s, (BAND, 4.0, FACE.0, FACE.1), "");
    }
    place(ctx, &inside("face"), s, (BAND, 4.0, FACE.0, FACE.1), "");
    place(ctx, &inside("line"), s, (TEXT_X, 59.0, TEXT_W, 2.0), &format!("color: {};", look.colors[0]));
    place(ctx, &inside("name"), s, (TEXT_X, 14.0, TEXT_W, crisp(size, 42.0)), &format!("align_x: {align}; color: #f4f4f4ff; {}", title_font(size)));
    place(ctx, &inside("title"), s, (TEXT_X, 66.0, TEXT_W, 25.0), &format!("align_x: {align}; color: {}; {}", look.colors[2], title_font(24)));
    ctx.ui_set_text(&inside("name"), &name);
    ctx.ui_set_text(&inside("title"), look.title);
}

/// Um quadro, `time` segundos depois do começo. Em `TIME`, some.
pub fn draw(ctx: &mut StableClient<'_>, monster: Monster, s: usize, time: f32) {
    let inside = |node: &str| format!("{ROOT}.in.{node}");
    let building = time - build_start(monster);
    let after = building - BUILD;
    let hit = after >= 0.0;
    let colors = monster.look().colors;
    let color = COLORS[s];
    let frame = if hit { format!("{color}ff") } else { colors[0].to_string() };
    set(ctx, &format!("{ROOT}.frame"), &format!("color: {frame};"));
    set(ctx, &inside("back"), &format!("color: {};", if hit { DARK[s] } else { colors[1] }));
    let alpha = if hit { (255.0 * (1.0 - after / FLASH).clamp(0.0, 1.0)) as u8 } else { 0 };
    set(ctx, &inside("flash"), &format!("color: {color}{alpha:02x};"));
    // A cor do time corre do quadro para o fim da linha.
    let paint = (TEXT_W * (after / FLASH).clamp(0.0, 1.0)).round();
    place(ctx, &inside("paint"), s, (TEXT_X, 59.0, paint, 2.0), &format!("color: {color}ff;"));
    // A folga no fim garante um quadro com todos os blocos abertos.
    if (0.0..BUILD + 0.2).contains(&building) {
        ctx.ui_set_visible(&inside("logo.img"), true);
        for i in 0..TILES * TILES {
            let node = inside(&format!("logo.t{i}"));
            let tile = tile(i, building);
            if tile != Tile::Open {
                set(ctx, &node, &format!("color: {};", if tile == Tile::Lit { format!("{color}ff") } else { colors[1].to_string() }));
            }
            ctx.ui_set_visible(&node, tile != Tile::Open);
        }
    }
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
    fn logo_is_built_after_the_monster_is_gone() {
        for monster in [Monster::Morgard, Monster::Serpen] {
            assert_eq!(face(monster, build_start(monster) + 0.001), None);
            assert!(LEAVE - build_start(monster) - BUILD >= 1.5);
        }
        for i in 0..TILES * TILES {
            assert!(tile(i, 0.0) != Tile::Open && tile(i, BUILD + 0.001) == Tile::Open);
        }
        // A última fileira de baixo abre antes da primeira de cima.
        assert_eq!((tile(TILES * TILES - 8, BUILD / 2.0), tile(7, BUILD / 2.0)), (Tile::Open, Tile::Covered));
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
