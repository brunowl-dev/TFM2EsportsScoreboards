//! "Power Play" do Morgard, como o do Barão nas transmissões: enquanto um time tem o buff, mostra
//! quanto tempo falta e o ouro desde o início dele.
//!
//! O aviso original do jogo sai da tela, mas continua sendo a fonte: o jogo o mostra só durante o
//! buff e escreve nele o tempo que falta.

use mod_api_stable::StableClient;

use crate::focus::{clock_seconds, screen_second, team_gold};
use crate::theme::{font, place, set, Theme};
use crate::{data_dir, log_line, SIDES};

const W: f32 = 210.0;
const BAR_W: f32 = 124.0;

struct Active {
    /// Ouro de cada lado quando o buff apareceu na tela.
    base: [f32; 2],
    /// Maior tempo restante visto: o tamanho da barra cheia.
    full: usize,
    /// false = o buff de mentira do teste.
    real: bool,
}

#[derive(Default)]
pub struct PowerPlay([Option<Active>; 2]);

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
    #icon:image {{ x: 4px; y: 4px; width: 28px; height: 28px; sample_linear: false; source: "asset/base/ui/icons/morgard"; color: #c08cffff; ignore_event: true; }}
  }}
  {diff} {gold}
  #sep:color {{ x: 131px; y: 8px; width: 1px; height: 16px; color: #ffffff40; ignore_event: true; }}
  #track:color {{ x: 46px; y: 31px; width: {BAR_W}px; height: 6px; color: #2a1a3cff; ignore_event: true;
    #left:color {{ width: 0px; height: 100%; color: #9a3df2ff; ignore_event: true; }} }}
  {time}
  #strip:color {{ x: 4px; y: 38px; width: {}px; height: 20px; color: #1b2280ff; ignore_event: true;
    #sponsor:image {{ width: 41px; height: 20px; sample_linear: true; source: "asset/{mod_id}/aseprite_resources/ui/logos"; rect_tag: "sponsor"; ignore_event: true; }}
    {title}
  }}
}}"##,
            W - 4.0,
            W - 8.0,
            W - 8.0,
            diff = label("diff", 42.0, 5.0, 88.0, 22.0, 20, "Center"),
            gold = label("gold", 134.0, 5.0, 70.0, 22.0, 20, "Center"),
            time = label("time", 170.0, 27.0, 36.0, 11.0, 12, "Center"),
            title = label("title", 43.0, 0.0, 157.0, 20.0, 12, "Center"),
        );
        log_line(&format!("power play {side}: {}", ctx.ui_spawn_source("ingame.header", &source)));
        ctx.ui_set_text(&format!("ingame.header.sb_power_{side}.strip.title"), "MORGARD POWER PLAY");
    }
}

/// Do lado de fora da barra, na altura dela, junto do time que tem o buff.
pub fn apply_theme(ctx: &mut StableClient<'_>, t: &Theme) {
    let x = 960.0 - t.width / 2.0 - W;
    for (s, side) in SIDES.iter().enumerate() {
        place(ctx, &format!("ingame.header.sb_power_{side}"), s, (x, 0.0, W, crate::theme::HEIGHT), "");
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

/// Vantagem ganha sobre o adversário e ouro feito pelo time do lado `s` desde o começo do buff.
fn swing(s: usize, base: [f32; 2], now: [f32; 2]) -> (String, String) {
    let made = [now[0] - base[0], now[1] - base[1]];
    let diff = made[s] - made[1 - s];
    let sign = if diff < 0.0 { "-" } else { "+" };
    (format!("{sign}{}", thousands(diff)), thousands(made[s].max(0.0)))
}

fn is_new(active: &Option<Active>, real: bool) -> bool {
    active.as_ref().map_or(true, |a| a.real != real)
}

impl PowerPlay {
    pub fn update(&mut self, ctx: &mut StableClient<'_>) {
        // Só para teste: com este arquivo na pasta do log, o azul finge ter o buff.
        let fake = data_dir().join("teste_morgard.txt").exists();
        for (s, side) in SIDES.iter().enumerate() {
            let game = format!("ingame.header.{side}_morgard_buff");
            let root = format!("ingame.header.sb_power_{side}");
            let real = ctx.ui_visible(&game).unwrap_or(false);
            if !real && !(fake && s == 0) {
                if self.0[s].take().is_some() {
                    ctx.ui_set_visible(&root, false);
                }
                continue;
            }
            let Some(now) = team_gold(ctx) else { continue };
            let text = ctx.ui_text(&format!("{game}.text")).unwrap_or_default();
            let left = if real { seconds_left(&text) } else { Some(120 - screen_second(ctx) % 120) };
            // Morgard de verdade durante o teste: recomeça a conta.
            if is_new(&self.0[s], real) {
                self.0[s] = None;
                log_line(&format!("power play {side}: aviso={text:?} falta={left:?} ouro={now:?}"));
                ctx.ui_set_visible(&root, true);
            }
            let active = self.0[s].get_or_insert(Active { base: now, full: 1, real });
            active.full = active.full.max(left.unwrap_or(0));
            let (diff, gold) = swing(s, active.base, now);
            ctx.ui_set_text(&format!("{root}.diff"), &diff);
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
        let active = |real| Some(Active { base: [0.0; 2], full: 1, real });
        assert!(is_new(&None, true) && is_new(&active(false), true));
        assert!(!is_new(&active(true), true) && !is_new(&active(false), false));
    }

    #[test]
    fn swing_is_relative_to_the_start() {
        let s = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(swing(0, [20000.0, 21000.0], [22060.0, 21700.0]), s("+1,360", "2,060"));
        assert_eq!(swing(1, [20000.0, 21000.0], [23460.0, 21100.0]), s("-3,360", "100"));
    }
}
