//! "Power Play" do Morgard, como o do Barão nas transmissões: enquanto um time tem o buff, mostra
//! quanto tempo falta e o ouro que o time fez desde o início dele.
//!
//! O aviso original do jogo sai da tela, mas continua sendo a fonte: o jogo o mostra só durante o
//! buff e escreve nele o tempo que falta.

use std::time::{Duration, Instant};

use mod_api_stable::StableClient;

use crate::focus::{clock_seconds, screen_second, team_gold};
use crate::theme::{font, place, set, Theme};
use crate::slain::{self, Monster};
use crate::{data_dir, log_line, SIDES};

const W: f32 = 210.0;
const H: f32 = 62.0;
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
}

/// Onde o quadro fica: do lado de fora da barra, junto do time.
pub fn corner(t: &Theme, s: usize) -> (f32, f32, f32, f32) {
    let x = 960.0 - t.width / 2.0 - W;
    (if s == 0 { x } else { 1920.0 - x - W }, 0.0, W, H)
}

pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    let label = |id: &str, x: f32, y: f32, w: f32, h: f32, size: u32, align: &str| {
        format!(
            r#"#{id}:label {{ @"asset/base/style/main#bold_label"; {} x: {x}px; y: {y}px; width: {w}px; height: {h}px; align_x: {align}; align_y: Center; text: ""; ignore_event: true; }}"#,
            font(size)
        )
    };
    for side in SIDES {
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
    let x = 960.0 - t.width / 2.0 - W;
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
    fn announce(&mut self, ctx: &mut StableClient<'_>, t: &Theme, monster: Monster, s: usize) {
        slain::start(ctx, t, monster, s);
        self.slain = Some((monster, s, 0.0, Instant::now()));
    }

    /// Um quadro do aviso. No fim dele, o Power Play aparece no lugar.
    pub fn step(&mut self, ctx: &mut StableClient<'_>, t: &Theme) {
        let Some((monster, s, time, last)) = self.slain else { return };
        slain::draw(ctx, t, monster, s, time);
        if time < slain::TIME {
            self.slain = Some((monster, s, time + last.elapsed().as_secs_f32().clamp(0.001, 0.05), Instant::now()));
        } else {
            self.slain = None;
            if monster == Monster::Morgard {
                ctx.ui_set_visible(&format!("ingame.header.sb_power_{}", SIDES[s]), self.active[s].is_some());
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
                }
                ctx.ui_set_visible(&root, !announce);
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
    fn gold_is_relative_to_the_start() {
        assert_eq!(made(20000.0, 22100.0), "+2,100");
        assert_eq!(made(20000.0, 20000.0), "+0");
        assert_eq!(made(20000.0, 19000.0), "+0");
    }
}
