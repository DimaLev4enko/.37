//! Компілятор констант: будь-яке число -> найкоротший знайдений вираз із 37 і 73.
//!
//! Ідеї з оракула 37-73 (`~/37-73/wasm-core/src/solver.rs`), але ціна - кількість
//! токенів байткоду, а не довжина рядка:
//! 1. BFS за ціною: усі цілі, які дають вирази до `max_cost` токенів (+ - · / ^ √ ! neg).
//! 2. Великі числа - розклад n = b·q ± r по «дешевих» базах таблиці, рекурсивно з кешем
//!    (як `solve_magic`), плюс лінійний Безу n = 37a + 73b.
//! 3. Дроби - ланцюгові дроби, береться найдешевший підхідний дріб у межах точності.

use crate::expr::{Node, Op};
use std::collections::HashMap;

/// Межа значень у таблиці BFS.
const LIMIT: i64 = 10_000_000;

pub struct ConstCompiler {
    table: HashMap<i64, Node>,
    memo: HashMap<i64, Node>,
    bases: Vec<i64>,
}

fn isqrt(v: i64) -> Option<i64> {
    if v < 0 {
        return None;
    }
    let r = (v as f64).sqrt().round() as i64;
    (r * r == v).then_some(r)
}

fn fact(v: i64) -> Option<i64> {
    (0..=10).contains(&v).then(|| (1..=v).product::<i64>().max(1))
}

impl Default for ConstCompiler {
    fn default() -> Self {
        Self::new(11)
    }
}

impl ConstCompiler {
    pub fn new(max_cost: usize) -> Self {
        let mut table: HashMap<i64, Node> = HashMap::new();
        let mut levels: Vec<Vec<i64>> = vec![Vec::new(); max_cost + 1];
        table.insert(37, Node::N37);
        table.insert(73, Node::N73);
        levels[1] = vec![37, 73];

        for c in 2..=max_cost {
            let mut fresh: Vec<(i64, Node)> = Vec::new();
            let add = |v: i64, n: Node, fresh: &mut Vec<(i64, Node)>| {
                if v.abs() <= LIMIT && !table.contains_key(&v) {
                    fresh.push((v, n));
                }
            };
            for &v in &levels[c - 1] {
                let n = &table[&v];
                add(-v, Node::un(Op::Neg, n.clone()), &mut fresh);
                if let Some(r) = isqrt(v) {
                    add(r, Node::un(Op::Sqrt, n.clone()), &mut fresh);
                }
                if let Some(f) = fact(v) {
                    add(f, Node::un(Op::Fact, n.clone()), &mut fresh);
                }
            }
            for c1 in 1..c - 1 {
                let c2 = c - 1 - c1;
                for &a in &levels[c1] {
                    for &b in &levels[c2] {
                        let (na, nb) = (&table[&a], &table[&b]);
                        let mk = |op| Node::bin(op, na.clone(), nb.clone());
                        if !table.contains_key(&(a + b)) {
                            add(a + b, mk(Op::Add), &mut fresh);
                        }
                        if !table.contains_key(&(a - b)) {
                            add(a - b, mk(Op::Sub), &mut fresh);
                        }
                        if let Some(p) = a.checked_mul(b) {
                            if !table.contains_key(&p) {
                                add(p, mk(Op::Mul), &mut fresh);
                            }
                        }
                        if b != 0 && a % b == 0 && !table.contains_key(&(a / b)) {
                            add(a / b, mk(Op::Div), &mut fresh);
                        }
                        if (2..=6).contains(&b) && a.abs() <= 1000 {
                            if let Some(p) = a.checked_pow(b as u32) {
                                add(p, mk(Op::Pow), &mut fresh);
                            }
                        }
                    }
                }
            }
            for (v, n) in fresh {
                if let std::collections::hash_map::Entry::Vacant(e) = table.entry(v) {
                    e.insert(n);
                    levels[c].push(v);
                }
            }
        }

        let mut bases: Vec<i64> = table
            .iter()
            .filter(|&(&v, n)| v >= 2 && n.cost() <= 7)
            .map(|(&v, _)| v)
            .collect();
        bases.sort_unstable();
        ConstCompiler { table, memo: HashMap::new(), bases }
    }

    pub fn table_len(&self) -> usize {
        self.table.len()
    }

    /// Ціле число -> вираз.
    pub fn int(&mut self, n: i64) -> Node {
        if let Some(e) = self.table.get(&n).or_else(|| self.memo.get(&n)) {
            return e.clone();
        }
        if n < 0 {
            let e = Node::un(Op::Neg, self.int(-n));
            self.memo.insert(n, e.clone());
            return e;
        }
        let mut best: Option<Node> = None;
        let consider = |e: Node, best: &mut Option<Node>| {
            if best.as_ref().is_none_or(|b| e.cost() < b.cost()) {
                *best = Some(e);
            }
        };
        let bases: Vec<i64> = self.bases.iter().copied().filter(|&b| b <= n).collect();
        // Беремо найбільші бази: вони дають найменше q.
        for &b in bases.iter().rev().take(24) {
            let q = n / b;
            let r = n - q * b;
            let bq = if q == 1 { self.int(b) } else { Node::bin(Op::Mul, self.int(b), self.int(q)) };
            if r == 0 {
                consider(bq, &mut best);
                continue;
            }
            consider(Node::bin(Op::Add, bq, self.int(r)), &mut best);
            let up = Node::bin(Op::Mul, self.int(b), self.int(q + 1));
            consider(Node::bin(Op::Sub, up, self.int(b - r)), &mut best);
        }
        // Безу: n = 37a + 73b, a = 2n - 73k, b = 37k - n (бо 37·2 - 73 = 1).
        let k0 = (2.0 * n as f64 / 73.0).round() as i64;
        for k in k0 - 2..=k0 + 2 {
            let (a, b) = (2 * n - 73 * k, 37 * k - n);
            if a.abs() < n && b.abs() < n && a != 0 && b != 0 {
                let ta = Node::bin(Op::Mul, Node::N37, self.int(a));
                let tb = Node::bin(Op::Mul, Node::N73, self.int(b));
                consider(Node::bin(Op::Add, ta, tb), &mut best);
            }
        }
        let e = best.unwrap_or_else(|| Node::bin(Op::Add, self.int(n - 1), self.int(1)));
        self.memo.insert(n, e.clone());
        e
    }

    /// Дріб p/q -> вираз (скорочується).
    pub fn ratio(&mut self, p: i64, q: i64) -> Node {
        assert!(q != 0);
        let g = gcd(p, q);
        let (p, q) = if q < 0 { (-p / g, -q / g) } else { (p / g, q / g) };
        if q == 1 { self.int(p) } else { Node::bin(Op::Div, self.int(p), self.int(q)) }
    }

    /// Дійсне число з відносною точністю `tol` -> найдешевший підхідний дріб.
    pub fn approx(&mut self, x: f64, tol: f64) -> Node {
        let mut best: Option<Node> = None;
        let (mut h0, mut h1, mut k0, mut k1) = (0i64, 1i64, 1i64, 0i64);
        let mut b = x;
        for _ in 0..40 {
            let a = b.floor();
            let (h2, k2) = (a as i64 * h1 + h0, a as i64 * k1 + k0);
            if k2 > 1_000_000_000 || h2.abs() > 1_000_000_000_000 {
                break;
            }
            (h0, h1, k0, k1) = (h1, h2, k1, k2);
            if ((h1 as f64 / k1 as f64) - x).abs() <= tol * x.abs().max(1e-12) {
                let e = self.ratio(h1, k1);
                if best.as_ref().is_none_or(|bst| e.cost() < bst.cost()) {
                    best = Some(e);
                }
            }
            let frac = b - a;
            if frac.abs() < 1e-12 {
                break;
            }
            b = 1.0 / frac;
        }
        best.unwrap_or_else(|| self.ratio(h1, k1.max(1)))
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::eval_const;

    #[test]
    fn small_and_big_ints_are_exact() {
        let mut c = ConstCompiler::new(9);
        for n in (-300..=300).chain([44100, 48000, 512, 123456, 9_999_991, 37_000_073]) {
            let e = c.int(n);
            assert_eq!(eval_const(&e), n as f64, "{n} -> {e}");
        }
        assert_eq!(c.int(1).cost(), 3);
        assert_eq!(c.int(0).cost(), 3);
    }

    #[test]
    fn approx_ratio() {
        let mut c = ConstCompiler::new(9);
        let e = c.approx(std::f64::consts::E, 1e-4);
        assert!((eval_const(&e) - std::f64::consts::E).abs() < 3e-4);
    }
}
