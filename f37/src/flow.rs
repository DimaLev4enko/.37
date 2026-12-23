//! Відео v1: кадр = попередній кадр, у якому кожен клаптик переїхав, + хвилі там, де змінилось.
//!
//! Шматок (до 73 кадрів) = `[N, Δ, [черга], [кадри]]`, перший кадр малюється з нуля. Черга - пари
//! (номер кадру, його крок у 37-х частках Δ) у порядку запису. Опорні кадри - найближчий уже готовий
//! з минулого і, якщо є, з майбутнього. Кадр:
//! `[[типи], [здогади], [рух x], [рух y], [світло], [синява], [червоність], [ядра], [звідки]]`
//! - типи: рядки клаптиків 16×16, число = вид + 6·(дрібний крок):
//!   0 - як було (рух як у сусідів, хвиль нема), 1/2 - переїхав, хвилі 16×16 або 8×8,
//!   3 - чотири четвертинки їдуть окремо, 4/5 - намальований заново, 16×16 або 8×8;
//! - здогади: для намальованих - як продовжити сусідні точки (див. `guess`), останнє число - для кольору;
//! - рух: у чвертях точки, різниця з рухом сусідів;
//! - світло, синява, червоність: списки хвиль за зростанням частоти, до останньої ненульової;
//! - ядра: для кожного непорожнього списку світла - з яких хвиль він складений (див. `CORES`).
//! - звідки (лише коли опорних два): 0 - середнє обох, 1 - минуле, 2 - майбутнє.
//!
//! клаптик(x, y) += Σ n·крок·cos(πu(x+½)/B)·cos(πv(y+½)/B)·cᵤcᵥ/B. Колір удвічі рідший (4:2:0).
//! Межі клаптиків згладжуються (`smooth`). Уся арифметика, крім косинусів, ціла.

use crate::eval::EvalError;
use crate::image::DELTA_DEN;
use crate::pack::{self, Word};
use crate::tokens::Writer;
use crate::video::Cursor;
use rayon::prelude::*;
use std::sync::OnceLock;

/// Кадрів у шматку, не більше.
pub const LONG: usize = 73;
const MB: usize = 16;
/// Скільки списків у кадрі.
const LISTS: usize = crate::flowpack::LISTS;

type Mv = (i32, i32);

/// Рух клаптика: звідки взято і куди їдуть четвертинки, окремо для кожного опорного кадру.
/// Рух, якого нема у файлі, береться пропорційно другому, тож заповнені завжди обидва.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Move {
    /// 0 - середнє двох опорних, 1 - перший, 2 - другий.
    pub dir: u8,
    pub mv: [[Mv; 4]; 2],
}

impl Move {
    pub fn uses(&self, l: usize) -> bool {
        self.dir == 0 || self.dir as usize == l + 1
    }
}

/// Опорні кадри: перший - найближчий готовий з минулого, другий - з майбутнього.
#[derive(Clone, Copy)]
struct Refs<'a> {
    pic: [&'a Picture; 2],
    /// Скільки кадрів до кожного; майбутнє - від'ємне.
    dist: [i32; 2],
    two: bool,
}

impl Refs<'_> {
    /// Той самий рівномірний рух, але до іншого опорного кадру.
    fn scale(&self, m: Mv, to: usize) -> Mv {
        stretch(m, self.dist[1 - to], self.dist[to])
    }
    /// Дописує рух, якого нема у файлі.
    fn fill(&self, m: &mut Move) {
        fill(m, self.dist);
    }
}

/// Рух за `a` кадрів -> рух за `b` кадрів.
pub(crate) fn fill(m: &mut Move, dist: [i32; 2]) {
    if m.dir > 0 {
        let l = m.dir as usize - 1;
        m.mv[1 - l] = m.mv[l].map(|v| stretch(v, dist[l], dist[1 - l]));
    }
}

/// Рух за `a` кадрів -> за `b` кадрів.
pub(crate) fn stretch(m: Mv, a: i32, b: i32) -> Mv {
    let (a, b) = if a < 0 { (-a, -b) } else { (a.max(1), b) };
    let f = |v: i32| (2 * v * b + a).div_euclid(2 * a).clamp(-1 << 20, 1 << 20);
    (f(m.0), f(m.1))
}

// ---------- кадр ----------

#[derive(Clone)]
pub struct Plane {
    pub w: usize,
    pub h: usize,
    pub d: Vec<u8>,
}

impl Plane {
    fn new(w: usize, h: usize) -> Plane {
        Plane { w, h, d: vec![128; w * h] }
    }
    fn get<const B: usize>(&self, x: usize, y: usize) -> [[u8; B]; B] {
        std::array::from_fn(|j| self.d[(y + j) * self.w + x..][..B].try_into().unwrap())
    }
    fn put(&mut self, x: usize, y: usize, b: usize, v: &[u8]) {
        for (j, r) in v.chunks_exact(b).enumerate() {
            self.d[(y + j) * self.w + x..][..b].copy_from_slice(r);
        }
    }
}

/// Світло, синява, червоність; розміри доповнені до цілих клаптиків.
#[derive(Clone)]
pub struct Picture(pub [Plane; 3]);

impl Picture {
    fn new(w: usize, h: usize) -> Picture {
        let (w, h) = (w.next_multiple_of(MB), h.next_multiple_of(MB));
        Picture([Plane::new(w, h), Plane::new(w / 2, h / 2), Plane::new(w / 2, h / 2)])
    }

    pub fn from_rgb(rgb: &[u8], w: usize, h: usize) -> Picture {
        let mut p = Picture::new(w, h);
        let at = |x: usize, y: usize| {
            let i = (y.min(h - 1) * w + x.min(w - 1)) * 3;
            crate::image::to_ycc(&rgb[i..i + 3])
        };
        let pw = p.0[0].w;
        let [l, b, r] = &mut p.0;
        let rows = l.d.par_chunks_exact_mut(pw * 2).zip(b.d.par_chunks_exact_mut(pw / 2)).zip(r.d.par_chunks_exact_mut(pw / 2));
        rows.with_min_len(16).enumerate().for_each(|(y, ((l, b), r))| {
            for x in 0..pw / 2 {
                let mut s = [2.0f32; 2];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let c = at(2 * x + dx, 2 * y + dy);
                    l[dy * pw + 2 * x + dx] = (c[0] + 0.5) as u8;
                    s[0] += c[1] + 128.0;
                    s[1] += c[2] + 128.0;
                }
                [b[x], r[x]] = s.map(|s| (s / 4.0).clamp(0.0, 255.0) as u8);
            }
        });
        p
    }

    /// RGB у розмірі ow×oh; w×h - справжній розмір без доповнення.
    pub fn to_rgb(&self, w: usize, h: usize, ow: usize, oh: usize) -> Vec<u8> {
        // Для кожної осі: звідки брати і з якою вагою. Зменшення - середнє, збільшення - плавний перехід.
        let axis = |n: usize, half: bool, out: usize| -> Vec<Vec<(usize, f32)>> {
            let scale = n as f64 / out as f64 / if half { 2.0 } else { 1.0 };
            let last = if half { n.div_ceil(2) } else { n } - 1;
            let r = scale.max(1.0);
            (0..out)
                .map(|i| {
                    let c = (i as f64 + 0.5) * scale - 0.5;
                    let (a, b) = ((c - r).ceil() as i64, (c + r).floor() as i64);
                    let v: Vec<_> = (a..=b).map(|k| (k.clamp(0, last as i64) as usize, (1.0 - (k as f64 - c).abs() / r) as f32)).collect();
                    let s: f32 = v.iter().map(|q| q.1).sum();
                    v.into_iter().filter(|q| q.1 > 0.0).map(|(k, q)| (k, q / s)).collect()
                })
                .collect()
        };
        let axes = [(axis(w, false, ow), axis(h, false, oh)), (axis(w, true, ow), axis(h, true, oh))];
        let mut rgb = vec![0u8; ow * oh * 3];
        rgb.par_chunks_exact_mut(ow * 3).with_min_len(16).enumerate().for_each_init(
            || (vec![0f32; self.0[0].w], [(); 3].map(|_| vec![0f32; ow])),
            |(row, line), (oy, out)| {
                for (c, o) in line.iter_mut().enumerate() {
                    let p = &self.0[c];
                    let (ax, ay) = &axes[c.min(1)];
                    if c == 0 && (w, h) == (ow, oh) {
                        o.iter_mut().zip(&p.d[oy * p.w..]).for_each(|(o, &v)| *o = v as f32);
                        continue;
                    }
                    row.fill(0.0);
                    for &(y, q) in &ay[oy] {
                        row.iter_mut().zip(&p.d[y * p.w..][..p.w]).for_each(|(o, &v)| *o += q * v as f32);
                    }
                    o.iter_mut().zip(ax).for_each(|(o, f)| *o = f.iter().map(|&(x, q)| row[x] * q).sum());
                }
                for (i, px) in out.chunks_exact_mut(3).enumerate() {
                    px.copy_from_slice(&crate::image::to_rgb([line[0][i], line[1][i] - 128.0, line[2][i] - 128.0]));
                }
            },
        );
        rgb
    }
}

// ---------- хвилі ----------

/// Матриця перетворення вздовж однієї осі, клаптик b×b.
struct Axis {
    /// Ряд хвилі u: [u][x].
    cos: Vec<f32>,
    /// Те саме, [x][u].
    soc: Vec<f32>,
}

/// Осі: 0 - косинуси на весь клаптик, 1 - дві половинки зі своїми косинусами (хвилі через одну).
const AXES: usize = 2;
/// Ядра: вісь для x і вісь для y, тобто 8×8, чотири 4×4, 4×8 і 8×4. Для 16×16 запис бере лише нульове.
pub(crate) const CORES: [(usize, usize); 4] = [(0, 0), (1, 1), (1, 0), (0, 1)];

fn axis(b: usize, kind: usize) -> &'static Axis {
    static W: [OnceLock<Axis>; 2 * AXES] = [const { OnceLock::new() }; 2 * AXES];
    W[(b == 16) as usize * AXES + kind].get_or_init(|| {
        let pi = std::f64::consts::PI;
        let cos = |u: usize, x: usize, b: usize| {
            let k = if u == 0 { 1.0 } else { 2f64.sqrt() } / (b as f64).sqrt();
            (pi * u as f64 * (x as f64 + 0.5) / b as f64).cos() * k
        };
        let c = |u: usize, x: usize| {
            (match kind {
                0 => cos(u, x, b),
                _ => if x / (b / 2) == u % 2 { cos(u / 2, x % (b / 2), b / 2) } else { 0.0 },
            }) as f32
        };
        Axis { cos: (0..b * b).map(|i| c(i / b, i % b)).collect(), soc: (0..b * b).map(|i| c(i % b, i / b)).collect() }
    })
}

/// Порядок частот: навскіс, змійкою, від найповільніших.
pub(crate) fn order(b: usize) -> &'static [usize] {
    static W: [OnceLock<Vec<usize>>; 2] = [const { OnceLock::new() }; 2];
    W[(b == 16) as usize].get_or_init(|| {
        let mut scan: Vec<usize> = (0..b * b).collect();
        scan.sort_by_key(|&i| {
            let (u, v) = (i % b, i / b);
            (u + v, if (u + v) % 2 == 0 { u } else { v })
        });
        scan
    })
}

/// out[u][y] = Σₓ a[y][x]·m[x][u]; рядки й стовпці міняються місцями, тож двічі - повне перетворення.
fn turn<const B: usize>(a: &[f32; 256], m: &[f32]) -> [f32; 256] {
    let mut out = [0f32; 256];
    for (y, r) in a.chunks_exact(B).take(B).enumerate() {
        let mut s = [0f32; B];
        for (&v, m) in r.iter().zip(m.chunks_exact(B)) {
            if v != 0.0 {
                s.iter_mut().zip(m).for_each(|(s, m)| *s += v * m);
            }
        }
        s.iter().enumerate().for_each(|(u, s)| out[u * B + y] = *s);
    }
    out
}

fn both(a: &[f32; 256], mx: &[f32], my: &[f32], b: usize) -> [f32; 256] {
    if b == 16 { turn::<16>(&turn::<16>(a, mx), my) } else { turn::<8>(&turn::<8>(a, mx), my) }
}

/// Рівні в порядку частот -> добавка до клаптика.
fn unwave(levels: &[i32], b: usize, step: f32, core: usize) -> [i32; 256] {
    let mut out = [0i32; 256];
    if levels.is_empty() {
        return out;
    }
    let mut a = [0f32; 256];
    levels.iter().zip(order(b)).for_each(|(&m, &i)| a[i] = m as f32 * step);
    let (x, y) = CORES[core];
    let a = both(&a, &axis(b, x).cos, &axis(b, y).cos, b);
    out.iter_mut().zip(a).for_each(|(o, v)| *o = (v + 0.5).floor() as i32);
    out
}

// ---------- рух ----------

const LUMA: [[i32; 8]; 4] =
    [[0, 0, 0, 64, 0, 0, 0, 0], [-1, 4, -10, 58, 17, -5, 1, 0], [-1, 4, -11, 40, 40, -11, 4, -1], [0, 1, -5, 17, 58, -10, 4, -1]];

/// Клаптик b×b попереднього кадру з місця (x, y) у частках точки (`den` = 4 або 8).
fn moved(p: &Plane, x: i32, y: i32, den: i32, b: usize, out: &mut [u8]) {
    match b {
        16 => slide::<16, 23>(p, x, y, den, out),
        8 => slide::<8, 15>(p, x, y, den, out),
        _ => slide::<4, 11>(p, x, y, den, out),
    }
}

/// N = B + 7: запас по 3 точки зліва і 4 справа.
fn slide<const B: usize, const N: usize>(p: &Plane, x: i32, y: i32, den: i32, out: &mut [u8]) {
    let (ix, iy) = (x.div_euclid(den), y.div_euclid(den));
    let (fx, fy) = (x.rem_euclid(den), y.rem_euclid(den));
    let tap = |f: i32| -> [i32; 8] {
        if den == 4 { LUMA[f as usize] } else { [0, 0, 0, 64 - 8 * f, 8 * f, 0, 0, 0] }
    };
    let (w, h) = (p.w as i32, p.h as i32);
    let (x0, y0) = (ix - 3, iy - 3);
    let mut edge = [[0u8; N]; N];
    // Рядок запасу: просто з кадру, а біля краю - з повторенням крайньої точки.
    let inside = x0 >= 0 && y0 >= 0 && x0 + N as i32 <= w && y0 + N as i32 <= h;
    if !inside {
        for (j, r) in edge.iter_mut().enumerate() {
            let row = &p.d[(y0 + j as i32).clamp(0, h - 1) as usize * p.w..][..p.w];
            r.iter_mut().enumerate().for_each(|(i, d)| *d = row[(x0 + i as i32).clamp(0, w - 1) as usize]);
        }
    }
    let line = |j: usize| -> &[u8; N] {
        if inside {
            p.d[(y0 as usize + j) * p.w + x0 as usize..].first_chunk().unwrap()
        } else {
            &edge[j]
        }
    };
    if fx == 0 && fy == 0 {
        for (j, o) in out.chunks_exact_mut(B).take(B).enumerate() {
            o.copy_from_slice(&line(j + 3)[3..3 + B]);
        }
        return;
    }
    let (tx, ty) = (tap(fx).map(|t| t as i16), tap(fy));
    let mut mid = [[0i16; B]; N];
    for (j, m) in mid.iter_mut().enumerate() {
        let r = line(j);
        // Сума за модулем не більша за 255·112, у 16 біт влазить.
        for (k, &t) in tx.iter().enumerate().filter(|t| *t.1 != 0) {
            let r: &[u8; B] = r[k..].first_chunk().unwrap();
            for i in 0..B {
                m[i] += r[i] as i16 * t;
            }
        }
    }
    for (j, o) in out.chunks_exact_mut(B).take(B).enumerate() {
        let mut s = [2048i32; B];
        for (k, &t) in ty.iter().enumerate().filter(|t| *t.1 != 0) {
            for i in 0..B {
                s[i] += mid[j + k][i] as i32 * t;
            }
        }
        for i in 0..B {
            o[i] = (s[i] >> 12).clamp(0, 255) as u8;
        }
    }
}

/// Клаптик за рухом: з одного опорного кадру або середнє двох.
fn predict(r: &Refs, x: usize, y: usize, m: &Move, out: &mut Patch) {
    let l = (m.dir == 2) as usize;
    follow(r.pic[l], x, y, &m.mv[l], out);
    if m.dir == 0 {
        let mut o = BLANK;
        follow(r.pic[1], x, y, &m.mv[1], &mut o);
        mean(&mut out.y, &o.y);
        (0..2).for_each(|c| mean(&mut out.c[c], &o.c[c]));
    }
}

fn mean(a: &mut [u8], b: &[u8]) {
    a.iter_mut().zip(b).for_each(|(a, b)| *a = ((*a as u16 + *b as u16 + 1) >> 1) as u8);
}

/// Увесь клаптик 16×16 за рухом чотирьох четвертинок: світло і два кольори.
fn follow(prev: &Picture, x: usize, y: usize, mv: &[Mv; 4], out: &mut Patch) {
    let whole = mv.iter().all(|m| *m == mv[0]);
    let (x, y) = (x as i32, y as i32);
    if whole {
        moved(&prev.0[0], x * 4 + mv[0].0, y * 4 + mv[0].1, 4, 16, &mut out.y);
        for c in 0..2 {
            moved(&prev.0[c + 1], x * 4 + mv[0].0, y * 4 + mv[0].1, 8, 8, &mut out.c[c]);
        }
        return;
    }
    let mut t = [0u8; 64];
    for (k, m) in mv.iter().enumerate() {
        let (qx, qy) = ((k % 2) * 8, k / 2 * 8);
        let at = |v: i32, q: usize, d: i32| (v + q as i32) * 4 + d;
        moved(&prev.0[0], at(x, qx, m.0), at(y, qy, m.1), 4, 8, &mut t);
        paste(&mut out.y, 16, qx, qy, 8, &t);
        for c in 0..2 {
            moved(&prev.0[c + 1], at(x, qx, m.0), at(y, qy, m.1), 8, 4, &mut t);
            paste(&mut out.c[c], 8, qx / 2, qy / 2, 4, &t);
        }
    }
}

fn paste(d: &mut [u8], w: usize, x: usize, y: usize, b: usize, s: &[u8]) {
    for j in 0..b {
        d[(y + j) * w + x..][..b].copy_from_slice(&s[j * b..][..b]);
    }
}

/// Готові точки клаптика.
#[derive(Clone)]
struct Patch {
    y: [u8; 256],
    c: [[u8; 64]; 2],
}

const BLANK: Patch = Patch { y: [0; 256], c: [[0; 64]; 2] };

// ---------- здогад за сусідами ----------

const GUESSES: usize = 6;

/// Продовжує вже готові точки згори і зліва: 0 - середнє, 1 - вниз, 2 - вправо, 3 - нахил,
/// 4 - плавно між краями, 5 - навскіс униз-вліво.
fn guess(p: &Plane, x: usize, y: usize, b: usize, kind: usize, wide: bool, out: &mut [u8]) {
    let up_ok = y > 0;
    let left_ok = x > 0;
    let mut up = [128i32; 33];
    let mut left = [128i32; 16];
    if up_ok {
        // Точки праворуч угорі є не завжди: тоді повторюємо останню.
        let n = if wide { (2 * b).min(p.w - x) } else { b };
        for i in 0..2 * b + 1 {
            up[i] = p.d[(y - 1) * p.w + x + i.min(n - 1)] as i32;
        }
    }
    if left_ok {
        left[..b].iter_mut().enumerate().for_each(|(j, l)| *l = p.d[(y + j) * p.w + x - 1] as i32);
    }
    match (up_ok, left_ok) {
        (true, false) => left.fill(up[0]),
        (false, true) => up.fill(left[0]),
        _ => {}
    }
    let corner = if up_ok && left_ok { p.d[(y - 1) * p.w + x - 1] as i32 } else { up[0] };
    let n = b as i32;
    let mean = (up[..b].iter().sum::<i32>() + left[..b].iter().sum::<i32>() + n) / (2 * n);
    for j in 0..b {
        for i in 0..b {
            let (ii, jj) = (i as i32, j as i32);
            let v = match kind {
                0 => mean,
                1 => up[i],
                2 => left[j],
                3 => up[i] + left[j] - corner,
                4 => ((n - 1 - ii) * left[j] + (ii + 1) * up[b - 1] + (n - 1 - jj) * up[i] + (jj + 1) * left[b - 1] + n) / (2 * n),
                _ => (up[i + j] + 2 * up[i + j + 1] + up[(i + j + 2).min(2 * b)] + 2) / 4,
            };
            out[j * b + i] = v.clamp(0, 255) as u8;
        }
    }
}

// ---------- стан кадру, спільний для запису і читання ----------

pub(crate) struct Shape {
    /// Клаптиків у рядку і рядків.
    pub mw: usize,
    pub mh: usize,
    /// Рух кожної четвертинки; None - намальована заново.
    pub mv: Vec<Option<[Mv; 2]>>,
    /// Звідки взято клаптик, див. `Move::dir`.
    pub dir: Vec<u8>,
    /// Типи клаптиків цього кадру.
    kind: Vec<u8>,
}

impl Shape {
    fn new(p: &Picture) -> Shape {
        Shape::sized(p.0[0].w / MB, p.0[0].h / MB)
    }
    pub fn sized(mw: usize, mh: usize) -> Shape {
        Shape { mw, mh, mv: vec![None; mw * mh * 4], dir: vec![1; mw * mh], kind: vec![0; mw * mh] }
    }
    pub fn at(&self, x: i32, y: i32) -> Option<[Mv; 2]> {
        if x < 0 || y < 0 || x >= 2 * self.mw as i32 { None } else { self.mv[y as usize * 2 * self.mw + x as usize] }
    }
    /// Очікуваний рух: середній із трьох сусідів. (x, y) - у четвертинках.
    pub fn expect(&self, x: usize, y: usize, b: usize) -> [Mv; 2] {
        let (x, y) = (x as i32, y as i32);
        let n = [self.at(x - 1, y), self.at(x, y - 1), self.at(x + b as i32, y - 1).or(self.at(x - 1, y - 1))];
        let known: Vec<[Mv; 2]> = n.iter().flatten().copied().collect();
        if let [one] = known[..] {
            return one;
        }
        let mid = |l: usize, f: fn(Mv) -> i32| {
            let mut v = n.map(|m| m.map_or(0, |m| f(m[l])));
            v.sort_unstable();
            v[1]
        };
        [0, 1].map(|l| (mid(l, |m| m.0), mid(l, |m| m.1)))
    }
    /// Скільки приблизно коштує сказати, звідки клаптик: як у сусідів - майже ніщо.
    fn dir_bits(&self, mx: usize, my: usize, dir: u8) -> f32 {
        let i = my * self.mw + mx;
        let left = if mx > 0 { self.dir[i - 1] } else { 0 };
        let up = if my > 0 { self.dir[i - self.mw] } else { left };
        [5.0, 2.0, 0.1][(left == dir) as usize + (up == dir) as usize]
    }
    pub fn set(&mut self, mx: usize, my: usize, mv: Option<Move>) {
        self.dir[my * self.mw + mx] = mv.map_or(1, |m| m.dir);
        for k in 0..4 {
            self.mv[(my * 2 + k / 2) * 2 * self.mw + mx * 2 + k % 2] = mv.map(|m| [m.mv[0][k], m.mv[1][k]]);
        }
    }
}

/// Крок для кольору відносно світла.
const TINT: f32 = 0.8;

fn steps(delta: f64, key: bool, fine: bool) -> f32 {
    (delta * if key { 0.75 } else { 1.0 } * if fine { 0.6 } else { 1.0 }) as f32
}

/// Згладжує межі: лише там, де сходинка маленька, тобто її зробило округлення, а не малюнок.
fn smooth(p: &mut Picture, s: &Shape, delta: f64) {
    let near = |a: Option<[Mv; 2]>, b: Option<[Mv; 2]>| matches!((a, b), (Some(a), Some(b)) if (0..2).all(|l| (a[l].0 - b[l].0).abs() < 4 && (a[l].1 - b[l].1).abs() < 4));
    p.0.par_iter_mut().enumerate().for_each(|(c, pl)| {
        let (w, h) = (pl.w, pl.h);
        // Крок між межами в точках і четвертинок на крок.
        let unit = if c == 0 { 8 } else { 4 };
        for vertical in [true, false] {
            let (along, across) = if vertical { (h, w) } else { (w, h) };
            for a in (0..along).step_by(unit) {
                for b in (8..across).step_by(8) {
                    let q = |b: usize| if vertical { (b / unit, a / unit) } else { (a / unit, b / unit) };
                    let ((x1, y1), (x0, y0)) = (q(b), q(b - 1));
                    let kind = |x: usize, y: usize| s.kind[y / 2 * s.mw + x / 2] % 6;
                    let (k0, k1) = (kind(x0, y0), kind(x1, y1));
                    let same = (x0 / 2, y0 / 2) == (x1 / 2, y1 / 2);
                    if same && matches!(k0, 0 | 1 | 4) {
                        continue; // усередині цілого клаптика межі нема
                    }
                    let (m0, m1) = (s.at(x0 as i32, y0 as i32), s.at(x1 as i32, y1 as i32));
                    let dir = |x: usize, y: usize| s.dir[y / 2 * s.mw + x / 2];
                    if k0 == 0 && k1 == 0 && dir(x0, y0) == dir(x1, y1) && near(m0, m1) {
                        continue;
                    }
                    let strong = m0.is_none() || m1.is_none();
                    let (al, be) = ((delta * 1.1 + 1.0) as i32, (delta * 0.45 + 1.0) as i32);
                    let tc = (delta * if strong { 0.3 } else { 0.13 } + 0.5) as i32;
                    let d = if vertical { 1 } else { w };
                    for t in a..a + unit {
                        let i = if vertical { t * w + b } else { b * w + t };
                        let [p1, p0, q0, q1] = [i - 2 * d, i - d, i, i + d].map(|k| pl.d[k] as i32);
                        if (p0 - q0).abs() < al && (p1 - p0).abs() < be && (q1 - q0).abs() < be {
                            let e = (((q0 - p0) * 4 + p1 - q1 + 4) >> 3).clamp(-tc, tc);
                            pl.d[i - d] = (p0 + e).clamp(0, 255) as u8;
                            pl.d[i] = (q0 - e).clamp(0, 255) as u8;
                        }
                    }
                }
            }
        }
    });
}

// ---------- читання ----------

pub struct Segment {
    pub n: usize,
    delta: f64,
    /// Номер кадру і його крок у 37-х частках `delta`, у порядку запису.
    order: Vec<(usize, i32)>,
    frames: Vec<[Vec<Vec<i32>>; LISTS]>,
}

/// Найближчі готові кадри для кадру `t`: з минулого і з майбутнього.
fn refs(ready: &[Option<Picture>], t: usize) -> Refs<'_> {
    static NONE: Picture = Picture([const { Plane { w: 0, h: 0, d: vec![] } }; 3]);
    let find = |i: Option<usize>| i.and_then(|i| Some((ready[i].as_ref()?, t as i32 - i as i32)));
    let a = find((0..t).rev().find(|&i| ready[i].is_some())).unwrap_or((&NONE, 1));
    let b = find((t + 1..ready.len()).find(|&i| ready[i].is_some()));
    let c = b.unwrap_or(a);
    Refs { pic: [a.0, c.0], dist: [a.1, c.1], two: b.is_some() }
}

/// Кожен кадр у черзі рівно раз, перший - нульовий.
fn fair(order: &[(usize, i32)], n: usize) -> bool {
    let mut seen = vec![false; n];
    let once = order.iter().all(|&(t, q)| t < n && (1..=3700).contains(&q) && !std::mem::replace(&mut seen[t], true));
    once && order.len() == n && order[0].0 == 0
}

fn bad<T>(s: &str) -> Result<T, EvalError> {
    Err(EvalError(s.into()))
}

impl Segment {
    pub fn read(part: &[u8]) -> Result<Segment, EvalError> {
        if let Some(c) = pack::unpack_clip(part) {
            let delta = crate::tokens::eval_item(&c.delta)?;
            let n = c.frames.len();
            if !(1..=LONG as i64).contains(&c.n) || n != c.n as usize || !(1e-3..1e3).contains(&delta) {
                return bad("шматок відео не за правилами");
            }
            let order: Vec<_> = c.order.iter().map(|&(t, q)| (t as usize, q as i32)).collect();
            if !fair(&order, n) {
                return bad("дивна черга кадрів");
            }
            return Ok(Segment { n, delta, order, frames: c.frames });
        }
        if part.first().is_some_and(|b| b & 2 != 0) {
            return bad("шматок зіпсований");
        }
        let mut c = Cursor::new(part)?;
        let c = &mut c;
        c.expect(Word::Open)?;
        let n = c.int(1.0, LONG as f64)? as usize;
        let delta = c.num()?;
        if !(1e-3..1e3).contains(&delta) {
            return bad("дивний крок");
        }
        let mut order = Vec::with_capacity(n);
        c.list(|c| {
            order.push((c.int(0.0, n as f64 - 1.0)? as usize, c.int(1.0, 3700.0)? as i32));
            Ok(())
        })?;
        if !fair(&order, n) {
            return bad("дивна черга кадрів");
        }
        let mut frames = Vec::with_capacity(n);
        c.list(|c| {
            let mut f: [Vec<Vec<i32>>; LISTS] = Default::default();
            c.expect(Word::Open)?;
            for l in &mut f {
                c.list(|c| {
                    let mut v = Vec::new();
                    c.list(|c| {
                        v.push(c.int(-1e6, 1e6)? as i32);
                        Ok(())
                    })?;
                    l.push(v);
                    Ok(())
                })?;
            }
            frames.push(f);
            c.expect(Word::Close)
        })?;
        c.expect(Word::Close)?;
        if frames.len() != n || !c.ended() {
            return bad("у шматку інша кількість кадрів");
        }
        Ok(Segment { n, delta, order, frames })
    }

    /// Малює кадри по черзі; `each` повертає false, щоб зупинити.
    pub fn draw(&self, w: usize, h: usize, each: &mut dyn FnMut(&Picture) -> bool) -> Result<(), EvalError> {
        let mut ready: Vec<Option<Picture>> = vec![None; self.n];
        let mut spare = Vec::new();
        let mut shown = 0;
        for (i, (f, &(t, q))) in self.frames.iter().zip(&self.order).enumerate() {
            let mut cur = spare.pop().unwrap_or_else(|| Picture::new(w, h));
            self.frame(f, i == 0, self.delta * q as f64 / 37.0, &refs(&ready, t), &mut cur)?;
            ready[t] = Some(cur);
            while let Some(p) = ready.get(shown).and_then(|p| p.as_ref()) {
                if !each(p) {
                    return Ok(());
                }
                shown += 1;
            }
            // Показаний кадр ще потрібен, лише поки він найближчий до якогось неготового.
            ready[..shown.max(1) - 1].iter_mut().for_each(|p| spare.extend(p.take()));
        }
        Ok(())
    }

    fn frame(&self, f: &[Vec<Vec<i32>>; LISTS], key: bool, delta: f64, refs: &Refs, cur: &mut Picture) -> Result<(), EvalError> {
        let mut s = Shape::new(cur);
        if f[0].len() != s.mh || f[0].iter().any(|r| r.len() != s.mw) {
            return bad("клаптиків не стільки, скільки треба");
        }
        let short = || EvalError("кадр обірваний".into());
        let mut nums: [_; 3] = std::array::from_fn(|k| f[k + 1].iter().flatten().copied());
        let mut lists: [_; 3] = std::array::from_fn(|k| f[k + 4].iter());
        let mut dirs = f[8].iter().flatten().copied();
        let mut next = |c: usize, b: usize| -> Result<&[i32], EvalError> {
            lists[c].next().filter(|l| l.len() <= b * b).map(|l| &l[..]).ok_or_else(short)
        };
        // Ядро світлого клаптика записане, лише якщо хвилі є.
        let mut cores = f[7].iter().flatten().copied();
        let mut core = |l: &[i32]| match l {
            [] => Ok(0),
            _ => cores.next().filter(|k| (0..CORES.len() as i32).contains(k)).map(|k| k as usize).ok_or_else(short),
        };
        let mut patch = BLANK;
        for my in 0..s.mh {
            for mx in 0..s.mw {
                let t = f[0][my][mx];
                if !(0..12).contains(&t) || (key && t % 6 < 4) {
                    return bad("невідомий вид клаптика");
                }
                s.kind[my * s.mw + mx] = t as u8;
                let (t, step) = (t % 6, steps(delta, key, t >= 6));
                let (x, y) = (mx * MB, my * MB);
                if t >= 4 {
                    let mut kind = || nums[0].next().filter(|k| (0..GUESSES as i32).contains(k)).ok_or_else(short);
                    s.set(mx, my, None);
                    let b = if t == 4 { 16 } else { 8 };
                    for q in 0..256 / (b * b) {
                        let (px, py) = (x + q % 2 * 8, y + q / 2 * 8);
                        let g = kind()? as usize;
                        guess(&cur.0[0], px, py, b, g, q != 3, &mut patch.y);
                        let l = next(0, b)?;
                        add(&mut patch.y[..b * b], &unwave(l, b, step, core(l)?));
                        cur.0[0].put(px, py, b, &patch.y[..b * b]);
                    }
                    let g = kind()? as usize;
                    for c in 1..3 {
                        guess(&cur.0[c], x / 2, y / 2, 8, g, true, &mut patch.c[c - 1]);
                    }
                } else {
                    let dir = if refs.two { dirs.next().filter(|d| (0..3).contains(d)).ok_or_else(short)? as u8 } else { 1 };
                    let mut m = Move { dir, mv: [[(0, 0); 4]; 2] };
                    s.set(mx, my, None);
                    let used = [m.uses(0), m.uses(1)];
                    let parts = if t == 3 { 4 } else { 1 };
                    for k in 0..parts {
                        let (qx, qy) = (mx * 2 + k % 2, my * 2 + k / 2);
                        let mut e = s.expect(qx, qy, if t == 3 { 1 } else { 2 });
                        for (l, e) in e.iter_mut().enumerate().filter(|(l, _)| t > 0 && used[*l]) {
                            *e = (e.0 + nums[1].next().ok_or_else(short)?, e.1 + nums[2].next().ok_or_else(short)?);
                            if e.0.abs() > 1 << 20 || e.1.abs() > 1 << 20 {
                                return bad("клаптик заїхав задалеко");
                            }
                            m.mv[l][k] = *e;
                        }
                        if t == 0 {
                            m.mv = e.map(|e| [e; 4]);
                        }
                        refs.fill(&mut m);
                        s.mv[qy * 2 * s.mw + qx] = Some([m.mv[0][k], m.mv[1][k]]);
                    }
                    if parts == 1 {
                        m.mv = m.mv.map(|v| [v[0]; 4]);
                    }
                    s.set(mx, my, Some(m));
                    predict(refs, x, y, &m, &mut patch);
                    if t == 1 {
                        let l = next(0, 16)?;
                        add(&mut patch.y, &unwave(l, 16, step, core(l)?));
                    } else if t > 1 {
                        for q in 0..4 {
                            let l = next(0, 8)?;
                            add_at(&mut patch.y, q, &unwave(l, 8, step, core(l)?));
                        }
                    }
                    cur.0[0].put(x, y, 16, &patch.y);
                }
                for c in 0..2 {
                    if t > 0 {
                        add(&mut patch.c[c], &unwave(next(c + 1, 8)?, 8, step * TINT, 0));
                    }
                    cur.0[c + 1].put(x / 2, y / 2, 8, &patch.c[c]);
                }
            }
        }
        smooth(cur, &s, delta);
        Ok(())
    }
}

fn add(p: &mut [u8], r: &[i32; 256]) {
    p.iter_mut().zip(r).for_each(|(p, r)| *p = (*p as i32 + r).clamp(0, 255) as u8);
}

/// До четвертинки `q` клаптика 16×16.
fn add_at(p: &mut [u8; 256], q: usize, r: &[i32; 256]) {
    for j in 0..8 {
        for i in 0..8 {
            let d = &mut p[(q / 2 * 8 + j) * 16 + q % 2 * 8 + i];
            *d = (*d as i32 + r[j * 8 + i]).clamp(0, 255) as u8;
        }
    }
}

// ---------- запис ----------

/// Скільки помилки (у квадратах кроку) варта одна двійкова цифра.
const PRICE: f32 = 0.12;
/// Наскільки помилка кольору дорожча за помилку світла: одна точка кольору - це чотири точки екрана.
const COLOR: f32 = 2.0;

impl Coded {
    /// Номер ядра, якщо його треба записати.
    fn core(&self) -> Option<i32> {
        (!self.levels.is_empty()).then_some(self.core as i32)
    }
}

struct Coded {
    levels: Vec<i32>,
    add: [i32; 256],
    bits: f32,
    core: usize,
    cost: f32,
}

fn log2(v: i32) -> f32 {
    static T: OnceLock<Vec<f32>> = OnceLock::new();
    T.get_or_init(|| (0..4096).map(|v| (v.max(1) as f32).log2()).collect())[v.min(4095) as usize]
}

/// Види списків хвиль: світло 16×16, світло 8×8, колір.
const KINDS: usize = 3;
const PLACES: usize = 12;
const HEATS: usize = 6;
/// Знаки: 0 - кінець списку, 1 - нуль, 2.. - рівень за модулем, останній - усе більше.
const SIGNS: usize = 12;

/// Скільки двійкових цифр справді займе рівень після таких сусідів: рахується з уже записаних клаптиків.
/// Потрібне лише запису, читач про це не знає.
#[derive(Clone)]
struct Rates {
    seen: Vec<[f32; SIGNS]>,
    bits: Vec<[f32; SIGNS]>,
    /// Те саме для ядер: [намальований][8×8 чи 16×16].
    core_seen: [[f32; CORES.len()]; 4],
    core_bits: [[f32; CORES.len()]; 4],
}

/// Де в списку: 0, 1, 2, 3-4, 5-7 ...
fn place(k: usize) -> usize {
    static T: OnceLock<Vec<u8>> = OnceLock::new();
    T.get_or_init(|| (0..=256).map(|k| [0, 1, 2, 3, 5, 8, 12, 18, 28, 42, 64, 110].iter().rposition(|&p| k >= p).unwrap() as u8).collect())[k] as usize
}

/// Що було щойно: рівень останньої хвилі (0, 1, 2+) і затухаюча сума попередніх.
#[derive(Clone, Copy, Default)]
struct Trail {
    last: usize,
    sum: u32,
}

impl Trail {
    fn after(self, m: i32) -> Trail {
        Trail { last: m.min(2) as usize, sum: self.sum * 3 / 4 + m.min(8) as u32 * 16 }
    }
    fn cell(self, kind: usize, k: usize) -> usize {
        let heat = match self.sum {
            0..6 => 0,
            6..14 => 1,
            14..26 => 2,
            26..44 => 3,
            44..80 => 4,
            _ => 5,
        };
        ((kind * PLACES + place(k)) * 3 + self.last) * HEATS + heat
    }
}

impl Rates {
    fn new() -> Rates {
        let n = KINDS * PLACES * 3 * HEATS;
        let seen = (0..n)
            .map(|i| {
                let (heat, last) = ((i % HEATS) as f32, i / HEATS % 3);
                let zero = 0.85 - 0.13 * heat;
                let end = if last > 0 { 0.2 } else if i / HEATS / 3 % PLACES == 0 { 0.4 } else { 0.0 };
                let r = 0.3 + 0.07 * heat;
                std::array::from_fn(|s| match s {
                    0 => 4.0 * end,
                    1 => 4.0 * (1.0 - end) * zero,
                    _ => 4.0 * (1.0 - end) * (1.0 - zero) * (1.0 - r) * r.powi(s as i32 - 2),
                })
            })
            .collect::<Vec<_>>();
        let mut r = Rates { bits: vec![[0.0; SIGNS]; n], seen, core_seen: [[1.0; CORES.len()]; 4], core_bits: [[0.0; CORES.len()]; 4] };
        r.refresh(1.0);
        r
    }
    /// Перераховує ціни; `keep` - скільки ваги лишити старому.
    fn refresh(&mut self, keep: f32) {
        self.refresh_cores(keep);
        for (n, b) in self.seen.iter_mut().zip(&mut self.bits) {
            let sum: f32 = n.iter().sum::<f32>() + 0.3;
            for (s, (n, b)) in n.iter_mut().zip(b).enumerate() {
                *b = (sum / (*n + 0.3 / SIGNS as f32)).log2() + if s > 1 { 1.0 } else { 0.0 };
                *n *= keep;
            }
        }
    }
    fn refresh_cores(&mut self, keep: f32) {
        for (n, b) in self.core_seen.iter_mut().zip(&mut self.core_bits) {
            let sum: f32 = n.iter().sum::<f32>() + 0.1 * n.len() as f32;
            for (n, b) in n.iter_mut().zip(b) {
                *b = (sum / (*n + 0.1)).log2();
                *n *= keep;
            }
        }
    }
    fn count(&mut self, kind: usize, levels: &[i32]) {
        let mut t = Trail::default();
        for (k, m) in levels.iter().enumerate() {
            let m = m.abs();
            self.seen[t.cell(kind, k)][(m as usize + 1).min(SIGNS - 1)] += 1.0;
            t = t.after(m);
        }
        self.seen[t.cell(kind, levels.len())][0] += 1.0;
    }
    fn of(&self, cell: usize, m: i32) -> f32 {
        let far = m - (SIGNS as i32 - 2);
        self.bits[cell][(m as usize + 1).min(SIGNS - 1)] + if far < 0 { 0.0 } else { 1.0 + 2.0 * log2(far + 1) }
    }
}

/// Різниця -> рівні хвиль. Шукає найдешевший шлях: помилка + ціна запису, де ціна рівня залежить
/// від попередніх (тому не кожна хвиля окремо, а три найкращі шляхи: після 0, після 1 і після більшого).
fn wave(diff: &[f32; 256], b: usize, step: f32, core: usize, kind: usize, price: f32, rates: &Rates) -> Coded {
    let scan = order(b);
    let (x, y) = CORES[core];
    let a = both(diff, &axis(b, x).soc, &axis(b, y).soc, b);
    let none = rates.bits[Trail::default().cell(kind, 0)][0];
    let nothing = || Coded { levels: vec![], add: [0; 256], bits: none, core: 0, cost: price * none };
    // Далі самі дрібні: хвиль там не буде.
    let Some(end) = scan.iter().rposition(|&i| a[i].abs() >= 0.5 * step) else { return nothing() };
    #[derive(Clone, Copy)]
    struct Path {
        cost: f32,
        bits: f32,
        trail: Trail,
    }
    // Помилка рахується відносно «самі нулі», тож кінець списку нічого не додає.
    let mut now: [Option<Path>; 3] = [Some(Path { cost: 0.0, bits: 0.0, trail: Trail::default() }), None, None];
    let mut back = [[(0u8, 0i32); 3]; 256];
    let mut best = (price * none, 0, 0, none);
    for (k, &i) in scan[..=end].iter().enumerate() {
        let q = a[i].abs() / step;
        let top = (q + 0.5) as i32;
        let mut next: [Option<Path>; 3] = [None; 3];
        for (from, p) in now.iter().enumerate() {
            let Some(p) = p else { continue };
            let cell = p.trail.cell(kind, k);
            for m in [0, top - 1, top] {
                if m < 0 || (top == 0 && m != 0) {
                    continue;
                }
                let bits = rates.of(cell, m);
                let e = m as f32;
                let cost = p.cost + e * (e - 2.0 * q) + price * bits;
                let to = m.min(2) as usize;
                if next[to].is_none_or(|n| cost < n.cost) {
                    next[to] = Some(Path { cost, bits: p.bits + bits, trail: p.trail.after(m) });
                    back[k][to] = (from as u8, m);
                }
            }
        }
        for (to, p) in next.iter().enumerate().skip(1) {
            let Some(p) = p else { continue };
            let close = rates.bits[p.trail.cell(kind, k + 1)][0];
            if p.cost + price * close < best.0 {
                best = (p.cost + price * close, k + 1, to, p.bits + close);
            }
        }
        now = next;
    }
    let (cost, n, mut at, bits) = best;
    if n == 0 {
        return nothing();
    }
    let mut levels = vec![0; n];
    for k in (0..n).rev() {
        let (from, m) = back[k][at];
        levels[k] = if a[scan[k]] < 0.0 { -m } else { m };
        at = from as usize;
    }
    Coded { levels, add: [0; 256], bits, core, cost }
}

fn sad(a: &[u8], b: &[u8]) -> i32 {
    a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>() as i32
}
fn ssd(a: &[u8], b: &[u8]) -> f32 {
    a.iter().zip(b).map(|(a, b)| (a.abs_diff(*b) as i32).pow(2)).sum::<i32>() as f32
}

/// Один зі способів передати клаптик.
struct Choice {
    kind: usize,
    cost: f32,
    mv: Move,
    guess: Vec<i32>,
    patch: Patch,
    waves: [Vec<Vec<i32>>; 3],
    cores: Vec<i32>,
}

#[derive(Clone, Copy)]
struct Job<'a> {
    src: &'a Picture,
    refs: Refs<'a>,
    step: f32,
    price: f32,
    motion: bool,
    rates: Option<&'a Rates>,
    delta: f64,
    key: bool,
}

fn mv_bits(d: Mv) -> f32 {
    let one = |v: i32| if v == 0 { 0.7 } else { 2.5 + 1.8 * log2(v.abs()) };
    one(d.0) + one(d.1)
}
fn minus(a: Mv, b: Mv) -> Mv {
    (a.0 - b.0, a.1 - b.1)
}

fn part(p: &[u8; 256], q: usize) -> [u8; 64] {
    std::array::from_fn(|i| p[(q / 2 * 8 + i / 8) * 16 + q % 2 * 8 + i % 8])
}

impl Job<'_> {
    fn with<'a>(&'a self, fine: bool, rates: &'a Rates) -> Job<'a> {
        let step = steps(self.delta, self.key, fine);
        Job { step, price: PRICE * step * step, rates: Some(rates), ..*self }
    }
    fn wave(&self, d: &[i32], b: usize, kind: usize, drawn: bool) -> Coded {
        let (step, price) = if kind == 2 { (self.step * TINT, self.price / COLOR) } else { (self.step, self.price) };
        let (price, rates) = (price / (step * step), self.rates.unwrap());
        let mut a = [0f32; 256];
        d.iter().zip(&mut a).for_each(|(d, a)| *a = *d as f32);
        let mut best = wave(&a, b, step, 0, kind, price, rates);
        if kind < 2 && !best.levels.is_empty() {
            let bits = &rates.core_bits[drawn as usize * 2 + (b == 16) as usize];
            best.bits += bits[0];
            best.cost += price * bits[0];
            for core in 1..if b == 8 { CORES.len() } else { 1 } {
                let mut c = wave(&a, b, step, core, kind, price, rates);
                c.bits += bits[core];
                c.cost += price * bits[core];
                if !c.levels.is_empty() && c.cost < best.cost {
                    best = c;
                }
            }
        }
        best.add = unwave(&best.levels, b, step, best.core);
        best
    }

    fn source(&self, x: usize, y: usize) -> Patch {
        let c = |k: usize| *self.src.0[k].get::<8>(x / 2, y / 2).as_flattened().first_chunk().unwrap();
        Patch { y: *self.src.0[0].get::<16>(x, y).as_flattened().first_chunk().unwrap(), c: [c(1), c(2)] }
    }

    /// Найкращий рух клаптика b×b з місця (x, y): спершу цілі точки, потім половинки й чверті.
    fn search(&self, want: &[u8], x: usize, y: usize, b: usize, from: &[Mv], expect: Mv, l: usize) -> (Mv, f32) {
        let p = &self.refs.pic[l].0[0];
        let weight = self.price.sqrt() * 0.8;
        let mut buf = [0u8; 256];
        let mut cost = |m: Mv| {
            let (fx, fy) = (x as i32 + (m.0 >> 2), y as i32 + (m.1 >> 2));
            let whole = m.0 & 3 == 0 && m.1 & 3 == 0;
            if whole && fx >= 0 && fy >= 0 && fx as usize + b <= p.w && fy as usize + b <= p.h {
                let from = &p.d[fy as usize * p.w + fx as usize..];
                let s: i32 = want.chunks_exact(b).zip(from.chunks(p.w)).map(|(a, r)| sad(a, &r[..b])).sum();
                return s as f32 + weight * mv_bits(minus(m, expect));
            }
            moved(p, x as i32 * 4 + m.0, y as i32 * 4 + m.1, 4, b, &mut buf);
            sad(&buf[..b * b], want) as f32 + weight * mv_bits(minus(m, expect))
        };
        let limit = |m: Mv| {
            let f = |v: i32, at: usize, n: usize| v.clamp(-(at as i32 + 8) * 4, (n as i32 - at as i32 - 8) * 4);
            (f(m.0, x, p.w), f(m.1, y, p.h))
        };
        let mut best = (f32::MAX, (0, 0));
        let mut seen: Vec<Mv> = Vec::new();
        for &m in from {
            let m = limit(m);
            if !seen.contains(&m) {
                seen.push(m);
                best = best.min_with(cost(m), m);
            }
        }
        for step in [32, 16, 8, 4, 2, 1] {
            // Великі кроки - лише коли поки що погано.
            if step > 4 && best.0 < (b * b) as f32 * 2.0 {
                continue;
            }
            for _ in 0..if step >= 4 { 8 } else { 2 } {
                let at = best.1;
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                    if step > 4 && dx * dy != 0 {
                        continue;
                    }
                    let m = limit((at.0 + dx * step, at.1 + dy * step));
                    if !seen.contains(&m) {
                        seen.push(m);
                        best = best.min_with(cost(m), m);
                    }
                }
                if best.1 == at {
                    break;
                }
            }
        }
        (best.1, best.0)
    }

    /// Дописує хвилі до здогаду `patch` і рахує ціну.
    fn finish(&self, want: &Patch, kind: usize, mv: Move, mut patch: Patch, head: f32) -> Choice {
        let mut w: [Vec<Vec<i32>>; 3] = Default::default();
        let mut cores = vec![];
        let mut bits = head;
        let mut d = [0i32; 256];
        if kind == 1 {
            d.iter_mut().zip(want.y.iter().zip(&patch.y)).for_each(|(d, (a, b))| *d = *a as i32 - *b as i32);
            let c = self.wave(&d, 16, 0, false);
            cores.extend(c.core());
            add(&mut patch.y, &c.add);
            bits += c.bits;
            w[0].push(c.levels);
        } else if kind < 4 {
            for q in 0..4 {
                let (a, b) = (part(&want.y, q), part(&patch.y, q));
                d.iter_mut().zip(a.iter().zip(&b)).for_each(|(d, (a, b))| *d = *a as i32 - *b as i32);
                let c = self.wave(&d[..64], 8, 1, false);
                cores.extend(c.core());
                add_at(&mut patch.y, q, &c.add);
                bits += c.bits;
                w[0].push(c.levels);
            }
        }
        for k in 0..2 {
            d.iter_mut().zip(want.c[k].iter().zip(&patch.c[k])).for_each(|(d, (a, b))| *d = *a as i32 - *b as i32);
            let c = self.wave(&d[..64], 8, 2, false);
            add(&mut patch.c[k], &c.add);
            bits += c.bits;
            w[k + 1].push(c.levels);
        }
        Choice { kind, cost: self.loss(want, &patch) + self.price * bits, mv, guess: vec![], patch, waves: w, cores }
    }

    fn loss(&self, a: &Patch, b: &Patch) -> f32 {
        ssd(&a.y, &b.y) + COLOR * (ssd(&a.c[0], &b.c[0]) + ssd(&a.c[1], &b.c[1]))
    }

    fn chroma_guess(&self, cur: &Picture, want: &Patch, x: usize, y: usize) -> (usize, [[u8; 64]; 2]) {
        let tries = (0..GUESSES).map(|g| {
            let mut c = [[0u8; 64]; 2];
            for k in 0..2 {
                guess(&cur.0[k + 1], x / 2, y / 2, 8, g, true, &mut c[k]);
            }
            (sad(&c[0], &want.c[0]) + sad(&c[1], &want.c[1]), g, c)
        });
        let (_, g, c) = tries.min_by_key(|t| t.0).unwrap();
        (g, c)
    }

    /// Намалювати заново. `cur` змінюється лише на місці самого клаптика.
    fn fresh(&self, cur: &mut Picture, want: &Patch, x: usize, y: usize) -> Choice {
        let (cg, chroma) = self.chroma_guess(cur, want, x, y);
        let pick = |cur: &Picture, want: &[u8], px, py, b: usize, wide| {
            let mut list: Vec<(i32, usize, [u8; 256])> = (0..GUESSES)
                .map(|g| {
                    let mut o = [0u8; 256];
                    guess(&cur.0[0], px, py, b, g, wide, &mut o);
                    (sad(&o[..b * b], want), g, o)
                })
                .collect();
            list.sort_by_key(|t| t.0);
            list.truncate(2);
            list
        };
        let mut best: Option<Choice> = None;
        for (_, g, o) in pick(cur, &want.y, x, y, 16, true) {
            let mut d = [0i32; 256];
            d.iter_mut().zip(want.y.iter().zip(&o)).for_each(|(d, (a, b))| *d = *a as i32 - *b as i32);
            let c = self.wave(&d, 16, 0, true);
            let mut p = Patch { y: o, c: chroma };
            add(&mut p.y, &c.add);
            let mut r = self.finish(want, 4, STAY, p, c.bits + 5.0);
            r.cores = c.core().into_iter().collect();
            r.waves[0] = vec![c.levels];
            r.guess = vec![g as i32, cg as i32];
            if best.as_ref().is_none_or(|b| r.cost < b.cost) {
                best = Some(r);
            }
        }
        let (mut p, mut bits, mut levels, mut guesses) = (Patch { y: [0; 256], c: chroma }, 6.0, vec![], vec![]);
        let mut cores = vec![];
        for q in 0..4 {
            let (px, py) = (x + q % 2 * 8, y + q / 2 * 8);
            let want8 = part(&want.y, q);
            let mut top: Option<(f32, Coded, [u8; 64], i32)> = None;
            for (_, g, o) in pick(cur, &want8, px, py, 8, q != 3) {
                let mut d = [0i32; 64];
                d.iter_mut().zip(want8.iter().zip(&o)).for_each(|(d, (a, b))| *d = *a as i32 - *b as i32);
                let c = self.wave(&d, 8, 1, true);
                let mut o: [u8; 64] = o[..64].try_into().unwrap();
                add(&mut o, &c.add);
                let cost = ssd(&o, &want8) + self.price * c.bits;
                if top.as_ref().is_none_or(|t| cost < t.0) {
                    top = Some((cost, c, o, g as i32));
                }
            }
            let (_, c, o, g) = top.unwrap();
            cur.0[0].put(px, py, 8, &o);
            paste(&mut p.y, 16, q % 2 * 8, q / 2 * 8, 8, &o);
            bits += c.bits + 2.2;
            cores.extend(c.core());
            levels.push(c.levels);
            guesses.push(g);
        }
        guesses.push(cg as i32);
        let mut r = self.finish(want, 5, STAY, p, bits);
        r.waves[0] = levels;
        r.cores = cores;
        r.guess = guesses;
        let b = best.unwrap();
        if r.cost < b.cost { r } else { b }
    }

    /// Клаптик із попереднього кадру: найкращий рух і хвилі. Від сусідів у цьому кадрі не залежить,
    /// тож рядки рахуються паралельно; `expect` - лише припущення, від чого відлічуватиметься рух.
    /// None - досить самого зсуву (`still` - зсув, з яким різниці майже нема).
    fn inter(&self, want: &Patch, x: usize, y: usize, from: &[[Mv; 2]], expect: [Mv; 2]) -> Inter {
        let mut p = BLANK;
        for &m in &from[..from.len().min(3)] {
            for dir in self.dirs() {
                let m = self.whole(dir, m);
                predict(&self.refs, x, y, &m, &mut p);
                if self.close(self.loss(want, &p)) {
                    return Inter { mv: m, best: None, left: 0 };
                }
            }
        }
        // Звідки краще: з кожного окремо чи з обох разом.
        let weight = self.price.sqrt() * 0.8;
        let mut tops = Vec::with_capacity(3);
        let mut pair = [(0, 0); 2];
        for l in 0..1 + self.refs.two as usize {
            let from: Vec<Mv> = from.iter().map(|m| m[l]).collect();
            let c = if self.motion { self.search(&want.y, x, y, 16, &from, expect[l], l) } else { ((0, 0), 0.0) };
            pair[l] = c.0;
            let mut m = [c.0; 2];
            m[1 - l] = self.refs.scale(c.0, 1 - l);
            let m = self.whole(l as u8 + 1, m);
            predict(&self.refs, x, y, &m, &mut p);
            let left = sad(&p.y, &want.y);
            let head = mv_bits(minus(c.0, expect[l]));
            tops.push((left as f32 + weight * head, left, head, m, p.clone(), c.1));
        }
        let single = tops.iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|t| (t.3, t.5)).unwrap();
        if self.refs.two {
            // Другий кадр має доповнити перший: шукаємо, з чим середнє найближче до потрібного.
            let (a, b) = (&tops[0], &tops[1]);
            let l = (a.0 < b.0) as usize;
            let (keep, other) = if l == 1 { (a, b) } else { (b, a) };
            let mut both = vec![pair];
            if self.motion && other.0 < keep.0 * 3.0 {
                let aim: [u8; 256] = std::array::from_fn(|i| (2 * want.y[i] as i32 - keep.4.y[i] as i32).clamp(0, 255) as u8);
                let (v, _) = self.search(&aim, x, y, 16, &[pair[l], single.0.mv[l][0], expect[l]], expect[l], l);
                pair[l] = v;
                both.push(pair);
            }
            for pair in both {
                let m = self.whole(0, pair);
                predict(&self.refs, x, y, &m, &mut p);
                let left = sad(&p.y, &want.y);
                let head = mv_bits(minus(pair[0], expect[0])) + mv_bits(minus(pair[1], expect[1]));
                tops.push((left as f32 + weight * head, left, head, m, p.clone(), 0.0));
            }
        }
        let (_, left, head, mv, p, _) = tops.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        let head = head + 2.0;
        let one = self.finish(want, 1, mv, p.clone(), head);
        let two = self.finish(want, 2, mv, p, head + 0.5);
        let mut best = if two.cost < one.cost { two } else { one };
        if self.motion && left > 256 * 2 {
            let (mut m, whole) = single;
            let l = m.dir as usize - 1;
            let (mv, expect) = (m.mv[l][0], expect[l]);
            let mut sum = 0.0;
            for q in 0..4 {
                let w = part(&want.y, q);
                let (v, c) = self.search(&w, x + q % 2 * 8, y + q / 2 * 8, 8, &[mv, expect, (0, 0)], mv, l);
                m.mv[l][q] = v;
                sum += c;
            }
            if sum < whole {
                // Ціна руху приблизно: від сусідньої четвертинки.
                let v = &m.mv[l];
                let near = [expect, v[0], v[0], v[2]];
                let head = v.iter().zip(near).fold(3.0, |h, (m, n)| h + mv_bits(minus(*m, n)));
                self.refs.fill(&mut m);
                let mut p = BLANK;
                predict(&self.refs, x, y, &m, &mut p);
                let c = self.finish(want, 3, m, p, head);
                if c.cost < best.cost {
                    best = c;
                }
            }
        }
        Inter { mv: best.mv, best: Some(best), left }
    }

    /// Звідки взагалі можна брати.
    fn dirs(&self) -> std::ops::Range<u8> {
        if self.refs.two { 0..3 } else { 1..2 }
    }

    /// Увесь клаптик їде разом.
    fn whole(&self, dir: u8, m: [Mv; 2]) -> Move {
        let mut m = Move { dir, mv: m.map(|m| [m; 4]) };
        self.refs.fill(&mut m);
        m
    }

    /// Майже без різниці: далі не шукаємо.
    fn close(&self, loss: f32) -> bool {
        loss < 384.0 * (self.step * 0.12).powi(2).min(1.0)
    }

    fn choose(&self, cur: &mut Picture, want: &Patch, mx: usize, my: usize, s: &Shape, found: Option<Inter>) -> Choice {
        let (x, y) = (mx * MB, my * MB);
        let Some(found) = found else { return self.fresh(cur, want, x, y) };
        let expect = s.expect(mx * 2, my * 2, 2);
        let dir_price = |dir: u8| if self.refs.two { self.price * s.dir_bits(mx, my, dir) } else { 0.0 };
        let mut skip: Option<Choice> = None;
        let mut near = false;
        for dir in self.dirs() {
            let mut p = BLANK;
            let mv = self.whole(dir, expect);
            predict(&self.refs, x, y, &mv, &mut p);
            let loss = self.loss(want, &p);
            let cost = loss + dir_price(dir);
            if skip.as_ref().is_none_or(|s| cost < s.cost) {
                near = self.close(loss);
                skip = Some(Choice { kind: 0, cost, mv, guess: vec![], patch: p, waves: Default::default(), cores: vec![] });
            }
        }
        let mut skip = skip.unwrap();
        if near {
            return skip;
        }
        skip.cost += self.price * 0.3;
        let Some(mut best) = found.best else {
            // Різниці майже нема, але рух не той, що очікує читач: його треба записати.
            let mut p = BLANK;
            predict(&self.refs, x, y, &found.mv, &mut p);
            let head = (0..2).filter(|l| found.mv.uses(*l)).map(|l| mv_bits(minus(found.mv.mv[l][0], expect[l]))).sum::<f32>();
            let mut c = self.finish(want, 1, found.mv, p, 2.0 + head);
            c.cost += dir_price(found.mv.dir);
            return if c.cost < skip.cost { c } else { skip };
        };
        best.cost += dir_price(best.mv.dir);
        let good = best.cost;
        let mut best = if best.cost < skip.cost { best } else { skip };
        // Малювати заново варто, лише коли попередній кадр помагає не краще за рівну пляму.
        if good > 384.0 * self.step * self.step * 0.05 && found.left * REDO.0 > dev(want) * REDO.1 {
            let mut c = self.fresh(cur, want, x, y);
            c.cost += self.price * 3.0;
            if c.cost < best.cost {
                best = c;
            }
        }
        best
    }
}

const REDO: (i32, i32) = (10, 7);

/// Клаптик, намальований заново, нікуди не їде.
const STAY: Move = Move { dir: 1, mv: [[(0, 0); 4]; 2] };

struct Inter {
    mv: Move,
    best: Option<Choice>,
    left: i32,
}

/// Чи рівне місце: там будь-який слід видно, тож крок дрібніший.
fn flat(p: &Patch) -> bool {
    dev(p) < 256 * 3
}

/// Наскільки клаптик відрізняється від рівної плями.
fn dev(p: &Patch) -> i32 {
    let mean = (p.y.iter().map(|&v| v as i32).sum::<i32>() / 256) as u8;
    p.y.iter().map(|&v| v.abs_diff(mean) as i32).sum()
}

/// Кадр у черзі запису.
#[derive(Clone, Copy)]
struct Turn {
    t: usize,
    /// Опорні кадри: з минулого і, якщо є, з майбутнього.
    past: usize,
    next: Option<usize>,
    /// Ті, що мають однакове число, один від одного не залежать.
    wave: usize,
    /// Крок у 37-х частках.
    q: i32,
}

/// Через скільки кадрів стоять кадри, що спираються лише на минуле.
const JUMP: usize = 8;
/// Крок у 37-х частках: на кадр, від якого залежить менше інших, точність марнувати не варто.
const CASCADE: [i32; 4] = [37, 50, 62, 76];
/// Те саме для короткого хвоста шматка: там економія не встигає окупитись.
const SHORT: [i32; 2] = [44, 50];

/// Черга: спершу кадр через `jump`, потім посередині між готовими, і так до сусідніх.
fn queue(n: usize) -> Vec<Turn> {
    let mut v = vec![Turn { t: 0, past: 0, next: None, wave: 0, q: 37 }];
    fn between(v: &mut Vec<Turn>, a: usize, b: usize, wave: usize, q: &[i32]) {
        if b - a < 2 {
            return;
        }
        let t = (a + b) / 2;
        v.push(Turn { t, past: a, next: Some(b), wave, q: q[0] });
        between(v, a, t, wave + 1, &q[1..]);
        between(v, t, b, wave + 1, &q[1..]);
    }
    let mut a = 0;
    while a + 1 < n {
        let b = (a + JUMP).min(n - 1);
        let wave = v.iter().map(|x| x.wave).max().unwrap() + 1;
        v.push(Turn { t: b, past: a, next: None, wave, q: CASCADE[0] });
        between(&mut v, a, b, wave + 1, if b - a > JUMP / 2 { &CASCADE[1..] } else { &SHORT });
        a = b;
    }
    v
}

/// Рух між сусідніми кадрами оригіналу: звідси беруться здогади для далеких опорних кадрів.
struct Route {
    mw: usize,
    mh: usize,
    /// [кадр][клаптик]: звідки він приїхав з попереднього кадру.
    step: Vec<Vec<Mv>>,
}

impl Route {
    fn new(frames: &[Picture], moves: &[Mv]) -> Route {
        let (mw, mh) = (frames[0].0[0].w / MB, frames[0].0[0].h / MB);
        let step = (0..frames.len())
            .into_par_iter()
            .map(|i| {
                if i == 0 {
                    return vec![];
                }
                let pic = &frames[i - 1];
                let job = Job { src: &frames[i], refs: Refs { pic: [pic; 2], dist: [1; 2], two: false }, step: 4.0, price: 4.0, motion: true, rates: None, delta: 0.0, key: false };
                let mut v: Vec<Mv> = Vec::with_capacity(mw * mh);
                let cam = (moves[i].0 * 4, moves[i].1 * 4);
                for k in 0..mw * mh {
                    let (mx, my) = (k % mw, k / mw);
                    let want = frames[i].0[0].get::<16>(mx * MB, my * MB);
                    let left = if mx > 0 { v[k - 1] } else { cam };
                    let up = if my > 0 { v[k - mw] } else { cam };
                    v.push(job.search(want.as_flattened(), mx * MB, my * MB, 16, &[left, up, cam, (0, 0)], left, 0).0);
                }
                v
            })
            .collect();
        Route { mw, mh, step }
    }

    /// Звідки клаптик кадру `t` приїхав з кадру `r`.
    fn from(&self, t: usize, r: usize, mx: usize, my: usize) -> Mv {
        let mut m = (0, 0);
        let at = |m: Mv| {
            let f = |k: usize, d: i32, n: usize| ((k * 64) as i32 + 32 + d).div_euclid(64).clamp(0, n as i32 - 1) as usize;
            f(my, m.1, self.mh) * self.mw + f(mx, m.0, self.mw)
        };
        for k in (r + 1..=t).rev() {
            let d = self.step[k][at(m)];
            m = (m.0 + d.0, m.1 + d.1);
        }
        for k in t + 1..=r {
            let d = self.step[k][at(m)];
            m = (m.0 - d.0, m.1 - d.1);
        }
        m
    }
}

type Lists = [Vec<Vec<i32>>; LISTS];

struct Done {
    pic: Picture,
    lists: Lists,
    /// Ціни для наступних кадрів.
    rates: Rates,
}

/// Один кадр: намальований так, як його побачить читач, і списки чисел.
fn frame(src: &Picture, turn: &Turn, refs: Refs, trail: &Route, delta: f64, motion: bool, mut rates: Rates) -> Done {
    let key = turn.t == 0;
    let mut cur = Picture(src.0.clone());
    let mut s = Shape::new(&cur);
    let (mw, mh) = (s.mw, s.mh);
    let mut lists: Lists = Default::default();
    [0, 1, 2, 3, 7].iter().for_each(|&k| lists[k] = vec![vec![]; mh]);
    if refs.two {
        lists[8] = vec![vec![]; mh];
    }
    let base = Job { src, refs, delta, key, motion, step: 0.0, price: 0.0, rates: None };
    let ready: Vec<Vec<(Patch, bool, Option<Inter>)>> = (0..mh)
        .into_par_iter()
        .map(|my| {
            let mut left = None;
            let one = |mx: usize| {
                let want = base.source(mx * MB, my * MB);
                let fine = flat(&want);
                let found = (!key).then(|| {
                    let guess = |x: usize, y: usize| {
                        let a = trail.from(turn.t, turn.past, x, y);
                        [a, turn.next.map_or(a, |n| trail.from(turn.t, n, x, y))]
                    };
                    let here = guess(mx, my);
                    let expect = left.unwrap_or(here);
                    let mut from = vec![expect];
                    let near = [here, [(0, 0); 2], guess((mx + 1).min(mw - 1), my), guess(mx, my.max(1) - 1), guess(mx, (my + 1).min(mh - 1))];
                    for m in near {
                        if !from.contains(&m) {
                            from.push(m);
                        }
                    }
                    let f = base.with(fine, &rates).inter(&want, mx * MB, my * MB, &from, expect);
                    left = Some([f.mv.mv[0][0], f.mv.mv[1][0]]);
                    f
                });
                (want, fine, found)
            };
            (0..mw).map(one).collect()
        })
        .collect();
    for (my, row) in ready.into_iter().enumerate() {
        for (mx, (want, fine, found)) in row.into_iter().enumerate() {
            let c = base.with(fine, &rates).choose(&mut cur, &want, mx, my, &s, found);
            let (x, y) = (mx * MB, my * MB);
            cur.0[0].put(x, y, 16, &c.patch.y);
            (0..2).for_each(|k| cur.0[k + 1].put(x / 2, y / 2, 8, &c.patch.c[k]));
            let kind = c.kind + if fine && c.kind > 0 { 6 } else { 0 };
            s.kind[my * mw + mx] = kind as u8;
            lists[0][my].push(kind as i32);
            lists[1][my].extend(c.guess);
            if c.kind < 4 && refs.two {
                lists[8][my].push(c.mv.dir as i32);
            }
            s.set(mx, my, None);
            for k in 0..[0, 1, 1, 4, 0, 0][c.kind] {
                let (qx, qy) = (mx * 2 + k % 2, my * 2 + k / 2);
                let e = s.expect(qx, qy, if c.kind == 3 { 1 } else { 2 });
                for l in (0..2).filter(|l| c.mv.uses(*l)) {
                    let d = minus(c.mv.mv[l][k], e[l]);
                    lists[2][my].push(d.0);
                    lists[3][my].push(d.1);
                }
                s.mv[qy * 2 * mw + qx] = Some([c.mv.mv[0][k], c.mv.mv[1][k]]);
            }
            s.set(mx, my, (c.kind < 4).then_some(c.mv));
            let at = (c.kind > 3) as usize * 2 + matches!(c.kind, 1 | 4) as usize;
            c.cores.iter().for_each(|&k| rates.core_seen[at][k as usize] += 1.0);
            lists[7][my].extend(c.cores);
            for (k, (l, w)) in lists[4..7].iter_mut().zip(c.waves).enumerate() {
                let kind = if k > 0 { 2 } else { !matches!(c.kind, 1 | 4) as usize };
                w.iter().for_each(|w| rates.count(kind, w));
                l.extend(w);
            }
        }
        if key {
            rates.refresh(1.0);
        }
    }
    smooth(&mut cur, &s, delta);
    rates.refresh(0.7);
    Done { pic: cur, lists, rates }
}

/// Записує шматок. `moves[i]` - рух камери між кадрами i-1 та i, у точках. Повертає ще й кількість хвиль.
pub fn encode(frames: &[Picture], moves: &[Mv], delta37: i64, motion: bool) -> (Vec<u8>, usize) {
    let (turns, done) = compute(frames, moves, delta37, motion);
    write(&turns, &done, delta37)
}

fn compute(frames: &[Picture], moves: &[Mv], delta37: i64, motion: bool) -> (Vec<Turn>, Vec<Option<Done>>) {
    let delta = delta37 as f64 / DELTA_DEN as f64;
    let turns = queue(frames.len());
    let trail = if motion { Route::new(frames, moves) } else { Route { mw: 1, mh: 1, step: vec![vec![(0, 0)]; frames.len()] } };
    let mut done: Vec<Option<Done>> = frames.iter().map(|_| None).collect();
    for wave in 0..=turns.iter().map(|t| t.wave).max().unwrap() {
        let now: Vec<&Turn> = turns.iter().filter(|t| t.wave == wave).collect();
        let made: Vec<_> = now
            .par_iter()
            .map(|t| {
                let pic = |i: usize| done[i].as_ref().map_or(&frames[0], |d| &d.pic);
                let far = |i: usize| t.t as i32 - i as i32;
                let next = t.next.unwrap_or(t.past);
                let refs = Refs { pic: [pic(t.past), pic(next)], dist: [far(t.past), far(next)], two: t.next.is_some() };
                let rates = done[t.past].as_ref().map_or_else(Rates::new, |d| d.rates.clone());
                frame(&frames[t.t], t, refs, &trail, delta * t.q as f64 / 37.0, motion, rates)
            })
            .collect();
        now.iter().zip(made).for_each(|(t, d)| done[t.t] = Some(d));
    }
    (turns, done)
}

fn write(turns: &[Turn], done: &[Option<Done>], delta37: i64) -> (Vec<u8>, usize) {
    let mut o = Writer::default();
    let mut total = 0;
    o.open();
    o.int(turns.len() as i64);
    o.ratio(delta37, DELTA_DEN);
    o.open();
    for t in turns {
        o.int(t.t as i64);
        o.int(t.q as i64);
    }
    o.close();
    o.open();
    for t in turns {
        o.open();
        for (k, l) in done[t.t].as_ref().unwrap().lists.iter().enumerate() {
            o.open();
            for r in l {
                o.open();
                r.iter().for_each(|&v| o.int(v as i64));
                o.close();
                if (4..7).contains(&k) {
                    total += r.iter().filter(|v| **v != 0).count();
                }
            }
            o.close();
        }
        o.close();
    }
    o.close();
    o.close();
    (pack::pack_grid(&o.out), total)
}

trait MinWith {
    fn min_with(self, cost: f32, m: Mv) -> Self;
}
impl MinWith for (f32, Mv) {
    fn min_with(self, cost: f32, m: Mv) -> Self {
        if cost < self.0 { (cost, m) } else { self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Читач мусить бачити точно ту картинку, від якої кодер рахував наступні кадри, інакше помилка росте.
    #[test]
    fn reader_sees_what_writer_saw() {
        let (w, h) = (112, 80);
        let mut seed = 37u32;
        let mut noise = || {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            (seed >> 16) as i32 % 15 - 7
        };
        let frames: Vec<Picture> = (0..21)
            .map(|i| {
                let rgb: Vec<u8> = (0..w * h)
                    .flat_map(|p| {
                        let (x, y) = ((p % w) as i32 + i * 2, (p / w) as i32 + i / 2);
                        let ball = ((p % w) as i32 - 100 + i * 4).pow(2) + ((p / w) as i32 - 40).pow(2) < 200;
                        let v = if ball { 230 } else { 90 + (x * 7 % 50) + (y * y / 9 % 60) };
                        [v + noise(), v / 2 + noise(), 200 - v / 2 + noise()].map(|v| v.clamp(0, 255) as u8)
                    })
                    .collect();
                Picture::from_rgb(&rgb, w, h)
            })
            .collect();
        for delta37 in [90, 370, 1480] {
            let (turns, done) = compute(&frames, &[(0, 0); 21], delta37, true);
            let (bytes, _) = write(&turns, &done, delta37);
            let mut at = 0;
            Segment::read(&bytes)
                .unwrap()
                .draw(w, h, &mut |p| {
                    let mine = &done[at].as_ref().unwrap().pic;
                    assert!((0..3).all(|c| p.0[c].d == mine.0[c].d), "крок {delta37}, кадр {at}: картинки різні");
                    at += 1;
                    true
                })
                .unwrap();
            assert_eq!(at, 21);
        }
    }
}
