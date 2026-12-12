//! 37poster - уся формула однією картинкою з масштабом, як карта.
//!
//! Пише теку з index.html, formula.js (сітка символів) і overview.png (по пікселю на символ).
//! Здалеку сторінка показує огляд, зблизька сама малює текст лише видимої частини -
//! тож навіть мільйони символів важать кілька мегабайт.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const USAGE: &str = "37poster ФАЙЛ.37 [ТЕКА]   (за замовчуванням ФАЙЛ.37-poster/)";

/// Клітинка символу у «світових» пікселях.
const CW: f64 = 7.0;
const CH: f64 = 13.0;

const BG: [u8; 3] = [11, 10, 20];
const C37: [u8; 3] = [255, 150, 40];
const C73: [u8; 3] = [60, 200, 255];
const CREF: [u8; 3] = [190, 120, 255];
const CFUNC: [u8; 3] = [120, 220, 120];
const COP: [u8; 3] = [225, 225, 235];
const CDIM: [u8; 3] = [105, 105, 130];
const CDEF: [u8; 3] = [240, 220, 90];

const FONTS: [&str; 4] = [
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
    "/usr/local/share/fonts/dejavu/DejaVuSansMono.ttf",
];

fn main() {
    if let Err(e) = run() {
        eprintln!("37poster: {e}");
        std::process::exit(1);
    }
}

/// Ті самі правила фарбування, що й у сторінці (JS `classify`).
fn colorize(t: &[char]) -> Vec<[u8; 3]> {
    let mut c = vec![COP; t.len()];
    let mut i = 0;
    while i < t.len() {
        let next = t.get(i + 1).copied();
        let (len, col) = match (t[i], next) {
            ('#', _) => {
                let mut j = i + 1;
                while j < t.len() && matches!(t[j], '3' | '7' | '\'') {
                    j += 1;
                }
                (j - i, CREF)
            }
            ('3', Some('7')) => (2, C37),
            ('7', Some('3')) => (2, C73),
            ('(' | ')' | '[' | ']' | ',', _) => (1, CDIM),
            (':' | '=', _) => (1, CDEF),
            (ch, _) if ch.is_alphabetic() => (1, CFUNC),
            _ => (1, COP),
        };
        c[i..i + len].fill(col);
        i += len;
    }
    c
}

fn rows_for(lines: &[&[char]], cols: usize) -> usize {
    lines.iter().map(|l| l.len().div_ceil(cols).max(1)).sum()
}

/// Розкладка в сітку: рядки переносяться по символах, ширина - щоб картинка була ≈16:10.
fn layout(text: &[char]) -> (usize, usize, Vec<char>) {
    let lines: Vec<&[char]> = text.split(|&c| c == '\n').collect();
    let target = 1.6;
    let mut cols = ((text.len() as f64 * CH * target / CW).sqrt() as usize).max(40);
    for _ in 0..6 {
        let aspect = cols as f64 * CW / (rows_for(&lines, cols) as f64 * CH);
        cols = ((cols as f64 * (target / aspect).sqrt()) as usize).max(40);
    }
    let rows = rows_for(&lines, cols);
    let mut grid = vec![' '; cols * rows];
    let mut r = 0;
    for line in &lines {
        for (k, &ch) in line.iter().enumerate() {
            grid[(r + k / cols) * cols + k % cols] = ch;
        }
        r += line.len().div_ceil(cols).max(1);
    }
    (cols, rows, grid)
}

/// Частка «чорнила» символу в клітинці - щоб огляд мав ту саму яскравість, що й текст.
fn ink(font: &FontVec, ch: char) -> f64 {
    let px = 12.0;
    let scaled = font.as_scaled(PxScale::from(px));
    let g = font.glyph_id(ch).with_scale_and_position(px, point(0.0, scaled.ascent()));
    let Some(og) = font.outline_glyph(g) else { return 0.0 };
    let mut sum = 0.0;
    og.draw(|_, _, c| sum += c as f64);
    // Тонкі гліфи дають ~15% чорнила - здалеку це майже фон, тож підсилюємо.
    (sum / (CW * CH) * 3.5).min(1.0)
}

fn run() -> Result<(), f37::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let input = args.first().ok_or(USAGE)?;
    let out = args.get(1).map_or_else(|| PathBuf::from(format!("{input}-poster")), PathBuf::from);
    let t0 = std::time::Instant::now();
    let (h, prog) = f37::read_file(&std::fs::read(input)?)?;
    let src = prog.to_string();
    let bad = src.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty() && *s != "37" && *s != "73").count();
    // Пул - суцільним потоком, інакше кожен короткий рядок займав би цілий рядок сітки.
    let text: Vec<char> = src.replace('\n', "   ").chars().collect();
    let (cols, rows, grid) = layout(&text);
    let colors = colorize(&grid);

    let font_path = FONTS.iter().find(|p| Path::new(p).exists()).ok_or("не знайшов шрифт DejaVu Sans Mono")?;
    let font = FontVec::try_from_vec(std::fs::read(font_path)?)?;
    let mut inks: HashMap<char, f64> = HashMap::new();
    let overview: Vec<u8> = grid
        .iter()
        .zip(&colors)
        .flat_map(|(&ch, col)| {
            let k = *inks.entry(ch).or_insert_with(|| ink(&font, ch));
            std::array::from_fn::<u8, 3, _>(|i| (BG[i] as f64 * (1.0 - k) + col[i] as f64 * k).round() as u8)
        })
        .collect();

    std::fs::create_dir_all(&out)?;
    let f = std::io::BufWriter::new(std::fs::File::create(out.join("overview.png"))?);
    let mut enc = png::Encoder::new(f, cols as u32, rows as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&overview)?;

    let g: String = grid.iter().collect::<String>().replace('\\', "\\\\").replace('"', "\\\"");
    std::fs::write(out.join("formula.js"), format!("window.F37={{cols:{cols},rows:{rows},g:\"{g}\"}};\n"))?;

    let title = Path::new(input).file_name().map_or(input.clone(), |n| n.to_string_lossy().into_owned());
    let html = PAGE
        .replace("{TITLE}", &title.replace('&', "&amp;").replace('<', "&lt;"))
        .replace("{KIND}", h.kind.name())
        .replace("{CHARS}", &group(text.len()))
        .replace("{TOKENS}", &group(prog.to_nibbles().len()))
        .replace("{POOL}", &group(prog.pool.len()))
        .replace("{BAD}", &bad.to_string());
    std::fs::write(out.join("index.html"), html)?;

    let size: u64 = ["index.html", "formula.js", "overview.png"]
        .iter()
        .filter_map(|n| std::fs::metadata(out.join(n)).ok())
        .map(|m| m.len())
        .sum();
    eprintln!(
        "{input} -> {}/index.html: {cols}×{rows} символів, {:.1} МБ, {:.1} с",
        out.display(),
        size as f64 / 1e6,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

fn group(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('\u{202F}');
        }
        out.push(ch);
    }
    out
}

const PAGE: &str = include_str!("poster.html");
