//! Аудіо-кодек v0: синуси + шум (SMS).
//!
//! Корінь дерева:
//! `audio(sr, hop, λa, β, λf, [компоненти])`
//! - кадр n починається на семплі n·hop;
//! - `osc(s, L, P)`: партіал з кадру s, L і P - списки (зазвичай `cumsum` дельт);
//!   амплітуда A = e^(-L/λa), частота f = β·e^(P/λf). До першого і після останнього
//!   кадру амплітуда лінійно спадає до нуля за один кадр;
//! - `noise(E, B)`: E - межі смуг у тих самих одиницях P, B - список рівнів L кожної смуги
//!   (по кадру з нуля); рівень - RMS шуму в смузі.
//!
//! y(t) = Σ Aₖ(t)·sin(φₖ(t)) + шум(t), фаза - фазовим акумулятором.

pub mod analysis;
pub mod synth;
pub mod text;

use crate::consts::ConstCompiler;
use crate::eval::{EvalError, Value};
use crate::expr::{Node, Op, Program};
use std::collections::HashMap;

/// Параметри, вже обчислені з формули (згортка констант).
#[derive(Clone, Debug)]
pub struct Audio {
    pub sr: u32,
    pub hop: usize,
    pub lam_a: f64,
    pub beta: f64,
    pub lam_f: f64,
    pub partials: Vec<Partial>,
    pub noise: Option<Noise>,
}

#[derive(Clone, Debug)]
pub struct Partial {
    pub start: usize,
    /// Квантовані рівні по кадрах.
    pub l: Vec<f64>,
    pub p: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct Noise {
    pub edges: Vec<f64>,
    pub bands: Vec<Vec<f64>>,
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
        let n = self.noise.as_ref().map(|n| n.bands.iter().map(Vec::len).max().unwrap_or(0) + 1).unwrap_or(0);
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
            noise: None,
        };
        for c in a[5].list()? {
            match c {
                Value::Tagged(Op::Osc, x) => {
                    let s = x[0].num()?;
                    if !(0.0..1e9).contains(&s) {
                        return Err(EvalError("поганий старт партіала".into()));
                    }
                    out.partials.push(Partial { start: s.round() as usize, l: x[1].nums()?, p: x[2].nums()? });
                }
                Value::Tagged(Op::Noise, x) => {
                    let bands = x[1].list()?.iter().map(Value::nums).collect::<Result<_, _>>()?;
                    out.noise = Some(Noise { edges: x[0].nums()?, bands });
                }
                _ => return Err(EvalError("невідомий компонент аудіо".into())),
            }
        }
        Ok(out)
    }

    /// Параметри -> формула. Цілі значення (рівні, дельти) йдуть через пул спільних виразів.
    pub fn to_program(&self, cc: &mut ConstCompiler, consts: &AudioConsts) -> Program {
        // Усі списки пишемо як cumsum(дельт): дельти маленькі й часто повторюються.
        let deltas = |v: &[f64]| -> Vec<i64> {
            let mut prev = 0i64;
            v.iter()
                .map(|&x| {
                    let x = x.round() as i64;
                    let d = x - prev;
                    prev = x;
                    d
                })
                .collect()
        };
        let mut lists: Vec<Vec<i64>> = Vec::new();
        let mut starts = Vec::new();
        for p in &self.partials {
            starts.push(p.start as i64);
            lists.push(deltas(&p.l));
            lists.push(deltas(&p.p));
        }
        if let Some(n) = &self.noise {
            for b in &n.bands {
                lists.push(deltas(b));
            }
        }

        // Частоти цілих -> хто піде в пул.
        let mut freq: HashMap<i64, usize> = HashMap::new();
        for v in lists.iter().flatten().chain(&starts) {
            *freq.entry(*v).or_default() += 1;
        }
        let mut by_freq: Vec<(i64, usize)> = freq.into_iter().collect();
        by_freq.sort_by_key(|&(v, f)| (std::cmp::Reverse(f), v));
        let mut pool = Vec::new();
        let mut index: HashMap<i64, u32> = HashMap::new();
        for (v, f) in by_freq {
            let e = cc.int(v);
            let i = pool.len() as u32 + 1;
            let saved = f as isize * (e.cost() as isize - crate::refs::cost(i) as isize);
            if saved > e.cost() as isize {
                pool.push(e);
                index.insert(v, i);
            }
        }
        let mut int = |v: i64| match index.get(&v) {
            Some(&i) => Node::Ref(i),
            None => cc.int(v),
        };
        let mut li = lists.into_iter();
        let mut comps = Vec::new();
        for &s in &starts {
            let l = li.next().unwrap();
            let p = li.next().unwrap();
            comps.push(Node::op(
                Op::Osc,
                vec![
                    int(s),
                    Node::un(Op::Cumsum, Node::List(l.into_iter().map(&mut int).collect())),
                    Node::un(Op::Cumsum, Node::List(p.into_iter().map(&mut int).collect())),
                ],
            ));
        }
        if let Some(n) = &self.noise {
            let edges = Node::List(n.edges.iter().map(|&e| int(e.round() as i64)).collect());
            let bands = Node::List(
                li.map(|b| Node::un(Op::Cumsum, Node::List(b.into_iter().map(&mut int).collect()))).collect(),
            );
            comps.push(Node::op(Op::Noise, vec![edges, bands]));
        }
        let root = Node::op(
            Op::Audio,
            vec![
                cc.int(self.sr as i64),
                cc.int(self.hop as i64),
                consts.lam_a.clone(),
                consts.beta.clone(),
                consts.lam_f.clone(),
                Node::List(comps),
            ],
        );
        Program { pool, root }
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
