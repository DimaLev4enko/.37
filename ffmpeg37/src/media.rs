//! Що за файл і як його перетворити у .37. Звичайне читає ffmpeg, .37 - бібліотека f37.

use f37::Error;
use f37::audio::{AudioConsts, analysis};
use f37::consts::ConstCompiler;
use f37::expr::Program;
use f37::header::{CODEC_AUDIO_SMS, CODEC_IMAGE_COS, Header, Kind};
use f37::image::Image;
use f37::video::Encoder;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Audio,
    Photo,
    Video,
}

impl What {
    pub fn name(self) -> &'static str {
        match self {
            What::Audio => "звук",
            What::Photo => "фото",
            What::Video => "відео",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Info {
    pub what: What,
    /// Уже .37
    pub is37: bool,
    pub w: usize,
    pub h: usize,
    pub fps: (i64, i64),
    pub secs: f64,
    pub sound: bool,
    pub bytes: u64,
}

impl Info {
    pub fn fps_f(&self) -> f64 {
        self.fps.0 as f64 / self.fps.1 as f64
    }
    pub fn line(&self) -> String {
        let mut s = format!("{}{}", if self.is37 { ".37, " } else { "" }, self.what.name());
        if self.what != What::Audio {
            s += &format!(", {}×{}", self.w, self.h);
        }
        if self.what == What::Video {
            s += &format!(", {:.0} кадрів/с{}", self.fps_f(), if self.sound { "" } else { ", без звуку" });
        }
        if self.what != What::Photo {
            s += &format!(", {}", clock(self.secs));
        }
        s + &format!(", {}", size(self.bytes))
    }
}

pub fn clock(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

pub fn size(b: u64) -> String {
    match b {
        0..1000 => format!("{b} Б"),
        1000..1_000_000 => format!("{:.0} КБ", b as f64 / 1e3),
        _ => format!("{:.1} МБ", b as f64 / 1e6).replace('.', ","),
    }
}

pub fn is37(path: &Path) -> bool {
    let mut b = [0u8; 8];
    std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut b)).is_ok() && b == f37::header::MAGIC
}

/// Чи схоже на медіа за розширенням (для списків файлів).
pub fn looks_media(path: &Path) -> bool {
    let e = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    const ALL: &str = " 37 jpg jpeg png webp gif bmp tif tiff avif heic mp3 wav flac ogg opus m4a aac wma mp4 mkv webm mov avi m4v ts mpg mpeg y4m 3gp flv wmv ";
    !e.is_empty() && ALL.contains(&format!(" {e} "))
}

fn tool(name: &str) -> Command {
    let mut c = Command::new(name);
    c.stdin(Stdio::null()).stderr(Stdio::null());
    c
}

/// Звичайний (не .37) файл.
pub fn probe(path: &Path) -> Result<Info, Error> {
    let bytes = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?.len();
    let out = tool("ffprobe")
        .args(["-v", "error", "-show_entries"])
        .arg("format=duration,format_name:stream=codec_type,width,height,avg_frame_rate,r_frame_rate,duration:stream_side_data=rotation:stream_disposition=attached_pic")
        .args(["-of", "default=nw=0"])
        .arg(path)
        .output()
        .map_err(|e| format!("не вдалося запустити ffprobe: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut i = Info { what: What::Audio, is37: false, w: 0, h: 0, fps: (25, 1), secs: 0.0, sound: false, bytes };
    let (mut video, mut turned, mut format) = (false, false, String::new());
    for block in text.split("[/STREAM]") {
        let get = |k: &str| block.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('='));
        let num = |k: &str| get(k).and_then(|v| v.parse::<f64>().ok());
        if let Some(d) = num("duration") {
            i.secs = i.secs.max(d);
        }
        if let Some(f) = get("format_name") {
            format = f.to_string();
        }
        match get("codec_type") {
            Some("audio") => i.sound = true,
            // Обкладинка пісні - теж «відео», її не беремо.
            Some("video") if !video && get("DISPOSITION:attached_pic") != Some("1") => {
                video = true;
                (i.w, i.h) = (num("width").unwrap_or(0.0) as usize, num("height").unwrap_or(0.0) as usize);
                turned = num("rotation").is_some_and(|r| (r.abs() as i64) % 180 == 90);
                let rate = |k| {
                    let (a, b) = get(k)?.split_once('/')?;
                    let (a, b): (i64, i64) = (a.parse().ok()?, b.parse().ok()?);
                    (a > 0 && b > 0 && (1.0..=240.0).contains(&(a as f64 / b as f64))).then_some((a, b))
                };
                i.fps = rate("avg_frame_rate").or(rate("r_frame_rate")).unwrap_or((25, 1));
            }
            _ => {}
        }
    }
    if turned {
        std::mem::swap(&mut i.w, &mut i.h);
    }
    let still = format.contains("image2") || format.ends_with("_pipe");
    i.what = match (video, i.sound) {
        (true, _) if still || f37::io::is_image(path) => What::Photo,
        (true, _) => What::Video,
        (false, true) => What::Audio,
        _ => return Err(format!("{}: це не відео, не фото і не звук", path.display()).into()),
    };
    Ok(i)
}

/// Прочитаний .37.
pub enum Doc {
    Sound(Vec<f32>, u32),
    Photo(Image),
    Video { video: f37::video::Video, sound: Option<Track> },
}

/// Звук відео: синуси рахуються у хвилю один раз, коли вперше знадобились.
pub struct Track {
    audio: f37::audio::Audio,
    pub sr: u32,
    pcm: OnceLock<Vec<f32>>,
}

impl Track {
    pub fn pcm(&self) -> &[f32] {
        self.pcm.get_or_init(|| f37::audio::synth::render(&self.audio))
    }
}

pub fn open37(path: &Path) -> Result<(Info, Doc), Error> {
    let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (h, packed): (Header, _) = f37::read_data(&data)?;
    let mut i =
        Info { what: What::Audio, is37: true, w: 0, h: 0, fps: (25, 1), secs: 0.0, sound: true, bytes: data.len() as u64 };
    let doc = match h.kind {
        Kind::Image => {
            let im = Image::from_value(&f37::tokens::eval(&f37::read_tokens(&data)?.1)?)?;
            (i.what, i.w, i.h, i.sound) = (What::Photo, im.w, im.h, false);
            Doc::Photo(im)
        }
        Kind::Video => {
            let mut v = f37::video::Video::open(packed)?;
            (i.what, i.w, i.h, i.sound, i.secs) = (What::Video, v.w, v.h, v.audio.is_some(), v.seconds());
            i.fps = ((v.fps * 1000.0).round() as i64, 1000);
            let sound = v.audio.take().map(|audio| Track { sr: audio.sr, audio, pcm: OnceLock::new() });
            Doc::Video { video: v, sound }
        }
        _ => {
            let (pcm, sr) = f37::decode_pcm(&h, &f37::read_file(&data)?.1)?;
            i.secs = pcm.len() as f64 / sr as f64;
            Doc::Sound(pcm, sr)
        }
    };
    Ok((i, doc))
}

// ---------- труби ffmpeg ----------

/// Кадри rgb24 заданого розміру. Процес гине разом зі структурою.
pub struct Frames {
    child: Child,
    len: usize,
}

impl Frames {
    pub fn open(path: &Path, from: f64, w: usize, h: usize, fps: (i64, i64)) -> Result<Frames, Error> {
        let child = tool("ffmpeg")
            .args(["-v", "error", "-ss", &format!("{from:.3}"), "-i"])
            .arg(path)
            .args(["-map", "0:v:0", "-an", "-sn", "-vf", &format!("fps={}/{},scale={w}:{h}:flags=area", fps.0, fps.1)])
            .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("не вдалося запустити ffmpeg: {e}"))?;
        Ok(Frames { child, len: w * h * 3 })
    }
}

impl Iterator for Frames {
    type Item = Vec<u8>;
    fn next(&mut self) -> Option<Vec<u8>> {
        let mut b = vec![0u8; self.len];
        self.child.stdout.as_mut()?.read_exact(&mut b).ok()?;
        Some(b)
    }
}

impl Drop for Frames {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Фото будь-якого формату: крейт image, а чого він не вміє - ffmpeg.
pub fn read_photo(path: &Path, info: &Info) -> Result<(Vec<u8>, usize, usize), Error> {
    if f37::io::is_image(path) {
        return f37::io::read_image(path);
    }
    let rgb = Frames::open(path, 0.0, info.w, info.h, (25, 1))?.next().ok_or("ffmpeg не зміг прочитати фото")?;
    Ok((rgb, info.w, info.h))
}

// ---------- у .37 ----------

#[derive(Clone, Debug)]
pub struct Opts {
    /// None - звична для цього виду: фото 75, відео 50.
    pub quality: Option<f64>,
    /// Найбільша висота відео; 0 - як є.
    pub height: usize,
    /// Ловити рух камери.
    pub motion: bool,
    /// Взяти лише стільки секунд.
    pub seconds: Option<f64>,
}

impl Default for Opts {
    fn default() -> Self {
        Opts { quality: None, height: 0, motion: true, seconds: None }
    }
}

pub fn default_quality(w: What) -> f64 {
    if w == What::Photo { 75.0 } else { 50.0 }
}

/// `пісня.mp3` -> `пісня.37`; зайняті імена не чіпає: `пісня-2.37`.
pub fn default_out(input: &Path) -> PathBuf {
    let stem = input.file_stem().and_then(|s| s.to_str()).unwrap_or("без назви").to_string();
    let named = |s: String| input.with_file_name(s + ".37");
    let first = named(stem.clone());
    if !first.exists() {
        return first;
    }
    (2..).map(|k| named(format!("{stem}-{k}"))).find(|p| !p.exists()).unwrap()
}

fn encode_sound(path: &Path, secs: Option<f64>) -> Result<(Program, f64), Error> {
    let (mut x, sr) = f37::io::read_audio(path)?;
    if let Some(s) = secs {
        x.truncate((s * sr as f64) as usize);
    }
    if x.is_empty() {
        return Err("у файлі немає звуку".into());
    }
    let consts = AudioConsts::default();
    let a = analysis::analyze(&x, sr, &analysis::Opts::default(), &consts);
    Ok((a.to_program(&mut ConstCompiler::default(), &consts), x.len() as f64 / sr as f64))
}

/// Перетворює у .37. `progress` отримує частку 0..1. Повертає короткий підсумок.
pub fn convert(
    input: &Path,
    out: &Path,
    o: &Opts,
    stop: &AtomicBool,
    progress: &mut dyn FnMut(f64),
) -> Result<String, Error> {
    if is37(input) {
        return Err("це вже .37. Краще не буває, а назад нема куди".into());
    }
    if !out.extension().is_some_and(|e| e == "37") {
        return Err("вихідний файл має бути .37, інших форматів ця програма не визнає".into());
    }
    let same = |a: &Path, b: &Path| a.canonicalize().ok().is_some_and(|a| b.canonicalize().is_ok_and(|b| a == b));
    if same(input, out) {
        return Err("вхід і вихід - той самий файл".into());
    }
    let info = probe(input)?;
    let quality = o.quality.unwrap_or(default_quality(info.what)).clamp(1.0, 100.0);
    let t0 = std::time::Instant::now();
    progress(0.0);
    let (bytes, more) = match info.what {
        What::Photo => {
            let (rgb, w, h) = read_photo(input, &info)?;
            let im = Image::analyze(&rgb, w, h, quality);
            let mut wr = f37::tokens::Writer::default();
            im.write(&mut wr);
            progress(0.5);
            let b = f37::write_tokens(Kind::Image, CODEC_IMAGE_COS, &wr.out);
            (b, format!("хвиль {}", im.waves().iter().sum::<usize>()))
        }
        What::Audio => {
            let (p, secs) = encode_sound(input, o.seconds)?;
            progress(0.7);
            (f37::write_file(Kind::Audio, CODEC_AUDIO_SMS, &p), clock(secs))
        }
        What::Video => {
            let (mut w, mut h) = (info.w, info.h);
            if o.height > 0 && h > o.height {
                (w, h) = ((w * o.height).div_ceil(h), o.height);
            }
            let secs = o.seconds.map_or(info.secs, |s| s.min(info.secs)).max(1e-3);
            let limit = o.seconds.map_or(usize::MAX, |s| (s * info.fps_f()).ceil() as usize);
            let mut enc = Encoder::new(w, h, info.fps, quality, o.motion);
            for f in Frames::open(input, 0.0, w, h, info.fps)?.take(limit) {
                if stop.load(Ordering::Relaxed) {
                    return Err("зупинено".into());
                }
                enc.push(f);
                progress((enc.count as f64 / info.fps_f() / secs).min(1.0) * 0.9);
            }
            if enc.count == 0 {
                return Err("ffmpeg не дав жодного кадру".into());
            }
            let count = enc.count;
            let sound = if info.sound { Some(encode_sound(input, Some(secs))?.0) } else { None };
            progress(0.95);
            let (b, waves, moved) = enc.finish(sound.as_ref());
            (b, format!("{w}×{h}, кадрів {count}, хвиль {waves}, за камерою їхало {} шматків з {}", moved.0, moved.1))
        }
    };
    if stop.load(Ordering::Relaxed) {
        return Err("зупинено".into());
    }
    // Спершу поруч, потім перейменувати: недописаний файл ніколи не лежить під справжнім іменем.
    let tmp = out.with_extension("37.part");
    std::fs::write(&tmp, &bytes).and_then(|_| std::fs::rename(&tmp, out)).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", out.display())
    })?;
    progress(1.0);
    let n = bytes.len() as u64;
    Ok(format!("{} -> {}, {more}, {:.1} с роботи", size(info.bytes), size(n), t0.elapsed().as_secs_f64()))
}

/// Будь-який файл: опис і, якщо це .37, вміст.
pub fn open(path: &Path) -> Result<(Info, Option<Doc>), Error> {
    if is37(path) { open37(path).map(|(i, d)| (i, Some(d))) } else { Ok((probe(path)?, None)) }
}

/// Фото у межах max (для показу).
pub fn show_photo(path: &Path, info: &Info, doc: Option<&Doc>, max: (usize, usize)) -> Result<(Vec<u8>, usize, usize), Error> {
    let (w, h) = crate::player::fit(info.w, info.h, max.0, max.1);
    if let Some(Doc::Photo(im)) = doc {
        return Ok((im.render(w, h), w, h));
    }
    let (rgb, sw, sh) = read_photo(path, info)?;
    let (w, h) = crate::player::fit(sw, sh, max.0, max.1);
    if (w, h) == (sw, sh) {
        return Ok((rgb, w, h));
    }
    // Середнє по площі: просто й без драбинок.
    let mut out = vec![0u8; w * h * 3];
    for y in 0..h {
        let (y0, y1) = (y * sh / h, ((y + 1) * sh / h).max(y * sh / h + 1));
        for x in 0..w {
            let (x0, x1) = (x * sw / w, ((x + 1) * sw / w).max(x * sw / w + 1));
            for c in 0..3 {
                let s: u32 = (y0..y1).flat_map(|yy| (x0..x1).map(move |xx| (yy * sw + xx) * 3 + c)).map(|i| rgb[i] as u32).sum();
                out[(y * w + x) * 3 + c] = (s / ((y1 - y0) * (x1 - x0)) as u32) as u8;
            }
        }
    }
    Ok((out, w, h))
}
