//! Logos dos times todos brancos (pedido do autor), em qualquer database.
//!
//! O jogo só sabe tingir uma imagem, o que não a deixa branca, e só carrega imagens novas ao abrir. Por isso fazemos a versão branca de
//! cada logo que está nos arquivos do jogador, numa folha em `user_logos_<n>`, na pasta do mod. A tag é tirada do conteúdo da imagem, e não
//! do time: serve para qualquer save, e um logo trocado nunca aparece com a versão branca do antigo. Quem faz: o seletor, ao ligar a opção
//! (`tfm2_white_logos`), e o jogo, ao abrir um save com logos novos, que ficam nas cores deles até o jogo ser reaberto.
//! Os logos do jogo original já vêm prontos, em `team_logos_white`.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use crate::{lock, log_line, logos, MOD_ID};

type Pixel = [u8; 4];
/// Lado de cada logo na folha: o dobro do da tela.
const SIZE: usize = 64;
const COLUMNS: usize = 32;
const PREFIX: &str = "user_logos_";
/// Quantas folhas guardar. Só há uma nova quando aparecem logos que nenhuma tem.
const KEEP: usize = 8;
const BUILT_IN: &str = include_str!("../aseprite_resources/ui/team_logos_white#data.sprite_sheet");

/// Folha de cada logo, como estavam ao abrir o jogo: as que vierem depois ele não conhece. Lido no `init`.
pub static SHEETS: LazyLock<HashMap<String, String>> = LazyLock::new(|| ui_dir().map(|d| sheets(&d)).unwrap_or_default());

/// `white=1` do config.ini.
pub fn wanted(config: &str) -> bool {
    config.lines().filter_map(|l| l.trim_start_matches('\u{feff}').split_once('=')).any(|(k, v)| k.trim() == "white" && v.trim() == "1")
}

/// Propriedades da versão branca de um logo (campo `logo` do time). None = não há: fica o colorido.
pub fn image(logo: &str) -> Option<String> {
    let (file, tag, linear) = match logos::key_of(logo) {
        Some(key) => (SHEETS.get(&key)?.clone(), key, true),
        // Do jogo original.
        None => {
            let tag = logo.rsplit('/').next()?;
            BUILT_IN.contains(&format!("\"{tag}\"")).then(|| ("team_logos_white".into(), tag.to_string(), false))?
        }
    };
    Some(format!(r#"sample_linear: {linear}; source: "asset/{MOD_ID}/aseprite_resources/ui/{file}"; rect_tag: "{tag}";"#))
}

/// Tag de um logo, pelo conteúdo.
pub fn key(png: &[u8]) -> String {
    let mut crc = flate2::Crc::new();
    crc.update(png);
    format!("{:08x}{:x}", crc.sum(), png.len())
}

#[cfg(windows)]
fn module() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleExW(flags: u32, address: *const u8, out: *mut isize) -> i32;
        fn GetModuleFileNameW(module: isize, out: *mut u16, size: u32) -> u32;
    }
    let (mut handle, mut name) = (0, [0u16; 1024]);
    // 6 = pelo endereço de algo dentro da DLL, sem prendê-la.
    let size = unsafe {
        if GetModuleHandleExW(6, MOD_ID.as_ptr(), &mut handle) == 0 {
            return None;
        }
        GetModuleFileNameW(handle, name.as_mut_ptr(), name.len() as u32) as usize
    };
    (size < name.len()).then(|| std::ffi::OsString::from_wide(&name[..size]).into())
}

#[cfg(not(windows))]
fn module() -> Option<PathBuf> {
    None
}

/// Pasta das imagens do mod: a da nossa DLL, seja a do Workshop ou a de `mods`.
fn ui_dir() -> Option<PathBuf> {
    let ui = module()?.parent()?.join("aseprite_resources").join("ui");
    ui.join("icons#sheet.png").exists().then_some(ui)
}

fn sheets(ui: &Path) -> HashMap<String, String> {
    let mut all = HashMap::new();
    for (_, name) in ours(ui) {
        let Ok(index) = std::fs::read_to_string(ui.join(format!("{name}#data.sprite_sheet"))) else { continue };
        // {"images": {"<tag>": {"x": ...
        all.extend(index.split('"').filter(|t| is_key(t)).map(|t| (t.to_string(), name.clone())));
    }
    all
}

fn is_key(tag: &str) -> bool {
    tag.len() > 8 && tag.bytes().all(|b| b.is_ascii_hexdigit())
}

/// As folhas completas, da mais velha para a mais nova.
fn ours(ui: &Path) -> Vec<(std::time::SystemTime, String)> {
    let mut all: Vec<_> = std::fs::read_dir(ui)
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let f = f.ok()?;
            let name = f.file_name().to_str()?.strip_suffix("#sheet.png").filter(|n| n.starts_with(PREFIX))?.to_string();
            ui.join(format!("{name}#data.sprite_sheet")).exists().then_some((f.metadata().ok()?.modified().ok()?, name))
        })
        .collect();
    all.sort();
    all
}

/// Uma folha por vez: o jogo e o seletor chamam de threads diferentes.
static WRITING: Mutex<()> = Mutex::new(());

/// Faz a folha dos logos que ainda não estão em nenhuma. Devolve quantos eram.
pub fn add<'a>(pngs: impl Iterator<Item = &'a [u8]>) -> std::io::Result<usize> {
    let ui = ui_dir().ok_or_else(|| std::io::Error::other("pasta do mod nao encontrada"))?;
    add_to(&ui, pngs)
}

fn add_to<'a>(ui: &Path, pngs: impl Iterator<Item = &'a [u8]>) -> std::io::Result<usize> {
    let _one = lock(&WRITING);
    let have = sheets(ui);
    let new: BTreeMap<String, &[u8]> = pngs.map(|p| (key(p), p)).filter(|(k, _)| !have.contains_key(k)).collect();
    // Um logo que não dá para ler fica de fora, sem derrubar os outros.
    let cells: Vec<_> = new.into_iter().filter_map(|(k, png)| Some((k, logos::decode(png).and_then(|(w, px)| whiten(&px, w, SIZE))?))).collect();
    if cells.is_empty() {
        return Ok(0);
    }
    let (w, h) = (COLUMNS * SIZE, cells.len().div_ceil(COLUMNS) * SIZE);
    let mut image = vec![0; w * h];
    let mut index = Vec::new();
    for (i, (key, cell)) in cells.iter().enumerate() {
        let (x, y) = (i % COLUMNS * SIZE, i / COLUMNS * SIZE);
        paste(&mut image, w, (x, y), cell, SIZE);
        let part = |v: usize, all: usize| v as f64 / all as f64;
        index.push(format!(r#""{key}": {{"x": {}, "y": {}, "w": {}, "h": {}}}"#, part(x, w), part(y, h), part(SIZE, w), part(SIZE, h)));
    }
    let name = format!("{PREFIX}{}", cells[0].0);
    std::fs::write(ui.join(format!("{name}#sheet.png")), encode(&image, w)?)?;
    // O índice por último: sem ele, a folha não conta.
    std::fs::write(ui.join(format!("{name}#data.sprite_sheet")), format!("{{\"images\": {{{}}}}}", index.join(", ")))?;
    let all = ours(ui);
    for (_, old) in &all[..all.len().saturating_sub(KEEP)] {
        for end in ["#data.sprite_sheet", "#sheet.png"] {
            std::fs::remove_file(ui.join(format!("{old}{end}")))?;
        }
    }
    Ok(cells.len())
}

fn paste(image: &mut [u8], w: usize, (x, y): (usize, usize), cell: &[u8], size: usize) {
    for (row, line) in cell.chunks_exact(size).enumerate() {
        let at = (y + row) * w + x;
        image[at..at + size].copy_from_slice(line);
    }
}

/// PNG branco a partir da transparência.
fn encode(alpha: &[u8], w: usize) -> std::io::Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, w as u32, (alpha.len() / w) as u32);
    e.set_color(png::ColorType::Rgba);
    let data: Vec<u8> = alpha.iter().flat_map(|a| [255, 255, 255, *a]).collect();
    e.write_header().and_then(|mut w| w.write_image_data(&data)).map_err(std::io::Error::other)?;
    Ok(out)
}

/// Reduz para caber num quadrado de `n` pixels, no meio, pela média da área. Cores já multiplicadas pela transparência.
fn fit(px: &[Pixel], w: usize, n: usize) -> Vec<[f32; 4]> {
    let h = px.len() / w;
    let k = w.max(h) as f32 / n as f32;
    let (left, top) = ((n as f32 - w as f32 / k) / 2.0, (n as f32 - h as f32 / k) / 2.0);
    let range = |i: usize, from: f32, max: usize| {
        let (a, b) = ((i as f32 - from) * k, (i as f32 + 1.0 - from) * k);
        // Ampliando, cada pixel vale por mais de um.
        let middle = ((a + b) / 2.0).floor();
        let (a, b) = if k < 1.0 { (middle, middle + 1.0) } else { (a.round(), b.round()) };
        let limit = |v: f32| (v.max(0.0) as usize).min(max);
        limit(a)..limit(b)
    };
    let mut out = Vec::with_capacity(n * n);
    for y in 0..n {
        for x in 0..n {
            let (mut sum, mut count) = ([0f32; 4], 0f32);
            for sy in range(y, top, h) {
                for p in px.get(sy * w..sy * w + w).map(|l| &l[range(x, left, w)]).unwrap_or_default() {
                    let a = p[3] as f32 / 255.0;
                    sum = [sum[0] + p[0] as f32 * a, sum[1] + p[1] as f32 * a, sum[2] + p[2] as f32 * a, sum[3] + a];
                    count += 1.0;
                }
            }
            out.push(sum.map(|v| v / count.max(1.0)));
        }
    }
    out
}

/// Transparência da versão branca, em `size` x `size`. Num logo com fundo cheio (escudo, círculo, quadrado), o fundo some e fica o desenho:
/// sem isso, seria uma mancha branca. O fundo é a cor que mais aparece na borda da figura.
fn whiten(px: &[Pixel], w: usize, size: usize) -> Option<Vec<u8>> {
    if w == 0 || px.is_empty() {
        return None;
    }
    let n = size * 2;
    let small = fit(px, w, n);
    let solid = |x: isize, y: isize| x >= 0 && y >= 0 && x < n as isize && y < n as isize && small[y as usize * n + x as usize][3] > 0.5;
    let inside = |x: isize, y: isize, d: isize| solid(x - d, y) && solid(x + d, y) && solid(x, y - d) && solid(x, y + d);
    let color = |i: usize| -> [f32; 3] { std::array::from_fn(|c| small[i][c] / small[i][3].max(0.001)) };
    let (mut area, mut rim, mut edge) = (0f32, 0f32, 0f32);
    let mut bins: BTreeMap<[u8; 3], [f32; 4]> = BTreeMap::new();
    for i in 0..n * n {
        let (x, y) = ((i % n) as isize, (i / n) as isize);
        if !solid(x, y) {
            continue;
        }
        area += 1.0;
        rim += f32::from(!inside(x, y, 1));
        if !(inside(x, y, 2) && inside(x, y, 4)) {
            let c = color(i);
            let bin = bins.entry(c.map(|v| (v / 52.0) as u8)).or_default();
            *bin = [bin[0] + c[0], bin[1] + c[1], bin[2] + c[2], bin[3] + 1.0];
            edge += 1.0;
        }
    }
    // Vazio: melhor o original que nada.
    let back = bins.values().max_by(|a, b| a[3].total_cmp(&b[3]))?;
    let far = |i: usize| {
        let c = color(i);
        let d = (0..3).map(|k| (c[k] - back[k] / back[3]).powi(2)).sum::<f32>().sqrt();
        let t = ((d - 50.0) / 70.0).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let kept = (0..n * n).filter(|i| small[*i][3] > 0.5).map(far).sum::<f32>() / area;
    // Quanto mais compacta a figura, mais certo que é um fundo: um quadrado dá 16, um círculo, 10.
    let shape = rim * rim / area;
    // Desenho com partes escuras (contorno, rosto do mascote): elas somem, senão tudo se juntaria. Todo escuro, fica inteiro.
    let light = |i: usize| {
        let t = ((color(i).into_iter().fold(0.0, f32::max) - 60.0) / 60.0).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let bright = (0..n * n).filter(|i| small[*i][3] > 0.5).map(light).sum::<f32>() / area;
    let inked = (0.2..0.96).contains(&bright);
    // Um fundo continua para dentro da figura; um contorno acaba logo.
    let (mut ring, mut same) = (0f32, 0f32);
    for i in 0..n * n {
        let (x, y) = ((i % n) as isize, (i / n) as isize);
        if inside(x, y, 6) && !inside(x, y, 11) {
            ring += 1.0;
            same += 1.0 - far(i);
        }
    }
    // Só um contorno, e há partes escuras: quem some são elas (RED Canids, INTZ).
    let border = inked && (same < ring * 0.4 || kept > 0.75 && bright < 0.85);
    let plate = !border && (shape < 17.0 && kept > 0.05 || shape < 30.0 && kept > 0.15);
    // Só o contorno é de outra cor.
    let outlined = kept > 0.55 && back[3] > edge * 0.4;
    // Ainda uma mancha, mas com dois tons bem diferentes: fica o mais claro.
    let tone = |i: usize| { let c = color(i); 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2] };
    let cut = (shape < 60.0).then(|| split((0..n * n).filter(|i| small[*i][3] > 0.5).map(tone))).flatten();
    let alpha = |i: usize| {
        small[i][3] * match cut {
            _ if plate => far(i),
            _ if inked => light(i),
            _ if outlined => far(i),
            Some(cut) => ((tone(i) - cut) / 40.0 + 0.5).clamp(0.0, 1.0),
            None => 1.0,
        }
    };
    Some((0..size * size).map(|i| {
        let at = i / size * 2 * n + i % size * 2;
        ((alpha(at) + alpha(at + 1) + alpha(at + n) + alpha(at + n + 1)) / 4.0 * 255.0).round() as u8
    }).collect())
}

/// Brilho que melhor separa os pixels em dois grupos (Otsu). None = um dos grupos é só um detalhe, ou os tons são parecidos.
fn split(tones: impl Iterator<Item = f32>) -> Option<f32> {
    let mut bins = [0f32; 256];
    tones.for_each(|t| bins[t as usize & 255] += 1.0);
    let sum = |from: usize, to: usize| bins[from..to].iter().enumerate().fold((0f32, 0f32), |(n, s), (i, v)| (n + v, s + v * (from + i) as f32));
    let groups = |cut: usize| {
        let ((dark, a), (light, b)) = (sum(0, cut), sum(cut, 256));
        (dark, light, b / light.max(1.0) - a / dark.max(1.0))
    };
    let best = (1..256).map(|c| (c, groups(c))).max_by(|a, b| {
        let spread = |(n, m, d): (f32, f32, f32)| n * m * d * d;
        spread(a.1).total_cmp(&spread(b.1))
    })?;
    let (dark, light, gap) = best.1;
    (gap > 60.0 && dark.min(light) > 0.12 * (dark + light)).then_some(best.0 as f32)
}

/// Para o seletor: faz as folhas dos logos da database e dos saves mais novos. Devolve quantos logos fez, ou -1 se não deu para gravar.
#[no_mangle]
pub extern "C" fn tfm2_white_logos() -> i32 {
    // Um pânico não pode atravessar para o seletor.
    std::panic::catch_unwind(|| {
        let read: Vec<_> = std::thread::scope(|s| {
            let jobs: Vec<_> = logos::files(4).into_iter().map(|p| s.spawn(move || logos::read(&p))).collect();
            jobs.into_iter().filter_map(|j| j.join().ok().flatten()).collect()
        });
        match add(read.iter().flat_map(|l| l.values()).map(|l| l.png.as_slice())) {
            Ok(n) => {
                log_line(&format!("logos brancos: {} arquivos lidos, {n} logos novos (seletor)", read.len()));
                n as i32
            }
            Err(e) => {
                log_line(&format!("logos brancos: {e}"));
                -1
            }
        }
    })
    .unwrap_or(-1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Pixel = [220, 20, 40, 255];
    const INK: Pixel = [255, 255, 255, 255];
    const NONE: Pixel = [0; 4];

    fn draw(w: usize, h: usize, f: impl Fn(f32, f32) -> Pixel) -> Vec<Pixel> {
        (0..w * h).map(|i| f((i % w) as f32 / w as f32, (i / w) as f32 / h as f32)).collect()
    }

    fn at(cell: &[u8], x: f32, y: f32) -> u8 {
        cell[(y * SIZE as f32) as usize * SIZE + (x * SIZE as f32) as usize]
    }

    #[test]
    fn a_plate_becomes_transparent_and_the_drawing_stays() {
        // Quadrado vermelho com uma barra branca no meio, em vários tamanhos.
        for w in [32, 220, 1500] {
            let px = draw(w, w, |x, y| if (0.3..0.7).contains(&x) && (0.4..0.6).contains(&y) { INK } else { RED });
            let cell = whiten(&px, w, SIZE).unwrap();
            assert_eq!((at(&cell, 0.5, 0.5), at(&cell, 0.1, 0.1)), (255, 0), "{w}");
        }
    }

    #[test]
    fn a_drawing_without_a_plate_is_all_white() {
        let px = draw(200, 200, |x, _| if (0.45..0.55).contains(&x) { RED } else { NONE });
        let cell = whiten(&px, 200, SIZE).unwrap();
        assert_eq!((at(&cell, 0.5, 0.5), at(&cell, 0.1, 0.5)), (255, 0));
        // De uma cor só, o fundo é o próprio logo.
        let cell = whiten(&[RED; 100], 10, SIZE).unwrap();
        assert!(cell.iter().all(|a| *a == 255));
    }

    #[test]
    fn dark_parts_do_not_merge_with_the_drawing() {
        // Um mascote: figura vermelha recortada, de rosto preto com um olho branco.
        let black = [10, 10, 12, 255];
        let px = draw(300, 300, |x, y| match () {
            _ if (y * 10.0) as i32 % 2 == 0 && !(0.3..0.7).contains(&x) => NONE,
            _ if (0.48..0.56).contains(&x) && (0.48..0.56).contains(&y) => INK,
            _ if (0.4..0.6).contains(&x) && (0.4..0.6).contains(&y) => black,
            _ => RED,
        });
        let cell = whiten(&px, 300, SIZE).unwrap();
        assert_eq!((at(&cell, 0.35, 0.5), at(&cell, 0.43, 0.43), at(&cell, 0.52, 0.52)), (255, 0, 255));
        // Um logo todo preto não some.
        assert!(whiten(&[black; 100], 10, SIZE).unwrap().iter().all(|a| *a == 255));
    }

    #[test]
    fn a_white_outline_is_not_a_plate() {
        // Como a RED Canids: contorno branco, miolo preto e letras brancas.
        let px = draw(400, 400, |x, y| {
            let edge = x.min(y).min(1.0 - x).min(1.0 - y);
            if edge < 0.035 || (0.35..0.65).contains(&x) && (0.35..0.65).contains(&y) { INK } else { [0, 0, 0, 255] }
        });
        let cell = whiten(&px, 400, SIZE).unwrap();
        assert_eq!((at(&cell, 0.01, 0.5), at(&cell, 0.2, 0.2), at(&cell, 0.5, 0.5)), (255, 0, 255));
    }

    #[test]
    fn odd_images_do_not_break() {
        assert!(whiten(&[], 0, SIZE).is_none() && whiten(&[NONE; 16], 4, SIZE).is_none());
        // Largos ou altos, grandes ou pequenos: ficam no meio, sem esticar.
        for (w, h) in [(100, 3), (3000, 90), (1501, 200), (9, 2)] {
            let wide = whiten(&vec![RED; w * h], w, SIZE).unwrap();
            let tall = whiten(&vec![RED; w * h], h, SIZE).unwrap();
            assert_eq!([at(&wide, 0.5, 0.5), at(&wide, 0.5, 0.2), at(&tall, 0.5, 0.5), at(&tall, 0.2, 0.5)], [255, 0, 255, 0], "{w}x{h}");
        }
        assert!(whiten(&[RED], 1, SIZE).unwrap().iter().all(|a| *a == 255));
    }

    #[test]
    fn sheets_grow_only_with_new_logos() {
        let ui = std::env::temp_dir().join(format!("tfm2_white_{}", std::process::id()));
        std::fs::create_dir_all(&ui).unwrap();
        let logo = |n: u8| encode(&[n; 64], 8).unwrap();
        let (a, b) = (logo(255), logo(200));
        let add = |pngs: &[&[u8]]| add_to(&ui, pngs.iter().copied()).unwrap();
        // O estragado não derruba os outros.
        assert_eq!((add(&[&a, &a, b"nada"]), add(&[&a]), add(&[&a, &b])), (1, 0, 1));
        let all = sheets(&ui);
        assert!(all.len() == 2 && all[&key(&a)] != all[&key(&b)]);
        let folha = std::fs::read(ui.join(format!("{}#sheet.png", all[&key(&a)]))).unwrap();
        assert_eq!(logos::decode(&folha).unwrap().0, COLUMNS * SIZE);
        for n in 1..=KEEP as u8 {
            assert_eq!(add(&[&logo(n + 210)]), 1);
        }
        assert_eq!(ours(&ui).len(), KEEP);
        std::fs::remove_dir_all(&ui).unwrap();
    }

    #[test]
    fn built_in_logos_have_a_white_version() {
        assert!(image("0_0").unwrap().contains("team_logos_white") && image("nada").is_none() && image("custom:custom_team_logo/9").is_none());
        assert!(wanted("theme=lck\r\nwhite=1\r\n") && !wanted("white=0") && !wanted(""));
    }

    /// Refaz ui/team_logos_white com os logos do jogo: BUNDLE=<bundle.game_data> cargo test --release make_team_logos -- --ignored
    #[test]
    #[ignore]
    fn make_team_logos() {
        let bundle = std::fs::read(std::env::var("BUNDLE").unwrap()).unwrap();
        let entry = |name: &str| {
            let name = [&(name.len() as u32).to_le_bytes()[..], name.as_bytes()].concat();
            let i = bundle.windows(name.len()).position(|w| w == name).unwrap() + name.len();
            let size = u32::from_le_bytes(bundle[i..i + 4].try_into().unwrap()) as usize;
            &bundle[i + 4..i + 4 + size]
        };
        let index = std::str::from_utf8(entry("asset/base/aseprite_resources/team_logo#data")).unwrap();
        let (w, px) = logos::decode(entry("asset/base/aseprite_resources/team_logo#sheet")).unwrap();
        let mut out = vec![0; px.len()];
        let mut count = 0;
        for part in index.split("{\"x\":").skip(1) {
            let n: Vec<f64> = part.split([',', ':', '}']).filter_map(|v| v.parse().ok()).take(4).collect();
            let h = px.len() / w;
            let [x, y, cw, ch] = [n[0] * w as f64, n[1] * h as f64, n[2] * w as f64, n[3] * h as f64].map(|v| v.round() as usize);
            assert_eq!((cw, ch), (32, 32));
            let cell: Vec<Pixel> = (0..32 * 32).map(|i| px[(y + i / 32) * w + x + i % 32]).collect();
            if let Some(cell) = whiten(&cell, 32, 32) {
                paste(&mut out, w, (x, y), &cell, 32);
                count += 1;
            }
        }
        let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("aseprite_resources/ui");
        std::fs::write(ui.join("team_logos_white#sheet.png"), encode(&out, w).unwrap()).unwrap();
        std::fs::write(ui.join("team_logos_white#data.sprite_sheet"), index).unwrap();
        eprintln!("{count} logos");
    }

    /// Para conferir a olho: SAVE=<arquivo> UI=<pasta> cargo test --release white_save -- --ignored --nocapture
    #[test]
    #[ignore]
    fn white_save() {
        let t0 = std::time::Instant::now();
        let read = logos::read(Path::new(&std::env::var("SAVE").unwrap())).unwrap();
        let t1 = t0.elapsed();
        let mut ids: Vec<_> = read.iter().collect();
        ids.sort_by_key(|l| l.0);
        let n = add_to(Path::new(&std::env::var("UI").unwrap()), ids.iter().map(|l| l.1.png.as_slice())).unwrap();
        eprintln!("{} logos, {n} novos, leitura {} ms, brancos {} ms", ids.len(), t1.as_millis(), (t0.elapsed() - t1).as_millis());
    }
}
