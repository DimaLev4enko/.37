//! Стискач списків відео v1: знає, що число - це вид клаптика, рух чи хвиля, і де воно на картинці.

use crate::flow::{CORES, Move, Shape, fill, order, stretch};
use rayon::prelude::*;
use std::sync::OnceLock;

pub const LISTS: usize = 9;
pub type Lists = [Vec<Vec<i32>>; LISTS];

// ---------- двійковий кодер ----------

pub trait Coder {
    /// `p` - імовірність одиниці з 65536. При читанні `bit` ігнорується.
    fn bit(&mut self, p: u32, bit: u32) -> u32;
    /// Дані скінчились раніше, ніж треба.
    fn broken(&self) -> bool {
        false
    }
}

// ---------- змішувач ----------

const TOP: i32 = 2838;

struct Luts {
    squash: Vec<u16>,
    stretch: Vec<i16>,
    rate: Vec<u32>,
    lr: Vec<i32>,
    q: Vec<u8>,
}

fn luts() -> &'static Luts {
    static L: OnceLock<Luts> = OnceLock::new();
    L.get_or_init(|| {
        // Лише множення й ділення: за IEEE вони всюди однакові до біта.
        let e = 1.003_913_889_338_347_6f64; // e^(1/256)
        let mut up = vec![1f64; TOP as usize + 1];
        for i in 1..up.len() {
            up[i] = up[i - 1] * e;
        }
        let squash: Vec<u16> = (-TOP..=TOP)
            .map(|d| {
                let r = up[d.unsigned_abs() as usize];
                let p = if d >= 0 { r / (1.0 + r) } else { 1.0 / (1.0 + r) };
                (p * 65536.0) as u32 as f64
            })
            .map(|p| (p as u32).clamp(1, 65535) as u16)
            .collect();
        let mut stretch = vec![TOP as i16; 65536];
        let mut from = 0usize;
        for (i, &s) in squash.iter().enumerate() {
            while from <= s as usize {
                stretch[from] = (i as i32 - TOP) as i16;
                from += 1;
            }
        }
        let rate = (0..1024).map(|n| (65536.0 / (n as f64 + 1.6)) as u32).collect();
        let q = (0..1024).map(|i| match i {
            0..=4 => i as u8,
            5..=6 => 5,
            7..=9 => 6,
            10..=14 => 7,
            15..=22 => 8,
            23..=40 => 9,
            41..=90 => 10,
            91..=180 => 11,
            181..=360 => 12,
            361..=720 => 13,
            _ => 14,
        }).collect();
        let lr = (0..1024).map(|n| 8 + 16 * 64 / (64 + n)).collect();
        Luts { lr, squash, stretch, rate, q }
    })
}

/// Сходинка величини: 0..=11.
fn q(l: &Luts, v: u32) -> u32 {
    l.q[v.min(1023) as usize] as u32
}

/// Величина в 1/1024 -> сходинка, по дві на подвоєння: 0..=31.
fn level(v: u32) -> u32 {
    let v = v + 8;
    let e = 31 - v.leading_zeros();
    (2 * (e - 3) + (v >> (e - 1) & 1)).min(31)
}

const SETS: usize = 3;

struct Net<const N: usize, const R: usize> {
    t: Vec<u32>,
    w: Vec<[i32; N]>,
    wn: Vec<u16>,
    /// Вага наборів у підсумку.
    top: Vec<[i32; SETS]>,
    apm: Vec<u16>,
    ctx: [u32; N],
    sel: [u32; SETS],
    fix: [u32; 2],
    limit: u32,
    l: &'static Luts,
}

const SEL: usize = 256;
const APM: usize = 1024;

impl<const N: usize, const R: usize> Net<N, R> {
    fn new(limit: u32) -> Self {
        let l = luts();
        let row: Vec<u16> = (0..33).map(|i| l.squash[(((i - 16) * 170) + TOP).clamp(0, 2 * TOP) as usize]).collect();
        Net {
            t: vec![1 << 31; N * R * 16],
            w: vec![[90 * 1000 / N as i32; N]; SETS * SEL * 16],
            wn: vec![0; SETS * SEL * 16],
            top: vec![[65536 / SETS as i32; SETS]; 16],
            apm: row.iter().copied().cycle().take(33 * APM * 2).collect(),
            ctx: [0; N],
            sel: [0; SETS],
            fix: [0; 2],
            limit,
            l,
        }
    }

    fn bit(&mut self, c: &mut impl Coder, node: u32, bit: u32) -> u32 {
        let l = self.l;
        let mut slot = [0usize; N];
        let mut st = [0i32; N];
        for i in 0..N {
            slot[i] = (i * R + (self.ctx[i] as usize & (R - 1))) * 16 + node as usize;
            let v = self.t[slot[i]];
            st[i] = l.stretch[(v >> 16) as usize] as i32;
        }
        let mut set = [0usize; SETS];
        let mut dots = [0i32; SETS];
        for s in 0..SETS {
            set[s] = (s * SEL + (self.sel[s] as usize & (SEL - 1))) * 16 + node as usize;
            let w = &self.w[set[s]];
            let mut d = 0i32;
            for i in 0..N {
                d += (st[i] * w[i]) >> 4;
            }
            dots[s] = (d >> 12).clamp(-TOP, TOP);
        }
        let tw = &mut self.top[node as usize];
        let d = (0..SETS).map(|s| dots[s] * tw[s]).sum::<i32>() >> 16;
        let d = d.clamp(-TOP, TOP);
        let p = l.squash[(d + TOP) as usize] as i32;
        // Поправка: що насправді бувало за такої впевненості.
        let x = (d + 16 * 170) .clamp(0, 32 * 170 - 1);
        let (j, f) = ((x / 170) as usize, x % 170);
        let mut fin = p * 2;
        let mut at = [0usize; 2];
        for k in 0..2 {
            let b = (k * APM + (self.fix[k] as usize * 16 + node as usize & (APM - 1))) * 33 + j;
            at[k] = b + (f >= 85) as usize;
            fin += (self.apm[b] as i32 * (170 - f) + self.apm[b + 1] as i32 * f) / 170;
        }
        let fin = ((fin + 2) >> 2).clamp(16, 65536 - 16);
        let bit = c.bit(fin as u32, bit);
        let y = (bit as i32) << 16;
        for k in 0..2 {
            let a = &mut self.apm[at[k]];
            *a = (*a as i32 + ((y - bit as i32 - *a as i32) >> 6)) as u16;
        }
        for s in 0..SETS {
            let e = y - l.squash[(dots[s] + TOP) as usize] as i32;
            let n = &mut self.wn[set[s]];
            let e = e * l.lr[*n as usize] >> 4;
            *n = (*n + 1).min(1023);
            let w = &mut self.w[set[s]];
            for i in 0..N {
                w[i] = (w[i] + ((st[i] * e + (1 << 13)) >> 14)).clamp(-(1 << 18), 1 << 18);
            }
        }
        let e = (y - p) >> 4;
        for s in 0..SETS {
            tw[s] += (dots[s] * e + (1 << 15)) >> 16;
        }
        for i in 0..N {
            let v = &mut self.t[slot[i]];
            let n = *v & 1023;
            let p = (*v >> 10) as i64;
            let t = if bit == 1 { (1i64 << 22) - 1 } else { 0 };
            let p = p + ((t - p) * l.rate[n as usize] as i64 >> 16);
            *v = (p as u32) << 10 | (n + 1).min(self.limit);
        }
        bit
    }

    /// Число від 0: спершу по одиниці, далі подвоєннями. Вузли від `node` до 15.
    fn count(&mut self, c: &mut impl Coder, node: u32, v: u32) -> u32 {
        const UNARY: u32 = 6;
        let mut m = 0;
        while m < UNARY {
            if self.bit(c, (node + m).min(10), (v > m) as u32) == 0 {
                return m;
            }
            m += 1;
        }
        let v = v.wrapping_sub(UNARY).wrapping_add(1);
        let mut e = 0;
        while e < 20 && self.bit(c, (11 + e).min(13), (v >> (e + 1) != 0) as u32) == 1 {
            e += 1;
        }
        let mut r = 1;
        for i in (0..e).rev() {
            r = r << 1 | self.bit(c, 14 + (i + 1 != e) as u32, v >> i & 1);
        }
        r - 1 + UNARY
    }
}

// ---------- що вже відомо про картинку ----------

const FEAT: usize = 6;
/// Далі рух не буває.
const FAR: i32 = 1 << 21;
/// Більших чисел у списках нема; вираз для випадкового великого числа шукався б довго.
const BIG: i32 = 1 << 16;

/// Клітинка 8×8 точок одного шару: середні величини хвиль по частотах, учетверо збільшені.
#[derive(Clone, Copy)]
struct Cell {
    m: [u8; 64],
    sum: u16,
    len: u8,
    sign: [i8; 64],
}
const EMPTY: Cell = Cell { m: [0; 64], sum: 0, len: 0, sign: [0; 64] };

struct Layer {
    w: usize,
    now: Vec<Cell>,
    old: Vec<Cell>,
}

pub struct Model {
    /// Скільки ще чисел може бути: зіпсований файл не має розгорнутись у гігабайти.
    left: usize,
    kinds: Net<8, 4096>,
    moves: Net<12, 4096>,
    guess: Net<8, 1024>,
    shape: Shape,
    last: Vec<Option<[(i32, i32); 2]>>,
    /// До опорних кадрів: у цьому кадрі і в попередньому записаному.
    dist: [i32; 2],
    dist_old: [i32; 2],
    dirs: Net<5, 256>,
    cores: Net<5, 1024>,
    /// Ядра світла по клітинках 8×8; 4 - хвиль нема.
    cmap: Vec<u8>,
    gmap: [Vec<u8>; 2],
    coef: Net<16, 4096>,
    guessw: Vec<[i32; FEAT]>,
    gs: [i32; 5],
    sign: Net<4, 2048>,
    flag: Net<8, 2048>,
    mw: usize,
    mh: usize,
    layers: [Layer; 3],
    kind: Vec<u8>,
    kind_old: Vec<u8>,
    mv: Vec<[u8; 2]>,
}

/// Скільки списків світла в клаптика і якого розміру; чи є колір.
fn layout(kind: i32) -> (usize, usize, bool) {
    match kind % 6 {
        0 => (0, 8, false),
        1 | 4 => (1, 16, true),
        _ => (4, 8, true),
    }
}
fn guesses(kind: i32) -> usize {
    match kind % 6 {
        4 => 2,
        5 => 5,
        _ => 0,
    }
}
fn moves(kind: i32) -> usize {
    match kind % 6 {
        1 | 2 => 1,
        3 => 4,
        _ => 0,
    }
}

impl Model {
    pub fn new(mw: usize, mh: usize) -> Model {
        let layer = |w: usize, h: usize| Layer { w, now: vec![EMPTY; w * h], old: vec![EMPTY; w * h] };
        Model {
            left: usize::MAX,
            kinds: Net::new(255),
            moves: Net::new(255),
            guess: Net::new(255),
            shape: Shape::sized(mw, mh),
            last: vec![None; mw * mh * 4],
            dist: [1; 2],
            dist_old: [1; 2],
            dirs: Net::new(255),
            cores: Net::new(255),
            cmap: vec![4; mw * mh * 4],
            gmap: [vec![6; mw * mh * 4], vec![6; mw * mh]],
            coef: Net::new(400 as u32),
            guessw: vec![[3000, 2000, 1000, 300, 2000, 200]; 8 * 16],
            gs: [0; 5],
            sign: Net::new(400),
            flag: Net::new(255),
            mw,
            mh,
            layers: [layer(mw * 2, mh * 2), layer(mw, mh), layer(mw, mh)],
            kind: vec![0; mw * mh],
            kind_old: vec![0; mw * mh],
            mv: vec![[0; 2]; mw * mh],
        }
    }

    pub fn frame(&mut self, c: &mut impl Coder, src: Option<&Lists>, turn: &Turn) -> Option<Lists> {
        let mut out: Lists = Default::default();
        std::mem::swap(&mut self.kind, &mut self.kind_old);
        for l in &mut self.layers {
            std::mem::swap(&mut l.now, &mut l.old);
            l.now.fill(EMPTY);
        }
        self.cmap.fill(4);
        self.dist_old = std::mem::replace(&mut self.dist, turn.dist);
        std::mem::swap(&mut self.shape.mv, &mut self.last);
        self.gmap.iter_mut().for_each(|g| g.fill(6));
        let mut at = [0usize; LISTS];
        for my in 0..self.mh {
            (0..4).chain([7]).for_each(|k| out[k].push(vec![]));
            if turn.two {
                out[8].push(vec![]);
            }
            let mut col = [0usize; LISTS];
            for mx in 0..self.mw {
                if c.broken() || self.left == 0 {
                    return None;
                }
                let mut get = |k: usize| {
                    let v = src.and_then(|s| s[k][my].get(col[k])).copied().unwrap_or(0);
                    col[k] += 1;
                    v
                };
                let t = self.kind(c, mx, my, turn.class, get(0));
                out[0][my].push(t);
                for i in 0..guesses(t) {
                    let v = self.guess(c, mx, my, i, t, out[1][my].last().copied().unwrap_or(0), get(1));
                    out[1][my].push(v);
                    self.gs[i] = v;
                }
                let mut big = [0u8; 2];
                let mut m = Move { dir: 1, mv: [[(0, 0); 4]; 2] };
                if t % 6 < 4 && turn.two {
                    m.dir = self.dir(c, mx, my, t, turn.class, get(8));
                    out[8][my].push(m.dir as i32);
                }
                self.shape.set(mx, my, None);
                if t % 6 == 0 {
                    m.mv = self.shape.expect(mx * 2, my * 2, 2).map(|e| [e; 4]);
                    fill(&mut m, self.dist);
                }
                for i in 0..moves(t) {
                    let e = self.shape.expect(mx * 2 + i % 2, my * 2 + i / 2, if t % 6 == 3 { 1 } else { 2 });
                    for l in [0, 1] {
                        if !m.uses(l) {
                            continue;
                        }
                        let v = self.motion(c, mx, my, i, l, t, e[l], [get(2), get(3)], &big);
                        big = v.map(|v| v.unsigned_abs().min(255) as u8);
                        out[2][my].push(v[0]);
                        out[3][my].push(v[1]);
                        let far = |v: i32| v.clamp(-FAR, FAR);
                        m.mv[l][i] = (far(e[l].0 + v[0]), far(e[l].1 + v[1]));
                    }
                    fill(&mut m, self.dist);
                    self.shape.mv[(my * 2 + i / 2) * 2 * self.mw + mx * 2 + i % 2] = Some([m.mv[0][i], m.mv[1][i]]);
                }
                if moves(t) == 1 {
                    m.mv = m.mv.map(|v| [v[0]; 4]);
                }
                if t % 6 < 4 {
                    self.shape.set(mx, my, Some(m));
                }
                self.mv[my * self.mw + mx] = big;
                self.left = self.left.saturating_sub(1);
                let (n, b, color) = layout(t);
                for i in 0..n + 2 * color as usize {
                    let (pl, b, x, y) = if i < n { (0, b, mx * 2 + i % 2, my * 2 + i / 2) } else { (i - n + 1, 8, mx, my) };
                    let s = src.map(|s| &s[4 + pl][at[pl]][..]).unwrap_or(&[]);
                    at[pl] += 1;
                    let core = if pl == 0 && !(src.is_some() && s.is_empty()) { src.map_or(0, |s| s[7][my][col[7]]) } else { 0 };
                    let (v, core) = self.waves(c, pl, b, x, y, t, s, core);
                    if pl == 0 && !v.is_empty() {
                        col[7] += 1;
                        out[7][my].push(core as i32);
                    }
                    self.left = self.left.saturating_sub(v.len());
                    out[4 + pl].push(v);
                }
            }
        }
        Some(out)
    }

    fn near_kind(&self, mx: usize, my: usize) -> [u32; 5] {
        let at = |x: usize, y: usize| if x < self.mw && y < self.mh { self.kind[y * self.mw + x] as u32 } else { 12 };
        let (l, u) = (mx.wrapping_sub(1), my.wrapping_sub(1));
        [at(l, my), at(mx, u), at(mx + 1, u), at(l, u), self.kind_old[my * self.mw + mx] as u32]
    }

    fn kind(&mut self, c: &mut impl Coder, mx: usize, my: usize, class: u32, v: i32) -> i32 {
        let [l, u, r, lu, o] = self.near_kind(mx, my);
        let k = (class == 0) as u32;
        let old = |x: usize, y: usize| if x < self.mw && y < self.mh { self.kind_old[y * self.mw + x] as u32 } else { 12 };
        let (or, od) = (old(mx + 1, my), old(mx, my + 1));
        let lum = &self.layers[0];
        let e = |x: usize, y: usize, v: &[Cell]| -> u32 {
            if x < self.mw && y < self.mh { (0..4).map(|i| v[(y * 2 + i / 2) * lum.w + x * 2 + i % 2].sum as u32).sum() } else { 0 }
        };
        let ql = |v| q(self.kinds.l, v);
        let (el, eu, eo) = (ql(e(mx.wrapping_sub(1), my, &lum.now) / 4), ql(e(mx, my.wrapping_sub(1), &lum.now) / 4), ql(e(mx, my, &lum.old) / 4));
        let zero = |v: u32| (v % 6 == 0) as u32;
        let cnt = zero(l) + zero(u) + zero(r) + zero(lu) + zero(o) + zero(or) + zero(od);
        let fine = |v: u32| (v >= 6) as u32;
        let fines = fine(l) + fine(u) + fine(r) + fine(lu) + fine(o);
        self.kinds.ctx = [
            class,
            l * 13 + u + 169 * class,
            l * 13 + o + 169 * class,
            u * 13 + r + 169 * class,
            (l * 13 + u) * 13 + o,
            (el * 15 + eu) * 2 + k + 450 * (eo / 2),
            cnt * 8 + fines + 64 * k + 128 * eo,
            (o * 13 + or) * 13 + od,
        ];
        self.kinds.sel = [class, cnt + 8 * class, fines + 8 * zero(l) + 16 * zero(u)];
        self.kinds.fix = [cnt, l];
        let mut n = 1;
        for i in (0..4).rev() {
            n = n * 2 + self.kinds.bit(c, n, v as u32 >> i & 1);
        }
        let t = (n - 16).min(11) as i32;
        self.kind[my * self.mw + mx] = t as u8;
        t
    }

    fn guess(&mut self, c: &mut impl Coder, mx: usize, my: usize, i: usize, t: i32, last: i32, v: i32) -> i32 {
        let big = t % 6 == 4;
        let color = i + 1 == guesses(t);
        let base = (big as u32) + 2 * color as u32;
        let last = if i > 0 { last as u32 } else { 7 };
        let (g, w, x, y) = if color { (&self.gmap[1], self.mw, mx, my) } else { (&self.gmap[0], self.mw * 2, mx * 2 + i % 2, my * 2 + i / 2) };
        let at = |x: usize, y: usize| if x < w { g.get(y.wrapping_mul(w).wrapping_add(x)).copied().unwrap_or(7) as u32 } else { 7 };
        let (l, u) = (at(x.wrapping_sub(1), y), at(x, y.wrapping_sub(1)));
        let (r, lu) = (at(x + 1, y.wrapping_sub(1)), at(x.wrapping_sub(1), y.wrapping_sub(1)));
        let fine = (t >= 6) as u32;
        let b = |v: u32| v * 8 + base * 2 + fine;
        self.guess.ctx = [
            b(0),
            b(l * 8 + u),
            b(last * 8 + i as u32),
            b(last * 8 + l),
            b(last * 8 + u),
            b(r * 8 + lu),
            b(l), b(u),
        ];
        self.guess.sel = [base, (l == u) as u32 * 4 + base, last];
        self.guess.fix = [base, 0];
        let mut n = 1;
        for i in (0..3).rev() {
            n = n * 2 + self.guess.bit(c, n, v as u32 >> i & 1);
        }
        let r = n as i32 - 8;
        if color {
            self.gmap[1][my * self.mw + mx] = r as u8;
        } else {
            for k in 0..4 {
                if big || k == i {
                    self.gmap[0][(my * 2 + k / 2) * self.mw * 2 + mx * 2 + k % 2] = r as u8;
                }
            }
        }
        r
    }

    /// Звідки клаптик: 0 - середнє, 1 - минуле, 2 - майбутнє.
    fn dir(&mut self, c: &mut impl Coder, mx: usize, my: usize, t: i32, class: u32, v: i32) -> u8 {
        let i = my * self.mw + mx;
        let at = |ok: bool, i: usize| if !ok { 4 } else if self.kind[i] % 6 > 3 { 3 } else { self.shape.dir[i] as u32 };
        let (l, u) = (at(mx > 0, i.wrapping_sub(1)), at(my > 0, i.wrapping_sub(self.mw)));
        let r = at(my > 0 && mx + 1 < self.mw, (i + 1).wrapping_sub(self.mw));
        let t = t as u32 % 6;
        self.dirs.ctx = [t, l * 5 + u, (l * 5 + u) * 4 + t, (l * 5 + u) * 5 + r, (u * 5 + r) * 4 + class];
        self.dirs.sel = [t, l * 5 + u, class];
        self.dirs.fix = [t, l * 5 + u];
        if self.dirs.bit(c, 0, (v == 0) as u32) == 1 { 0 } else { 1 + self.dirs.bit(c, 1, (v == 2) as u32) as u8 }
    }

    /// Ядро світлого клаптика 8×8, `n` - вид клаптика.
    fn core(&mut self, c: &mut impl Coder, x: usize, y: usize, t: i32, v: i32) -> u8 {
        let (w, i) = (self.mw * 2, y * self.mw * 2 + x);
        let l = if x > 0 { self.cmap[i - 1] as u32 } else { 5 };
        let u = if y > 0 { self.cmap[i - w] as u32 } else { 5 };
        let lu = if x > 0 && y > 0 { self.cmap[i - w - 1] as u32 } else { 5 };
        let g = if t % 6 == 5 { self.gs[x % 2 + y % 2 * 2] as u32 } else { 7 };
        let t = t as u32;
        self.cores.ctx = [t, (l * 6 + u) * 12 + t, (l * 6 + u) * 6 + lu, g * 12 + t, (g * 6 + l) * 6 + u];
        self.cores.sel = [t, l * 6 + u, g];
        self.cores.fix = [t, l * 6 + u];
        let mut n = 1;
        for i in (0..2).rev() {
            n = n * 2 + self.cores.bit(c, n, v as u32 >> i & 1);
        }
        n as u8 - 4
    }

    #[allow(clippy::too_many_arguments)]
    fn motion(&mut self, c: &mut impl Coder, mx: usize, my: usize, i: usize, r: usize, t: i32, e: (i32, i32), v: [i32; 2], last: &[u8; 2]) -> [i32; 2] {
        let l = self.moves.l;
        let near = |x: usize, y: usize| if x < self.mw && y < self.mh { self.mv[y * self.mw + x] } else { [0; 2] };
        let (a, b) = (near(mx.wrapping_sub(1), my), near(mx, my.wrapping_sub(1)));
        let four = t % 6 == 3;
        let (qx, qy) = (mx * 2 + i % 2, my * 2 + i / 2);
        let wide = if four { 1 } else { 2 };
        let (ix, iy) = (qx as i32, qy as i32);
        let cand = [
            self.last[qy * 2 * self.mw + qx].map(|m| stretch(m[r], self.dist_old[r], self.dist[r])),
            self.shape.at(ix - 1, iy).map(|m| m[r]),
            self.shape.at(ix, iy - 1).map(|m| m[r]),
            self.shape.at(ix + wide, iy - 1).map(|m| m[r]),
        ];
        let diff = |k: usize, j: usize| cand[j].map(|m| if k == 0 { m.0 - e.0 } else { m.1 - e.1 });
        let clip = |d: Option<i32>| d.map_or(41, |d| (d.clamp(-20, 20) + 20) as u32);
        let mut out = [0i32; 2];
        for k in 0..2 {
            let kd = k as u32 + 2 * (t % 6) as u32 + 12 * i.min(1) as u32; // 24
            let ku = k as u32;
            let s = q(l, a[k] as u32) * 15 + q(l, b[k] as u32);
            let other = if k == 1 { 1 + q(l, out[0].unsigned_abs()) } else { 0 };
            let lq = q(l, last[k] as u32);
            let dk: [u32; 4] = std::array::from_fn(|j| clip(diff(k, j)));
            // Які із сусідів угадали x.
            let hit = if k == 1 { 1 + (0..3).map(|j| ((diff(0, j) == Some(out[0])) as u32) << j).sum::<u32>() } else { 0 };
            self.moves.ctx = [
                kd,
                s * 2 + ku,
                q(l, a[k] as u32 + b[k] as u32) * 24 + kd,
                other * 24 + kd,
                other * 15 + q(l, a[k] as u32 + b[k] as u32 + last[k] as u32),
                lq * 24 + kd,
                dk[0] * 24 + kd,
                (dk[1] * 42 + dk[2]) * 2 + ku,
                (dk[0] * 42 + dk[1]) * 2 + ku,
                dk[0] * 9 + hit,
                dk[1] * 9 + hit,
                dk[2] * 9 + hit + 512 * (dk[3] == dk[2]) as u32,
            ];
            self.moves.sel = [kd, other, hit];
            self.moves.fix = [kd, other];
            let m = self.moves.count(c, 1, v[k].unsigned_abs());
            let neg = m != 0 && self.moves.bit(c, 0, (v[k] < 0) as u32) == 1;
            out[k] = if neg { -(m as i32) } else { m as i32 };
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn waves(&mut self, c: &mut impl Coder, pl: usize, b: usize, x: usize, y: usize, t: i32, src: &[i32], core: i32) -> (Vec<i32>, u8) {
        let l = self.coef.l;
        let half = b / 8; // клітинок на бік
        let lay = &self.layers[pl];
        let w = lay.w;
        // Сусіди зліва, згори і той самий кадр раніше.
        let (mut le, mut up, mut pr) = ([0u16; 64], [0u16; 64], [0u16; 64]);
        let (mut sl, mut su, mut sp) = (0u32, 0u32, 0u32);
        let gather = |o: &mut [u16; 64], s: &mut u32, cell: &Cell| {
            if cell.sum > 0 {
                *s += cell.sum as u32;
                o.iter_mut().zip(&cell.m).for_each(|(o, m)| *o += *m as u16);
            }
        };
        for i in 0..half {
            if x > 0 { gather(&mut le, &mut sl, &lay.now[(y + i) * w + x - 1]); }
            if y > 0 { gather(&mut up, &mut su, &lay.now[(y - 1) * w + x + i]); }
            for j in 0..half { gather(&mut pr, &mut sp, &lay.old[(y + i) * w + x + j]); }
        }
        if b == 16 { pr.iter_mut().for_each(|v| *v /= 2); sp /= 2; }
        let mut oth = [0u16; 64];
        let mut so = 0;
        if pl == 0 {
            // для світла - нічого
        } else {
            for i in 0..4 { gather(&mut oth, &mut so, &self.layers[0].now[(y * 2 + i / 2) * w * 2 + x * 2 + i % 2]); }
            if pl == 2 {
                let mut o2 = [0u16; 64];
                let mut s2 = 0;
                gather(&mut o2, &mut s2, &self.layers[1].now[y * w + x]);
                oth.iter_mut().zip(o2).for_each(|(o, v)| *o = *o / 4 + v * 4);
                so = so / 4 + s2 * 4;
            }
        }
        let blur = |a: &[u16; 64]| -> [u16; 64] {
            std::array::from_fn(|i| {
                let (u, v) = (i % 8, i / 8);
                let g = |c: bool, j: usize| if c { a[j] } else { a[i] };
                2 * a[i] + g(u > 0, i.wrapping_sub(1)) + g(u < 7, i + 1) + g(v > 0, i.wrapping_sub(8)) + g(v < 7, i + 8)
            })
        };
        let both: [u16; 64] = std::array::from_fn(|i| le[i] + up[i]);
        let (near, old, oth) = (
            if sl + su > 0 { blur(&both) } else { [0; 64] },
            if sp > 0 { blur(&pr) } else { [0; 64] },
            if so > 0 { blur(&oth) } else { [0; 64] },
        );
        let class = if pl == 0 { (b == 16) as u32 } else { pl as u32 + 1 }; // 0..4
        let cls = class + 4 * (t % 6 >= 4) as u32; // 0..8
        let kd = t as u32;
        // Чи є тут хвилі взагалі.
        let (ql, qu, qp, qo) = (q(l, sl), q(l, su), q(l, sp), q(l, so));
        self.flag.ctx = [
            cls,
            (ql * 15 + qu) * 8 + cls,
            (qp * 15 + qo) * 8 + cls,
            q(l, sl + su) * 96 + kd * 8 + class,
            (q(l, sl + su) * 15 + qp) * 8 + cls,
            qo * 96 + kd * 8 + class,
            q(l, sl + su + sp) * 96 + kd * 8 + class,
            (q(l, sl + su) * 15 + qo) * 8 + cls,
        ];
        self.flag.sel = [cls, kd * 8 + class, qo];
        self.flag.fix = [cls, kd];
        let mut out: Vec<i32> = Vec::new();
        if self.flag.bit(c, 0, src.is_empty() as u32) == 1 {
            return (out, 0);
        }
        let core = if pl == 0 && b == 8 { self.core(c, x, y, t, core) } else { 0 };
        let lay = &self.layers[pl];
        let sc = order(b);
        const W: usize = 20;
        let mut heat = [0u16; W * W];
        let mut mags = [0u16; W * W];
        let gg = if t % 6 < 4 { 6 } else if pl > 0 { *self.gs[..guesses(t)].last().unwrap() as u32 } else { self.gs[if b == 16 { 0 } else { x % 2 + y % 2 * 2 }] as u32 };
        let lens = (if x > 0 { self.layers[pl].now[y * w + x - 1].len as u32 } else { 0 }, if y > 0 { self.layers[pl].now[(y - 1) * w + x].len as u32 } else { 0 });
        let (mut a1, mut a2, mut recent, mut nz, mut tot) = (0u32, 0u32, 0u32, 0u32, 0u32);
        let n = b * b;
        let mut cell = EMPTY;
        let mut k = 0;
        let mut acc = [0u16; 64];
        while k < n {
            let i = sc[k];
            let (u, v) = (i % b, i / b);
            let j = v / half * 8 + u / half;
            let (d, he) = ((u + v) as u32, heat[(v + 1) * W + u + 1] as u32);
            let (qh, qn, qt, qo) = (q(l, he), q(l, near[j] as u32 / 2), q(l, old[j] as u32 / 2), q(l, oth[j] as u32 / 4));
            let dq = d.min(15);
            let kq = 32 - (k as u32).leading_zeros(); // 0..8
            let f = [he as i32 * 4, near[j] as i32 * 2, old[j] as i32 * 2, oth[j] as i32, recent as i32 * 2, 16];
            let gw = cls as usize * 16 + dq as usize;
            let g = &self.guessw[gw];
            let ex = (0..FEAT).map(|i| f[i] * g[i] >> 6).sum::<i32>().clamp(0, 1 << 16); // 1/1024 рівня
            let eq = level(ex as u32);
            let low = (u.min(3) * 4 + v.min(3)) as u32;
            let rel = |len: u32| -> u32 { if len == 0 { 0 } else { let e = len * (n as u32 / 64); let k = k as u32; if k < e / 2 { 1 } else if k < e { 2 } else if k < e + e / 2 + 2 { 3 } else if k < 2 * e + 4 { 4 } else { 5 } } };
            let dir = |c: bool, o: usize| if c { q(l, mags[(v + 1) * W + u + 1 - o] as u32).min(5) } else { 6 };
            let (ma, mb) = (dir(u > 0, 1), dir(v > 0, W));
            self.coef.ctx = [
                (k as u32 + 64 * core as u32) * 8 + cls,
                (qh * 15 + qn) * 8 + cls,
                (qn * 15 + qt) * 8 + dq / 2,
                (a1.min(3) * 4 + a2.min(3)) * 96 + q(l, recent / 4) * 8 + cls,
                (u.min(7) * 8 + v.min(7)) as u32 * 36 + q(l, le[j] as u32 / half as u32 ).min(5) * 6 + q(l, up[j] as u32 / half as u32).min(5),
                (nz.min(7) * 9 + kq) * 15 + kd,
                (qh * 15 + if pl == 0 { qt } else { qo }) * 8 + cls,
                (qn * 15 + q(l, tot)) * 8 + kq,
                (q(l, he + near[j] as u32 / 4 + old[j] as u32 / 8) * 16 + dq) * 8 + cls,
                (q(l, nz) * 15 + q(l, (sl + su) / 4)) * 8 + kq,
                (gg * 16 + low) * 4 + qh.min(3) + 512 * (b == 16) as u32 + 1024 * (pl > 0) as u32,
                (kd * 16 + dq) * 4 + qh.min(3) + 1024 * class,
                eq * 32 + cls * 4 + a1.min(3),
                (ma * 7 + mb) * 32 + cls * 4 + dq / 4,
                ((k as u32 / if b == 16 { 4 } else { 1 }) * 8 + qn.min(7)) * 8 + cls,
                (rel(lens.0) * 6 + rel(lens.1)) * 32 + cls * 4 + a1.min(3),
            ];
            self.coef.sel = [cls, qh * 8 + kq.min(7), qn * 8 + class];
            self.coef.fix = [qh, k.min(63) as u32];
            // Останнє місце після нуля не може бути нулем.
            let must = k + 1 == n && out.last() == Some(&0);
            let truth = src.get(k).copied().unwrap_or(0);
            let m = if !must && self.coef.bit(c, 1, (truth != 0) as u32) == 0 {
                0
            } else {
                1 + self.coef.count(c, 2, truth.unsigned_abs().wrapping_sub(1))
            };
            let err = ((m.min(63) as i32) << 10) - ex;
            let pw = f.iter().map(|v| v * v).sum::<i32>().max(1);
            let sh = 32 - pw.leading_zeros() as i32;
            let g = &mut self.guessw[gw];
            for i in 0..FEAT {
                g[i] = (g[i] + ((err as i64 * f[i] as i64) << 6 >> (sh + 6)) as i32).clamp(-60000, 60000);
            }
            a2 = a1;
            a1 = m;
            recent = recent - recent / 4 + m.min(60) * 4;
            if m == 0 {
                out.push(0);
                k += 1;
                continue;
            }
            let neg = {
                let at = |g: bool, c: usize| if g { (lay.now[c].sign[j] + 1) as u32 } else { 1 };
                let sg = at(x > 0, (y * w + x).wrapping_sub(1)) * 3 + at(y > 0, (y * w + x).wrapping_sub(w));
                let low = (u.min(3) * 4 + v.min(3)) as u32;
                self.sign.ctx = [cls, sg * 16 + low + 144 * (cls), low * 8 + cls, sg];
                self.sign.sel = [cls, 0, 0];
                self.sign.fix = [0, 0];
                self.sign.bit(c, 0, (truth < 0) as u32) == 1
            };
            out.push(if neg { -(m as i32) } else { m as i32 });
            nz += 1;
            tot += m;
            let hm = m.min(100) as u16;
            let o = (v + 1) * W + u + 1;
            for (o, f) in [(o + 1, 2), (o + W, 2), (o + W + 1, 1), (o + 2, 1), (o + 2 * W, 1), (o + W - 1, 1), (o + 1 - W, 1)] {
                heat[o] += hm * f;
            }
            mags[o] = hm;
            acc[j] += hm;
            cell.sign[j] = if neg { -1 } else { 1 };
            k += 1;
            if k < n {
                // Чи це вже все: той самий контекст, інший вузол.
                self.coef.ctx[3] = q(l, recent / 4) * 8 + cls;
                if self.coef.bit(c, 0, (src.len() <= k) as u32) == 1 {
                    break;
                }
            }
        }
        let mut sum = 0;
        for (m, a) in cell.m.iter_mut().zip(acc) {
            *m = (if b == 16 { a } else { a * 4 }).min(255) as u8;
            sum += *m as u16;
        }
        cell.sum = sum;
        cell.len = (out.len() / (n / 64)).clamp(1, 255) as u8;
        let lay = &mut self.layers[pl];
        for i in 0..half {
            for j in 0..half {
                lay.now[(y + i) * w + x + j] = cell;
            }
        }
        if pl == 0 {
            (0..half * half).for_each(|i| self.cmap[(y + i / half) * w + x + i % half] = core);
        }
        (out, core)
    }
}

// ---------- біти ----------

struct Enc {
    lo: u32,
    hi: u32,
    out: Vec<u8>,
}

fn middle(lo: u32, hi: u32, p: u32) -> u32 {
    lo + (((hi - lo) as u64 * p as u64) >> 16) as u32
}

impl Coder for Enc {
    fn bit(&mut self, p: u32, bit: u32) -> u32 {
        let mid = middle(self.lo, self.hi, p);
        if bit == 1 { self.hi = mid } else { self.lo = mid + 1 }
        while (self.lo ^ self.hi) >> 24 == 0 {
            self.out.push((self.hi >> 24) as u8);
            self.lo <<= 8;
            self.hi = self.hi << 8 | 255;
        }
        bit
    }
}

struct Dec<'a> {
    lo: u32,
    hi: u32,
    x: u32,
    src: std::slice::Iter<'a, u8>,
    broken: bool,
}

impl Dec<'_> {
    fn byte(&mut self) {
        let b = self.src.next().copied();
        self.broken |= b.is_none();
        self.x = self.x << 8 | b.unwrap_or(0) as u32;
    }
}

impl Coder for Dec<'_> {
    fn bit(&mut self, p: u32, _: u32) -> u32 {
        let mid = middle(self.lo, self.hi, p);
        let bit = (self.x <= mid) as u32;
        if bit == 1 { self.hi = mid } else { self.lo = mid + 1 }
        while (self.lo ^ self.hi) >> 24 == 0 {
            self.lo <<= 8;
            self.hi = self.hi << 8 | 255;
            self.byte();
        }
        bit
    }
    fn broken(&self) -> bool {
        self.broken
    }
}

// ---------- шматок відео ----------

/// Що модель знає про кадр наперед.
pub struct Turn {
    /// 0 - ключовий, 1 - лише з минулого, 2 і 3 - між двома, точніший і грубіший.
    class: u32,
    two: bool,
    dist: [i32; 2],
}

fn turns(order: &[(i64, i64)]) -> Vec<Turn> {
    let one = |(i, &(t, q)): (usize, &(i64, i64))| {
        let ready = || order[..i].iter().map(|r| r.0);
        let past = ready().filter(|r| *r < t).max().map_or(1, |r| (t - r) as i32);
        let next = ready().filter(|r| *r > t).min().map(|r| (t - r) as i32);
        let class = if i == 0 { 0 } else if next.is_none() { 1 } else { 2 + (q > 55) as u32 };
        Turn { class, two: next.is_some(), dist: [past, next.unwrap_or(past)] }
    };
    order.iter().enumerate().map(one).collect()
}

/// `[N, Δ, [черга], [кадри]]`: Δ лишається токенами.
pub struct Clip {
    pub n: i64,
    pub delta: Vec<u8>,
    pub order: Vec<(i64, i64)>,
    pub frames: Vec<Lists>,
}

/// Чисел на одну смугу рядків: смуги рахуються паралельно.
const STRIP: usize = 1 << 17;
/// Більше клаптиків у кадрі не буває.
const MOST: usize = 1 << 18;

fn put(out: &mut Vec<u8>, mut v: usize) {
    while v > 127 {
        out.push(v as u8 | 128);
        v >>= 7;
    }
    out.push(v as u8);
}
fn take(b: &mut &[u8]) -> Option<usize> {
    let mut v = 0;
    for i in 0..5 {
        let (&x, rest) = b.split_first()?;
        *b = rest;
        v |= ((x & 127) as usize) << (7 * i);
        if x < 128 {
            return Some(v);
        }
    }
    None
}

/// Кадр -> смуги рядків. None - списки не такі, як пише `flow`.
fn strips(f: &Lists, two: bool, mw: usize, cuts: &[usize]) -> Option<Vec<Lists>> {
    let mut at = [0usize; LISTS];
    let out = cuts
        .windows(2)
        .map(|c| {
            let mut s: Lists = Default::default();
            for my in c[0]..c[1] {
                let row = f[0].get(my).filter(|r| r.len() == mw && r.iter().all(|t| (0..12).contains(t)))?;
                let (mut need, mut waves) = ([0; 3], [0; 3]);
                let still = row.iter().filter(|t| **t % 6 < 4).count();
                let mut dirs: &[i32] = &[];
                if two {
                    dirs = f[8].get(my).filter(|r| r.len() == still && r.iter().all(|d| (0..3).contains(d)))?;
                    s[8].push(dirs.to_vec());
                }
                let mut dirs = dirs.iter();
                for &t in row {
                    let (n, _, color) = layout(t);
                    let uses = if t % 6 < 4 && dirs.next() == Some(&0) { 2 } else { 1 };
                    need = [need[0] + guesses(t), need[1] + moves(t) * uses, need[2] + moves(t) * uses];
                    waves = [waves[0] + n, waves[1] + color as usize, waves[2] + color as usize];
                }
                s[0].push(row.clone());
                for k in 0..3 {
                    let r = f[k + 1].get(my).filter(|r| r.len() == need[k])?;
                    let fits = |v: &i32| if k == 0 { (0..8).contains(v) } else { v.abs() < BIG };
                    if !r.iter().all(fits) {
                        return None;
                    }
                    s[k + 1].push(r.clone());
                    s[k + 4].extend_from_slice(f[k + 4].get(at[k]..at[k] + waves[k])?);
                    at[k] += waves[k];
                }
                // Розмір списків світла має відповідати виду.
                let mut l = s[4][s[4].len() - waves[0]..].iter();
                let cores = f[7].get(my)?;
                let mut core = cores.iter();
                for &t in row {
                    let (n, b, _) = layout(t);
                    for l in l.by_ref().take(n) {
                        let most = if b == 16 { 1 } else { CORES.len() as i32 };
                        if l.len() > b * b || (!l.is_empty() && !(0..most).contains(core.next()?)) {
                            return None;
                        }
                    }
                }
                if core.next().is_some() {
                    return None;
                }
                s[7].push(cores.clone());
            }
            let good = |l: &Vec<i32>| l.last() != Some(&0) && l.iter().all(|v| v.abs() < BIG);
            (s[4..7].iter().flatten().all(good) && s[5..7].iter().flatten().all(|l| l.len() <= 64)).then_some(s)
        })
        .collect::<Option<Vec<_>>>()?;
    let whole = (0..4).chain([7]).all(|k| f[k].len() == *cuts.last().unwrap()) && f[8].len() == if two { f[0].len() } else { 0 } && (0..3).all(|k| f[k + 4].len() == at[k]);
    whole.then_some(out)
}

/// None - це не схоже на списки `flow`: такі дані стискає звичайний `pack`.
pub fn encode(clip: &Clip) -> Option<Vec<u8>> {
    let first = clip.frames.first()?;
    let (mh, mw) = (first[0].len(), first[0].first()?.len());
    if mw == 0 || mw * mh > MOST {
        return None;
    }
    let words: usize = clip.frames.iter().flatten().flatten().map(|l| l.len() + 2).sum();
    let n = words.div_ceil(STRIP).clamp(1, mh);
    let cuts: Vec<usize> = (0..=n).map(|i| i * mh / n).collect();
    let turns = turns(&clip.order);
    if turns.len() != clip.frames.len() || clip.order.iter().any(|(t, q)| *t < 0 || *q < 0) {
        return None;
    }
    let frames = clip.frames.iter().zip(&turns).map(|(f, t)| strips(f, t.two, mw, &cuts)).collect::<Option<Vec<_>>>()?;
    let packed: Vec<Vec<u8>> = (0..n)
        .into_par_iter()
        .map(|i| {
            let mut c = Enc { lo: 0, hi: u32::MAX, out: vec![] };
            let mut m = Model::new(mw, cuts[i + 1] - cuts[i]);
            for (f, t) in frames.iter().zip(&turns) {
                m.frame(&mut c, Some(&f[i]), t);
            }
            c.out.extend_from_slice(&c.hi.to_be_bytes());
            c.out
        })
        .collect();
    let mut out = Vec::new();
    [clip.n as usize, clip.frames.len(), mw, mh, n, clip.delta.len()].into_iter().for_each(|v| put(&mut out, v));
    out.extend_from_slice(&clip.delta);
    clip.order.iter().for_each(|&(t, q)| [t, q].iter().for_each(|&v| put(&mut out, v as usize)));
    packed.iter().for_each(|p| put(&mut out, p.len()));
    packed.iter().for_each(|p| out.extend_from_slice(p));
    Some(out)
}

/// Скільки кадрів обіцяє шматок; далі нічого не читається.
pub fn peek(mut b: &[u8]) -> Option<i64> {
    take(&mut b).map(|v| v as i64)
}

/// None - дані зіпсовані. `tokens` - скільки токенів обіцяно, чисел більше не буває.
pub fn decode(mut b: &[u8], tokens: usize) -> Option<Clip> {
    let b = &mut b;
    let mut head = [0; 6];
    for v in &mut head {
        *v = take(b)?;
    }
    let [n, frames, mw, mh, parts, delta] = head;
    if mw == 0 || mh == 0 || mw.checked_mul(mh)? > MOST || mw * mh * frames.min(1 << 20) > tokens || !(1..=mh).contains(&parts) {
        return None;
    }
    let delta_tokens = b.get(..delta)?.to_vec();
    *b = &b[delta..];
    let mut order = Vec::new();
    for _ in 0..frames {
        order.push((take(b)? as i64, take(b)? as i64));
    }
    // Далі черга обходиться квадратично, а довших шматків і не буває.
    if frames > 1 << 10 {
        return None;
    }
    let turns = turns(&order);
    let lens = (0..parts).map(|_| take(b)).collect::<Option<Vec<_>>>()?;
    let mut src = Vec::new();
    for len in lens {
        src.push(b.get(..len)?);
        *b = &b[len..];
    }
    if !b.is_empty() {
        return None;
    }
    let strips: Vec<Vec<Lists>> = src
        .into_par_iter()
        .enumerate()
        .map(|(i, s)| {
            let mut c = Dec { lo: 0, hi: u32::MAX, x: 0, src: s.iter(), broken: false };
            (0..4).for_each(|_| c.byte());
            let mut m = Model::new(mw, (i + 1) * mh / parts - i * mh / parts);
            m.left = tokens + 1;
            turns.iter().map(|t| m.frame(&mut c, None, t)).collect()
        })
        .collect::<Option<_>>()?;
    if strips.iter().flatten().flatten().flatten().flatten().any(|v| v.abs() >= BIG) {
        return None;
    }
    let mut all: Vec<Lists> = (0..frames).map(|_| Lists::default()).collect();
    for s in strips {
        for (a, f) in all.iter_mut().zip(s) {
            a.iter_mut().zip(f).for_each(|(a, l)| a.extend(l));
        }
    }
    Some(Clip { n: n as i64, delta: delta_tokens, order, frames: all })
}
