//! O que o time ganhou com o monstro morto, para o aviso (`notice`), como nos dragões das transmissões. Os valores vêm das regras da partida.

use std::sync::Mutex;

use mod_api_stable::{BuffV1, SettingTargetV1, StableClient, StableSim};

use crate::slain::Monster;
use crate::lang::say;
use crate::{focus, lock, log_line, timer};

/// Campo da regra, nome curto e se é porcentagem.
const STATS: [(&str, &str, bool); 13] = [
    ("attack", "AD", false),
    ("attack_mult", "AD", true),
    ("magic_power", "AP", false),
    ("magic_power_mult", "AP", true),
    ("defence", "ARMOR", false),
    ("defence_mult", "ARMOR", true),
    ("magic_resistance", "MR", false),
    ("magic_resistance_mult", "MR", true),
    ("hp", "HP", false),
    ("hp_mult", "HP", true),
    ("attack_speed_mult", "ATTACK SPEED", true),
    ("move_speed_mult", "MOVE SPEED", true),
    ("vamp", "LIFESTEAL", true),
];

type Values = [i64; 13];

/// O buff nos minions a cada segundo de partida: segundo, time e valores. A simulação roda à frente da tela.
static SEEN: Mutex<Vec<(usize, usize, Values)>> = Mutex::new(Vec::new());
/// Último buff do Serpen visto nos campeões de cada time, só para conferir no log se a regra bate com ele.
static SERPEN: Mutex<[String; 2]> = Mutex::new([String::new(), String::new()]);

pub fn reset() {
    lock(&SEEN).clear();
    *lock(&SERPEN) = Default::default();
}

fn values(b: &BuffV1) -> Values {
    [
        b.attack, b.attack_mult, b.magic_power, b.magic_power_mult, b.defence, b.defence_mult, b.magic_resistance, b.magic_resistance_mult, b.hp, b.hp_mult,
        b.attack_speed_mult, b.move_speed_mult, b.vamp,
    ]
    .map(i64::from)
}

/// Chamar uma vez por segundo de jogo: guarda o buff do Morgard como está nos minions de cada time.
pub fn record(sim: &StableSim<'_>) {
    for (team, last) in lock(&SERPEN).iter_mut().enumerate() {
        let champion = (0..sim.entity_count()).filter_map(|i| sim.entity_at(i)).find(|e| e.is_champion() && e.team() == team);
        let Some(e) = champion else { continue };
        let all: Vec<String> =
            (0..e.buff_count()).filter_map(|i| e.buff_at(i)).filter(|b| b.name().contains("serpen")).map(|b| format!("{} {}", b.name(), describe(&values(&b), |w| w))).collect();
        let now = all.join(" | ");
        if now != *last {
            log_line(&format!("buff do serpen: time {team} aos {}s: {now}", sim.tick() / 60));
            *last = now;
        }
    }
    let mut found = [None; 2];
    for e in (0..sim.entity_count()).filter_map(|i| sim.entity_at(i)).filter(|e| e.is_minion()) {
        if let Some(slot @ None) = found.get_mut(e.team()) {
            *slot = (0..e.buff_count()).filter_map(|i| e.buff_at(i)).find(|b| b.name() == "epic_minion_buff").map(|b| values(&b));
        }
    }
    let mut seen = lock(&SEEN);
    for (team, now) in found.into_iter().enumerate() {
        let Some(now) = now else { continue };
        if seen.iter().rev().find(|(_, t, _)| *t == team).map(|(_, _, v)| *v) != Some(now) {
            log_line(&format!("buff nos minions: time {team} aos {}s: {}", sim.tick() / 60, describe(&now, |w| w)));
        }
        seen.push((sim.tick() / 60, team, now));
    }
}

/// O que o time `s` ganhou no segundo `t` da tela, se a simulação já passou por lá.
fn seen(all: &[(usize, usize, Values)], s: usize, t: usize) -> Option<Values> {
    all.iter().find(|(at, team, _)| *team == s && (t..t + 60).contains(at)).map(|(.., v)| *v)
}

/// Junta os atributos de mesmo valor: "3% AD/AP, 1% MOVE SPEED". `say` traduz cada nome.
fn describe(values: &Values, say: impl Fn(&'static str) -> &'static str) -> String {
    let mut groups: Vec<(String, Vec<&str>)> = Vec::new();
    for (value, (_, name, percent)) in values.iter().zip(STATS) {
        if *value <= 0 {
            continue;
        }
        let amount = format!("{value}{}", if percent { "%" } else { "" });
        match groups.iter_mut().find(|(a, _)| *a == amount) {
            Some((_, names)) => names.push(say(name)),
            None => groups.push((amount, vec![say(name)])),
        }
    }
    groups.iter().map(|(a, names)| format!("{a} {}", names.join("/"))).collect::<Vec<_>>().join(", ")
}

/// Vazio = as regras não dizem o que ele dá.
pub fn text(ctx: &StableClient<'_>, monster: Monster, s: usize) -> String {
    let text = read(ctx, monster, s);
    log_line(&format!("buff: {text:?}"));
    text
}

fn read(ctx: &StableClient<'_>, monster: Monster, s: usize) -> String {
    let rule = |name: &str| STATS.map(|(field, ..)| ctx.setting_get_i64(SettingTargetV1::GameSetting, &format!("{name}.{field}")).unwrap_or(0));
    match monster {
        // Permanente, para o time todo.
        Monster::Serpen => describe(&rule("epic_permanent_stat"), say),
        // Só para os minions, e mais forte a cada Morgard que nasce.
        Monster::Morgard => {
            let now = focus::screen_second(ctx);
            // O que está mesmo nos minions vale mais que a conta pelas regras.
            if let Some(real) = seen(&lock(&SEEN), s, now) {
                return minions(&real, say);
            }
            let (base, more) = (rule("epic_minion_buff"), rule("epic_minion_buff_increase"));
            let again = timer::spawns(0, now).saturating_sub(1) as i64;
            minions(&std::array::from_fn(|i| base[i] + more[i] * again), say)
        }
    }
}

/// Com as siglas de sempre, para caber no tamanho grande.
fn minions(values: &Values, say: impl Fn(&'static str) -> &'static str) -> String {
    let text = describe(values, |w| say(match w { "ATTACK SPEED" => "AS", "MOVE SPEED" => "MS", w => w }));
    if text.is_empty() {
        return text;
    }
    // "200 HP, 212% HP" = "200+212% HP".
    let hp = format!(" {}", say("HP"));
    let text = if text.matches(&hp).count() == 2 { text.replacen(&format!("{hp}, "), "+", 1) } else { text };
    format!("{}: {text}", say("MINIONS"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Os valores de fábrica do jogo.
    const SERPEN: Values = [0, 3, 0, 3, 0, 3, 0, 3, 0, 0, 0, 1, 0];
    const MORGARD: Values = [40, 0, 0, 0, 0, 0, 0, 0, 200, 200, 20, 20, 0];

    #[test]
    fn buffs_are_complete_and_fit_in_the_large_size() {
        assert_eq!(describe(&[0; 13], |w| w), "");
        assert_eq!(describe(&SERPEN, |w| w), "3% AD/AP/ARMOR/MR, 1% MOVE SPEED");
        assert_eq!(minions(&MORGARD, |w| w), "MINIONS: 40 AD, 200+200% HP, 20% AS/MS");
        for column in 0..crate::lang::COLUMNS {
            let say = |w| crate::lang::word(column, w);
            for text in [describe(&SERPEN, say), minions(&MORGARD, say)] {
                let (size, shown) = crate::theme::fit(&text, 468.0, 20);
                // Nos quatro idiomas das ligas, no tamanho grande; nos outros, inteiro.
                assert!(shown == text && size >= if column < 4 { 20 } else { 12 }, "{column}: {text}");
            }
        }
    }

    #[test]
    fn reads_the_buff_of_the_right_team_and_morgard() {
        let more = MORGARD.map(|v| v * 2);
        let all = [(500, 1, MORGARD), (501, 1, MORGARD), (900, 0, more)];
        assert_eq!((seen(&all, 1, 498), seen(&all, 0, 498), seen(&all, 0, 899), seen(&all, 1, 600)), (Some(MORGARD), None, Some(more), None));
    }
}
