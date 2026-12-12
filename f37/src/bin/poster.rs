//! 37poster - уся формула як справжня багатоповерхова математика на карті з масштабом.
//!
//! Кожне число з дерева верстається блоком (дроби, корені, степені - `typeset`),
//! однакові блоки зберігаються один раз (шаблони), а сторінка малює лише видиму частину.
//! Здалеку - растровий огляд, зблизька - вектор.

use f37::expr::{Node, Op, ref_name};
use f37::typeset::{Bx, COL_DIM, COL_FUNC, COL_REF, Cmd, PALETTE, Typesetter};
use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const USAGE: &str = "37poster ФАЙЛ.37 [ТЕКА]   (за замовчуванням ФАЙЛ.37-poster/)\n37poster ФАЙЛ.37 --png КАРТИНКА.png   (уся формула однією картинкою, якщо не завелика)";
const BG: [u8; 3] = [11, 10, 20];
const LINE_GAP: f32 = 0.55;


fn main() {
    if let Err(e) = run() {
        eprintln!("37poster: {e}");
        std::process::exit(1);
    }
}

/// Шматок потоку: блок-шаблон або місце, де можна перенести рядок.
enum Piece {
    T(u32),
    Break,
}

struct Templates<'a> {
    ts: &'a Typesetter,
    boxes: Vec<Bx>,
    index: HashMap<String, u32>,
}

impl Templates<'_> {
    fn get(&mut self, key: String, make: impl FnOnce(&Typesetter) -> Bx) -> u32 {
        if let Some(&i) = self.index.get(&key) {
            return i;
        }
        let i = self.boxes.len() as u32;
        self.boxes.push(make(self.ts));
        self.index.insert(key, i);
        i
    }

    fn text(&mut self, s: &str, col: u8) -> u32 {
        self.get(format!("T{col}:{s}"), |ts| ts.text(s, 1.0, 0, col))
    }

    /// Структура (audio/osc/cumsum/списки) розгортається в потік, числа - блоками.
    fn flow(&mut self, n: &Node, out: &mut Vec<Piece>) {
        let items: (&str, &[Node], &str) = match n {
            Node::Op(op @ (Op::Audio | Op::Osc | Op::Noise | Op::Wave | Op::Cumsum | Op::Sum), args) => {
                (op.func_name().unwrap(), args, ")")
            }
            Node::List(items) => ("", items, "]"),
            _ => {
                let t = self.get(format!("N:{n}"), |ts| ts.lay(n, 1.0).0);
                out.push(Piece::T(t));
                return;
            }
        };
        let (name, args, close) = items;
        let open = if name.is_empty() { "[".to_string() } else { format!("{name}(") };
        let col = if name.is_empty() { COL_DIM } else { COL_FUNC };
        out.push(Piece::T(self.text(&open, col)));
        for (k, a) in args.iter().enumerate() {
            if k > 0 {
                out.push(Piece::T(self.text(", ", COL_DIM)));
                out.push(Piece::Break);
            }
            self.flow(a, out);
        }
        out.push(Piece::T(self.text(close, col)));
    }
}

struct Line {
    top: f32,
    bot: f32,
    base: f32,
    start: usize,
}

/// Жадібний перенос: між Break - нерозривні «слова».
fn break_lines(pieces: &[Piece], boxes: &[Bx], width: f32) -> (Vec<Line>, Vec<(f32, u32)>) {
    let mut words: Vec<(f32, Vec<u32>)> = vec![(0.0, vec![])];
    for p in pieces {
        match p {
            Piece::T(t) => {
                let w = words.last_mut().unwrap();
                w.0 += boxes[*t as usize].w;
                w.1.push(*t);
            }
            Piece::Break => words.push((0.0, vec![])),
        }
    }
    let mut lines = Vec::new();
    let mut place: Vec<(f32, u32)> = Vec::new();
    let mut cur: Vec<(f32, u32)> = Vec::new();
    let mut x = 0.0;
    let mut y = 0.0;
    let flush = |cur: &mut Vec<(f32, u32)>, y: &mut f32, lines: &mut Vec<Line>, place: &mut Vec<(f32, u32)>| {
        if cur.is_empty() {
            return;
        }
        let a = cur.iter().map(|&(_, t)| boxes[t as usize].a).fold(0.0, f32::max);
        let d = cur.iter().map(|&(_, t)| boxes[t as usize].d).fold(0.0, f32::max);
        lines.push(Line { top: *y, bot: *y + a + d, base: *y + a, start: place.len() });
        place.append(cur);
        *y += a + d + LINE_GAP;
    };
    for (ww, ts) in words {
        if x > 0.0 && x + ww > width {
            flush(&mut cur, &mut y, &mut lines, &mut place);
            x = 0.0;
        }
        for t in ts {
            cur.push((x, t));
            x += boxes[t as usize].w;
        }
    }
    flush(&mut cur, &mut y, &mut lines, &mut place);
    (lines, place)
}

// ---------- огляд ----------

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[f32; 4]>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Self {
        Canvas { w, h, px: vec![[0.0; 4]; w * h] }
    }

    /// Прямокутник з дробовим покриттям пікселів.
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, col: [u8; 3], alpha: f32) {
        let (x0, x1) = (x0.max(0.0), x1.min(self.w as f32));
        let (y0, y1) = (y0.max(0.0), y1.min(self.h as f32));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        for py in y0.floor() as usize..(y1.ceil() as usize).min(self.h) {
            let cy = (y1.min(py as f32 + 1.0) - y0.max(py as f32)).max(0.0);
            for px in x0.floor() as usize..(x1.ceil() as usize).min(self.w) {
                let cx = (x1.min(px as f32 + 1.0) - x0.max(px as f32)).max(0.0);
                let a = alpha * cx * cy;
                let p = &mut self.px[py * self.w + px];
                for i in 0..3 {
                    p[i] = p[i] * (1.0 - a) + col[i] as f32 * a;
                }
                p[3] = p[3] * (1.0 - a) + a;
            }
        }
    }

    /// Накласти спрайт (premultiplied) у позицію.
    fn blit(&mut self, s: &Canvas, ox: i64, oy: i64) {
        for y in 0..s.h {
            let ty = oy + y as i64;
            if ty < 0 || ty >= self.h as i64 {
                continue;
            }
            for x in 0..s.w {
                let tx = ox + x as i64;
                let sp = s.px[y * s.w + x];
                if tx < 0 || tx >= self.w as i64 || sp[3] <= 0.0 {
                    continue;
                }
                let p = &mut self.px[ty as usize * self.w + tx as usize];
                for i in 0..3 {
                    p[i] = p[i] * (1.0 - sp[3]) + sp[i];
                }
                p[3] = p[3] * (1.0 - sp[3]) + sp[3];
            }
        }
    }
}

fn sprite(bx: &Bx, ts: &Typesetter, ppe: f32) -> (Canvas, i64, i64) {
    let w = (bx.w * ppe).ceil() as usize + 2;
    let h = ((bx.a + bx.d) * ppe).ceil() as usize + 2;
    let (ox, oy) = (1.0, bx.a * ppe + 1.0);
    let mut c = Canvas::new(w, h);
    for cmd in &bx.cmds {
        match cmd {
            Cmd::Text { x, y, size, font, col, s } => {
                let tw = ts.advance(*font, s) * size;
                let alpha = if *font == 1 { 0.6 } else { 0.4 };
                c.rect(ox + x * ppe, oy + (y - 0.66 * size) * ppe, ox + (x + tw) * ppe, oy + y * ppe, PALETTE[*col as usize], alpha);
            }
            Cmd::Rect { x, y, w, h, col } => {
                let hh = (h * ppe).max(0.6) / ppe;
                c.rect(ox + x * ppe, oy + y * ppe, ox + (x + w) * ppe, oy + (y + hh) * ppe, PALETTE[*col as usize], 1.0);
            }
            Cmd::Poly { pts, width, col } => {
                let r = (width * ppe).max(0.6) / 2.0;
                for seg in pts.windows(2) {
                    let (a, b) = (seg[0], seg[1]);
                    let len = ((b.0 - a.0).hypot(b.1 - a.1) * ppe).max(1.0);
                    let n = (len * 2.0) as usize + 1;
                    for k in 0..=n {
                        let t = k as f32 / n as f32;
                        let (px, py) = (ox + (a.0 + (b.0 - a.0) * t) * ppe, oy + (a.1 + (b.1 - a.1) * t) * ppe);
                        c.rect(px - r, py - r, px + r, py + r, PALETTE[*col as usize], 0.5);
                    }
                }
            }
            Cmd::Paren { x, top, bot, w, col, .. } => {
                let cx = ox + (x + w / 2.0) * ppe;
                let r = (0.05 * ppe).max(0.3);
                c.rect(cx - r, oy + top * ppe, cx + r, oy + bot * ppe, PALETTE[*col as usize], 0.8);
            }
        }
    }
    // У спрайті кольори «premultiplied» для швидкого накладання.
    (c, -1, -(oy.round() as i64))
}

// ---------- статична PNG у повній якості ----------

/// Штамп кружечком (для ліній кореня й дужок).
fn dot(c: &mut Canvas, x: f32, y: f32, r: f32, col: [u8; 3]) {
    c.rect(x - r, y - r, x + r, y + r, col, 0.6);
}

fn stroke(c: &mut Canvas, pts: &[(f32, f32)], r: f32, col: [u8; 3]) {
    for seg in pts.windows(2) {
        let (a, b) = (seg[0], seg[1]);
        let n = ((b.0 - a.0).hypot(b.1 - a.1) * 3.0) as usize + 1;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            dot(c, a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, r, col);
        }
    }
}

fn render_png(
    path: &Path,
    lines: &[Line],
    place: &[(f32, u32)],
    boxes: &[Bx],
    fonts: &[FontVec; 2],
    ww: f32,
    hh: f32,
) -> Result<(usize, usize), f37::Error> {
    let margin = 1.5;
    // Хочемо ~40 пікселів на em, але не більше 120 Мпікс.
    let ppe = 40f32.min((120e6 / ((ww + 2.0 * margin) * (hh + 2.0 * margin))).sqrt());
    if ppe < 6.0 {
        return Err("формула завелика для однієї PNG, відкрий index.html".into());
    }
    let (w, h) = (((ww + 2.0 * margin) * ppe).ceil() as usize, ((hh + 2.0 * margin) * ppe).ceil() as usize);
    let mut c = Canvas::new(w, h);
    for (li, line) in lines.iter().enumerate() {
        let end = lines.get(li + 1).map_or(place.len(), |l| l.start);
        for &(x, t) in &place[line.start..end] {
            let (bx, by) = ((x + margin) * ppe, (line.base + margin) * ppe);
            for cmd in &boxes[t as usize].cmds {
                match cmd {
                    Cmd::Text { x, y, size, font, col, s } => {
                        let f = &fonts[*font as usize];
                        let sf = f.as_scaled(PxScale::from(size * ppe));
                        let mut gx = bx + x * ppe;
                        for ch in s.chars() {
                            let id = f.glyph_id(ch);
                            let g = id.with_scale_and_position(size * ppe, point(gx, by + y * ppe));
                            gx += sf.h_advance(id);
                            let Some(og) = f.outline_glyph(g) else { continue };
                            let bb = og.px_bounds();
                            let col = PALETTE[*col as usize];
                            og.draw(|px, py, v| {
                                let (qx, qy) = (bb.min.x as i64 + px as i64, bb.min.y as i64 + py as i64);
                                if qx >= 0 && qy >= 0 && (qx as usize) < w && (qy as usize) < h {
                                    let p = &mut c.px[qy as usize * w + qx as usize];
                                    for i in 0..3 {
                                        p[i] = p[i] * (1.0 - v) + col[i] as f32 * v;
                                    }
                                    p[3] = p[3] * (1.0 - v) + v;
                                }
                            });
                        }
                    }
                    Cmd::Rect { x, y, w: rw, h: rh, col } => {
                        let (x0, y0) = (bx + x * ppe, by + y * ppe);
                        c.rect(x0, y0, x0 + rw * ppe, y0 + (rh * ppe).max(1.0), PALETTE[*col as usize], 1.0);
                    }
                    Cmd::Poly { pts, width, col } => {
                        let pts: Vec<(f32, f32)> = pts.iter().map(|&(px, py)| (bx + px * ppe, by + py * ppe)).collect();
                        stroke(&mut c, &pts, (width * ppe / 2.0).max(0.6), PALETTE[*col as usize]);
                    }
                    Cmd::Paren { x, top, bot, w: pw, right, col } => {
                        let x0 = bx + x * ppe;
                        let pw = pw * ppe;
                        let (near, far) = if *right { (x0 + pw * 0.25, x0 + pw * 0.85) } else { (x0 + pw * 0.75, x0 + pw * 0.15) };
                        let (t0, b0) = (by + top * ppe, by + bot * ppe);
                        let mid = (t0 + b0) / 2.0;
                        let pts: Vec<(f32, f32)> = (0..=40)
                            .map(|k| {
                                let t = k as f32 / 40.0;
                                let u = 1.0 - t;
                                (u * u * near + 2.0 * u * t * far + t * t * near, u * u * t0 + 2.0 * u * t * mid + t * t * b0)
                            })
                            .collect();
                        stroke(&mut c, &pts, (0.03 * ppe).max(0.6), PALETTE[*col as usize]);
                    }
                }
            }
        }
    }
    let rgb: Vec<u8> = c
        .px
        .iter()
        .flat_map(|p| std::array::from_fn::<u8, 3, _>(|i| (BG[i] as f32 * (1.0 - p[3]) + p[i]).clamp(0.0, 255.0) as u8))
        .collect();
    let f = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut enc = png::Encoder::new(f, w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgb)?;
    Ok((w, h))
}

// ---------- запис ----------

fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            if k <= c.len() {
                s.push(T[(n >> (18 - 6 * k) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

fn num(v: f32) -> String {
    let r = (v * 10000.0).round() / 10000.0;
    if r == r.trunc() { format!("{}", r as i64) } else { format!("{r}") }
}

fn template_json(bx: &Bx) -> String {
    let mut c = Vec::new();
    for cmd in &bx.cmds {
        c.push(match cmd {
            Cmd::Text { x, y, size, font, col, s } => {
                format!("[0,{},{},{},{font},{col},\"{}\"]", num(*x), num(*y), num(*size), s.replace('\\', "\\\\").replace('"', "\\\""))
            }
            Cmd::Rect { x, y, w, h, col } => format!("[1,{},{},{},{},{col}]", num(*x), num(*y), num(*w), num(*h)),
            Cmd::Poly { pts, width, col } => {
                let p: Vec<String> = pts.iter().flat_map(|&(x, y)| [num(x), num(y)]).collect();
                format!("[2,{},{col},{}]", num(*width), p.join(","))
            }
            Cmd::Paren { x, top, bot, w, right, col } => {
                format!("[3,{},{},{},{},{},{col}]", num(*x), num(*top), num(*bot), num(*w), *right as u8)
            }
        });
    }
    format!("[{},{},{},[{}]]", num(bx.w), num(bx.a), num(bx.d), c.join(","))
}

fn run() -> Result<(), f37::Error> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let puzzle = args.iter().any(|a| a == "--puzzle");
    args.retain(|a| a != "--puzzle");
    let png_out = match args.iter().position(|a| a == "--png") {
        Some(i) if i + 1 < args.len() => {
            let p = args.remove(i + 1);
            args.remove(i);
            Some(PathBuf::from(p))
        }
        Some(_) => return Err(USAGE.into()),
        None => None,
    };
    let input = args.first().ok_or(USAGE)?;
    let out = args.get(1).map_or_else(|| PathBuf::from(format!("{input}-poster")), PathBuf::from);
    let t0 = std::time::Instant::now();
    let (h, prog) = f37::read_file(&std::fs::read(input)?)?;
    let src = prog.to_string();
    let bad = src.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty() && *s != "37" && *s != "73").count();

    let (reg, bold) = (f37::fonts::load("DejaVuSerif.ttf")?, f37::fonts::load("DejaVuSerif-Bold.ttf")?);
    let ts = Typesetter::new(reg.clone(), bold.clone())?;
    let mut tpl = Templates { ts: &ts, boxes: Vec::new(), index: HashMap::new() };

    let mut pieces = Vec::new();
    for (j, item) in prog.pool.iter().enumerate() {
        let name = ref_name(j as u32 + 1);
        let t = tpl.get(format!("P:{j}"), |ts| {
            Bx::hcat(vec![ts.text(&name, 0.9, 0, COL_REF), ts.op("=", 1.0), ts.lay(item, 1.0).0])
        });
        pieces.push(Piece::T(t));
        pieces.push(Piece::T(tpl.text("   ", COL_DIM)));
        pieces.push(Piece::Break);
    }
    tpl.flow(&prog.root, &mut pieces);
    let boxes = tpl.boxes;

    // Ширина рядка - щоб уся карта була ≈16:10.
    let total: f32 = pieces.iter().map(|p| if let Piece::T(t) = p { boxes[*t as usize].w } else { 0.0 }).sum();
    let mut width = (total * 1.6 * 2.0).sqrt();
    let (mut lines, mut place) = break_lines(&pieces, &boxes, width);
    for _ in 0..3 {
        let hgt = lines.last().map_or(1.0, |l| l.bot);
        width *= (1.6 / (width / hgt)).sqrt();
        (lines, place) = break_lines(&pieces, &boxes, width);
    }
    let (ww, hh) = (width.max(1.0), lines.last().map_or(1.0, |l| l.bot));

    if let Some(path) = png_out {
        let fonts = [FontVec::try_from_vec(reg)?, FontVec::try_from_vec(bold)?];
        let (w, h) = render_png(&path, &lines, &place, &boxes, &fonts, ww, hh)?;
        eprintln!("{input} -> {}: {w}×{h} px, {} блоків, {:.1} с", path.display(), place.len(), t0.elapsed().as_secs_f64());
        return Ok(());
    }

    // Огляд: кожен шаблон растеризується раз, далі - копії.
    let ppe = (8192.0 / ww).min((24e6 / (ww * hh)).sqrt()).min(4.0);
    let (cw, ch) = ((ww * ppe).ceil() as usize + 1, (hh * ppe).ceil() as usize + 1);
    let mut canvas = Canvas::new(cw, ch);
    let mut sprites: HashMap<u32, (Canvas, i64, i64)> = HashMap::new();
    for (li, line) in lines.iter().enumerate() {
        let end = lines.get(li + 1).map_or(place.len(), |l| l.start);
        for &(x, t) in &place[line.start..end] {
            let sp = sprites.entry(t).or_insert_with(|| sprite(&boxes[t as usize], &ts, ppe));
            let (sx, sy) = ((x * ppe).round() as i64 + sp.1, (line.base * ppe).round() as i64 + sp.2);
            canvas.blit(&sp.0, sx, sy);
        }
    }
    let rgb: Vec<u8> = canvas
        .px
        .iter()
        .flat_map(|p| {
            // Здалеку блоки дрібні й тонуть у фоні - підсилюємо покриття.
            let a = (p[3] * 2.5).min(1.0);
            let k = if p[3] > 0.0 { a / p[3] } else { 0.0 };
            std::array::from_fn::<u8, 3, _>(|i| (BG[i] as f32 * (1.0 - a) + p[i] * k).clamp(0.0, 255.0) as u8)
        })
        .collect();

    std::fs::create_dir_all(&out)?;
    let f = std::io::BufWriter::new(std::fs::File::create(out.join("overview.png"))?);
    let mut enc = png::Encoder::new(f, cw as u32, ch as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgb)?;
    std::fs::write(out.join("f37r.ttf"), reg)?;
    std::fs::write(out.join("f37b.ttf"), bold)?;

    // Двійкові дані: [L][P] рядки(top, bot, base) старти(L+1) x(P) шаблон(P).
    let mut bin: Vec<u8> = Vec::new();
    bin.extend((lines.len() as u32).to_le_bytes());
    bin.extend((place.len() as u32).to_le_bytes());
    for l in &lines {
        for v in [l.top, l.bot, l.base] {
            bin.extend(v.to_le_bytes());
        }
    }
    for l in &lines {
        bin.extend((l.start as u32).to_le_bytes());
    }
    bin.extend((place.len() as u32).to_le_bytes());
    for &(x, _) in &place {
        bin.extend(x.to_le_bytes());
    }
    for &(_, t) in &place {
        bin.extend(t.to_le_bytes());
    }
    let tjson: Vec<String> = boxes.iter().map(template_json).collect();
    let js = format!(
        "window.F37={{W:{},H:{},ppe:{},T:[{}],B:\"{}\",S:\"{}\"}};\n",
        num(ww),
        num(hh),
        num(ppe),
        tjson.join(",\n"),
        b64(&bin),
        src.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
    );
    std::fs::write(out.join("formula.js"), js)?;
    // Оригінал для кнопки «Скачати .37» (ASCII-ім'я, справжнє - в атрибуті download).
    std::fs::copy(input, out.join("original.37"))?;

    let title = Path::new(input).file_name().map_or(input.clone(), |n| n.to_string_lossy().into_owned());
    let html = PAGE
        .replace("{TITLE}", &title.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;"))
        .replace("{STEM}", &title.trim_end_matches(".37").replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;"))
        .replace("{KIND}", h.kind.name())
        .replace("{CHARS}", &group(src.chars().count()))
        .replace("{TOKENS}", &group(prog.to_nibbles().len()))
        .replace("{POOL}", &group(prog.pool.len()))
        .replace("{BAD}", &bad.to_string())
        .replace("{PUZZLE}", if puzzle { "true" } else { "false" });
    std::fs::write(out.join("index.html"), html)?;

    let size: u64 = std::fs::read_dir(&out)?.flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum();
    eprintln!(
        "{input} -> {}/index.html: {} рядків, {} блоків ({} різних), огляд {cw}×{ch}, {:.1} МБ, {:.1} с",
        out.display(),
        lines.len(),
        place.len(),
        boxes.len(),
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
