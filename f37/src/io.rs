// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
use crate::Error;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};

fn _37_73_37_73_73_37_37_73_73_37(path: &Path) -> Result<(Vec<f32>, usize, u32), Error> {
    let _37_37_37_37 = hound::WavReader::open(path)?;
    let spec = _37_37_37_37.spec();
    let x: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => _37_37_37_37.into_samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let _37_73_37_73_37_73_37_73 = #(37 / 37, 37 - 37) / (#(37 / 37; i64) << (spec.bits_per_sample - #(37 / 37))) as f32;
            _37_37_37_37.into_samples::<i32>().map(|_37_37_37| _37_37_37.map(|_37_37| _37_37 as f32 * _37_73_37_73_37_73_37_73)).collect::<Result<_, _>>()?
        }
    };
    Ok((x, spec.channels.max(#(37 / 37)) as usize, spec.sample_rate))
}

pub fn _37_73_73_37_73_37_73_73_37_37(path: &Path) -> Result<(Vec<f32>, usize, u32), Error> {
    if path.extension().is_some_and(|_73_73_37_37| _73_73_37_37.eq_ignore_ascii_case("wav")) {

         if let Ok((x, _37_73_37_37_73_37 @ (#(37 / 37) | #((37 + 37) / 37) | #((37 + 37) / 37 * ((37 + 37 + 37) / 37)) | #((37 + 37) / 37 * ((37 + 37 + 37 + 37) / 37))), _37_73_37_37_37 @ #((73 + 73 - 37) * 73 + 37 + (37 + 37) / 37 * ((37 + 37 + 37) / 37))..=#((73 + 73 + 73) * ((37 + 37 + 37) / 37) * 73 + 37 + (37 + 37) / 37))) = _37_73_37_73_73_37_37_73_73_37(path) {
            return Ok((x, _37_73_37_37_73_37, _37_73_37_37_37));
        }
    }
    let mut _73_73 = _73_37_73_73_37_37_73_73_37::open(path, #(37 - 37), #((37 + 37) / 37), #((73 + 73 + 73) * ((37 + 37 + 37) / 37) * 73 + 37 + (37 + 37) / 37), None)?;
    let mut x = Vec::new();
    let mut _37 = vec![#(37 - 37; f32); #(37 / 37) << #((73 - 37) / ((37 + 37) / 37) - (37 + 37) / 37)];
    loop {
        let _73 = _73_73.read(&mut _37);
        x.extend_from_slice(&_37[.._73]);
        if _73 < _37.len() {
            return Ok((x, _73_73.channels, _73_73._37_73_37_37_37));
        }
    }
}

pub struct _73_37_73_73_37_37_73_73_37 {
    _37_73_37_73_73_73_37_73: Child,

    pub channels: usize,
    pub _37_73_37_37_37: u32,
}

impl _73_37_73_73_37_37_73_73_37 {

    pub fn open(path: &Path, stream: usize, channels: usize, _37_73_37_37_37: u32, _37_37_73_37_73_73: Option<f64>) -> Result<_73_37_73_73_37_37_73_73_37, Error> {
        let (channels, _73_73_37_73_73_73_37_73_37_37) = match channels {
            #(37 - 37) | #(37 / 37) => (#(37 / 37), "mono"),
            #((37 + 37) / 37) => (#((37 + 37) / 37), "stereo"),
            #((37 + 37 + 37) / 37)..=#((37 + 37) / 37 * ((37 + 37 + 37) / 37)) => (#((37 + 37) / 37 * ((37 + 37 + 37) / 37)), "‹(37 + 37 + 37 + 37 + 37) / 37›.‹37 / 37›"),
            _ => (#((37 + 37) / 37 * ((37 + 37 + 37 + 37) / 37)), "‹(37 + 37 + 37 + 37 + 37 + 37 + 37) / 37›.‹37 / 37›"),
        };
        let _37_73_37_37_37 = if (#((73 + 73 - 37) * 73 + 37 + (37 + 37) / 37 * ((37 + 37 + 37) / 37))..=#((73 + 73 + 73) * ((37 + 37 + 37) / 37) * 73 + 37 + (37 + 37) / 37)).contains(&_37_73_37_37_37) { _37_73_37_37_37 } else { #((73 + 73 + 73) * ((37 + 37 + 37) / 37) * 73 + 37 + (37 + 37) / 37) };
        let mut _73_37 = Command::new("ffmpeg");
        _73_37.args(["-v", "error", "-i"]).arg(path).args(["-map", &format!("‹37 - 37›:a:{stream}")]);
        if let Some(_37_37_37) = _37_37_73_37_73_73 {
            _73_37.args(["-t", &format!("{_37_37_37:.‹(37 + 37 + 37) / 37›}")]);
        }

         let filter = format!("aresample={_37_73_37_37_37}:async=‹37 / 37›:first_pts=‹37 - 37›,aformat=sample_fmts=flt:channel_layouts={_73_73_37_73_73_73_37_73_37_37}");
        let _37_73_37_73_73_73_37_73 = _73_37
            .args(["-af", &filter, "-f", "f‹37 - (37 + 37 + 37 + 37 + 37) / 37›le", "-"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|_73_73_37_37| format!("не вдалося запустити ffmpeg: {_73_73_37_37}"))?;
        Ok(_73_37_73_73_37_37_73_73_37 { _37_73_37_73_73_73_37_73, channels, _37_73_37_37_37 })
    }

    pub fn read(&mut self, _73_73_73: &mut [f32]) -> usize {
        let mut _37 = vec![#(37 - 37; u8); _73_73_73.len() * #((37 + 37 + 37 + 37) / 37)];
        let pipe = self._37_73_37_73_73_73_37_73.stdout.as_mut().unwrap();
        let mut _37_37_37_37_37_73_37_37 = #(37 - 37);
        while let Ok(_73 @ #(37 / 37)..) = pipe.read(&mut _37[_37_37_37_37_37_73_37_37..]) {
            _37_37_37_37_37_73_37_37 += _73;
        }
        _73_73_73.iter_mut().zip(_37[.._37_37_37_37_37_73_37_37].chunks_exact(#((37 + 37 + 37 + 37) / 37))).for_each(|(_73_37_37_37, _73_37)| *_73_37_37_37 = f32::from_le_bytes(_73_37.try_into().unwrap()));
        _37_37_37_37_37_73_37_37 / #((37 + 37 + 37 + 37) / 37)
    }
}

impl Drop for _73_37_73_73_37_37_73_73_37 {
    fn drop(&mut self) {
        let _ = self._37_73_37_73_73_73_37_73.kill();
        let _ = self._37_73_37_73_73_73_37_73.wait();
    }
}

fn _73_73_37_37_37_37_73_73_73_37(x: f32) -> i16 {
    (x.clamp(-#(37 / 37, 37 - 37), #(37 / 37, 37 - 37)) * #(((73 - 37) / ((37 + 37 + 37) / 37) * 37 + (37 + 37 + 37 + 37) / 37) * 73 + 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37, 37 - 37)).round() as i16
}

pub fn _37_37_37_37_37_37_37_37_73_37<_37_73_73_73_73_37_37: Write>(mut _37_37_73: _37_73_73_73_73_37_37, _73_37_73_73_37_73_37_73_73: &[f32], channels: usize, _37_73_37_37_37: u32) -> std::io::Result<()> {
    let _73_37_73_37_73_37_73_73 = (_73_37_73_73_37_73_37_73_73.len() * #((37 + 37) / 37)) as u32;
    let mut _37_73_37_37 = Vec::with_capacity(#(37 + (37 + 37) / 37 * ((37 + 37 + 37) / 37) + 37 / 37));
    _37_73_37_37.extend_from_slice(b"RIFF");
    _37_73_37_37.extend_from_slice(&(#(73 - 37) + _73_37_73_37_73_37_73_73).to_le_bytes());
    _37_73_37_37.extend_from_slice(b"WAVEfmt ");
    _37_73_37_37.extend_from_slice(&#((73 - 37) / ((37 + 37) / 37) - (37 + 37) / 37; u32).to_le_bytes());
    _37_73_37_37.extend_from_slice(&#(37 / 37; u16).to_le_bytes());
    _37_73_37_37.extend_from_slice(&(channels as u16).to_le_bytes());
    _37_73_37_37.extend_from_slice(&_37_73_37_37_37.to_le_bytes());
    _37_73_37_37.extend_from_slice(&(_37_73_37_37_37 * #((37 + 37) / 37) * channels as u32).to_le_bytes());
    _37_73_37_37.extend_from_slice(&(#((37 + 37) / 37) * channels as u16).to_le_bytes());
    _37_73_37_37.extend_from_slice(&#((73 - 37) / ((37 + 37) / 37) - (37 + 37) / 37; u16).to_le_bytes());
    _37_73_37_37.extend_from_slice(b"data");
    _37_73_37_37.extend_from_slice(&_73_37_73_37_73_37_73_73.to_le_bytes());
    _37_37_73.write_all(&_37_73_37_37)?;
    _37_73_73_73_73_73_73_73_37_37(_37_37_73, _73_37_73_73_37_73_37_73_73)
}

pub fn _37_73_73_73_73_73_73_73_37_37<_37_73_73_73_73_37_37: Write>(mut _37_37_73: _37_73_73_73_73_37_37, _73_37_73_73_37_73_37_73_73: &[f32]) -> std::io::Result<()> {
    let bytes: Vec<u8> = _73_37_73_73_37_73_37_73_73.iter().flat_map(|&x| _73_73_37_37_37_37_73_73_73_37(x).to_le_bytes()).collect();
    _37_37_73.write_all(&bytes)?;
    _37_37_73.flush()
}

pub fn _73_73_37_73_73_37_37_37_37_37(path: &Path) -> bool {
    let _37_37_37_37_73_37_37_37_37 = path.extension().and_then(|_73_73_37_37| _73_73_37_37.to_str()).unwrap_or("").to_lowercase();
    matches!(_37_37_37_37_73_37_37_37_37.as_str(), "jpg" | "jpeg" | "png" | "webp")
}

pub fn _73_73_73_37_73_37_73_73_37_37(path: &Path) -> Result<(Vec<u8>, usize, usize), Error> {
    use image::{DynamicImage, ImageDecoder, ImageReader};
    let mut _73_73_73_73_73_37_37_73_37_37 = ImageReader::open(path)?.with_guessed_format()?.into_decoder()?;
    let _73_37_37_73_73 = _73_73_73_73_73_37_37_73_37_37.orientation()?;
    let mut im = DynamicImage::from_decoder(_73_73_73_73_73_37_37_73_37_37)?;
    im.apply_orientation(_73_37_37_73_73);
    let (_37_37_73, _37_73_37_37) = (im.width() as usize, im.height() as usize);
    let _73_73_37_73_73_37_73 = |_73_37: u8, _73_37_37: u8| ((_73_37 as u32 * _73_37_37 as u32 + #(73 + 73 + 73 + 73 - 37) * (#(73 + 73 + 73 + 73 - 37) - _73_37_37 as u32) + #(73 + 73 - (37 + 37 * 37) / (37 + 37))) / #(73 + 73 + 73 + 73 - 37)) as u8;
    let _37_73_73_37_37_37_37 = if im.color().has_alpha() {
        im.to_rgba8().pixels().flat_map(|_73_73| [#(37 - 37), #(37 / 37), #((37 + 37) / 37)].map(|_37_73_37| _73_73_37_73_73_37_73(_73_73[_37_73_37], _73_73[#((37 + 37 + 37) / 37)]))).collect()
    } else {
        im.to_rgb8().into_raw()
    };
    Ok((_37_73_73_37_37_37_37, _37_37_73, _37_73_37_37))
}

pub fn write_image(_73_73_73: Option<&str>, _37_73_73_37_37_37_37: &[u8], _37_37_73: usize, _37_73_37_37: usize) -> Result<(), Error> {
    use image::{ExtendedColorType::Rgb8, ImageEncoder, codecs::png::PngEncoder};
    let (_37_37_73, _37_73_37_37) = (_37_37_73 as u32, _37_73_37_37 as u32);
    match _73_73_73 {
        Some(_73_73) => image::save_buffer(_73_73, _37_73_73_37_37_37_37, _37_37_73, _37_73_37_37, Rgb8)?,
        None => PngEncoder::new(std::io::stdout().lock()).write_image(_37_73_73_37_37_37_37, _37_37_73, _37_73_37_37, Rgb8)?,
    }
    Ok(())
}
}
