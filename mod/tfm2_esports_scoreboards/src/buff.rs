//! Caixa embaixo do aviso de monstro morto com o que o time ganhou, como a dos dragões nas transmissões.
//! Sai de trás do aviso, um reflexo passa por ela, e volta antes de ele ir embora. Os valores vêm das regras da partida.

use std::sync::Mutex;

use mod_api_stable::{BuffV1, SettingTargetV1, StableClient, StableSim};

use crate::slain::{self, Monster, BEAM, SOFT, TRAIL};
use crate::theme::{self, crisp, font, put, put_at, set, show};
use crate::lang::say;
use crate::{focus, lock, log_line, timer};

const ROOT: &str = "ingame.header.blue_bar.sb_buff";
const W: f32 = slain::W;
pub const H: f32 = 30.0;
/// Encostada: a borda preta de cima é a de baixo do aviso.
const JOIN: f32 = 2.0;
/// Borda preta e moldura, 2 px cada.
const EDGE: f32 = 4.0;
const TEXT_W: f32 = W - 44.0;
/// Quando sai e quanto leva; depois, o reflexo.
const OUT: f32 = 0.5;
pub const MOVE: f32 = 0.4;
const SHINE: f32 = 1.0;
const SHINE_TIME: f32 = 0.5;
const SHINE_W: f32 = 40.0;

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

/// Antes do aviso, para ficar atrás dele.
pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    let source = format!(
        r##"sb_buff:empty {{ x: {}px; width: {W}px; height: {H}px; visible: false; ignore_event: true;
  #edge:color {{ width: 100%; height: 100%; color: #06070bff; ignore_event: true; }}
  #frame:color {{ x: 2px; y: 2px; width: {}px; height: {}px; ignore_event: true; }}
  #painted:color {{ width: 0px; ignore_event: true; }}
  #bg:color {{ x: {EDGE}px; y: {EDGE}px; width: {}px; height: {inner}px; ignore_event: true; }}
  #team:color {{ width: 0px; ignore_event: true; }}
  #trail:color {{ width: 0px; ignore_event: true; }}
  #beam:color {{ width: 0px; ignore_event: true; }}
  #shine:color {{ y: {EDGE}px; width: 0px; height: {inner}px; color: #ffffff70; ignore_event: true; }}
  #icon:image {{ y: 6px; width: 22px; height: 18px; sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/icons"; rect_tag: "serpen"; ignore_event: true; }}
  #text:label {{ @"asset/base/style/main#bold_label"; align_x: Center; align_y: Center; text: ""; ignore_event: true; }}
  {}
}}"##,
        960.0 - W / 2.0,
        W - 4.0,
        H - 4.0,
        W - 2.0 * EDGE,
        slain::lights(),
        inner = H - 2.0 * EDGE,
    );
    log_line(&format!("caixa do buff: {}", ctx.ui_spawn_source("ingame.header.blue_bar", &source)));
}

/// Escreve o que o time `s` ganhou. false = as regras não dizem o que ele dá.
pub fn start(ctx: &mut StableClient<'_>, monster: Monster, s: usize, id: &str) -> bool {
    let text = read(ctx, monster, s);
    log_line(&format!("buff: {text:?}"));
    let node = |n: &str| format!("{ROOT}.{n}");
    let (size, text) = theme::fit(&text, TEXT_W, 20);
    // O ícone encosta no texto, e os dois juntos ficam no meio.
    let x = (W - TEXT_W - 34.0) / 2.0;
    set(ctx, &node("icon"), &format!(r#"x: {x}px; rect_tag: "{id}";"#));
    set(ctx, &node("text"), &format!("x: {}px; y: {EDGE}px; width: {TEXT_W}px; height: {}px; {}", x + 30.0, crisp(size, H - 2.0 * EDGE), font(size)));
    ctx.ui_set_text(&node("text"), &text);
    !text.is_empty()
}

/// Quanto da caixa está para fora, de 0 a 1.
fn out(t: f32, leave: f32) -> f32 {
    let k = ((t - OUT) / MOVE).min((leave - t) / MOVE).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Um quadro: `bottom` = onde o aviso termina; `leave` = quando ele começa a sair; `x` = até onde a linha do
/// aviso pintou, do lado `s`; `ray` = quanto o raio da borda já andou. Cores da moldura, das letras e do fundo,
/// antes e depois da linha. Devolve quanto da caixa aparece embaixo do aviso.
pub fn draw(ctx: &mut StableClient<'_>, time: f32, bottom: f32, leave: f32, s: usize, (x, ray): (f32, f32), [old, new]: [&[&str; 3]; 2]) -> f32 {
    let k = out(time, leave);
    show(ctx, ROOT, k > 0.0);
    if k == 0.0 {
        return 0.0;
    }
    put(ctx, ROOT, &format!("y: {}px;", (bottom - H + (H - JOIN) * k).round()));
    // O ícone fica na ponta esquerda, e o texto no meio: mudam quando a linha passa por eles.
    let icon = if s == 0 { x / 40.0 } else { (x - W + 40.0) / 40.0 };
    let (icon, text) = (theme::blend(old[1], new[1], icon), theme::blend(old[1], new[1], (x - W * 0.25) / (W * 0.5)));
    for (node, color) in [("frame", old[0]), ("bg", old[2]), ("icon", &icon), ("text", &text)] {
        put(ctx, &format!("{ROOT}.{node}"), &format!("color: {color};"));
    }
    let to = (x - EDGE).clamp(0.0, W - 2.0 * EDGE);
    let on = if to < W - 2.0 * EDGE { 1.0 } else { 0.0 };
    slain::draw_ray(ctx, &format!("{ROOT}.painted"), ROOT, s, (W, H), 0.0, ray, new[0]);
    for (node, from, color) in [("team", 0.0, new[2].to_string()), ("trail", to - TRAIL * on, format!("#ffffff{}", SOFT[1])), ("beam", to - BEAM * on, format!("#ffffff{}", SOFT[0]))] {
        let from = from.max(0.0);
        put_at(ctx, &format!("{ROOT}.{node}"), s, (EDGE + from, EDGE, to - from, H - 2.0 * EDGE), &format!("color: {color};"));
    }
    let run = (time - SHINE) / SHINE_TIME;
    let (from, room) = (EDGE, W - 2.0 * EDGE);
    let (a, b) = ((run * (room + SHINE_W) - SHINE_W).clamp(0.0, room).round(), (run * (room + SHINE_W)).clamp(0.0, room).round());
    put(ctx, &format!("{ROOT}.shine"), &format!("x: {}px; width: {}px;", from + a, b - a));
    (H - JOIN) * k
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
                assert_eq!(theme::fit(&text, TEXT_W, 20), (20, text));
            }
        }
    }

    #[test]
    fn reads_the_buff_of_the_right_team_and_morgard() {
        let more = MORGARD.map(|v| v * 2);
        let all = [(500, 1, MORGARD), (501, 1, MORGARD), (900, 0, more)];
        assert_eq!((seen(&all, 1, 498), seen(&all, 0, 498), seen(&all, 0, 899), seen(&all, 1, 600)), (Some(MORGARD), None, Some(more), None));
    }

    #[test]
    fn strip_comes_and_goes_with_the_banner() {
        assert_eq!((out(0.0, 6.2), out(OUT, 6.2), out(OUT + MOVE, 6.2), out(6.2, 6.2), out(9.0, 6.2)), (0.0, 0.0, 1.0, 0.0, 0.0));
    }
}
