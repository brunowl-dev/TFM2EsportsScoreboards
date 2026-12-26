//! Relógio do Morgard e do Serpen, no canto de cima à esquerda: quanto falta para cada um nascer.
//! Cada um tem a sua caixa, sempre do mesmo tamanho (pedido do autor): o ícone e, ao lado, o tempo. Quando ele nasce, o
//! tempo se apaga, o fundo ganha a cor dele, o ícone dá um pulo e "SERPEN HAS SPAWNED" acende; depois, a linha de baixo
//! muda para "ALIVE". Tudo por mudança de cor: a linha de luz que passava por cima do texto o autor achou "overriding". Quando ele morre, a
//! caixa sai por cima e volta com o tempo.
//! A do Morgard só volta no fim do Power Play (pedido do autor); até lá, a do Serpen fica no lugar dela.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use mod_api_stable::{EntityKindV1, SettingTargetV1, StableClient, StableSim};

use crate::focus::screen_second;
use crate::theme::{blend, crisp, font, narrow_font, set};
use crate::lang::say;
use crate::{lock, log_line};

/// Lado a lado, vão até onde a barra começa.
const X: f32 = 8.0;
const W: f32 = 136.0;
/// Com o Power Play do azul só cabe uma, estreita, entre ele e a borda da tela.
const NARROW: f32 = 90.0;
/// Ícone: 3 vezes os 11x9 pixels do desenho, e o centro dele.
const ICON: (f32, f32) = (33.0, 27.0);
const ICON_X: f32 = 24.0;
/// Os botões de tempo do jogo começam em 64.
const H: f32 = 48.0;
const GAP: f32 = 2.0;
/// Acima da tela.
const HIDDEN: f32 = -H - 2.0;
/// Borda preta e moldura.
const EDGE: f32 = 4.0;
/// Espera a barra abrir antes de entrar.
const DELAY: Duration = Duration::from_millis(1700);
/// Entrada ou saída, em segundos.
const MOVE: f32 = 0.5;
/// Ao nascer: o fundo muda de cor, o ícone dá um pulo e o texto acende. O aviso fica até `UP`.
const FILL: f32 = 0.6;
const GROW: f32 = 0.35;
/// Alargar ou estreitar.
const OPEN: f32 = 0.35;
const TELL: f32 = 0.5;
/// "HAS SPAWNED" vira "ALIVE" devagar (pedido do autor): cada metade da troca.
const SWAP: f32 = 0.6;
const UP: f32 = 6.0;
/// Piscadas da moldura, uma por segundo.
const PULSES: f32 = 3.0;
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
        let label = |id: &str| {
            format!(r#"#{id}:label {{ @"asset/base/style/main#bold_label"; align_x: Center; align_y: Center; text: ""; color: {}; visible: false; ignore_event: true; }}"#, m.colors[0])
        };
        let source = format!(
            r##"sb_timer_{id}:empty {{ x: {X}px; y: {HIDDEN}px; width: {W}px; height: {H}px; ignore_event: true;
  #edge:color {{ width: 100%; height: 100%; color: #06070bff; ignore_event: true; }}
  #frame:color {{ x: 2px; y: 2px; height: {fh}px; color: {edge}; ignore_event: true; }}
  #bg:color {{ x: {EDGE}px; y: {EDGE}px; height: {ih}px; color: {back}; ignore_event: true; }}
  #time:label {{ @"asset/base/style/main#bold_label"; x: {EDGE}px; align_x: Center; align_y: Center; color: #f4f4f4ff; text: ""; ignore_event: true; }}
  #icon:image {{ sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/icons"; rect_tag: "{id}"; color: {light}; ignore_event: true; }}
  {l0} {l1} }}"##,
            id = m.id,
            fh = H - 4.0,
            ih = H - 2.0 * EDGE,
            light = m.colors[0],
            edge = m.colors[1],
            back = m.colors[2],
            l0 = label("l0"),
            l1 = label("l1"),
        );
        log_line(&format!("relogio {}: {}", m.id, ctx.ui_spawn_source("ingame.header", &source)));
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

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// `x` da caixa do Serpen: ao lado da do Morgard, que tem a largura `w` (0), ou no lugar dela (1).
fn serpen_x(moved: f32, w: f32) -> f32 {
    (X + (w + GAP) * (1.0 - smooth(moved))).round()
}

fn step_to(value: &mut f32, up: bool, by: f32) {
    *value = (*value + if up { by } else { -by }).clamp(0.0, 1.0);
}

/// Avança as duas caixas `dt` segundos. Uma só vai para o lugar da outra quando ele está vazio.
/// `power_play` = que times têm o buff do Morgard.
fn advance(rows: &mut [Row; 2], moved: &mut f32, dt: f32, power_play: [bool; 2]) {
    let [morgard, serpen] = rows;
    let held = power_play != [false; 2];
    morgard.step(dt, held || *moved > 0.0, false);
    serpen.step(dt, false, power_play[0]);
    step_to(moved, held && morgard.shown == 0.0, dt / SHIFT);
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
    /// De 0 a 1: caixa larga e texto aceso.
    open: f32,
    told: f32,
    /// O texto é o de vivo, e não o de quem acabou de nascer.
    alive: bool,
    /// O nome já está aceso, e só a linha de baixo muda.
    named: bool,
}

impl Row {
    /// Avança `dt` segundos. `held` = tem que ficar fora da tela; `cramped` = sem espaço: a caixa fica estreita.
    fn step(&mut self, dt: f32, held: bool, cramped: bool) {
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
        let wide = if cramped { 0.0 } else { 1.0 };
        if self.shown == 0.0 {
            self.open = wide;
        }
        step_to(&mut self.shown, show && !held, dt / MOVE);
        // Sem o monstro na caixa, não há texto.
        let Some(up) = self.up else {
            (self.told, self.alive, self.named) = (0.0, false, false);
            step_to(&mut self.open, !cramped, dt / OPEN);
            return;
        };
        // O texto só muda, e a caixa só anda, com ele apagado.
        let alive = up >= UP;
        self.named &= self.open == wide;
        step_to(&mut self.told, up >= FILL && self.alive == alive && self.open == wide, dt / if self.named { SWAP } else { TELL });
        self.named |= self.told == 1.0 && self.open == wide;
        if self.told == 0.0 {
            self.alive = alive;
            step_to(&mut self.open, !cramped, dt / OPEN);
        }
    }

    fn width(&self) -> f32 {
        (NARROW + (W - NARROW) * smooth(self.open)).round()
    }

    /// Ícone, em x, y, largura e altura.
    fn icon(&self) -> [f32; 4] {
        // Um pulo quando a cor chega nele.
        let jump = 1.0 + 0.1 * (std::f32::consts::PI * ((self.up.unwrap_or(0.0) - FILL * 0.6) / GROW).clamp(0.0, 1.0)).sin();
        let (w, h) = ((ICON.0 * jump).round(), (ICON.1 * jump).round());
        [(ICON_X - w / 2.0).round(), ((H - h) / 2.0).round(), w, h]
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
    /// Últimas propriedades de cada nó: parado, o relógio não custa nada.
    written: HashMap<String, String>,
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
            let left = wait(&lock(&ALIVE), i, now, rules[i]);
            if let Some(s) = left.filter(|_| left != row.left) {
                ctx.ui_set_text(&format!("{}.time", root(m)), &format!("{}:{:02}", s / 60, s % 60));
            }
            row.left = left;
        }
    }

    /// Um quadro. `power_play` = que times têm o buff do Morgard.
    pub fn step(&mut self, ctx: &mut StableClient<'_>, power_play: [bool; 2]) {
        if self.opened.get_or_insert_with(Instant::now).elapsed() < DELAY {
            return;
        }
        let dt = self.last.map_or(0.0, |l| l.elapsed().as_secs_f32()).min(0.05);
        self.last = Some(Instant::now());
        advance(&mut self.rows, &mut self.moved, dt, power_play);
        let xs = [X, serpen_x(self.moved, self.rows[0].width())];
        for ((m, row), x) in MONSTERS.iter().zip(&self.rows).zip(xs) {
            let root = root(m);
            let written = &mut self.written;
            let mut put = |node: &str, props: String| {
                let path = format!("{root}{node}");
                if written.get(&path) != Some(&props) {
                    set(ctx, &path, &props);
                    written.insert(path, props);
                }
            };
            let w = row.width();
            let up = row.up.unwrap_or(0.0);
            let back = blend(m.colors[2], m.colors[3], up / FILL);
            put("", format!("x: {x}px; y: {}px; width: {w}px;", row.y()));
            put(".bg", format!("width: {}px; color: {back};", w - 2.0 * EDGE));
            // Ao lado do ícone, menor na caixa estreita.
            let roomy = row.open > 0.5;
            let (tx, ty, tw, th, size) = if roomy { (42.0, 8.0, W - 46.0, 32.0, 36) } else { (42.0, 12.0, NARROW - 46.0, 24.0, 20) };
            // As letras se apagam virando a cor do fundo.
            let gone = up / (FILL * 0.6);
            put(".time", format!("color: {}; x: {tx}px; y: {ty}px; width: {tw}px; height: {}px; {}", blend("#f4f4f4ff", &back, gone), crisp(size, th), font(size)));
            let pulse = if up < PULSES { (1.0 - (up * std::f32::consts::TAU).cos()) / 2.0 } else { 0.0 };
            put(".frame", format!("width: {}px; color: {};", w - 4.0, blend(m.colors[1], m.colors[0], pulse)));
            let [ix, iy, iw, ih] = row.icon();
            put(".icon", format!("x: {ix}px; y: {iy}px; width: {iw}px; height: {ih}px;"));
            // x, largura e, por linha, y, altura e tamanho.
            let (tx, tw, lines) = if roomy { (44.0, W - 48.0, [(7.0, 21.0, 20), (28.0, 14.0, 12)]) } else { (42.0, NARROW - 46.0, [(9.0, 14.0, 12), (25.0, 12.0, 10)]) };
            // Na caixa estreita, um nome que não cabe (japonês, russo, tailandês) sai: o ícone já diz qual é.
            let name = say(m.name);
            let texts = [if fits(name, lines[0], tw) { name } else { "" }, say(if row.alive { "ALIVE" } else if roomy { "HAS SPAWNED" } else { "SPAWNED" })];
            for (i, (ty, th, size)) in lines.into_iter().enumerate() {
                // Quatro letras orientais, ou uma palavra comprida, não cabem no tamanho das nossas.
                let size = line_size(texts[i], tw, size);
                let lit = if i == 0 && row.named { 1.0 } else { row.told };
                put(&format!(".l{i}"), format!("color: {}; x: {tx}px; y: {ty}px; width: {tw}px; height: {}px; {}", blend(&back, m.colors[0], lit), crisp(size, th), narrow_font(size)));
            }
            // O tempo some de vez depois de se apagar, e enquanto a caixa muda de largura.
            let still = row.open == 0.0 || row.open == 1.0;
            for (line, show) in [("l0", row.told > 0.0 || row.named), ("l1", row.told > 0.0), ("time", still && gone < 1.0)] {
                if written.insert(format!("{root}.{line} visible"), show.to_string()) != Some(show.to_string()) {
                    ctx.ui_set_visible(&format!("{root}.{line}"), show);
                }
            }
            for (i, text) in texts.into_iter().enumerate() {
                if written.insert(format!("{root}.l{i} text"), text.into()).as_deref() != Some(text) {
                    ctx.ui_set_text(&format!("{root}.l{i}"), text);
                }
            }
        }
    }
}

fn fits(name: &str, (_, _, size): (f32, f32, u32), width: f32) -> bool {
    crate::theme::fit_narrow(name, width * 1.16, size).1 == name
}

/// As letras de verdade são um pouco mais estreitas que a conta: "MORGARD" cabe na caixa estreita em 12.
fn line_size(text: &str, width: f32, max: u32) -> u32 {
    crate::theme::fit_narrow(text, width * 1.16, max).0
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

    fn run(rows: &mut [Row; 2], moved: &mut f32, seconds: f32, power_play: [bool; 2]) {
        for _ in 0..(seconds * 100.0).round() as u32 {
            advance(rows, moved, 0.01, power_play);
            let serpen = serpen_x(*moved, rows[0].width());
            assert!(rows[0].shown == 0.0 || *moved == 0.0, "uma por cima da outra");
            assert!(serpen + rows[1].width() <= 310.0, "em cima da barra");
            assert!(rows.iter().all(|r| r.told == 0.0 || [0.0, 1.0].contains(&r.open)), "texto com a caixa andando");
            for row in rows.iter() {
                let [x, y, w, h] = row.icon();
                assert!(x >= EDGE && y >= EDGE - 1.0 && x + w <= row.width() - EDGE && y + h <= H - EDGE, "ícone fora da caixa: {:?}", row.icon());
            }
        }
    }

    #[test]
    fn morgard_waits_for_the_end_of_the_power_play() {
        let mut rows = [Row { up: Some(UP), shown: 1.0, ..Row::default() }, Row { left: Some(60), shown: 1.0, ..Row::default() }];
        let mut moved = 0.0;
        // Morreu, e o buff só aparece um segundo depois: a caixa não volta nesse meio tempo.
        rows[0].left = Some(180);
        run(&mut rows, &mut moved, 1.0, [false; 2]);
        assert_eq!((rows[0].y(), moved), (HIDDEN, 0.0));
        run(&mut rows, &mut moved, 90.0, [false, true]);
        assert_eq!((rows[0].y(), serpen_x(moved, W)), (HIDDEN, X));
        run(&mut rows, &mut moved, 1.2, [false; 2]);
        assert_eq!((rows[0].y(), serpen_x(moved, W)), (0.0, X + W + GAP));
        assert!(rows[0].up.is_none() && rows[1].shown == 1.0);
    }

    #[test]
    fn box_keeps_its_size() {
        // Os dois nascem juntos, como no quarto minuto.
        let mut rows = [Row { left: Some(1), ..Row::default() }, Row { left: Some(1), ..Row::default() }];
        let mut moved = 0.0;
        let same = |rows: &[Row; 2]| rows.iter().all(|r| r.width() == W && r.icon()[2..] == [ICON.0, ICON.1]);
        run(&mut rows, &mut moved, 1.0, [false; 2]);
        assert!(same(&rows));
        rows.iter_mut().for_each(|r| r.left = None);
        run(&mut rows, &mut moved, 2.0, [false; 2]);
        assert!(same(&rows) && rows.iter().all(|r| r.told == 1.0 && !r.alive));
        run(&mut rows, &mut moved, UP, [false; 2]);
        assert!(same(&rows) && rows.iter().all(|r| r.told == 1.0 && r.alive && r.named));
        // Com o Power Play do azul do lado, que começa em 100, ela fica estreita, com o ícone do mesmo tamanho.
        (rows[0].left, rows[1].left) = (Some(180), Some(180));
        run(&mut rows, &mut moved, 5.0, [true, false]);
        assert_eq!((serpen_x(moved, rows[0].width()) + rows[1].width(), rows[1].icon()[2]), (98.0, ICON.0));
        rows[1].left = None;
        run(&mut rows, &mut moved, 2.0, [true, false]);
        assert!(rows[1].told == 1.0 && rows[1].width() == NARROW);
        run(&mut rows, &mut moved, 2.0, [false; 2]);
        assert!(rows[1].told == 1.0 && rows[1].width() == W);
    }

    #[test]
    fn box_follows_the_monster() {
        let run = |row: &mut Row, seconds: f32| (0..(seconds * 100.0) as u32).for_each(|_| row.step(0.01, false, false));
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
