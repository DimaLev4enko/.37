//! 37dec - .37 -> звук або фото. Без -o пише WAV/PNG у stdout: `37dec x.37 | mpv -`

use f37::header::Kind;
use f37::image::Image;

const USAGE: &str = "\
37dec ЗВУК.37 [-o ВИХІД.wav] [--track N] [--raw]   (--raw: s16le без заголовка; відео теж можна, вийде його звук)
37dec ФОТО.37 [-o ВИХІД.png|jpg] [--scale N]   (--scale 2: удвічі більше, 0.5: удвічі менше)";

fn main() {
    if let Err(e) = run() {
        eprintln!("37dec: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), f37::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut input, mut out, mut raw) = (None, None, false);
    let mut scale = 1.0f64;
    let mut track = 1usize;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" => out = Some(it.next().ok_or(USAGE)?.clone()),
            "--raw" => raw = true,
            "--track" => track = it.next().and_then(|v| v.parse().ok()).filter(|&n| n > 0).ok_or("--track: треба номер від 1")?,
            "--scale" => scale = it.next().and_then(|v| v.parse().ok()).ok_or("--scale: треба число")?,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => input = Some(a.clone()),
        }
    }
    let input = input.ok_or(USAGE)?;
    let bytes = std::fs::read(&input)?;
    if f37::read_data(&bytes)?.0.kind == Kind::Image {
        let prog = f37::read_file(&bytes)?.1;
        let im = Image::from_value(&f37::eval::eval_program(&prog)?)?;
        let size = |n: usize| ((n as f64 * scale).round() as usize).max(1);
        let (w, hh) = (size(im.w), size(im.h));
        if scale.is_nan() || scale <= 0.0 || w.saturating_mul(hh) > f37::image::MAX_PIXELS {
            return Err(format!("не можу намалювати {w}×{hh}").into());
        }
        f37::io::write_image(out.as_deref(), &im.render(w, hh), w, hh)?;
        if out.is_some() {
            eprintln!("{input}: {w}×{hh}, хвиль {}", im.waves().iter().sum::<usize>());
        }
        return Ok(());
    }
    let (pcm, channels, sr) = f37::decode_sound(&bytes, track - 1)?;
    let w: Box<dyn std::io::Write> = match &out {
        Some(p) => Box::new(std::io::BufWriter::new(std::fs::File::create(p)?)),
        None => Box::new(std::io::BufWriter::new(std::io::stdout().lock())),
    };
    if raw {
        f37::io::write_raw(w, &pcm)?;
    } else {
        f37::io::write_wav(w, &pcm, channels, sr)?;
    }
    if out.is_some() || raw {
        eprintln!("{input}: {:.1} с, {sr} Гц, каналів {channels}", (pcm.len() / channels) as f64 / sr as f64);
    }
    Ok(())
}
