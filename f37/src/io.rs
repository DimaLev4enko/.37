//! Звук з файлу (WAV напряму, решта через ffmpeg) і WAV на вихід; фото через крейт `image`.

use crate::Error;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};

/// Семпли, канали, частота WAV-файлу.
fn read_wav(path: &Path) -> Result<(Vec<f32>, usize, u32), Error> {
    let r = hound::WavReader::open(path)?;
    let spec = r.spec();
    let x: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => r.into_samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let scale = 1.0 / (1i64 << (spec.bits_per_sample - 1)) as f32;
            r.into_samples::<i32>().map(|s| s.map(|v| v as f32 * scale)).collect::<Result<_, _>>()?
        }
    };
    Ok((x, spec.channels.max(1) as usize, spec.sample_rate))
}

/// Перша доріжка файлу: семпли (канали вперемішку), канали, частота.
pub fn read_audio(path: &Path) -> Result<(Vec<f32>, usize, u32), Error> {
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav")) {
        // WAV простий, ffmpeg для нього не потрібен; дивні варіанти - все одно йому.
        if let Ok((x, ch @ (1 | 2 | 6 | 8), sr @ 8000..=48000)) = read_wav(path) {
            return Ok((x, ch, sr));
        }
    }
    let mut p = SoundPipe::open(path, 0, 2, 48000, None)?;
    let mut x = Vec::new();
    let mut b = vec![0f32; 1 << 16];
    loop {
        let n = p.read(&mut b);
        x.extend_from_slice(&b[..n]);
        if n < b.len() {
            return Ok((x, p.channels, p.sr));
        }
    }
}

/// Доріжка звичайного файлу з ffmpeg, потоком.
pub struct SoundPipe {
    child: Child,
    /// 1, 2, 6 або 8: розкладку, якої нема серед них, ffmpeg розширює до найближчої більшої.
    pub channels: usize,
    pub sr: u32,
}

impl SoundPipe {
    /// `stream` - номер серед звукових доріжок; `channels` і `sr` - які вони у файлі.
    pub fn open(path: &Path, stream: usize, channels: usize, sr: u32, secs: Option<f64>) -> Result<SoundPipe, Error> {
        let (channels, layout) = match channels {
            0 | 1 => (1, "mono"),
            2 => (2, "stereo"),
            3..=6 => (6, "5.1"),
            _ => (8, "7.1"),
        };
        let sr = if (8000..=48000).contains(&sr) { sr } else { 48000 };
        let mut c = Command::new("ffmpeg");
        c.args(["-v", "error", "-i"]).arg(path).args(["-map", &format!("0:a:{stream}")]);
        if let Some(s) = secs {
            c.args(["-t", &format!("{s:.3}")]);
        }
        // async: дірки й пізній початок стають тишею, інакше доріжка від'їде від відео.
        let filter = format!("aresample={sr}:async=1:first_pts=0,aformat=sample_fmts=flt:channel_layouts={layout}");
        let child = c
            .args(["-af", &filter, "-f", "f32le", "-"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("не вдалося запустити ffmpeg: {e}"))?;
        Ok(SoundPipe { child, channels, sr })
    }

    /// Скільки семплів поклав у `out`; менше за його довжину - кінець.
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let mut b = vec![0u8; out.len() * 4];
        let pipe = self.child.stdout.as_mut().unwrap();
        let mut have = 0;
        while let Ok(n @ 1..) = pipe.read(&mut b[have..]) {
            have += n;
        }
        out.iter_mut().zip(b[..have].chunks_exact(4)).for_each(|(o, c)| *o = f32::from_le_bytes(c.try_into().unwrap()));
        have / 4
    }
}

impl Drop for SoundPipe {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn to_i16(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * 32767.0).round() as i16
}

/// WAV 16 біт. Довжина відома наперед, тож пишемо заголовок сам і без seek -
/// так працює і в трубу (`37dec x.37 | mpv -`).
pub fn write_wav<W: Write>(mut w: W, samples: &[f32], channels: usize, sr: u32) -> std::io::Result<()> {
    let data_len = (samples.len() * 2) as u32;
    let mut h = Vec::with_capacity(44);
    h.extend_from_slice(b"RIFF");
    h.extend_from_slice(&(36 + data_len).to_le_bytes());
    h.extend_from_slice(b"WAVEfmt ");
    h.extend_from_slice(&16u32.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes());
    h.extend_from_slice(&(channels as u16).to_le_bytes());
    h.extend_from_slice(&sr.to_le_bytes());
    h.extend_from_slice(&(sr * 2 * channels as u32).to_le_bytes());
    h.extend_from_slice(&(2 * channels as u16).to_le_bytes());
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
