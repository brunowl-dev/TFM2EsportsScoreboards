//! "Power Play" do Morgard, como o do Barão nas transmissões: enquanto um time tem o buff, mostra
//! quanto tempo falta e o ouro que o time fez desde o início dele.
//!
//! O aviso original do jogo sai da tela, mas continua sendo a fonte: o jogo o mostra só durante o
//! buff e escreve nele o tempo que falta.

use std::time::{Duration, Instant};

use mod_api_stable::StableClient;

use crate::focus::{clock_seconds, screen_second, team_gold};
use crate::theme::{font, narrow_font, place, set, Theme};
use crate::opening::COLORS;
use crate::slain::{self, Monster};
use crate::{data_dir, log_line, SIDES};

const W: f32 = 210.0;
const H: f32 = 62.0;
/// Entrada (pedido do autor): uma linha na cor do time desce e constrói o quadro de cima para baixo, as peças
/// caem no lugar, e dois rastros de luz saem do meio de cima, contornam a borda, um para
/// cada lado, e se encontram embaixo: primeiro roxos e depois na cor do time.
const BUILD: f32 = 0.9;
const DROP: f32 = 0.4;
const TIP_H: f32 = 8.0;
/// Peça, `y` final e quando começa a cair.
const PIECES: [(&str, f32, f32); 5] = [("face", 4.0, BUILD), ("coin", 7.0, 1.05), ("gold", 4.0, 1.05), ("track", 31.0, 1.2), ("time", 27.0, 1.2)];
/// Fim da tarja se esticando.
const STRIP: f32 = 1.5;
/// Começo de cada volta dos rastros, quanto ela dura e a cor. None = a do time.
const LAPS: [(f32, Option<&str>); 2] = [(1.6, Some("#b45cff")), (2.9, None)];
const LAP: f32 = 1.3;
const ENTER: f32 = 4.2;
/// Rastro e ponta da luz, com o comprimento, e a grossura dos dois.
const GLOW: [(&str, f32); 2] = [("tail", 110.0), ("head", 28.0)];
const GLOW_H: f32 = 4.0;
/// Do meio de cima ao meio de baixo.
const AROUND: f32 = W + H;
/// Logo que a tela abre, um buff que já existia não é um Morgard que acabou de morrer.
const SETTLE: Duration = Duration::from_secs(3);
const BAR_W: f32 = 124.0;

struct Active {
    /// Ouro do time quando o buff apareceu na tela.
    base: f32,
    /// Maior tempo restante visto: o tamanho da barra cheia.
    full: usize,
    /// false = o buff de mentira do teste.
    real: bool,
}

#[derive(Default)]
pub struct PowerPlay {
    active: [Option<Active>; 2],
    since: Option<Instant>,
    /// Aviso de monstro morto na tela: qual, lado, segundos e o último quadro.
    slain: Option<(Monster, usize, f32, Instant)>,
    /// Mortes à espera do aviso que está na tela.
    queue: Vec<(Monster, usize)>,
    /// Serpens de cada lado na última leitura do topo.
    serpens: [Option<u32>; 2],
    /// Logo de cada time, do save.
    pub logos: [Option<String>; 2],
    /// Nome completo do time de cada lado.
    pub names: [Option<String>; 2],
    /// Quando cada quadro começou a entrar.
    entering: [Option<Instant>; 2],
}

/// Distância do quadro à borda da tela: ele fica do lado de fora da barra, junto do time.
fn home(t: &Theme) -> f32 {
    960.0 - t.width / 2.0 - W
}

/// De 0 a 1 entre `from` e `to`, rápido no começo e suave no fim.
fn ease(time: f32, from: f32, to: f32) -> f32 {
    1.0 - (1.0 - ((time - from) / (to - from)).clamp(0.0, 1.0)).powi(3)
}

/// Altura do quadro se construindo.
fn height(time: f32) -> f32 {
    let k = (time / BUILD).clamp(0.0, 1.0);
    (TIP_H + (H - TIP_H) * k * k * (3.0 - 2.0 * k)).round()
}

/// Pedaços de um rastro (em cima, do lado e embaixo), com a frente a `front` pixels do meio de cima, pela borda.
/// O outro rastro é o espelho.
fn glow(front: f32, length: f32) -> [(f32, f32, f32, f32); 3] {
    let half = W / 2.0;
    let piece = |start: f32, size: f32| {
        let from = (front - length - start).clamp(0.0, size).round();
        (from, (front - start).clamp(0.0, size).round() - from)
    };
    let (top, side, bottom) = (piece(0.0, half), piece(half, H), piece(half + H, half));
    [
        (half + top.0, 0.0, top.1, GLOW_H),
        (W - GLOW_H, side.0, GLOW_H, side.1),
        (W - bottom.0 - bottom.1, H - GLOW_H, bottom.1, GLOW_H),
    ]
}

/// Um quadro da entrada. Em `ENTER`, tudo está no lugar.
fn draw_entry(ctx: &mut StableClient<'_>, t: &Theme, s: usize, time: f32) {
    let root = format!("ingame.header.sb_power_{}", SIDES[s]);
    let h = height(time);
    place(ctx, &root, s, (home(t), 0.0, W, h), "");
    set(ctx, &format!("{root}.frame"), &format!("height: {}px;", h - 4.0));
    set(ctx, &format!("{root}.bg"), &format!("height: {}px;", h - 8.0));
    let tip = (TIP_H * (1.0 - ease(time, BUILD, BUILD + 0.2))).round();
    set(ctx, &format!("{root}.tip"), &format!("height: {tip}px;"));
    for (node, y, start) in PIECES {
        // Antes da hora, acima da tela.
        let y = if time < start { -100.0 } else { (y - 40.0 * (1.0 - ease(time, start, start + DROP))).round() };
        set(ctx, &format!("{root}.{node}"), &format!("y: {y}px;"));
    }
    set(ctx, &format!("{root}.strip"), &format!("width: {}px;", ((W - 8.0) * ease(time, BUILD, STRIP)).round()));
    ctx.ui_set_visible(&format!("{root}.strip.title"), time >= STRIP);
    let Some((start, color)) = LAPS.iter().rev().find(|(start, _)| time >= *start) else { return };
    let color = color.unwrap_or(t.accent[s]);
    // O rastro inteiro some no ponto de encontro antes de a volta acabar.
    let k = (time - start) / LAP;
    for (part, length) in GLOW {
        let alpha = if part == "tail" { "a0" } else { "ff" };
        for (i, (x, y, w, h)) in glow(k * (AROUND + GLOW[0].1), length).into_iter().enumerate() {
            for mirror in 0..2 {
                let node = format!("{root}.{part}{mirror}{i}");
                place(ctx, &node, mirror, (x, y, w, h), &format!("color: {color}{alpha};"));
                ctx.ui_set_visible(&node, w > 0.0 && h > 0.0);
            }
        }
    }
}

pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    let label = |id: &str, x: f32, y: f32, w: f32, h: f32, size: u32, align: &str| {
        format!(
            r#"#{id}:label {{ @"asset/base/style/main#bold_label"; {} x: {x}px; y: {y}px; width: {w}px; height: {h}px; align_x: {align}; align_y: Center; text: ""; ignore_event: true; }}"#,
            font(size)
        )
    };
    for (s, side) in SIDES.iter().enumerate() {
        let color = COLORS[s];
        let glow: String = GLOW
            .iter()
            .flat_map(|(part, _)| ["00", "01", "02", "10", "11", "12"].map(|i| format!("#{part}{i}:color {{ visible: false; width: 0px; height: 0px; color: #ffffffff; ignore_event: true; }} ")))
            .collect();
        let source = format!(
            r##"sb_power_{side}:empty {{ visible: false; ignore_event: true;
  #edge:color {{ width: 100%; height: 100%; color: #06070bff; ignore_event: true; }}
  #frame:color {{ x: 2px; y: 2px; width: {}px; height: 58px; color: #7a3fc0ff; ignore_event: true; }}
  #bg:color {{ x: 4px; y: 4px; width: {}px; height: 54px; color: #14131fff; ignore_event: true; }}
  #face:color {{ x: 4px; y: 4px; width: 36px; height: 36px; color: #2a1a48ff; ignore_event: true;
    #icon:image {{ x: 7px; y: 9px; width: 22px; height: 18px; sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/icons"; rect_tag: "morgard"; color: #c08cffff; ignore_event: true; }}
  }}
  #coin:image {{ x: 50px; y: 7px; width: 18px; height: 18px; sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/icons"; rect_tag: "gold"; color: #ffd35aff; ignore_event: true; }}
  {gold}
  #track:color {{ x: 46px; y: 31px; width: {BAR_W}px; height: 6px; color: #2a1a3cff; ignore_event: true;
    #left:color {{ width: 0px; height: 100%; color: #9a3df2ff; ignore_event: true; }} }}
  {time}
  #strip:color {{ x: 4px; y: 38px; width: {}px; height: 20px; color: #2a1a48ff; ignore_event: true;
    {title}
  }}
  #tip:color {{ anchor_y: 1; pivot_y: 1; width: 100%; height: 0px; color: {color}ff; ignore_event: true; }}
  {glow}
}}"##,
            W - 4.0,
            W - 8.0,
            W - 8.0,
            gold = label("gold", 74.0, 4.0, 128.0, 25.0, 24, "Left"),
            time = label("time", 170.0, 27.0, 34.0, 12.0, 12, "Right"),
            title = label("title", 0.0, 0.0, W - 8.0, 20.0, 12, "Center"),
        );
        log_line(&format!("power play {side}: {}", ctx.ui_spawn_source("ingame.header", &source)));
        ctx.ui_set_text(&format!("ingame.header.sb_power_{side}.strip.title"), "MORGARD POWER PLAY");
    }
}

/// Do lado de fora da barra, na altura dela, junto do time que tem o buff.
pub fn apply_theme(ctx: &mut StableClient<'_>, t: &Theme) {
    let x = home(t);
    for (s, side) in SIDES.iter().enumerate() {
        place(ctx, &format!("ingame.header.sb_power_{side}"), s, (x, 0.0, W, H), "");
        set(ctx, &format!("ingame.header.sb_power_{side}.tip"), &format!("color: {}ff;", t.accent[s]));
        for (node, font) in [("gold", font(24)), ("time", font(12)), ("strip.title", narrow_font(12))] {
            set(ctx, &format!("ingame.header.sb_power_{side}.{node}"), &font);
        }
    }
}

/// Tempo no fim do texto do aviso: "Morgard 1:05" ou "Morgard 65s" = 65.
fn seconds_left(text: &str) -> Option<usize> {
    let last = text.split(|c: char| !c.is_ascii_digit() && c != ':').filter(|p| p.contains(|c: char| c.is_ascii_digit())).last()?;
    clock_seconds(last).or_else(|| last.trim_matches(':').parse().ok())
}

/// 3360 = "3,360".
fn thousands(n: f32) -> String {
    let n = n.abs().round() as u32;
    if n < 1000 { n.to_string() } else { format!("{},{:03}", n / 1000, n % 1000) }
}

/// Ouro que o time fez desde o começo do buff. Voltar no tempo pode dar menos que zero.
fn made(base: f32, now: f32) -> String {
    format!("+{}", thousands((now - base).max(0.0)))
}

/// O contador subiu. Voltar no tempo o faz descer.
fn killed(before: Option<u32>, now: Option<u32>) -> bool {
    matches!((before, now), (Some(a), Some(b)) if b > a)
}

fn is_new(active: &Option<Active>, real: bool) -> bool {
    active.as_ref().map_or(true, |a| a.real != real)
}

impl PowerPlay {
    /// Que times têm o buff do Morgard, desde o aviso que vem antes do quadro.
    pub fn active(&self) -> [bool; 2] {
        self.active.each_ref().map(Option::is_some)
    }

    /// Mostra o quadro, com a entrada.
    fn enter(&mut self, ctx: &mut StableClient<'_>, t: &Theme, s: usize) {
        draw_entry(ctx, t, s, 0.0);
        ctx.ui_set_visible(&format!("ingame.header.sb_power_{}", SIDES[s]), true);
        self.entering[s] = Some(Instant::now());
    }

    fn announce(&mut self, ctx: &mut StableClient<'_>, t: &Theme, monster: Monster, s: usize) {
        slain::start(ctx, t, monster, s, self.names[s].as_deref(), self.logos[s].as_deref());
        self.slain = Some((monster, s, 0.0, Instant::now()));
    }

    /// Um quadro do aviso. No fim dele, o Power Play aparece no lugar.
    pub fn step(&mut self, ctx: &mut StableClient<'_>, t: &Theme) {
        for s in 0..2 {
            let Some(start) = self.entering[s] else { continue };
            let time = start.elapsed().as_secs_f32();
            draw_entry(ctx, t, s, time);
            if time >= ENTER {
                self.entering[s] = None;
            }
        }
        if self.slain.is_none() && !self.queue.is_empty() {
            let (monster, s) = self.queue.remove(0);
            self.announce(ctx, t, monster, s);
        }
        let Some((monster, s, time, last)) = self.slain else { return };
        slain::draw(ctx, t, monster, s, time);
        if time < slain::TIME {
            self.slain = Some((monster, s, time + last.elapsed().as_secs_f32().clamp(0.001, 0.05), Instant::now()));
        } else {
            self.slain = None;
            if monster == Monster::Morgard && self.active[s].is_some() {
                self.enter(ctx, t, s);
            }
        }
    }

    pub fn update(&mut self, ctx: &mut StableClient<'_>, t: &Theme) {
        let settled = self.since.get_or_insert_with(Instant::now).elapsed() >= SETTLE;
        // Só para teste: com este arquivo na pasta do log, o azul finge ter o buff.
        let fake = data_dir().join("teste_morgard.txt").exists();
        for (s, side) in SIDES.iter().enumerate() {
            let count = ctx.ui_text(&format!("ingame.header.{side}_stat.serpen.value")).and_then(|v| v.trim().parse::<u32>().ok());
            // Só para teste: criar este arquivo conta como um Serpen a mais do azul.
            let count = count.map(|n| n + u32::from(s == 0 && data_dir().join("teste_serpen.txt").exists()));
            if settled && killed(self.serpens[s], count) {
                self.queue.push((Monster::Serpen, s));
            } else if killed(count, self.serpens[s]) {
                // Voltaram no tempo: essa morte ainda não aconteceu.
                self.queue.retain(|q| *q != (Monster::Serpen, s));
            }
            self.serpens[s] = count;
            let game = format!("ingame.header.{side}_morgard_buff");
            let root = format!("ingame.header.sb_power_{side}");
            let real = ctx.ui_visible(&game).unwrap_or(false);
            if !real && !(fake && settled && s == 0) {
                if self.active[s].take().is_some() {
                    ctx.ui_set_visible(&root, false);
                    self.queue.retain(|q| *q != (Monster::Morgard, s));
                }
                continue;
            }
            let Some(now) = team_gold(ctx, side) else { continue };
            let text = ctx.ui_text(&format!("{game}.text")).unwrap_or_default();
            let left = if real { seconds_left(&text) } else { Some(120 - screen_second(ctx) % 120) };
            // Morgard de verdade durante o teste: recomeça a conta.
            if is_new(&self.active[s], real) {
                self.active[s] = None;
                log_line(&format!("power play {side}: aviso={text:?} falta={left:?} ouro={now:?}"));
                if settled {
                    // O do Morgard vai para a frente da fila.
                    self.queue.insert(0, (Monster::Morgard, s));
                } else {
                    self.enter(ctx, t, s);
                }
            }
            let active = self.active[s].get_or_insert(Active { base: now, full: 1, real });
            active.full = active.full.max(left.unwrap_or(0));
            let gold = made(active.base, now);
            ctx.ui_set_text(&format!("{root}.gold"), &gold);
            let time = left.map(|t| format!("{}:{:02}", t / 60, t % 60)).unwrap_or_default();
            ctx.ui_set_text(&format!("{root}.time"), &time);
            let bar = BAR_W * left.unwrap_or(0) as f32 / active.full as f32;
            set(ctx, &format!("{root}.track.left"), &format!("width: {}px;", bar.round()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_time_left() {
        assert_eq!(seconds_left("Morgard 1:05"), Some(65));
        assert_eq!(seconds_left("Morgard buff 65s"), Some(65));
        assert_eq!(seconds_left("Morgard"), None);
    }

    #[test]
    fn real_buff_restarts_the_test_one() {
        let active = |real| Some(Active { base: 0.0, full: 1, real });
        assert!(is_new(&None, true) && is_new(&active(false), true));
        assert!(!is_new(&active(true), true) && !is_new(&active(false), false));
    }

    #[test]
    fn only_a_new_serpen_is_announced() {
        assert!(killed(Some(0), Some(1)) && !killed(Some(1), Some(1)) && !killed(Some(2), Some(1)));
        assert!(!killed(None, Some(3)) && !killed(Some(1), None));
    }

    #[test]
    fn entry_ends_in_place() {
        assert_eq!((height(0.0), height(BUILD), height(ENTER)), (TIP_H, H, H));
        assert!(PIECES.iter().all(|(_, _, start)| *start >= BUILD && start + DROP <= ENTER) && STRIP <= ENTER);
        assert!(LAPS.iter().all(|(start, _)| *start >= STRIP && start + LAP <= ENTER + 0.001));
    }

    #[test]
    fn glow_runs_along_the_border() {
        for n in 0..=(AROUND + 110.0) as u32 {
            let parts = glow(n as f32, 110.0);
            assert!(parts.iter().all(|(x, y, w, h)| *x >= 0.0 && *y >= 0.0 && *w >= 0.0 && *h >= 0.0 && x + w <= W && y + h <= H));
        }
        // No meio da volta o rastro está inteiro, dobrando a esquina; no fim, sumiu.
        let long = |p: [(f32, f32, f32, f32); 3]| p[0].2 + p[1].3 + p[2].2;
        assert_eq!((long(glow(W / 2.0 + 20.0, 110.0)), long(glow(AROUND + 110.0, 110.0))), (110.0, 0.0));
        // Chegam juntos ao meio de baixo.
        assert_eq!(glow(AROUND, 110.0)[2].0, W / 2.0);
    }

    #[test]
    fn gold_is_relative_to_the_start() {
        assert_eq!(made(20000.0, 22100.0), "+2,100");
        assert_eq!(made(20000.0, 20000.0), "+0");
        assert_eq!(made(20000.0, 19000.0), "+0");
    }
}
