//! 37enc - звук, фото або формула -> .37

use f37::audio::{AudioConsts, analysis};
use f37::consts::ConstCompiler;
use f37::expr::{Node, Op, Program};
use f37::header::{CODEC_AUDIO_SMS, CODEC_FORMULA_WAVE, CODEC_IMAGE_COS, Kind};
use f37::image::Image;
use std::path::PathBuf;

const USAGE: &str = "\
37enc ЗВУК ВИХІД.37 [--peaks N] [--no-noise] [--max-seconds N]
    будь-який звук (WAV напряму, решта через ffmpeg) -> синуси + шум
37enc ФОТО ВИХІД.37 [-q ЯКІСТЬ]      (jpg, png, webp; якість 1..100, звичайно 75)
    фото -> хвилі через усю картинку: світло, синява, червоність
37enc text \"СЛОВО\" ВИХІД.37
    звук, у спектрограмі якого написане слово (кожен піксель букви - синус)
37enc formula \"ФОРМУЛА\" ВИХІД.37 [--seconds N] [--sr N]
    y(t) з 37, 73, t, + - · / ^ √ ! sin cos arccos arctan exp ln floor mod, π";

fn main() {
    if let Err(e) = run() {
        eprintln!("37enc: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), f37::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut pos = Vec::new();
    let (mut peaks, mut noise, mut max_secs, mut secs, mut sr) = (60usize, true, None, 3i64, 48000i64);
    let mut quality = 75.0;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or(format!("{a}: немає значення")).and_then(|v| v.parse::<f64>().map_err(|_| format!("{a}: не число")));
        match a.as_str() {
            "--peaks" => peaks = val()? as usize,
            "-q" | "--quality" => quality = val()?,
            "--no-noise" => noise = false,
            "--max-seconds" => max_secs = Some(val()?),
            "--seconds" => secs = val()? as i64,
            "--sr" => sr = val()? as i64,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => pos.push(a.clone()),
        }
    }

    if pos.first().map(String::as_str) == Some("text") {
        let [_, word, out] = &pos[..] else { return Err(USAGE.into()) };
        let font = ab_glyph::FontVec::try_from_vec(f37::fonts::load("DejaVuSans-Bold.ttf")?)?;
        let consts = AudioConsts::default();
        let audio = f37::audio::text::word_audio(word, &font, &consts);
        let prog = audio.to_program(&mut ConstCompiler::default(), &consts);
        std::fs::write(out, f37::write_file(Kind::Audio, CODEC_AUDIO_SMS, &prog))?;
        eprintln!("слово -> {out}: {} синусів, {:.1} с", audio.partials.len(), (audio.frames() * audio.hop) as f64 / audio.sr as f64);
        return Ok(());
    }

    if pos.first().map(String::as_str) == Some("formula") {
        let [_, src, out] = &pos[..] else { return Err(USAGE.into()) };
        let y = f37::parse::parse(src)?;
        let mut cc = ConstCompiler::default();
        let root = Node::op(Op::Wave, vec![cc.int(sr), cc.int(secs), y]);
        let prog = Program { pool: vec![], root };
        std::fs::write(out, f37::write_file(Kind::Formula, CODEC_FORMULA_WAVE, &prog))?;
        eprintln!("формула -> {out}");
        return Ok(());
    }

    let [input, out] = &pos[..] else { return Err(USAGE.into()) };
    let t0 = std::time::Instant::now();
    if f37::io::is_image(input.as_ref()) {
        if !(1.0..=100.0).contains(&quality) {
            return Err("якість - від 1 до 100".into());
        }
        let (rgb, w, h) = f37::io::read_image(input.as_ref())?;
        let im = Image::analyze(&rgb, w, h, quality);
        let bytes = f37::write_file(Kind::Image, CODEC_IMAGE_COS, &im.to_program(&mut ConstCompiler::default()));
        std::fs::write(out, &bytes)?;
        let [y, b, r] = im.waves();
        eprintln!(
            "{input} -> {out}: {w}×{h}, якість {quality}, хвиль {} (світло {y}, синява {b}, червоність {r}), {:.0} КБ, {:.1} дБ, {:.1} с роботи",
            y + b + r,
            bytes.len() as f64 / 1000.0,
            f37::image::psnr(&rgb, &im.render(w, h)),
            t0.elapsed().as_secs_f64()
        );
        return Ok(());
    }
    let (mut x, sr) = f37::io::read_audio(&PathBuf::from(input))?;
    if let Some(m) = max_secs {
        x.truncate((m * sr as f64) as usize);
    }
    let consts = AudioConsts::default();
    let opts = analysis::Opts { max_peaks: peaks, noise, ..Default::default() };
    let audio = analysis::analyze(&x, sr, &opts, &consts);
    let mut cc = ConstCompiler::default();
    let prog = audio.to_program(&mut cc, &consts);
    let bytes = f37::write_file(Kind::Audio, CODEC_AUDIO_SMS, &prog);
    std::fs::write(out, &bytes)?;
    let secs = x.len() as f64 / sr as f64;
    eprintln!(
        "{input} -> {out}: {:.1} с, {} партіалів, пул {} виразів, {} токенів, {} байт ({:.1} кбіт/с), {:.1} с роботи",
        secs,
        audio.partials.len(),
        prog.pool.len(),
        prog.to_nibbles().len(),
        bytes.len(),
        bytes.len() as f64 * 8.0 / secs / 1000.0,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
