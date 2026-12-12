//! 37spec - спектрограма прямо з параметрів, без генерації звуку.

use f37::audio::Audio;
use std::io::BufWriter;

const USAGE: &str = "37spec ФАЙЛ.37 ВИХІД.png [--width N] [--height N]";
const DB_MIN: f64 = -90.0;

fn main() {
    if let Err(e) = run() {
        eprintln!("37spec: {e}");
        std::process::exit(1);
    }
}

/// Темно-синій -> фіолетовий -> помаранчевий -> жовтий.
fn color(v: f64) -> [u8; 3] {
    let stops = [(0.0, [8, 6, 24]), (0.35, [90, 20, 110]), (0.65, [215, 70, 50]), (0.85, [250, 165, 30]), (1.0, [255, 250, 190])];
    let v = v.clamp(0.0, 1.0);
    for w in stops.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if v <= b {
            let k = (v - a) / (b - a);
            return std::array::from_fn(|i| (ca[i] as f64 + (cb[i] as f64 - ca[i] as f64) * k) as u8);
        }
    }
    [255, 250, 190]
}

fn run() -> Result<(), f37::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut width, mut height) = (1600usize, 600usize);
    let mut pos = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--width" => width = it.next().ok_or(USAGE)?.parse()?,
            "--height" => height = it.next().ok_or(USAGE)?.parse()?,
            _ => pos.push(a.clone()),
        }
    }
    let [input, out] = &pos[..] else { return Err(USAGE.into()) };
    let (h, prog) = f37::read_file(&std::fs::read(input)?)?;
    if h.kind != f37::header::Kind::Audio {
        return Err("спектрограма лише для аудіо-.37".into());
    }
    let a = Audio::from_value(&f37::eval::eval_program(&prog)?)?;
    let frames = a.frames().max(1);
    let width = width.min(frames);
    let (fmin, fmax) = (a.beta.max(20.0), a.sr as f64 / 2.0);
    let row = |f: f64| -> Option<usize> {
        if f < fmin || f >= fmax {
            return None;
        }
        let y = (f / fmin).ln() / (fmax / fmin).ln();
        Some(height - 1 - ((y * height as f64) as usize).min(height - 1))
    };
    let col = |frame: usize| (frame * width / frames).min(width - 1);
    let mut img = vec![DB_MIN; width * height];
    let db = |amp: f64| 20.0 * amp.max(1e-9).log10();

    if let Some(n) = &a.noise {
        for (b, levels) in n.bands.iter().enumerate() {
            let (lo, hi) = (a.freq(n.edges[b]), a.freq(n.edges[b + 1]).min(fmax * 0.999));
            let (Some(y1), Some(y0)) = (row(lo.max(fmin)), row(hi)) else { continue };
            for (j, &l) in levels.iter().enumerate() {
                let v = db(a.amp(l)) - 6.0;
                for y in y0..=y1 {
                    let px = &mut img[y * width + col(j)];
                    *px = px.max(v);
                }
            }
        }
    }
    for p in &a.partials {
        for (i, (&l, &pp)) in p.l.iter().zip(&p.p).enumerate() {
            if let Some(y) = row(a.freq(pp)) {
                let v = db(a.amp(l));
                for yy in y.saturating_sub(1)..=(y + 1).min(height - 1) {
                    let px = &mut img[yy * width + col(p.start + i)];
                    *px = px.max(v);
                }
            }
        }
    }

    let rgb: Vec<u8> = img.iter().flat_map(|&v| color((v - DB_MIN) / -DB_MIN)).collect();
    let mut enc = png::Encoder::new(BufWriter::new(std::fs::File::create(out)?), width as u32, height as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgb)?;
    eprintln!("{input} -> {out}: {width}×{height}, {} партіалів", a.partials.len());
    Ok(())
}
