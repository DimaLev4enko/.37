//! Косинусне перетворення будь-якої довжини через FFT (алгоритм Махоула), без нормування:
//! пряме X[k] = Σ x[i]·cos(π·k·(i+½)/n), зворотне x[i] = Σ X[k]·cos(π·k·(i+½)/n).

use rayon::prelude::*;
use rustfft::{Fft, FftPlanner, num_complex::Complex32};
use std::sync::Arc;

pub struct Dct {
    n: usize,
    fwd: Arc<dyn Fft<f32>>,
    inv: Arc<dyn Fft<f32>>,
    /// e^(-iπk/2n)
    tw: Vec<Complex32>,
}

impl Dct {
    pub fn new(n: usize) -> Dct {
        let mut p = FftPlanner::new();
        let tw = (0..n)
            .map(|k| {
                let a = -std::f64::consts::PI * k as f64 / (2 * n) as f64;
                Complex32::new(a.cos() as f32, a.sin() as f32)
            })
            .collect();
        Dct { n, fwd: p.plan_fft_forward(n), inv: p.plan_fft_inverse(n), tw }
    }

    fn forward(&self, x: &mut [f32], b: &mut Vec<Complex32>) {
        let n = self.n;
        b.clear();
        b.extend(x.iter().step_by(2).map(|&v| Complex32::new(v, 0.0)));
        b.extend(x.iter().skip(1).step_by(2).rev().map(|&v| Complex32::new(v, 0.0)));
        self.fwd.process(b);
        for k in 0..n {
            x[k] = (b[k] * self.tw[k]).re;
        }
    }

    fn inverse(&self, x: &mut [f32], b: &mut Vec<Complex32>) {
        let n = self.n;
        b.clear();
        // Дійсна частина Σ X[k]·e^(iπk/2n)·e^(2πikm/n) - це вже потрібні косинуси парних
        // відліків, а непарні (з кінця) дає та сама сума; уявну частину відкидаємо.
        b.extend(x.iter().zip(&self.tw).map(|(&v, t)| t.conj() * v));
        self.inv.process(b);
        for m in 0..n.div_ceil(2) {
            x[2 * m] = b[m].re;
        }
        for m in 0..n / 2 {
            x[2 * m + 1] = b[n - 1 - m].re;
        }
    }
}

fn transpose(a: &[f32], w: usize) -> Vec<f32> {
    let h = a.len() / w;
    let mut o = vec![0.0; a.len()];
    // Блоками по 16 стовпців, щоб не вбивати кеш на великих фото.
    o.par_chunks_mut(h * 16).enumerate().for_each(|(b, out)| {
        for y in 0..h {
            for (j, col) in out.chunks_exact_mut(h).enumerate() {
                col[y] = a[y * w + b * 16 + j];
            }
        }
    });
    o
}

fn rows(a: &mut [f32], d: &Dct, f: impl Fn(&Dct, &mut [f32], &mut Vec<Complex32>) + Sync) {
    a.par_chunks_exact_mut(d.n).for_each_init(Vec::new, |b, r| {
        // Рядок без хвиль лишається нулем, а таких на відео більшість.
        if r.iter().any(|&v| v != 0.0) {
            f(d, r, b)
        }
    });
}

fn both(a: &[f32], dw: &Dct, dh: &Dct, f: impl Fn(&Dct, &mut [f32], &mut Vec<Complex32>) + Sync + Copy) -> Vec<f32> {
    let mut a = a.to_vec();
    rows(&mut a, dw, f);
    let mut t = transpose(&a, dw.n);
    rows(&mut t, dh, f);
    transpose(&t, dh.n)
}

pub fn forward2(a: &[f32], dw: &Dct, dh: &Dct) -> Vec<f32> {
    both(a, dw, dh, Dct::forward)
}
pub fn inverse2(a: &[f32], dw: &Dct, dh: &Dct) -> Vec<f32> {
    both(a, dw, dh, Dct::inverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_plain_cosines() {
        for n in [1usize, 2, 3, 8, 15, 37, 73] {
            let d = Dct::new(n);
            let x: Vec<f32> = (0..n).map(|i| ((i * i * 7 + 3) % 11) as f32 - 5.0).collect();
            let cs = |k: usize, i: usize| (std::f64::consts::PI * k as f64 * (i as f64 + 0.5) / n as f64).cos();
            let (mut f, mut g, mut b) = (x.clone(), x.clone(), Vec::new());
            d.forward(&mut f, &mut b);
            d.inverse(&mut g, &mut b);
            for j in 0..n {
                let pf: f64 = (0..n).map(|i| x[i] as f64 * cs(j, i)).sum();
                let pg: f64 = (0..n).map(|k| x[k] as f64 * cs(k, j)).sum();
                assert!((f[j] as f64 - pf).abs() < 1e-3, "пряме n={n} k={j}: {} і {pf}", f[j]);
                assert!((g[j] as f64 - pg).abs() < 1e-3, "зворотне n={n} i={j}: {} і {pg}", g[j]);
            }
        }
    }
}
