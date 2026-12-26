//! Caixa embaixo do aviso de monstro morto com o que o time ganhou, como a dos dragões nas transmissões.
//! Sai de trás do aviso, um reflexo passa por ela, e volta antes de ele ir embora. Os valores vêm das regras da partida.

use mod_api_stable::{SettingTargetV1, StableClient};

use crate::slain::Monster;
use crate::theme::{self, crisp, font, set};
use crate::{focus, log_line, timer};

const ROOT: &str = "ingame.header.blue_bar.sb_buff";
const W: f32 = 560.0;
const H: f32 = 34.0;
/// Encostada: a borda preta de cima é a de baixo do aviso.
const JOIN: f32 = 2.0;
/// Borda preta e moldura, 2 px cada.
const EDGE: f32 = 4.0;
const TEXT_W: f32 = 460.0;
/// Quando sai e quanto leva; depois, o reflexo.
const OUT: f32 = 0.8;
const MOVE: f32 = 0.6;
const SHINE: f32 = 1.5;
const SHINE_TIME: f32 = 0.7;
const SHINE_W: f32 = 40.0;

/// Campo da regra, nome curto e se é porcentagem.
const STATS: [(&str, &str, bool); 12] = [
    ("attack", "AD", false),
    ("attack_mult", "AD", true),
    ("magic_power", "AP", false),
    ("magic_power_mult", "AP", true),
    ("defence", "ARMOR", false),
    ("defence_mult", "ARMOR", true),
    ("magic_resistance", "MR", false),
    ("magic_resistance_mult", "MR", true),
    ("hp_mult", "HP", true),
    ("attack_speed_mult", "ATTACK SPEED", true),
    ("move_speed_mult", "MOVE SPEED", true),
    ("vamp", "LIFESTEAL", true),
];

/// Junta os atributos de mesmo valor: "3% AD, AP + 1% MOVE SPEED".
fn describe(values: &[i64; 12]) -> String {
    let mut groups: Vec<(String, Vec<&str>)> = Vec::new();
    for (value, (_, name, percent)) in values.iter().zip(STATS) {
        if *value <= 0 {
            continue;
        }
        let amount = format!("{value}{}", if percent { "%" } else { "" });
        match groups.iter_mut().find(|(a, _)| *a == amount) {
            Some((_, names)) => names.push(name),
            None => groups.push((amount, vec![name])),
        }
    }
    groups.iter().map(|(a, names)| format!("{a} {}", names.join(", "))).collect::<Vec<_>>().join(" + ")
}

fn read(ctx: &StableClient<'_>, monster: Monster) -> String {
    let rule = |name: &str| STATS.map(|(field, ..)| ctx.setting_get_i64(SettingTargetV1::GameSetting, &format!("{name}.{field}")).unwrap_or(0));
    match monster {
        // Permanente, para o time todo.
        Monster::Serpen => describe(&rule("epic_permanent_stat")),
        // Só para os minions, e mais forte a cada Morgard que nasce.
        Monster::Morgard => {
            let (base, more) = (rule("epic_minion_buff"), rule("epic_minion_buff_increase"));
            let again = timer::spawns(0, focus::screen_second(ctx)).saturating_sub(1) as i64;
            let text = describe(&std::array::from_fn(|i| base[i] + more[i] * again));
            minions(text)
        }
    }
}

/// Com as siglas de sempre, para caber no tamanho grande.
fn minions(text: String) -> String {
    if text.is_empty() { text } else { format!("MINIONS: {}", text.replace("ATTACK SPEED", "AS").replace("MOVE SPEED", "MS")) }
}

/// Antes do aviso, para ficar atrás dele.
pub fn spawn(ctx: &mut StableClient<'_>, mod_id: &str) {
    let source = format!(
        r##"sb_buff:empty {{ x: {}px; width: {W}px; height: {H}px; visible: false; ignore_event: true;
  #edge:color {{ width: 100%; height: 100%; color: #06070bff; ignore_event: true; }}
  #frame:color {{ x: 2px; y: 2px; width: {}px; height: {}px; ignore_event: true; }}
  #bg:color {{ x: {EDGE}px; y: {EDGE}px; width: {}px; height: {inner}px; ignore_event: true; }}
  #shine:color {{ y: {EDGE}px; width: 0px; height: {inner}px; color: #ffffff70; ignore_event: true; }}
  #icon:image {{ y: 8px; width: 22px; height: 18px; sample_linear: false; source: "asset/{mod_id}/aseprite_resources/ui/icons"; rect_tag: "serpen"; ignore_event: true; }}
  #text:label {{ @"asset/base/style/main#bold_label"; align_x: Center; align_y: Center; text: ""; ignore_event: true; }}
}}"##,
        960.0 - W / 2.0,
        W - 4.0,
        H - 4.0,
        W - 2.0 * EDGE,
        inner = H - 2.0 * EDGE,
    );
    log_line(&format!("caixa do buff: {}", ctx.ui_spawn_source("ingame.header.blue_bar", &source)));
}

/// Moldura, letra e fundo, nas cores do monstro. false = as regras não dizem o que ele dá.
pub fn start(ctx: &mut StableClient<'_>, monster: Monster, id: &str, [frame, dark, light]: [&str; 3]) -> bool {
    let text = read(ctx, monster);
    log_line(&format!("buff: {text:?}"));
    let node = |n: &str| format!("{ROOT}.{n}");
    set(ctx, &node("frame"), &format!("color: {frame};"));
    set(ctx, &node("bg"), &format!("color: {light};"));
    let (size, text) = theme::fit(&text, TEXT_W, 20);
    // O ícone encosta no texto, e os dois juntos ficam no meio.
    let x = (W - TEXT_W - 34.0) / 2.0;
    set(ctx, &node("icon"), &format!(r#"x: {x}px; rect_tag: "{id}"; color: {dark};"#));
    set(ctx, &node("text"), &format!("x: {}px; y: {EDGE}px; width: {TEXT_W}px; height: {}px; color: {dark}; {}", x + 30.0, crisp(size, 26.0), font(size)));
    ctx.ui_set_text(&node("text"), &text);
    !text.is_empty()
}

/// Quanto da caixa está para fora, de 0 a 1.
fn out(t: f32, leave: f32) -> f32 {
    let k = ((t - OUT) / MOVE).min((leave - t) / MOVE).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Um quadro: `bottom` = onde o aviso termina; `leave` = quando ele começa a sair.
pub fn draw(ctx: &mut StableClient<'_>, time: f32, bottom: f32, leave: f32) {
    let k = out(time, leave);
    ctx.ui_set_visible(ROOT, k > 0.0);
    if k == 0.0 {
        return;
    }
    set(ctx, ROOT, &format!("y: {}px;", (bottom - H + (H - JOIN) * k).round()));
    let run = (time - SHINE) / SHINE_TIME;
    let (from, room) = (EDGE, W - 2.0 * EDGE);
    let (a, b) = ((run * (room + SHINE_W) - SHINE_W).clamp(0.0, room).round(), (run * (room + SHINE_W)).clamp(0.0, room).round());
    set(ctx, &format!("{ROOT}.shine"), &format!("x: {}px; width: {}px;", from + a, b - a));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_the_buff() {
        assert_eq!(describe(&[0, 3, 0, 3, 0, 3, 0, 3, 0, 0, 1, 0]), "3% AD, AP, ARMOR, MR + 1% MOVE SPEED");
        assert_eq!(describe(&[40, 0, 0, 0, 0, 0, 0, 0, 200, 20, 20, 0]), "40 AD + 200% HP + 20% ATTACK SPEED, MOVE SPEED");
        assert_eq!(describe(&[0; 12]), "");
    }

    #[test]
    fn default_buffs_fit_in_the_large_size() {
        let serpen = describe(&[0, 3, 0, 3, 0, 3, 0, 3, 0, 0, 1, 0]);
        let morgard = minions(describe(&[40, 0, 0, 0, 0, 0, 0, 0, 200, 20, 20, 0]));
        assert_eq!(morgard, "MINIONS: 40 AD + 200% HP + 20% AS, MS");
        for text in [serpen, morgard] {
            assert_eq!(theme::fit(&text, TEXT_W, 20), (20, text));
        }
    }

    #[test]
    fn strip_comes_and_goes_with_the_banner() {
        assert_eq!((out(0.0, 6.2), out(OUT, 6.2), out(OUT + MOVE, 6.2), out(6.2, 6.2), out(9.0, 6.2)), (0.0, 0.0, 1.0, 0.0, 0.0));
    }
}
