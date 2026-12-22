//! Обчислення дерева. Усе, що не залежить від `t`, рахується один раз у f64
//! (згортка констант); для функцій від `t` лишається маленьке згорнуте дерево.

use crate::expr::{Node, Op, Program};
use std::fmt;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum Value {
    Num(f64),
    List(Rc<Vec<Value>>),
    /// Конструктори кодека (audio/osc/noise/wave) з обчисленими аргументами.
    Tagged(Op, Rc<Vec<Value>>),
}

#[derive(Debug)]
pub struct EvalError(pub String);

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EvalError {}

fn err<T>(s: impl Into<String>) -> Result<T, EvalError> {
    Err(EvalError(s.into()))
}

impl Value {
    pub fn num(&self) -> Result<f64, EvalError> {
        match self {
            Value::Num(x) => Ok(*x),
            _ => err("очікувалось число, а тут список"),
        }
    }

    pub fn list(&self) -> Result<&[Value], EvalError> {
        match self {
            Value::List(v) => Ok(v),
            _ => err("очікувався список"),
        }
    }

    pub fn nums(&self) -> Result<Vec<f64>, EvalError> {
        self.list()?.iter().map(Value::num).collect()
    }
}

pub fn apply(op: Op, a: &[f64]) -> f64 {
    match op {
        Op::Add => a[0] + a[1],
        Op::Sub => a[0] - a[1],
        Op::Mul => a[0] * a[1],
        Op::Div => a[0] / a[1],
        Op::Pow => a[0].powf(a[1]),
        Op::Sqrt => a[0].sqrt(),
        Op::Fact => {
            let n = a[0];
            if n.fract() == 0.0 && (0.0..=170.0).contains(&n) {
                (1..=n as u32).map(f64::from).product()
            } else {
                f64::NAN
            }
        }
        Op::Neg => -a[0],
        Op::Sin => a[0].sin(),
        Op::Cos => a[0].cos(),
        Op::Acos => a[0].acos(),
        Op::Atan => a[0].atan(),
        Op::Exp => a[0].exp(),
        Op::Ln => a[0].ln(),
        Op::Floor => a[0].floor(),
        Op::Mod => a[0].rem_euclid(a[1]),
        _ => f64::NAN,
    }
}

/// Операція над уже обчисленими аргументами.
pub(crate) fn apply_values(op: Op, vals: Vec<Value>) -> Result<Value, EvalError> {
    Ok(match op {
        Op::Sum => Value::Num(vals[0].nums()?.iter().sum()),
        Op::Cumsum => {
            let mut acc = 0.0;
            let out = vals[0].list()?.iter().map(|v| {
                acc += v.num()?;
                Ok(Value::Num(acc))
            });
            Value::List(Rc::new(out.collect::<Result<_, EvalError>>()?))
        }
        Op::Audio | Op::Osc | Op::Noise | Op::Wave | Op::Image | Op::Video | Op::Track | Op::Pan => Value::Tagged(op, Rc::new(vals)),
        _ => {
            let mut xs = [0.0; 2];
            for (x, v) in xs.iter_mut().zip(&vals) {
                *x = v.num()?;
            }
            Value::Num(apply(op, &xs[..vals.len()]))
        }
    })
}

struct Ctx<'a> {
    pool: &'a [Value],
}

impl Ctx<'_> {
    fn eval(&self, n: &Node) -> Result<Value, EvalError> {
        Ok(match n {
            Node::N37 => Value::Num(37.0),
            Node::N73 => Value::Num(73.0),
            Node::T => return err("t у константному виразі"),
            Node::Ref(i) => self.pool.get(*i as usize - 1).cloned().ok_or(EvalError("погане посилання".into()))?,
            Node::List(items) => Value::List(Rc::new(items.iter().map(|x| self.eval(x)).collect::<Result<_, _>>()?)),
            Node::Op(op, args) => {
                let vals: Vec<Value> = args.iter().map(|x| self.eval(x)).collect::<Result<_, _>>()?;
                apply_values(*op, vals)?
            }
        })
    }
}

/// Пул обчислюється по черзі (елемент бачить лише попередні), потім корінь.
pub fn eval_program(p: &Program) -> Result<Value, EvalError> {
    let mut pool = Vec::with_capacity(p.pool.len());
    for item in &p.pool {
        let v = Ctx { pool: &pool }.eval(item)?;
        pool.push(v);
    }
    Ctx { pool: &pool }.eval(&p.root)
}

/// Для тестів і простих констант без пулу.
pub fn eval_const(n: &Node) -> f64 {
    Ctx { pool: &[] }.eval(n).and_then(|v| v.num()).unwrap_or(f64::NAN)
}

/// Згорнуте дерево функції від t.
#[derive(Clone, Debug)]
pub enum Folded {
    C(f64),
    T,
    Op(Op, Vec<Folded>),
}

/// Згортає вираз від `t`: усе без `t` стає числом. `pool` - вихідні вузли пулу.
pub fn fold(n: &Node, pool: &[Node]) -> Result<Folded, EvalError> {
    let resolve = |n: &Node| -> Result<Node, EvalError> {
        let mut n = n.clone();
        inline(&mut n, pool)?;
        Ok(n)
    };
    let n = resolve(n)?;
    fold_inlined(&n)
}

fn inline(n: &mut Node, pool: &[Node]) -> Result<(), EvalError> {
    match n {
        Node::Ref(i) => {
            let mut x = pool.get(*i as usize - 1).cloned().ok_or(EvalError("погане посилання".into()))?;
            inline(&mut x, pool)?;
            *n = x;
        }
        Node::Op(_, a) | Node::List(a) => a.iter_mut().try_for_each(|x| inline(x, pool))?,
        _ => {}
    }
    Ok(())
}

fn fold_inlined(n: &Node) -> Result<Folded, EvalError> {
    if !n.uses_t() {
        let v = Ctx { pool: &[] }.eval(n)?.num()?;
        return Ok(Folded::C(v));
    }
    match n {
        Node::T => Ok(Folded::T),
        Node::Op(op, args) if op.arity() <= 2 && !matches!(op, Op::Sum | Op::Cumsum) => {
            Ok(Folded::Op(*op, args.iter().map(fold_inlined).collect::<Result<_, _>>()?))
        }
        Node::Op(Op::Sum, args) => match &args[0] {
            Node::List(items) => {
                let mut it = items.iter().map(fold_inlined);
                let first = it.next().unwrap_or(Ok(Folded::C(0.0)))?;
                it.try_fold(first, |acc, x| Ok(Folded::Op(Op::Add, vec![acc, x?])))
            }
            _ => err("Σ від t вміє лише прямий список"),
        },
        _ => err("ця операція не вміє залежати від t"),
    }
}

impl Folded {
    pub fn at(&self, t: f64) -> f64 {
        match self {
            Folded::C(c) => *c,
            Folded::T => t,
            Folded::Op(op, args) => {
                let mut xs = [0.0; 2];
                for (k, a) in args.iter().enumerate() {
                    xs[k] = a.at(t);
                }
                apply(*op, &xs[..args.len()])
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pi_is_exact() {
        // π = arccos(-37/37)
        let pi = Node::un(Op::Acos, Node::un(Op::Neg, Node::bin(Op::Div, Node::N37, Node::N37)));
        assert_eq!(eval_const(&pi), std::f64::consts::PI);
    }

    #[test]
    fn fold_keeps_only_t() {
        let e = Node::un(Op::Sin, Node::bin(Op::Mul, Node::T, Node::bin(Op::Add, Node::N37, Node::N73)));
        let f = fold(&e, &[]).unwrap();
        match &f {
            Folded::Op(Op::Sin, a) => match &a[0] {
                Folded::Op(Op::Mul, b) => assert!(matches!(b[1], Folded::C(110.0))),
                _ => panic!(),
            },
            _ => panic!(),
        }
        assert!((f.at(0.5) - (55.0f64).sin()).abs() < 1e-12);
    }
}
