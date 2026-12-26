//! Relógio do Morgard e do Serpen, no canto de cima à esquerda: quanto falta para cada um nascer.
//! Cada um tem a sua caixa. Quando ele nasce, uma linha passa e troca o tempo por "SERPEN HAS SPAWNED"; depois fica só o
//! ícone aceso. Quando ele morre, a caixa sai por cima e volta com o tempo. A do Morgard só volta no fim do Power Play
//! (pedido do autor); até lá, a do Serpen fica no lugar dela.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use mod_api_stable::{EntityKindV1, SettingTargetV1, StableClient, StableSim};

use crate::focus::screen_second;
use crate::theme::{crisp, font, narrow_font, set};
use crate::{lock, log_line};

/// Lado a lado. Com o Power Play do azul só cabe uma, entre ele e a borda da tela.
const X: f32 = 8.0;
const W: f32 = 88.0;
const H: f32 = 30.0;
const GAP: f32 = 2.0;
/// Acima da tela.
const HIDDEN: f32 = -H - 2.0;
const INNER: f32 = W - 8.0;
/// Espera a barra abrir antes de entrar.
const DELAY: Duration = Duration::from_millis(1400);
/// Entrada ou saída, a linha do aviso, e quanto o aviso fica, em segundos.
const MOVE: f32 = 0.5;
const SWEEP: f32 = 0.5;
const UP: f32 = 6.0;
/// Quanto o Serpen leva para ir ao lugar do Morgard.
const SHIFT: f32 = 0.5;
/// Morto o monstro, a caixa espera fora da tela: o Power Play pode demorar um instante para aparecer.
const REST: f32 = 1.5;

struct Monster {
    id: &'static str,
    name: &'static str,
    /// Letra, moldura, fundo e fundo do aviso.
    colors: [&'static str; 4],
    rule: &'static str,
    /// Primeiro nascimento e renascimento padrão, em segundos.
    default: [usize; 2],
}

const MONSTERS: [Monster; 2] = [
    Monster { id: "morgard", name: "MORGARD", colors: ["#c08cffff", "#7a3fc0ff", "#17102aff", "#3b2270ff"], rule: "epic_jungle", default: [240, 180] },
    Monster { id: "serpen", name: "SERPEN", colors: ["#8fe08aff", "#3c8f42ff", "#0e1a12ff", "#1f4a29ff"], rule: "serpen_jungle", default: [240, 180] },
];

/// Quem está vivo, um item por segundo de partida. A simulação roda à frente da tela.
static ALIVE: Mutex<Vec<[bool; 2]>> = Mutex::new(Vec::new());

pub fn reset() {
    lock(&ALIVE).clear();
}

/// Chamar uma vez por segundo de jogo.
pub fn record(sim: &StableSim<'_>) {
    let mut now = [false; 2];
    for e in (0..sim.entity_count()).filter_map(|i| sim.entity_at(i)) {
        match e.kind() {
            Some(EntityKindV1::Epic) => now[0] |= e.is_alive(),
            Some(EntityKindV1::Serpen) => now[1] |= e.is_alive(),
            _ => {}
        }
    }
    let second = sim.tick() / 60;
    let mut alive = lock(&ALIVE);
    let before = alive.last().copied().unwrap_or_default();
    if before != now {
        log_line(&format!("objetivos em {second}s: morgard={} serpen={}", now[0], now[1]));
    }
    if alive.len() <= second {
        // Segundos sem registro ficam como o anterior.
        alive.resize(second + 1, before);
    }
    alive[second] = now;
}

/// Segundos até o monstro `m` nascer, no segundo `t` da tela. None = está vivo.
fn wait(alive: &[[bool; 2]], m: usize, t: usize, [first, respawn]: [usize; 2]) -> Option<usize> {
    if alive.get(t.min(alive.len().saturating_sub(1))).is_some_and(|a| a[m]) {
        return None;
    }
    // A simulação já passou do nascimento: é o segundo exato.
    if let Some(n) = alive.iter().skip(t).position(|a| a[m]) {
        return Some(n);
    }
    let died = alive.iter().take(t + 1).rposition(|a| a[m]).map(|last| last + 1);
    Some(died.map_or(first, |d| d + respawn).saturating_sub(t))
}

fn root(m: &Monster) -> String {
    format!("ingame.header.sb_timer_{}", m.id)
}

pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    // O Serpen primeiro: ele passa por trás da caixa do Morgard ao entrar.
    for m in MONSTERS.iter().rev() {
        let label = |id: &str, (x, y, w, h): (f32, f32, f32, f32), more: &str| {
            format!(r#"#{id}:label {{ @"asset/base/style/main#bold_label"; x: {x}px; y: {y}px; width: {w}px; height: {h}px; align_x: Center; align_y: Center; ignore_event: true; {more} }}"#)
        };
        let source = format!(
            r##"sb_timer_{id}:empty {{ x: {X}px; y: {HIDDEN}px; width: {W}px; height: {H}px; ignore_event: true;
  #edge:color {{ width: 100%; height: 100%; color: #06070bff; ignore_event: true; }}
  #frame:color {{ x: 2px; y: 2px; width: {fw}px; height: {fh}px; color: {edge}; ignore_event: true; }}
  #bg:color {{ x: 4px; y: 4px; width: {INNER}px; height: {ih}px; color: {back}; ignore_event: true; }}
  #icon:image {{ x: 8px; y: 6px; width: 22px; height: 18px; sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/icons"; rect_tag: "{id}"; color: {light}; ignore_event: true; }}
  {time}
  #fill:color {{ x: 4px; y: 4px; width: 0px; height: {ih}px; color: {dark}; ignore_event: true; }}
  #beam:color {{ y: 4px; width: 0px; height: {ih}px; color: {light}; ignore_event: true; }}
  #live:image {{ x: {live}px; y: 6px; width: 22px; height: 18px; visible: false; sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/icons"; rect_tag: "{id}"; color: {light}; ignore_event: true; }}
  #up:empty {{ width: 100%; height: 100%; visible: false; ignore_event: true; {up} }} }}"##,
            id = m.id,
            fw = W - 4.0,
            fh = H - 4.0,
            ih = H - 8.0,
            light = m.colors[0],
            live = (W - 22.0) / 2.0,
            edge = m.colors[1],
            back = m.colors[2],
            dark = m.colors[3],
            time = label("time", (34.0, 3.0, 50.0, crisp(20, 24.0)), r##"color: #f4f4f4ff; text: "";"##),
            up = [m.name, "HAS SPAWNED"]
                .iter()
                .enumerate()
                .map(|(i, text)| label(&format!("l{i}"), (4.0, 4.0 + 11.0 * i as f32, INNER, crisp(10, 11.0)), &format!(r#"color: {}; text: "{text}";"#, m.colors[0])))
                .collect::<String>(),
        );
        log_line(&format!("relogio {}: {}", m.id, ctx.ui_spawn_source("ingame.header", &source)));
    }
}

/// As caixas têm as cores do monstro em todos os visuais: só a fonte muda.
pub fn use_fonts(ctx: &mut StableClient<'_>) {
    for m in &MONSTERS {
        let root = root(m);
        set(ctx, &format!("{root}.time"), &font(20));
        for line in ["l0", "l1"] {
            set(ctx, &format!("{root}.up.{line}"), &narrow_font(10));
        }
    }
}

/// Quantas vezes o monstro `m` já nasceu até o segundo `t` da tela.
pub fn spawns(m: usize, t: usize) -> usize {
    births(&lock(&ALIVE), m, t)
}

fn births(alive: &[[bool; 2]], m: usize, t: usize) -> usize {
    let seen = &alive[..alive.len().min(t + 1)];
    (0..seen.len()).filter(|&i| seen[i][m] && (i == 0 || !seen[i - 1][m])).count()
}

/// `x` da caixa do Serpen: ao lado da do Morgard (0) ou no lugar dela (1).
fn serpen_x(moved: f32) -> f32 {
    (X + (W + GAP) * (1.0 - moved * moved * (3.0 - 2.0 * moved))).round()
}

/// Avança as duas caixas `dt` segundos. Uma só vai para o lugar da outra quando ele está vazio.
fn advance(rows: &mut [Row; 2], moved: &mut f32, dt: f32, power_play: bool) {
    let [morgard, serpen] = rows;
    morgard.step(dt, power_play || *moved > 0.0);
    serpen.step(dt, false);
    let away = power_play && morgard.shown == 0.0;
    *moved = (*moved + if away { dt } else { -dt } / SHIFT).clamp(0.0, 1.0);
}

/// Uma caixa.
#[derive(Default)]
struct Row {
    /// None = o monstro está vivo.
    left: Option<usize>,
    /// Segundos desde que a caixa mostra o monstro vivo. None = mostra o tempo.
    up: Option<f32>,
    /// 0 = fora da tela, 1 = no lugar.
    shown: f32,
    /// Segundos que ainda espera fora da tela.
    rest: f32,
}

impl Row {
    /// Avança `dt` segundos. `held` = tem que ficar fora da tela.
    fn step(&mut self, dt: f32, held: bool) {
        let show = match (&mut self.up, self.left) {
            (Some(up), None) => {
                *up += dt;
                true
            }
            // Morreu: a caixa sai com o ícone e volta com o tempo.
            (Some(_), Some(_)) => {
                if self.shown == 0.0 {
                    (self.up, self.rest) = (None, REST);
                }
                false
            }
            // Já vivo ao abrir a tela: sem o aviso.
            (None, None) => {
                self.up = Some(if self.shown == 0.0 { UP } else { 0.0 });
                true
            }
            (None, Some(_)) => {
                self.rest = (self.rest - dt).max(0.0);
                self.rest == 0.0
            }
        };
        self.shown = (self.shown + if show && !held { dt } else { -dt } / MOVE).clamp(0.0, 1.0);
    }

    fn y(&self) -> f32 {
        let k = self.shown * self.shown * (3.0 - 2.0 * self.shown);
        (HIDDEN * (1.0 - k)).round()
    }
}

#[derive(Default)]
pub struct Timer {
    /// Tempos de nascimento da partida, que o jogador pode mudar no editor do jogo.
    rules: Option<[[usize; 2]; 2]>,
    rows: [Row; 2],
    /// 0 = o Serpen ao lado do Morgard, 1 = no lugar dele.
    moved: f32,
    opened: Option<Instant>,
    last: Option<Instant>,
}

impl Timer {
    pub fn update(&mut self, ctx: &mut StableClient<'_>) {
        let rules = *self.rules.get_or_insert_with(|| {
            let rules = MONSTERS.each_ref().map(|m| {
                let read = |key: &str, default| {
                    let ticks = ctx.setting_get_i64(SettingTargetV1::GameSetting, &format!("{}.{key}", m.rule));
                    ticks.and_then(|t| usize::try_from(t).ok()).map_or(default, |t| t / 60)
                };
                [read("first_spawn_tick", m.default[0]), read("respawn_tick", m.default[1])]
            });
            log_line(&format!("nascimentos (morgard, serpen): {rules:?}"));
            rules
        });
        let now = screen_second(ctx);
        for (i, (m, row)) in MONSTERS.iter().zip(&mut self.rows).enumerate() {
            row.left = wait(&lock(&ALIVE), i, now, rules[i]);
            if let Some(s) = row.left {
                ctx.ui_set_text(&format!("{}.time", root(m)), &format!("{}:{:02}", s / 60, s % 60));
            }
        }
    }

    /// Um quadro. `power_play` = algum time tem o buff do Morgard.
    pub fn step(&mut self, ctx: &mut StableClient<'_>, power_play: bool) {
        if self.opened.get_or_insert_with(Instant::now).elapsed() < DELAY {
            return;
        }
        let dt = self.last.map_or(0.0, |l| l.elapsed().as_secs_f32()).min(0.05);
        self.last = Some(Instant::now());
        advance(&mut self.rows, &mut self.moved, dt, power_play);
        let xs = [X, serpen_x(self.moved)];
        for (i, (m, row)) in MONSTERS.iter().zip(&self.rows).enumerate() {
            let root = root(m);
            set(ctx, &root, &format!("x: {}px; y: {}px;", xs[i], row.y()));
            // A linha atravessa a caixa e cobre o tempo.
            let up = row.up.unwrap_or(0.0);
            let k = (up / SWEEP).min(1.0);
            let swept = (INNER * k * k * (3.0 - 2.0 * k)).round();
            let beam = if k < 1.0 { swept.min(3.0) } else { 0.0 };
            set(ctx, &format!("{root}.fill"), &format!("width: {swept}px;"));
            set(ctx, &format!("{root}.beam"), &format!("x: {}px; width: {beam}px;", 4.0 + swept - beam));
            ctx.ui_set_visible(&format!("{root}.up"), k >= 1.0 && up < UP);
            ctx.ui_set_visible(&format!("{root}.live"), up >= UP);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_to_the_next_spawn() {
        let rules = [240, 180];
        assert_eq!(wait(&[], 0, 0, rules), Some(240));
        let mut alive = vec![[false; 2]; 251];
        assert_eq!(wait(&alive, 0, 100, rules), Some(140));
        // Vivo de 240 a 249 s, morto aos 250.
        alive[240..250].iter_mut().for_each(|a| a[0] = true);
        assert_eq!((wait(&alive, 0, 100, rules), wait(&alive, 1, 100, rules)), (Some(140), Some(140)));
        assert_eq!((wait(&alive, 0, 240, rules), wait(&alive, 0, 249, rules)), (None, None));
        assert_eq!((wait(&alive, 0, 250, rules), wait(&alive, 0, 430, rules)), (Some(180), Some(0)));
        // O nascimento já simulado vale mais que a regra, e voltar no tempo também funciona.
        alive.resize(400, [false; 2]);
        alive.push([true; 2]);
        assert_eq!((wait(&alive, 0, 250, rules), wait(&alive, 0, 200, rules)), (Some(150), Some(40)));
        assert_eq!((births(&alive, 0, 100), births(&alive, 0, 260), births(&alive, 0, 400), births(&alive, 1, 9999)), (0, 1, 2, 1));
    }

    #[test]
    fn morgard_waits_for_the_end_of_the_power_play() {
        let mut rows = [Row { up: Some(UP), shown: 1.0, ..Row::default() }, Row { left: Some(60), shown: 1.0, ..Row::default() }];
        let mut moved = 0.0;
        let mut run = |rows: &mut [Row; 2], seconds: f32, power_play: bool| {
            for _ in 0..(seconds * 100.0) as u32 {
                advance(rows, &mut moved, 0.01, power_play);
                assert!(rows[0].shown == 0.0 || moved == 0.0, "uma por cima da outra");
            }
            (rows[0].y(), serpen_x(moved))
        };
        // Morreu, e o buff só aparece um segundo depois: a caixa não volta nesse meio tempo.
        rows[0].left = Some(180);
        assert_eq!(run(&mut rows, 1.0, false), (HIDDEN, 98.0));
        assert_eq!(run(&mut rows, 90.0, true), (HIDDEN, X));
        assert_eq!(run(&mut rows, 1.2, false), (0.0, 98.0));
        assert!(rows[0].up.is_none() && rows[1].shown == 1.0);
    }

    #[test]
    fn box_follows_the_monster() {
        let run = |row: &mut Row, seconds: f32| (0..(seconds * 100.0) as u32).for_each(|_| row.step(0.01, false));
        // Já vivo ao abrir a tela: entra com o ícone, sem aviso.
        let mut row = Row::default();
        run(&mut row, 1.0);
        assert!(row.y() == 0.0 && row.up.unwrap() >= UP);
        // Contando, nasce: aviso no lugar e depois o ícone.
        let mut row = Row { left: Some(30), ..Row::default() };
        assert_eq!(row.y(), HIDDEN);
        run(&mut row, 1.0);
        assert_eq!((row.y(), row.up), (0.0, None));
        row.left = None;
        run(&mut row, 1.0);
        assert!(row.y() == 0.0 && row.up.unwrap() < UP);
        run(&mut row, UP);
        assert!(row.y() == 0.0 && row.up.unwrap() >= UP);
        // Morreu: sai com o ícone e volta com o tempo.
        row.left = Some(180);
        run(&mut row, MOVE - 0.05);
        assert!(row.shown < 0.2 && row.up.is_some());
        run(&mut row, REST + 1.0);
        assert_eq!((row.y(), row.up), (0.0, None));
    }
}
