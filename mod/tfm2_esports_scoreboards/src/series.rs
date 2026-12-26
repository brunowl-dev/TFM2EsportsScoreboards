//! Quadrados da série nas pontas do topo: um por vitória necessária, preenchidos a cada mapa vencido.
//!
//! A simulação informa a partida e o número do mapa; os mapas anteriores saem do save. Se os dois
//! não batem (o cliente às vezes atrasa a cópia do save), ficam os quadrados do próprio jogo.

use std::sync::Mutex;

use mod_api_stable::{RecordKindV1, StableClient, StableSim};

use crate::theme::{self, place, set, Theme};
use crate::{lock, log_line, SIDES};

/// (partida, mapas já jogados na série) da tela.
static CURRENT: Mutex<Option<(usize, usize)>> = Mutex::new(None);
const MAX: usize = 3;
const HEIGHT: f32 = 34.0;
const SPACING: f32 = 2.0;

pub fn record(sim: &StableSim<'_>) {
    let Some(o) = sim.sim_origin() else { return };
    let none = mod_api_stable::SimOriginV1::NONE;
    let now = (o.match_id != none && o.set_index != none).then(|| (o.match_id as usize, played_before(o.set_index)));
    let mut current = lock(&CURRENT);
    if *current != now || sim.tick() == 1 {
        log_line(&format!("origem: partida={} mapa={} -> {now:?}", o.match_id, o.set_index));
    }
    *current = now;
}

/// O jogo numera os mapas a partir de 1 (visto no log de uma exibição de dois mapas).
fn played_before(set_index: u64) -> usize {
    set_index.saturating_sub(1) as usize
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Series {
    need: usize,
    wins: [usize; 2],
}

/// Conta as vitórias de cada lado. `games`: (time azul do mapa, azul venceu).
fn tally(need: usize, left_team: usize, games: &[(usize, bool)]) -> Series {
    let mut wins = [0; 2];
    for &(blue, blue_won) in games {
        // Os times podem trocar de lado entre os mapas.
        wins[usize::from((blue == left_team) != blue_won)] += 1;
    }
    Series { need, wins }
}

/// "[12, 15]" = 12, 15.
fn ids(json: &str) -> Vec<usize> {
    json.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect()
}

/// None = ainda não dá para saber.
pub fn read(ctx: &StableClient<'_>, left_team: usize) -> Option<Series> {
    let (id, played) = (*lock(&CURRENT))?;
    let (kind, need) = [RecordKindV1::MatchNormal, RecordKindV1::MatchPractice]
        .into_iter()
        .find_map(|k| Some((k, ctx.record_get_i64(k, id, "need_win")?)))?;
    // Só os mapas anteriores: o atual já pode ter resultado, porque é simulado antes de ser exibido.
    let games: Vec<(usize, bool)> = ids(&ctx.record_get_json(kind, id, "replays")?)
        .into_iter()
        .take(played)
        .filter_map(|r| {
            let blue = ctx.record_get_i64(RecordKindV1::MatchReplay, r, "blue_team_id")?;
            let won = ctx.record_get_json(RecordKindV1::MatchReplay, r, "blue_team_win")?;
            Some((blue as usize, won.trim() == "true"))
        })
        .collect();
    let need = usize::try_from(need).ok().filter(|n| (1..=MAX).contains(n))?;
    (games.len() == played).then(|| tally(need, left_team, &games))
}

/// Distância dos quadrados ao topo da tela.
pub const TOP: f32 = 3.0;

pub fn spawn(ctx: &mut StableClient<'_>) {
    for side in SIDES {
        let boxes: String = (0..MAX)
            .map(|i| format!("#b{i}:color {{ visible: false; stroke: 1; color: #ffffff50; back_color: #00000000; ignore_event: true; }} "))
            .collect();
        let ok = ctx.ui_spawn_source(
            "ingame.header",
            &format!("sb_sets_{side}:empty {{ visible: false; ignore_event: true; {boxes} }}"),
        );
        log_line(&format!("quadrados da serie {side}: {ok}"));
    }
}

/// Altura de cada quadrado para `n` deles ocuparem a barra toda.
pub fn box_height(n: usize) -> f32 {
    let n = n.max(1) as f32;
    (HEIGHT - SPACING * (n - 1.0)) / n
}

pub fn draw(ctx: &mut StableClient<'_>, t: &Theme, series: Series) {
    log_line(&format!("serie: {series:?} {:?}", lock(&CURRENT)));
    let bar_x = 960.0 - t.width / 2.0;
    let h = box_height(series.need);
    for (s, side) in SIDES.iter().enumerate() {
        let root = format!("ingame.header.sb_sets_{side}");
        place(ctx, &root, s, (bar_x + 9.0, TOP, 9.0, HEIGHT), "");
        // Vencido = a cor do time, com o contorno mais claro para aparecer na ponta da barra, que é da mesma cor.
        let won = theme::readable(t.accent[s]);
        let light = theme::blend(&won, "#ffffff", 0.45);
        for i in 0..MAX {
            let path = format!("{root}.b{i}");
            let (line, fill) = if i < series.wins[s] { (light.as_str(), won.as_str()) } else { (t.slot, t.slot_bg) };
            let y = i as f32 * (h + SPACING);
            set(ctx, &path, &format!("y: {y}px; width: 9px; height: {h}px; color: {line}; back_color: {fill};"));
            ctx.ui_set_visible(&path, i < series.need);
        }
        ctx.ui_set_visible(&root, true);
        ctx.ui_set_visible(&format!("ingame.header.{side}_info.team_name.sets"), false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_wins_even_when_teams_swap_sides() {
        // T1 (id 1) na esquerda. Ganha o 1º como azul e o 3º como vermelho; perde o 2º.
        let s = tally(3, 1, &[(1, true), (1, false), (0, false)]);
        assert_eq!(s, Series { need: 3, wins: [2, 1] });
        assert_eq!(tally(2, 1, &[]).wins, [0, 0]);
    }

    #[test]
    fn the_current_map_never_counts() {
        assert_eq!((played_before(0), played_before(1), played_before(2)), (0, 0, 1));
    }

    #[test]
    fn reads_replay_ids() {
        assert_eq!(ids("[3340,3341]"), vec![3340, 3341]);
        assert!(ids("[]").is_empty());
    }
}
