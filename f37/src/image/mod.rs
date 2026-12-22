//! Кодек картинки v0: косинусні хвилі через УСЕ фото, без квадратиків.
//!
//! Корінь дерева: `image(W, H, [світло, синява, червоність])`, кожен шар - `[δ, κ, рядки]`.
//! Рядок номер v (з нуля) - хвилі з v півхвилями вниз: `[пропуск, n, пропуск, n, ...]`, де
//! пропуск - скільки нульових u перед наступною хвилею, n - її рівень (ціле, не нуль).
//!
//! шар(x, y) = Σ n·δ·e^(κ·ρ)·cos(π·u·x)·cos(π·v·y)·cᵤ·cᵥ/√(W·H), x та y від 0 до 1,
//! ρ = √((u/W)² + (v/H)²), c₀ = 1, решта c = √2.
//! Що дрібніша хвиля, то грубіше округлення - око дрібне бачить гірше.
//! Сам колір (світло, синява, червоність -> RGB, BT.601) збирає декодер.

pub mod dct;

use crate::tokens::Writer;
use crate::eval::{EvalError, Value};
use crate::expr::{Node, Op, Program};
use dct::Dct;
use rayon::prelude::*;

/// Найбільше пікселів, які декодер погодиться малювати.
pub const MAX_PIXELS: usize = 200_000_000;

#[derive(Clone, Debug)]
pub struct Plane {
    pub delta: f64,
    pub kappa: f64,
    /// rows[v] = [(u, n)], u зростає, n != 0.
    pub rows: Vec<Vec<(u32, i32)>>,
}

#[derive(Clone, Debug)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub planes: Vec<Plane>,
}

/// Крок округлення ділиться на 37: δ = k/37.
pub(crate) const DELTA_DEN: i64 = 37;

/// Якість 1..100 -> (k для світла, k для кольору). Шкала як у JPEG: 50 - база, 100 - майже без втрат.
pub(crate) fn deltas(quality: f64) -> (i64, i64) {
    let q = quality.clamp(1.0, 100.0);
    let s = if q < 50.0 { 50.0 / q } else { (100.0 - q) / 50.0 };
    let k = |base: f64| ((base * s).max(0.6) * DELTA_DEN as f64).round() as i64;
    (k(14.0), k(18.0))
}

/// κ: у світла 37/37, у кольорових шарів 73/37.
pub(crate) fn kappa(plane: usize) -> (Node, f64) {
    let top = if plane == 0 { Node::N37 } else { Node::N73 };
    (Node::bin(Op::Div, top, Node::N37), if plane == 0 { 1.0 } else { 73.0 / 37.0 })
}

impl Image {
    pub fn waves(&self) -> [usize; 3] {
        std::array::from_fn(|i| self.planes.get(i).map_or(0, |p| p.rows.iter().map(Vec::len).sum()))
    }

    /// rgb - W·H трійок. quality 1..100.
    pub fn analyze(rgb: &[u8], w: usize, h: usize, quality: f64) -> Image {
        assert_eq!(rgb.len(), w * h * 3);
        let (kl, kc) = deltas(quality);
        let (dw, dh) = (Dct::new(w), Dct::new(h));
        let norm = 1.0 / ((w * h) as f64).sqrt();
        let planes = (0..3)
            .map(|c| {
                let f: Vec<f32> = rgb.par_chunks_exact(3).map(|p| to_ycc(p)[c]).collect();
                let a = dct::forward2(&f, &dw, &dh);
                let delta = if c == 0 { kl } else { kc } as f64 / DELTA_DEN as f64;
                let kappa = kappa(c).1;
                let mut rows: Vec<Vec<(u32, i32)>> = a
                    .par_chunks_exact(w)
                    .enumerate()
                    .map(|(v, row)| {
                        let level = |(u, &x): (usize, &f32)| {
                            let q = x as f64 * norm * c0(u) * c0(v) / step(u, v, w, h, delta, kappa);
                            // Мертва зона: хвилю, слабшу за 0.62 кроку, дешевше викинути.
                            let n = (q.abs() + 0.38).floor() as i32;
                            (n != 0).then(|| (u as u32, if q < 0.0 { -n } else { n }))
                        };
                        row.iter().enumerate().filter_map(level).collect()
                    })
                    .collect();
                while rows.last().is_some_and(Vec::is_empty) {
                    rows.pop();
                }
                Plane { delta, kappa, rows }
            })
            .collect();
        Image { w, h, planes }
    }

    /// Малює у будь-якому розмірі: формула неперервна, тож зайві чи відсутні пікселі не проблема.
    pub fn render(&self, ow: usize, oh: usize) -> Vec<u8> {
        let (dw, dh) = (Dct::new(ow), Dct::new(oh));
        let norm = 1.0 / ((self.w * self.h) as f64).sqrt();
        let planes: Vec<Vec<f32>> = self
            .planes
            .iter()
            .map(|p| {
                let mut a = vec![0.0f32; ow * oh];
                a.par_chunks_exact_mut(ow).zip(&p.rows).enumerate().for_each(|(v, (out, row))| {
                    for &(u, n) in row.iter().filter(|q| (q.0 as usize) < ow) {
                        let u = u as usize;
                        let s = step(u, v, self.w, self.h, p.delta, p.kappa);
                        out[u] = (n as f64 * s * norm * c0(u) * c0(v)) as f32;
                    }
                });
                dct::inverse2(&a, &dw, &dh)
            })
            .collect();
        let at = |c: usize, i: usize| planes.get(c).map_or(0.0, |p| p[i]);
        let mut out = vec![0u8; ow * oh * 3];
        out.par_chunks_exact_mut(3)
            .enumerate()
            .for_each(|(i, px)| px.copy_from_slice(&to_rgb([at(0, i), at(1, i), at(2, i)])));
        out
    }

    pub fn write(&self, o: &mut Writer) {
        o.open(); // порожній пул
        o.close();
        o.op(Op::Image);
        o.int(self.w as i64);
        o.int(self.h as i64);
        o.open();
        for (c, p) in self.planes.iter().enumerate() {
            o.open();
            o.ratio((p.delta * DELTA_DEN as f64).round() as i64, DELTA_DEN);
            o.node(&kappa(c).0);
            o.open();
            for row in &p.rows {
                o.open();
                let mut next = 0u32;
                for &(u, n) in row {
                    o.int((u - next) as i64);
                    o.int(n as i64);
                    next = u + 1;
                }
                o.close();
            }
            o.close();
            o.close();
        }
        o.close();
    }

    /// Дерево - для показу формули.
    pub fn to_program(&self) -> Program {
        let mut o = Writer::default();
        self.write(&mut o);
        Program::from_nibbles(&o.out).expect("щойно записане читається")
    }

    pub fn from_value(v: &Value) -> Result<Image, EvalError> {
        let e = |s: &str| EvalError(s.into());
        let Value::Tagged(Op::Image, a) = v else { return Err(e("корінь не image(...)")) };
        let int = |v: &Value, lo: f64, hi: f64| -> Result<f64, EvalError> {
            let x = v.num()?.round();
            if x >= lo && x <= hi { Ok(x) } else { Err(EvalError(format!("дивне число в картинці: {x}"))) }
        };
        let w = int(&a[0], 1.0, 1e6)? as usize;
        let h = int(&a[1], 1.0, 1e6)? as usize;
        if w * h > MAX_PIXELS {
            return Err(e("картинка завелика"));
        }
        let mut planes = Vec::new();
        for p in a[2].list()? {
            let [delta, kappa, rows] = p.list()? else { return Err(e("шар - це [δ, κ, рядки]")) };
            let rows = rows.list()?;
            if rows.len() > h {
                return Err(e("хвиль униз більше, ніж рядків"));
            }
            let rows = rows
                .iter()
                .map(|r| {
                    let mut next = 0u32;
                    r.list()?
                        .chunks(2)
                        .map(|q| {
                            let [gap, n] = q else { return Err(e("пропуск без рівня")) };
                            let u = next + int(gap, 0.0, w as f64)? as u32;
                            if u as usize >= w {
                                return Err(e("хвиля за межами ширини"));
                            }
                            next = u + 1;
                            Ok((u, int(n, -1e9, 1e9)? as i32))
                        })
                        .collect()
                })
                .collect::<Result<_, _>>()?;
            planes.push(Plane { delta: delta.num()?, kappa: kappa.num()?, rows });
        }
        if planes.len() != 1 && planes.len() != 3 {
            return Err(e("у картинки 1 або 3 шари"));
        }
        Ok(Image { w, h, planes })
    }
}

pub(crate) fn c0(k: usize) -> f64 {
    if k == 0 { 1.0 } else { std::f64::consts::SQRT_2 }
}

fn step(u: usize, v: usize, w: usize, h: usize, delta: f64, kappa: f64) -> f64 {
    let rho = (u as f64 / w as f64).hypot(v as f64 / h as f64);
    delta * (kappa * rho).exp()
}

pub(crate) fn to_ycc(p: &[u8]) -> [f32; 3] {
    let [r, g, b] = [p[0] as f32, p[1] as f32, p[2] as f32];
    let y = 0.299 * r + 0.587 * g + 0.114 * b;
    [y, (b - y) / 1.772, (r - y) / 1.402]
}

pub(crate) fn to_rgb([y, b, r]: [f32; 3]) -> [u8; 3] {
    [y + 1.402 * r, y - 0.344_136 * b - 0.714_136 * r, y + 1.772 * b].map(|v| v.round().clamp(0.0, 255.0) as u8)
}

pub fn psnr(a: &[u8], b: &[u8]) -> f64 {
    let e: f64 = a.iter().zip(b).map(|(x, y)| (*x as f64 - *y as f64).powi(2)).sum();
    10.0 * (65025.0 * a.len() as f64 / e.max(1e-9)).log10()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::ConstCompiler;
    use crate::header::{CODEC_IMAGE_COS, Kind};

    fn sample(w: usize, h: usize) -> Vec<u8> {
        (0..w * h)
            .flat_map(|i| {
                let (x, y) = ((i % w) as f32 / w as f32, (i / w) as f32 / h as f32);
                let blob = if (x - 0.6).hypot(y - 0.4) < 0.2 { 90.0 } else { 0.0 };
                [40.0 + 100.0 * x + blob, 90.0 + 80.0 * y, 200.0 - 120.0 * x * y - blob].map(|v| v as u8)
            })
            .collect()
    }

    #[test]
    fn file_roundtrip_and_quality() {
        // непарні й різні сторони навмисно
        let (w, h) = (73, 37);
        let src = sample(w, h);
        let mut last = (0usize, 0.0f64);
        for q in [5.0, 50.0, 90.0, 100.0] {
            let im = Image::analyze(&src, w, h, q);
            let prog = im.to_program();
            let file = crate::write_file(Kind::Image, CODEC_IMAGE_COS, &prog);
            let (head, back) = crate::read_file(&file).unwrap();
            assert_eq!(head.kind, Kind::Image);
            let im2 = Image::from_value(&crate::eval::eval_program(&back).unwrap()).unwrap();
            let out = im2.render(w, h);
            assert_eq!(out, im.render(w, h));
            let now = (file.len(), psnr(&src, &out));
            assert!(now.0 > last.0 && now.1 > last.1, "якість {q}: {now:?} не краще за {last:?}");
            last = now;
        }
        assert!(last.1 > 42.0, "якість 100 дала лише {:.1} дБ", last.1);
    }

    #[test]
    fn only_37_and_73_in_text() {
        let im = Image::analyze(&sample(40, 30), 40, 30, 60.0);
        let text = im.to_program().to_string();
        let bad = text.split(|c: char| !c.is_ascii_digit()).filter(|s| !matches!(*s, "" | "37" | "73")).count();
        assert_eq!(bad, 0);
    }

    #[test]
    fn scales_smoothly() {
        let im = Image::analyze(&sample(64, 48), 64, 48, 90.0);
        let (small, big) = (im.render(64, 48), im.render(192, 144));
        // центр пікселя (10, 10) - це центр пікселя (31, 31) утричі більшої картинки
        for (x, y) in [(10, 10), (30, 20), (50, 40)] {
            let (a, b) = ((y * 64 + x) * 3, ((y * 3 + 1) * 192 + x * 3 + 1) * 3);
            for c in 0..3 {
                assert!((small[a + c] as i32 - big[b + c] as i32).abs() <= 1);
            }
        }
    }

    #[test]
    fn broken_images_are_errors() {
        let mut cc = ConstCompiler::new(9);
        let img = |rows: Vec<Node>| {
            let plane = Node::List(vec![Node::N37, Node::N37, Node::List(rows)]);
            let root = Node::op(Op::Image, vec![Node::N37, Node::N37, Node::List(vec![plane])]);
            Image::from_value(&crate::eval::eval_program(&Program { pool: vec![], root }).unwrap())
        };
        assert!(img(vec![Node::List(vec![cc.int(0), Node::N73])]).is_ok());
        assert!(img(vec![Node::List(vec![Node::N37, Node::N73])]).is_err());
        assert!(img(vec![Node::List(vec![Node::N37])]).is_err());
        assert!(img(vec![Node::List(vec![]); 38]).is_err());
    }
}
