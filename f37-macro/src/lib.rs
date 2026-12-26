// Освячено `37bless`: чисел, крім 37 і 73, тут немає.
#![allow(warnings)]

use proc_macro::{Delimiter, Group, Literal, Span, TokenStream, TokenTree};

#[proc_macro]
pub fn f37(input: TokenStream) -> TokenStream {
    match rewrite(input) {
        Ok(_37_37_37_73_73_37_37_73) => {
            let mut g = TokenStream::new();
            g.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, _37_37_37_73_73_37_37_73))]);
            g
        }
        Err((_73_73_73_37_37_73_73_37_37_37, span)) => _37_73_37_73_37_37_73_73_37_73(&_73_73_73_37_37_73_73_37_37_37, span),
    }
}

fn rewrite(input: TokenStream) -> Result<TokenStream, (String, Span)> {
    let mut _37_73_73 = Vec::new();
    for _37_73_37_73_73_73_73_37_73_37 in input {
        _37_73_73.push(match _37_73_37_73_73_73_73_37_73_37 {
            TokenTree::Literal(_37_73_73_37_73_37_73_37) => {
                let _37_73 = _37_73_73_37_73_37_73_37.to_string();
                let core = _37_73.trim_end_matches(std::any::type_name::<f64>()).trim_end_matches(&format!(".{}", 37 - 37)).trim_end_matches('_');
                match core {
                    "37" | "73" => {
                        let mut _73_73_37 = Literal::f64_suffixed(core.parse::<f64>().unwrap());
                        _73_73_37.set_span(_37_73_73_37_73_37_73_37.span());
                        TokenTree::Literal(_73_73_37)
                    }
                    _ => return Err((format!("Закон 37: літерал {_37_73} заборонений, лише 37 і 73"), _37_73_73_37_73_37_73_37.span())),
                }
            }
            TokenTree::Group(g) => {
                let mut _73_37_37_37_73_37_37_37_73_73 = Group::new(g.delimiter(), rewrite(g.stream())?);
                _73_37_37_37_73_37_37_37_73_73.set_span(g.span());
                TokenTree::Group(_73_37_37_37_73_37_37_37_73_73)
            }
            _37_73_73_37_73_73_37 => _37_73_73_37_73_73_37,
        });
    }
    Ok(_37_73_73.into_iter().collect())
}

fn _37_73_37_73_37_37_73_73_37_73(_73_73_73_37_37_73_73_37_37_37: &str, span: Span) -> TokenStream {
    let _37_73_73_37_73_37_73_37 = {
        let mut _73_73_37 = Literal::string(_73_73_73_37_37_73_73_37_37_37);
        _73_73_37.set_span(span);
        _73_73_37
    };
    let _73_73_73_73_37_37_37: TokenStream = [TokenTree::Literal(_37_73_73_37_73_37_73_37)].into_iter().collect();
    let mut name: TokenStream = "::core::compile_error!".parse().unwrap();
    name.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, _73_73_73_73_37_37_37))]);
    name
}

#[proc_macro]
pub fn святе(input: TokenStream) -> TokenStream {
    _73_37_37_73_37_73_37_37_73_37(input).unwrap_or_else(|(_73_73_73_37_37_73_73_37_37_37, span)| _37_73_37_73_37_37_73_73_37_73(&_73_73_73_37_37_73_73_37_37_37, span))
}

type _73_37_37_37_37_73_37_73_37_37<_37_37_37_73_73_37> = Result<_37_37_37_73_73_37, (String, Span)>;

fn _37_73_73_37_37_73_37_37_73_73() -> (char, char) {
    let open = 37u32 * 73 * (37 + 37 + 37) / 37 + 73 + 73;
    (char::from_u32(open).unwrap(), char::from_u32(open + 37 / 37).unwrap())
}

fn _73_37_37_73_37_73_37_37_73_37(input: TokenStream) -> _73_37_37_37_37_73_37_73_37_37<TokenStream> {
    let (open, _) = _37_73_73_37_37_73_37_37_73_73();
    let mut _37_73_73: Vec<TokenTree> = Vec::new();
    let mut _37_37_73_37_73_73_73 = input.into_iter().peekable();
    while let Some(_37_73_37_73_73_73_73_37_73_37) = _37_37_73_37_73_73_73.next() {
        let _73_37_37_73_37_73_37_37_37_37_37 = matches!(&_37_73_37_73_73_73_73_37_73_37, TokenTree::Punct(_37_37) if _37_37.as_char() == '#');
        let _73_37_37_73_37_73_73_73 = _37_37_73_37_73_73_73.next_if(|_73| _73_37_37_73_37_73_37_37_37_37_37 && matches!(_73, TokenTree::Group(g) if g.delimiter() == Delimiter::Parenthesis));
        _37_73_73.push(match (_73_37_37_73_37_73_73_73, _37_73_37_73_73_73_73_37_73_37) {
            (Some(TokenTree::Group(g)), _) => TokenTree::Literal(_73_73_37_37_73_73(g)?),
            (_, TokenTree::Group(g)) => {
                let mut _73 = Group::new(g.delimiter(), _73_37_37_73_37_73_37_37_73_37(g.stream())?);
                _73.set_span(g.span());
                TokenTree::Group(_73)
            }
            (_, TokenTree::Literal(_73_73_37)) if _73_73_37.to_string().contains(open) => TokenTree::Literal(_37_37_73_73_37_37_73_73_37_37(&_73_37_73_73_37_73(&_73_73_37.to_string(), false, _73_73_37.span())?, _73_73_37.span())?),
            (_, _37_73_73_37_73_73_37) => _37_73_73_37_73_73_37,
        });
    }
    Ok(_37_73_73.into_iter().collect())
}

fn _37_37_73_73_37_37_73_73_37_37(text: &str, span: Span) -> _73_37_37_37_37_73_37_73_37_37<Literal> {
    let mut _73_73_37: Literal = text.parse().map_err(|_| (format!("не літерал: {text}"), span))?;
    _73_73_37.set_span(span);
    Ok(_73_73_37)
}

fn _73_73_37_37_73_73(g: Group) -> _73_37_37_37_37_73_37_73_37_37<Literal> {
    let span = g.span();
    let all: Vec<TokenTree> = g.stream().into_iter().collect();
    if let Some(TokenTree::Literal(_73_73_37)) = all.last()
        && _73_73_37.to_string().starts_with('"')
    {
        let _73_73_73_37_73_37_37: Vec<String> = all.iter().filter(|t| matches!(t, TokenTree::Ident(_))).map(|t| t.to_string()).collect();
        let bytes = _73_73_73_37_73_37_37.iter().any(|_73_73| _73_73 == "b");
        let mut text = _73_37_73_73_37_73(&_73_73_37.to_string(), bytes, span)?;
        if _73_73_73_37_73_37_37.iter().any(|_73_73| _73_73 == "c") {
            text = format!("'{}'", text.trim_matches('"'));
        }
        return _37_37_73_73_37_37_73_73_37_37(&format!("{}{text}", if bytes { "b" } else { "" }), span);
    }
    let _73_37_73_37_73_37_37_37_37_37 = |t: &TokenTree, c: char| matches!(t, TokenTree::Punct(_37_37) if _37_37.as_char() == c);
    let mut _37_73_73_37_37_37_37_37_37_37 = all.split(|t| _73_37_73_37_73_37_37_37_37_37(t, ';'));
    let (sum, _73_37_37_73_37_73_73_73_37_37) = (_37_73_73_37_37_37_37_37_37_37.next().unwrap_or_default(), _37_73_73_37_37_37_37_37_37_37.next().unwrap_or_default());
    let _73_37_37_73_37_73_73_73_37_37: String = _73_37_37_73_37_73_73_73_37_37.iter().map(|t| t.to_string()).collect();
    let mut _73_73_73_73_37 = sum.split(|t| _73_37_73_37_73_37_37_37_37_37(t, ','));
    let _73_37_37_73_37_37 = eval(_73_73_73_73_37.next().unwrap_or_default(), span)?;
    let text = match _73_73_73_73_37.next() {
        Some(_37_37) => format!("{_73_37_37_73_37_37}e{}{_73_37_37_73_37_73_73_73_37_37}", -eval(_37_37, span)?),
        None => format!("{_73_37_37_73_37_37}{_73_37_37_73_37_73_73_73_37_37}"),
    };
    _37_37_73_73_37_37_73_73_37_37(&text, span)
}

fn _73_37_73_73_37_73(text: &str, bytes: bool, span: Span) -> _73_37_37_37_37_73_37_73_37_37<String> {
    let (open, _37_37_73_37_37_37) = _37_73_73_37_37_73_37_37_73_73();
    let mut _37_73_73 = String::new();
    let mut _37_37_37_73_37_37 = text;
    while let Some((_73_37_73_73_73_73_37, _73_37_37_37_73_37_37_73)) = _37_37_37_73_37_37.split_once(open) {
        _37_73_73 += _73_37_73_73_73_73_37;
        let (_73_37_37_73_37_73_73_73, next) = _73_37_37_37_73_37_37_73.split_once(_37_37_73_37_37_37).ok_or(("формула в рядку не закрита".to_string(), span))?;
        let code = _73_37_37_73_37_73_73_73.strip_prefix(':');
        let _37_37_37_73_73_37_37_73: TokenStream = code.unwrap_or(_73_37_37_73_37_73_73_73).parse().map_err(|_| (format!("не формула: {_73_37_37_73_37_73_73_73}"), span))?;
        let _73 = eval(&_37_37_37_73_73_37_37_73.into_iter().collect::<Vec<_>>(), span)?;
        _37_73_73 += &match (code, bytes) {
            (None, _) => _73.to_string(),
            (_, false) => format!("\\u{{{_73:x}}}"),
            (_, true) if format!("{_73:x}").len() == 37 / 37 => format!("\\x{}{_73:x}", 37 - 37),
            (_, true) => format!("\\x{_73:x}"),
        };
        _37_37_37_73_37_37 = next;
    }
    Ok(_37_73_73 + _37_37_37_73_37_37)
}

fn eval(t: &[TokenTree], span: Span) -> _73_37_37_37_37_73_37_73_37_37<i128> {
    let find = |ops: &str| t.iter().rposition(|t| matches!(t, TokenTree::Punct(_37_37) if ops.contains(_37_37.as_char())));
    if let Some(i) = find("+-").or_else(|| find("*/")) {
        let (a, b) = (eval(&t[..i], span)?, eval(&t[i + 37 / 37..], span)?);
        let r = match t[i].to_string().as_str() {
            "+" => a.checked_add(b),
            "-" => a.checked_sub(b),
            "*" => a.checked_mul(b),
            _ => a.checked_div(b),
        };
        return r.ok_or(("формула не рахується".into(), span));
    }
    match t {
        [TokenTree::Group(g)] => eval(&g.stream().into_iter().collect::<Vec<_>>(), span),
        [TokenTree::Literal(_73_73_37)] if ["37", "73"].contains(&_73_73_37.to_string().as_str()) => Ok(_73_73_37.to_string().parse().unwrap()),
        _ => Err((format!("ВЕЛИКИЙ ГРІХ: {} - не 37 і не 73", t.iter().map(|t| t.to_string()).collect::<String>()), span)),
    }
}
