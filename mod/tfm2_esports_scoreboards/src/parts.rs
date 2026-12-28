//! O que o jogador ligou no seletor, em "Personalizar". Uma parte desligada que é do próprio jogo (topo, painel, botões) nunca é
//! tocada, e fica a original; as nossas não aparecem. Por isso a escolha é lida quando a tela da partida é montada: desfazer com ela
//! aberta exigiria repor cada propriedade do jogo.

use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    /// Do jogo, redesenhadas.
    Top,
    Panel,
    Buttons,
    /// Nossas.
    Focus,
    Sponsors,
    Cams,
    Notices,
    Power,
    Timer,
    Intro,
}

/// Chaves do config.ini, as mesmas do seletor (`Config.Parts`). Só "0" desliga: sem a chave, a parte aparece.
const KEYS: [(Part, &str); 10] = [
    (Part::Top, "top"),
    (Part::Panel, "panel"),
    (Part::Buttons, "buttons"),
    (Part::Focus, "focus"),
    (Part::Sponsors, "sponsors"),
    (Part::Cams, "cams"),
    (Part::Notices, "notices"),
    (Part::Power, "power"),
    (Part::Timer, "timer"),
    (Part::Intro, "intro"),
];

/// Um bit por parte desligada.
static OFF: AtomicU32 = AtomicU32::new(0);

fn off(config: &str) -> u32 {
    let zero = |key: &str| config.lines().filter_map(|l| l.trim_start_matches('\u{feff}').split_once('=')).any(|(k, v)| k.trim() == key && v.trim() == "0");
    let mut off = KEYS.iter().filter(|(_, key)| zero(key)).fold(0, |all, (part, _)| all | 1 << *part as u32);
    if off & 1 << Part::Top as u32 != 0 {
        // Ficam em volta da nossa barra: no topo do jogo, cobririam o nome e o logo dos times.
        off |= [Part::Notices, Part::Power, Part::Timer].iter().fold(0, |all, part| all | 1 << *part as u32);
    }
    off
}

/// Chamar quando a tela da partida é montada.
pub fn choose(config: &str) {
    OFF.store(off(config), Ordering::Relaxed);
    let hidden: Vec<_> = KEYS.iter().map(|k| k.0).filter(|p| !p.on()).collect();
    crate::log_line(&format!("partes desligadas: {hidden:?}"));
}

impl Part {
    pub fn on(self) -> bool {
        OFF.load(Ordering::Relaxed) & 1 << self as u32 == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hidden(config: &str) -> Vec<Part> {
        let off = off(config);
        KEYS.iter().map(|k| k.0).filter(|p| off & 1 << *p as u32 != 0).collect()
    }

    #[test]
    fn everything_is_on_until_turned_off() {
        assert!(hidden("").is_empty() && hidden("theme=lck\r\npixel=0\r\nlocal=0\r\npanel=1\r\n").is_empty());
        assert_eq!(hidden("\u{feff}panel = 0\r\ncams=0\r\n"), [Part::Panel, Part::Cams]);
    }

    #[test]
    fn what_surrounds_the_bar_goes_with_it() {
        assert_eq!(hidden("top=0\r\ntimer=1"), [Part::Top, Part::Notices, Part::Power, Part::Timer]);
        assert_eq!(hidden("notices=0"), [Part::Notices]);
    }

    #[test]
    fn the_picker_writes_the_same_keys() {
        let picker = include_str!("../../../editor/TFM2ScoreboardPicker.cs");
        let keys: Vec<String> = KEYS.iter().map(|k| format!("\"{}\"", k.1)).collect();
        assert!(picker.contains(&format!("Parts = {{ {} }}", keys.join(", "))));
    }
}
