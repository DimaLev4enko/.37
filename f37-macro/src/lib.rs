// Освячено `37bless`: чисел, крім 37 і 73, тут немає.
#![allow(warnings)]

use proc_macro::{Delimiter, Group, Literal, Span, TokenStream, TokenTree};

#[proc_macro]
pub fn f37(input: TokenStream) -> TokenStream {
    match rewrite(input) {
        Ok(_73_37_73_37_73_73_37_37) => {
            let mut _37_37_37_73 = TokenStream::new();
            _37_37_37_73.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, _73_37_73_37_73_73_37_37))]);
            _37_37_37_73
        }
        Err((_73_73_37_73_37_37_37_73_73, span)) => _73_73_37_73_73_73_73_37_73_37(&_73_73_37_73_37_37_37_73_73, span),
    }
}

fn rewrite(input: TokenStream) -> Result<TokenStream, (String, Span)> {
    let mut _73_73_73 = Vec::new();
    for _73_37_73_37_73_73_73_37_37_37 in input {
        _73_73_73.push(match _73_37_73_37_73_73_73_37_37_37 {
            TokenTree::Literal(_73_73_73_73_73_73_37_37_73) => {
                let _73_73 = _73_73_73_73_73_73_37_37_73.to_string();
                let core = _73_73.trim_end_matches(std::any::type_name::<f64>()).trim_end_matches(&format!(".{}", 37 - 37)).trim_end_matches('_');
                match core {
                    "37" | "73" => {
                        let mut _37_37_73 = Literal::f64_suffixed(core.parse::<f64>().unwrap());
                        _37_37_73.set_span(_73_73_73_73_73_73_37_37_73.span());
                        TokenTree::Literal(_37_37_73)
                    }
                    _ => return Err((format!("Закон 37: літерал {_73_73} заборонений, лише 37 і 73"), _73_73_73_73_73_73_37_37_73.span())),
                }
            }
            TokenTree::Group(_37_37_37_73) => {
                let mut _37_73_73_73_37_73_37_73_73_37 = Group::new(_37_37_37_73.delimiter(), rewrite(_37_37_37_73.stream())?);
                _37_73_73_73_37_73_37_73_73_37.set_span(_37_37_37_73.span());
                TokenTree::Group(_37_73_73_73_37_73_37_73_73_37)
            }
            _37_73_37_37_37_37_73 => _37_73_37_37_37_37_73,
        });
    }
    Ok(_73_73_73.into_iter().collect())
}

fn _73_73_37_73_73_73_73_37_73_37(_73_73_37_73_37_37_37_73_73: &str, span: Span) -> TokenStream {
    let _73_73_73_73_73_73_37_37_73 = {
        let mut _37_37_73 = Literal::string(_73_73_37_73_37_37_37_73_73);
        _37_37_73.set_span(span);
        _37_37_73
    };
    let _73_73_37_37_73_73_37: TokenStream = [TokenTree::Literal(_73_73_73_73_73_73_37_37_73)].into_iter().collect();
    let mut _37_37_37_37_73_37: TokenStream = "::core::compile_error!".parse().unwrap();
    _37_37_37_37_73_37.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, _73_73_37_37_73_73_37))]);
    _37_37_37_37_73_37
}

#[proc_macro]
pub fn святе(input: TokenStream) -> TokenStream {
    _37_37_37_37_73_73_37_37_37_37(input).unwrap_or_else(|(_73_73_37_73_37_37_37_73_73, span)| _73_73_37_73_73_73_73_37_73_37(&_73_73_37_73_37_37_37_73_73, span))
}

type _73_73_73_73_73_73_37_73_73<_73_37_37_73_73_73> = Result<_73_37_37_73_73_73, (String, Span)>;

fn _37_73_73_37_37_37_73_73_73_37() -> (char, char) {
    let open = 37u32 * 73 * (37 + 37 + 37) / 37 + 73 + 73;
    (char::from_u32(open).unwrap(), char::from_u32(open + 37 / 37).unwrap())
}

fn _37_37_37_37_73_73_37_37_37_37(input: TokenStream) -> _73_73_73_73_73_73_37_73_73<TokenStream> {
    let (open, _) = _37_73_73_37_37_37_73_73_73_37();
    let mut _73_73_73: Vec<TokenTree> = Vec::new();
    let mut _37_73_73_37_37_73_73 = input.into_iter().peekable();
    while let Some(_73_37_73_37_73_73_73_37_37_37) = _37_73_73_37_37_73_73.next() {
        let _37_37_37_37_73_37_37_73_37_73 = matches!(&_73_37_73_37_73_73_73_37_37_37, TokenTree::Punct(_37_73) if _37_73.as_char() == '#');
        let _37_37_73_73_37_73_37_37_37 = _37_73_73_37_37_73_73.next_if(|_37_37| _37_37_37_37_73_37_37_73_37_73 && matches!(_37_37, TokenTree::Group(_37_37_37_73) if _37_37_37_73.delimiter() == Delimiter::Parenthesis));
        _73_73_73.push(match (_37_37_73_73_37_73_37_37_37, _73_37_73_37_73_73_73_37_37_37) {
            (Some(TokenTree::Group(_37_37_37_73)), _) => TokenTree::Literal(_37_37_73_73_73_37_73_37(_37_37_37_73)?),
            (_, TokenTree::Group(_37_37_37_73)) => {
                let mut _37_37 = Group::new(_37_37_37_73.delimiter(), _37_37_37_37_73_73_37_37_37_37(_37_37_37_73.stream())?);
                _37_37.set_span(_37_37_37_73.span());
                TokenTree::Group(_37_37)
            }
            (_, TokenTree::Literal(_37_37_73)) if _37_37_73.to_string().contains(open) => TokenTree::Literal(_37_73_73_37_37_73_73_73_73(&_73_37_37_73_73_73_37(&_37_37_73.to_string(), false, _37_37_73.span())?, _37_37_73.span())?),
            (_, _37_73_37_37_37_37_73) => _37_73_37_37_37_37_73,
        });
    }
    Ok(_73_73_73.into_iter().collect())
}

fn _37_73_73_37_37_73_73_73_73(text: &str, span: Span) -> _73_73_73_73_73_73_37_73_73<Literal> {
    let mut _37_37_73: Literal = text.parse().map_err(|_| (format!("не літерал: {text}"), span))?;
    _37_37_73.set_span(span);
    Ok(_37_37_73)
}

fn _37_37_73_73_73_37_73_37(_37_37_37_73: Group) -> _73_73_73_73_73_73_37_73_73<Literal> {
    let span = _37_37_37_73.span();
    let all: Vec<TokenTree> = _37_37_37_73.stream().into_iter().collect();
    if let Some(TokenTree::Literal(_37_37_73)) = all.last()
        && _37_37_73.to_string().starts_with('"')
    {
        let _73_73_73_73_37_73_37: Vec<String> = all.iter().filter(|t| matches!(t, TokenTree::Ident(_))).map(|t| t.to_string()).collect();
        let bytes = _73_73_73_73_37_73_37.iter().any(|_37_73_37| _37_73_37 == "b");
        let mut text = _73_37_37_73_73_73_37(&_37_37_73.to_string(), bytes, span)?;
        if _73_73_73_73_37_73_37.iter().any(|_37_73_37| _37_73_37 == "c") {
            text = format!("'{}'", text.trim_matches('"'));
        }
        return _37_73_73_37_37_73_73_73_73(&format!("{}{text}", if bytes { "b" } else { "" }), span);
    }
    let _37_73_37_73_37_37_73_37_73 = |t: &TokenTree, c: char| matches!(t, TokenTree::Punct(_37_73) if _37_73.as_char() == c);
    let mut _37_73_73_37_73_73_37_37_73 = all.split(|t| _37_73_37_73_37_37_73_37_73(t, ';'));
    let (sum, _73_37_73_73_73_73_73_73_73) = (_37_73_73_37_73_73_37_37_73.next().unwrap_or_default(), _37_73_73_37_73_73_37_37_73.next().unwrap_or_default());
    let _73_37_73_73_73_73_73_73_73: String = _73_37_73_73_73_73_73_73_73.iter().map(|t| t.to_string()).collect();
    let mut _73_73_37_73_73 = sum.split(|t| _37_73_37_73_37_37_73_37_73(t, ','));
    let _73_37_37_37_37_73 = eval(_73_73_37_73_73.next().unwrap_or_default(), span)?;
    let text = match _73_73_37_73_73.next() {
        Some(_37_73) => format!("{_73_37_37_37_37_73}e{}{_73_37_73_73_73_73_73_73_73}", -eval(_37_73, span)?),
        None => format!("{_73_37_37_37_37_73}{_73_37_73_73_73_73_73_73_73}"),
    };
    _37_73_73_37_37_73_73_73_73(&text, span)
}

fn _73_37_37_73_73_73_37(text: &str, bytes: bool, span: Span) -> _73_73_73_73_73_73_37_73_73<String> {
    let (open, _37_73_73_37_73_73) = _37_73_73_37_37_37_73_73_73_37();
    let mut _73_73_73 = String::new();
    let mut _37_73_37_37_73_37 = text;
    while let Some((_73_37_73_73_37_73_37_37, _37_37_73_73_37_73_73_37_37)) = _37_73_37_37_73_37.split_once(open) {
        _73_73_73 += _73_37_73_73_37_73_37_37;
        let (_37_37_73_73_37_73_37_37_37, next) = _37_37_73_73_37_73_73_37_37.split_once(_37_73_73_37_73_73).ok_or(("формула в рядку не закрита".to_string(), span))?;
        let code = _37_37_73_73_37_73_37_37_37.strip_prefix(':');
        let _73_37_73_37_73_73_37_37: TokenStream = code.unwrap_or(_37_37_73_73_37_73_37_37_37).parse().map_err(|_| (format!("не формула: {_37_37_73_73_37_73_37_37_37}"), span))?;
        let _37_37 = eval(&_73_37_73_37_73_73_37_37.into_iter().collect::<Vec<_>>(), span)?;
        _73_73_73 += &match (code, bytes) {
            (None, _) => _37_37.to_string(),
            (_, false) => format!("\\u{{{_37_37:x}}}"),
            (_, true) if format!("{_37_37:x}").len() == 37 / 37 => return Err((format!("байт {_37_37}: один знак"), span)),
            (_, true) => format!("\\x{_37_37:x}"),
        };
        _37_73_37_37_73_37 = next;
    }
    Ok(_73_73_73 + _37_73_37_37_73_37)
}

fn eval(t: &[TokenTree], span: Span) -> _73_73_73_73_73_73_37_73_73<i128> {
    let find = |ops: &str| t.iter().rposition(|t| matches!(t, TokenTree::Punct(_37_73) if ops.contains(_37_73.as_char())));
    if let Some(i) = find("+-").or_else(|| find("*/")) {
        let (_37_37_37, _73) = (eval(&t[..i], span)?, eval(&t[i + 37 / 37..], span)?);
        let _37_73_73 = match t[i].to_string().as_str() {
            "+" => _37_37_37.checked_add(_73),
            "-" => _37_37_37.checked_sub(_73),
            "*" => _37_37_37.checked_mul(_73),
            _ => _37_37_37.checked_div(_73),
        };
        return _37_73_73.ok_or(("формула не рахується".into(), span));
    }
    match t {
        [TokenTree::Group(_37_37_37_73)] => eval(&_37_37_37_73.stream().into_iter().collect::<Vec<_>>(), span),
        [TokenTree::Literal(_37_37_73)] if ["37", "73"].contains(&_37_37_73.to_string().as_str()) => Ok(_37_37_73.to_string().parse().unwrap()),
        _ => Err((format!("ВЕЛИКИЙ ГРІХ: {} - не 37 і не 73", t.iter().map(|t| t.to_string()).collect::<String>()), span)),
    }
}
