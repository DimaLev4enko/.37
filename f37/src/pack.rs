//! Стискач токенів: арифметичне кодування з передбаченням (кілька контекстів + змішувач).
//!
//! Токени байткоду дуже передбачувані (`37/37` - це завжди ті самі три токени), а zstd мислить
//! байтами і цього не бачить. Тут модель розуміє дерево: знає, який це елемент списку і якими
//! були попередні. Уся арифметика ціла, тож результат однаковий на будь-якій машині.
//!
//! Формат: u32 LE - кількість токенів, далі біти арифметичного кодера.

use crate::expr::{T_END, T_EXT, T_LIST, T_REF, token_arity};

const CTX: usize = 11;
const BITS: usize = 20;

/// Стежить за деревом: де ми всередині списку і якими були сусідні елементи.
struct Shape {
    /// Скільки аргументів ще чекає кожна операція; -1 - список.
    stack: Vec<i32>,
    index: Vec<u32>,
    ext: bool,
    in_ref: bool,
    /// Хеш токенів поточного елемента і хеші чотирьох попередніх.
    cur: u32,
    prev: [u32; 4],
}

fn mix(h: u32, v: u32) -> u32 {
    (h ^ v.wrapping_add(0x9E37_79B9)).wrapping_mul(0x2C1B_3C6D).rotate_left(13)
}

impl Shape {
    fn new() -> Shape {
        Shape { stack: vec![], index: vec![0], ext: false, in_ref: false, cur: 0, prev: [0; 4] }
    }

    fn done(&mut self) {
        while let Some(top) = self.stack.last_mut() {
            if *top < 0 {
                break;
            }
            *top -= 1;
            if *top > 0 {
                return;
            }
            self.stack.pop();
        }
        self.element();
    }

    fn element(&mut self) {
        self.prev = [self.cur, self.prev[0], self.prev[1], self.prev[2]];
        self.cur = 0;
        if let Some(i) = self.index.last_mut() {
            *i += 1;
        }
    }

    fn push(&mut self, t: u8) {
        self.cur = mix(self.cur, t as u32 + 1);
        if self.in_ref {
            if t == T_REF {
                self.in_ref = false;
                self.done();
            }
            return;
        }
        if !self.ext {
            match t {
                T_EXT => {
                    self.ext = true;
                    return;
                }
                T_REF => {
                    self.in_ref = true;
                    return;
                }
                T_LIST => {
                    self.stack.push(-1);
                    self.index.push(0);
                    self.cur = 0;
                    return;
                }
                T_END => {
                    // Незакриті операції тут можливі лише у зіпсованих даних.
                    while self.stack.pop().is_some_and(|x| x >= 0) {}
                    if self.index.len() > 1 {
                        self.index.pop();
                    }
                    self.cur = 0x37;
                    self.done();
                    return;
                }
                _ => {}
            }
        }
        let n = token_arity(t, self.ext);
        self.ext = false;
        if n == 0 { self.done() } else { self.stack.push(n as i32) }
    }
}

struct Model {
    shape: Shape,
    /// Останні токени, по 4 біти.
    hist: u64,
    /// Імовірність (верхні 22 біти) + лічильник (нижні 10) для кожного контексту.
    t: Vec<u32>,
    base: [usize; CTX],
    slot: [usize; CTX],
    st: [i32; CTX],
    w: Vec<i32>,
    wsel: usize,
    node: usize,
    pr: i32,
    stretch: Vec<i16>,
}

fn squash(d: i32) -> i32 {
    const T: [i32; 33] = [
        1, 2, 3, 6, 10, 16, 27, 45, 73, 120, 194, 310, 488, 747, 1101, 1546, 2047, 2549, 2994, 3348, 3607, 3785, 3901,
        3975, 4024, 4050, 4068, 4079, 4085, 4089, 4092, 4093, 4094,
    ];
    if d > 2047 {
        return 4095;
    }
    if d < -2047 {
        return 0;
    }
    let w = d & 127;
    let i = ((d >> 7) + 16) as usize;
    (T[i] * (128 - w) + T[i + 1] * w + 64) >> 7
}

impl Model {
    fn new() -> Model {
        let mut stretch = vec![2047i16; 4096];
        let mut pi = 0;
        for x in -2047..=2047 {
            let v = squash(x);
            for s in &mut stretch[pi as usize..=v as usize] {
                *s = x as i16;
            }
            pi = pi.max(v + 1);
        }
        let mut m = Model {
            shape: Shape::new(),
            hist: 0,
            t: vec![1 << 31; CTX << BITS],
            base: [0; CTX],
            slot: [0; CTX],
            st: [0; CTX],
            w: vec![(1 << 16) / 4; CTX * 16 * 32],
            wsel: 0,
            node: 1,
            pr: 2048,
            stretch,
        };
        m.contexts();
        m.predict();
        m
    }

    /// Контексти для наступного токена.
    fn contexts(&mut self) {
        let s = &self.shape;
        let par = s.index.last().unwrap() % 2 + 2 * (s.index.len().min(7) as u32) + 16 * s.ext as u32;
        let last = |k: u32| (self.hist & ((1u64 << (4 * k)) - 1)) as u32;
        let own = mix(mix(par, s.cur), 7);
        let c: [u32; CTX] = [
            par,
            last(2),
            last(4),
            last(6),
            last(8),
            own,
            mix(own, s.prev[0]),
            mix(own, s.prev[1]),
            mix(mix(own, s.prev[0]), s.prev[1]),
            mix(mix(own, s.prev[1]), s.prev[3]),
            mix(mix(mix(own, s.prev[0]), s.prev[1]), s.prev[2]),
        ];
        for (i, c) in c.into_iter().enumerate() {
            let h = mix(mix(c, i as u32), 0x3773);
            self.base[i] = (i << BITS) + ((h as usize) & ((1 << BITS) - 16));
        }
        self.wsel = par as usize & 31;
    }

    fn predict(&mut self) {
        let w = &self.w[(self.wsel * 16 + self.node) * CTX..][..CTX];
        let mut dot = 0i64;
        for i in 0..CTX {
            self.slot[i] = self.base[i] + self.node;
            self.st[i] = self.stretch[(self.t[self.slot[i]] >> 20) as usize] as i32;
            dot += self.st[i] as i64 * w[i] as i64;
        }
        self.pr = squash((dot >> 16).clamp(-2047, 2047) as i32).clamp(1, 4094);
    }

    fn update(&mut self, bit: u32) {
        let err = (((bit as i32) << 12) - self.pr) * 6;
        let w = &mut self.w[(self.wsel * 16 + self.node) * CTX..][..CTX];
        for i in 0..CTX {
            w[i] += (self.st[i] * err + 0x2000) >> 14;
            let e = &mut self.t[self.slot[i]];
            let (p, n) = ((*e >> 10) as i64, (*e & 1023) as i64);
            let target = if bit == 1 { (1i64 << 22) - 1 } else { 0 };
            let p = p + (target - p) * 2 / (2 * n + 3);
            *e = ((p as u32) << 10) | (n + 1).min(250) as u32;
        }
        self.node = self.node * 2 + bit as usize;
        if self.node >= 16 {
            let t = (self.node - 16) as u8;
            self.hist = (self.hist << 4) | t as u64;
            self.shape.push(t);
            self.node = 1;
            self.contexts();
        }
        self.predict();
    }
}

pub fn pack(nib: &[u8]) -> Vec<u8> {
    let mut out = (nib.len() as u32).to_le_bytes().to_vec();
    let (mut m, mut lo, mut hi) = (Model::new(), 0u32, u32::MAX);
    for &t in nib {
        for k in (0..4).rev() {
            let bit = (t >> k & 1) as u32;
            let mid = lo + ((hi - lo) as u64 * m.pr as u64 >> 12) as u32;
            if bit == 1 { hi = mid } else { lo = mid + 1 }
            m.update(bit);
            while (lo ^ hi) >> 24 == 0 {
                out.push((hi >> 24) as u8);
                lo <<= 8;
                hi = hi << 8 | 255;
            }
        }
    }
    out.extend_from_slice(&hi.to_be_bytes());
    out
}

/// None - дані обрізані або довжина неможлива.
pub fn unpack(b: &[u8]) -> Option<Vec<u8>> {
    let n = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
    let mut src = b[4..].iter();
    let mut x = 0u32;
    for _ in 0..4 {
        x = x << 8 | *src.next()? as u32;
    }
    let (mut m, mut lo, mut hi) = (Model::new(), 0u32, u32::MAX);
    let mut out = Vec::new();
    for _ in 0..n {
        let mut t = 0u8;
        for _ in 0..4 {
            let mid = lo + ((hi - lo) as u64 * m.pr as u64 >> 12) as u32;
            let bit = (x <= mid) as u32;
            if bit == 1 { hi = mid } else { lo = mid + 1 }
            m.update(bit);
            t = t << 1 | bit as u8;
            while (lo ^ hi) >> 24 == 0 {
                lo <<= 8;
                hi = hi << 8 | 255;
                x = x << 8 | *src.next()? as u32;
            }
        }
        out.push(t);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_even_on_garbage() {
        let mut s = 37u32;
        let mut rnd = |n: usize| -> Vec<u8> {
            (0..n)
                .map(|_| {
                    s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (s >> 28) as u8
                })
                .collect()
        };
        for n in [0, 1, 2, 37, 5000] {
            let x = rnd(n);
            assert_eq!(unpack(&pack(&x)).unwrap(), x);
        }
        let x = [5u8, 0, 0, 9, 5, 0, 0].repeat(2000);
        let p = pack(&x);
        assert_eq!(unpack(&p).unwrap(), x);
        assert!(p.len() < 200, "повтор стиснувся лише до {}", p.len());
        assert!(unpack(&p[..p.len() / 2]).is_none());
        assert!(unpack(&[]).is_none());
    }
}
