//! Звук з файлу (WAV напряму, решта через ffmpeg) і WAV на вихід; фото через крейт `image`.

use crate::Error;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

fn from_wav<R: Read>(r: hound::WavReader<R>) -> Result<(Vec<f32>, u32), Error> {
    let spec = r.spec();
    let ch = spec.channels.max(1) as usize;
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => r.into_samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let scale = 1.0 / (1i64 << (spec.bits_per_sample - 1)) as f32;
            r.into_samples::<i32>().map(|s| s.map(|v| v as f32 * scale)).collect::<Result<_, _>>()?
        }
    };
    let mono = samples.chunks(ch).map(|c| c.iter().sum::<f32>() / ch as f32).collect();
    Ok((mono, spec.sample_rate))
}

/// Читає звук у моно f32. Не-WAV конвертує через ffmpeg.
pub fn read_audio(path: &Path) -> Result<(Vec<f32>, u32), Error> {
    let is_wav = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav"));
    if is_wav {
        return from_wav(hound::WavReader::open(path)?);
    }
    let out = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(path)
        .args(["-ac", "1", "-ar", &FFMPEG_SR.to_string(), "-f", "s16le", "-"])
        .stdout(Stdio::piped())
        .output()
        .map_err(|e| format!("не вдалося запустити ffmpeg: {e}"))?;
    if !out.status.success() {
        return Err(format!("ffmpeg не зміг прочитати {}", path.display()).into());
    }
    // WAV у трубу ffmpeg пише без довжини, тому беремо сирий s16le.
    let x = out.stdout.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
    Ok((x, FFMPEG_SR))
}

const FFMPEG_SR: u32 = 44100;

fn to_i16(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * 32767.0).round() as i16
}

/// WAV 16 біт моно. Довжина відома наперед, тож пишемо заголовок сам і без seek -
/// так працює і в трубу (`37dec x.37 | mpv -`).
pub fn write_wav<W: Write>(mut w: W, samples: &[f32], sr: u32) -> std::io::Result<()> {
    let data_len = (samples.len() * 2) as u32;
    let mut h = Vec::with_capacity(44);
    h.extend_from_slice(b"RIFF");
    h.extend_from_slice(&(36 + data_len).to_le_bytes());
    h.extend_from_slice(b"WAVEfmt ");
    h.extend_from_slice(&16u32.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes());
    h.extend_from_slice(&sr.to_le_bytes());
    h.extend_from_slice(&(sr * 2).to_le_bytes());
    h.extend_from_slice(&2u16.to_le_bytes());
    h.extend_from_slice(&16u16.to_le_bytes());
    h.extend_from_slice(b"data");
    h.extend_from_slice(&data_len.to_le_bytes());
    w.write_all(&h)?;
    write_raw(w, samples)
}

/// Сирий PCM s16le.
pub fn write_raw<W: Write>(mut w: W, samples: &[f32]) -> std::io::Result<()> {
    let bytes: Vec<u8> = samples.iter().flat_map(|&x| to_i16(x).to_le_bytes()).collect();
    w.write_all(&bytes)?;
    w.flush()
}


pub fn is_image(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp")
}

/// Фото у RGB з урахуванням повороту з телефона; прозоре лягає на біле.
pub fn read_image(path: &Path) -> Result<(Vec<u8>, usize, usize), Error> {
    use image::{DynamicImage, ImageDecoder, ImageReader};
    let mut dec = ImageReader::open(path)?.with_guessed_format()?.into_decoder()?;
    let turn = dec.orientation()?;
    let mut im = DynamicImage::from_decoder(dec)?;
    im.apply_orientation(turn);
    let (w, h) = (im.width() as usize, im.height() as usize);
    let over = |c: u8, a: u8| ((c as u32 * a as u32 + 255 * (255 - a as u32) + 127) / 255) as u8;
    let rgb = if im.color().has_alpha() {
        im.to_rgba8().pixels().flat_map(|p| [0, 1, 2].map(|k| over(p[k], p[3]))).collect()
    } else {
        im.to_rgb8().into_raw()
    };
    Ok((rgb, w, h))
}

/// За розширенням `out` (png, jpg, webp), без нього - PNG у stdout.
pub fn write_image(out: Option<&str>, rgb: &[u8], w: usize, h: usize) -> Result<(), Error> {
    use image::{ExtendedColorType::Rgb8, ImageEncoder, codecs::png::PngEncoder};
    let (w, h) = (w as u32, h as u32);
    match out {
        Some(p) => image::save_buffer(p, rgb, w, h, Rgb8)?,
        None => PngEncoder::new(std::io::stdout().lock()).write_image(rgb, w, h, Rgb8)?,
    }
    Ok(())
}
