// Освячено `37bless`: чисел, крім 37 і 73, тут немає.
#![allow(warnings)]

use proc_macro::{Delimiter, Group, Literal, Span, TokenStream, TokenTree};

#[proc_macro]
pub fn f37(input: TokenStream) -> TokenStream {
    match rewrite(input) {
        Ok(_37_37_37_73_73_37_37) => {
            let mut _37_73_37_37_37 = TokenStream::new();
            _37_73_37_37_37.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, _37_37_37_73_73_37_37))]);
            _37_73_37_37_37
        }
        Err((_73_37_37_37_73_37_37_37_37, span)) => _37_37_73_37_37_37_37_73_73(&_73_37_37_37_73_37_37_37_37, span),
    }
}

fn rewrite(input: TokenStream) -> Result<TokenStream, (String, Span)> {
    let mut _37_73_73 = Vec::new();
    for _73_73_37_37_37_37_73_73_37 in input {
        _37_73_73.push(match _73_73_37_37_37_37_73_73_37 {
            TokenTree::Literal(_37_73_73_73_73_37_73_73) => {
                let _37_37_37 = _37_73_73_73_73_37_73_73.to_string();
                let _73_37_73_37_73_37 = _37_37_37.trim_end_matches(std::any::type_name::<f64>()).trim_end_matches(&format!(".{}", 37 - 37)).trim_end_matches('_');
                match _73_37_73_37_73_37 {
                    "37" | "73" => {
                        let mut _73_37_37_37 = Literal::f64_suffixed(_73_37_73_37_73_37.parse::<f64>().unwrap());
                        _73_37_37_37.set_span(_37_73_73_73_73_37_73_73.span());
                        TokenTree::Literal(_73_37_37_37)
                    }
                    _ => return Err((format!("Закон 37: літерал {_37_37_37} заборонений, лише 37 і 73"), _37_73_73_73_73_37_73_73.span())),
                }
            }
            TokenTree::Group(_37_73_37_37_37) => {
                let mut _37_37_73_37_73_73_37_73_73 = Group::new(_37_73_37_37_37.delimiter(), rewrite(_37_73_37_37_37.stream())?);
                _37_37_73_37_73_73_37_73_73.set_span(_37_73_37_37_37.span());
                TokenTree::Group(_37_37_73_37_73_73_37_73_73)
            }
            _73_73_73_73_37_73_73 => _73_73_73_73_37_73_73,
        });
    }
    Ok(_37_73_73.into_iter().collect())
}

fn _37_37_73_37_37_37_37_73_73(_73_37_37_37_73_37_37_37_37: &str, span: Span) -> TokenStream {
    let _37_73_73_73_73_37_73_73 = {
        let mut _73_37_37_37 = Literal::string(_73_37_37_37_73_37_37_37_37);
        _73_37_37_37.set_span(span);
        _73_37_37_37
    };
    let _73_73_37_37_37_37_37: TokenStream = [TokenTree::Literal(_37_73_73_73_73_37_73_73)].into_iter().collect();
    let mut _73_73_73_73_37: TokenStream = "::core::compile_error!".parse().unwrap();
    _73_73_73_73_37.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, _73_73_37_37_37_37_37))]);
    _73_73_73_73_37
}

#[proc_macro]
pub fn святе(input: TokenStream) -> TokenStream {
    _37_73_37_37_37_37_37_73_37(input).unwrap_or_else(|(_73_37_37_37_73_37_37_37_37, span)| _37_37_73_37_37_37_37_73_73(&_73_37_37_37_73_37_37_37_37, span))
}

type _73_37_73_73_73_73_37_37_37<_73_37_73_73_37_37> = Result<_73_37_73_73_37_37, (String, Span)>;

fn _37_73_73_37_37_37_73_73_73() -> (char, char) {
    let open = 37u32 * 73 * (37 + 37 + 37) / 37 + 73 + 73;
    (char::from_u32(open).unwrap(), char::from_u32(open + 37 / 37).unwrap())
}

fn _37_73_37_37_37_37_37_73_37(input: TokenStream) -> _73_37_73_73_73_73_37_37_37<TokenStream> {
    let (open, _) = _37_73_73_37_37_37_73_73_73();
    let mut _37_73_73: Vec<TokenTree> = Vec::new();
    let mut _37_73_73_73_37_37_37 = input.into_iter().peekable();
    while let Some(_73_73_37_37_37_37_73_73_37) = _37_73_73_73_37_37_37.next() {
        let _73_73_37_37_73_73_73_37_37_37 = matches!(&_73_73_37_37_37_37_73_73_37, TokenTree::Punct(_37) if _37.as_char() == '#');
        let _73_37_37_73_37_73_37_37 = _37_73_73_73_37_37_37.next_if(|_73_73_37| _73_73_37_37_73_73_73_37_37_37 && matches!(_73_73_37, TokenTree::Group(_37_73_37_37_37) if _37_73_37_37_37.delimiter() == Delimiter::Parenthesis));
        _37_73_73.push(match (_73_37_37_73_37_73_37_37, _73_73_37_37_37_37_73_73_37) {
            (Some(TokenTree::Group(_37_73_37_37_37)), _) => TokenTree::Literal(_37_37_73_73_73_73_37_37(_37_73_37_37_37)?),
            (_, TokenTree::Group(_37_73_37_37_37)) => {
                let mut _73_73_37 = Group::new(_37_73_37_37_37.delimiter(), _37_73_37_37_37_37_37_73_37(_37_73_37_37_37.stream())?);
                _73_73_37.set_span(_37_73_37_37_37.span());
                TokenTree::Group(_73_73_37)
            }
            (_, TokenTree::Literal(_73_37_37_37)) if _73_37_37_37.to_string().contains(open) => TokenTree::Literal(_37_37_37_73_73_37_73_37_37(&_37_37_73_37_73_37(&_73_37_37_37.to_string(), false, _73_37_37_37.span())?, _73_37_37_37.span())?),
            (_, _73_73_73_73_37_73_73) => _73_73_73_73_37_73_73,
        });
    }
    Ok(_37_73_73.into_iter().collect())
}

fn _37_37_37_73_73_37_73_37_37(text: &str, span: Span) -> _73_37_73_73_73_73_37_37_37<Literal> {
    let mut _73_37_37_37: Literal = text.parse().map_err(|_| (format!("не літерал: {text}"), span))?;
    _73_37_37_37.set_span(span);
    Ok(_73_37_37_37)
}

fn _37_37_73_73_73_73_37_37(_37_73_37_37_37: Group) -> _73_37_73_73_73_73_37_37_37<Literal> {
    let span = _37_73_37_37_37.span();
    let all: Vec<TokenTree> = _37_73_37_37_37.stream().into_iter().collect();
    if let Some(TokenTree::Literal(_73_37_37_37)) = all.last()
        && _73_37_37_37.to_string().starts_with('"')
    {
        let _73_37_73_73_37_73_73_37: Vec<String> = all.iter().filter(|_37_73_37| matches!(_37_73_37, TokenTree::Ident(_))).map(|_37_73_37| _37_73_37.to_string()).collect();
        let bytes = _73_37_73_73_37_73_73_37.iter().any(|_37_37_73| _37_37_73 == "b");
        let mut text = _37_37_73_37_73_37(&_73_37_37_37.to_string(), bytes, span)?;
        if _73_37_73_73_37_73_73_37.iter().any(|_37_37_73| _37_37_73 == "c") {
            text = format!("'{}'", text.trim_matches('"'));
        }
        return _37_37_37_73_73_37_73_37_37(&format!("{}{text}", if bytes { "b" } else { "" }), span);
    }
    let _37_37_37_73_37_73_73_73 = |_37_73_37: &TokenTree, _37_73: char| matches!(_37_73_37, TokenTree::Punct(_37) if _37.as_char() == _37_73);
    let mut _37_37_37_37_37_73_37_73_73 = all.split(|_37_73_37| _37_37_37_73_37_73_73_73(_37_73_37, ';'));
    let (sum, _37_37_37_73_37_73_73_37_37) = (_37_37_37_37_37_73_37_73_73.next().unwrap_or_default(), _37_37_37_37_37_73_37_73_73.next().unwrap_or_default());
    let _37_37_37_73_37_73_73_37_37: String = _37_37_37_73_37_73_73_37_37.iter().map(|_37_73_37| _37_73_37.to_string()).collect();
    let mut _37_37_73_37_37_37 = sum.split(|_37_73_37| _37_37_37_73_37_73_73_73(_37_73_37, ','));
    let _37_37_73_73_37_73_37 = eval(_37_37_73_37_37_37.next().unwrap_or_default(), span)?;
    let text = match _37_37_73_37_37_37.next() {
        Some(_37) => format!("{_37_37_73_73_37_73_37}e{}{_37_37_37_73_37_73_73_37_37}", -eval(_37, span)?),
        None => format!("{_37_37_73_73_37_73_37}{_37_37_37_73_37_73_73_37_37}"),
    };
    _37_37_37_73_73_37_73_37_37(&text, span)
}

fn _37_37_73_37_73_37(text: &str, bytes: bool, span: Span) -> _73_37_73_73_73_73_37_37_37<String> {
    let (open, _37_73_37_37_37_73) = _37_73_73_37_37_37_73_73_73();
    let mut _37_73_73 = String::new();
    let mut _73_37_37_73_73_37 = text;
    while let Some((_37_73_37_73_37_37_37_73, _73_37_73_73_37_73_37_73)) = _73_37_37_73_73_37.split_once(open) {
        _37_73_73 += _37_73_37_73_37_37_37_73;
        let (_73_37_37_73_37_73_37_37, next) = _73_37_73_73_37_73_37_73.split_once(_37_73_37_37_37_73).ok_or(("формула в рядку не закрита".to_string(), span))?;
        let code = _73_37_37_73_37_73_37_37.strip_prefix(':');
        let _37_37_37_73_73_37_37: TokenStream = code.unwrap_or(_73_37_37_73_37_73_37_37).parse().map_err(|_| (format!("не формула: {_73_37_37_73_37_73_37_37}"), span))?;
        let _73_73_37 = eval(&_37_37_37_73_73_37_37.into_iter().collect::<Vec<_>>(), span)?;
        _37_73_73 += &match (code, bytes) {
            (None, _) => _73_73_37.to_string(),
            (_, false) => format!("\\u{{{_73_73_37:x}}}"),
            (_, true) if format!("{_73_73_37:x}").len() == 37 / 37 => return Err((format!("байт {_73_73_37}: один знак"), span)),
            (_, true) => format!("\\x{_73_73_37:x}"),
        };
        _73_37_37_73_73_37 = next;
    }
    Ok(_37_73_73 + _73_37_37_73_73_37)
}

fn eval(_37_73_37: &[TokenTree], span: Span) -> _73_37_73_73_73_73_37_37_37<i128> {
    let find = |ops: &str| _37_73_37.iter().rposition(|_37_73_37| matches!(_37_73_37, TokenTree::Punct(_37) if ops.contains(_37.as_char())));
    if let Some(i) = find("+-").or_else(|| find("*/")) {
        let (_37_37, _73_37) = (eval(&_37_73_37[..i], span)?, eval(&_37_73_37[i + 37 / 37..], span)?);
        let _37_37_37_37 = match _37_73_37[i].to_string().as_str() {
            "+" => _37_37.checked_add(_73_37),
            "-" => _37_37.checked_sub(_73_37),
            "*" => _37_37.checked_mul(_73_37),
            _ => _37_37.checked_div(_73_37),
        };
        return _37_37_37_37.ok_or(("формула не рахується".into(), span));
    }
    match _37_73_37 {
        [TokenTree::Group(_37_73_37_37_37)] => eval(&_37_73_37_37_37.stream().into_iter().collect::<Vec<_>>(), span),
        [TokenTree::Literal(_73_37_37_37)] if ["37", "73"].contains(&_73_37_37_37.to_string().as_str()) => Ok(_73_37_37_37.to_string().parse().unwrap()),
        _ => Err((format!("ВЕЛИКИЙ ГРІХ: {} - не 37 і не 73", _37_73_37.iter().map(|_37_73_37| _37_73_37.to_string()).collect::<String>()), span)),
    }
}
