//! Рендер параметрів у семпли. Дерево тут уже не інтерпретується: лише осцилятори.

use rayon::prelude::*;
use super::Audio;
use rustfft::{FftPlanner, num_complex::Complex};

/// Детермінований генератор шуму (внутрішня справа декодера).
struct Rng(u64);

impl Rng {
    fn next_f64(&mut self) -> f64 {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let r = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((r >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }

    fn gauss(&mut self) -> (f64, f64) {
        let (u, v) = (self.next_f64(), self.next_f64());
        let r = (-2.0 * u.ln()).sqrt();
        let th = std::f64::consts::TAU * v;
        (r * th.cos(), r * th.sin())
    }
}

pub fn render(a: &Audio) -> Vec<f32> {
    let total = a.frames() * a.hop;
    // Частин завжди вісім, хоч би скільки ядер: сума не залежить від комп'ютера.
    let size = a.partials.len().div_ceil(8).max(1);
    let parts: Vec<Vec<f64>> = a.partials.par_chunks(size).map(|c| add_partials(a, c, total)).collect();
    let mut out = vec![0f64; total];
    for p in parts {
        out.iter_mut().zip(p).for_each(|(o, x)| *o += x);
    }
    if let Some(n) = &a.noise {
        add_noise(a, n, &mut out);
    }
    out.into_iter().map(|x| x as f32).collect()
}

fn add_partials(a: &Audio, partials: &[super::Partial], total: usize) -> Vec<f64> {
    let mut out = vec![0f64; total];
    let nyq = a.sr as f64 / 2.0;
    let hop = a.hop as f64;

    for p in partials {
        if p.l.is_empty() || p.l.len() != p.p.len() {
            continue;
        }
        // Опорні точки (семпл, амплітуда, частота) з нулями по краях.
        let mut pts: Vec<(f64, f64, f64)> = Vec::with_capacity(p.l.len() + 2);
        let f0 = a.freq(p.p[0]);
        pts.push(((p.start as f64 - 1.0) * hop, 0.0, f0));
        for (i, (&l, &pp)) in p.l.iter().zip(&p.p).enumerate() {
            let f = a.freq(pp);
            let amp = if f < nyq { a.amp(l) } else { 0.0 };
            pts.push(((p.start + i) as f64 * hop, amp, f));
        }
        let last = pts.last().unwrap().2;
        pts.push(((p.start + p.l.len()) as f64 * hop, 0.0, last));

        let mut phase = 0.0f64; // у обертах
        for w in pts.windows(2) {
            let (x0, a0, f0) = w[0];
            let (x1, a1, f1) = w[1];
            let s0 = x0.max(0.0) as usize;
            let s1 = (x1.max(0.0) as usize).min(total);
            for (s, o) in out.iter_mut().enumerate().take(s1).skip(s0) {
                let k = (s as f64 - x0) / (x1 - x0);
                let amp = a0 + (a1 - a0) * k;
                let f = f0 + (f1 - f0) * k;
                *o += amp * (std::f64::consts::TAU * phase).sin();
                phase = (phase + f / a.sr as f64).fract();
            }
        }
    }

    out
}

fn add_noise(a: &Audio, n: &super::Noise, out: &mut [f64]) {
    let size = 2 * a.hop;
    let fft = FftPlanner::<f64>::new().plan_fft_inverse(size);
    let win: Vec<f64> = (0..size).map(|i| (std::f64::consts::PI * (i as f64 + 0.5) / size as f64).sin()).collect();
    let bin_hz = a.sr as f64 / size as f64;
    let bands: Vec<(usize, usize)> = n
        .edges
        .windows(2)
        .map(|e| {
            let lo = (a.freq(e[0]) / bin_hz).ceil().max(1.0) as usize;
            let hi = ((a.freq(e[1]) / bin_hz).ceil() as usize).min(size / 2);
            (lo, hi.max(lo))
        })
        .collect();
    let frames = n.bands.iter().map(Vec::len).max().unwrap_or(0);
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(37 * 73));
    let mut buf = vec![Complex::new(0.0, 0.0); size];
    for j in 0..frames {
        buf.iter_mut().for_each(|c| *c = Complex::new(0.0, 0.0));
        let mut any = false;
        for (b, &(lo, hi)) in bands.iter().enumerate() {
            let Some(&l) = n.bands.get(b).and_then(|v| v.get(j)) else { continue };
            let nb = hi - lo;
            if nb == 0 {
                continue;
            }
            let sigma = a.amp(l);
            let s = sigma * size as f64 / (2.0 * nb as f64).sqrt();
            for k in lo..hi {
                let (g1, g2) = rng.gauss();
                let c = Complex::new(g1, g2) * (s / std::f64::consts::SQRT_2);
                buf[k] = c;
                buf[size - k] = c.conj();
            }
            any = true;
        }
        if !any {
            continue;
        }
        fft.process(&mut buf);
        let begin = (j * a.hop) as isize - a.hop as isize;
        for (i, c) in buf.iter().enumerate() {
            let s = begin + i as isize;
            if s >= 0 && (s as usize) < out.len() {
                out[s as usize] += c.re / size as f64 * win[i];
            }
        }
    }
}
