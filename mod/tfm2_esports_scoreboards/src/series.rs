//! Quadrados da série nas pontas do topo: um por vitória necessária, preenchidos a cada mapa vencido.
//!
//! A simulação informa a partida e o número do mapa; os mapas anteriores saem do save. O cliente
//! às vezes atrasa a cópia do save: aí vale o placar da tela de resultado, que aparece mesmo quando o mapa é pulado, ou os
//! mapas que vimos acabar. Sem nada disso, ficam os quadrados do próprio jogo.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use mod_api_stable::{EntityKindV1, RecordKindV1, StableClient, StableSim};

use crate::theme::{self, place, set, Theme};
use crate::{is_team, lock, log_line, SIDES};

/// (partida, mapas já jogados na série) da tela. Exibição não tem número de partida, só o do mapa.
static CURRENT: Mutex<Option<(Option<usize>, usize)>> = Mutex::new(None);
/// Por (partida, mapa a partir de 0): o time azul e se o azul venceu.
static WATCHED: LazyLock<Mutex<HashMap<(usize, usize), (Option<usize>, Option<bool>)>>> = LazyLock::new(Default::default);
/// Placar da série na última tela de resultado: [(time, mapas vencidos)], azul e vermelho.
type Score = [(String, usize); 2];
static RESULT: Mutex<Option<Score>> = Mutex::new(None);
/// Última linha de "sem os mapas" no log, para não repetir.
static MISSING: Mutex<String> = Mutex::new(String::new());
const MAX: usize = 3;
const HEIGHT: f32 = 34.0;
const SPACING: f32 = 2.0;

pub fn record(sim: &StableSim<'_>) {
    let Some(o) = sim.sim_origin() else { return };
    let none = mod_api_stable::SimOriginV1::NONE;
    let id = (o.match_id != none).then_some(o.match_id as usize);
    // Num replay, a partida e o mapa vêm zerados: ficam os quadrados do jogo.
    let replay = o.kind == mod_api_stable::SimOriginKindV1::ClientReplay.code();
    let now = (o.set_index != none && !replay).then(|| (id, played_before(o.set_index)));
    let mut current = lock(&CURRENT);
    if *current != now || sim.tick() == 1 {
        log_line(&format!("origem: partida={} mapa={} -> {now:?}", o.match_id, o.set_index));
    }
    *current = now;
}

/// Chamar quando a simulação da tela acaba: guarda quem venceu, que é quem ainda tem nexus.
pub fn finish(sim: &StableSim<'_>) {
    record(sim);
    let Some((Some(id), played)) = *lock(&CURRENT) else { return };
    let map = (id, played);
    let mut standing = [false; 2];
    for e in (0..sim.entity_count()).filter_map(|i| sim.entity_at(i)).filter(|e| e.kind() == Some(EntityKindV1::Nexus) && e.is_alive()) {
        if let Some(s) = standing.get_mut(e.team()) {
            *s = true;
        }
    }
    let won = (standing[0] != standing[1]).then_some(standing[0]);
    let mut watched = lock(&WATCHED);
    let entry = watched.entry(map).or_default();
    if won.is_some() && entry.1 != won {
        entry.1 = won;
        log_line(&format!("fim do mapa {map:?}: azul venceu = {won:?}"));
    }
}

/// Chamar a cada quadro: guarda o placar da tela de resultado do mapa, enquanto ela está aberta.
pub fn watch_result(ctx: &StableClient<'_>) {
    const HEADER: &str = "main.contents.header";
    if !ctx.ui_exists(&format!("{HEADER}.blue_set")) {
        return;
    }
    let text = |node: String| ctx.ui_text(&format!("{HEADER}.{node}")).unwrap_or_default().trim().to_string();
    let [blue, red] = SIDES.map(|side| Some((text(format!("{side}_team")), text(format!("{side}_set")).parse().ok()?)));
    let now = blue.zip(red).map(|(b, r)| [b, r]);
    let mut result = lock(&RESULT);
    if now.is_some() && *result != now {
        log_line(&format!("tela de resultado: {now:?}"));
        *result = now;
    }
}

/// Vitórias de `teams` (esquerda e direita da partida) na tela de resultado, se ela é desta série: mesmos times, que podem ter
/// trocado de lado, e `played` mapas no total.
fn from_result(score: &Score, teams: &[Option<String>; 2], played: usize) -> Option<[usize; 2]> {
    let [Some(left), Some(right)] = teams else { return None };
    let [(blue, b), (red, r)] = score;
    let wins = if is_team(blue, left) && is_team(red, right) {
        [*b, *r]
    } else if is_team(blue, right) && is_team(red, left) {
        [*r, *b]
    } else {
        return None;
    };
    (b + r == played).then_some(wins)
}

/// Os `played` primeiros mapas da partida `id`, se vimos todos.
fn seen(watched: &HashMap<(usize, usize), (Option<usize>, Option<bool>)>, id: usize, played: usize) -> Option<Vec<(usize, bool)>> {
    (0..played).map(|n| watched.get(&(id, n)).and_then(|(blue, won)| Some(((*blue)?, (*won)?)))).collect()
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
pub fn read(ctx: &StableClient<'_>, left_team: usize, teams: &[Option<String>; 2]) -> Option<Series> {
    let (id, played) = (*lock(&CURRENT))?;
    let result = lock(&RESULT).clone();
    let wins = result.as_ref().and_then(|score| from_result(score, teams, played));
    let Some(id) = id else {
        // Exibição: o jogo põe um quadrado por vitória necessária, e o placar só existe na tela de resultado.
        let need = ctx.ui_child_names("ingame.header.blue_info.team_name.sets").len();
        let wins = if played == 0 { [0; 2] } else { wins? };
        return (1..=MAX).contains(&need).then_some(Series { need, wins });
    };
    lock(&WATCHED).entry((id, played)).or_default().0 = Some(left_team);
    let (kind, need) = [RecordKindV1::MatchNormal, RecordKindV1::MatchPractice]
        .into_iter()
        .find_map(|k| Some((k, ctx.record_get_i64(k, id, "need_win")?)))?;
    // Só os mapas anteriores: o atual já pode ter resultado, porque é simulado antes de ser exibido.
    let replays = ctx.record_get_json(kind, id, "replays").unwrap_or_default();
    let mut games: Vec<(usize, bool)> = ids(&replays)
        .into_iter()
        .take(played)
        .filter_map(|r| {
            let blue = ctx.record_get_i64(RecordKindV1::MatchReplay, r, "blue_team_id")?;
            let won = ctx.record_get_json(RecordKindV1::MatchReplay, r, "blue_team_win")?;
            Some((blue as usize, won.trim() == "true"))
        })
        .collect();
    let need = usize::try_from(need).ok().filter(|n| (1..=MAX).contains(n))?;
    if games.len() != played {
        let watched = seen(&lock(&WATCHED), id, played);
        let slot = format!("ingame.header.blue_info.team_name.sets.{}", ctx.ui_child_names("ingame.header.blue_info.team_name.sets").first().cloned().unwrap_or_default());
        let missing = format!(
            "serie sem os mapas do save: {kind:?} {id}, jogados={played}, replays={replays:?}, lidos={games:?}, resultado={result:?} -> {wins:?}, vistos={watched:?}, quadrado={:?} {:?}",
            ctx.ui_runner_name(&slot),
            ctx.ui_state_json(&slot)
        );
        let mut last = lock(&MISSING);
        if *last != missing {
            log_line(&missing);
            *last = missing;
        }
        if let Some(wins) = wins {
            return Some(Series { need, wins });
        }
        games = watched?;
    }
    Some(tally(need, left_team, &games))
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
    fn watched_maps_replace_the_save() {
        let mut watched = HashMap::from([((9, 0), (Some(1), Some(true)))]);
        assert_eq!((seen(&watched, 9, 0), seen(&watched, 9, 1), seen(&watched, 8, 1)), (Some(vec![]), Some(vec![(1, true)]), None));
        // Fechado antes do fim: não se sabe quem venceu.
        watched.insert((9, 1), (Some(2), None));
        assert_eq!(seen(&watched, 9, 2), None);
    }

    #[test]
    fn result_screen_replaces_the_save() {
        let score = [("T1 LCK #3".to_string(), 1), ("Gen.G".to_string(), 0)];
        let teams = |l: &str, r: &str| [Some(l.to_string()), Some(r.to_string())];
        assert_eq!(from_result(&score, &teams("T1", "Gen.G"), 1), Some([1, 0]));
        assert_eq!(from_result(&score, &teams("Gen.G", "T1"), 1), Some([0, 1]));
        // Tela de outro mapa ou de outra partida.
        assert_eq!(from_result(&score, &teams("T1", "Gen.G"), 2), None);
        assert_eq!(from_result(&score, &teams("T1", "KT"), 1), None);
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
