//! Idioma da liga: com a opção ligada no seletor (`local=1`, a mesma chave do EsportsDraft), as nossas palavras saem em
//! coreano na LCK, chinês na LPL e português no CBLOL. Os torneios internacionais e as outras ligas ficam em inglês.

use std::sync::atomic::{AtomicUsize, Ordering};

/// Na ordem das colunas de `WORDS`, depois do inglês.
const LEAGUES: [&str; 3] = ["lck", "lpl", "cblol"];
/// Inglês, coreano, chinês e português. Os nomes dos monstros e "abateu" são os do próprio jogo.
const WORDS: [[&str; 4]; 24] = [
    ["SLAYED THE MORGARD", "모르가드 처치", "击杀莫尔加德", "ABATEU O MORGARD"],
    ["SLAYED THE SERPEN", "세르펜 처치", "击杀双角巨蛇", "ABATEU O SERPEN"],
    ["MORGARD POWER PLAY", "모르가드 파워 플레이", "莫尔加德增益", "POWER PLAY DO MORGARD"],
    ["POWERED BY", "제공", "赞助", "OFERECIMENTO"],
    ["MORGARD", "모르가드", "莫尔加德", "MORGARD"],
    ["SERPEN", "세르펜", "双角巨蛇", "SERPEN"],
    ["HAS SPAWNED", "등장", "已刷新", "NASCEU"],
    ["SPAWNED", "등장", "刷新", "NASCEU"],
    ["ALIVE", "생존", "存活", "VIVO"],
    ["ULT LV.5", "궁극기 LV.5", "大招 LV.5", "ULT NV.5"],
    ["ULT READY", "궁극기 준비", "大招就绪", "ULT PRONTA"],
    ["ULT", "궁극기", "大招", "ULT"],
    ["PATCH", "패치", "版本", "PATCH"],
    ["MINIONS", "미니언", "小兵", "TROPAS"],
    ["AD", "AD", "攻击", "AD"],
    ["AP", "AP", "法强", "AP"],
    ["ARMOR", "방어력", "护甲", "ARMADURA"],
    ["MR", "마저", "魔抗", "RM"],
    ["HP", "체력", "生命", "VIDA"],
    ["ATTACK SPEED", "공속", "攻速", "VEL. ATQ."],
    ["MOVE SPEED", "이속", "移速", "VEL. MOV."],
    ["AS", "공속", "攻速", "VA"],
    ["MS", "이속", "移速", "VM"],
    ["LIFESTEAL", "흡혈", "吸血", "ROUBO DE VIDA"],
];

/// Coluna em uso.
static CURRENT: AtomicUsize = AtomicUsize::new(0);

fn column(theme: &str, local: bool) -> usize {
    LEAGUES.iter().position(|l| local && *l == theme).map_or(0, |i| i + 1)
}

pub fn choose(theme: &str, local: bool) {
    CURRENT.store(column(theme, local), Ordering::Relaxed);
}

/// `local=1` do config.ini.
pub fn wants_local(config: &str) -> bool {
    config.lines().filter_map(|l| l.trim_start_matches('\u{feff}').split_once('=')).any(|(k, v)| k.trim() == "local" && v.trim() == "1")
}

pub fn say(english: &'static str) -> &'static str {
    say_in(CURRENT.load(Ordering::Relaxed), english)
}

fn say_in(column: usize, english: &'static str) -> &'static str {
    WORDS.iter().find(|w| w[0] == english).map_or(english, |w| w[column])
}

#[cfg(test)]
pub const COLUMNS: usize = LEAGUES.len() + 1;

#[cfg(test)]
pub fn word(column: usize, english: &'static str) -> &'static str {
    assert!(WORDS.iter().any(|w| w[0] == english), "sem tradução: {english}");
    say_in(column, english)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_three_leagues_change_the_language() {
        assert_eq!(["lck", "lpl", "cblol", "worlds", "msi", "lec", "lcs", "user_1"].map(|t| column(t, true)), [1, 2, 3, 0, 0, 0, 0, 0]);
        assert_eq!(column("lck", false), 0);
        assert!(LEAGUES.iter().all(|l| crate::theme::THEMES.iter().any(|t| t.id == *l)));
        assert!(wants_local("theme=lck\r\nlocal=1\r\n") && !wants_local("theme=lck\r\nlocal=0") && !wants_local(""));
    }

    #[test]
    fn chinese_and_korean_have_a_font() {
        // A chinesa vem antes da coreana, que só tem uma parte dos ideogramas.
        for name in ["barlow", "barlow_condensed", "bebas_neue", "encode_expanded", "pixel10", "pixel12"] {
            let set = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("font/set/{name}.font_set"))).unwrap();
            for list in set.split(']').filter(|l| l.contains('[')) {
                let at = |font: &str| list.find(font).unwrap_or_else(|| panic!("{name}: sem {font}"));
                assert!(at("NotoSansSC/") < at("NotoSansKR-Bold"));
            }
        }
    }
}
