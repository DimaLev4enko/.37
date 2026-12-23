//! Стискач списків відео v1: знає, що число - це вид клаптика, рух чи хвиля, і де воно на картинці.

use crate::flow::{Shape, scan};
use std::sync::OnceLock;

pub const LISTS: usize = 7;
pub type Lists = [Vec<Vec<i32>>; LISTS];

// ---------- двійковий кодер ----------

pub trait Coder {
    /// `p` - імовірність одиниці з 65536. При читанні `bit` ігнорується.
    fn bit(&mut self, p: u32, bit: u32) -> u32;
    fn cat(&mut self, _: usize) {}
}

/// Лише рахує ціну (для дослідів).
pub struct Cost {
    pub sum: [f64; 24],
    pub cnt: [usize; 24],
    pub at: usize,
}
impl Coder for Cost {
    fn bit(&mut self, p: u32, bit: u32) -> u32 {
        let q = if bit == 1 { p } else { 65536 - p };
        self.sum[self.at] -= (q as f64 / 65536.0).log2();
        self.cnt[self.at] += 1;
        bit
    }
    fn cat(&mut self, c: usize) {
        self.at = c;
    }
}

// ---------- змішувач ----------

const TOP: i32 = 2838;

struct Luts {
    squash: Vec<u16>,
    stretch: Vec<i16>,
    rate: Vec<u32>,
    conf: Vec<u16>,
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
        let rate = (0..1024).map(|n| (65536.0 / (n as f64 + par(4, 16) as f64 / 10.0)) as u32).collect();
        let conf = (0..1024).map(|n| (256.0 * (n as f64 + par(6, 0) as f64 / 10.0) / (n as f64 + par(5, 0) as f64 / 10.0 + 1e-9)) as u16).collect();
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
        let lr = (0..1024).map(|n| par(2, 8) + par(13, 16) * par(14, 64) / (par(14, 64) + n)).collect();
        Luts { lr, squash, stretch, rate, conf, q }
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
/// Клітинок на вхід: 4096 контекстів по 16 вузлів.
const REGION: usize = 1 << 16;

#[derive(Clone)]
struct Net<const N: usize> {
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

const SEL: usize = 1024;
const APM: usize = 1024;

pub fn par(i: usize, d: i32) -> i32 {
    static P: OnceLock<Vec<Option<i32>>> = OnceLock::new();
    P.get_or_init(|| (0..32).map(|i| std::env::var(format!("P{i}")).ok()?.parse().ok()).collect())[i].unwrap_or(d)
}

impl<const N: usize> Net<N> {
    fn new(limit: u32) -> Self {
        let l = luts();
        let row: Vec<u16> = (0..33).map(|i| l.squash[(((i - 16) * 170) + TOP).clamp(0, 2 * TOP) as usize]).collect();
        Net {
            t: vec![1 << 31; N * REGION],
            w: vec![[par(0, 90) * 1000 / N as i32; N]; SETS * SEL * 16],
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

    fn cap(&mut self, cap: u32) {
        self.t.iter_mut().for_each(|v| *v = *v & !1023 | (*v & 1023).min(cap));
    }

    fn bit(&mut self, c: &mut impl Coder, node: u32, bit: u32) -> u32 {
        let l = self.l;
        let mut slot = [0usize; N];
        let mut st = [0i32; N];
        for i in 0..N {
            slot[i] = i * REGION + (((self.ctx[i] & 4095) * 16 + node) as usize);
            let v = self.t[slot[i]];
            if self.ctx[i] == 9999 { continue; }
            st[i] = l.stretch[(v >> 16) as usize] as i32 * l.conf[(v & 1023) as usize] as i32 >> 8;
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
            *a = (*a as i32 + ((y - bit as i32 - *a as i32) >> par(1, 6))) as u16;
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
        let v = v.wrapping_sub(UNARY) + 1;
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

/// Клітинка 8×8 точок одного шару: середні величини хвиль по частотах, учетверо збільшені.
#[derive(Clone, Copy)]
struct Cell {
    m: [u8; 64],
    sum: u16,
    len: u8,
    sign: [i8; 64],
}
const EMPTY: Cell = Cell { m: [0; 64], sum: 0, len: 0, sign: [0; 64] };

#[derive(Clone)]
struct Layer {
    w: usize,
    now: Vec<Cell>,
    old: Vec<Cell>,
}

#[derive(Clone)]
pub struct Model {
    kinds: Net<8>,
    moves: Net<12>,
    guess: Net<8>,
    shape: Shape,
    last: Vec<Option<(i32, i32)>>,
    gmap: [Vec<u8>; 2],
    coef: Net<20>,
    guessw: Vec<[i32; FEAT]>,
    pmv: Vec<(i32, i32)>,
    gs: [i32; 5],
    sign: Net<6>,
    flag: Net<8>,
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

/// Дані одного кадру підряд: при записі звідси беруться числа, при читанні сюди кладуться.
#[derive(Default)]
struct Feed<'a> {
    src: Option<&'a Lists>,
    at: [usize; LISTS],
}

impl Model {
    pub fn new(mw: usize, mh: usize) -> Model {
        let layer = |w: usize, h: usize| Layer { w, now: vec![EMPTY; w * h], old: vec![EMPTY; w * h] };
        Model {
            kinds: Net::new(255),
            moves: Net::new(255),
            guess: Net::new(255),
            shape: Shape::sized(mw, mh),
            last: vec![None; mw * mh * 4],
            gmap: [vec![6; mw * mh * 4], vec![6; mw * mh]],
            coef: Net::new(par(3, 400) as u32),
            guessw: vec![[3000, 2000, 1000, 300, 2000, 200]; 8 * 16],
            pmv: vec![(0, 0); mw * mh], gs: [0; 5],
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

    /// Те саме знання, нова картинка (для навчання).
    pub fn renew(&mut self, mw: usize, mh: usize, cap: u32) {
        let mut m = Model::new(mw, mh);
        std::mem::swap(&mut m.kinds, &mut self.kinds);
        std::mem::swap(&mut m.moves, &mut self.moves);
        std::mem::swap(&mut m.guess, &mut self.guess); m.guess.cap(cap);
        std::mem::swap(&mut m.coef, &mut self.coef);
        std::mem::swap(&mut m.sign, &mut self.sign);
        std::mem::swap(&mut m.flag, &mut self.flag);
        m.kinds.cap(cap); m.moves.cap(cap); m.coef.cap(cap); m.sign.cap(cap); m.flag.cap(cap);
        *self = m;
    }

    pub fn frame(&mut self, c: &mut impl Coder, src: Option<&Lists>, key: bool) -> Lists {
        let mut out: Lists = Default::default();
        std::mem::swap(&mut self.kind, &mut self.kind_old);
        for l in &mut self.layers {
            std::mem::swap(&mut l.now, &mut l.old);
            l.now.fill(EMPTY);
        }
        std::mem::swap(&mut self.shape.mv, &mut self.last);
        self.gmap.iter_mut().for_each(|g| g.fill(6));
        let mut at = [0usize; LISTS];
        for my in 0..self.mh {
            (0..4).for_each(|k| out[k].push(vec![]));
            let mut col = [0usize; 4];
            for mx in 0..self.mw {
                let mut get = |k: usize| {
                    let v = src.and_then(|s| s[k][my].get(col[k])).copied().unwrap_or(0);
                    col[k] += 1;
                    v
                };
                c.cat(0);
                let t = self.kind(c, mx, my, key, get(0));
                out[0][my].push(t);
                c.cat(1);
                for i in 0..guesses(t) {
                    let v = self.guess(c, mx, my, i, t, out[1][my].last().copied().unwrap_or(0), get(1));
                    out[1][my].push(v);
                    self.gs[i] = v;
                }
                c.cat(2);
                let mut big = [0u8; 2];
                self.shape.set(mx, my, None);
                if t % 6 == 0 {
                    let e = self.shape.expect(mx * 2, my * 2, 2);
                    self.shape.set(mx, my, Some([e; 4]));
                }
                for i in 0..moves(t) {
                    let v = self.motion(c, mx, my, i, t, [get(2), get(3)], &big);
                    big = v.map(|v| v.unsigned_abs().min(255) as u8);
                    out[2][my].push(v[0]);
                    out[3][my].push(v[1]);
                }
                self.mv[my * self.mw + mx] = big;
                let (n, b, color) = layout(t);
                for i in 0..n + 2 * color as usize {
                    let (pl, b, x, y) = if i < n { (0, b, mx * 2 + i % 2, my * 2 + i / 2) } else { (i - n + 1, 8, mx, my) };
                    let s = src.map(|s| &s[4 + pl][at[pl]][..]).unwrap_or(&[]);
                    at[pl] += 1;
                    let v = self.waves(c, pl, b, x, y, t, s);
                    out[4 + pl].push(v);
                }
            }
        }
        out
    }

    fn near_kind(&self, mx: usize, my: usize) -> [u32; 5] {
        let at = |x: usize, y: usize| if x < self.mw && y < self.mh { self.kind[y * self.mw + x] as u32 } else { 12 };
        let (l, u) = (mx.wrapping_sub(1), my.wrapping_sub(1));
        [at(l, my), at(mx, u), at(mx + 1, u), at(l, u), self.kind_old[my * self.mw + mx] as u32]
    }

    fn kind(&mut self, c: &mut impl Coder, mx: usize, my: usize, key: bool, v: i32) -> i32 {
        let [l, u, r, lu, o] = self.near_kind(mx, my);
        let k = key as u32;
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
            k,
            l * 13 + u + 169 * k,
            l * 13 + o + 169 * k,
            u * 13 + r + 169 * k,
            (l * 13 + u) * 13 + o,
            (el * 15 + eu) * 2 + k + 450 * (eo / 2),
            cnt * 8 + fines + 64 * k + 128 * eo,
            (o * 13 + or) * 13 + od,
        ];
        self.kinds.sel = [0, cnt + 8 * k, fines + 8 * zero(l) + 16 * zero(u)];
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

    fn motion(&mut self, c: &mut impl Coder, mx: usize, my: usize, i: usize, t: i32, v: [i32; 2], last: &[u8; 2]) -> [i32; 2] {
        let l = self.moves.l;
        let near = |x: usize, y: usize| if x < self.mw && y < self.mh { self.mv[y * self.mw + x] } else { [0; 2] };
        let (a, b) = (near(mx.wrapping_sub(1), my), near(mx, my.wrapping_sub(1)));
        let four = t % 6 == 3;
        let (qx, qy) = (mx * 2 + i % 2, my * 2 + i / 2);
        let wide = if four { 1 } else { 2 };
        let e = self.shape.expect(qx, qy, wide);
        let (ix, iy) = (qx as i32, qy as i32);
        let cand = [
            self.last[qy * 2 * self.mw + qx],
            self.shape.at(ix - 1, iy),
            self.shape.at(ix, iy - 1),
            self.shape.at(ix + wide as i32, iy - 1),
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
            for i in 0..12 { if par(11, 0xfff) >> i & 1 == 0 { self.moves.ctx[i] = 9999; } }
            self.moves.sel = [kd, other, hit];
            self.moves.fix = [kd, other];
            let m = self.moves.count(c, 1, v[k].unsigned_abs());
            let neg = m != 0 && self.moves.bit(c, 0, (v[k] < 0) as u32) == 1;
            out[k] = if neg { -(m as i32) } else { m as i32 };
        }
        let full = (e.0 + out[0], e.1 + out[1]);
        if four {
            self.shape.mv[qy * 2 * self.mw + qx] = Some(full);
        } else {
            self.shape.set(mx, my, Some([full; 4]));
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn waves(&mut self, c: &mut impl Coder, pl: usize, b: usize, x: usize, y: usize, t: i32, src: &[i32]) -> Vec<i32> {
        let l = self.coef.l;
        let half = b / 8; // клітинок на бік
        let lay = &self.layers[pl];
        let w = lay.w;
        let h = lay.now.len() / w;
        let _ = h;
        // Сусіди зліва, згори і той самий кадр раніше.
        let (mut le, mut up, mut pr) = ([0u16; 64], [0u16; 64], [0u16; 64]);
        let (mut sl, mut su, mut sp) = (0u32, 0u32, 0u32);
        let mut gather = |o: &mut [u16; 64], s: &mut u32, cell: &Cell| {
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
        c.cat(4 + pl);
        if self.flag.bit(c, 0, src.is_empty() as u32) == 1 {
            return out;
        }
        let sc = scan(b);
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
            self.coef.ctx = [
                k as u32 * 8 + cls,
                (qh * 15 + qn) * 8 + cls,
                (qh * 16 + dq) * 8 + cls,
                (qn * 15 + qt) * 8 + dq / 2,
                (qn * 16 + dq) * 8 + cls,
                (a1.min(3) * 4 + a2.min(3)) * 96 + q(l, recent / 4) * 8 + cls,
                (u.min(7) * 8 + v.min(7)) as u32 * 36 + q(l, le[j] as u32 / half as u32 ).min(5) * 6 + q(l, up[j] as u32 / half as u32).min(5),
                (nz.min(7) * 9 + kq) * 15 + kd,
                (qh * 15 + if pl == 0 { qt } else { qo }) * 8 + cls,
                (qn * 15 + q(l, tot)) * 8 + kq,
                (q(l, he + near[j] as u32 / 4 + old[j] as u32 / 8) * 16 + dq) * 8 + cls,
                (q(l, nz) * 15 + q(l, (sl + su) / 4)) * 8 + kq,
                0, 0, 0, 0, 0, 0, 0, 0,
            ];
            let f = [he as i32 * 4, near[j] as i32 * 2, old[j] as i32 * 2, oth[j] as i32, recent as i32 * 2, 16];
            let gw = cls as usize * 16 + dq as usize;
            let g = &self.guessw[gw];
            let ex = (0..FEAT).map(|i| f[i] * g[i] >> 6).sum::<i32>().clamp(0, 1 << 16); // 1/1024 рівня
            let eq = level(ex as u32);
            let low = (u.min(3) * 4 + v.min(3)) as u32;
            let rel = |len: u32| -> u32 { if len == 0 { 0 } else { let e = len * (n as u32 / 64); let k = k as u32; if k < e / 2 { 1 } else if k < e { 2 } else if k < e + e / 2 + 2 { 3 } else if k < 2 * e + 4 { 4 } else { 5 } } };
            let dir = |c: bool, o: usize| if c { q(l, mags[(v + 1) * W + u + 1 - o] as u32).min(5) } else { 6 };
            let (ma, mb) = (dir(u > 0, 1), dir(v > 0, W));
            let near2 = |i: usize| self.coef.ctx[i];
            let _ = near2;
            let c12 = [
                (gg * 16 + low) * 4 + qh.min(3) + 512 * (b == 16) as u32 + 1024 * (pl > 0) as u32,
                0,
                (kd * 16 + dq) * 4 + qh.min(3) + 1024 * class,
                eq * 32 + cls * 4 + a1.min(3),
                (ma * 7 + mb) * 32 + cls * 4 + dq / 4,
                (k as u32 / if b == 16 { 4 } else { 1 }) * 64 + qn.min(7) * 8 + cls,
                (rel(lens.0) * 6 + rel(lens.1)) * 32 + cls * 4 + a1.min(3),
                eq * 128 + dq * 8 + cls,
            ];
            for i in 0..8 { self.coef.ctx[12 + i] = c12[i]; }
            for i in 0..20 { if par(10, 0xfff) >> i & 1 == 0 { self.coef.ctx[i] = 9999; } }
            self.coef.sel = [cls, qh * 8 + kq.min(7), qn * 8 + class];
            self.coef.fix = [qh, k.min(63) as u32];
            // Останнє місце після нуля не може бути нулем.
            let must = k + 1 == n && out.last() == Some(&0);
            let truth = src.get(k).copied().unwrap_or(0);
            c.cat(7 + pl);
            let m = if !must && self.coef.bit(c, 1, (truth != 0) as u32) == 0 {
                0
            } else {
                c.cat(10 + pl);
                1 + self.coef.count(c, 2, truth.unsigned_abs().wrapping_sub(1))
            };
            let err = ((m.min(63) as i32) << 10) - ex;
            let pw = f.iter().map(|v| v * v).sum::<i32>().max(1);
            let sh = 32 - pw.leading_zeros() as i32;
            let g = &mut self.guessw[gw];
            for i in 0..FEAT {
                g[i] = (g[i] + ((err as i64 * f[i] as i64) << 6 >> (sh + par(8, 6))) as i32).clamp(-60000, 60000);
            }
            a2 = a1;
            a1 = m;
            recent = recent - recent / 4 + m.min(60) * 4;
            if m == 0 {
                out.push(0);
                k += 1;
                continue;
            }
            c.cat(16 + pl);
            let neg = {
                let at = |g: bool, c: usize| if g { (lay.now[c].sign[j] + 1) as u32 } else { 1 };
                let lay = &self.layers[pl];
                let _ = lay;
                let sg = at(x > 0, (y * w + x).wrapping_sub(1)) * 3 + at(y > 0, (y * w + x).wrapping_sub(w));
                let low = (u.min(3) * 4 + v.min(3)) as u32;
                self.sign.ctx = [cls, sg * 16 + low + 144 * (cls), low * 8 + cls, sg, 0, 0];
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
                c.cat(13 + pl);
                // Чи це вже все: той самий контекст, інший вузол.
                if par(10, 0xfff) >> 5 & 1 == 1 { self.coef.ctx[5] = q(l, recent / 4) * 8 + cls; }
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
        out
    }
}
