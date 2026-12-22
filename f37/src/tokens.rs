//! Прямий запис і обчислення токенів, без дерева в пам'яті: у відео мільйони хвиль.

use crate::consts::ConstCompiler;
use crate::eval::{EvalError, Value, apply_values};
use crate::expr::{self, Node, Op, T_37, T_73, T_END, T_EXT, T_EXT2, T_LIST, T_PAD, T_REF};
use crate::refs;
use std::collections::HashMap;
use std::rc::Rc;

/// Пише токени; вирази цілих чисел запам'ятовує.
#[derive(Default)]
pub struct Writer {
    pub out: Vec<u8>,
    cc: ConstCompiler,
    ints: HashMap<i64, Vec<u8>>,
}

impl Writer {
    pub fn int(&mut self, v: i64) {
        let cc = &mut self.cc;
        let t = self.ints.entry(v).or_insert_with(|| {
            let mut t = Vec::new();
            expr::emit(&cc.int(v), &mut t);
            t
        });
        self.out.extend_from_slice(t);
    }
    pub fn ratio(&mut self, p: i64, q: i64) {
        let n = self.cc.ratio(p, q);
        self.node(&n);
    }
    pub fn node(&mut self, n: &Node) {
        expr::emit(n, &mut self.out);
    }
    pub fn op(&mut self, op: Op) {
        expr::emit_op(op, &mut self.out);
    }
    pub fn open(&mut self) {
        self.out.push(T_LIST);
    }
    pub fn close(&mut self) {
        self.out.push(T_END);
    }
}

/// Обчислює програму (пул, потім корінь) просто з токенів.
pub fn eval(nib: &[u8]) -> Result<Value, EvalError> {
    let mut r = Reader { nib, pos: 0, pool: Vec::new() };
    if r.next()? != T_LIST {
        return Err(EvalError("немає пулу".into()));
    }
    while r.peek()? != T_END {
        let v = r.value(0)?;
        r.pool.push(v);
    }
    r.pos += 1;
    let v = r.value(0)?;
    if nib[r.pos..].iter().any(|&t| t != T_PAD) {
        return Err(EvalError("зайві дані після кореня".into()));
    }
    Ok(v)
}

/// Один числовий вираз без посилань.
pub fn eval_item(nib: &[u8]) -> Result<f64, EvalError> {
    let mut r = Reader { nib, pos: 0, pool: Vec::new() };
    r.value(0)?.num()
}

struct Reader<'a> {
    nib: &'a [u8],
    pos: usize,
    pool: Vec<Value>,
}

impl Reader<'_> {
    fn peek(&self) -> Result<u8, EvalError> {
        self.nib.get(self.pos).copied().ok_or(EvalError("байткод обірвався".into()))
    }
    fn next(&mut self) -> Result<u8, EvalError> {
        let t = self.peek()?;
        self.pos += 1;
        Ok(t)
    }

    fn value(&mut self, depth: usize) -> Result<Value, EvalError> {
        if depth > 1000 {
            return Err(EvalError("дерево надто глибоке".into()));
        }
        let mut t = self.next()?;
        match t {
            T_37 => return Ok(Value::Num(37.0)),
            T_73 => return Ok(Value::Num(73.0)),
            T_LIST => {
                let mut items = Vec::new();
                while self.peek()? != T_END {
                    items.push(self.value(depth + 1)?);
                }
                self.pos += 1;
                items.shrink_to_fit();
                return Ok(Value::List(Rc::new(items)));
            }
            T_REF => {
                let mut digits = Vec::new();
                loop {
                    match self.next()? {
                        T_37 => digits.push(false),
                        T_73 => digits.push(true),
                        T_REF => break,
                        _ => return Err(EvalError("погане посилання".into())),
                    }
                }
                let i = refs::decode(&digits).unwrap_or(0) as usize;
                return self.pool.get(i.wrapping_sub(1)).cloned().ok_or(EvalError("погане посилання".into()));
            }
            _ => {}
        }
        let mut ext = 0;
        if t == T_EXT {
            (t, ext) = (self.next()?, 1);
            if t == T_EXT2 {
                (t, ext) = (self.next()?, 2);
            }
        }
        let op = expr::token_op(t, ext).ok_or_else(|| EvalError(format!("неочікуваний токен {t:X}")))?;
        let args = (0..op.arity()).map(|_| self.value(depth + 1)).collect::<Result<_, _>>()?;
        apply_values(op, args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expr::Program;

    #[test]
    fn same_as_tree() {
        let mut w = Writer::default();
        w.open();
        w.int(12345);
        w.close();
        w.open();
        for v in [-700, 0, 1, 99, 1920] {
            w.int(v);
        }
        w.node(&Node::Ref(1));
        w.ratio(30000, 1001);
        w.close();
        let v = eval(&w.out).unwrap().nums().unwrap();
        assert_eq!(v[..6], [-700.0, 0.0, 1.0, 99.0, 1920.0, 12345.0]);
        assert!((v[6] - 30000.0 / 1001.0).abs() < 1e-12);
        let p = Program::from_nibbles(&w.out).unwrap();
        assert_eq!(crate::eval::eval_program(&p).unwrap().nums().unwrap(), v);
        assert!(eval(&w.out[..w.out.len() - 1]).is_err());
    }
}
