//! "Power Play" do Morgard, como o do Barão nas transmissões: enquanto um time tem o buff, mostra
//! quanto tempo falta e o ouro que o time fez desde o início dele.
//!
//! O aviso original do jogo sai da tela, mas continua sendo a fonte: o jogo o mostra só durante o
//! buff e escreve nele o tempo que falta.

use std::time::{Duration, Instant};

use mod_api_stable::StableClient;

use crate::focus::{clock_seconds, screen_second, team_gold};
use crate::theme::{self, font, narrow_font, place, put, put_at, set, show, Theme};
use crate::lang::say;
use crate::parts::Part;
use crate::slain::{self, Monster};
use crate::{data_dir, log_line, notice, REFRESH, SIDES};

const W: f32 = 210.0;
const H: f32 = 62.0;
/// Entrada, com a mesma linguagem do aviso de monstro morto (pedidos do autor): uma linha fina na cor do time desce e
/// constrói o quadro, outra o atravessa e revela tudo já no lugar, e um raio dá a volta e deixa a moldura na cor do time.
const BUILD: f32 = 0.45;
const REVEAL: f32 = 0.7;
const RAY: f32 = 0.8;
const RAY_TIME: f32 = 1.2;
/// Deixa o raio com 3 px, um a mais que a moldura: com os 4 do aviso, o autor achou grosso neste quadro menor.
const RAY_INSET: f32 = 1.0;
const ENTER: f32 = RAY + RAY_TIME;
/// Entre as duas linhas, "POWERED BY" e o segundo patrocinador da liga ocupam o quadro (pedido do autor).
const SPLASH: f32 = 2.2;
/// Interior, dentro da borda preta e da moldura.
const INNER: (f32, f32) = (W - 8.0, H - 8.0);
/// Fim do buff: sobe para fora da tela.
const LEAVE: f32 = 0.4;
/// Logo que a tela abre, um buff que já existia não é um Morgard que acabou de morrer.
const SETTLE: Duration = Duration::from_secs(3);
/// Sem o aviso antes, o quadro espera o relógio dos objetivos sair do lugar dele.
const CLEAR: Duration = Duration::from_millis(1100);
const BAR_W: f32 = 124.0;
const PIECES: [&str; 6] = ["face", "coin", "gold", "track", "time", "strip"];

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
    /// Arquivos de teste (Morgard, Serpen) na pasta do log, e quando olhamos: não a cada leitura do topo.
    tests: [bool; 2],
    looked: Option<Instant>,
    /// Aviso de monstro morto na tela: qual, lado, segundos e o último quadro.
    slain: Option<(Monster, usize, f32, Instant)>,
    /// Mortes à espera do aviso que está na tela.
    queue: Vec<(Monster, usize)>,
    /// Serpens de cada lado na última leitura do topo.
    serpens: [Option<u32>; 2],
    /// Logo de cada time, do save.
    pub logos: [Option<String>; 2],
    /// Imagem branca de cada logo, no lugar dele.
    pub white: [Option<String>; 2],
    /// Nome completo do time de cada lado.
    pub names: [Option<String>; 2],
    /// Desde quando cada quadro espera o relógio sair (ver `CLEAR`).
    waiting: [Option<Instant>; 2],
    /// Quando cada quadro começou a entrar.
    entering: [Option<Instant>; 2],
    /// Quando cada quadro começou a sair.
    leaving: [Option<Instant>; 2],
}

/// Distância do quadro à borda da tela: ele fica do lado de fora da barra, junto do time.
fn home(t: &Theme) -> f32 {
    960.0 - t.width / 2.0 - W
}

/// De 0 a 1 em `length` segundos a partir de `from`, suave nas duas pontas.
fn ease(time: f32, from: f32, length: f32) -> f32 {
    let k = ((time - from) / length).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Quanto a entrada espera pelo patrocinador. O primeiro da liga já aparece no aviso.
fn splash(t: &Theme) -> f32 {
    if theme::sponsor_count(t) > 1 { SPLASH } else { 0.0 }
}

/// Um quadro da entrada: altura do quadro e quanto do interior a linha já revelou.
fn entry(time: f32) -> (f32, f32) {
    ((8.0 + INNER.1 * ease(time, 0.0, BUILD)).round(), (INNER.0 * ease(time, BUILD, REVEAL)).round())
}

/// Um quadro da entrada com o patrocinador no meio dela, que dura `wait` segundos.
struct Entry {
    h: f32,
    /// Quanto do interior a linha já revelou.
    x: f32,
    /// Quanto o patrocinador aparece.
    lit: f32,
    /// O quadro já está inteiro.
    built: bool,
    /// Volta do raio, de 0 a 1.
    ray: f32,
}

impl Entry {
    fn at(time: f32, wait: f32) -> Entry {
        // O patrocinador entra com o quadro pronto e sai antes da linha que revela o resto.
        let lit = if wait > 0.0 { (ease(time, BUILD, 0.3) - ease(time, BUILD + wait - 0.25, 0.25)).max(0.0) } else { 0.0 };
        let built = time >= BUILD;
        let time = if built { (time - wait).max(BUILD) } else { time };
        let (h, x) = entry(time);
        Entry { h, x, lit, built, ray: (time - RAY) / RAY_TIME }
    }
}

/// Em `ENTER`, tudo está no lugar.
fn draw_entry(ctx: &mut StableClient<'_>, t: &Theme, s: usize, time: f32) {
    let root = format!("ingame.header.sb_power_{}", SIDES[s]);
    let node = |n: &str| format!("{root}.{n}");
    let color = t.accent[s];
    let Entry { h, x, lit, built, ray } = Entry::at(time, splash(t));
    for (piece, hex) in [("powered", "#d8d4e6"), ("brand", "#ffffff")] {
        put(ctx, &node(piece), &format!("color: {hex}{:02x};", (lit * 255.0).round() as u8));
        show(ctx, &node(piece), lit > 0.0);
    }
    put_at(ctx, &root, s, (home(t), 0.0, W, h), "");
    put(ctx, &node("frame"), &format!("height: {}px;", h - 4.0));
    put(ctx, &node("bg"), &format!("height: {}px;", h - 8.0));
    // O jogo não recorta: as peças só existem com o quadro pronto, embaixo de uma tampa que encolhe.
    for piece in PIECES {
        show(ctx, &node(piece), built);
    }
    let (tip, beam) = (if built { 0.0 } else { slain::BEAM }, if x > 0.0 && x < INNER.0 { slain::BEAM } else { 0.0 });
    put(ctx, &node("tip"), &format!("y: {}px; height: {tip}px; color: {color}{};", h - 4.0 - tip, slain::SOFT[0]));
    put(ctx, &node("cover"), &format!("x: {}px; width: {}px;", 4.0 + x, if built { INNER.0 - x } else { 0.0 }));
    let trail = if beam > 0.0 { slain::TRAIL.min(x) } else { 0.0 };
    put(ctx, &node("trail"), &format!("x: {}px; width: {trail}px; color: {color}{};", 4.0 + x - trail, slain::SOFT[1]));
    put(ctx, &node("beam"), &format!("x: {}px; width: {beam}px; color: {color}{};", 4.0 + (x - beam).max(0.0), slain::SOFT[0]));
    slain::draw_ray(ctx, &node("painted"), &root, s, (W, H), RAY_INSET, ray, color);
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
  #painted:color {{ width: 0px; ignore_event: true; }}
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
  #cover:color {{ y: 4px; width: 0px; height: {ih}px; color: #14131fff; ignore_event: true; }}
  {powered}
  #brand:image {{ x: 53px; y: 21px; width: 104px; height: 34px; sample_linear: true; source: "asset/{mod_id}/aseprite_resources/ui/brands"; rect_tag: "worlds_1"; visible: false; ignore_event: true; }}
  #trail:color {{ y: 4px; width: 0px; height: {ih}px; ignore_event: true; }}
  #beam:color {{ y: 4px; width: 0px; height: {ih}px; ignore_event: true; }}
  #tip:color {{ x: 4px; width: {iw}px; height: 0px; ignore_event: true; }}
  {rays}
}}"##,
            W - 4.0,
            W - 8.0,
            W - 8.0,
            gold = label("gold", 74.0, 4.0, 128.0, 25.0, 24, "Left"),
            time = label("time", 170.0, 27.0, 34.0, 12.0, 12, "Right"),
            iw = INNER.0,
            ih = INNER.1,
            rays = slain::lights(),
            powered = label("powered", 4.0, 7.0, W - 8.0, 14.0, 12, "Center"),
            title = label("title", 0.0, 0.0, W - 8.0, 20.0, 12, "Center"),
        );
        log_line(&format!("power play {side}: {}", ctx.ui_spawn_source("ingame.header", &source)));
    }
}

/// Do lado de fora da barra, na altura dela, junto do time que tem o buff.
pub fn apply_theme(ctx: &mut StableClient<'_>, t: &Theme) {
    let x = home(t);
    for (s, side) in SIDES.iter().enumerate() {
        place(ctx, &format!("ingame.header.sb_power_{side}"), s, (x, 0.0, W, H), "");
        set(ctx, &format!("ingame.header.sb_power_{side}.painted"), &format!("color: {}ff;", t.accent[s]));
        ctx.ui_set_text(&format!("ingame.header.sb_power_{side}.strip.title"), say("MORGARD POWER PLAY"));
        ctx.ui_set_text(&format!("ingame.header.sb_power_{side}.powered"), say("POWERED BY"));
        if splash(t) > 0.0 {
            set(ctx, &format!("ingame.header.sb_power_{side}.brand"), &format!(r#"rect_tag: "{}_1";"#, t.id));
        }
        for (node, font) in [("powered", narrow_font(12)), ("gold", font(24)), ("time", font(12)), ("strip.title", narrow_font(12))] {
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
    /// O quadro que está saindo conta: o relógio ainda não pode usar o lugar dele.
    pub fn active(&self) -> [bool; 2] {
        [0, 1].map(|s| Part::Power.on() && (self.active[s].is_some() || self.leaving[s].is_some()))
    }

    /// Há um aviso de monstro na tela.
    pub fn announcing(&self) -> bool {
        self.slain.is_some()
    }

    /// Mostra o quadro, com a entrada.
    fn enter(&mut self, ctx: &mut StableClient<'_>, t: &Theme, s: usize) {
        if !Part::Power.on() {
            return;
        }
        theme::forget();
        draw_entry(ctx, t, s, 0.0);
        ctx.ui_set_visible(&format!("ingame.header.sb_power_{}", SIDES[s]), true);
        (self.entering[s], self.leaving[s]) = (Some(Instant::now()), None);
    }

    fn announce(&mut self, ctx: &mut StableClient<'_>, t: &Theme, monster: Monster, s: usize) {
        notice::start(ctx, t, monster, s, self.names[s].as_deref(), self.logos[s].as_deref(), self.white[s].as_deref());
        self.slain = Some((monster, s, 0.0, Instant::now()));
    }

    /// Um quadro do aviso. No fim dele, o Power Play aparece no lugar.
    pub fn step(&mut self, ctx: &mut StableClient<'_>, t: &Theme) {
        for s in 0..2 {
            if self.waiting[s].is_some_and(|w| w.elapsed() >= CLEAR) {
                self.waiting[s] = None;
                self.enter(ctx, t, s);
            }
            if let Some(start) = self.leaving[s] {
                let root = format!("ingame.header.sb_power_{}", SIDES[s]);
                let k = ease(start.elapsed().as_secs_f32(), 0.0, LEAVE);
                set(ctx, &root, &format!("y: {}px;", (-(H + 2.0) * k).round()));
                if k == 1.0 {
                    ctx.ui_set_visible(&root, false);
                    self.leaving[s] = None;
                }
            }
            let Some(start) = self.entering[s] else { continue };
            let time = start.elapsed().as_secs_f32();
            draw_entry(ctx, t, s, time);
            if time >= ENTER + splash(t) {
                self.entering[s] = None;
            }
        }
        if self.slain.is_none() && !self.queue.is_empty() {
            let (monster, s) = self.queue.remove(0);
            self.announce(ctx, t, monster, s);
        }
        let Some((monster, s, time, last)) = self.slain else { return };
        notice::draw(ctx, time);
        if time < notice::TIME {
            self.slain = Some((monster, s, time + last.elapsed().as_secs_f32().clamp(0.001, 0.1), Instant::now()));
        } else {
            self.slain = None;
            if monster == Monster::Morgard && self.active[s].is_some() {
                self.enter(ctx, t, s);
            }
        }
    }

    pub fn update(&mut self, ctx: &mut StableClient<'_>, t: &Theme) {
        let settled = self.since.get_or_insert_with(Instant::now).elapsed() >= SETTLE;
        // Só para teste: com o primeiro arquivo na pasta do log, o azul finge ter o buff; o segundo conta como um Serpen dele.
        if self.looked.map_or(true, |t| t.elapsed() >= REFRESH) {
            self.looked = Some(Instant::now());
            self.tests = ["teste_morgard.txt", "teste_serpen.txt"].map(|f| data_dir().join(f).exists());
        }
        let [fake, fake_serpen] = self.tests;
        for (s, side) in SIDES.iter().enumerate() {
            let count = ctx.ui_text(&format!("ingame.header.{side}_stat.serpen.value")).and_then(|v| v.trim().parse::<u32>().ok());
            let count = count.map(|n| n + u32::from(s == 0 && fake_serpen));
            if settled && Part::Notices.on() && killed(self.serpens[s], count) {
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
                    // Sem o quadro na tela, porque o aviso ainda não acabou, não há o que sair.
                    self.leaving[s] = ctx.ui_visible(&root).unwrap_or(false).then(Instant::now);
                    (self.entering[s], self.waiting[s]) = (None, None);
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
                if settled && Part::Notices.on() {
                    // O do Morgard vai para a frente da fila.
                    self.queue.insert(0, (Monster::Morgard, s));
                } else if settled {
                    self.waiting[s] = Some(Instant::now());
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
        assert_eq!((entry(0.0), entry(BUILD), entry(ENTER)), ((8.0, 0.0), (H, 0.0), (H, INNER.0)));
        // O raio só sai com o quadro inteiro, e fecha a volta depois da linha.
        assert!(RAY >= BUILD && ENTER > BUILD + REVEAL);
    }

    #[test]
    fn sponsor_leaves_before_the_line_reveals_the_rest() {
        for i in 0..=((ENTER + SPLASH) * 60.0) as u32 {
            let e = Entry::at(i as f32 / 60.0, SPLASH);
            assert!(e.lit == 0.0 || e.built && e.x == 0.0 && e.ray <= 0.0, "{i}");
        }
        let end = Entry::at(ENTER + SPLASH, SPLASH);
        assert!(Entry::at(BUILD + 1.0, SPLASH).lit == 1.0 && Entry::at(1.0, 0.0).lit == 0.0);
        assert!((end.h, end.x, end.lit) == (H, INNER.0, 0.0) && end.ray > 0.999);
    }

    /// A entrada, com e sem patrocinador, e os textos de cada placar, para o tools/make_notice_preview.py (ver `dump_notices`).
    #[test]
    #[ignore]
    fn dump_power() {
        let Ok(path) = std::env::var("NOTICES") else { return };
        let mut out = String::new();
        for wait in [0.0, SPLASH] {
            for i in 0..=((ENTER + wait) * 30.0) as u32 {
                let e = Entry::at(i as f32 / 30.0, wait);
                let rays = slain::ray(e.ray, (W, H), "#000000").into_iter().map(|((x, y, w, h), _)| {
                    let (left, up) = (x.max(RAY_INSET), y.max(RAY_INSET));
                    format!("{left},{up},{},{}", ((x + w).min(W - RAY_INSET) - left).max(0.0), ((y + h).min(H - RAY_INSET) - up).max(0.0))
                });
                out += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\n", (wait > 0.0) as u8, e.h, e.x, e.lit, e.built as u8, slain::painted_at(e.ray, W, H), rays.collect::<Vec<_>>().join(" "));
            }
        }
        std::fs::write(format!("{path}.power"), out).unwrap();
    }

    #[test]
    fn gold_is_relative_to_the_start() {
        assert_eq!(made(20000.0, 22100.0), "+2,100");
        assert_eq!(made(20000.0, 20000.0), "+0");
        assert_eq!(made(20000.0, 19000.0), "+0");
    }
}
