//! Аналіз звуку: STFT -> піки -> партіали + огибаюча шуму по смугах.
//!
//! Синуси шукаються в сумарній потужності каналів (нічого не взаємознищується), а куди звук
//! спрямований, каже частка кожного каналу. Шум у кожного каналу свій. Вхід читається потоком.

use super::{Audio, AudioConsts, MUTE, Noise, Partial};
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
    /// Частка потужності кожного каналу.
    share: Vec<f64>,
    bin: usize,
}

struct Track {
    start: usize,
    f: Vec<f64>,
    a: Vec<f64>,
    /// Потужність кожного каналу за весь час.
    pow: Vec<f64>,
}

impl Track {
    fn add(&mut self, p: &Peak) {
        self.f.push(p.f);
        self.a.push(p.a);
        self.pow.iter_mut().zip(&p.share).for_each(|(s, x)| *s += x * p.a * p.a);
    }
}

/// Зсув рівня каналу з часткою потужності `x`: тихіше - грубіше, зовсім тихо - мовчить.
fn pan_step(lam_a: f64, x: f64) -> f64 {
    let d = -lam_a * 0.5 * x.max(1e-12).ln();
    match d {
        ..8.5 => d.round(),
        ..36.5 => (d / 4.0).round() * 4.0,
        _ => MUTE,
    }
}

/// Різниця каналів тихіша за це (по потужності) - запис насправді моно.
const SAME: f64 = 1e-6;

/// Квантувач з гістерезисом: дрібне тремтіння не створює нових дельт.
fn hyst(prev: Option<i64>, x: f64) -> i64 {
    match prev {
        Some(p) if (x - p as f64).abs() < 0.8 => p,
        _ => x.round() as i64,
    }
}

/// Увесь звук у пам'яті, канали вперемішку.
pub fn analyze(x: &[f32], channels: usize, sr: u32, opts: &Opts, consts: &AudioConsts) -> Audio {
    let mut left = x;
    analyze_stream(channels, sr, opts, consts, &mut |out| {
        let n = out.len().min(left.len());
        out[..n].copy_from_slice(&left[..n]);
        left = &left[n..];
        n
    })
}

/// `read` заповнює буфер (канали вперемішку) і каже, скільки поклав; менше, ніж просили, - кінець.
pub fn analyze_stream(
    channels: usize,
    sr: u32,
    opts: &Opts,
    consts: &AudioConsts,
    read: &mut dyn FnMut(&mut [f32]) -> usize,
) -> Audio {
    let nch = channels.max(1);
    let lam_a = eval_const(&consts.lam_a);
    let beta = eval_const(&consts.beta);
    let lam_f = eval_const(&consts.lam_f);

    let win = 1usize << (sr as f64 * 0.046).log2().round().max(5.0) as u32;
    let hop = win / 4;
    let nfft = win * 2;
    let w: Vec<f64> = (0..win).map(|i| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / win as f64).cos()).collect();
    let wsum: f64 = w.iter().sum();
    let w2sum: f64 = w.iter().map(|v| v * v).sum();
    let fft = FftPlanner::<f64>::new().plan_fft_forward(nfft);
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
    let mut noise_bands: Vec<Vec<i64>> = vec![Vec::new(); band_bins.len() * nch];
    let mut buf = vec![Complex::new(0.0, 0.0); nfft];
    let mut mag = vec![0f64; nfft / 2 + 1];
    let mut mags = vec![vec![0f64; nfft / 2 + 1]; nch];
    // Вікно семплів: центр кадру j - семпл j·hop.
    let mut x = vec![0f32; win * nch];
    let mut chunk = vec![0f32; hop * nch];
    let (mut len, mut ended) = (0usize, false);
    let (mut diff, mut energy) = (0f64, 0f64);
    let mut load = |x: &mut Vec<f32>, len: &mut usize, ended: &mut bool| {
        chunk.fill(0.0);
        if !*ended {
            let n = read(&mut chunk) / nch;
            *ended = n < hop;
            *len += n;
            for s in chunk.chunks(nch) {
                energy += (s[0] * s[0]) as f64;
                diff += s.iter().map(|v| ((v - s[0]) * (v - s[0])) as f64).sum::<f64>();
            }
        }
        x.copy_within(hop * nch.., 0);
        let at = x.len() - hop * nch;
        x[at..].copy_from_slice(&chunk);
    };
    load(&mut x, &mut len, &mut ended);
    let mut db = vec![0f64; nfft / 2 + 1];

    for j in 0.. {
        load(&mut x, &mut len, &mut ended);
        if ended && j > len.div_ceil(hop) {
            break;
        }
        for (c, m) in mags.iter_mut().enumerate() {
            buf.fill(Complex::new(0.0, 0.0));
            for i in 0..win {
                buf[i].re = x[i * nch + c] as f64 * w[i];
            }
            fft.process(&mut buf);
            m.iter_mut().zip(&buf).for_each(|(m, b)| *m = b.norm());
        }
        for k in 0..=nfft / 2 {
            mag[k] = if nch == 1 { mags[0][k] } else { mags.iter().map(|m| m[k] * m[k]).sum::<f64>().sqrt() };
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
                let share = mags.iter().map(|m| (m[k] / mag[k]).powi(2)).collect();
                peaks.push(Peak { f, a, share, bin: k });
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
                    tracks[ti].add(pk);
                }
                None => {
                    let mut t = Track { start: j, f: vec![], a: vec![], pow: vec![0.0; nch] };
                    t.add(pk);
                    new_tracks.push(t);
                }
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
            for (b, bands) in noise_bands.iter_mut().enumerate() {
                let (mag, (lo, hi)) = (&mags[b / band_bins.len()], band_bins[b % band_bins.len()]);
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
                bands.push(hyst(bands.last().copied(), l));
            }
        }
    }
    // Однакові канали: лишаємо один, а сумарну амплітуду повертаємо до амплітуди каналу.
    let nout = if diff <= energy * SAME { 1 } else { nch };
    let one = if nout < nch { (nch as f64).sqrt() } else { 1.0 };

    done.extend(tracks);
    done.sort_by_key(|t| t.start);
    let partials = done
        .into_iter()
        .filter(|t| t.f.len() >= opts.min_len)
        .map(|t| {
            let (mut pl, mut pp) = (None, None);
            let l = t.a.iter().map(|&a| {
                pl = Some(hyst(pl, -lam_a * (a / one).ln()));
                pl.unwrap() as f64
            });
            let l: Vec<f64> = l.collect();
            let p = t.f.iter().map(|&f| {
                pp = Some(hyst(pp, lam_f * (f / beta).ln()));
                pp.unwrap() as f64
            });
            let sum: f64 = t.pow.iter().sum();
            let pan = if nout == 1 { vec![] } else { t.pow.iter().map(|x| pan_step(lam_a, x / sum)).collect() };
            Partial { start: t.start, l, p: p.collect(), pan }
        })
        .collect();

    let mut noise = Vec::new();
    for (c, bands) in noise_bands.chunks(band_bins.len().max(1)).take(nout).enumerate().filter(|_| opts.noise) {
        // Обрізаємо тихий хвіст кожної смуги.
        let quiet = |b: &Vec<i64>| b.iter().rposition(|&l| l < silent).map_or(0, |i| i + 1);
        let bands: Vec<Vec<f64>> = bands.iter().map(|b| b[..quiet(b)].iter().map(|&v| v as f64).collect()).collect();
        if nout > 1 && bands.iter().all(Vec::is_empty) {
            continue;
        }
        let pan = if nout == 1 { vec![] } else { (0..nout).map(|k| if k == c { 0.0 } else { MUTE }).collect() };
        noise.push(Noise { edges: edges_p.iter().map(|&e| e as f64).collect(), bands, pan });
    }

    Audio { sr, hop, lam_a, beta, lam_f, partials, noise, channels: nout }
}
