//! Верстка формул «поверхами», як у KaTeX в оракулі 37-73: дроби одне над одним,
//! корінь з рискою, степінь угорі, дужки на всю висоту.
//!
//! Одиниці - em (кегль 1 = 1 em), y росте вниз, 0 - базова лінія.
//! Стиль і правила дужок повторюють `astToLatex` з `~/Projects/37-73-hub/37/index.html`.

use crate::expr::{Node, Op, ref_name};
use ab_glyph::{Font, FontVec};

/// Кольори (індекси палітри в сторінці).
pub const COL_OP: u8 = 0;
pub const COL_37: u8 = 1;
pub const COL_73: u8 = 2;
pub const COL_REF: u8 = 3;
pub const COL_FUNC: u8 = 4;
pub const COL_DIM: u8 = 5;
pub const PALETTE: [[u8; 3]; 6] =
    [[230, 230, 240], [0, 255, 102], [115, 255, 55], [190, 130, 255], [120, 200, 255], [120, 118, 145]];

/// Шрифти: 0 - звичайний, 1 - жирний (числа).
#[derive(Clone, Debug)]
pub enum Cmd {
    Text { x: f32, y: f32, size: f32, font: u8, col: u8, s: String },
    Rect { x: f32, y: f32, w: f32, h: f32, col: u8 },
    /// Ламана (знак кореня).
    Poly { pts: Vec<(f32, f32)>, width: f32, col: u8 },
    /// Дужка на всю висоту: `right` - закривна.
    Paren { x: f32, top: f32, bot: f32, w: f32, right: bool, col: u8 },
}

#[derive(Clone, Debug, Default)]
pub struct Bx {
    pub w: f32,
    pub a: f32,
    pub d: f32,
    pub cmds: Vec<Cmd>,
}

impl Bx {
    fn shift(mut self, dx: f32, dy: f32) -> Bx {
        for c in &mut self.cmds {
            match c {
                Cmd::Text { x, y, .. } | Cmd::Rect { x, y, .. } => {
                    *x += dx;
                    *y += dy;
                }
                Cmd::Poly { pts, .. } => pts.iter_mut().for_each(|p| {
                    p.0 += dx;
                    p.1 += dy;
                }),
                Cmd::Paren { x, top, bot, .. } => {
                    *x += dx;
                    *top += dy;
                    *bot += dy;
                }
            }
        }
        self
    }

    /// Поставити в рядок по базовій лінії.
    pub fn hcat(parts: Vec<Bx>) -> Bx {
        let mut out = Bx::default();
        for p in parts {
            out.a = out.a.max(p.a);
            out.d = out.d.max(p.d);
            let w = p.w;
            out.cmds.extend(p.shift(out.w, 0.0).cmds);
            out.w += w;
        }
        out
    }

    fn space(w: f32) -> Bx {
        Bx { w, ..Default::default() }
    }
}

pub struct Typesetter {
    fonts: [FontVec; 2],
}

/// Пріоритет того, що вийшло (для дужок): 1 +-, 2 ·, 3 унарний мінус, 7 степінь/!, 9 атом.
type Pr = u8;

impl Typesetter {
    pub fn new(regular: Vec<u8>, bold: Vec<u8>) -> Result<Self, ab_glyph::InvalidFont> {
        Ok(Typesetter { fonts: [FontVec::try_from_vec(regular)?, FontVec::try_from_vec(bold)?] })
    }

    pub fn advance(&self, font: u8, s: &str) -> f32 {
        let f = &self.fonts[font as usize];
        let upm = f.units_per_em().unwrap_or(2048.0);
        s.chars().map(|c| f.h_advance_unscaled(f.glyph_id(c))).sum::<f32>() / upm
    }

    pub fn text(&self, s: &str, size: f32, font: u8, col: u8) -> Bx {
        Bx {
            w: self.advance(font, s) * size,
            a: 0.74 * size,
            d: 0.2 * size,
            cmds: vec![Cmd::Text { x: 0.0, y: 0.0, size, font, col, s: s.to_string() }],
        }
    }

    pub fn op(&self, s: &str, size: f32) -> Bx {
        let gap = Bx::space(0.22 * size);
        Bx::hcat(vec![gap.clone(), self.text(s, size, 0, COL_OP), gap])
    }

    /// `\left( ... \right)`
    pub fn parens(&self, inner: Bx, size: f32, col: u8) -> Bx {
        let h = inner.a + inner.d;
        let pw = (0.28 + 0.04 * (h / size - 1.0).max(0.0)).min(0.6) * size;
        let (top, bot) = (-inner.a - 0.06 * size, inner.d + 0.06 * size);
        let pad = 0.08 * size;
        let w = inner.w;
        let mut out = Bx { w: pw * 2.0 + pad * 2.0 + w, a: inner.a + 0.08 * size, d: inner.d + 0.08 * size, cmds: vec![] };
        out.cmds.push(Cmd::Paren { x: 0.0, top, bot, w: pw, right: false, col });
        out.cmds.extend(inner.shift(pw + pad, 0.0).cmds);
        out.cmds.push(Cmd::Paren { x: pw + pad * 2.0 + w, top, bot, w: pw, right: true, col });
        out
    }

    fn frac(&self, a: &Node, b: &Node, size: f32) -> Bx {
        let k = if size * 0.85 >= 0.5 { size * 0.85 } else { size };
        let (num, _) = self.lay(a, k);
        let (den, _) = self.lay(b, k);
        let axis = 0.28 * size;
        let thick = 0.05 * size;
        let gap = 0.12 * size;
        let w = num.w.max(den.w) + 0.24 * size;
        let ny = -axis - thick / 2.0 - gap - num.d;
        let dy = -axis + thick / 2.0 + gap + den.a;
        let mut out = Bx {
            w,
            a: -ny + num.a,
            d: dy + den.d,
            cmds: vec![Cmd::Rect { x: 0.06 * size, y: -axis - thick / 2.0, w: w - 0.12 * size, h: thick, col: COL_OP }],
        };
        let (nw, dw) = (num.w, den.w);
        out.cmds.extend(num.shift((w - nw) / 2.0, ny).cmds);
        out.cmds.extend(den.shift((w - dw) / 2.0, dy).cmds);
        out
    }

    fn sqrt(&self, a: &Node, size: f32) -> Bx {
        let (c, _) = self.lay(a, size);
        let thick = 0.055 * size;
        let top = -c.a - 0.14 * size;
        let bot = c.d + 0.06 * size;
        let mid = bot - 0.42 * (bot - top);
        let x0 = 0.64 * size;
        let end = x0 + c.w + 0.1 * size;
        let pts = vec![
            (0.04 * size, mid + 0.04 * size),
            (0.16 * size, mid - 0.04 * size),
            (0.34 * size, bot),
            (0.58 * size, top),
            (end, top),
        ];
        let mut out = Bx { w: end + 0.06 * size, a: -top + thick, d: bot, cmds: vec![] };
        out.cmds.push(Cmd::Poly { pts, width: thick, col: COL_OP });
        out.cmds.extend(c.shift(x0 + 0.05 * size, 0.0).cmds);
        out
    }

    fn func(&self, name: &str, args: &[Node], size: f32) -> Bx {
        let mut parts = Vec::new();
        for (k, a) in args.iter().enumerate() {
            if k > 0 {
                parts.push(self.text(", ", size, 0, COL_DIM));
            }
            parts.push(self.lay(a, size).0);
        }
        Bx::hcat(vec![self.text(name, size, 0, COL_FUNC), Bx::space(0.06 * size), self.parens(Bx::hcat(parts), size, COL_OP)])
    }

    /// Вираз -> блок + пріоритет.
    pub fn lay(&self, n: &Node, size: f32) -> (Bx, Pr) {
        let wrap = |bx: Bx, cond: bool| if cond { self.parens(bx, size, COL_OP) } else { bx };
        match n {
            Node::N37 => (self.text("37", size, 1, COL_37), 9),
            Node::N73 => (self.text("73", size, 1, COL_73), 9),
            Node::T => (self.text("t", size, 0, COL_OP), 9),
            Node::Ref(i) => (self.text(&ref_name(*i), size * 0.9, 0, COL_REF), 9),
            Node::List(items) => {
                let mut parts = vec![self.text("[", size, 0, COL_DIM)];
                for (k, a) in items.iter().enumerate() {
                    if k > 0 {
                        parts.push(self.text(", ", size, 0, COL_DIM));
                    }
                    parts.push(self.lay(a, size).0);
                }
                parts.push(self.text("]", size, 0, COL_DIM));
                (Bx::hcat(parts), 9)
            }
            Node::Op(op, args) => match op {
                Op::Add | Op::Sub => {
                    let (l, _) = self.lay(&args[0], size);
                    let (r, rp) = self.lay(&args[1], size);
                    let r = wrap(r, *op == Op::Sub && rp <= 1);
                    let sym = if *op == Op::Add { "+" } else { "\u{2212}" };
                    (Bx::hcat(vec![l, self.op(sym, size), r]), 1)
                }
                Op::Mul => {
                    let (l, lp) = self.lay(&args[0], size);
                    let (r, rp) = self.lay(&args[1], size);
                    (Bx::hcat(vec![wrap(l, lp <= 1), self.op("·", size), wrap(r, rp <= 3)]), 2)
                }
                Op::Div => (self.frac(&args[0], &args[1], size), 8),
                Op::Pow => {
                    let (b, bp) = self.lay(&args[0], size);
                    let b = wrap(b, bp < 9);
                    let es = (size * 0.7).max(0.45);
                    let (e, _) = self.lay(&args[1], es);
                    let raise = (0.42 * size).max(b.a - 0.55 * e.a);
                    let (bw, ea, ed, ew) = (b.w, e.a, e.d, e.w);
                    let mut out = Bx { w: bw + 0.04 * size + ew, a: b.a.max(raise + ea), d: b.d.max(ed - raise), cmds: b.cmds };
                    out.cmds.extend(e.shift(bw + 0.04 * size, -raise).cmds);
                    (out, 7)
                }
                Op::Sqrt => (self.sqrt(&args[0], size), 9),
                Op::Fact => {
                    let (b, bp) = self.lay(&args[0], size);
                    (Bx::hcat(vec![wrap(b, bp < 9), self.text("!", size, 0, COL_OP)]), 7)
                }
                Op::Neg => {
                    let (b, bp) = self.lay(&args[0], size);
                    (Bx::hcat(vec![self.text("\u{2212}", size, 0, COL_OP), wrap(b, bp <= 3)]), 3)
                }
                _ => (self.func(op.func_name().unwrap_or("?"), args, size), 9),
            },
        }
    }
}
