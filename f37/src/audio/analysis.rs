//! Аналіз звуку: STFT -> піки -> партіали + огибаюча шуму по смугах.

use super::{Audio, AudioConsts, Noise, Partial};
use crate::eval::eval_const;
use rustfft::{FftPlanner, num_complex::Complex};

pub struct Opts {
    /// Скільки найгучніших піків брати в кадрі.
    pub max_peaks: usize,
    /// Коротші партіали (у кадрах) викидаються.
    pub min_len: usize,
    /// Писати шумову частину.
    pub noise: bool,
}

impl Default for Opts {
    fn default() -> Self {
        Opts { max_peaks: 60, min_len: 4, noise: true }
    }
}

/// Межі шумових смуг, Гц.
const NOISE_EDGES_HZ: [f64; 11] = [37.0, 300.0, 600.0, 1200.0, 2400.0, 4000.0, 6000.0, 9000.0, 13000.0, 16000.0, 20000.0];
/// Тихіше за це (дБFS) - не пишемо.
const FLOOR_DB: f64 = -80.0;
/// «Тиша» для шумової смуги: значно нижче порогу, щоб не було рівного шипіння.
const NOISE_SILENT_DB: f64 = -110.0;

struct Peak {
    f: f64,
    a: f64,
    bin: usize,
}

struct Track {
    start: usize,
    f: Vec<f64>,
    a: Vec<f64>,
}

/// Квантувач з гістерезисом: дрібне тремтіння не створює нових дельт.
fn hyst(prev: Option<i64>, x: f64) -> i64 {
    match prev {
        Some(p) if (x - p as f64).abs() < 0.8 => p,
        _ => x.round() as i64,
    }
}

pub fn analyze(x: &[f32], sr: u32, opts: &Opts, consts: &AudioConsts) -> Audio {
    let lam_a = eval_const(&consts.lam_a);
    let beta = eval_const(&consts.beta);
    let lam_f = eval_const(&consts.lam_f);

    let win = ((sr as f64 * 0.046) as usize).next_power_of_two();
    let hop = win / 4;
    let nfft = win * 2;
    let w: Vec<f64> = (0..win).map(|i| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / win as f64).cos()).collect();
    let wsum: f64 = w.iter().sum();
    let w2sum: f64 = w.iter().map(|v| v * v).sum();
    let fft = FftPlanner::<f64>::new().plan_fft_forward(nfft);
    let frames = x.len().div_ceil(hop) + 1;
    let bin_hz = sr as f64 / nfft as f64;
    let nyq = sr as f64 / 2.0;
    let floor = 10f64.powf(FLOOR_DB / 20.0);
    let silent = (-lam_a * (NOISE_SILENT_DB / 20.0 * std::f64::consts::LN_10)).round() as i64;

    let edges_p: Vec<i64> = NOISE_EDGES_HZ
        .iter()
        .filter(|&&f| f < nyq)
        .map(|&f| (lam_f * (f / beta).ln()).round() as i64)
        .collect();
    let band_bins: Vec<(usize, usize)> = edges_p
        .windows(2)
        .map(|e| {
            let f = |p: i64| beta * (p as f64 / lam_f).exp();
            (((f(e[0]) / bin_hz).ceil() as usize).max(1), ((f(e[1]) / bin_hz).ceil() as usize).min(nfft / 2))
        })
        .collect();

    let mut tracks: Vec<Track> = Vec::new();
    let mut done: Vec<Track> = Vec::new();
    let mut noise_bands: Vec<Vec<i64>> = vec![Vec::with_capacity(frames); band_bins.len()];
    let mut buf = vec![Complex::new(0.0, 0.0); nfft];
    let mut mag = vec![0f64; nfft / 2 + 1];
    let mut db = vec![0f64; nfft / 2 + 1];

    for j in 0..frames {
        let c = (j * hop) as isize - (win / 2) as isize;
        for (i, b) in buf.iter_mut().enumerate() {
            let s = c + i as isize;
            let v = if i < win && s >= 0 && (s as usize) < x.len() { x[s as usize] as f64 * w[i] } else { 0.0 };
            *b = Complex::new(v, 0.0);
        }
        fft.process(&mut buf);
        for k in 0..=nfft / 2 {
            mag[k] = buf[k].norm();
            db[k] = 20.0 * mag[k].max(1e-12).log10();
        }

        // Піки з параболічним уточненням.
        let mut peaks: Vec<Peak> = Vec::new();
        for k in 2..nfft / 2 - 1 {
            if !(mag[k] > mag[k - 1] && mag[k] >= mag[k + 1]) {
                continue;
            }
            let (al, be, ga) = (db[k - 1], db[k], db[k + 1]);
            let den = al - 2.0 * be + ga;
            let p = if den.abs() > 1e-12 { 0.5 * (al - ga) / den } else { 0.0 };
            let f = (k as f64 + p) * bin_hz;
            let a = 2.0 * 10f64.powf((be - 0.25 * (al - ga) * p) / 20.0) / wsum;
            if a > floor && f > beta && f < nyq * 0.95 {
                peaks.push(Peak { f, a, bin: k });
            }
        }
        peaks.sort_by(|p, q| q.a.total_cmp(&p.a));
        let loudest = peaks.first().map_or(0.0, |p| p.a);
        peaks.retain(|p| p.a > loudest * 1e-3);
        peaks.truncate(opts.max_peaks);

        // Трекінг: найгучніший пік забирає найближчий відкритий партіал.
        let mut taken = vec![false; tracks.len()];
        let mut new_tracks = Vec::new();
        for pk in &peaks {
            let mut best: Option<(usize, f64)> = None;
            for (ti, t) in tracks.iter().enumerate() {
                if taken[ti] {
                    continue;
                }
                let d = (pk.f / t.f.last().unwrap()).ln().abs();
                if d < 0.04 && best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((ti, d));
                }
            }
            match best {
                Some((ti, _)) => {
                    taken[ti] = true;
                    tracks[ti].f.push(pk.f);
                    tracks[ti].a.push(pk.a);
                }
                None => new_tracks.push(Track { start: j, f: vec![pk.f], a: vec![pk.a] }),
            }
        }
        // Непродовжені партіали закриваються і йдуть у готові.
        for (t, keep) in std::mem::take(&mut tracks).into_iter().zip(taken) {
            if keep {
                tracks.push(t);
            } else if t.f.len() >= opts.min_len {
                done.push(t);
            }
        }
        tracks.extend(new_tracks);

        // Шум: потужність бінів подалі від піків, по смугах.
        if opts.noise {
            let mut excluded = vec![false; nfft / 2 + 1];
            for pk in &peaks {
                for k in pk.bin.saturating_sub(6)..=(pk.bin + 6).min(nfft / 2) {
                    excluded[k] = true;
                }
            }
            for (b, &(lo, hi)) in band_bins.iter().enumerate() {
                let (mut pw, mut used) = (0.0, 0usize);
                for k in lo..hi {
                    if !excluded[k] {
                        pw += mag[k] * mag[k];
                        used += 1;
                    }
                }
                let total = hi.saturating_sub(lo);
                let scale = if used == 0 { 0.0 } else { (total as f64 / used as f64).min(3.0) };
                let sigma = (2.0 * pw * scale / (nfft as f64 * w2sum)).sqrt();
                let l = if sigma > floor { -lam_a * sigma.ln() } else { silent as f64 };
                let prev = noise_bands[b].last().copied();
                noise_bands[b].push(hyst(prev, l));
            }
        }
    }

    done.extend(tracks);
    done.sort_by_key(|t| t.start);
    let partials = done
        .into_iter()
        .filter(|t| t.f.len() >= opts.min_len)
        .map(|t| {
            let (mut pl, mut pp) = (None, None);
            let l = t.a.iter().map(|&a| {
                pl = Some(hyst(pl, -lam_a * a.ln()));
                pl.unwrap() as f64
            });
            let l: Vec<f64> = l.collect();
            let p = t.f.iter().map(|&f| {
                pp = Some(hyst(pp, lam_f * (f / beta).ln()));
                pp.unwrap() as f64
            });
            Partial { start: t.start, l, p: p.collect() }
        })
        .collect();

    let noise = opts.noise.then(|| {
        // Обрізаємо тихий хвіст кожної смуги.
        let bands = noise_bands
            .into_iter()
            .map(|mut b| {
                while b.last().is_some_and(|&l| l >= silent) {
                    b.pop();
                }
                b.into_iter().map(|v| v as f64).collect()
            })
            .collect();
        Noise { edges: edges_p.iter().map(|&e| e as f64).collect(), bands }
    });

    Audio { sr, hop, lam_a, beta, lam_f, partials, noise }
}
