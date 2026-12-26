//! Patch de balanceamento do save ("PATCH 26.3"), que não é a versão do jogo.
//!
//! O patch atual fica no banco do save, fora da API. Mas cada partida gravada leva o patch em que foi jogada
//! ("2026.3.0"), e a ranqueada tem partidas todo dia: vale o maior entre as últimas.

use mod_api_stable::{RecordKindV1, StableClient};

use crate::log_line;

/// Fora de um save, ou antes da primeira partida dele.
pub const NONE: &str = "PATCH 1.0";

/// "2026.3.0" = [2026, 3, 0].
fn parse(version: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = version.trim().split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

/// Como nas transmissões: ano com dois dígitos e o número do patch. O último número só aparece quando não é zero.
fn label(version: Option<[u32; 3]>) -> String {
    match version {
        None => NONE.into(),
        Some([year, major, 0]) => format!("PATCH {}.{major}", year % 100),
        Some([year, major, minor]) => format!("PATCH {}.{major}.{minor}", year % 100),
    }
}

pub fn read(ctx: &StableClient<'_>) -> String {
    let found = [RecordKindV1::MatchReplay, RecordKindV1::SoloRankMatch].map(|kind| {
        let mut ids = ctx.record_ids(kind);
        ids.sort_unstable();
        // As mais novas podem ainda não ter sido jogadas.
        ids.iter().rev().take(20).find_map(|id| parse(&ctx.record_get_string(kind, *id, "version")?))
    });
    let text = label(found.into_iter().flatten().max());
    log_line(&format!("patch: {found:?} = {text}"));
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_like_the_broadcasts() {
        assert_eq!(label(parse("2026.3.0")), "PATCH 26.3");
        assert_eq!(label(parse("2027.12.1")), "PATCH 27.12.1");
        assert_eq!(label(parse("")), NONE);
        assert_eq!(label(parse("2026.x.0")), NONE);
        assert!(parse("2026.10.0") > parse("2026.9.0") && parse("2027.1.0") > parse("2026.10.0"));
    }
}
