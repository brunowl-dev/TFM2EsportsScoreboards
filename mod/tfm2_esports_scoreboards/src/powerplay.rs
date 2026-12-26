//! "Power Play" do Morgard, como o do Barão nas transmissões: enquanto um time tem o buff, mostra
//! quanto tempo falta e o ouro que o time fez desde o início dele.
//!
//! O aviso original do jogo sai da tela, mas continua sendo a fonte: o jogo o mostra só durante o
//! buff e escreve nele o tempo que falta.

use std::time::{Duration, Instant};

use mod_api_stable::StableClient;

use crate::focus::{clock_seconds, screen_second, team_gold};
use crate::theme::{font, place, set, Theme};
use crate::opening::COLORS;
use crate::slain::{self, Monster};
use crate::{data_dir, log_line, SIDES};

const W: f32 = 210.0;
const H: f32 = 62.0;
/// Entrada (pedido do autor): uma linha na cor do time desce e constrói o quadro de cima para baixo, as peças
/// caem no lugar, e dois brilhos correm de ponta a ponta: um roxo e depois um na cor do time.
const BUILD: f32 = 0.45;
const DROP: f32 = 0.25;
const TIP_H: f32 = 8.0;
/// Peça, `y` final e quando começa a cair.
const PIECES: [(&str, f32, f32); 5] = [("face", 4.0, BUILD), ("coin", 7.0, 0.51), ("gold", 4.0, 0.51), ("track", 31.0, 0.57), ("time", 27.0, 0.57)];
/// Fim da tarja se esticando.
const STRIP: f32 = 0.75;
/// Começo de cada brilho, quanto ele leva para atravessar o quadro e a largura.
const GLINTS: [f32; 2] = [0.85, 1.3];
const RUN: f32 = 0.45;
const GLINT_W: f32 = 44.0;
const ENTER: f32 = 1.75;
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
    /// Serpens de cada lado na última leitura do topo.
    serpens: [Option<u32>; 2],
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

/// Começo e largura do brilho `i`, a partir da ponta de onde ele sai. Não passa das bordas do quadro.
fn glint(i: usize, time: f32) -> (f32, f32) {
    let front = (W + GLINT_W) * ((time - GLINTS[i]) / RUN).clamp(0.0, 1.0);
    let start = (front - GLINT_W).clamp(0.0, W).round();
    (start, front.min(W).round() - start)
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
    for i in 0..GLINTS.len() {
        let (x, w) = glint(i, time);
        let node = format!("{root}.glint{i}");
        set(ctx, &node, &format!("x: {}px; width: {w}px;", if s == 0 { x } else { -x }));
        ctx.ui_set_visible(&node, w > 0.0);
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
        // Correm da borda da tela para o placar, com a frente mais clara.
        let glints: String = ["#b06cff", color]
            .iter()
            .enumerate()
            .map(|(i, c)| {
                format!(
                    r##"#glint{i}:color {{ visible: false; anchor_x: {s}; pivot_x: {s}; width: 0px; height: 100%; color: {c}90; ignore_event: true;
    #lit:color {{ anchor_x: {front}; pivot_x: {front}; width: 4px; height: 100%; color: #ffffffd0; ignore_event: true; }} }} "##,
                    front = 1 - s
                )
            })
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
  {glints}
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
        for (node, size) in [("gold", 24), ("time", 12), ("strip.title", 12)] {
            set(ctx, &format!("ingame.header.sb_power_{side}.{node}"), &font(size));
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
    /// Mostra o quadro, com a entrada.
    fn enter(&mut self, ctx: &mut StableClient<'_>, t: &Theme, s: usize) {
        draw_entry(ctx, t, s, 0.0);
        ctx.ui_set_visible(&format!("ingame.header.sb_power_{}", SIDES[s]), true);
        self.entering[s] = Some(Instant::now());
    }

    fn announce(&mut self, ctx: &mut StableClient<'_>, t: &Theme, monster: Monster, s: usize) {
        slain::start(ctx, t, monster, s);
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
        let Some((monster, s, time, last)) = self.slain else { return };
        slain::draw(ctx, monster, time);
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
            if settled && self.slain.is_none() && killed(self.serpens[s], count) {
                self.announce(ctx, t, Monster::Serpen, s);
            }
            self.serpens[s] = count;
            let game = format!("ingame.header.{side}_morgard_buff");
            let root = format!("ingame.header.sb_power_{side}");
            let real = ctx.ui_visible(&game).unwrap_or(false);
            if !real && !(fake && settled && s == 0) {
                if self.active[s].take().is_some() {
                    ctx.ui_set_visible(&root, false);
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
                // Um aviso de cada vez, e o do Morgard passa na frente do Serpen.
                let announce = settled && !matches!(self.slain, Some((Monster::Morgard, ..)));
                if announce {
                    self.announce(ctx, t, Monster::Morgard, s);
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
        for i in 0..GLINTS.len() {
            assert_eq!((glint(i, GLINTS[i]).1, glint(i, ENTER).1), (0.0, 0.0));
            assert!((0..200).map(|n| glint(i, n as f32 / 100.0)).all(|(x, w)| x >= 0.0 && w >= 0.0 && x + w <= W));
        }
    }

    #[test]
    fn gold_is_relative_to_the_start() {
        assert_eq!(made(20000.0, 22100.0), "+2,100");
        assert_eq!(made(20000.0, 20000.0), "+0");
        assert_eq!(made(20000.0, 19000.0), "+0");
    }
}
