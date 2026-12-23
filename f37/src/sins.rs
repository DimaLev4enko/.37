//! Пошук гріхів: чисел, що не 37 і не 73. Шукає всі одразу, навіть у коментарях.

use crate::consts::ConstCompiler;
use crate::expr::Node;

#[derive(Debug, PartialEq)]
pub struct Sin {
    /// Місце в тексті, у байтах.
    pub at: std::ops::Range<usize>,
    /// Рядок і стовпець, від одиниці.
    pub line: usize,
    pub col: usize,
}

/// Число - це цифри з крапкою; `²`, `½` чи `٣` теж числа, не сховаєшся.
pub fn find(text: &str) -> Vec<Sin> {
    let mut out = Vec::new();
    let (mut line, mut col) = (1, 1);
    let mut it = text.char_indices().peekable();
    while let Some((start, c)) = it.next() {
        let from = (line, col);
        if c == '\n' {
            (line, col) = (line + 1, 1);
            continue;
        }
        col += 1;
        let dot = |p: Option<&(usize, char)>| p.is_some_and(|p| p.1 == '.');
        if !c.is_numeric() && !(c == '.' && it.peek().is_some_and(|n| n.1.is_numeric())) {
            continue;
        }
        let mut end = start + c.len_utf8();
        while it.peek().is_some_and(|n| n.1.is_numeric()) || (dot(it.peek()) && text[end + 1..].starts_with(char::is_numeric)) {
            let (i, c) = it.next().unwrap();
            end = i + c.len_utf8();
            col += 1;
        }
        if !matches!(&text[start..end], "37" | "73") {
            out.push(Sin { at: start..end, line: from.0, col: from.1 });
        }
    }
    out
}

/// Те саме число праведно: лише з 37 і 73. None - таке вже не врятувати.
pub fn penance(number: &str, cc: &mut ConstCompiler) -> Option<Node> {
    let (a, b) = number.split_once('.').unwrap_or((number, ""));
    if a.len() + b.len() > 12 || !(a.to_owned() + b).bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let v: i64 = (a.to_owned() + b).parse().ok()?;
    Some(cc.ratio(v, 10i64.pow(b.len() as u32)))
}

/// Текст, у якому кожен гріх замінено на праведний вираз.
pub fn absolve(text: &str, cc: &mut ConstCompiler) -> Option<String> {
    let mut out = String::new();
    let mut from = 0;
    for s in find(text) {
        out += &text[from..s.at.start];
        out += &format!("({})", penance(&text[s.at.clone()], cc)?);
        from = s.at.end;
    }
    Some(out + &text[from..])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::eval_const;
    use crate::parse::parse;

    #[test]
    fn every_sin_is_found() {
        let words = |t: &str| find(t).into_iter().map(|s| (t[s.at].to_string(), s.line, s.col)).collect::<Vec<_>>();
        assert!(words("(73 - 37)·37/73 # лише 37.\n").is_empty());
        assert_eq!(words("37 + 1\nя²·3.5 373"), [("1".into(), 1, 6), ("²".into(), 2, 2), ("3.5".into(), 2, 4), ("373".into(), 2, 8)]);
        assert_eq!(words("37.5 .5").len(), 2);
    }

    #[test]
    fn absolved_text_means_the_same() {
        let t = absolve("2·3.5 + 440^2 - 0", &mut ConstCompiler::default()).unwrap();
        assert!(find(&t).is_empty(), "{t}");
        assert!((eval_const(&parse(&t).unwrap()) - 193607.0).abs() < 1e-6);
        assert!(absolve("²", &mut ConstCompiler::default()).is_none());
    }
}
