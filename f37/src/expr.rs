//! Дерево виразу і його байткод: 16 токенів = 4 біти, префіксний (польський) запис.
//!
//! | nibble | токен |
//! |---|---|
//! | 0 | `37` |
//! | 1 | `73` |
//! | 2..6 | `+ - · / ^` |
//! | 7 8 9 | `√  !  neg` |
//! | A | `t` |
//! | B | EXT: наступний nibble - розширена операція |
//! | C | REF: посилання на пул, цифри 37/73, закривається REF (див. `refs`) |
//! | D | LIST: елементи до END |
//! | E | END |
//! | F | заповнювач у кінці непарного потоку |

use crate::refs;
use std::fmt::{self, Write as _};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Sqrt,
    Fact,
    Neg,
    Sin,
    Cos,
    Acos,
    Atan,
    Exp,
    Ln,
    Floor,
    Mod,
    /// Σ елементів списку.
    Sum,
    /// Накопичувальна сума списку (дельти -> значення).
    Cumsum,
    /// audio(sr, hop, λa, β, λf, [компоненти]) - корінь аудіо-кодека.
    Audio,
    /// osc(старт_кадр, [L], [P]): A = e^(-L/λa), f = β·e^(P/λf).
    Osc,
    /// noise([межі P], [[L смуги]...]).
    Noise,
    /// wave(sr, секунди, y(t)) - корінь типу «формула».
    Wave,
    /// image(W, H, [шари]) - корінь кодека картинки (див. `image`).
    Image,
    /// video(W, H, кадрів/с, [шматки], звук) - корінь кодека відео (див. `video`).
    Video,
    /// track([назва], [мова], audio(...)) - звукова доріжка; тексти - коди літер (див. `audio::track`).
    Track,
    /// pan([зсув L кожного каналу], [компоненти]) - де в просторі звучать компоненти.
    Pan,
}

const MAIN_OPS: [(u8, Op); 8] = [
    (0x2, Op::Add),
    (0x3, Op::Sub),
    (0x4, Op::Mul),
    (0x5, Op::Div),
    (0x6, Op::Pow),
    (0x7, Op::Sqrt),
    (0x8, Op::Fact),
    (0x9, Op::Neg),
];

const EXT_OPS: [(u8, Op); 15] = [
    (0x0, Op::Sin),
    (0x1, Op::Cos),
    (0x2, Op::Acos),
    (0x3, Op::Atan),
    (0x4, Op::Exp),
    (0x5, Op::Ln),
    (0x6, Op::Floor),
    (0x7, Op::Mod),
    (0x8, Op::Sum),
    (0x9, Op::Cumsum),
    (0xA, Op::Audio),
    (0xB, Op::Osc),
    (0xC, Op::Noise),
    (0xD, Op::Wave),
    (0xE, Op::Image),
];

/// EXT F: ще одна таблиця, код операції - третій nibble.
const EXT2_OPS: [(u8, Op); 3] = [(0x0, Op::Video), (0x1, Op::Track), (0x2, Op::Pan)];
pub(crate) const T_EXT2: u8 = 0xF;

pub(crate) const T_37: u8 = 0x0;
pub(crate) const T_73: u8 = 0x1;
const T_T: u8 = 0xA;
pub(crate) const T_EXT: u8 = 0xB;
pub(crate) const T_REF: u8 = 0xC;
pub(crate) const T_LIST: u8 = 0xD;
pub(crate) const T_END: u8 = 0xE;
pub(crate) const T_PAD: u8 = 0xF;

/// Операція за токеном: `ext` 0 - звичайний, 1 - після EXT, 2 - після EXT F.
pub(crate) fn token_op(t: u8, ext: u8) -> Option<Op> {
    let table: &[(u8, Op)] = [&MAIN_OPS[..], &EXT_OPS, &EXT2_OPS][ext as usize];
    table.iter().find(|q| q.0 == t).map(|q| q.1)
}

pub(crate) fn emit_op(op: Op, out: &mut Vec<u8>) {
    let find = |t: &[(u8, Op)]| t.iter().find(|q| q.1 == op).map(|q| q.0);
    if let Some(c) = find(&MAIN_OPS) {
        out.push(c);
    } else if let Some(c) = find(&EXT_OPS) {
        out.extend([T_EXT, c]);
    } else {
        out.extend([T_EXT, T_EXT2, find(&EXT2_OPS).expect("op без коду")]);
    }
}

impl Op {
    pub fn arity(self) -> usize {
        match self {
            Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Pow | Op::Mod => 2,
            Op::Audio => 6,
            Op::Video => 5,
            Op::Osc | Op::Wave | Op::Image | Op::Track => 3,
            Op::Noise | Op::Pan => 2,
            _ => 1,
        }
    }

    /// Ім'я функції в тексті (для операцій, що не пишуться значком).
    pub fn func_name(self) -> Option<&'static str> {
        Some(match self {
            Op::Sin => "sin",
            Op::Cos => "cos",
            Op::Acos => "arccos",
            Op::Atan => "arctan",
            Op::Exp => "exp",
            Op::Ln => "ln",
            Op::Floor => "floor",
            Op::Mod => "mod",
            Op::Sum => "Σ",
            Op::Cumsum => "cumsum",
            Op::Audio => "audio",
            Op::Osc => "osc",
            Op::Noise => "noise",
            Op::Wave => "wave",
            Op::Image => "image",
            Op::Video => "video",
            Op::Track => "track",
            Op::Pan => "pan",
            Op::Sqrt => "√",
            _ => return None,
        })
    }

    pub fn from_func_name(s: &str) -> Option<Op> {
        let all = EXT_OPS.iter().chain(&EXT2_OPS).map(|&(_, o)| o).chain([Op::Sqrt]);
        let alias = match s {
            "sqrt" => Some(Op::Sqrt),
            "acos" => Some(Op::Acos),
            "atan" => Some(Op::Atan),
            "sum" => Some(Op::Sum),
            _ => None,
        };
        alias.or_else(|| all.into_iter().find(|o| o.func_name() == Some(s)))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    N37,
    N73,
    T,
    Op(Op, Vec<Node>),
    List(Vec<Node>),
    /// Посилання на елемент пулу, від 1.
    Ref(u32),
}

impl Node {
    pub fn op(op: Op, args: Vec<Node>) -> Node {
        debug_assert_eq!(op.arity(), args.len());
        Node::Op(op, args)
    }
    pub fn un(op: Op, a: Node) -> Node {
        Node::op(op, vec![a])
    }
    pub fn bin(op: Op, a: Node, b: Node) -> Node {
        Node::op(op, vec![a, b])
    }

    /// Кількість токенів (nibbles) у байткоді.
    pub fn cost(&self) -> usize {
        match self {
            Node::N37 | Node::N73 | Node::T => 1,
            Node::Op(op, args) => {
                let mut head = Vec::new();
                emit_op(*op, &mut head);
                head.len() + args.iter().map(Node::cost).sum::<usize>()
            }
            Node::List(items) => 2 + items.iter().map(Node::cost).sum::<usize>(),
            Node::Ref(i) => refs::cost(*i),
        }
    }

    pub fn uses_t(&self) -> bool {
        match self {
            Node::T => true,
            Node::Op(_, a) | Node::List(a) => a.iter().any(Node::uses_t),
            _ => false,
        }
    }
}

/// Вміст payload: пул спільних підвиразів + корінь.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub pool: Vec<Node>,
    pub root: Node,
}

#[derive(Debug)]
pub enum DecodeError {
    Eof,
    BadToken(u8),
    BadRef,
    TooDeep,
    Trailing,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DecodeError::Eof => write!(f, "байткод обірвався"),
            DecodeError::BadToken(t) => write!(f, "неочікуваний токен {t:X}"),
            DecodeError::BadRef => write!(f, "посилання вперед або за межі пулу"),
            DecodeError::TooDeep => write!(f, "дерево надто глибоке"),
            DecodeError::Trailing => write!(f, "зайві дані після кореня"),
        }
    }
}

impl std::error::Error for DecodeError {}

// ---------- запис ----------

pub(crate) fn emit(n: &Node, out: &mut Vec<u8>) {
    match n {
        Node::N37 => out.push(T_37),
        Node::N73 => out.push(T_73),
        Node::T => out.push(T_T),
        Node::Op(op, args) => {
            emit_op(*op, out);
            for a in args {
                emit(a, out);
            }
        }
        Node::List(items) => {
            out.push(T_LIST);
            for a in items {
                emit(a, out);
            }
            out.push(T_END);
        }
        Node::Ref(i) => {
            out.push(T_REF);
            out.extend(refs::encode(*i).into_iter().map(|two| if two { T_73 } else { T_37 }));
            out.push(T_REF);
        }
    }
}

impl Program {
    pub fn to_nibbles(&self) -> Vec<u8> {
        let mut out = Vec::new();
        emit(&Node::List(self.pool.clone()), &mut out);
        emit(&self.root, &mut out);
        out
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut nib = self.to_nibbles();
        if nib.len() % 2 == 1 {
            nib.push(T_PAD);
        }
        nib.chunks(2).map(|c| (c[0] << 4) | c[1]).collect()
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Program, DecodeError> {
        let nib: Vec<u8> = bytes.iter().flat_map(|b| [b >> 4, b & 0xF]).collect();
        Program::from_nibbles(&nib)
    }

    pub fn from_nibbles(nib: &[u8]) -> Result<Program, DecodeError> {
        let mut r = Reader { nib, pos: 0, pool_len: 0 };
        let pool = match r.node(0)? {
            Node::List(items) => items,
            _ => return Err(DecodeError::BadToken(nib[0])),
        };
        // Пул може посилатися лише назад: перевіряємо після читання.
        for (j, item) in pool.iter().enumerate() {
            check_refs(item, j as u32)?;
        }
        r.pool_len = pool.len() as u32;
        let root = r.node(0)?;
        check_refs(&root, r.pool_len)?;
        if r.nib[r.pos..].iter().any(|&t| t != T_PAD) {
            return Err(DecodeError::Trailing);
        }
        Ok(Program { pool, root })
    }
}

fn check_refs(n: &Node, limit: u32) -> Result<(), DecodeError> {
    match n {
        Node::Ref(i) if *i > limit => Err(DecodeError::BadRef),
        Node::Op(_, a) | Node::List(a) => a.iter().try_for_each(|x| check_refs(x, limit)),
        _ => Ok(()),
    }
}

struct Reader<'a> {
    nib: &'a [u8],
    pos: usize,
    pool_len: u32,
}

const MAX_DEPTH: usize = 2000;

impl Reader<'_> {
    fn next(&mut self) -> Result<u8, DecodeError> {
        let t = *self.nib.get(self.pos).ok_or(DecodeError::Eof)?;
        self.pos += 1;
        Ok(t)
    }

    fn node(&mut self, depth: usize) -> Result<Node, DecodeError> {
        if depth > MAX_DEPTH {
            return Err(DecodeError::TooDeep);
        }
        let t = self.next()?;
        Ok(match t {
            T_37 => Node::N37,
            T_73 => Node::N73,
            T_T => Node::T,
            T_EXT => {
                let (mut c, mut ext) = (self.next()?, 1);
                if c == T_EXT2 {
                    (c, ext) = (self.next()?, 2);
                }
                let op = token_op(c, ext).ok_or(DecodeError::BadToken(c))?;
                self.args(op, depth)?
            }
            T_REF => {
                let mut digits = Vec::new();
                loop {
                    match self.next()? {
                        T_37 => digits.push(false),
                        T_73 => digits.push(true),
                        T_REF => break,
                        other => return Err(DecodeError::BadToken(other)),
                    }
                }
                Node::Ref(refs::decode(&digits).ok_or(DecodeError::BadRef)?)
            }
            T_LIST => {
                let mut items = Vec::new();
                while self.nib.get(self.pos) != Some(&T_END) {
                    items.push(self.node(depth + 1)?);
                }
                self.pos += 1;
                Node::List(items)
            }
            _ => match MAIN_OPS.iter().find(|&&(k, _)| k == t) {
                Some(&(_, op)) => self.args(op, depth)?,
                None => return Err(DecodeError::BadToken(t)),
            },
        })
    }

    fn args(&mut self, op: Op, depth: usize) -> Result<Node, DecodeError> {
        let args = (0..op.arity()).map(|_| self.node(depth + 1)).collect::<Result<_, _>>()?;
        Ok(Node::Op(op, args))
    }
}

// ---------- текстовий вигляд ----------

/// Ім'я елемента пулу - теж лише з 37 і 73: `#37'73` = біективні цифри.
pub fn ref_name(i: u32) -> String {
    let d: Vec<&str> = refs::encode(i).into_iter().map(|two| if two { "73" } else { "37" }).collect();
    format!("#{}", d.join("'"))
}

fn prec(op: Op) -> u8 {
    match op {
        Op::Add | Op::Sub => 1,
        Op::Mul | Op::Div => 2,
        Op::Neg => 3,
        Op::Pow => 4,
        Op::Fact => 5,
        _ => 6,
    }
}

fn write_node(n: &Node, s: &mut String, parent: u8) {
    match n {
        Node::N37 => s.push_str("37"),
        Node::N73 => s.push_str("73"),
        Node::T => s.push('t'),
        Node::Ref(i) => s.push_str(&ref_name(*i)),
        Node::List(items) => {
            s.push('[');
            for (k, a) in items.iter().enumerate() {
                if k > 0 {
                    s.push_str(", ");
                }
                write_node(a, s, 0);
            }
            s.push(']');
        }
        Node::Op(op, args) => {
            let p = prec(*op);
            let wrap = p < parent;
            let sym = match op {
                Op::Add => Some(" + "),
                Op::Sub => Some(" - "),
                Op::Mul => Some("·"),
                Op::Div => Some("/"),
                Op::Pow => Some("^"),
                _ => None,
            };
            if let Some(sym) = sym {
                if wrap {
                    s.push('(');
                }
                // Дужки рівно там, де їх вимагає дерево: ліва гілка того ж пріоритету без
                // дужок, права - з дужками (для ^ навпаки, бо він правоасоціативний).
                let (lp, rp) = if *op == Op::Pow { (p + 1, p) } else { (p, p + 1) };
                write_node(&args[0], s, lp);
                s.push_str(sym);
                write_node(&args[1], s, rp);
                if wrap {
                    s.push(')');
                }
                return;
            }
            match op {
                Op::Neg => {
                    if wrap {
                        s.push('(');
                    }
                    s.push('-');
                    write_node(&args[0], s, p);
                    if wrap {
                        s.push(')');
                    }
                }
                Op::Fact => {
                    write_node(&args[0], s, p);
                    s.push('!');
                }
                Op::Sqrt => {
                    s.push('√');
                    write_node(&args[0], s, 6);
                }
                _ => {
                    s.push_str(op.func_name().unwrap());
                    s.push('(');
                    for (k, a) in args.iter().enumerate() {
                        if k > 0 {
                            s.push_str(", ");
                        }
                        write_node(a, s, 0);
                    }
                    s.push(')');
                }
            }
        }
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut s = String::new();
        write_node(self, &mut s, 0);
        f.write_str(&s)
    }
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut s = String::new();
        for (j, item) in self.pool.iter().enumerate() {
            let _ = writeln!(s, "{} := {}", ref_name(j as u32 + 1), item);
        }
        let _ = write!(s, "{}", self.root);
        f.write_str(&s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytecode_roundtrip() {
        let one = Node::bin(Op::Div, Node::N37, Node::N37);
        let pi = Node::un(Op::Acos, Node::un(Op::Neg, Node::Ref(1)));
        let p = Program {
            pool: vec![one, Node::bin(Op::Add, Node::Ref(1), Node::Ref(1))],
            root: Node::List(vec![pi, Node::un(Op::Sin, Node::T), Node::Ref(2), Node::List(vec![])]),
        };
        let back = Program::from_bytes(&p.to_bytes()).unwrap();
        assert_eq!(back, p);
    }

    #[test]
    fn forward_ref_rejected() {
        let p = Program { pool: vec![Node::Ref(1)], root: Node::N37 };
        assert!(Program::from_bytes(&p.to_bytes()).is_err());
    }

    #[test]
    fn display() {
        let e = Node::bin(Op::Sub, Node::N73, Node::bin(Op::Sub, Node::N37, Node::N37));
        assert_eq!(e.to_string(), "73 - (37 - 37)");
        let e = Node::bin(Op::Mul, Node::bin(Op::Add, Node::N73, Node::N37), Node::N37);
        assert_eq!(e.to_string(), "(73 + 37)·37");
        assert_eq!(ref_name(4), "#73'37");
    }
}
