//! Aviso de Morgard ou Serpen morto, como o do Barão nas transmissões: uma faixa sai de trás da barra com o
//! monstro, que vira pedra e se desfaz, e o nome do time. Uma linha revela o logo no quadro dele e segue até o
//! fim, pintando o interior na cor do time, e um raio de luz corre nas bordas. No fim a faixa volta para trás da
//! barra; depois da do Morgard, entra o Power Play.

use std::sync::Mutex;

use mod_api_stable::StableClient;

use crate::theme::{self, crisp, place, put, put_at, set, show, title_font, Theme};
use crate::lang::say;
use crate::{buff, lock, log_line, SIDES};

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
            Monster::Morgard => Look { id: "morgard", title: "SLAYED THE MORGARD", colors: ["#7a3fc0ff", "#2a1a48ff", "#c08cffff"], dead: (13, 0.07) },
            Monster::Serpen => Look { id: "serpen", title: "SLAYED THE SERPEN", colors: ["#3c8f42ff", "#16301dff", "#8fe08aff"], dead: (8, 0.11) },
        }
    }
}

/// Filha do `blue_bar`, criada antes da barra: fica atrás dela.
const ROOT: &str = "ingame.header.blue_bar.sb_slain";
pub const W: f32 = 512.0;
const H: f32 = 84.0;
/// No lugar, encostada embaixo da barra.
const X: f32 = 960.0 - W / 2.0;
const Y: f32 = theme::HEIGHT - 2.0;
/// Quadro do monstro (tools/make_monsters.py) e a faixa da cor do time ao lado dele.
const FACE: (f32, f32) = (150.0, 76.0);
const BAND: f32 = 6.0;
const BACK: &str = "#14131fff";
const TEXT_X: f32 = BAND + FACE.0 + 12.0;
const TEXT_W: f32 = W - TEXT_X - 14.0;
/// Linha entre o nome do time e o título.
const LINE_Y: f32 = 46.0;

/// Fim de cada etapa: desce, o monstro respira, morre, e a faixa vai embora.
const DROP: f32 = 0.35;
const IDLE: f32 = 1.2;
const LEAVE: f32 = 5.3;
pub const TIME: f32 = 5.7;
/// Vão entre o aviso e a lista de abates do jogo, que desce enquanto ele está na tela.
const KILLS: &str = "ingame.kills";
const KILLS_GAP: f32 = 6.0;
/// Onde o jogo põe a lista. None = não deu para medir, e ela fica onde está.
static KILLS_Y: Mutex<Option<f32>> = Mutex::new(None);
const IDLE_FRAME: f32 = 0.16;
/// Lado do logo no quadro do monstro.
const LOGO: f32 = 70.0;
/// Quanto a linha leva para atravessar tudo, a grossura dela e o rastro.
const SWEEP: f32 = 1.1;
pub const BEAM: f32 = 2.0;
pub const TRAIL: f32 = 14.0;
/// Discretos (pedido do autor): quanto a linha e o rastro cobrem.
pub const SOFT: [&str; 2] = ["b0", "18"];
/// Quanto escurecer a cor do time no fundo, para o nome e um logo da mesma cor aparecerem nele.
const FILL: f32 = 0.6;
/// Interior da faixa, depois da cor do time.
const ROOM: f32 = W - BAND - 4.0;
/// O raio da borda sai com a linha no meio do caminho e fecha a volta depois dela.
const RAY: f32 = 0.6;
const RAY_TIME: f32 = 1.1;
/// Pedaços do raio, do fundo para a frente: nome, comprimento, quanto têm de branco e transparência.
const LIGHTS: [(&str, f32, f32, &str); 3] = [("haze", 190.0, 0.0, "60"), ("tail", 100.0, 0.0, "ff"), ("head", 30.0, 0.35, "ff")];
/// Cobre a borda preta e a moldura.
const LIGHT_H: f32 = 4.0;

pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    let label = |id: &str| format!(r#"#{id}:label {{ @"asset/base/style/main#bold_label"; align_y: Center; text: ""; ignore_event: true; }}"#);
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
    {}
  }}
}}"##,
        W - 4.0,
        H - 4.0,
        W - 8.0,
        H - 8.0,
        label("name"),
        label("title"),
        lights(),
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

/// `y` da faixa: desce rápido e para suave; na saída, o contrário.
fn top(t: f32) -> f32 {
    let hidden = (1.0 - (t / DROP).clamp(0.0, 1.0)).powi(3) + ((t - LEAVE) / (TIME - LEAVE)).clamp(0.0, 1.0).powi(3);
    (Y - H * hidden).round()
}

/// `y` da lista de abates com o aviso terminando em `bottom`.
fn kills_y(home: f32, bottom: f32) -> f32 {
    home.max(bottom + KILLS_GAP)
}

/// Prepara a faixa do monstro para o time do lado `s`, com o nome completo dele ou, sem ele, o que está no topo.
pub fn start(ctx: &mut StableClient<'_>, t: &Theme, monster: Monster, s: usize, name: Option<&str>, logo: Option<&str>) {
    let look = monster.look();
    theme::forget();
    *lock(&KILLS_Y) = ctx.ui_node_rect(KILLS).map(|r| r.1).filter(|y| *y > 0.0);
    let name = name.map(String::from).or_else(|| ctx.ui_text(&format!("ingame.header.sb_name_{}", SIDES[s]))).unwrap_or_default();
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
    place(ctx, &inside("line"), s, (TEXT_X, LINE_Y, TEXT_W, 2.0), &format!("color: {};", look.colors[0]));
    place(ctx, &inside("name"), s, (TEXT_X, 8.0, TEXT_W, crisp(size, 36.0)), &format!("align_x: {align}; color: #f4f4f4ff; {}", title_font(size)));
    place(ctx, &inside("title"), s, (TEXT_X, 51.0, TEXT_W, 25.0), &format!("align_x: {align}; color: {}; {}", look.colors[2], title_font(20)));
    ctx.ui_set_text(&inside("name"), &name);
    ctx.ui_set_text(&inside("title"), say(look.title));
    let has_buff = buff::start(ctx, monster, s, look.id);
    ctx.ui_set_visible(&format!("{ROOT}.has_buff"), has_buff);
}

/// Um quadro, `time` segundos depois do começo. Em `TIME`, some.
pub fn draw(ctx: &mut StableClient<'_>, t: &Theme, monster: Monster, s: usize, time: f32) {
    let inside = |node: &str| format!("{ROOT}.in.{node}");
    let colors = monster.look().colors;
    let color = t.accent[s];
    let has_buff = ctx.ui_visible(&format!("{ROOT}.has_buff")).unwrap_or(false);
    let sweep = time - sweep_start(monster);
    let (x, ray) = ((W * ease(sweep / SWEEP)).round(), (sweep - RAY) / RAY_TIME);
    put(ctx, &format!("{ROOT}.frame"), &format!("color: {};", colors[0]));
    draw_ray(ctx, &format!("{ROOT}.painted"), &format!("{ROOT}.in"), s, (W, H), 0.0, ray, color);
    // As letras não têm como mudar pela metade: mudam enquanto a linha passa por elas.
    let title = theme::blend(colors[2], &theme::blend(&theme::readable(color), "#ffffff", 0.6), (x - TEXT_X) / TEXT_W);
    put(ctx, &inside("title"), &format!("color: {title};"));
    put_at(ctx, &inside("paint"), s, (TEXT_X, LINE_Y, (x - TEXT_X).clamp(0.0, TEXT_W), 2.0), &format!("color: {color}ff;"));
    let x_in = (x - BAND).clamp(0.0, ROOM);
    let on = if x_in < ROOM { 1.0 } else { 0.0 };
    let mut strip = |node: &str, from: f32, to: f32, color: &str| {
        put_at(ctx, &inside(node), s, (BAND + from, 4.0, to - from, FACE.1), &format!("color: {color};"));
    };
    // A tampa é o fundo do monstro e esconde o logo até a linha passar.
    strip("team", 0.0, x_in, &theme::darken(color, FILL));
    strip("cover", x_in.min(FACE.0), FACE.0, colors[1]);
    strip("trail", (x_in - TRAIL * on).max(0.0), x_in, &format!("{color}{}", SOFT[1]));
    strip("beam", (x_in - BEAM * on).max(0.0), x_in, &format!("{color}{}", SOFT[0]));
    put(ctx, ROOT, &format!("y: {}px;", top(time)));
    let mut bottom = top(time) + H;
    if has_buff {
        bottom += buff::draw(ctx, time, top(time) + H, LEAVE, s, (x, ray), [&colors, &[color, &theme::shade(color), &theme::readable(color)]]);
    }
    if let Some(y) = *lock(&KILLS_Y) {
        put(ctx, KILLS, &format!("y: {}px;", kills_y(y, bottom)));
    }
    let tag = face(monster, time);
    show(ctx, &format!("{ROOT}.in.face"), tag.is_some());
    if let Some(tag) = tag {
        put(ctx, &format!("{ROOT}.in.face"), &format!(r#"rect_tag: "{tag}";"#));
    }
    show(ctx, ROOT, time < TIME);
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
    fn kill_feed_is_never_covered() {
        assert_eq!((kills_y(141.0, top(0.0) + H), kills_y(141.0, top(TIME) + H)), (141.0, 141.0));
        assert!(kills_y(141.0, Y + H + buff::H) >= Y + H + buff::H);
    }

    #[test]
    fn ray_goes_around_each_box_and_ends() {
        for (w, h) in [(W, H), (W, buff::H), (210.0, 62.0)] {
            assert_eq!((painted(front(-1.0, w, h), w, h), painted(front(1.0, w, h), w, h)), (0.0, w - 4.0));
            // A moldura vai atrás da ponta do raio, e as duas pontas se encontram no meio do outro lado.
            assert_eq!(light(h / 2.0 + 100.0, 30.0, w, h)[1], (70.0, 0.0, 30.0, LIGHT_H));
            assert_eq!(painted(h / 2.0 + 100.0, w, h), 100.0 - 2.0);
            assert_eq!(light(w + h, 15.0, w, h)[2], (w - LIGHT_H, h / 2.0 - 15.0, LIGHT_H, 15.0));
            // O rastro opaco cobre o outro lado até ele ser pintado, e no fim não sobra luz.
            assert!(LIGHTS[1].1 >= h / 2.0);
            assert!(LIGHTS.iter().all(|(_, length, ..)| light(front(1.0, w, h), *length, w, h).iter().all(|(_, _, wide, tall)| *wide == 0.0 || *tall == 0.0)));
        }
    }

    #[test]
    fn line_passes_after_the_monster_is_gone() {
        for monster in [Monster::Morgard, Monster::Serpen] {
            assert_eq!(face(monster, sweep_start(monster) + 0.001), None);
            assert!(LEAVE - buff::MOVE - sweep_start(monster) - RAY - RAY_TIME >= 0.5 && RAY < SWEEP);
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
