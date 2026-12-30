//! Idioma da liga: com a opção ligada no seletor (`local=1`, a mesma chave do EsportsDraft), as nossas palavras saem em
//! coreano na LCK, chinês na LPL e português no CBLOL e no Circuitão. Os torneios internacionais e as outras ligas ficam em inglês.
//! Com ela desligada, saem no idioma em que o jogador usa o jogo.

use mod_api_stable::StableClient;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Na ordem das colunas de `WORDS`, depois do inglês.
const LEAGUES: [&str; 3] = ["lck", "lpl", "cblol"];
/// "Fechar" em cada idioma do jogo, na ordem das colunas de `WORDS`: a API não diz o idioma, só traduz. Sem o havaiano, que fica em inglês.
const CLOSE: [&str; 16] =
    ["Close", "닫기", "关闭", "Fechar", "閉じる", "Schließen", "Đóng", "Kapat", "Sluiten", "Закрыть", "Cerrar", "Fermer", "Chiudi", "關閉", "Zamknij", "ปิด"];
/// Inglês, coreano, chinês, português e os outros, na ordem de `CLOSE`. Os nomes dos monstros e "abateu" são os do próprio jogo.
const WORDS: [[&str; CLOSE.len()]; 24] = [
    ["SLAYED THE MORGARD", "모르가드 처치", "击杀莫尔加德", "ABATEU O MORGARD", "モルガード討伐", "MORGARD BESIEGT", "HẠ GỤC MORGARD", "MORGARD'I YENDİ", "MORGARD VERSLAGEN", "МОРГАРД УБИТ", "MORGARD ABATIDO", "MORGARD VAINCU", "MORGARD UCCISO", "擊殺莫加德", "MORGARD ZABITY", "สังหารมอร์การ์ด"],
    ["SLAYED THE SERPEN", "세르펜 처치", "击杀双角巨蛇", "ABATEU O SERPEN", "セルペン討伐", "SERPEN BESIEGT", "HẠ GỤC SERPEN", "SERPEN'İ YENDİ", "SERPEN VERSLAGEN", "СЕРПЕН УБИТ", "SERPEN ABATIDO", "SERPEN VAINCU", "SERPEN UCCISO", "擊殺蛇彭", "SERPEN ZABITY", "สังหารเซอร์เพน"],
    ["MORGARD POWER PLAY", "모르가드 파워 플레이", "莫尔加德增益", "POWER PLAY DO MORGARD", "モルガードバフ", "MORGARD POWER PLAY", "SỨC MẠNH MORGARD", "MORGARD POWER PLAY", "MORGARD POWER PLAY", "УСИЛЕНИЕ МОРГАРДА", "POWER PLAY DE MORGARD", "POWER PLAY DU MORGARD", "POWER PLAY DEL MORGARD", "莫加德增益", "POWER PLAY MORGARDA", "บัฟมอร์การ์ด"],
    ["POWERED BY", "제공", "赞助", "OFERECIMENTO", "提供", "PRÄSENTIERT VON", "TÀI TRỢ BỞI", "SPONSOR", "AANGEBODEN DOOR", "СПОНСОР", "PATROCINADO POR", "PRÉSENTÉ PAR", "OFFERTO DA", "贊助", "SPONSOR", "สนับสนุนโดย"],
    ["MORGARD", "모르가드", "莫尔加德", "MORGARD", "モルガード", "MORGARD", "MORGARD", "MORGARD", "MORGARD", "МОРГАРД", "MORGARD", "MORGARD", "MORGARD", "莫加德", "MORGARD", "มอร์การ์ด"],
    ["SERPEN", "세르펜", "双角巨蛇", "SERPEN", "セルペン", "SERPEN", "SERPEN", "SERPEN", "SERPEN", "СЕРПЕН", "SERPEN", "SERPEN", "SERPEN", "蛇彭", "SERPEN", "เซอร์เพน"],
    ["HAS SPAWNED", "등장", "已刷新", "NASCEU", "出現", "ERSCHIENEN", "XUẤT HIỆN", "DOĞDU", "VERSCHENEN", "ПОЯВИЛСЯ", "HA APARECIDO", "APPARU", "È APPARSO", "已重生", "POJAWIŁ SIĘ", "เกิดแล้ว"],
    ["SPAWNED", "등장", "刷新", "NASCEU", "出現", "DA", "RA RỒI", "DOĞDU", "ER IS", "ТУТ", "SALIÓ", "APPARU", "NATO", "重生", "JEST", "เกิด"],
    ["ALIVE", "생존", "存活", "VIVO", "生存", "LEBT", "SỐNG", "HAYATTA", "LEEFT", "ЖИВ", "VIVO", "EN VIE", "VIVO", "存活", "ŻYJE", "มีชีวิต"],
    ["ULT LV.5", "궁극기 LV.5", "大招 LV.5", "ULT NV.5", "ULT LV.5", "ULT LV.5", "ULT CẤP 5", "ULTİ SV.5", "ULT LV.5", "УЛЬТА УР.5", "ULTI NV.5", "ULTI NIV.5", "ULTI LIV.5", "大招 LV.5", "ULT POZ.5", "อัลติ LV.5"],
    ["ULT READY", "궁극기 준비", "大招就绪", "ULT PRONTA", "ULT 準備完了", "ULT BEREIT", "ULT SẴN SÀNG", "ULTİ HAZIR", "ULT KLAAR", "УЛЬТА ГОТОВА", "ULTI LISTA", "ULTI PRÊTE", "ULTI PRONTA", "大招就緒", "ULT GOTOWY", "อัลติพร้อม"],
    ["ULT", "궁극기", "大招", "ULT", "ULT", "ULT", "ULT", "ULTİ", "ULT", "УЛЬТА", "ULTI", "ULTI", "ULTI", "大招", "ULT", "อัลติ"],
    ["PATCH", "패치", "版本", "PATCH", "パッチ", "PATCH", "BẢN", "YAMA", "PATCH", "ПАТЧ", "PARCHE", "PATCH", "PATCH", "版本", "PATCH", "แพตช์"],
    ["MINIONS", "미니언", "小兵", "TROPAS", "ミニオン", "MINIONS", "LÍNH", "MİNYONLAR", "MINIONS", "МИНЬОНЫ", "MINIONS", "MINIONS", "MINION", "小兵", "MINIONY", "มินเนียน"],
    ["AD", "AD", "攻击", "AD", "AD", "AD", "AD", "AD", "AD", "AD", "AD", "AD", "AD", "物攻", "AD", "AD"],
    ["AP", "AP", "法强", "AP", "AP", "AP", "AP", "AP", "AP", "AP", "AP", "AP", "AP", "法強", "AP", "AP"],
    ["ARMOR", "방어력", "护甲", "ARMADURA", "防御", "RÜSTUNG", "GIÁP", "ZIRH", "PANTSER", "БРОНЯ", "ARMADURA", "ARMURE", "ARMATURA", "護甲", "PANCERZ", "เกราะ"],
    ["MR", "마저", "魔抗", "RM", "魔防", "MR", "KP", "BD", "MR", "МР", "RM", "RM", "RM", "魔抗", "MR", "MR"],
    ["HP", "체력", "生命", "VIDA", "HP", "HP", "MÁU", "CP", "HP", "ОЗ", "PV", "PV", "PS", "生命", "HP", "HP"],
    ["ATTACK SPEED", "공속", "攻速", "VEL. ATQ.", "攻撃速度", "ANGRIFFSTEMPO", "TỐC ĐÁNH", "SALDIRI HIZI", "AANVALSSNELHEID", "СК. АТАКИ", "VEL. ATAQUE", "VIT. ATTAQUE", "VEL. ATTACCO", "攻速", "SZYBK. ATAKU", "ความเร็วโจมตี"],
    ["MOVE SPEED", "이속", "移速", "VEL. MOV.", "移動速度", "LAUFTEMPO", "TỐC CHẠY", "HAREKET HIZI", "LOOPSNELHEID", "СК. БЕГА", "VEL. MOV.", "VIT. DÉPL.", "VEL. MOV.", "移速", "SZYBK. RUCHU", "ความเร็วเดิน"],
    ["AS", "공속", "攻速", "VA", "攻速", "AT", "TĐ", "SH", "AS", "СА", "VA", "VA", "VA", "攻速", "SA", "AS"],
    ["MS", "이속", "移速", "VM", "移速", "LT", "TC", "HH", "LS", "СБ", "VM", "VD", "VM", "移速", "SR", "MS"],
    ["LIFESTEAL", "흡혈", "吸血", "ROUBO DE VIDA", "吸血", "LEBENSRAUB", "HÚT MÁU", "CAN ÇALMA", "LEVENSROOF", "ВАМПИРИЗМ", "ROBO DE VIDA", "VOL DE VIE", "RUBAVITA", "吸血", "KRADZIEŻ ŻYCIA", "ดูดเลือด"],
];

/// Coluna em uso.
static CURRENT: AtomicUsize = AtomicUsize::new(0);

fn column(theme: &str, local: bool, player: usize) -> usize {
    let theme = if theme == "circuitao" { "cblol" } else { theme };
    if local { LEAGUES.iter().position(|l| *l == theme).map_or(0, |i| i + 1) } else { player }
}

/// `player` = coluna do idioma do jogador.
pub fn choose(theme: &str, local: bool, player: usize) {
    CURRENT.store(column(theme, local, player), Ordering::Relaxed);
}

/// Coluna do idioma do jogo.
pub fn player(ctx: &StableClient<'_>) -> usize {
    let key = "asset/base/text/ui?gamepad.hint.close";
    let close = ctx.i18n(&format!("#{key}")).filter(|t| !t.contains(key)).or_else(|| ctx.i18n(key));
    let found = close.as_deref().and_then(|c| CLOSE.iter().position(|w| *w == c));
    crate::log_line(&format!("idioma do jogo: {close:?} = coluna {found:?}"));
    found.unwrap_or(0)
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
pub const COLUMNS: usize = CLOSE.len();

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
        assert_eq!(["lck", "lpl", "cblol", "circuitao", "worlds", "msi", "lec", "lcs", "user_1"].map(|t| column(t, true, 5)), [1, 2, 3, 3, 0, 0, 0, 0, 0]);
        assert_eq!((column("lck", false, 5), column("worlds", false, 0)), (5, 0));
        assert!(LEAGUES.iter().all(|l| crate::theme::THEMES.iter().any(|t| t.id == *l)));
        assert!(wants_local("theme=lck\r\nlocal=1\r\n") && !wants_local("theme=lck\r\nlocal=0") && !wants_local(""));
    }

    #[test]
    fn every_language_fits_in_the_tightest_places() {
        use crate::theme::{face, fit_in};
        for column in 0..COLUMNS {
            for name in [None, Some("barlow_condensed"), Some("bebas_neue"), Some("barlow"), Some("encode_expanded")] {
                let face = name.and_then(face);
                let narrow = name.and_then(|_| crate::theme::face("barlow_condensed"));
                // Texto, letra, largura, tamanho e o menor aceito.
                for (text, face, width, max, least) in [
                    ("SLAYED THE MORGARD", face, 262.0, 20, 14),
                    ("SLAYED THE MORGARD", narrow, 196.0, 20, 12),
                    ("SLAYED THE SERPEN", face, 262.0, 20, 14),
                    ("SLAYED THE SERPEN", narrow, 196.0, 20, 12),
                    ("MORGARD POWER PLAY", narrow, 202.0, 12, 12),
                    ("POWERED BY", narrow, 202.0, 12, 12),
                    ("MORGARD", narrow, 88.0 * 1.16, 20, 12),
                    ("SERPEN", narrow, 88.0 * 1.16, 20, 12),
                    ("HAS SPAWNED", narrow, 88.0 * 1.16, 12, 10),
                    ("SPAWNED", narrow, 44.0 * 1.16, 10, 10),
                    ("ALIVE", narrow, 44.0 * 1.16, 10, 10),
                ] {
                    let text = word(column, text);
                    let (size, shown) = fit_in(face, text, width, max);
                    assert!(shown == text && size >= least, "{column} {name:?} {text} em {width}: {size} {shown}");
                }
            }
        }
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
