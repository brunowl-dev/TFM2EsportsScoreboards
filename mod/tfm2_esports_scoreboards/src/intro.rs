//! Entrada do placar no começo da partida: a barra desce, o painel das rotas e as câmeras sobem, e o
//! bloco do jogador em foco vem da esquerda. A parte de baixo só existe na visão ampla: entra na
//! primeira vez em que ela é aberta.

use std::time::Instant;

use mod_api_stable::StableClient;

use crate::theme::set;
use crate::{focus, log_line, Rect, PANEL, SIDES};

const HEADER: &str = "ingame.header";
const WIDE: &str = "ingame.wide_data";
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
const BOTTOM_TIME: f32 = BLOCK_DELAY + MOVE;

enum Bottom {
    /// Segundos de visão ampla já aberta.
    Waiting(f32),
    Moving { t: f32, panel_y: f32, cam_y: f32 },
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
        Intro { last: None, t: 0.0, decided: false, header_done: false, bottom: Bottom::Waiting(0.0) }
    }
}

/// Quanto falta percorrer de `from`, em pixels inteiros. Rápido no começo e suave no fim.
fn left(t: f32, from: f32) -> f32 {
    let t = (t / MOVE).clamp(0.0, 1.0);
    (from * (1.0 - t).powi(3)).round()
}

fn show_wide(ctx: &mut StableClient<'_>) {
    set(ctx, WIDE, "y: 0px;");
}

impl Intro {
    /// Numa tela recém-montada: tira tudo da vista antes do primeiro quadro.
    pub fn hide(ctx: &mut StableClient<'_>) {
        set(ctx, HEADER, &format!("y: {}px;", -HEADER_H));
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

    /// As câmeras acharam o lugar delas: a parte de baixo entra. `panel` = o painel no lugar final.
    pub fn start_bottom(&mut self, panel: Rect, cams: &[Rect; 2]) {
        if matches!(self.bottom, Bottom::Waiting(_)) {
            log_line("entrada: parte de baixo");
            self.bottom = Bottom::Moving { t: 0.0, panel_y: panel.1, cam_y: cams[0].1 };
        }
    }

    /// Um quadro. Chamar depois de posicionar as câmeras.
    pub fn step(&mut self, ctx: &mut StableClient<'_>, wide: bool) {
        if self.header_done && matches!(self.bottom, Bottom::Done) {
            return;
        }
        // Um quadro demorado, comum ao montar a tela, não pode engolir a animação.
        let dt = self.last.map_or(0.0, |l| l.elapsed().as_secs_f32()).min(0.05);
        self.last = Some(Instant::now());
        self.t += dt;
        if !self.decided {
            if self.t < WAIT {
                return;
            }
            self.decided = true;
            let clock = focus::screen_second(ctx);
            log_line(&format!("entrada: relogio={clock}s"));
            if clock >= LATE {
                set(ctx, HEADER, "y: 0px;");
                show_wide(ctx);
                self.header_done = true;
                self.bottom = Bottom::Done;
                return;
            }
        }
        if !self.header_done {
            let t = self.t - WAIT;
            ctx.ui_set_properties(HEADER, &format!("y: {}px;", -left(t, HEADER_H)));
            self.header_done = t >= MOVE;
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
            Bottom::Moving { t, panel_y, cam_y } => {
                if *t == 0.0 {
                    show_wide(ctx);
                }
                let (panel_y, cam_y) = (*panel_y, *cam_y);
                // Até a borda de baixo da tela.
                let drop = 1080.0 - panel_y.min(cam_y);
                let panel = left(*t, drop);
                ctx.ui_set_properties(PANEL, &format!("y: {}px;", panel_y + panel));
                ctx.ui_set_properties(&format!("{WIDE}.sb_lines"), &format!("y: {panel}px;"));
                for (side, delay) in SIDES.iter().zip(CAM_DELAY) {
                    ctx.ui_set_properties(&format!("ingame.sb_cam_{side}"), &format!("y: {}px;", cam_y + left(*t - delay, drop)));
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
        assert_eq!(left(BOTTOM_TIME - BLOCK_DELAY, 360.0), 0.0);
    }

    #[test]
    fn measures_only_a_still_panel() {
        let mut intro = Intro::default();
        assert!(!intro.can_measure() && intro.away() == AWAY);
        intro.decided = true;
        assert!(intro.can_measure());
        intro.start_bottom((0.0, 841.0, 1.0, 1.0), &[(0.0, 841.0, 1.0, 1.0); 2]);
        assert!(!intro.can_measure() && intro.away() == 0.0);
        intro.bottom = Bottom::Done;
        assert!(intro.can_measure() && intro.away() == 0.0);
    }
}
