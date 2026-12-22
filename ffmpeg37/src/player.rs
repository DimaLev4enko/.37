//! Плеєр: один для вікна і для термінала. Годинник - звук; якщо відео не встигає, чекаємо на нього.

use crate::media::{Doc, Frames, Info, Sound, What};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use f37::Error;
use std::collections::{BTreeMap, VecDeque};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// Звук у пам'яті програми: стерео f32, частота пристрою.
#[derive(Default)]
struct Ring {
    q: VecDeque<[f32; 2]>,
    /// Джерело закінчилось: далі тиша, але годинник іде.
    over: bool,
    /// Скільки семплів уже пішло в колонки.
    played: u64,
    hold: bool,
}

impl Ring {
    fn next(&mut self) -> [f32; 2] {
        if self.hold {
            return [0.0; 2];
        }
        match self.q.pop_front() {
            Some(s) => {
                self.played += 1;
                s
            }
            None => {
                self.played += self.over as u64;
                [0.0; 2]
            }
        }
    }
}

type Shared = Arc<(Mutex<Ring>, Condvar)>;
type FrameMap = Arc<(Mutex<BTreeMap<usize, Vec<u8>>>, Condvar)>;

/// Одне безперервне програвання; перемотка створює нове.
struct Session {
    stop: Arc<AtomicBool>,
    /// ffmpeg віддав усі кадри (їх буває менше, ніж обіцяє тривалість).
    over: Arc<AtomicBool>,
    ring: Shared,
    frames: FrameMap,
    from: f64,
    _stream: Option<cpal::Stream>,
    rate: u32,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        self.ring.1.notify_all();
        self.frames.1.notify_all();
    }
}

pub struct Player {
    path: PathBuf,
    info: Info,
    doc: Option<Arc<Doc>>,
    /// Яка доріжка звучить (номер у `Info::tracks`).
    track: usize,
    /// Розмір кадрів, які віддаємо.
    pub w: usize,
    pub h: usize,
    session: Option<Session>,
    paused: bool,
    shown: Option<usize>,
    volume: f32,
}

/// Вписує w×h у межі, парні розміри.
pub fn fit(w: usize, h: usize, mw: usize, mh: usize) -> (usize, usize) {
    let k = (mw as f64 / w as f64).min(mh as f64 / h as f64).min(1.0);
    let f = |v: usize| (((v as f64 * k) as usize) & !1).max(2);
    (f(w), f(h))
}

struct Pipe(Child);
impl Drop for Pipe {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Скільки кадрів готуємо наперед.
const AHEAD: usize = 110;

impl Player {
    /// `max` - межа розміру кадрів. Стоїть на паузі, поки не викликати `play`.
    pub fn new(path: &Path, info: &Info, doc: Option<Arc<Doc>>, max: (usize, usize)) -> Player {
        let (w, h) = if info.what == What::Video { fit(info.w, info.h, max.0, max.1) } else { (0, 0) };
        let mut p = Player {
            path: path.into(),
            info: info.clone(),
            doc,
            track: 0,
            w,
            h,
            session: None,
            paused: true,
            shown: None,
            volume: 1.0,
        };
        p.seek(0.0);
        p
    }

    pub fn paused(&self) -> bool {
        self.paused
    }
    pub fn pos(&self) -> f64 {
        let Some(s) = &self.session else { return 0.0 };
        (s.from + s.ring.0.lock().unwrap().played as f64 / s.rate as f64).min(self.info.secs)
    }
    pub fn ended(&self) -> bool {
        self.pos() >= self.info.secs - 1e-3
    }
    pub fn toggle(&mut self) {
        if self.paused && self.ended() {
            self.seek(0.0);
        }
        self.paused = !self.paused;
    }

    pub fn track(&self) -> usize {
        self.track
    }
    /// Інша доріжка з того самого місця.
    pub fn set_track(&mut self, n: usize) {
        if n != self.track && n < self.info.tracks.len() {
            let t = self.pos();
            if let Some(v) = self.doc.as_ref().and_then(|d| d.voices().get(self.track)) {
                v.forget();
            }
            self.track = n;
            self.seek(t);
        }
    }

    pub fn seek(&mut self, t: f64) {
        let t = t.clamp(0.0, (self.info.secs - 0.05).max(0.0));
        self.session = None;
        self.shown = None;
        let stop = Arc::new(AtomicBool::new(false));
        let over = Arc::new(AtomicBool::new(false));
        let ring: Shared = Arc::new((Mutex::new(Ring { hold: true, over: self.info.tracks.is_empty(), ..Default::default() }), Condvar::new()));
        let frames: FrameMap = Default::default();
        let (stream, rate) = if !self.info.tracks.is_empty() { speaker(&ring, self.volume) } else { None }.map_or((None, 48000), |(s, r)| (Some(s), r));
        if stream.is_none() {
            silent_clock(ring.clone(), stop.clone(), rate);
        }
        if !self.info.tracks.is_empty() {
            self.feed_sound(t, rate, ring.clone(), stop.clone());
        }
        if self.info.what == What::Video {
            self.feed_frames(t, frames.clone(), stop.clone(), over.clone());
        }
        self.session = Some(Session { stop, over, ring, frames, from: t, _stream: stream, rate });
    }

    fn feed_sound(&self, t: f64, rate: u32, ring: Shared, stop: Arc<AtomicBool>) {
        // Не більше двох секунд наперед.
        let push = move |s: &[[f32; 2]]| -> bool {
            let mut r = ring.0.lock().unwrap();
            while r.q.len() > rate as usize * 2 && !stop.load(Relaxed) {
                r = ring.1.wait_timeout(r, Duration::from_millis(100)).unwrap().0;
            }
            r.q.extend(s);
            r.over = s.is_empty();
            !stop.load(Relaxed)
        };
        let (doc, path, track) = (self.doc.clone(), self.path.clone(), self.track);
        let stream = self.info.tracks[track].stream;
        std::thread::spawn(move || {
            if let Some(doc) = doc {
                // Синтез на льоту: рівно той шматок, що зараз піде в колонки.
                let Some(Ok(s)) = doc.voices().get(track).map(|v| v.sound()) else {
                    push(&[]);
                    return;
                };
                let (nch, step) = (s.channels(), s.sr() as f64 / rate as f64);
                let mut i = (t * rate as f64) as usize;
                const N: usize = 8192;
                loop {
                    let first = (i as f64 * step) as usize;
                    let src: Vec<[f32; 2]> =
                        s.block(first, (N as f64 * step) as usize + 3).chunks(nch).map(two).collect();
                    let part: Vec<[f32; 2]> = (i..i + N)
                        .map_while(|i| {
                            let x = i as f64 * step;
                            let (k, f) = (x as usize - first, x.fract() as f32);
                            let (a, b) = (src.get(k)?, src.get(k + 1)?);
                            Some([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f])
                        })
                        .collect();
                    i += part.len();
                    if !push(&part) || part.is_empty() {
                        break;
                    }
                }
                return;
            }
            let child = Command::new("ffmpeg")
                .args(["-v", "error", "-ss", &format!("{t:.3}"), "-i"])
                .arg(&path)
                .args(["-map", &format!("0:a:{stream}"), "-ac", "2", "-ar", &rate.to_string()])
                .args(["-af", "aresample=async=1:first_pts=0", "-f", "f32le", "-"])
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .stdout(Stdio::piped())
                .spawn();
            if let Ok(c) = child {
                let mut c = Pipe(c);
                let mut b = vec![0u8; 8 * 4096];
                let out = c.0.stdout.as_mut().unwrap();
                let mut have = 0;
                while let Ok(n @ 1..) = out.read(&mut b[have..]) {
                    have += n;
                    let whole = have / 8 * 8;
                    let f = |c: &[u8]| f32::from_le_bytes(c.try_into().unwrap());
                    let s: Vec<[f32; 2]> = b[..whole].chunks_exact(8).map(|c| [f(&c[..4]), f(&c[4..])]).collect();
                    b.copy_within(whole..have, 0);
                    have -= whole;
                    if !s.is_empty() && !push(&s) {
                        return;
                    }
                }
            }
            push(&[]);
        });
    }

    fn feed_frames(&self, t: f64, frames: FrameMap, stop: Arc<AtomicBool>, over: Arc<AtomicBool>) {
        let (w, h, fps) = (self.w, self.h, self.info.fps);
        let first = (t * self.info.fps_f()) as usize;
        let Some(doc) = self.doc.clone() else {
            let path = self.path.clone();
            std::thread::spawn(move || {
                let Ok(src) = Frames::open(&path, first as f64 * fps.1 as f64 / fps.0 as f64, w, h, fps) else {
                    over.store(true, Relaxed);
                    return;
                };
                for (i, f) in src.enumerate() {
                    let mut m = frames.0.lock().unwrap();
                    while m.len() > 40 && !stop.load(Relaxed) {
                        m = frames.1.wait_timeout(m, Duration::from_millis(100)).unwrap().0;
                    }
                    if stop.load(Relaxed) {
                        return;
                    }
                    m.insert(first + i, f);
                }
                over.store(true, Relaxed);
            });
            return;
        };
        let Doc::Video(video, _) = &*doc else { return };
        // Кілька шматків готуються одночасно: розпаковка шматка однопотокова.
        let next = Arc::new(AtomicUsize::new(video.segment_of(first)));
        for _ in 0..3 {
            let (doc, next, frames, stop) = (doc.clone(), next.clone(), frames.clone(), stop.clone());
            std::thread::spawn(move || {
                let Doc::Video(video, _) = &*doc else { return };
                loop {
                    let s = next.fetch_add(1, Relaxed);
                    if s >= video.segments() || stop.load(Relaxed) {
                        return;
                    }
                    let from = video.starts[s];
                    let at = std::cell::Cell::new(from);
                    let mut put = |f: Vec<u8>| {
                        let mut m = frames.0.lock().unwrap();
                        // Не далі ніж на сотню кадрів від того, що на екрані; та перший шматок чекати не може.
                        while !stop.load(Relaxed) && m.keys().next().is_some_and(|&k| at.get() > k + AHEAD) {
                            m = frames.1.wait_timeout(m, Duration::from_millis(100)).unwrap().0;
                        }
                        if at.get() >= first {
                            m.insert(at.get(), f);
                        }
                        at.set(at.get() + 1);
                        !stop.load(Relaxed)
                    };
                    if video.play(s, w, h, &mut put).is_err() {
                        while at.get() < video.starts[s + 1] && put(vec![0; w * h * 3]) {}
                    }
                }
            });
        }
    }

    /// Викликати часто. Новий кадр, якщо час його показати; заодно керує паузою.
    pub fn tick(&mut self) -> Option<Vec<u8>> {
        if !self.paused && self.ended() {
            self.paused = true;
        }
        let pos = self.pos();
        let s = self.session.as_ref()?;
        let mut out = None;
        let mut wait = false;
        if self.info.what == What::Video {
            let total = (self.info.secs * self.info.fps_f()).round() as usize;
            let want = (pos * self.info.fps_f() + 1e-6) as usize;
            let mut m = s.frames.0.lock().unwrap();
            // Лише кадр, чий час уже настав: шматки готуються не по черзі, і забрати пізніший наперед не можна.
            let pick = m.range(..=want).next_back().map(|k| *k.0);
            if let Some(k) = pick {
                let later = m.split_off(&(k + 1));
                out = m.remove(&k);
                *m = later;
                self.shown = Some(k);
                s.frames.1.notify_all();
            }
            // Кадру на цей час ще нема: чекаємо, а не перескакуємо.
            let late = self.shown.is_none_or(|k| k < want && k + 1 < total);
            wait = pick.is_none() && late && !s.over.load(Relaxed);
        }
        let mut r = s.ring.0.lock().unwrap();
        r.hold = self.paused || wait || (r.q.is_empty() && !r.over);
        s.ring.1.notify_all();
        out
    }
}

/// Колонки. None - пристрою нема.
fn speaker(ring: &Shared, volume: f32) -> Option<(cpal::Stream, u32)> {
    let dev = cpal::default_host().default_output_device()?;
    let cfg = dev.default_output_config().ok()?;
    let (rate, ch) = (cfg.sample_rate().0, cfg.channels() as usize);
    let ring = ring.clone();
    let stream = dev
        .build_output_stream(
            &cfg.into(),
            move |out: &mut [f32], _| {
                let mut r = ring.0.lock().unwrap();
                for f in out.chunks_mut(ch) {
                    let s = r.next();
                    f.iter_mut().enumerate().for_each(|(i, o)| *o = if i < 2 { s[i] * volume } else { 0.0 });
                }
                ring.1.notify_all();
            },
            |_| {},
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some((stream, rate))
}

/// Годинник, коли звуку або колонок нема: з'їдає семпли з тією ж швидкістю.
fn silent_clock(ring: Shared, stop: Arc<AtomicBool>, rate: u32) {
    std::thread::spawn(move || {
        let t0 = std::time::Instant::now();
        let mut done = 0u64;
        while !stop.load(Relaxed) {
            std::thread::sleep(Duration::from_millis(5));
            let now = (t0.elapsed().as_secs_f64() * rate as f64) as u64;
            let mut r = ring.0.lock().unwrap();
            (done..now).for_each(|_| {
                r.next();
            });
            done = now;
            ring.1.notify_all();
        }
    });
}

/// Будь-яка кількість каналів -> ліве і праве вухо.
fn two(c: &[f32]) -> [f32; 2] {
    const H: f32 = std::f32::consts::FRAC_1_SQRT_2;
    match *c {
        [m] => [m, m],
        [l, r] => [l, r],
        // л п центр бас тил-л тил-п [бік-л бік-п]; трохи тихіше, щоб сума не хрипіла
        [l, r, m, _, bl, br, ref side @ ..] => {
            let s = |i: usize| side.get(i).copied().unwrap_or(0.0);
            [0.7 * (l + H * (m + bl + s(0))), 0.7 * (r + H * (m + br + s(1)))]
        }
        _ => [c.iter().sum::<f32>() / c.len().max(1) as f32; 2],
    }
}

/// Обриси гучності 0..1 для малюнка звуку, `n` стовпчиків.
pub fn shape(path: &Path, doc: Option<&Doc>, n: usize) -> Result<Vec<f32>, Error> {
    let own;
    let x: &[f32] = match doc.and_then(|d| d.voices().first()).map(|v| v.sound()).transpose()?.as_deref() {
        Some(Sound::Synth(s)) => return Ok(s.envelope(n)),
        Some(Sound::Pcm(x, _)) => {
            own = x.clone();
            &own
        }
        None => {
            let out = Command::new("ffmpeg")
                .args(["-v", "error", "-i"])
                .arg(path)
                .args(["-vn", "-ac", "1", "-ar", "8000", "-f", "f32le", "-"])
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()?;
            own = out.stdout.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect::<Vec<_>>();
            &own
        }
    };
    let step = x.len().div_ceil(n).max(1);
    let mut v: Vec<f32> = x.chunks(step).map(|c| (c.iter().map(|s| s * s).sum::<f32>() / c.len() as f32).sqrt()).collect();
    let top = v.iter().cloned().fold(1e-6, f32::max);
    v.iter_mut().for_each(|s| *s /= top);
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Програє весь .37 без колонок і звіряє, що кадри йдуть по порядку й не губляться.
    #[test]
    fn plays_every_frame_in_order() {
        let (w, h, n) = (64usize, 48usize, 90usize);
        let mut e = f37::video::Encoder::new(w, h, (30, 1), 60.0, false);
        // яскравість кадру - це його номер
        (0..n).for_each(|i| e.push(vec![(20 + i * 2) as u8; w * h * 3]));
        let path = std::env::temp_dir().join(format!("ffmpeg37-test-{}.37", std::process::id()));
        std::fs::write(&path, e.finish(&[]).unwrap().0).unwrap();
        let (info, doc) = crate::media::open37(&path).unwrap();
        assert!((info.secs - 3.0).abs() < 1e-6 && info.tracks.is_empty());
        let mut p = Player::new(&path, &info, Some(Arc::new(doc)), (w, h));
        p.toggle();
        let (mut seen, t0) = (vec![], std::time::Instant::now());
        while !p.paused() && t0.elapsed().as_secs() < 20 {
            if let Some(f) = p.tick() {
                seen.push((f[0] as i32 - 20) / 2);
            }
            std::thread::sleep(Duration::from_millis(4));
        }
        std::fs::remove_file(&path).unwrap();
        assert!(p.ended(), "не дійшло до кінця: {:.2} с", p.pos());
        assert!(seen.windows(2).all(|w| w[0] <= w[1] + 1), "кадри навперемін: {seen:?}");
        assert!(seen.len() > n * 8 / 10, "показано лише {} з {n}", seen.len());
        p.seek(1.5);
        assert!((p.pos() - 1.5).abs() < 0.01);
    }

    /// Перший шматок важкий, решта легкі й готові раніше: програвання не має стати.
    #[test]
    fn late_first_segment_does_not_stall() {
        let (w, h) = (320usize, 240usize);
        let mut e = f37::video::Encoder::new(w, h, (30, 1), 90.0, false);
        let mut r = 37u32;
        for i in 0..80 {
            let noise = |_| {
                r = r.wrapping_mul(1664525).wrapping_add(1013904223);
                (r >> 24) as u8
            };
            e.push(if i < 37 { (0..w * h * 3).map(noise).collect() } else { vec![90; w * h * 3] });
        }
        let path = std::env::temp_dir().join(format!("ffmpeg37-late-{}.37", std::process::id()));
        std::fs::write(&path, e.finish(&[]).unwrap().0).unwrap();
        let (info, doc) = crate::media::open37(&path).unwrap();
        let mut p = Player::new(&path, &info, Some(Arc::new(doc)), (w, h));
        p.toggle();
        let t0 = std::time::Instant::now();
        while !p.paused() && t0.elapsed().as_secs() < 20 {
            p.tick();
            std::thread::sleep(Duration::from_millis(4));
        }
        std::fs::remove_file(&path).unwrap();
        assert!(p.ended(), "стало на {:.2} с", p.pos());
    }
}
