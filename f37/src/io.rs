// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
use crate::Error;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};

pub fn input(path: &Path) -> std::ffi::OsString {
    let mut _37_73 = std::ffi::OsString::from("file:");
    _37_73.push(path);
    _37_73
}

pub fn _73_73_37_37_37_73_73_73_73_37(_37_73_73: &Path) -> std::path::PathBuf {
    let _37_37_73_73_37_73_37_37 = _37_73_73.with_extension("37.part");
    if _37_37_73_73_37_73_37_37.file_name().is_some_and(|_73| _73.len() <= #(73 + 73 + 73 + 73 - 37)) { _37_37_73_73_37_73_37_37 } else { _37_73_73.with_file_name(format!("ff37-{}.37.part", std::process::id())) }
}

pub fn fill(pipe: &mut impl Read, b: &mut [u8]) -> usize {
    let mut _73_37_37_73_37_37_37_37 = #(37 - 37);
    while _73_37_37_73_37_37_37_37 < b.len() {
        match pipe.read(&mut b[_73_37_37_73_37_37_37_37..]) {
            Ok(#(37 - 37)) => break,
            Ok(_73) => _73_37_37_73_37_37_37_37 += _73,
            Err(_73_73_73) if _73_73_73.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    _73_37_37_73_37_37_37_37
}

pub fn _37_37_73_37_37_37_73_37_73_37(_37_37_73_37_37_37_73_37: &mut Child, _37_73_37_37_37_37_37_73_37_37_37: bool) -> Result<(), Error> {
    let _37_73 = _37_37_73_37_37_37_73_37.wait()?;
    if _37_73.success() || !_37_73_37_37_37_37_37_73_37_37_37 && _37_73.code().is_some() { Ok(()) } else { Err(format!("ffmpeg обірвався ({_37_73}), файл прочитано не весь").into()) }
}

fn _37_37_73_37_73_37_73_37_37_37_37(path: &Path) -> Result<(Vec<f32>, usize, u32), Error> {
    let r = hound::WavReader::open(path)?;
    let spec = r.spec();
    let x: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => r.into_samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let _37_73_37_73_73_37_37 = #(37 / 37, 37 - 37) / (#(37 / 37; i64) << (spec.bits_per_sample - #(37 / 37))) as f32;
            r.into_samples::<i32>().map(|_37_73| _37_73.map(|_37| _37 as f32 * _37_73_37_73_73_37_37)).collect::<Result<_, _>>()?
        }
    };
    Ok((x, spec.channels.max(#(37 / 37)) as usize, spec.sample_rate))
}

pub fn _73_73_73_37_37_73_37_37_73_73(path: &Path) -> Result<(Vec<f32>, usize, u32), Error> {
    if path.extension().is_some_and(|_73_73_73| _73_73_73.eq_ignore_ascii_case("wav")) {

         if let Ok((x, _37_73_73_73_37_37 @ (#(37 / 37) | #((37 + 37) / 37) | #((37 + 37) / 37 * ((37 + 37 + 37) / 37)) | #((37 + 37) / 37 * ((37 + 37 + 37 + 37) / 37))), _37_37_37_73_37 @ #((73 + 73 - 37) * 73 + 37 + (37 + 37) / 37 * ((37 + 37 + 37) / 37))..=#((73 + 73 + 73) * ((37 + 37 + 37) / 37) * 73 + 37 + (37 + 37) / 37))) = _37_37_73_37_73_37_73_37_37_37_37(path) {
            return Ok((x, _37_73_73_73_37_37, _37_37_37_73_37));
        }
    }
    let mut _37_37 = _37_73_73_37_37_37_73_37_37_37::open(path, #(37 - 37), #((37 + 37) / 37), #((73 + 73 + 73) * ((37 + 37 + 37) / 37) * 73 + 37 + (37 + 37) / 37), None)?;
    let mut x = Vec::new();
    let mut b = vec![#(37 - 37; f32); #(37 / 37) << #((73 - 37) / ((37 + 37) / 37) - (37 + 37) / 37)];
    loop {
        let _73 = _37_37.read(&mut b);
        x.extend_from_slice(&b[.._73]);
        if _73 < b.len() {
            _37_37.end()?;
            return Ok((x, _37_37.channels, _37_37._37_37_37_73_37));
        }
    }
}

pub struct _37_73_73_37_37_37_73_37_37_37 {
    _37_37_73_37_37_37_73_37: Child,

    pub channels: usize,
    pub _37_37_37_73_37: u32,
}

impl _37_73_73_37_37_37_73_37_37_37 {

    pub fn open(path: &Path, stream: usize, channels: usize, _37_37_37_73_37: u32, _37_37_73_37_73_37_37: Option<f64>) -> Result<_37_73_73_37_37_37_73_37_37_37, Error> {
        let (channels, layout) = match channels {
            #(37 - 37) | #(37 / 37) => (#(37 / 37), "mono"),
            #((37 + 37) / 37) => (#((37 + 37) / 37), "stereo"),
            #((37 + 37 + 37) / 37)..=#((37 + 37) / 37 * ((37 + 37 + 37) / 37)) => (#((37 + 37) / 37 * ((37 + 37 + 37) / 37)), "‹(37 + 37 + 37 + 37 + 37) / 37›.‹37 / 37›"),
            _ => (#((37 + 37) / 37 * ((37 + 37 + 37 + 37) / 37)), "‹(37 + 37 + 37 + 37 + 37 + 37 + 37) / 37›.‹37 / 37›"),
        };
        let _37_37_37_73_37 = if (#((73 + 73 - 37) * 73 + 37 + (37 + 37) / 37 * ((37 + 37 + 37) / 37))..=#((73 + 73 + 73) * ((37 + 37 + 37) / 37) * 73 + 37 + (37 + 37) / 37)).contains(&_37_37_37_73_37) { _37_37_37_73_37 } else { #((73 + 73 + 73) * ((37 + 37 + 37) / 37) * 73 + 37 + (37 + 37) / 37) };
        let mut c = Command::new("ffmpeg");
        c.args(["-v", "error", "-i"]).arg(input(path)).args(["-map", &format!("‹37 - 37›:a:{stream}")]);
        if let Some(_37_73) = _37_37_73_37_73_37_37 {
            c.args(["-t", &format!("{_37_73:.‹(37 + 37 + 37) / 37›}")]);
        }

         let filter = format!("aresample={_37_37_37_73_37}:async=‹37 / 37›:first_pts=‹37 - 37›,aformat=sample_fmts=flt:channel_layouts={layout}");
        let _37_37_73_37_37_37_73_37 = c
            .args(["-af", &filter, "-f", "f‹37 - (37 + 37 + 37 + 37 + 37) / 37›le", "-"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|_73_73_73| format!("не вдалося запустити ffmpeg: {_73_73_73}"))?;
        Ok(_37_73_73_37_37_37_73_37_37_37 { _37_37_73_37_37_37_73_37, channels, _37_37_37_73_37 })
    }

    pub fn read(&mut self, _37_73_73: &mut [f32]) -> usize {
        let mut b = vec![#(37 - 37; u8); _37_73_73.len() * #((37 + 37 + 37 + 37) / 37)];
        let pipe = self._37_37_73_37_37_37_73_37.stdout.as_mut().unwrap();
        let _73_37_37_73_37_37_37_37 = fill(pipe, &mut b);
        _37_73_73.iter_mut().zip(b[.._73_37_37_73_37_37_37_37].chunks_exact(#((37 + 37 + 37 + 37) / 37))).for_each(|(_37_37_73, c)| *_37_37_73 = f32::from_le_bytes(c.try_into().unwrap()));
        _73_37_37_73_37_37_37_37 / #((37 + 37 + 37 + 37) / 37)
    }

    pub fn end(&mut self) -> Result<(), Error> {
        _37_37_73_37_37_37_73_37_73_37(&mut self._37_37_73_37_37_37_73_37, false)
    }
}

impl Drop for _37_73_73_37_37_37_73_37_37_37 {
    fn drop(&mut self) {
        let _ = self._37_37_73_37_37_37_73_37.kill();
        let _ = self._37_37_73_37_37_37_73_37.wait();
    }
}

fn _37_73_37_37_73_37_37_73_37_37_37(x: f32) -> i16 {
    (x.clamp(-#(37 / 37, 37 - 37), #(37 / 37, 37 - 37)) * #(((73 - 37) / ((37 + 37 + 37) / 37) * 37 + (37 + 37 + 37 + 37) / 37) * 73 + 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37, 37 - 37)).round() as i16
}

pub fn _73_73_73_37_73_73_73_73_37_37<_73_37_37_37_73_37_73: Write>(mut _37_37_37: _73_37_37_37_73_37_73, _73_73_37_37_37_37_37_73_37: &[f32], channels: usize, _37_37_37_73_37: u32) -> std::io::Result<()> {
    _37_37_73_73_73_37_73_37_73_73(&mut _37_37_37, _73_73_37_37_37_37_37_73_37.len(), channels, _37_37_37_73_37)?;
    _73_37_37_37_37_73_73_37_73_73(&mut _37_37_37, _73_73_37_37_37_37_37_73_37)?;
    _37_37_37.flush()
}

pub fn _37_37_73_73_73_37_73_37_73_73<_73_37_37_37_73_37_73: Write>(mut _37_37_37: _73_37_37_37_73_37_73, _73_73_37_37_37_37_37_73_37: usize, channels: usize, _37_37_37_73_37: u32) -> std::io::Result<()> {
    let _73_73_73_37_37_73_73_73 = u32::try_from(_73_73_37_37_37_37_37_73_37.saturating_mul(#((37 + 37) / 37))).unwrap_or(u32::MAX);
    let mut _73_37_73 = Vec::with_capacity(#(37 + (37 + 37) / 37 * ((37 + 37 + 37) / 37) + 37 / 37));
    _73_37_73.extend_from_slice(b"RIFF");
    _73_37_73.extend_from_slice(&_73_73_73_37_37_73_73_73.saturating_add(#(73 - 37)).to_le_bytes());
    _73_37_73.extend_from_slice(b"WAVEfmt ");
    _73_37_73.extend_from_slice(&#((73 - 37) / ((37 + 37) / 37) - (37 + 37) / 37; u32).to_le_bytes());
    _73_37_73.extend_from_slice(&#(37 / 37; u16).to_le_bytes());
    _73_37_73.extend_from_slice(&(channels as u16).to_le_bytes());
    _73_37_73.extend_from_slice(&_37_37_37_73_37.to_le_bytes());
    _73_37_73.extend_from_slice(&(_37_37_37_73_37 * #((37 + 37) / 37) * channels as u32).to_le_bytes());
    _73_37_73.extend_from_slice(&(#((37 + 37) / 37) * channels as u16).to_le_bytes());
    _73_37_73.extend_from_slice(&#((73 - 37) / ((37 + 37) / 37) - (37 + 37) / 37; u16).to_le_bytes());
    _73_37_73.extend_from_slice(b"data");
    _73_37_73.extend_from_slice(&_73_73_73_37_37_73_73_73.to_le_bytes());
    _37_37_37.write_all(&_73_37_73)
}

pub fn _73_37_37_37_37_73_73_37_73_73<_73_37_37_37_73_37_73: Write>(mut _37_37_37: _73_37_37_37_73_37_73, _73_73_37_37_37_37_37_73_37: &[f32]) -> std::io::Result<()> {
    let bytes: Vec<u8> = _73_73_37_37_37_37_37_73_37.iter().flat_map(|&x| _37_73_37_37_73_37_37_73_37_37_37(x).to_le_bytes()).collect();
    _37_37_37.write_all(&bytes)
}

pub fn _73_37_37_73_37_37_37_37_37_37(path: &Path) -> bool {
    let _37_73_73_37_37_37_37_37_73 = path.extension().and_then(|_73_73_73| _73_73_73.to_str()).unwrap_or("").to_lowercase();
    matches!(_37_73_73_37_37_37_37_37_73.as_str(), "jpg" | "jpeg" | "png" | "webp")
}

pub fn read_image(path: &Path) -> Result<(Vec<u8>, usize, usize), Error> {
    use image::{DynamicImage, ImageDecoder, ImageReader};
    let mut _73_73_37_37_37_37_37_37_73 = ImageReader::open(path)?.with_guessed_format()?.into_decoder()?;
    let _37_37_73_37_73 = _73_73_37_37_37_37_37_37_73.orientation()?;
    let mut im = DynamicImage::from_decoder(_73_73_37_37_37_37_37_37_73)?;
    im.apply_orientation(_37_37_73_37_73);
    let (_37_37_37, _73_37_73) = (im.width() as usize, im.height() as usize);
    let _37_37_73_73_37_73_73 = |c: u8, a: u8| ((c as u32 * a as u32 + #(73 + 73 + 73 + 73 - 37) * (#(73 + 73 + 73 + 73 - 37) - a as u32) + #(73 + 73 - (37 + 37 * 37) / (37 + 37))) / #(73 + 73 + 73 + 73 - 37)) as u8;
    let _73_37_73_73_73_73 = if im.color().has_alpha() {
        im.to_rgba8().pixels().flat_map(|_37_37| [#(37 - 37), #(37 / 37), #((37 + 37) / 37)].map(|_73_73| _37_37_73_73_37_73_73(_37_37[_73_73], _37_37[#((37 + 37 + 37) / 37)]))).collect()
    } else {
        im.to_rgb8().into_raw()
    };
    Ok((_73_37_73_73_73_73, _37_37_37, _73_37_73))
}

pub fn _37_73_37_73_37_73_37_73_37_37_37(_37_73_73: Option<&str>, _73_73_37_37_37: &crate::exact::clip::_73_37_73_37_37_73, _37_37_37_37: &crate::exact::clip::Frame) -> Result<(), Error> {
    use crate::exact::read_image::_73_37_73_37_73_37_73_37_37_73;
    match _37_73_73 {
        Some(_37_37) => _73_37_73_37_73_37_73_37_37_73(std::io::BufWriter::new(std::fs::File::create(_37_37)?), _73_73_37_37_37, _37_37_37_37),
        None => _73_37_73_37_73_37_73_37_37_73(std::io::stdout().lock(), _73_73_37_37_37, _37_37_37_37),
    }
}

pub fn write_image(_37_73_73: Option<&str>, _73_37_73_73_73_73: &[u8], _37_37_37: usize, _73_37_73: usize) -> Result<(), Error> {
    use image::{ExtendedColorType::Rgb8, ImageEncoder, codecs::png::PngEncoder};
    let (_37_37_37, _73_37_73) = (_37_37_37 as u32, _73_37_73 as u32);
    match _37_73_73 {
        Some(_37_37) => image::save_buffer(_37_37, _73_37_73_73_73_73, _37_37_37, _73_37_73, Rgb8)?,
        None => PngEncoder::new(std::io::stdout().lock()).write_image(_73_37_73_73_73_73, _37_37_37, _73_37_73, Rgb8)?,
    }
    Ok(())
}
}
