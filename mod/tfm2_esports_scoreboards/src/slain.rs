//! Aviso de Morgard ou Serpen morto, como o do Barão nas transmissões: uma faixa sai de trás da barra com o
//! monstro, que vira pedra e se desfaz, e o nome do time. Uma linha revela o logo no quadro dele e segue até o
//! fim, pintando tudo na cor do time, com duas luzes contornando a borda. No fim a faixa volta para trás da
//! barra; depois da do Morgard, entra o Power Play.

use mod_api_stable::StableClient;

use crate::theme::{self, crisp, place, set, title_font, Theme};
use crate::{buff, log_line, SIDES};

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
const BACK: &str = "#14131fff";
const TEXT_X: f32 = BAND + FACE.0 + 12.0;
const TEXT_W: f32 = W - TEXT_X - 14.0;

/// Fim de cada etapa: desce, o monstro respira, morre, e a faixa vai embora.
const DROP: f32 = 0.5;
const IDLE: f32 = 2.4;
const LEAVE: f32 = 7.1;
pub const TIME: f32 = 7.6;
const IDLE_FRAME: f32 = 0.16;
/// Lado do logo no quadro do monstro.
const LOGO: f32 = 96.0;
/// Quanto as luzes levam para dar a volta e sumir, a grossura da linha e o rastro dela.
const SWEEP: f32 = 2.0;
pub const BEAM: f32 = 2.0;
pub const TRAIL: f32 = 14.0;
/// Discretos (pedido do autor): quanto a linha e o rastro cobrem.
pub const SOFT: [&str; 2] = ["b0", "18"];
/// Quanto escurecer a cor do time no fundo, para o nome e um logo da mesma cor aparecerem nele.
const FILL: f32 = 0.6;
/// Interior da faixa, depois da cor do time.
const ROOM: f32 = W - BAND - 4.0;
/// Luzes da borda: nome, comprimento e quanto têm de branco. Finas, em cima da moldura.
const LIGHTS: [(&str, f32, f32); 2] = [("tail", 90.0, 0.0), ("head", 24.0, 0.45)];
const LIGHT_H: f32 = 2.0;
/// A borda preta em volta da moldura.
const INSET: f32 = 2.0;

pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    let label = |id: &str| format!(r#"#{id}:label {{ @"asset/base/style/main#bold_label"; align_y: Center; text: ""; ignore_event: true; }}"#);
    let lights: String = LIGHTS
        .iter()
        .flat_map(|(part, ..)| (0..6).map(move |i| format!("#{part}{i}:color {{ visible: false; width: 0px; height: 0px; ignore_event: true; }} ")))
        .collect();
    let source = format!(
        r##"sb_slain:empty {{ x: {X}px; width: {W}px; height: {H}px; visible: false; ignore_event: true;
  #edge:color {{ width: 100%; height: 100%; color: #06070bff; ignore_event: true; }}
  #frame:color {{ x: 2px; y: 2px; width: {}px; height: {}px; color: #7a3fc0ff; ignore_event: true; }}
  #painted:color {{ width: 0px; ignore_event: true; }}
  #bg:color {{ x: 4px; y: 4px; width: {}px; height: {}px; color: {BACK}; ignore_event: true; }}
  #has_buff:empty {{ visible: false; ignore_event: true; }}
  #in:empty {{ width: 100%; height: 100%; ignore_event: true;
    #band:color {{ color: #ffffffff; ignore_event: true; }}
    #team:color {{ width: 0px; ignore_event: true; }}
    #line:color {{ color: #7a3fc0ff; ignore_event: true; }}
    #paint:color {{ width: 0px; color: #ffffffff; ignore_event: true; }}
    #logo:image {{ sample_linear: false; visible: false; ignore_event: true; }}
    #cover:color {{ width: 0px; ignore_event: true; }}
    #face:image {{ sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/monsters"; rect_tag: "morgard_idle_0"; ignore_event: true; }}
    #trail:color {{ width: 0px; ignore_event: true; }}
    #beam:color {{ width: 0px; ignore_event: true; }}
    {} {}
    {lights}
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

/// Quando o monstro acaba de se desfazer e a linha começa a passar.
fn sweep_start(monster: Monster) -> f32 {
    let (frames, each) = monster.look().dead;
    IDLE + frames as f32 * each
}

/// Quanto cada luz anda até encontrar a outra.
fn lap(h: f32) -> f32 {
    W + h - 4.0 * INSET
}

/// Quanto as luzes já andaram, `t` segundos depois de sair do meio do lado do time, numa borda de altura `h`:
/// começa e termina suave, e só acaba quando o rastro inteiro some no ponto de encontro.
fn front(t: f32, h: f32) -> f32 {
    let k = (t / SWEEP).clamp(0.0, 1.0);
    ((lap(h) + LIGHTS[0].1) * k * k * (3.0 - 2.0 * k)).round()
}

/// Até onde a linha pintou, do lado do time para o outro: anda junto com as luzes de cima e de baixo.
fn reach(front: f32, h: f32) -> f32 {
    if front <= 0.0 { 0.0 } else { (front - h / 2.0 + 2.0 * INSET).clamp(0.0, W) }
}

/// Os três pedaços da luz de cima: sobe pelo lado do time, atravessa e desce até o meio do outro lado.
fn light(front: f32, length: f32, h: f32) -> [(f32, f32, f32, f32); 3] {
    let (half, wide) = (h / 2.0 - INSET, W - 2.0 * INSET);
    let piece = |start: f32, size: f32| {
        let from = (front - length - start).clamp(0.0, size).round();
        (from, (front - start).clamp(0.0, size).round() - from)
    };
    let (up, across, down) = (piece(0.0, half), piece(half, wide), piece(half + wide, half));
    [
        (INSET, INSET + half - up.0 - up.1, LIGHT_H, up.1),
        (INSET + across.0, INSET, across.1, LIGHT_H),
        (W - INSET - LIGHT_H, INSET + down.0, LIGHT_H, down.1),
    ]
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
    set(ctx, &inside("logo"), &format!("sample_linear: {linear};"));
    let filled = logo.is_some_and(|l| ctx.ui_set_team_logo(&inside("logo"), l));
    ctx.ui_set_visible(&inside("logo"), filled);
    place(ctx, &inside("logo"), s, (BAND + ((FACE.0 - LOGO) / 2.0).round(), 4.0 + (FACE.1 - LOGO) / 2.0, LOGO, LOGO), "");
    log_line(&format!("{} morto por {} ({name}) logo={logo:?} {filled}", look.id, SIDES[s]));
    let (size, name) = theme::fit_title(&name, TEXT_W, 36);
    place(ctx, &inside("band"), s, (0.0, 0.0, BAND, H), &format!("color: {};", t.side[s]));
    place(ctx, &inside("face"), s, (BAND, 4.0, FACE.0, FACE.1), "");
    place(ctx, &inside("line"), s, (TEXT_X, 59.0, TEXT_W, 2.0), &format!("color: {};", look.colors[0]));
    place(ctx, &inside("name"), s, (TEXT_X, 14.0, TEXT_W, crisp(size, 42.0)), &format!("align_x: {align}; color: #f4f4f4ff; {}", title_font(size)));
    place(ctx, &inside("title"), s, (TEXT_X, 66.0, TEXT_W, 25.0), &format!("align_x: {align}; color: {}; {}", look.colors[2], title_font(24)));
    ctx.ui_set_text(&inside("name"), &name);
    ctx.ui_set_text(&inside("title"), look.title);
    let has_buff = buff::start(ctx, monster, s, look.id);
    ctx.ui_set_visible(&format!("{ROOT}.has_buff"), has_buff);
}

/// Um quadro, `time` segundos depois do começo. Em `TIME`, some.
pub fn draw(ctx: &mut StableClient<'_>, t: &Theme, monster: Monster, s: usize, time: f32) {
    let inside = |node: &str| format!("{ROOT}.in.{node}");
    let colors = monster.look().colors;
    let color = t.accent[s];
    let has_buff = ctx.ui_visible(&format!("{ROOT}.has_buff")).unwrap_or(false);
    // As luzes contornam o aviso e a caixa do buff como uma coisa só.
    let h = if has_buff { H + buff::BELOW } else { H };
    let front = front(time - sweep_start(monster), h);
    let x = reach(front, h);
    // O outro lado da moldura só fica pintado depois que as luzes se encontram.
    let closed = front >= lap(h);
    let painted = (x - 2.0).clamp(0.0, W - if closed { 4.0 } else { 6.0 });
    set(ctx, &format!("{ROOT}.frame"), &format!("color: {};", colors[0]));
    place(ctx, &format!("{ROOT}.painted"), s, (2.0, 2.0, painted, H - 4.0), &format!("color: {color}ff;"));
    // As letras não têm como mudar pela metade: mudam enquanto a linha passa por elas.
    let title = theme::blend(colors[2], &theme::blend(&theme::readable(color), "#ffffff", 0.6), (x - TEXT_X) / TEXT_W);
    set(ctx, &inside("title"), &format!("color: {title};"));
    place(ctx, &inside("paint"), s, (TEXT_X, 59.0, (x - TEXT_X).clamp(0.0, TEXT_W), 2.0), &format!("color: {color}ff;"));
    let x_in = (x - BAND).clamp(0.0, ROOM);
    let on = if x_in < ROOM { 1.0 } else { 0.0 };
    let mut strip = |node: &str, from: f32, to: f32, color: &str| {
        place(ctx, &inside(node), s, (BAND + from, 4.0, to - from, FACE.1), &format!("color: {color};"));
    };
    // A tampa é o fundo do monstro e esconde o logo até a linha passar.
    strip("team", 0.0, x_in, &theme::darken(color, FILL));
    strip("cover", x_in.min(FACE.0), FACE.0, colors[1]);
    strip("trail", (x_in - TRAIL * on).max(0.0), x_in, &format!("{color}{}", SOFT[1]));
    strip("beam", (x_in - BEAM * on).max(0.0), x_in, &format!("{color}{}", SOFT[0]));
    for (part, length, white) in LIGHTS {
        let color = theme::blend(color, "#ffffff", white);
        for (i, (x, y, w, tall)) in light(front, length, h).into_iter().enumerate() {
            for (n, y) in [(i, y), (i + 3, h - y - tall)] {
                let node = inside(&format!("{part}{n}"));
                place(ctx, &node, s, (x, y, w, tall), &format!("color: {color};"));
                ctx.ui_set_visible(&node, w > 0.0 && tall > 0.0);
            }
        }
    }
    set(ctx, ROOT, &format!("y: {}px;", top(time)));
    if has_buff {
        buff::draw(ctx, time, top(time) + H, LEAVE, s, (x, closed), [&colors, &[color, &theme::shade(color), &theme::readable(color)]]);
    }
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
    fn lights_go_around_and_meet_as_the_line_ends() {
        let h = H + buff::BELOW;
        assert_eq!((front(-1.0, h), reach(front(-1.0, h), h), reach(front(SWEEP, h), h)), (0.0, 0.0, W));
        // A luz de cima está sempre na ponta da linha, e termina no meio do outro lado.
        assert_eq!(light(h / 2.0 + 300.0, 34.0, h)[1], (270.0, INSET, 34.0, LIGHT_H));
        assert_eq!(reach(h / 2.0 + 300.0, h), 270.0 + 34.0);
        assert_eq!(light(lap(h), 34.0, h)[2], (W - INSET - LIGHT_H, h / 2.0 - 34.0, LIGHT_H, 34.0));
        // O rastro cobre o outro lado até ele ser pintado, e depois some.
        assert!(LIGHTS[0].1 >= h / 2.0);
        assert!(LIGHTS.iter().all(|(_, length, _)| light(front(SWEEP, h), *length, h).iter().all(|(_, _, w, tall)| *w == 0.0 || *tall == 0.0)));
    }

    #[test]
    fn line_passes_after_the_monster_is_gone() {
        for monster in [Monster::Morgard, Monster::Serpen] {
            assert_eq!(face(monster, sweep_start(monster) + 0.001), None);
            assert!(LEAVE - sweep_start(monster) - SWEEP >= 1.5);
        }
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
