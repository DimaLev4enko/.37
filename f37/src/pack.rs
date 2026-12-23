//! Стискач токенів: словник виразів + арифметичне кодування з передбаченням.
//!
//! Токени розбиваються на слова: `[`, `]`, ціле число-вираз (`37/37 + √(73-37)`) або окремий
//! токен операції, в якої всередині є список. Вирази йдуть у словник за частотою, а потік слів
//! кодується по 4 біти змішувачем контекстів. Розпаковування дає рівно ті самі токени.
//! Уся арифметика ціла, тож результат однаковий на будь-якій машині.
//!
//! Дані = блоки: байт (біт 0 - початок частини, біт 1 - кадри відео, див. `flowpack`), u32 токенів, u32 байтів, біти.
//! Блоки незалежні: рахуються паралельно, а відео читає свої частини окремо.

use crate::flowpack::{self, Clip, Lists};
use crate::tokens::{self, Writer};
use crate::expr::{T_37, T_73, T_END, T_EXT, T_EXT2, T_LIST, T_PAD, T_REF, token_op};
use rayon::prelude::*;
use std::collections::HashMap;

/// Слів у блоці.
const BLOCK: usize = 1 << 18;
const HEAD: usize = 9;
/// Довші вирази у словник не беремо.
const MAX_ITEM: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Close,
    Open,
    /// Номер виразу у словнику блоку.
    Item(u32),
    /// Окремий токен.
    Raw(u8),
}

// ---------- токени <-> слова ----------

/// Кінець виразу без списків, що починається з `i`; None - є список, він задовгий або обірваний.
fn item_end(nib: &[u8], i: usize) -> Option<usize> {
    let (mut p, mut need) = (i, 1usize);
    while need > 0 {
        if p - i > MAX_ITEM {
            return None;
        }
        let t = *nib.get(p)?;
        p += 1;
        need -= 1;
        match t {
            T_37 | T_73 => {}
            T_REF => {
                while matches!(nib.get(p), Some(&(T_37 | T_73))) {
                    p += 1;
                }
                if nib.get(p) != Some(&T_REF) {
                    return None;
                }
                p += 1;
            }
            T_LIST | T_END | T_PAD => return None,
            T_EXT => {
                let c = *nib.get(p)?;
                p += 1;
                if c == T_EXT2 {
                    return None;
                }
                need += token_op(c, 1)?.arity();
            }
            _ => need += token_op(t, 0).map_or(0, |o| o.arity()),
        }
    }
    Some(p)
}

/// Словник і слова одного шматка токенів.
struct Parsed<'a> {
    words: Vec<Word>,
    /// Довжина кожного слова в токенах.
    dict: Vec<&'a [u8]>,
    len: Vec<u32>,
}

fn parse(nib: &[u8]) -> Parsed<'_> {
    let (mut words, mut len) = (Vec::new(), Vec::new());
    let mut ids: HashMap<&[u8], u32> = HashMap::new();
    let mut dict = Vec::new();
    let mut i = 0;
    let mut raw = 0usize;
    while i < nib.len() {
        // Хвіст EXT-операції - теж окремі токени, а не початок виразу.
        let (w, n) = match nib[i] {
            t if raw > 0 => {
                raw = if raw == 1 && t == T_EXT2 { 1 } else { 0 };
                (Word::Raw(t), 1)
            }
            T_LIST => (Word::Open, 1),
            T_END => (Word::Close, 1),
            t => match item_end(nib, i) {
                Some(e) => {
                    let k = &nib[i..e];
                    let id = *ids.entry(k).or_insert_with(|| {
                        dict.push(k);
                        dict.len() as u32 - 1
                    });
                    (Word::Item(id), e - i)
                }
                None => {
                    raw = (t == T_EXT) as usize;
                    (Word::Raw(t), 1)
                }
            },
        };
        words.push(w);
        len.push(n as u32);
        i += n;
    }
    Parsed { words, dict, len }
}

/// Для шматка відео v1: списки кадрів стискає `flowpack`, що знає їхній зміст. Інше - як `pack`.
pub fn pack_grid(nib: &[u8]) -> Vec<u8> {
    let packed = clip_of(nib).filter(|c| same(&clip_words(c), nib)).and_then(|c| flowpack::encode(&c));
    let Some(bits) = packed else { return pack(nib) };
    let mut out = vec![3];
    out.extend((nib.len() as u32).to_le_bytes());
    out.extend((bits.len() as u32).to_le_bytes());
    out.extend(bits);
    out
}

/// Токени -> списки кадрів, якщо це шматок `[N, Δ, [черга], [кадри]]`.
fn clip_of(nib: &[u8]) -> Option<Clip> {
    let p = parse(nib);
    let int = |i: u32| {
        let v = tokens::eval_item(p.dict[i as usize]).ok()?.round();
        (v.abs() < 1e6).then_some(v as i32)
    };
    let values: Vec<Option<i32>> = (0..p.dict.len() as u32).map(int).collect();
    let mut w = p.words.iter().copied();
    let (Word::Open, Word::Item(n), Word::Item(delta), Word::Open) = (w.next()?, w.next()?, w.next()?, w.next()?) else {
        return None;
    };
    let n = values[n as usize].filter(|n| *n >= 0)? as i64;
    let mut order = Vec::new();
    while let Word::Item(t) = w.next()? {
        let Word::Item(q) = w.next()? else { return None };
        order.push((values[t as usize]? as i64, values[q as usize]? as i64));
    }
    if w.next()? != Word::Open {
        return None;
    }
    let mut frames = Vec::new();
    while w.next()? == Word::Open {
        let mut f = Lists::default();
        for lists in &mut f {
            if w.next()? != Word::Open {
                return None;
            }
            while w.next()? == Word::Open {
                let mut l = Vec::new();
                while let Word::Item(i) = w.next()? {
                    l.push(values[i as usize]?);
                }
                lists.push(l);
            }
        }
        if w.next()? != Word::Close {
            return None;
        }
        frames.push(f);
    }
    Some(Clip { n, delta: p.dict[delta as usize].to_vec(), order, frames })
}

/// Списки кадрів -> слова і словник, рівно як їх пише `flow`.
fn clip_words(c: &Clip) -> (Vec<Word>, Vec<Vec<u8>>) {
    let mut dict = vec![c.delta.clone()];
    let mut ids: HashMap<i64, u32> = HashMap::new();
    // Малі числа - через таблицю: їх мільйони.
    let mut small = [u32::MAX; 256];
    let mut writer = Writer::default();
    let mut item = |v: i64| {
        let near = usize::try_from(v + 128).ok().filter(|i| *i < 256);
        if let Some(i) = near.filter(|i| small[*i] != u32::MAX) {
            return Word::Item(small[i]);
        }
        let id = *ids.entry(v).or_insert_with(|| {
            writer.out.clear();
            writer.int(v);
            dict.push(writer.out.clone());
            dict.len() as u32 - 1
        });
        if let Some(i) = near {
            small[i] = id;
        }
        Word::Item(id)
    };
    let mut w = vec![Word::Open, item(c.n), Word::Item(0), Word::Open];
    w.extend(c.order.iter().flat_map(|&(t, q)| [t, q]).map(&mut item));
    w.extend([Word::Close, Word::Open]);
    for f in &c.frames {
        w.push(Word::Open);
        for lists in f {
            w.push(Word::Open);
            for l in lists {
                w.push(Word::Open);
                w.extend(l.iter().map(|&v| item(v as i64)));
                w.push(Word::Close);
            }
            w.push(Word::Close);
        }
        w.push(Word::Close);
    }
    w.extend([Word::Close, Word::Close]);
    (w, dict)
}

/// Чи дають слова рівно ці токени.
fn same((words, dict): &(Vec<Word>, Vec<Vec<u8>>), mut nib: &[u8]) -> bool {
    for w in words {
        let t: &[u8] = match w {
            Word::Open => &[T_LIST],
            Word::Close => &[T_END],
            Word::Raw(t) => std::slice::from_ref(t),
            Word::Item(i) => &dict[*i as usize],
        };
        let Some(rest) = nib.strip_prefix(t) else { return false };
        nib = rest;
    }
    nib.is_empty()
}

/// Одна частина (часто - весь файл) -> блоки.
pub fn pack(nib: &[u8]) -> Vec<u8> {
    let p = parse(nib);
    let blocks: Vec<Vec<u8>> = p
        .words
        .par_chunks(BLOCK)
        .zip(p.len.par_chunks(BLOCK))
        .enumerate()
        .map(|(i, (w, l))| {
            let bits = encode(w, &p.dict);
            let mut out = vec![(i == 0) as u8];
            out.extend(l.iter().sum::<u32>().to_le_bytes());
            out.extend((bits.len() as u32).to_le_bytes());
            out.extend(bits);
            out
        })
        .collect();
    blocks.concat()
}

/// Межі частин у даних. None - блоки обірвані.
pub fn parts(b: &[u8]) -> Option<Vec<std::ops::Range<usize>>> {
    let mut v: Vec<std::ops::Range<usize>> = Vec::new();
    let mut p = 0;
    while p < b.len() {
        let n = u32::from_le_bytes(b.get(p + 5..p + HEAD)?.try_into().ok()?) as usize;
        let end = p.checked_add(HEAD + n)?;
        b.get(p..end)?;
        match v.last_mut() {
            Some(r) if b[p] & 1 == 0 => r.end = end,
            _ => v.push(p..end),
        }
        p = end;
    }
    Some(v)
}

/// Слова і словник кожного блоку частини.
pub fn unpack_words(mut b: &[u8]) -> Option<Vec<(Vec<Word>, Vec<Vec<u8>>)>> {
    let mut blocks = Vec::new();
    while !b.is_empty() {
        let word = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize);
        let (tokens, n) = (word(1)?, word(5)?);
        blocks.push((tokens, b.get(HEAD..HEAD.checked_add(n)?)?, b[0] & 2 != 0));
        b = &b[HEAD + n..];
    }
    blocks
        .into_par_iter()
        .map(|(tokens, bits, grid)| {
            let (w, d) = if grid { clip_words(&flowpack::decode(bits, tokens)?) } else { decode(bits, usize::MAX)? };
            let len = |w: &Word| if let Word::Item(i) = w { d[*i as usize].len() } else { 1 };
            (w.iter().map(len).sum::<usize>() == tokens).then_some((w, d))
        })
        .collect()
}

/// Шматок відео від `pack_grid` одразу числами, без токенів. None - це звичайні блоки або дані зіпсовані.
pub fn unpack_clip(b: &[u8]) -> Option<Clip> {
    let word = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize);
    if b.first()? & 2 == 0 || word(5)? != b.len() - HEAD {
        return None;
    }
    flowpack::decode(&b[HEAD..], word(1)?)
}

/// Вираз на місці `at` серед перших слів частини; далі нічого не розпаковується.
pub fn first_item(b: &[u8], at: usize) -> Option<Vec<u8>> {
    let n = u32::from_le_bytes(b.get(5..HEAD)?.try_into().ok()?) as usize;
    let bits = b.get(HEAD..HEAD.checked_add(n)?)?;
    let (w, d) = match (b[0] & 2 != 0, at) {
        // Кількість кадрів видно без розпаковування.
        (true, 1) => return Some(clip_words(&Clip { n: flowpack::peek(bits)?, delta: vec![], order: vec![], frames: vec![] }).1.pop()?),
        (true, _) => clip_words(&flowpack::decode(bits, u32::from_le_bytes(b.get(1..5)?.try_into().ok()?) as usize)?),
        _ => decode(bits, at + 1)?,
    };
    if let Word::Item(i) = w.get(at)? { d.get(*i as usize).cloned() } else { None }
}

/// Чи починається частина з `]`.
pub fn starts_with_close(b: &[u8]) -> Option<bool> {
    let n = u32::from_le_bytes(b.get(5..HEAD)?.try_into().ok()?) as usize;
    let bits = b.get(HEAD..HEAD.checked_add(n)?)?;
    Some(b[0] & 2 == 0 && decode(bits, 1)?.0.first() == Some(&Word::Close))
}

/// None - дані зіпсовані.
pub fn unpack(b: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for (words, dict) in unpack_words(b)? {
        for w in words {
            match w {
                Word::Open => out.push(T_LIST),
                Word::Close => out.push(T_END),
                Word::Raw(t) => out.push(t),
                Word::Item(i) => out.extend_from_slice(&dict[i as usize]),
            }
        }
    }
    Some(out)
}

// ---------- модель ----------

const CTX: usize = 10;
const BITS: usize = 18;
/// Перший nibble слова: 0 - `]`, 1 - `[`, 2..=13 - вирази 0..=11, 14 - дальший вираз, 15 - токен.
const NEAR: u32 = 12;

fn mix(h: u32, v: u32) -> u32 {
    (h ^ v.wrapping_add(0x9E37_79B9)).wrapping_mul(0x2C1B_3C6D).rotate_left(13)
}

/// Що було перед цим словом.
struct Around {
    w: [u32; 4],
    index: Vec<u32>,
    /// Довжина попереднього списку поруч (log2).
    near_len: u32,
    /// Середній номер виразу ×16: окремо для парних і непарних місць у списку.
    avg: [u32; 2],
}

impl Around {
    fn push(&mut self, w: Word) {
        let code = match w {
            Word::Close => 0,
            Word::Open => 1,
            Word::Raw(t) => 2 + t as u32,
            Word::Item(i) => 18 + i,
        };
        self.w = [code, self.w[0], self.w[1], self.w[2]];
        match w {
            Word::Open => {
                self.index.push(0);
            }
            Word::Close => {
                let n = if self.index.len() > 1 { self.index.pop().unwrap() } else { 0 };
                self.near_len = 32 - n.leading_zeros();
                *self.index.last_mut().unwrap() += 1;
            }
            Word::Item(i) => {
                let k = self.index.last_mut().unwrap();
                let a = &mut self.avg[*k as usize & 1];
                *a = *a - *a / 8 + i.min(40) * 16 / 8;
                *k += 1;
            }
            Word::Raw(_) => {}
        }
    }
}

struct Model {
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
        Model {
            t: vec![1 << 31; CTX << BITS],
            base: [0; CTX],
            slot: [0; CTX],
            st: [0; CTX],
            w: vec![(1 << 16) / 4; CTX * 16 * 64],
            wsel: 0,
            node: 1,
            pr: 2048,
            stretch,
        }
    }

    fn start(&mut self, sel: u32, ctx: [u32; CTX]) {
        for (i, c) in ctx.into_iter().enumerate() {
            let h = mix(mix(c, sel), 0x3773 + i as u32);
            self.base[i] = (i << BITS) + ((h as usize) & ((1 << BITS) - 16));
        }
        self.wsel = sel as usize & 63;
        self.node = 1;
        self.predict();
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

    /// Повертає true, коли nibble зібрано (він у `node - 16`).
    fn update(&mut self, bit: u32) -> bool {
        let err = (((bit as i32) << 12) - self.pr) * 3;
        let w = &mut self.w[(self.wsel * 16 + self.node) * CTX..][..CTX];
        for i in 0..CTX {
            w[i] += (self.st[i] * err + 0x2000) >> 14;
            let e = &mut self.t[self.slot[i]];
            let (p, n) = ((*e >> 10) as i64, (*e & 1023) as i64);
            let target = if bit == 1 { (1i64 << 22) - 1 } else { 0 };
            let p = p + (target - p) * 2 / (2 * n + 3);
            *e = ((p as u32) << 10) | (n + 1).min(400) as u32;
        }
        self.node = self.node * 2 + bit as usize;
        if self.node >= 16 {
            return true;
        }
        self.predict();
        false
    }
}

/// Арифметичний кодер: одна й та сама хода для запису і читання.
trait Coder {
    /// Кодує nibble `v` (при читанні `v` ігнорується) і повертає справжній.
    fn nibble(&mut self, m: &mut Model, v: u8) -> Option<u8>;
}

struct Enc {
    lo: u32,
    hi: u32,
    out: Vec<u8>,
}

impl Coder for Enc {
    fn nibble(&mut self, m: &mut Model, v: u8) -> Option<u8> {
        for k in (0..4).rev() {
            let bit = (v >> k & 1) as u32;
            let mid = self.lo + (((self.hi - self.lo) as u64 * m.pr as u64) >> 12) as u32;
            if bit == 1 { self.hi = mid } else { self.lo = mid + 1 }
            m.update(bit);
            while (self.lo ^ self.hi) >> 24 == 0 {
                self.out.push((self.hi >> 24) as u8);
                self.lo <<= 8;
                self.hi = self.hi << 8 | 255;
            }
        }
        Some(v)
    }
}

struct Dec<'a> {
    lo: u32,
    hi: u32,
    x: u32,
    src: std::slice::Iter<'a, u8>,
}

impl Coder for Dec<'_> {
    fn nibble(&mut self, m: &mut Model, _: u8) -> Option<u8> {
        loop {
            let mid = self.lo + (((self.hi - self.lo) as u64 * m.pr as u64) >> 12) as u32;
            let bit = (self.x <= mid) as u32;
            if bit == 1 { self.hi = mid } else { self.lo = mid + 1 }
            let done = m.update(bit);
            while (self.lo ^ self.hi) >> 24 == 0 {
                self.lo <<= 8;
                self.hi = self.hi << 8 | 255;
                self.x = self.x << 8 | *self.src.next()? as u32;
            }
            if done {
                return Some((m.node - 16) as u8);
            }
        }
    }
}

/// Число довільної довжини: кількість nibble, потім вони самі.
fn number(c: &mut impl Coder, m: &mut Model, sel: u32, ctx: u32, v: u32) -> Option<u32> {
    let len = (32 - v.leading_zeros()).div_ceil(4);
    m.start(sel, std::array::from_fn(|i| if i % 2 == 0 { 0 } else { ctx }));
    let len = c.nibble(m, len as u8)? as u32;
    if len > 8 {
        return None;
    }
    let mut r = 0u32;
    for i in (0..len).rev() {
        let done = mix(r, i * 16 + len);
        m.start(sel + 1, std::array::from_fn(|i| if i % 2 == 0 { done } else { mix(done, ctx) }));
        r = r << 4 | c.nibble(m, (v >> (4 * i) & 15) as u8)? as u32;
    }
    Some(r)
}

/// Словник: кожен вираз токенами, T_PAD - кінець.
fn dictionary(c: &mut impl Coder, m: &mut Model, items: &[&[u8]]) -> Option<Vec<Vec<u8>>> {
    let n = number(c, m, 32, 0, items.len() as u32)? as usize;
    let mut out: Vec<Vec<u8>> = Vec::new();
    for i in 0..n {
        let mut e = Vec::new();
        loop {
            let k = e.len();
            let tail = |n: usize| e[k.saturating_sub(n)..].iter().fold(k.min(n) as u32, |h, &t| mix(h, t as u32));
            m.start(40, std::array::from_fn(tail));
            let t = c.nibble(m, items.get(i).and_then(|x| x.get(k)).copied().unwrap_or(T_PAD))?;
            if t == T_PAD {
                break;
            }
            if e.len() > MAX_ITEM {
                return None;
            }
            e.push(t);
        }
        out.push(e);
    }
    Some(out)
}

/// Потік слів. При записі `src` - слова, при читанні лише їхня кількість.
fn stream(c: &mut impl Coder, m: &mut Model, src: &[Word], n: usize, dict: usize) -> Option<Vec<Word>> {
    let mut a = Around { w: [0; 4], index: vec![0], near_len: 0, avg: [64; 2] };
    let mut out = Vec::new();
    for i in 0..n {
        let k = *a.index.last().unwrap();
        let side = k as usize & 1;
        let sel = side as u32 + 2 * a.index.len().min(8) as u32;
        let [w1, w2, w3, w4] = a.w;
        let (own, other) = (a.avg[side], a.avg[1 - side]);
        let long = 32 - k.leading_zeros();
        let ctx = [
            0,
            mix(1, w1),
            mix(2, w2),
            mix(mix(3, w1), w2),
            mix(mix(4, w2), w4),
            mix(mix(mix(5, w1), w2), w3),
            mix(mix(6, a.near_len), long),
            mix(mix(7, own / 4), long),
            mix(mix(8, own / 8), w1),
            mix(mix(9, own / 8), other / 8),
        ];
        m.start(sel, ctx);
        let w = src.get(i).copied().unwrap_or(Word::Close);
        let first = match w {
            Word::Close => 0,
            Word::Open => 1,
            Word::Item(i) if i < NEAR => 2 + i as u8,
            Word::Item(_) => 14,
            Word::Raw(_) => 15,
        };
        let w = match c.nibble(m, first)? {
            0 => Word::Close,
            1 => Word::Open,
            14 => {
                let v = if let Word::Item(i) = w { i - NEAR } else { 0 };
                Word::Item(number(c, m, 34 + side as u32 * 2, own / 16, v)?.checked_add(NEAR)?)
            }
            15 => {
                m.start(38, std::array::from_fn(|i| if i % 2 == 0 { w1 } else { mix(w1, w2) }));
                Word::Raw(c.nibble(m, if let Word::Raw(t) = w { t } else { 0 })?)
            }
            t => Word::Item(t as u32 - 2),
        };
        if matches!(w, Word::Item(i) if i as usize >= dict) {
            return None;
        }
        a.push(w);
        out.push(w);
    }
    Some(out)
}

fn encode(words: &[Word], all: &[&[u8]]) -> Vec<u8> {
    // Свій словник блоку, найчастіші вирази перші.
    let mut freq: HashMap<u32, u32> = HashMap::new();
    for w in words {
        if let Word::Item(i) = w {
            *freq.entry(*i).or_default() += 1;
        }
    }
    let mut order: Vec<(u32, u32)> = freq.into_iter().collect();
    order.sort_by_key(|&(i, f)| (std::cmp::Reverse(f), i));
    let rank: HashMap<u32, u32> = order.iter().enumerate().map(|(r, &(i, _))| (i, r as u32)).collect();
    let dict: Vec<&[u8]> = order.iter().map(|&(i, _)| all[i as usize]).collect();
    let words: Vec<Word> = words.iter().map(|&w| if let Word::Item(i) = w { Word::Item(rank[&i]) } else { w }).collect();

    let (mut m, mut c) = (Model::new(), Enc { lo: 0, hi: u32::MAX, out: vec![] });
    number(&mut c, &mut m, 32, 1, words.len() as u32);
    dictionary(&mut c, &mut m, &dict);
    stream(&mut c, &mut m, &words, words.len(), dict.len());
    c.out.extend_from_slice(&c.hi.to_be_bytes());
    c.out
}

fn decode(b: &[u8], most: usize) -> Option<(Vec<Word>, Vec<Vec<u8>>)> {
    let mut c = Dec { lo: 0, hi: u32::MAX, x: 0, src: b.iter() };
    for _ in 0..4 {
        c.x = c.x << 8 | *c.src.next()? as u32;
    }
    let mut m = Model::new();
    let n = number(&mut c, &mut m, 32, 1, 0)? as usize;
    if n > BLOCK {
        return None;
    }
    let dict = dictionary(&mut c, &mut m, &[])?;
    let words = stream(&mut c, &mut m, &[], n.min(most), dict.len())?;
    Some((words, dict))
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
        for n in [0, 1, 2, 37, 5000, 700_000] {
            let x = rnd(n);
            assert!(unpack(&pack(&x)).unwrap() == x, "n = {n}");
        }
        let x = [5u8, 0, 0, 9, 5, 0, 0].repeat(2000);
        let p = pack(&x);
        assert_eq!(unpack(&p).unwrap(), x);
        assert!(p.len() < 200, "повтор стиснувся лише до {}", p.len());
        assert!(unpack(&p[..p.len() / 2]).is_none());
        // зіпсовані біти - помилка або інші токени, але не паніка
        for i in 0..p.len() {
            let mut q = p.clone();
            q[i] ^= 0x55;
            let _ = unpack(&q);
        }
    }

    /// Маленький, але повний шматок відео: усі види клаптиків.
    fn clip() -> Clip {
        let mut s = 73u32;
        let mut rnd = |n: u32| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (s >> 16) % n
        };
        let mut delta = Writer::default();
        delta.ratio(370, 37 * 73);
        let mut frames = Vec::new();
        for k in 0..3 {
            let mut f = Lists::default();
            for _ in 0..5 {
                (0..4).chain([7]).for_each(|i| f[i].push(vec![]));
                if k == 2 {
                    f[8].push(vec![]);
                }
                for _ in 0..7 {
                    let t = if k == 0 { 4 + rnd(2) } else { rnd(6) };
                    f[0].last_mut().unwrap().push((t + 6 * rnd(2)) as i32);
                    let (g, m, y) = [(0, 0, 0), (0, 1, 1), (0, 1, 4), (0, 4, 4), (2, 0, 1), (5, 0, 4)][t as usize];
                    f[1].last_mut().unwrap().extend((0..g).map(|_| rnd(6) as i32));
                    let dir = if k == 2 && t < 4 { rnd(3) } else { 1 };
                    if k == 2 && t < 4 {
                        f[8].last_mut().unwrap().push(dir as i32);
                    }
                    let m = if dir == 0 { 2 * m } else { m };
                    for i in 2..4 {
                        f[i].last_mut().unwrap().extend((0..m).map(|_| rnd(90) as i32 - 45));
                    }
                    for (i, n) in [(4, y), (5, (t > 0) as usize), (6, (t > 0) as usize)] {
                        for _ in 0..n {
                            let most = if i == 4 && y == 1 { 257 } else { 65 };
                            let mut l: Vec<i32> = (0..rnd(most)).map(|_| [0, 0, 1, -1, 5, -900][rnd(6) as usize]).collect();
                            while l.last() == Some(&0) {
                                l.pop();
                            }
                            if i == 4 && !l.is_empty() {
                                f[7].last_mut().unwrap().push(if y == 1 { 0 } else { rnd(4) as i32 });
                            }
                            f[i].push(l);
                        }
                    }
                }
            }
            frames.push(f);
        }
        Clip { n: 3, delta: delta.out, order: vec![(0, 37), (2, 37), (1, 50)], frames }
    }

    #[test]
    fn video_lists() {
        let (words, dict) = clip_words(&clip());
        let nib: Vec<u8> = words
            .iter()
            .flat_map(|w| match w {
                Word::Open => vec![T_LIST],
                Word::Close => vec![T_END],
                Word::Raw(t) => vec![*t],
                Word::Item(i) => dict[*i as usize].clone(),
            })
            .collect();
        let p = pack_grid(&nib);
        assert_eq!(p[0], 3, "списки мають піти через flowpack");
        assert!(unpack(&p).unwrap() == nib);
        assert_eq!(tokens::eval_item(&first_item(&p, 1).unwrap()).unwrap(), 3.0);
        assert_eq!(starts_with_close(&p), Some(false));
        // Не відео - звичайні блоки.
        let other = [T_LIST, 0, 1, T_END];
        assert_eq!(pack_grid(&other), pack(&other));
        // Зіпсоване - помилка або інші числа, але не паніка.
        for i in (0..p.len()).step_by(p.len() / 150 + 1) {
            let mut q = p.clone();
            q[i] ^= 0x55;
            let _ = unpack_clip(&q);
            assert!(unpack_clip(&p[..i]).is_none());
        }
    }

    #[test]
    fn parts_split() {
        let (a, b) = (pack(&[T_LIST, 0, 1, T_END]), pack(&[5, 0, 0]));
        let all = [a.clone(), b].concat();
        let r = parts(&all).unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!(r[0], 0..a.len());
        assert_eq!(unpack(&all[r[1].clone()]).unwrap(), [5, 0, 0]);
        assert_eq!(unpack(&all).unwrap(), [T_LIST, 0, 1, T_END, 5, 0, 0]);
        assert!(parts(&all[..all.len() - 1]).is_none());
    }
}
