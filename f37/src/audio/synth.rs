//! Синтез: синуси через фазовий акумулятор + смугастий шум (FFT, overlap-add).
//!
//! Будь-який шматок рахується окремо і виходить тим самим, що й у цілому звуці:
//! фаза на початку кадру - сума частот від старту партіала, шум кадру залежить лише від його номера.

use super::{Audio, MUTE, Noise};
use rayon::prelude::*;
use rustfft::{Fft, FftPlanner, num_complex::Complex};
use std::f64::consts::TAU;
use std::sync::Arc;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn gauss(&mut self) -> (f64, f64) {
        let r = (-2.0 * (1.0 - self.next()).ln()).sqrt();
        let (s, c) = (TAU * self.next()).sin_cos();
        (r * c, r * s)
    }
}

struct NoisePlan {
    fft: Arc<dyn Fft<f64>>,
    win: Vec<f64>,
    /// Біни кожної смуги.
    bins: Vec<(usize, usize)>,
}

pub struct Synth {
    pub audio: Audio,
    noise: Vec<NoisePlan>,
    /// Семплів у кожному каналі.
    pub len: usize,
}

/// Кадрів, які рахуються за раз при повному синтезі.
const STEP: usize = 64;

/// Увесь звук, канали вперемішку.
pub fn render(a: &Audio) -> Vec<f32> {
    let s = Synth::new(a.clone());
    let step = STEP * a.hop;
    let blocks: Vec<Vec<f32>> = (0..s.len.div_ceil(step)).into_par_iter().map(|i| s.block(i * step, step)).collect();
    blocks.concat()
}

impl Synth {
    pub fn new(audio: Audio) -> Synth {
        let size = 2 * audio.hop;
        let bin_hz = audio.sr as f64 / size as f64;
        let mut planner = FftPlanner::new();
        let plan = |n: &Noise| NoisePlan {
            fft: planner.plan_fft_inverse(size),
            win: (0..size).map(|i| (std::f64::consts::PI * (i as f64 + 0.5) / size as f64).sin()).collect(),
            bins: n
                .edges
                .windows(2)
                .map(|e| {
                    let lo = (audio.freq(e[0]) / bin_hz).ceil().max(1.0) as usize;
                    let hi = ((audio.freq(e[1]) / bin_hz).ceil() as usize).min(size / 2);
                    (lo, hi.max(lo))
                })
                .collect(),
        };
        let noise = audio.noise.iter().map(plan).collect();
        Synth { len: audio.frames() * audio.hop, noise, audio }
    }

    fn gains(&self, pan: &[f64]) -> Vec<f64> {
        let g = |&d: &f64| if d >= MUTE { 0.0 } else { self.audio.amp(d) };
        if pan.is_empty() { vec![1.0] } else { pan.iter().map(g).collect() }
    }

    /// `n` семплів від `from` (менше, якщо звук скінчився), канали вперемішку.
    pub fn block(&self, from: usize, n: usize) -> Vec<f32> {
        let (a, nch) = (&self.audio, self.audio.channels);
        let to = (from + n).min(self.len);
        if from >= to {
            return Vec::new();
        }
        let mut out = vec![0f64; (to - from) * nch];
        let mut one = vec![0f64; to - from];
        let mut put = |pan: &[f64], x: &mut [f64], lo: usize, hi: usize| {
            for (c, g) in self.gains(pan).into_iter().enumerate().filter(|g| g.1 > 0.0) {
                for i in lo..hi {
                    out[i * nch + c] += x[i] * g;
                }
            }
            x[lo..hi].fill(0.0);
        };
        for p in &a.partials {
            // Точка k - кадр start-1+k; крайні точки мовчать.
            let points = p.l.len() + 2;
            let end = (p.start + p.l.len()) * a.hop;
            if p.l.is_empty() || p.l.len() != p.p.len() || end <= from || p.start.saturating_sub(1) * a.hop >= to {
                continue;
            }
            self.partial(p, points, from, to, &mut one);
            let begin = p.start.saturating_sub(1) * a.hop;
            put(&p.pan, &mut one, begin.max(from) - from, end.min(to) - from);
        }
        for (i, n) in a.noise.iter().enumerate() {
            self.noise(i, n, from, to, &mut one);
            put(&n.pan, &mut one, 0, to - from);
        }
        out.into_iter().map(|x| x as f32).collect()
    }

    fn partial(&self, p: &super::Partial, points: usize, from: usize, to: usize, out: &mut [f64]) {
        let a = &self.audio;
        let (sr, hop) = (a.sr as f64, a.hop as f64);
        let point = |k: usize| {
            let f = a.freq(p.p[k.clamp(1, points - 2) - 1]);
            let silent = k == 0 || k == points - 1 || f >= sr / 2.0;
            (if silent { 0.0 } else { a.amp(p.l[k - 1]) }, f)
        };
        let mut phase = 0.0f64; // у обертах
        let mut p1 = point(0);
        for k in 0..points - 1 {
            let (a0, f0) = p1;
            p1 = point(k + 1);
            let (a1, f1) = p1;
            if p.start + k == 0 {
                continue; // наростання до нульового кадру - ще до початку звуку
            }
            let s0 = (p.start + k - 1) * a.hop;
            if s0 >= to {
                break;
            }
            for s in s0.max(from)..(s0 + a.hop).min(to) {
                let i = (s - s0) as f64;
                let t = i / hop;
                // Сума частот усіх попередніх семплів кадру.
                let turn = phase + (f0 * i + (f1 - f0) * i * (i - 1.0) / (2.0 * hop)) / sr;
                out[s - from] = (a0 + (a1 - a0) * t) * (TAU * turn).sin();
            }
            phase = (phase + (f0 * hop + (f1 - f0) * (hop - 1.0) / 2.0) / sr).fract();
        }
    }

    fn noise(&self, index: usize, n: &Noise, from: usize, to: usize, out: &mut [f64]) {
        let (a, plan) = (&self.audio, &self.noise[index]);
        let size = 2 * a.hop;
        let frames = n.bands.iter().map(Vec::len).max().unwrap_or(0);
        let mut buf = vec![Complex::new(0.0, 0.0); size];
        for j in (from / a.hop)..(to / a.hop + 2).min(frames) {
            buf.fill(Complex::new(0.0, 0.0));
            let mut rng = Rng((37 * 73 + ((index as u64) << 40) + j as u64).wrapping_mul(0xD134_2543_DE82_EF95));
            for (b, &(lo, hi)) in plan.bins.iter().enumerate() {
                let Some(&l) = n.bands.get(b).and_then(|v| v.get(j)) else { continue };
                let s = a.amp(l) * size as f64 / (2.0 * (hi - lo).max(1) as f64).sqrt() / std::f64::consts::SQRT_2;
                for k in lo..hi {
                    let (g1, g2) = rng.gauss();
                    buf[k] = Complex::new(g1, g2) * s;
                    buf[size - k] = buf[k].conj();
                }
            }
            plan.fft.process(&mut buf);
            // Кадр j лягає на [(j-1)·hop, (j+1)·hop).
            for (i, c) in buf.iter().enumerate() {
                let s = j * a.hop + i;
                if s >= from + a.hop && s < to + a.hop {
                    out[s - a.hop - from] += c.re / size as f64 * plan.win[i];
                }
            }
        }
    }

    /// Гучність 0..1 у `n` рівних відрізках: просто з формули, без синтезу.
    pub fn envelope(&self, n: usize) -> Vec<f32> {
        let a = &self.audio;
        let frames = a.frames().max(1);
        let mut pow = vec![0f64; n];
        let at = |j: usize| (j * n / frames).min(n - 1);
        for p in &a.partials {
            p.l.iter().enumerate().for_each(|(i, &l)| pow[at(p.start + i)] += a.amp(l).powi(2) / 2.0);
        }
        for b in a.noise.iter().flat_map(|n| &n.bands) {
            b.iter().enumerate().for_each(|(j, &l)| pow[at(j)] += a.amp(l).powi(2));
        }
        let top = pow.iter().cloned().fold(1e-12, f64::max);
        pow.iter().map(|p| (p / top).sqrt() as f32).collect()
    }
}
