//! Відео. Корінь: `video(W, H, кадрів/с, [шматки], звук)`. Звук - `[доріжки]` (див. `audio::track`);
//! у файлах до 2026-12-24 - просто `audio(...)`. Кожен шматок - окрема частина `pack`, тож довге відео
//! читається по шматку, а не все одразу.
//!
//! Шматки бувають двох видів. Нинішній описано у `flow`. Старий (файли до 2026-12-24, лише читання):
//! хвилі через увесь кадр і в часі. Зміна посеред такого шматка просвічувала до і після себе, тому його замінено.
//!
//! Старий шматок (до 37 кадрів) = `[N, cumsum[Δx], cumsum[Δy], [світло, синява, червоність]]`.
//! Шар = `[δ, κ, [часові рівні]]`; рівень номер k (k півхвиль за шматок) - рядки, як у картинці.
//! Полотно більше за кадр, і кадр i - це вікно полотна зі зсувом (x[i], y[i]).
//!
//! полотно(x, y, t) = Σ n·δ·e^(κ·ρ)·cos(πux)·cos(πvy)·cos(πkt)·cᵤcᵥcₖ/√(W'·H'·N),
//! ρ = √((u/W')² + (v/H')² + (k/N)²).

use crate::Error;
use crate::audio::track::{self, Track};
use crate::eval::{EvalError, Value};
use crate::expr::{Op, T_END};
use crate::flow::{self, LONG, Picture};
use crate::header::{CODEC_VIDEO_FLOW, Kind};
use crate::image::dct::{self, Dct};
use crate::image::{DELTA_DEN, MAX_PIXELS, c0, to_rgb, to_ycc};
use crate::pack::{self, Word};
use crate::tokens::{self, Writer};
use rayon::prelude::*;

/// Кадрів у старому шматку, не більше.
const SEG: usize = 37;

type Rows = Vec<Vec<(u32, i32)>>;

struct Plane {
    delta: f64,
    kappa: f64,
    /// levels[k][v] = [(u, n)]
    levels: Vec<Rows>,
}

struct Segment {
    n: usize,
    x: Vec<i32>,
    y: Vec<i32>,
    planes: Vec<Plane>,
}

/// Відкрите відео: шматки лишаються стиснутими, поки їх не попросять.
pub struct Video {
    pub w: usize,
    pub h: usize,
    pub fps: f64,
    pub tracks: Vec<Track>,
    codec: u8,
    data: Vec<u8>,
    parts: Vec<std::ops::Range<usize>>,
    /// Перший кадр кожного шматка і загальна кількість наприкінці.
    pub starts: Vec<usize>,
}

fn step(u: usize, v: usize, k: usize, (w, h, n): (usize, usize, usize), delta: f64, kappa: f64) -> f64 {
    let (a, b, c) = (u as f64 / w as f64, v as f64 / h as f64, k as f64 / n as f64);
    delta * (kappa * (a * a + b * b + c * c).sqrt()).exp()
}

/// cos(πk(i+½)/n), [k][i]
fn time_table(n: usize) -> Vec<Vec<f32>> {
    let c = |k: usize, i: usize| (std::f64::consts::PI * k as f64 * (i as f64 + 0.5) / n as f64).cos() as f32;
    (0..n).map(|k| (0..n).map(|i| c(k, i)).collect()).collect()
}

// ---------- рух камери ----------

/// Яскравість кадру і її зменшені вдвічі копії.
struct Pyramid(Vec<(usize, usize, Vec<u8>)>);

impl Pyramid {
    fn new(rgb: &[u8], w: usize, h: usize) -> Pyramid {
        let y: Vec<u8> = rgb.par_chunks_exact(3).map(|p| to_ycc(p)[0] as u8).collect();
        let mut v = vec![(w, h, y)];
        while v.last().unwrap().0.min(v.last().unwrap().1) >= 64 {
            let (w, h, a) = v.last().unwrap();
            let (nw, nh) = (w / 2, h / 2);
            let at = |x: usize, y: usize| a[y * w + x] as u32;
            let b = (0..nw * nh)
                .map(|i| {
                    let (x, y) = (i % nw * 2, i / nw * 2);
                    ((at(x, y) + at(x + 1, y) + at(x, y + 1) + at(x + 1, y + 1) + 2) / 4) as u8
                })
                .collect();
            v.push((nw, nh, b));
        }
        Pyramid(v)
    }
}

/// Середня різниця, якщо `b(x, y) = a(x + dx, y + dy)`; рахується лише спільна частина.
fn diff((w, h, a): &(usize, usize, Vec<u8>), b: &[u8], dx: i32, dy: i32) -> f64 {
    let (wi, hi) = (*w as i32, *h as i32);
    let (x0, x1) = (0.max(-dx), wi.min(wi - dx));
    let (y0, y1) = (0.max(-dy), hi.min(hi - dy));
    if x1 - x0 < wi / 2 || y1 - y0 < hi / 2 {
        return f64::MAX;
    }
    let skip = (h / 270).max(1);
    let (mut s, mut n) = (0u64, 0u64);
    for y in (y0..y1).step_by(skip) {
        let ra = &a[((y + dy) * wi + x0 + dx) as usize..][..(x1 - x0) as usize];
        let rb = &b[(y * wi + x0) as usize..][..(x1 - x0) as usize];
        s += ra.iter().zip(rb).map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>() as u64;
        n += (x1 - x0) as u64;
    }
    s as f64 / n as f64
}

/// Зсув камери між сусідніми кадрами: від найменшої копії до повної.
fn camera(prev: &Pyramid, cur: &Pyramid) -> (i32, i32, f64) {
    let (mut bx, mut by, mut best) = (0, 0, f64::MAX);
    for l in (0..prev.0.len()).rev() {
        let top = l == prev.0.len() - 1;
        (bx, by) = (bx * 2, by * 2);
        let r = if top { 6 } else { 1 };
        let tries: Vec<(i32, i32)> =
            (-r..=r).flat_map(|y| (-r..=r).map(move |x| (x, y))).map(|(x, y)| (bx + x, by + y)).collect();
        let found = tries
            .par_iter()
            .map(|&(x, y)| (x, y, diff(&prev.0[l], &cur.0[l].2, x, y)))
            .min_by(|a, b| a.2.total_cmp(&b.2).then((a.0.abs() + a.1.abs()).cmp(&(b.0.abs() + b.1.abs()))))
            .unwrap();
        (bx, by, best) = found;
    }
    (bx, by, best)
}

// ---------- запис ----------

type Done = std::thread::JoinHandle<(Vec<u8>, usize)>;

pub struct Encoder {
    w: usize,
    h: usize,
    fps: (i64, i64),
    delta37: i64,
    motion: bool,
    frames: Vec<Picture>,
    /// Рух камери між сусідніми кадрами.
    moves: Vec<(i32, i32)>,
    prev: Option<Pyramid>,
    /// Звична різниця між сусідніми кадрами.
    usual: f64,
    /// Шматки незалежні: рахуються в кілька потоків, по черзі складаються в `packed`.
    busy: std::collections::VecDeque<Done>,
    most: usize,
    packed: Vec<u8>,
    segments: usize,
    waves: usize,
    pub count: usize,
}

/// Якість 1..100 -> крок хвиль, у 37-х частках.
fn step37(quality: f64) -> i64 {
    (10.0 * ((50.0 - quality.clamp(1.0, 100.0)) / 20.0).exp2() * DELTA_DEN as f64).round() as i64
}

impl Encoder {
    pub fn new(w: usize, h: usize, fps: (i64, i64), quality: f64, motion: bool) -> Encoder {
        // Кадри одного шматка важать w·h·1.5·73: усіх разом тримаємо до гігабайта.
        let fits = (1usize << 30) / (w * h * 3 / 2 * LONG).max(1);
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        Encoder {
            w, h, fps, motion,
            delta37: step37(quality),
            frames: vec![],
            moves: vec![],
            prev: None,
            usual: 10.0,
            busy: Default::default(),
            most: fits.clamp(2, cores),
            packed: vec![],
            segments: 0,
            waves: 0,
            count: 0,
        }
    }

    /// Черговий кадр RGB.
    pub fn push(&mut self, rgb: Vec<u8>) {
        assert_eq!(rgb.len(), self.w * self.h * 3);
        let pyr = Pyramid::new(&rgb, self.w, self.h);
        let mut mv = (0, 0);
        if let Some(prev) = &self.prev {
            let (x, y, d) = if self.motion { camera(prev, &pyr) } else { (0, 0, diff(&prev.0[0], &pyr.0[0].2, 0, 0)) };
            mv = (x, y);
            // Нова сцена: усе раптом інше, старий кадр не допоможе.
            let cut = d > 18.0 && d > 3.0 * self.usual;
            self.usual = 0.8 * self.usual + 0.2 * d;
            if cut || self.frames.len() == LONG {
                self.flush();
            }
        }
        self.moves.push(mv);
        self.frames.push(Picture::from_rgb(&rgb, self.w, self.h));
        self.prev = Some(pyr);
        self.count += 1;
    }

    fn flush(&mut self) {
        if self.frames.is_empty() {
            return;
        }
        let (f, m) = (std::mem::take(&mut self.frames), std::mem::take(&mut self.moves));
        let (d, motion) = (self.delta37, self.motion);
        self.busy.push_back(std::thread::spawn(move || flow::encode(&f, &m, d, motion)));
        self.segments += 1;
        while self.busy.len() >= self.most {
            self.collect();
        }
    }

    fn collect(&mut self) {
        if let Some(t) = self.busy.pop_front() {
            let (part, waves) = t.join().expect("кодер шматка впав");
            self.packed.extend(part);
            self.waves += waves;
        }
    }

    /// Готовий файл і кількість хвиль у ньому.
    pub fn finish(mut self, tracks: &[Track]) -> Result<(Vec<u8>, usize), Error> {
        self.flush();
        while !self.busy.is_empty() {
            self.collect();
        }
        let mut o = Writer::default();
        o.open();
        o.close();
        o.op(Op::Video);
        o.int(self.w as i64);
        o.int(self.h as i64);
        o.ratio(self.fps.0, self.fps.1);
        o.open();
        let mut data = pack::pack(&o.out);
        data.append(&mut self.packed);
        data.extend(track::write_list(&[T_END], tracks)?);
        Ok((crate::write_packed(Kind::Video, CODEC_VIDEO_FLOW, data), self.waves))
    }
}

// ---------- читання ----------

/// Слова шматка одне за одним.
pub(crate) struct Cursor {
    blocks: std::vec::IntoIter<(Vec<Word>, Vec<Vec<u8>>)>,
    words: std::vec::IntoIter<Word>,
    values: Vec<f64>,
    next: Option<Word>,
}

fn bad<T>(s: &str) -> Result<T, EvalError> {
    Err(EvalError(s.into()))
}

impl Cursor {
    pub(crate) fn ended(&self) -> bool {
        self.next.is_none()
    }
    pub(crate) fn new(part: &[u8]) -> Result<Cursor, EvalError> {
        let blocks = pack::unpack_words(part).ok_or(EvalError("шматок зіпсований".into()))?.into_iter();
        let mut c = Cursor { blocks, words: vec![].into_iter(), values: vec![], next: None };
        c.step()?;
        Ok(c)
    }
    /// Готує наступне слово; вирази нового блоку обчислює один раз.
    fn step(&mut self) -> Result<Option<Word>, EvalError> {
        let now = self.next;
        self.next = self.words.next();
        while self.next.is_none() {
            let Some((words, dict)) = self.blocks.next() else { break };
            self.values = dict.iter().map(|e| tokens::eval_item(e)).collect::<Result<_, _>>()?;
            self.words = words.into_iter();
            self.next = self.words.next();
        }
        Ok(now)
    }
    pub(crate) fn num(&mut self) -> Result<f64, EvalError> {
        let Some(Word::Item(i)) = self.next else { return bad("очікувалось число") };
        let v = self.values[i as usize];
        self.step()?;
        Ok(v)
    }
    pub(crate) fn int(&mut self, lo: f64, hi: f64) -> Result<i64, EvalError> {
        let x = self.num()?.round();
        if x >= lo && x <= hi { Ok(x as i64) } else { Err(EvalError(format!("дивне число у відео: {x}"))) }
    }
    pub(crate) fn expect(&mut self, w: Word) -> Result<(), EvalError> {
        if self.step()? == Some(w) { Ok(()) } else { bad("шматок відео не за правилами") }
    }
    /// `[` елементи `]`
    pub(crate) fn list(&mut self, mut f: impl FnMut(&mut Cursor) -> Result<(), EvalError>) -> Result<(), EvalError> {
        self.expect(Word::Open)?;
        while self.next.is_some_and(|w| w != Word::Close) {
            f(self)?;
        }
        self.expect(Word::Close)
    }
}

impl Segment {
    fn read(part: &[u8], w: usize, h: usize) -> Result<Segment, EvalError> {
        let mut c = Cursor::new(part)?;
        let c = &mut c;
        c.expect(Word::Open)?;
        let n = c.int(1.0, SEG as f64)? as usize;
        let path = |c: &mut Cursor, max: usize| -> Result<Vec<i32>, EvalError> {
            let mut op = Vec::new();
            crate::expr::emit_op(Op::Cumsum, &mut op);
            op.into_iter().try_for_each(|t| c.expect(Word::Raw(t)))?;
            let (mut v, mut at) = (vec![], 0i64);
            c.list(|c| {
                at += c.int(-1e6, 1e6)?;
                if at < 0 || at > max as i64 {
                    return bad("камера заїхала задалеко");
                }
                v.push(at as i32);
                Ok(())
            })?;
            if v.len() == n { Ok(v) } else { bad("шлях камери іншої довжини") }
        };
        let (x, y) = (path(c, w)?, path(c, h)?);
        let lw = w + *x.iter().max().unwrap() as usize;
        let lh = h + *y.iter().max().unwrap() as usize;
        let mut planes = Vec::new();
        c.list(|c| {
            c.expect(Word::Open)?;
            let (delta, kappa) = (c.num()?, c.num()?);
            let mut levels: Vec<Rows> = Vec::new();
            c.list(|c| {
                let mut rows: Rows = Vec::new();
                c.list(|c| {
                    let (mut row, mut next) = (Vec::new(), 0i64);
                    c.list(|c| {
                        let u = next + c.int(0.0, lw as f64)?;
                        if u >= lw as i64 {
                            return bad("хвиля за межами ширини");
                        }
                        next = u + 1;
                        row.push((u as u32, c.int(-1e9, 1e9)? as i32));
                        Ok(())
                    })?;
                    row.shrink_to_fit();
                    rows.push(row);
                    if rows.len() > lh { bad("хвиль униз більше, ніж рядків") } else { Ok(()) }
                })?;
                levels.push(rows);
                if levels.len() > n { bad("хвиль у часі більше, ніж кадрів") } else { Ok(()) }
            })?;
            planes.push(Plane { delta, kappa, levels });
            c.expect(Word::Close)
        })?;
        c.expect(Word::Close)?;
        if planes.len() != 3 || c.next.is_some() {
            return bad("у шматка відео 3 шари");
        }
        Ok(Segment { n, x, y, planes })
    }
}

/// Скільки кадрів у шматку: друге слово першого блоку, решту не чіпаємо.
fn peek_len(part: &[u8]) -> Result<usize, EvalError> {
    let v = pack::first_item(part, 1).ok_or(EvalError("шматок зіпсований".into()))?;
    let n = tokens::eval_item(&v)?;
    if (1.0..=LONG as f64).contains(&n) { Ok(n as usize) } else { bad("дивна кількість кадрів") }
}

impl Video {
    /// `codec` - із заголовка, `data` - стиснуті дані з `read_data`.
    pub fn open(codec: u8, data: &[u8]) -> Result<Video, Error> {
        let parts = pack::parts(data).ok_or("блоки обірвані")?;
        // Шматки тривають до частини, що починається з `]`.
        let mut mid = 1;
        while !pack::starts_with_close(&data[parts.get(mid).ok_or("у відео мало частин")?.clone()]).ok_or("частина зіпсована")? {
            mid += 1;
        }
        let (first, segs) = (&parts[0], &parts[1..mid]);
        // Формула без шматків: голова + хвіст.
        let mut nib = pack::unpack(&data[first.clone()]).ok_or("голова зіпсована")?;
        nib.extend(pack::unpack(&data[parts[mid].clone()]).ok_or("хвіст зіпсований")?);
        let list = match &parts[mid + 1..] {
            [] => None,
            [tracks @ .., _] => {
                nib.push(T_END);
                Some(track::read_list(data, tracks)?)
            }
        };
        let v = tokens::eval(&nib)?;
        let Value::Tagged(Op::Video, a) = &v else { return Err("корінь не video(...)".into()) };
        let (w, h, fps) = (a[0].num()?, a[1].num()?, a[2].num()?);
        if !((1.0..=1e5).contains(&w) && (1.0..=1e5).contains(&h) && (0.01..=1000.0).contains(&fps))
            || w * h * SEG as f64 > MAX_PIXELS as f64 * 4.0
        {
            return Err("завелике відео або дивна швидкість".into());
        }
        if !a[3].list()?.is_empty() || segs.is_empty() {
            return Err("шматки відео лежать не окремо".into());
        }
        let tracks = match list {
            Some(t) => t,
            None => track::from_value(&a[4])?,
        };
        let mut v = Video {
            w: w.round() as usize,
            h: h.round() as usize,
            fps,
            tracks,
            codec,
            data: data[..parts[mid].start].to_vec(),
            parts: segs.to_vec(),
            starts: vec![0],
        };
        let counts: Vec<usize> = v.parts.par_iter().map(|p| peek_len(&v.data[p.clone()])).collect::<Result<_, _>>()?;
        for n in counts {
            v.starts.push(v.starts.last().unwrap() + n);
        }
        Ok(v)
    }

    /// Те саме відео з іншими доріжками: шматки копіюються як є.
    pub fn with_tracks(&self, tracks: &[Track]) -> Result<Vec<u8>, Error> {
        let data = [&self.data[..], &track::write_list(&[T_END], tracks)?].concat();
        Ok(crate::write_packed(Kind::Video, self.codec, data))
    }

    pub fn segments(&self) -> usize {
        self.parts.len()
    }
    pub fn frames(&self) -> usize {
        *self.starts.last().unwrap()
    }
    pub fn seconds(&self) -> f64 {
        self.frames() as f64 / self.fps
    }
    /// У якому шматку кадр.
    pub fn segment_of(&self, frame: usize) -> usize {
        self.starts.partition_point(|&s| s <= frame).saturating_sub(1).min(self.segments() - 1)
    }

    /// Малює шматок у розмірі ow×oh і віддає кадри по одному; `each` повертає false, щоб зупинити.
    pub fn play(&self, seg: usize, ow: usize, oh: usize, each: &mut dyn FnMut(Vec<u8>) -> bool) -> Result<(), Error> {
        let part = &self.data[self.parts[seg].clone()];
        let n = self.starts[seg + 1] - self.starts[seg];
        if self.codec == CODEC_VIDEO_FLOW {
            let s = flow::Segment::read(part)?;
            if s.n != n {
                return Err("у шматку інша кількість кадрів".into());
            }
            return Ok(s.draw(self.w, self.h, &mut |p| each(p.to_rgb(self.w, self.h, ow, oh)))?);
        }
        let s = Segment::read(part, self.w, self.h)?;
        if s.n != n {
            return Err("у шматку інша кількість кадрів".into());
        }
        self.draw(&s, ow, oh).into_iter().all(each);
        Ok(())
    }

    /// Увесь шматок одразу.
    pub fn render(&self, seg: usize, ow: usize, oh: usize) -> Result<Vec<Vec<u8>>, Error> {
        let mut v = Vec::new();
        self.play(seg, ow, oh, &mut |f| {
            v.push(f);
            true
        })?;
        Ok(v)
    }

    fn draw(&self, s: &Segment, ow: usize, oh: usize) -> Vec<Vec<u8>> {
        let n = s.n;
        let (sx, sy) = (ow as f64 / self.w as f64, oh as f64 / self.h as f64);
        let (mx, my) = (*s.x.iter().max().unwrap(), *s.y.iter().max().unwrap());
        let (lw, lh) = (self.w + mx as usize, self.h + my as usize);
        let off = |v: i32, s: f64| (v as f64 * s).round() as usize;
        let (pw, ph) = (ow + off(mx, sx), oh + off(my, sy));
        let (dw, dh) = (Dct::new(pw), Dct::new(ph));
        let norm = 1.0 / ((lw * lh * n) as f64).sqrt();
        let table = time_table(n);
        // planes[c] = [(k, картинка рівня)]
        let planes: Vec<Vec<(usize, Vec<f32>)>> = s
            .planes
            .iter()
            .map(|p| {
                p.levels
                    .iter()
                    .enumerate()
                    .filter(|(_, rows)| !rows.is_empty())
                    .map(|(k, rows)| {
                        let mut a = vec![0.0f32; pw * ph];
                        for (v, (out, row)) in a.chunks_exact_mut(pw).zip(rows).enumerate() {
                            for &(u, m) in row.iter().filter(|q| (q.0 as usize) < pw) {
                                let u = u as usize;
                                let st = step(u, v, k, (lw, lh, n), p.delta, p.kappa);
                                out[u] = (m as f64 * st * norm * c0(u) * c0(v) * c0(k)) as f32;
                            }
                        }
                        (k, dct::inverse2(&a, &dw, &dh))
                    })
                    .collect()
            })
            .collect();
        (0..n)
            .into_par_iter()
            .map(|i| {
                let (x0, y0) = (off(s.x[i], sx), off(s.y[i], sy));
                let mut out = vec![0u8; ow * oh * 3];
                let mut line = [vec![0.0f32; ow], vec![0.0; ow], vec![0.0; ow]];
                for (y, row) in out.chunks_exact_mut(ow * 3).enumerate() {
                    for (l, p) in line.iter_mut().zip(&planes) {
                        l.fill(0.0);
                        for (k, a) in p {
                            let t = table[*k][i];
                            l.iter_mut().zip(&a[(y + y0) * pw + x0..][..ow]).for_each(|(o, v)| *o += t * v);
                        }
                    }
                    for (x, px) in row.chunks_exact_mut(3).enumerate() {
                        px.copy_from_slice(&to_rgb([line[0][x], line[1][x], line[2][x]]));
                    }
                }
                out
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image::psnr;

    /// Строката картинка, над якою їде камера: +2 вправо, +1 вниз за кадр.
    fn pan(i: usize, w: usize, h: usize) -> Vec<u8> {
        let spot = |x: usize, y: usize| ((x * 7 + y * 13 + x * y % 11) % 17 * 9) as f32;
        (0..w * h)
            .flat_map(|p| {
                let (x, y) = (p % w + 2 * i, p / w + i);
                let v = 40.0 + spot(x / 5, y / 4);
                [v, v * 0.8, 230.0 - v].map(|q| q as u8)
            })
            .collect()
    }

    fn run(frames: &[Vec<u8>], w: usize, h: usize, motion: bool) -> (Vec<u8>, Video) {
        let mut e = Encoder::new(w, h, (30000, 1001), 75.0, motion);
        frames.iter().for_each(|f| e.push(f.clone()));
        let (file, _) = e.finish(&[]).unwrap();
        let (head, data) = crate::read_data(&file).unwrap();
        assert_eq!(head.kind, Kind::Video);
        let v = Video::open(head.codec, data).unwrap();
        // Разом це все одно одна формула, лише з 37 і 73.
        let (_, prog) = crate::read_file(&file).unwrap();
        let text = prog.to_string();
        assert!(text.starts_with("video("));
        assert!(text.split(|c: char| !c.is_ascii_digit()).all(|s| matches!(s, "" | "37" | "73")));
        (file, v)
    }

    #[test]
    fn pan_roundtrip() {
        let (w, h) = (150, 101);
        let src: Vec<_> = (0..90).map(|i| pan(i, w, h)).collect();
        let (still, _) = run(&src[..40], w, h, false);
        let (file, v) = run(&src, w, h, true);
        assert!(file.len() < still.len(), "з рухом {} проти {}", file.len(), still.len());
        assert_eq!(v.starts, [0, 73, 90]);
        assert_eq!((v.segment_of(72), v.segment_of(73), v.segment_of(89)), (0, 1, 1));
        assert!((v.fps - 29.97).abs() < 0.01);
        let out: Vec<_> = (0..2).flat_map(|s| v.render(s, w, h).unwrap()).collect();
        // Лише світло: колір такої строкатості навмисно передається вдвічі рідше.
        let light = |v: &[u8]| v.chunks_exact(3).map(|p| to_ycc(p)[0] as u8).collect::<Vec<_>>();
        for (i, (a, b)) in src.iter().zip(&out).enumerate() {
            let db = psnr(&light(a), &light(b));
            assert!(db > 30.0, "кадр {i}: {db:.1} дБ");
        }
        assert_eq!(v.render(1, 75, 50).unwrap()[0].len(), 75 * 50 * 3);
        // Зіпсовані дані - помилка або інша картинка, але не паніка.
        let (head, data) = crate::read_data(&file).unwrap();
        for at in (60..data.len()).step_by(data.len() / 25) {
            let mut d = data.to_vec();
            d[at] ^= 0x5A;
            if let Ok(v) = Video::open(head.codec, &d) {
                (0..v.segments()).for_each(|s| drop(v.render(s, 40, 30)));
            }
        }
    }

    #[test]
    fn scene_cut_starts_new_segment() {
        let (w, h) = (96, 80);
        let mut src: Vec<_> = (0..10).map(|_| pan(0, w, h)).collect();
        src.extend((0..5).map(|_| pan(0, w, h).iter().map(|v| 255 - v).collect::<Vec<u8>>()));
        assert_eq!(run(&src, w, h, true).1.starts, [0, 10, 15]);
    }

    /// Напис з'являється і зникає посеред шматка: ні до, ні після його не має бути видно.
    #[test]
    fn no_ghosts() {
        let (w, h) = (128, 96);
        let with = |on: bool| -> Vec<u8> {
            (0..w * h)
                .flat_map(|p| {
                    let (x, y) = (p % w, p / w);
                    let ink = on && (30..90).contains(&x) && (40..60).contains(&y) && (x / 3 + y / 4) % 2 == 0;
                    if ink { [250, 250, 250] } else { [14, 16, 20] }
                })
                .collect()
        };
        let src: Vec<_> = (0..60).map(|i| with((20..40).contains(&i))).collect();
        let (_, v) = run(&src, w, h, true);
        let out: Vec<_> = (0..v.segments()).flat_map(|s| v.render(s, w, h).unwrap()).collect();
        for i in (0..20).chain(40..60) {
            let worst = src[i].iter().zip(&out[i]).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
            assert!(worst <= 6, "кадр {i}: просвічує на {worst}");
        }
    }

    /// Файл, записаний версією до 2026-12-24.
    #[test]
    fn old_files_still_open() {
        let file = include_bytes!("../tests/old-video.37");
        let (head, data) = crate::read_data(file).unwrap();
        let v = Video::open(head.codec, data).unwrap();
        let out = v.render(0, v.w, v.h).unwrap();
        assert_eq!(out.len(), v.frames());
        assert!(psnr(&out[3], &pan(3, v.w, v.h)) > 30.0);
    }
}
