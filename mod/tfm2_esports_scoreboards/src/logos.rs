//! Cor de cada time, tirada do logo dele.
//!
//! O jogo não tem um campo de cor e a API não mostra os pixels do logo. Mas o save é um gzip com os PNGs dentro: um
//! bloco com quantos são e, para cada um, número do logo, tamanho e imagem. Só lemos, em segundo plano e antes da
//! partida. Qualquer surpresa no formato = sem cor, e os placares ficam em azul e vermelho.
//!
//! O jogador pode trocar a cor de um time no seletor: gravamos a lista de times e logos do save em `teams.tsv` e
//! `teams/`, e ele devolve as escolhas, pelo nome do time, em `team_colors.tsv`.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use mod_api_stable::{RecordKindV1, StableClient};

use crate::{data_dir, lock, log_line, theme, white};

pub type Rgb = [u8; 3];
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const CHECK: Duration = Duration::from_secs(3);

pub struct Logo {
    color: Option<Rgb>,
    pub png: Vec<u8>,
}

#[derive(Default)]
struct Loaded {
    /// Time do jogador no save carregado e o arquivo de onde os logos foram lidos.
    from: Option<(Option<String>, Option<PathBuf>)>,
    checked: Option<Instant>,
    colors: HashMap<usize, Rgb>,
    /// Tag de cada logo nas folhas brancas (white.rs).
    keys: HashMap<usize, String>,
}

static LOADED: Mutex<Option<Loaded>> = Mutex::new(None);

/// Chamar sempre, dentro e fora da partida: ler o save leva uns segundos.
pub fn watch(ctx: &StableClient<'_>) {
    let mut guard = lock(&LOADED);
    let loaded = guard.get_or_insert_with(Loaded::default);
    if loaded.checked.is_some_and(|t| t.elapsed() < CHECK) {
        return;
    }
    loaded.checked = Some(Instant::now());
    let team = ctx.player_team_id().and_then(|id| ctx.team_name(id));
    // Cada save tem a sua database: outro arquivo, outros logos.
    let path = source(team.as_deref());
    let from = (team, path);
    if loaded.from.as_ref() == Some(&from) {
        return;
    }
    let teams: Vec<(String, Option<usize>)> = ctx
        .team_ids()
        .into_iter()
        .filter_map(|id| {
            let logo = ctx.record_get_string(RecordKindV1::Team, id, "logo");
            Some((clean(&ctx.team_name(id)?), logo.as_deref().and_then(number_of)))
        })
        .collect();
    // O save ainda está abrindo.
    if from.0.is_some() && teams.is_empty() {
        return;
    }
    // O mesmo time em outro arquivo costuma ser só um save novo: as cores valem até ele ser lido.
    if loaded.from.as_ref().map(|f| &f.0) != Some(&from.0) {
        loaded.colors.clear();
        loaded.keys.clear();
    }
    loaded.from = Some(from.clone());
    std::thread::spawn(move || {
        let t0 = Instant::now();
        let Some(path) = &from.1 else { return log_line("logos: nenhum save ou database") };
        let logos = read(path);
        if let (Some(logos), false) = (&logos, teams.is_empty()) {
            if let Err(e) = export(&teams, logos) {
                log_line(&format!("logos: lista de times: {e}"));
            }
        }
        if let Some(logos) = &logos {
            match white::add(logos.values().map(|l| l.png.as_slice())) {
                Ok(0) => {}
                Ok(n) => log_line(&format!("logos brancos: {n} novos, valem ao reabrir o jogo")),
                Err(e) => log_line(&format!("logos brancos: {e}")),
            }
        }
        let keys = logos.iter().flatten().map(|(id, l)| (*id, white::key(&l.png))).collect();
        let colors: Option<HashMap<_, _>> = logos.map(|l| l.into_iter().filter_map(|(id, l)| Some((id, l.color?))).collect());
        log_line(&format!("logos: {:?} de {:?} em {} ms", colors.as_ref().map(HashMap::len), path.file_name(), t0.elapsed().as_millis()));
        if let (Some(colors), Some(loaded)) = (colors, lock(&LOADED).as_mut()) {
            // O jogador pode ter trocado de save durante a leitura.
            if loaded.from == Some(from) {
                (loaded.colors, loaded.keys) = (colors, keys);
            }
        }
    });
}

/// Tag da versão branca de um logo do save.
pub fn key_of(logo: &str) -> Option<String> {
    lock(&LOADED).as_ref()?.keys.get(&number_of(logo)?).cloned()
}

fn number_of(logo: &str) -> Option<usize> {
    logo.strip_prefix("custom:custom_team_logo/")?.parse().ok()
}

/// Nome que cabe numa coluna da tabela.
pub fn clean(name: &str) -> String {
    name.replace(['\t', '\r', '\n'], " ").trim().to_string()
}

/// Times e logos para o seletor. A tabela por último: ele só mostra o que está nela.
fn export(teams: &[(String, Option<usize>)], logos: &HashMap<usize, Logo>) -> std::io::Result<()> {
    let dir = data_dir().join("teams");
    std::fs::create_dir_all(&dir)?;
    let mut table = String::new();
    for (name, id) in teams {
        let logo = id.and_then(|id| Some((id, logos.get(&id)?)));
        let color = logo.and_then(|(_, l)| l.color).map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}")).unwrap_or_default();
        table += &format!("{name}\t{color}\t{}\n", logo.map(|(id, _)| id.to_string()).unwrap_or_default());
        if let Some((id, l)) = logo {
            std::fs::write(dir.join(format!("{id}.png")), &l.png)?;
        }
    }
    std::fs::write(data_dir().join("teams.tsv"), table)
}

/// As escolhas do jogador: nome e "#rrggbb" por linha.
pub fn chosen() -> String {
    std::fs::read_to_string(data_dir().join("team_colors.tsv")).unwrap_or_default()
}

fn chosen_color(table: &str, team: &str) -> Option<Rgb> {
    let team = clean(team);
    let color = table.lines().filter_map(|l| l.split_once('\t')).find(|(name, _)| *name == team)?.1.trim();
    (color.len() == 7 && color.starts_with('#') && color[1..].bytes().all(|b| b.is_ascii_hexdigit())).then(|| theme::rgb(color))
}

/// Cor de cada lado: a que o jogador escolheu para o time ou a do logo (campo `logo` do registro). None = azul e vermelho.
pub fn pair(chosen: &str, teams: &[Option<String>; 2], logos: &[Option<String>; 2], default: [Rgb; 2]) -> Option<[Rgb; 2]> {
    let guard = lock(&LOADED);
    let found = std::array::from_fn(|s| {
        let own = teams[s].as_deref().and_then(|t| chosen_color(chosen, t));
        own.or_else(|| guard.as_ref()?.colors.get(&number_of(logos[s].as_deref()?)?).copied())
    });
    choose(found, default)
}

/// Um logo que não foi lido fica com a cor do lado. Cores parecidas demais, e ninguém saberia quem é quem: um dos dois
/// times fica com a dele, e o outro com a do lado, na combinação mais fácil de distinguir.
fn choose(found: [Option<Rgb>; 2], default: [Rgb; 2]) -> Option<[Rgb; 2]> {
    if found == [None; 2] {
        return None;
    }
    let [a, b] = [found[0].unwrap_or(default[0]), found[1].unwrap_or(default[1])];
    if distance(a, b) >= ALIKE {
        return Some([a, b]);
    }
    let (left, right) = ([a, default[1]], [default[0], b]);
    Some(if distance(right[0], right[1]) > distance(left[0], left[1]) { right } else { left })
}

/// Abaixo disto as cores se confundem: vermelho e laranja dão 0,11; dourado e laranja, 0,21.
const ALIKE: f32 = 0.13;

/// Diferença entre duas cores como o olho vê (Oklab).
fn distance(a: Rgb, b: Rgb) -> f32 {
    let [a, b] = [a, b].map(oklab);
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f32>().sqrt()
}

fn oklab(c: Rgb) -> [f32; 3] {
    let [r, g, b] = c.map(|v| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    let l = (0.41222147 * r + 0.53633254 * g + 0.05144599 * b).cbrt();
    let m = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b).cbrt();
    let s = (0.08830246 * r + 0.28171884 * g + 0.6299787 * b).cbrt();
    [
        0.21045426 * l + 0.7936178 * m - 0.00407205 * s,
        1.9779985 * l - 2.4285922 * m + 0.4505937 * s,
        0.02590404 * l + 0.78277177 * m - 0.80867577 * s,
    ]
}

/// O save mais novo do time do jogador. Sem ele (jogo novo ainda não salvo, exibição), a database de onde tudo saiu.
fn source(team: Option<&str>) -> Option<PathBuf> {
    let (database, saves) = found()?;
    let ours = |p: &PathBuf| {
        let mut start = [0; 256];
        let name = team.unwrap_or_default().as_bytes();
        !name.is_empty() && File::open(p).and_then(|mut f| f.read_exact(&mut start)).is_ok() && find(&start, name).is_some()
    };
    let save = saves.into_iter().find(ours);
    save.or(Some(database)).filter(|p| p.exists())
}

/// A database do jogador e os saves, do mais novo para o mais velho.
fn found() -> Option<(PathBuf, Vec<PathBuf>)> {
    let dir = Path::new(&std::env::var_os("APPDATA")?).join("TeamSamoyed/TeamfightManager2/data");
    let mut saves: Vec<_> = std::fs::read_dir(&dir)
        .ok()?
        .filter_map(|f| Some(f.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "data"))
        .filter_map(|p| Some((p.metadata().ok()?.modified().ok()?, p)))
        .collect();
    saves.sort();
    Some((dir.join("custom_database.tfm2db"), saves.into_iter().rev().map(|(_, p)| p).collect()))
}

/// A database e os `n` saves mais novos.
pub fn files(n: usize) -> Vec<PathBuf> {
    let Some((database, saves)) = found() else { return Vec::new() };
    saves.into_iter().take(n).chain([database]).filter(|p| p.exists()).collect()
}

fn find(data: &[u8], what: &[u8]) -> Option<usize> {
    let mut from = 0;
    while let Some(i) = data[from..].iter().position(|b| *b == what[0]) {
        if data[from + i..].starts_with(what) {
            return Some(from + i);
        }
        from += i + 1;
    }
    None
}

fn number(r: &mut impl Read) -> Option<usize> {
    let mut b = [0; 8];
    r.read_exact(&mut b).ok()?;
    usize::try_from(u64::from_le_bytes(b)).ok()
}

pub fn read(path: &Path) -> Option<HashMap<usize, Logo>> {
    let mut file = File::open(path).ok()?;
    let size = usize::try_from(file.metadata().ok()?.len()).ok()?;
    // "TFM2", versão, hora e o tamanho da parte comprimida, que vai até o fim. Antes dela, o logo do jogador.
    let mut magic = [0; 13];
    file.read_exact(&mut magic).ok()?;
    let start = size.checked_sub(number(&mut file)?).filter(|s| magic.starts_with(b"TFM2") && (21..1 << 24).contains(s))?;
    let mut head = vec![0; start - 21];
    file.read_exact(&mut head).ok()?;
    let own = find(&head, PNG).map(|i| &head[i..]);
    file.seek(SeekFrom::Start(start as u64)).ok()?;
    logos(flate2::read::GzDecoder::new(BufReader::with_capacity(1 << 20, file)), own)
}

/// O primeiro bloco de imagens é o dos logos. `own` = o logo do cabeçalho, que tem que estar nele.
fn logos(mut body: impl Read, own: Option<&[u8]>) -> Option<HashMap<usize, Logo>> {
    let mut buf = Vec::new();
    let mut chunk = vec![0; 1 << 20];
    // Antes da imagem: quantas são, número e tamanho, 8 bytes cada.
    let first = loop {
        let n = body.read(&mut chunk).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&chunk[..n]);
        if let Some(i) = find(&buf, PNG) {
            break i.checked_sub(24)?;
        }
        buf.drain(..buf.len().saturating_sub(32));
    };
    let mut body = Cursor::new(buf.split_off(first)).chain(body);
    let count = number(&mut body).filter(|n| (1..=10_000).contains(n))?;
    let (mut found, mut own_found) = (HashMap::new(), own.is_none());
    for _ in 0..count {
        let id = number(&mut body)?;
        let mut png = vec![0; number(&mut body).filter(|n| *n < 1 << 26)?];
        body.read_exact(&mut png).ok()?;
        own_found |= own.is_some_and(|o| o.starts_with(&png));
        let color = decode(&png).and_then(|(_, px)| main_color(&px));
        found.insert(id, Logo { color, png });
    }
    own_found.then_some(found)
}

/// Largura e pixels em RGBA.
pub fn decode(data: &[u8]) -> Option<(usize, Vec<[u8; 4]>)> {
    let mut decoder = png::Decoder::new(Cursor::new(data));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let buf = &buf[..info.buffer_size()];
    let pixels = match info.color_type {
        png::ColorType::Rgba => Some(buf.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect()),
        png::ColorType::GrayscaleAlpha => Some(buf.chunks_exact(2).map(|p| [p[0], p[0], p[0], p[1]]).collect()),
        _ => None,
    };
    Some((info.width as usize, pixels?))
}

fn hsv(c: Rgb) -> (f32, f32, f32) {
    let [r, g, b] = c.map(|v| v as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, if max > 0.0 { d / max } else { 0.0 }, max)
}

#[cfg(test)]
fn hue(c: Rgb) -> f32 {
    hsv(c).0
}

const BINS: usize = 24;
/// Cor dos times de logo preto e branco (pedido do autor).
const WHITE: Rgb = [236, 238, 244];
/// Parte do logo que precisa ter cor de verdade: um detalhe já vale, como o vermelho da paiN.
const MIN_COLORED: f32 = 0.03;

/// A cor que mais aparece, sem contar branco, preto e cinza, clareada para o fundo escuro dos placares.
fn main_color(pixels: &[[u8; 4]]) -> Option<Rgb> {
    let mut bins = [[0f32; 4]; BINS];
    let (mut opaque, mut colored) = (0f32, 0f32);
    for &[r, g, b, a] in pixels {
        if a < 128 {
            continue;
        }
        opaque += 1.0;
        let (h, s, v) = hsv([r, g, b]);
        if s < 0.35 || v < 0.25 {
            continue;
        }
        colored += 1.0;
        let w = s * v;
        let bin = &mut bins[(h / 360.0 * BINS as f32) as usize % BINS];
        for (sum, v) in bin.iter_mut().zip([r as f32 * w, g as f32 * w, b as f32 * w, w]) {
            *sum += v;
        }
    }
    if opaque == 0.0 {
        return None;
    }
    if colored < opaque * MIN_COLORED || colored == 0.0 {
        return Some(WHITE);
    }
    // Com os vizinhos, para um degradê não se dividir.
    let around = |i: usize| [(i + BINS - 1) % BINS, i, (i + 1) % BINS];
    let best = (0..BINS).max_by(|&a, &b| {
        let weight = |i| around(i).iter().map(|&n| bins[n][3]).sum::<f32>() + bins[i][3];
        weight(a).total_cmp(&weight(b))
    })?;
    let sum = around(best).iter().fold([0f32; 4], |s, &n| std::array::from_fn(|i| s[i] + bins[n][i]));
    Some(brighten([sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3]]))
}

fn brighten(c: [f32; 3]) -> Rgb {
    let max = c.iter().copied().fold(1.0, f32::max);
    let c = c.map(|v| v * (235.0 / max).max(1.0));
    // Azul e roxo puros continuam escuros: um pouco de branco.
    let light = |c: [f32; 3]| 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
    let k = ((105.0 - light(c)) / (255.0 - light(c))).max(0.0);
    c.map(|v| (v + (255.0 - v) * k).round() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const SIDES: [Rgb; 2] = [[63, 107, 255], [240, 64, 79]];

    #[test]
    fn picks_the_main_color() {
        let logo = |colored: usize, c: Rgb| {
            let mut px = vec![[255, 255, 255, 255]; 100 - colored];
            px.extend(vec![[c[0], c[1], c[2], 255]; colored]);
            px.extend(vec![[0, 255, 0, 0]; 500]);
            px
        };
        let c = main_color(&logo(20, [120, 10, 10])).unwrap();
        assert!(c[0] > 200 && hue(c) < 5.0, "{c:?}");
        assert_eq!(main_color(&logo(1, [255, 0, 0])), Some(WHITE));
        assert_eq!(main_color(&logo(40, [90, 90, 95])), Some(WHITE));
        assert_eq!(main_color(&[]), None);
    }

    #[test]
    fn each_side_keeps_its_color_when_they_differ() {
        let (red, blue, pale_gold) = ([235, 20, 40], [40, 90, 235], [235, 207, 148]);
        assert_eq!(choose([None, None], SIDES), None);
        assert_eq!(choose([Some(pale_gold), None], SIDES), Some([pale_gold, SIDES[1]]));
        for pair in [[WHITE, red], [pale_gold, red], [pale_gold, [243, 115, 33]], [[238, 42, 80], [243, 115, 33]]] {
            assert_eq!(choose(pair.map(Some), SIDES), Some(pair));
        }
        // Parecidas: um dos times fica com a dele.
        assert_eq!(choose([Some(red), Some([254, 42, 39])], SIDES), Some([SIDES[0], [254, 42, 39]]));
        assert_eq!(choose([Some(blue), Some([64, 110, 255])], SIDES), Some([blue, SIDES[1]]));
        for pair in [[WHITE, WHITE], [WHITE, pale_gold], [pale_gold, [255, 212, 0]]] {
            let [a, b] = choose(pair.map(Some), SIDES).unwrap();
            assert!((a == pair[0]) != (b == pair[1]) && distance(a, b) >= ALIKE);
        }
        // O sem cor ficaria azul contra outro azul.
        assert_eq!(choose([None, Some(blue)], SIDES), Some(SIDES));
    }

    #[test]
    fn the_player_can_choose_a_color() {
        let table = "T1\t#e2012d\r\npaiN Gaming\t#ff0000\nRuim\t#12345\nPior\t#ff00é0\n";
        assert_eq!(chosen_color(table, " paiN Gaming"), Some([255, 0, 0]));
        assert_eq!(chosen_color(table, "T1"), Some([226, 1, 45]));
        assert_eq!((chosen_color(table, "T1 Academy"), chosen_color(table, "Ruim"), chosen_color(table, "Pior")), (None, None, None));
        let teams = [Some("paiN Gaming".to_string()), Some("Outro".to_string())];
        assert_eq!(pair("paiN Gaming\t#ffd000", &teams, &[None, None], SIDES), Some([[255, 208, 0], SIDES[1]]));
    }

    fn png(c: Rgb) -> Vec<u8> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, 2, 2);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&c.repeat(4)).unwrap();
        out
    }

    #[test]
    fn reads_the_first_block_of_images() {
        let mut save = vec![7; 3 << 20];
        let (a, b) = (png([200, 20, 20]), png([20, 200, 20]));
        for n in [2, 84, a.len()] {
            save.extend((n as u64).to_le_bytes());
        }
        save.extend(&a);
        for n in [5, b.len()] {
            save.extend((n as u64).to_le_bytes());
        }
        save.extend(&b);
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(&save).unwrap();
        let gz = gz.finish().unwrap();
        let read = |own: Option<&[u8]>| logos(flate2::read::GzDecoder::new(&gz[..]), own);
        let found = read(Some(&b)).unwrap();
        let hue = |id: usize| hue(found[&id].color.unwrap());
        assert!(found.len() == 2 && hue(84) < 5.0 && (hue(5) - 120.0).abs() < 5.0 && found[&5].png == b);
        // O logo do cabeçalho não está no bloco: não são os logos.
        assert!(read(Some(&png([1, 2, 3]))).is_none());
        assert!(logos(&save[..100], None).is_none());
    }

    /// Para conferir a olho: SAVE=<arquivo> cargo test --release real_save -- --ignored --nocapture
    #[test]
    #[ignore]
    fn real_save() {
        let t0 = Instant::now();
        let colors = read(Path::new(&std::env::var("SAVE").unwrap())).unwrap();
        eprintln!("{} cores em {} ms", colors.len(), t0.elapsed().as_millis());
        for (id, [r, g, b]) in colors.into_iter().filter_map(|(id, l)| Some((id, l.color?))) {
            println!("COR {id} {r} {g} {b}");
        }
    }
}
