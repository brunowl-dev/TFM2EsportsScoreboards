//! Entrada do placar no começo da partida: a barra se abre do meio (ver `opening`), os botões dos jogadores vêm dos lados, um
//! depois do outro, o painel das rotas e as câmeras sobem, e o bloco do jogador em foco vem da esquerda.
//! O que só existe na visão ampla entra na primeira vez em que ela é aberta.

use std::time::Instant;

use mod_api_stable::StableClient;

use crate::parts::Part;
use crate::theme::{set, Theme};
use crate::{focus, log_line, opening, Rect, LANES, PANEL, SIDES};

const HEADER: &str = "ingame.header";
const WIDE: &str = "ingame.wide_data";
const NORMAL: &str = "ingame.center_data";
/// A barra e o Power Play, que são o que há de mais alto no topo.
const HEADER_H: f32 = 70.0;
/// Até a entrada, a visão ampla fica fora da tela, para o painel não piscar no lugar final enquanto o
/// jogo calcula a posição dele.
const AWAY: f32 = 3000.0;
/// Espera o jogo escrever o relógio antes de decidir se há entrada.
const WAIT: f32 = 0.25;
/// Segundo da partida a partir do qual não é mais começo: a tela foi aberta no meio dela.
const LATE: usize = 15;
/// Se o painel não aparecer neste tempo de visão ampla, ela volta ao lugar sem animação.
const GIVE_UP: f32 = 1.0;
/// Duração do movimento de cada peça e atraso de cada uma.
const MOVE: f32 = 0.55;
const CAM_DELAY: [f32; 2] = [0.2, 0.28];
const BLOCK_DELAY: f32 = 0.45;
/// Atraso de cada rota em relação à de cima.
const STAGGER: f32 = 0.08;
const BUTTONS_TIME: f32 = MOVE + STAGGER * 4.0;
/// De onde vêm os botões de cada lado. Na visão normal, as duas colunas ficam na direita da tela.
const WIDE_FROM: [f32; 2] = [-420.0, 420.0];
const NORMAL_FROM: [f32; 2] = [930.0, 930.0];
const BOTTOM_TIME: f32 = BLOCK_DELAY + MOVE;

enum Bottom {
    /// Segundos de visão ampla já aberta.
    Waiting(f32),
    Moving { t: f32, panel_y: f32, cam_y: f32, auto_x: f32 },
    Done,
}

pub struct Intro {
    last: Option<Instant>,
    /// Segundos desde que a tela foi montada.
    t: f32,
    decided: bool,
    header_done: bool,
    bottom: Bottom,
}

impl Default for Intro {
    fn default() -> Self {
        // Desligada, tudo já começa no lugar.
        let off = !Part::Intro.on();
        Intro { last: None, t: 0.0, decided: off, header_done: off, bottom: if off { Bottom::Done } else { Bottom::Waiting(0.0) } }
    }
}

/// Quanto falta percorrer de `from`, em pixels inteiros. Rápido no começo e suave no fim.
fn left(t: f32, from: f32) -> f32 {
    let t = (t / MOVE).clamp(0.0, 1.0);
    (from * (1.0 - t).powi(3)).round()
}

/// Botões dos jogadores. O `x` deles no jogo é 0: os vermelhos são ancorados na direita.
fn slide_buttons(ctx: &mut StableClient<'_>, layout: &str, t: f32, from: [f32; 2]) {
    if !Part::Buttons.on() {
        return;
    }
    for (i, lane) in LANES.iter().enumerate() {
        for (side, from) in SIDES.iter().zip(from) {
            let x = left(t - STAGGER * i as f32, from);
            ctx.ui_set_properties(&format!("{layout}.camera_buttons.{lane}.{side}_player"), &format!("x: {x}px;"));
        }
    }
}

fn show_wide(ctx: &mut StableClient<'_>) {
    set(ctx, WIDE, "y: 0px;");
}

impl Intro {
    /// Numa tela recém-montada: tira tudo da vista antes do primeiro quadro.
    pub fn hide(ctx: &mut StableClient<'_>) {
        if !Part::Intro.on() {
            return;
        }
        if Part::Top.on() {
            set(ctx, HEADER, &format!("y: {}px;", -HEADER_H));
        }
        set(ctx, WIDE, &format!("y: {AWAY}px;"));
    }

    /// As câmeras podem medir o painel? Não enquanto ele se move nem antes da decisão.
    pub fn can_measure(&self) -> bool {
        self.decided && !matches!(self.bottom, Bottom::Moving { .. })
    }

    /// Quanto a visão ampla está fora do lugar.
    pub fn away(&self) -> f32 {
        if matches!(self.bottom, Bottom::Waiting(_)) { AWAY } else { 0.0 }
    }

    /// As câmeras acharam o lugar delas: a parte de baixo entra. `panel` = o painel no lugar final;
    /// `auto_x` = o botão da câmera automática.
    pub fn start_bottom(&mut self, panel: Rect, cams: &[Rect; 2], auto_x: f32) {
        if matches!(self.bottom, Bottom::Waiting(_)) {
            log_line("entrada: parte de baixo");
            self.bottom = Bottom::Moving { t: 0.0, panel_y: panel.1, cam_y: cams[0].1, auto_x };
        }
    }

    /// Um quadro. Chamar depois de posicionar as câmeras.
    pub fn step(&mut self, ctx: &mut StableClient<'_>, theme: &Theme, wide: bool) {
        if self.header_done && matches!(self.bottom, Bottom::Done) {
            return;
        }
        // Um quadro demorado, comum ao montar a tela, não pode engolir a animação.
        let dt = self.last.map_or(0.0, |l| l.elapsed().as_secs_f32()).min(0.05);
        self.last = Some(Instant::now());
        self.t += dt;
        if !self.decided {
            if self.t < WAIT {
                // O jogo pode criar os botões depois da tela.
                slide_buttons(ctx, NORMAL, 0.0, NORMAL_FROM);
                return;
            }
            self.decided = true;
            let clock = focus::screen_second(ctx);
            log_line(&format!("entrada: relogio={clock}s"));
            if Part::Top.on() {
                set(ctx, HEADER, "y: 0px;");
            }
            if clock >= LATE {
                show_wide(ctx);
                slide_buttons(ctx, NORMAL, BUTTONS_TIME, NORMAL_FROM);
                self.header_done = true;
                self.bottom = Bottom::Done;
                return;
            }
        }
        if !self.header_done {
            let t = self.t - WAIT;
            if Part::Top.on() {
                opening::draw(ctx, theme, t);
            }
            slide_buttons(ctx, NORMAL, t, NORMAL_FROM);
            self.header_done = t >= BUTTONS_TIME.max(opening::TIME);
        }
        match &mut self.bottom {
            Bottom::Waiting(open) => {
                *open += if wide { dt } else { 0.0 };
                if *open >= GIVE_UP {
                    log_line("entrada: painel nao apareceu");
                    show_wide(ctx);
                    self.bottom = Bottom::Done;
                }
            }
            Bottom::Moving { t, panel_y, cam_y, auto_x } => {
                if *t == 0.0 {
                    show_wide(ctx);
                }
                let (panel_y, cam_y) = (*panel_y, *cam_y);
                // Até a borda de baixo da tela.
                let drop = 1080.0 - panel_y.min(cam_y);
                let panel = left(*t, drop);
                if Part::Panel.on() {
                    ctx.ui_set_properties(PANEL, &format!("y: {}px;", panel_y + panel));
                }
                ctx.ui_set_properties(&format!("{WIDE}.sb_lines"), &format!("y: {panel}px;"));
                for (side, delay) in SIDES.iter().zip(CAM_DELAY) {
                    ctx.ui_set_properties(&format!("ingame.sb_cam_{side}"), &format!("y: {}px;", cam_y + left(*t - delay, drop)));
                }
                slide_buttons(ctx, WIDE, *t, WIDE_FROM);
                if Part::Buttons.on() {
                    let auto_x = *auto_x + left(*t - STAGGER * 5.0, WIDE_FROM[0]);
                    ctx.ui_set_properties(&format!("{WIDE}.auto"), &format!("x: {auto_x}px;"));
                }
                focus::slide(ctx, -left(*t - BLOCK_DELAY, focus::BLOCK_W + 10.0));
                if *t >= BOTTOM_TIME {
                    self.bottom = Bottom::Done;
                } else {
                    // Soma mínima: o primeiro quadro não se repete.
                    *t += dt.max(0.001);
                }
            }
            Bottom::Done => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_ends_in_place() {
        assert_eq!((left(-1.0, 239.0), left(0.0, 239.0)), (239.0, 239.0));
        assert_eq!(left(MOVE, 239.0), 0.0);
        assert!(CAM_DELAY.iter().all(|d| left(BOTTOM_TIME - d, 239.0) == 0.0));
        for from in [WIDE_FROM, NORMAL_FROM].concat() {
            assert_eq!((left(0.0, from), left(BUTTONS_TIME - STAGGER * 4.0, from)), (from, 0.0));
        }
        assert!(BUTTONS_TIME <= BOTTOM_TIME && STAGGER * 5.0 + MOVE <= BOTTOM_TIME);
        assert_eq!(left(BOTTOM_TIME - BLOCK_DELAY, 360.0), 0.0);
    }

    #[test]
    fn measures_only_a_still_panel() {
        let mut intro = Intro::default();
        assert!(!intro.can_measure() && intro.away() == AWAY);
        intro.decided = true;
        assert!(intro.can_measure());
        intro.start_bottom((0.0, 841.0, 1.0, 1.0), &[(0.0, 841.0, 1.0, 1.0); 2], 10.0);
        assert!(!intro.can_measure() && intro.away() == 0.0);
        intro.bottom = Bottom::Done;
        assert!(intro.can_measure() && intro.away() == 0.0);
    }
}
