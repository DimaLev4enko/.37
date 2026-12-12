//! Текст -> дерево. Будь-яке число, крім 37 і 73, - помилка («Закон 37»).
//! Цукор: `π` = arccos(-37/37), `e` = exp(37/37). `·` і `*` однакові.

use crate::expr::{Node, Op};

#[derive(Debug)]
pub struct ParseError(pub String);

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ParseError {}

pub fn pi() -> Node {
    Node::un(Op::Acos, Node::un(Op::Neg, Node::bin(Op::Div, Node::N37, Node::N37)))
}

pub fn parse(src: &str) -> Result<Node, ParseError> {
    let mut p = Parser { s: src.chars().collect(), pos: 0 };
    let n = p.expr()?;
    p.ws();
    if p.pos < p.s.len() {
        return p.fail("зайвий текст");
    }
    Ok(n)
}

struct Parser {
    s: Vec<char>,
    pos: usize,
}

impl Parser {
    fn fail<T>(&self, msg: &str) -> Result<T, ParseError> {
        let rest: String = self.s[self.pos.min(self.s.len())..].iter().take(20).collect();
        Err(ParseError(format!("{msg} біля «{rest}»")))
    }

    fn ws(&mut self) {
        while self.s.get(self.pos).is_some_and(|c| c.is_whitespace()) {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.ws();
        self.s.get(self.pos).copied()
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expr(&mut self) -> Result<Node, ParseError> {
        let mut a = self.mul()?;
        loop {
            let op = match self.peek() {
                Some('+') => Op::Add,
                Some('-' | '−') => Op::Sub,
                _ => return Ok(a),
            };
            self.pos += 1;
            a = Node::bin(op, a, self.mul()?);
        }
    }

    fn mul(&mut self) -> Result<Node, ParseError> {
        let mut a = self.unary()?;
        loop {
            let op = match self.peek() {
                Some('*' | '·') => Op::Mul,
                Some('/') => Op::Div,
                _ => return Ok(a),
            };
            self.pos += 1;
            a = Node::bin(op, a, self.unary()?);
        }
    }

    fn unary(&mut self) -> Result<Node, ParseError> {
        if self.eat('-') || self.eat('−') {
            return Ok(Node::un(Op::Neg, self.unary()?));
        }
        self.pow()
    }

    fn pow(&mut self) -> Result<Node, ParseError> {
        let base = self.postfix()?;
        if self.eat('^') {
            return Ok(Node::bin(Op::Pow, base, self.unary()?));
        }
        Ok(base)
    }

    fn postfix(&mut self) -> Result<Node, ParseError> {
        let mut a = self.primary()?;
        while self.eat('!') {
            a = Node::un(Op::Fact, a);
        }
        Ok(a)
    }

    fn args(&mut self) -> Result<Vec<Node>, ParseError> {
        if !self.eat('(') {
            return self.fail("після функції треба (");
        }
        let mut v = vec![self.expr()?];
        while self.eat(',') {
            v.push(self.expr()?);
        }
        if !self.eat(')') {
            return self.fail("не закрита )");
        }
        Ok(v)
    }

    fn primary(&mut self) -> Result<Node, ParseError> {
        let c = match self.peek() {
            Some(c) => c,
            None => return self.fail("вираз обірвався"),
        };
        if c.is_ascii_digit() || c == '.' {
            let start = self.pos;
            while self.s.get(self.pos).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
                self.pos += 1;
            }
            let lit: String = self.s[start..self.pos].iter().collect();
            return match lit.as_str() {
                "37" => Ok(Node::N37),
                "73" => Ok(Node::N73),
                _ => {
                    self.pos = start;
                    self.fail(&format!("Закон 37: число {lit} заборонене, лише 37 і 73"))
                }
            };
        }
        if self.eat('(') {
            let e = self.expr()?;
            if !self.eat(')') {
                return self.fail("не закрита )");
            }
            return Ok(e);
        }
        if self.eat('[') {
            let mut v = Vec::new();
            if !self.eat(']') {
                v.push(self.expr()?);
                while self.eat(',') {
                    v.push(self.expr()?);
                }
                if !self.eat(']') {
                    return self.fail("не закрита ]");
                }
            }
            return Ok(Node::List(v));
        }
        if self.eat('√') {
            // √ чіпляється до найближчого операнда: √(73-37)! = (√36)! = 720, як в оракулі.
            return Ok(Node::un(Op::Sqrt, self.primary()?));
        }
        if self.eat('π') {
            return Ok(pi());
        }
        if c.is_alphabetic() || c == 'Σ' {
            let start = self.pos;
            while self.s.get(self.pos).is_some_and(|c| c.is_alphanumeric() || *c == 'Σ') {
                self.pos += 1;
            }
            let name: String = self.s[start..self.pos].iter().collect();
            if name.chars().any(|c| c.is_ascii_digit()) {
                self.pos = start;
                return self.fail("цифри в іменах заборонені");
            }
            return match name.as_str() {
                "t" => Ok(Node::T),
                "pi" => Ok(pi()),
                "e" => Ok(Node::un(Op::Exp, Node::bin(Op::Div, Node::N37, Node::N37))),
                _ => {
                    let op = match Op::from_func_name(&name) {
                        Some(op) => op,
                        None => {
                            self.pos = start;
                            return self.fail(&format!("невідома функція {name}"));
                        }
                    };
                    let a = self.args()?;
                    if a.len() != op.arity() {
                        return self.fail(&format!("{name} хоче {} аргумент(и)", op.arity()));
                    }
                    Ok(Node::op(op, a))
                }
            };
        }
        self.fail("незрозумілий символ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::eval_const;

    #[test]
    fn law_37() {
        assert!(parse("37 + 1").is_err());
        assert!(parse("37.5").is_err());
        assert!(parse("x2(37)").is_err());
        assert_eq!(eval_const(&parse("√(73-37)!").unwrap()), 720.0);
        assert_eq!(eval_const(&parse("-37/37").unwrap()), -1.0);
        assert_eq!(eval_const(&parse("π").unwrap()), std::f64::consts::PI);
        assert_eq!(eval_const(&parse("(73-37)^(37/37+37/37)").unwrap()), 1296.0);
    }

    #[test]
    fn print_parse_roundtrip() {
        for src in ["73 - (37 - 37)", "(73 + 37)·37", "37^73^37", "-(37 - 73)·37", "√(73 - 37)!", "sin(t·37)"] {
            let n = parse(src).unwrap();
            assert_eq!(parse(&n.to_string()).unwrap(), n, "{src} -> {n}");
        }
    }
}
