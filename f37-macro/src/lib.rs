//! `f37!(...)` - вираз Rust, у якому з чисел дозволено лише 37 і 73.
//!
//! Кожен літерал `37`/`73` стає `f64`, будь-який інший літерал - помилка компіляції:
//!
//! ```
//! use f37_macro::f37;
//! let pi = f37!((-(37 / 37) as f64).acos());
//! assert_eq!(pi, std::f64::consts::PI);
//! assert_eq!(f37!((73 - 37).sqrt()), 6.0);
//! ```
//!
//! ```compile_fail
//! use f37_macro::f37;
//! let x = f37!(37 + 1);
//! ```

use proc_macro::{Delimiter, Group, Literal, Span, TokenStream, TokenTree};

#[proc_macro]
pub fn f37(input: TokenStream) -> TokenStream {
    match rewrite(input) {
        Ok(ts) => {
            let mut g = TokenStream::new();
            g.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, ts))]);
            g
        }
        Err((msg, span)) => compile_error(&msg, span),
    }
}

fn rewrite(input: TokenStream) -> Result<TokenStream, (String, Span)> {
    let mut out = Vec::new();
    for tt in input {
        out.push(match tt {
            TokenTree::Literal(lit) => {
                let s = lit.to_string();
                let core = s.trim_end_matches("f64").trim_end_matches(".0").trim_end_matches('_');
                match core {
                    "37" | "73" => {
                        let mut l = Literal::f64_suffixed(core.parse::<f64>().unwrap());
                        l.set_span(lit.span());
                        TokenTree::Literal(l)
                    }
                    _ => return Err((format!("Закон 37: літерал {s} заборонений, лише 37 і 73"), lit.span())),
                }
            }
            TokenTree::Group(g) => {
                let mut ng = Group::new(g.delimiter(), rewrite(g.stream())?);
                ng.set_span(g.span());
                TokenTree::Group(ng)
            }
            other => other,
        });
    }
    Ok(out.into_iter().collect())
}

fn compile_error(msg: &str, span: Span) -> TokenStream {
    let lit = {
        let mut l = Literal::string(msg);
        l.set_span(span);
        l
    };
    let body: TokenStream = [TokenTree::Literal(lit)].into_iter().collect();
    let mut name: TokenStream = "::core::compile_error!".parse().unwrap();
    name.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, body))]);
    name
}
