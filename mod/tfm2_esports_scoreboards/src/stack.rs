//! As peças do próprio jogo no nosso estilo: a pilha de botões dos jogadores, a câmera automática e
//! as janelas que aparecem ao passar o mouse.
//!
//! Os botões continuam sendo os do jogo, só redecorados: clique, tecla e mouse dependem deles. O
//! texto original sai da tela, mas não some, porque o EsportsNames e o `focus` o leem.

use mod_api_stable::StableClient;

use crate::theme::{crisp, fit, font, set, Theme};
use crate::{log_line, LANES, MOD_ID, SIDES};

/// Visão ampla e visão normal: a pasta dos botões e o botão da câmera automática de cada uma.
const LAYOUTS: [(&str, &str); 2] = [
    ("ingame.wide_data", "ingame.wide_data.auto"),
    ("ingame.center_data", "ingame.option_buttons.auto"),
];
/// Altura da câmera automática na visão ampla: cabe entre os jogadores e a faixa do patch sem tirar
/// a coluna do meio da tela. A do jogo tem 50.
pub const AUTO_H: f32 = 26.0;
/// O traço do botão passa 1 px para fora: com isto ele encosta na borda da tela sem sair dela.
pub const EDGE: f32 = 1.0;
const TEXT: &str = "#eceef5ff";
const DIM: &str = "#9aa0b4ff";

#[derive(Default)]
pub struct Stack {
    /// Por visão e lado: tamanho dos botões quando foram decorados com o visual atual.
    styled: [[(f32, f32); 2]; 2],
    /// Último texto lido de cada botão.
    texts: [[[String; 5]; 2]; 2],
    /// Janela de dados do jogador de cada botão, já decorada.
    popups: [[[bool; 5]; 2]; 2],
}

/// Largura dos botões de cada lado para eles ocuparem `blue` e `red` pixels, com o traço.
pub fn widths(blue: f32, red: f32) -> [f32; 2] {
    [blue, red].map(|w| w - 2.0 * EDGE)
}

/// "Lv.2 T1 Doran (F1)" = ("2", "T1 Doran", "F1").
fn parse_label(label: &str) -> (String, String, String) {
    let label = label.trim();
    let (head, key) = match label.rsplit_once('(') {
        Some((head, key)) if key.ends_with(')') => (head.trim_end(), &key[..key.len() - 1]),
        _ => (label, ""),
    };
    let (level, name) = match head.split_once(char::is_whitespace) {
        Some((first, rest)) if first.contains(|c: char| c.is_ascii_digit()) => {
            (first.chars().filter(char::is_ascii_digit).collect(), rest.trim())
        }
        _ => (String::new(), head),
    };
    (level, name.to_string(), key.to_string())
}

fn button_style(t: &Theme) -> String {
    let btn = |color: &str| {
        format!("btn: {{ rounding: Uniform {{ rounding: 0; }} color: {color}; stroke: 2; back_color: {}; }}", t.panel)
    };
    format!("{} hover: {{ {} }} active: {{ {} }}", btn(t.line), btn(DIM), btn("#f4f4f4ff"))
}

fn button(layout: usize, s: usize, l: usize) -> String {
    format!("{}.camera_buttons.{}.{}_player", LAYOUTS[layout].0, LANES[l], SIDES[s])
}

/// `k`: 1 no `ingame`, 1,3 no `ingame_c`.
fn style_button(ctx: &mut StableClient<'_>, t: &Theme, path: &str, s: usize, wide: bool, w: f32, h: f32) {
    let k = h / 60.0;
    let p = |v: f32| (v * k).round();
    set(ctx, path, &button_style(t));
    set(ctx, &format!("{path}.text"), "y: -3000px;");
    if !ctx.ui_exists(&format!("{path}.sb_name")) {
        let label = |id: &str, align: &str| {
            format!(r#"{id}:label {{ @"asset/base/style/main#bold_label"; align_x: {align}; align_y: Center; text: ""; ignore_event: true; }}"#)
        };
        ctx.ui_spawn_source(path, &label("sb_name", "Left"));
        ctx.ui_spawn_source(path, &label("sb_key", "Right"));
        ctx.ui_spawn_source(path, "sb_team:color { ignore_event: true; }");
        ctx.ui_spawn_source(
            path,
            r##"sb_level:color { color: #0a0b11ff; ignore_event: true; #t:label { @"asset/base/style/main#bold_label"; width: 100%; height: 100%; align_x: Center; align_y: Center; color: #ffd35aff; text: ""; ignore_event: true; } }"##,
        );
        // Luz e sombra da vida, como na barra do bloco.
        ctx.ui_spawn_source(&format!("{path}.hp_bg.hp_bar"), "sb_light:color { width: 100%; height: 2px; color: #8fe08aff; ignore_event: true; }");
        ctx.ui_spawn_source(
            &format!("{path}.hp_bg.hp_bar"),
            "sb_dark:color { anchor_y: 1; pivot_y: 1; width: 100%; height: 2px; color: #2b7f45ff; ignore_event: true; }",
        );
    }
    set(ctx, &format!("{path}.sb_key"), &format!("x: {}px; y: {}px; width: 26px; height: 16px; color: {DIM}; {}", w.round() - p(68.0), p(14.0), font(10)));
    // Faixa do time na borda de fora da tela.
    set(
        ctx,
        &format!("{path}.sb_team"),
        &format!("anchor_x: {s}; pivot_x: {s}; x: {}px; y: 2px; width: 4px; height: {}px; color: {};", if s == 0 { 2 } else { -2 }, h.round() - 4.0, t.side[s]),
    );
    set(ctx, &format!("{path}.sb_level"), &format!("x: {}px; y: {}px; width: 16px; height: 12px;", p(8.0), p(8.0)));
    set(ctx, &format!("{path}.sb_level.t"), &font(10));
    set(ctx, &format!("{path}.icon.ult_indicator"), "width: 8px; height: 8px; rounding: Uniform { rounding: 0; }");
    set(ctx, &format!("{path}.hp_bg"), "color: #1c2a22ff;");
    if wide {
        // O botão ficou mais largo que o do jogo: a vida e o ícone de detalhes vão até o fim dele.
        set(ctx, &format!("{path}.hp_bg"), &format!("width: {}px;", w.round() - p(70.0)));
        if let Some(id) = ctx.ui_child_names(path).into_iter().find(|n| n.starts_with("view_detail")) {
            set(ctx, &format!("{path}.{id}"), &format!("anchor_x: 1; pivot_x: 1; x: -{}px;", p(12.0)));
        }
    }
    set(ctx, &format!("{path}.hp_bg.hp_bar"), "color: #3fae55ff;");
}

fn write_button(ctx: &mut StableClient<'_>, path: &str, text: &str, w: f32, h: f32) {
    let p = |v: f32| (v * h / 60.0).round();
    let (level, name, key) = parse_label(text);
    // Do ícone do campeão até a tecla. A visão normal tem botões mais largos.
    let room = w.round() - p(130.0);
    let (size, name) = fit(&name, room, 20);
    set(
        ctx,
        &format!("{path}.sb_name"),
        &format!("x: {}px; y: {}px; width: {}px; height: {}px; color: {TEXT}; {}", p(60.0), p(11.0), room + 2.0, crisp(size, 24.0), font(size)),
    );
    ctx.ui_set_text(&format!("{path}.sb_name"), &name);
    ctx.ui_set_text(&format!("{path}.sb_key"), &key);
    ctx.ui_set_text(&format!("{path}.sb_level.t"), &level);
}

/// O botão guarda texto e ícone em blocos: manda os blocos inteiros, para o caso de o jogo trocar o
/// bloco em vez de juntar.
fn style_auto(ctx: &mut StableClient<'_>, t: &Theme, path: &str, wide: bool) {
    let (w, h) = ctx.ui_node_rect(path).map_or((300.0, 50.0), |r| (r.2, r.3));
    let k = if wide { 1.0 } else { h / 50.0 };
    // O jogo centraliza ícone e texto juntos na horizontal; na vertical valem estes números.
    let (size, icon_y, text_y, text_h) = if wide {
        (format!("height: {AUTO_H}px; centering: {{ x: 0; y: 0; w: {w}; h: {AUTO_H}; }}"), 5.73, 1.0, AUTO_H - 2.0)
    } else {
        (String::new(), 17.73 * k, 11.0 * k, 28.0 * k)
    };
    let text = ctx.ui_text(path).filter(|s| !s.is_empty()).unwrap_or("#asset/base/text/ui?ingame.auto".into());
    let text = text.replace(['"', '\\'], "");
    set(
        ctx,
        path,
        &format!(
            r#"{size} {} icon: {{ source: "asset/base/ui/ingame/auto_camera"; color: {TEXT}; rect: {{ x: {}; y: {}; w: {}; h: {}; }} }}
text: {{ rect: {{ x: {}; y: {}; w: {}; h: {}; }} text: "{text}"; color: {TEXT}; align_x: Center; align_y: Center; {} }}"#,
            button_style(t),
            207.5 * k, icon_y, 20.0 * k, 14.55 * k,
            237.5 * k, text_y, 108.0 * k, crisp(20, text_h),
            font(20)
        ),
    );
}

/// Ícone de pessoa do botão e a janela com os dados do jogador que ele abre. false = ainda não existe.
fn style_popup(ctx: &mut StableClient<'_>, t: &Theme, button: &str) -> bool {
    let Some(id) = ctx.ui_child_names(button).into_iter().find(|n| n.starts_with("view_detail")) else { return false };
    let icon = format!("{button}.{id}");
    let state = |name: &str, color: &str| {
        format!(
            r#"{name}: Image {{ prop: {{ source: "asset/{MOD_ID}/aseprite_resources/ui/icons"; rect_tag: "detail"; sample_linear: false; color: {color}; }} }}"#
        )
    };
    set(ctx, &icon, &format!("style: {{ {} {} {} }}", state("normal", DIM), state("hover", "#ffffffff"), state("active", "#ffffffff")));

    let popup = format!("{icon}.popup");
    let square = "rounding: Uniform { rounding: 0; }";
    set(ctx, &popup, &format!("back_color: {}; color: {}; stroke: 2; {square}", t.panel, t.line));
    set(ctx, &format!("{popup}.header"), &format!("color: #0a0b11ff; {square}"));
    set(ctx, &format!("{popup}.header.face_slot"), &format!("color: {}; {square}", t.panel));
    let label = |ctx: &mut StableClient<'_>, path: &str, extra: &str, size: u32| {
        if ctx.ui_exists(path) {
            set(ctx, path, &format!("{extra} {}", font(size)));
        }
    };
    label(ctx, &format!("{popup}.header.name"), "height: 27px;", 20);
    label(ctx, &format!("{popup}.header.position_name"), "height: 27px;", 20);
    // Os textos com 35 px de altura já caem no pixel certo; o do total, de 52 px, precisa de meio pixel.
    for row in ctx.ui_child_names(&popup) {
        let row_path = format!("{popup}.{row}");
        match row.as_str() {
            "header" => continue,
            "overall" => {
                set(ctx, &format!("{row_path}.card"), &format!("back_color: #ffffff0c; color: {}; {square}", t.line));
                label(ctx, &format!("{row_path}.name"), "y: 1.5px;", 20);
                label(ctx, &format!("{row_path}.value"), "y: 0.5px;", 24);
            }
            _ => {
                label(ctx, &format!("{row_path}.name"), "", 20);
                label(ctx, &format!("{row_path}.value"), "", 20);
                let line = format!("{row_path}.line");
                if ctx.ui_exists(&line) {
                    set(ctx, &line, &format!("color: {}60;", &t.line[..7]));
                }
            }
        }
    }
    true
}

/// Janelas do campeão, dos itens e das dicas.
fn style_tooltips(ctx: &mut StableClient<'_>, t: &Theme) {
    let square = "rounding: Uniform { rounding: 0; }";
    for path in ["ingame.champion_tooltip", "ingame.tooltip"] {
        set(ctx, path, &format!("back_color: {}; color: {}; stroke: 2; {square}", t.panel, t.line));
    }
    set(ctx, "ingame.item_tooltip", &format!("color: {}; {square}", t.line));
    set(ctx, "ingame.item_tooltip.bg", &format!("color: {}; {square}", t.panel));
    set(ctx, "ingame.item_tooltip.data.slot", &format!("color: {}; {square}", t.line));

    let tip = "ingame.champion_tooltip";
    set(ctx, &format!("{tip}.hp"), "color: #1c2a22ff;");
    set(ctx, &format!("{tip}.hp.bar"), "color: #3fae55ff;");
    set(ctx, &format!("{tip}.hp.value"), &format!("y: 0.5px; {}", font(20)));
    for (stat, icon) in [("ad", "ad"), ("ap", "ap"), ("defense", "armor"), ("magic_resistance", "mr"), ("attack_speed", "as"), ("move_speed", "speed")] {
        let node = format!("{tip}.stat.{stat}");
        set(
            ctx,
            &format!("{node}.icon"),
            &format!(r#"width: 16px; height: 16px; sample_linear: false; source: "asset/{MOD_ID}/aseprite_resources/ui/icons"; rect_tag: "{icon}";"#),
        );
        set(ctx, &format!("{node}.value"), &format!("x: 3px; height: 19px; {}", font(20)));
    }
}

impl Stack {
    /// O visual mudou: decorar tudo de novo.
    pub fn repaint(&mut self, ctx: &mut StableClient<'_>, t: &Theme) {
        self.styled = Default::default();
        self.popups = Default::default();
        // Os nomes também mudam de fonte.
        self.texts = Default::default();
        style_tooltips(ctx, t);
    }

    pub fn update(&mut self, ctx: &mut StableClient<'_>, t: &Theme) {
        for (i, (layout, auto)) in LAYOUTS.iter().enumerate() {
            if !ctx.ui_visible(layout).unwrap_or(false) {
                continue;
            }
            for s in 0..2 {
                // Altura 0 = o jogo ainda não montou os botões.
                let Some((_, _, w, h)) = ctx.ui_node_rect(&button(i, s, 4)).filter(|r| r.3 > 0.0) else { continue };
                let fresh = self.styled[i][s] != (w, h);
                if fresh {
                    self.styled[i][s] = (w, h);
                    self.texts[i][s] = Default::default();
                    if s == 0 {
                        style_auto(ctx, t, auto, i == 0);
                    }
                    let bar = |node: &str| ctx.ui_node_rect(&format!("{}.hp_bg{node}", button(i, s, 0))).map(|r| r.2);
                    log_line(&format!("pilha {layout} lado {s}: tamanho={w}x{h} vida={:?} de {:?} filhos={:?}", bar(".hp_bar"), bar(""), ctx.ui_child_names(&button(i, s, 0))));
                }
                for l in 0..5 {
                    let path = button(i, s, l);
                    if fresh {
                        style_button(ctx, t, &path, s, i == 0, w, h);
                    }
                    if !self.popups[i][s][l] {
                        self.popups[i][s][l] = style_popup(ctx, t, &path);
                    }
                    let text = ctx.ui_text(&format!("{path}.text")).unwrap_or_default();
                    if text != self.texts[i][s][l] {
                        write_button(ctx, &path, &text, w, h);
                        self.texts[i][s][l] = text;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_the_button_text() {
        let s = |a: &str, b: &str, c: &str| (a.to_string(), b.to_string(), c.to_string());
        assert_eq!(parse_label("Lv.2 T1 Doran (F1)"), s("2", "T1 Doran", "F1"));
        assert_eq!(parse_label("Lv.12 Junhao  (F10)"), s("12", "Junhao", "F10"));
        assert_eq!(parse_label("Lv.3 Kiin"), s("3", "Kiin", ""));
        assert_eq!(parse_label("Kiin"), s("", "Kiin", ""));
        assert_eq!(parse_label(""), s("", "", ""));
    }

    #[test]
    fn buttons_line_up_with_what_is_below() {
        // Bloco de 0 a 350 e minimapa de 1560 a 1920; o traço passa 1 px de cada lado.
        let [blue, red] = widths(350.0, 1920.0 - 1560.0);
        assert_eq!((EDGE - 1.0, EDGE + blue + 1.0), (0.0, 350.0));
        assert_eq!((1920.0 - EDGE - red - 1.0, 1920.0 - EDGE + 1.0), (1560.0, 1920.0));
    }

    #[test]
    fn art_has_every_icon() {
        let sheet = include_str!("../aseprite_resources/ui/icons#data.sprite_sheet");
        for icon in ["tower", "gold", "serpen", "morgard", "up_blue", "up_red", "detail", "ad", "ap", "armor", "mr", "as", "speed"] {
            assert!(sheet.contains(&format!("\"{icon}\"")), "{icon}");
        }
    }
}
