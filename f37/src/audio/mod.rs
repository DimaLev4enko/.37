//! Аудіо-кодек v0: синуси + шум (SMS).
//!
//! Корінь дерева:
//! `audio(sr, hop, λa, β, λf, [компоненти])`
//! - кадр n починається на семплі n·hop;
//! - `osc(s, L, P)`: партіал з кадру s, L і P - списки (зазвичай `cumsum` дельт);
//!   амплітуда A = e^(-L/λa), частота f = β·e^(P/λf). До першого і після останнього
//!   кадру амплітуда лінійно спадає до нуля за один кадр;
//! - `noise(E, B)`: E - межі смуг у тих самих одиницях P, B - список рівнів L кожної смуги
//!   (по кадру з нуля); рівень - RMS шуму в смузі;
//! - `pan([d₁, d₂...], [компоненти])`: ті самі компоненти в кількох каналах, у каналі c рівень L + d_c;
//!   d_c ≥ 73 - канал мовчить. Без pan звук моно. Порядок каналів: 2 - Л П; 6 - Л П центр бас тил-Л тил-П;
//!   8 - ще бік-Л бік-П.
//!
//! y(t) = Σ Aₖ(t)·sin(φₖ(t)) + шум(t), фаза - фазовим акумулятором.

pub mod analysis;
pub mod synth;
pub mod text;
pub mod track;

use crate::eval::{EvalError, Value};
use crate::expr::{Node, Op};
use crate::tokens::Writer;
use std::collections::BTreeMap;

/// Параметри, вже обчислені з формули (згортка констант).
#[derive(Clone, Debug)]
pub struct Audio {
    pub sr: u32,
    pub hop: usize,
    pub lam_a: f64,
    pub beta: f64,
    pub lam_f: f64,
    pub partials: Vec<Partial>,
    pub noise: Vec<Noise>,
    pub channels: usize,
}

/// Зсув рівня, з якого канал мовчить.
pub const MUTE: f64 = 73.0;
pub const MAX_CHANNELS: usize = 37;

#[derive(Clone, Debug)]
pub struct Partial {
    pub start: usize,
    /// Квантовані рівні по кадрах.
    pub l: Vec<f64>,
    pub p: Vec<f64>,
    /// Зсув рівня в кожному каналі; порожній - моно.
    pub pan: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct Noise {
    pub edges: Vec<f64>,
    pub bands: Vec<Vec<f64>>,
    pub pan: Vec<f64>,
}

impl Audio {
    pub fn amp(&self, l: f64) -> f64 {
        (-l / self.lam_a).exp()
    }
    pub fn freq(&self, p: f64) -> f64 {
        self.beta * (p / self.lam_f).exp()
    }

    /// Кількість кадрів (з хвостом на згасання).
    pub fn frames(&self) -> usize {
        let p = self.partials.iter().map(|x| x.start + x.l.len() + 1).max().unwrap_or(0);
        let n = self.noise.iter().flat_map(|n| &n.bands).map(|b| b.len() + 1).max().unwrap_or(0);
        p.max(n)
    }

    pub fn from_value(v: &Value) -> Result<Audio, EvalError> {
        let bad = || EvalError("корінь не audio(...)".into());
        let Value::Tagged(Op::Audio, a) = v else { return Err(bad()) };
        let sr = a[0].num()?;
        let hop = a[1].num()?;
        if !(sr >= 1.0 && sr <= 1e6 && hop >= 1.0 && hop <= 1e6) {
            return Err(EvalError(format!("дивні sr={sr} hop={hop}")));
        }
        let mut out = Audio {
            sr: sr.round() as u32,
            hop: hop.round() as usize,
            lam_a: a[2].num()?,
            beta: a[3].num()?,
            lam_f: a[4].num()?,
            partials: Vec::new(),
            noise: Vec::new(),
            channels: 0,
        };
        out.add(a[5].list()?, &[])?;
        out.channels = out.channels.max(1);
        Ok(out)
    }

    fn add(&mut self, comps: &[Value], pan: &[f64]) -> Result<(), EvalError> {
        for c in comps {
            if !matches!(c, Value::Tagged(Op::Pan, _)) && *self.channels_or(pan.len().max(1)) != pan.len().max(1) {
                return Err(EvalError("у компонентів різна кількість каналів".into()));
            }
            match c {
                Value::Tagged(Op::Osc, x) => {
                    let s = x[0].num()?;
                    if !(0.0..1e9).contains(&s) {
                        return Err(EvalError("поганий старт партіала".into()));
                    }
                    let (l, p) = (x[1].nums()?, x[2].nums()?);
                    self.partials.push(Partial { start: s.round() as usize, l, p, pan: pan.to_vec() });
                }
                Value::Tagged(Op::Noise, x) => {
                    let bands = x[1].list()?.iter().map(Value::nums).collect::<Result<_, _>>()?;
                    self.noise.push(Noise { edges: x[0].nums()?, bands, pan: pan.to_vec() });
                }
                Value::Tagged(Op::Pan, x) if pan.is_empty() => {
                    let d = x[0].nums()?;
                    if d.is_empty() || d.len() > MAX_CHANNELS {
                        return Err(EvalError(format!("дивна кількість каналів: {}", d.len())));
                    }
                    self.add(x[1].list()?, &d)?;
                }
                _ => return Err(EvalError("невідомий компонент аудіо".into())),
            }
        }
        Ok(())
    }

    fn channels_or(&mut self, n: usize) -> &usize {
        if self.channels == 0 {
            self.channels = n;
        }
        &self.channels
    }

    /// Параметри -> токени `audio(...)`, без посилань на пул: повтори ховає словник `pack`.
    pub fn write(&self, o: &mut Writer, consts: &AudioConsts) {
        // Усі списки - cumsum(дельт): дельти маленькі й часто повторюються.
        fn list(o: &mut Writer, v: &[f64]) {
            o.op(Op::Cumsum);
            o.open();
            let mut prev = 0;
            for x in v {
                let x = x.round() as i64;
                o.int(x - prev);
                prev = x;
            }
            o.close();
        }
        // Компоненти з однаковим розкладом по каналах - під одним pan.
        type Group<'a> = (Vec<&'a Partial>, Vec<&'a Noise>);
        let mut groups: BTreeMap<Vec<i64>, Group> = BTreeMap::new();
        let key = |p: &[f64]| p.iter().map(|d| d.round() as i64).collect::<Vec<_>>();
        self.partials.iter().for_each(|p| groups.entry(key(&p.pan)).or_default().0.push(p));
        self.noise.iter().for_each(|n| groups.entry(key(&n.pan)).or_default().1.push(n));

        o.op(Op::Audio);
        o.int(self.sr as i64);
        o.int(self.hop as i64);
        [&consts.lam_a, &consts.beta, &consts.lam_f].into_iter().for_each(|n| o.node(n));
        o.open();
        for (pan, (partials, noise)) in groups {
            if !pan.is_empty() {
                o.op(Op::Pan);
                o.open();
                pan.iter().for_each(|&d| o.int(d));
                o.close();
                o.open();
            }
            for p in partials {
                o.op(Op::Osc);
                o.int(p.start as i64);
                list(o, &p.l);
                list(o, &p.p);
            }
            for n in noise {
                o.op(Op::Noise);
                o.open();
                n.edges.iter().for_each(|e| o.int(e.round() as i64));
                o.close();
                o.open();
                n.bands.iter().for_each(|b| list(o, b));
                o.close();
            }
            if !pan.is_empty() {
                o.close();
            }
        }
        o.close();
    }
}

/// Константи сітки квантування - готові вирази з 37/73.
pub struct AudioConsts {
    pub lam_a: Node,
    pub beta: Node,
    pub lam_f: Node,
}

impl Default for AudioConsts {
    fn default() -> Self {
        AudioConsts {
            // λa = √73 ≈ 8.54: крок гучності ≈ 1.02 дБ.
            lam_a: Node::un(Op::Sqrt, Node::N73),
            // β = 37 Гц - нижня частота сітки.
            beta: Node::N37,
            // λf = 73 + 73: крок частоти ≈ 11.9 цента.
            lam_f: Node::bin(Op::Add, Node::N73, Node::N73),
        }
    }
}
