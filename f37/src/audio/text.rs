//! Слово -> звук, у спектрограмі якого видно це слово.
//!
//! Букви растеризуються в маленьку бітову картинку; рядок картинки - частота,
//! стовпчик - час. Кожен суцільний відрізок пікселів у рядку стає одним `osc`
//! зі сталою частотою, тож слово буквально записане в параметрах формули.

use super::{Audio, AudioConsts, Partial};
use crate::eval::eval_const;
use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};

pub const SR: u32 = 44100;
pub const HOP: usize = 512;
/// Кадрів на стовпчик пікселів (≈35 мс).
const FRAMES_PER_COL: usize = 3;
/// Кадрів плавного наростання/згасання (без клацань по всьому спектру).
const RAMP: usize = 3;
/// Тиша на початку й у кінці, кадрів.
const PAD: usize = 12;
/// Нижній рядок і крок між рядками, Гц: рівномірно, як у звичайних спектрограмах.
const F0: f64 = 400.0;
const DF: f64 = 80.0;

/// Бітова картинка слова: `rows[y][x]`, y=0 - верх.
pub fn bitmap(word: &str, font: &FontVec, px: f32) -> Vec<Vec<bool>> {
    let sf = font.as_scaled(PxScale::from(px));
    let width = word.chars().map(|c| sf.h_advance(font.glyph_id(c))).sum::<f32>().ceil() as usize + 2;
    let height = (sf.ascent() - sf.descent()).ceil() as usize + 2;
    let mut cov = vec![vec![0f32; width]; height];
    let mut x = 1.0;
    for c in word.chars() {
        let g = font.glyph_id(c).with_scale_and_position(px, point(x, sf.ascent() + 1.0));
        x += sf.h_advance(font.glyph_id(c));
        if let Some(og) = font.outline_glyph(g) {
            let bb = og.px_bounds();
            og.draw(|gx, gy, v| {
                let (cx, cy) = (bb.min.x as i64 + gx as i64, bb.min.y as i64 + gy as i64);
                if cx >= 0 && cy >= 0 && (cy as usize) < height && (cx as usize) < width {
                    let p = &mut cov[cy as usize][cx as usize];
                    *p = p.max(v);
                }
            });
        }
    }
    let mut rows: Vec<Vec<bool>> = cov.into_iter().map(|r| r.into_iter().map(|v| v > 0.45).collect()).collect();
    while rows.first().is_some_and(|r| !r.contains(&true)) {
        rows.remove(0);
    }
    while rows.last().is_some_and(|r| !r.contains(&true)) {
        rows.pop();
    }
    rows
}

pub fn word_audio(word: &str, font: &FontVec, consts: &AudioConsts) -> Audio {
    let rows = bitmap(word, font, 26.0);
    let lam_a = eval_const(&consts.lam_a);
    let (beta, lam_f) = (eval_const(&consts.beta), eval_const(&consts.lam_f));
    // Сума всіх одночасних синусів не повинна кліпати.
    let amp = 0.8 / rows.len().max(1) as f64;
    let l = (-lam_a * amp.ln()).round() as f64;
    let mut partials = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        let hz = F0 + DF * (rows.len() - 1 - y) as f64;
        let p = (lam_f * (hz / beta).ln()).round();
        let mut x = 0;
        while x < row.len() {
            if !row[x] {
                x += 1;
                continue;
            }
            let x0 = x;
            while x < row.len() && row[x] {
                x += 1;
            }
            let n = (x - x0) * FRAMES_PER_COL;
            // Наростання і згасання по RAMP кадрів, по ~6 дБ на кадр.
            let fade: Vec<f64> = (1..=RAMP).rev().map(|k| l + (k as f64 * 6.0 / 1.02).round()).collect();
            let mut ls = fade.clone();
            ls.extend(std::iter::repeat_n(l, n));
            ls.extend(fade.iter().rev());
            let len = ls.len();
            partials.push(Partial { start: PAD + x0 * FRAMES_PER_COL - RAMP, l: ls, p: vec![p; len], pan: vec![] });
        }
    }
    partials.sort_by_key(|p| p.start);
    Audio {
        sr: SR,
        hop: HOP,
        lam_a,
        beta,
        lam_f,
        partials,
        noise: vec![],
        channels: 1,
    }
}
