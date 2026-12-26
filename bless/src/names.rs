// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
use proc_macro2::{TokenStream, TokenTree};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use syn::visit::{self, Visit};

use crate::Error;

#[derive(Default)]
struct _37_37_73_73_73_37_37_73_73_37 {
    _73_37_73_73_37_73_73_73_37: BTreeSet<String>,
    _37_37_73_73_73_37_73_37_73_37: BTreeSet<String>,
}

impl _37_37_73_73_73_37_37_73_73_37 {
    fn add(&mut self, i: &syn::Ident) {
        self._73_37_73_73_37_73_73_73_37.insert(i.to_string());
    }
}

impl<'a> Visit<'a> for _37_37_73_73_73_37_37_73_73_37 {
    fn visit_pat_ident(&mut self, _37_37: &'a syn::PatIdent) {

         if !_37_37.ident.to_string().starts_with(char::is_uppercase) {
            self.add(&_37_37.ident);
        }
        visit::visit_pat_ident(self, _37_37);
    }
    fn visit_signature(&mut self, _37_73: &'a syn::Signature) {
        self.add(&_37_73.ident);
        visit::visit_signature(self, _37_73);
    }
    fn visit_item_fn(&mut self, _37_37_37_37: &'a syn::ItemFn) {

         if _37_37_37_37.attrs.iter().any(|a| a.path().is_ident("proc_macro")) {
            self._37_37_73_73_73_37_73_37_73_37.insert(_37_37_37_37.sig.ident.to_string());
        }
        visit::visit_item_fn(self, _37_37_37_37);
    }
    fn visit_field(&mut self, _37_37_37_37: &'a syn::Field) {
        _37_37_37_37.ident.iter().for_each(|i| self.add(i));
        visit::visit_field(self, _37_37_37_37);
    }
    fn visit_variant(&mut self, _37: &'a syn::Variant) {
        self.add(&_37.ident);
        visit::visit_variant(self, _37);
    }
    fn visit_item_struct(&mut self, _37_73: &'a syn::ItemStruct) {
        self.add(&_37_73.ident);
        visit::visit_item_struct(self, _37_73);
    }
    fn visit_item_enum(&mut self, _37_73: &'a syn::ItemEnum) {
        self.add(&_37_73.ident);
        visit::visit_item_enum(self, _37_73);
    }
    fn visit_item_trait(&mut self, _37_73: &'a syn::ItemTrait) {
        self.add(&_37_73.ident);
        visit::visit_item_trait(self, _37_73);
    }
    fn visit_item_type(&mut self, _37_73: &'a syn::ItemType) {
        self.add(&_37_73.ident);
        visit::visit_item_type(self, _37_73);
    }
    fn visit_item_const(&mut self, _37_73: &'a syn::ItemConst) {
        self.add(&_37_73.ident);
        visit::visit_item_const(self, _37_73);
    }
    fn visit_impl_item_const(&mut self, _37_73: &'a syn::ImplItemConst) {
        self.add(&_37_73.ident);
        visit::visit_impl_item_const(self, _37_73);
    }
    fn visit_item_static(&mut self, _37_73: &'a syn::ItemStatic) {
        self.add(&_37_73.ident);
        visit::visit_item_static(self, _37_73);
    }
    fn visit_type_param(&mut self, _37_73: &'a syn::TypeParam) {
        self.add(&_37_73.ident);
        visit::visit_type_param(self, _37_73);
    }
    fn visit_const_param(&mut self, _37_73: &'a syn::ConstParam) {
        self.add(&_37_73.ident);
        visit::visit_const_param(self, _37_73);
    }
    fn visit_item_mod(&mut self, _73_37_37: &'a syn::ItemMod) {

         self._37_37_73_73_73_37_73_37_73_37.insert(_73_37_37.ident.to_string());
        visit::visit_item_mod(self, _73_37_37);
    }
}

pub fn _73_37_73_73_37_73_73_73_37<'a>(code: impl Iterator<Item = &'a str>) -> Result<BTreeSet<String>, Error> {
    let mut _37_37_37_37 = _37_37_73_73_73_37_37_73_73_37::default();
    for text in code {
        _37_37_37_37.visit_file(&syn::parse_file(text)?);
    }
    for _73 in ["main", "self", "Self", "_", "f37", "f37_macro", "святе"] {
        _37_37_37_37._37_37_73_73_73_37_73_37_73_37.insert(_73.into());
    }
    Ok(&_37_37_37_37._73_37_73_73_37_73_73_73_37 - &_37_37_37_37._37_37_73_73_73_37_73_37_73_37)
}

pub fn _73_73_37_37_73_73_37_73_73_73<'a>(_73_37_73_73_37_73_73_73_37: &BTreeSet<String>, code: impl Iterator<Item = &'a str>) -> Result<BTreeMap<String, String>, Error> {
    fn count(_37_37_37_73_73_37_37_73: TokenStream, _73: &mut BTreeMap<String, usize>) {
        for t in _37_37_37_73_73_37_37_73 {
            match t {
                TokenTree::Group(g) => count(g.stream(), _73),
                TokenTree::Ident(i) => {
                    _73.entry(i.to_string()).and_modify(|c| *c += #(37 / 37));
                }
                _ => {}
            }
        }
    }
    let mut _73: BTreeMap<String, usize> = _73_37_73_73_37_73_73_73_37.iter().map(|_37_37_73| (_37_37_73.clone(), #(37 - 37))).collect();
    for text in code {
        count(text.parse()?, &mut _73);
    }
    let mut _73_73_37_37_73_37: Vec<_> = _73.into_iter().collect();
    _73_73_37_37_73_37.sort_by_key(|(_, c)| std::cmp::Reverse(*c));
    Ok(_73_73_37_37_73_37.into_iter().enumerate().map(|(i, (name, _))| (name, _37_37_37_37_73_73_37(i + #(37 / 37)))).collect())
}

fn _37_37_37_37_73_73_37(mut _73: usize) -> String {
    let mut _37_73_73 = String::new();
    while _73 > #(37 - 37) {
        let _73_37_73_37_73_73_37_37 = _73 % #((37 + 37) / 37) == #(37 / 37);
        _37_73_73 += if _73_37_73_37_73_73_37_37 { "_37" } else { "_73" };
        _73 = if _73_37_73_37_73_73_37_37 { _73 / #((37 + 37) / 37) } else { _73 / #((37 + 37) / 37) - #(37 / 37) };
    }
    _37_73_73
}

fn _73_73_37_37_73_37_37_37_37_37_37(_37_73: &str) -> bool {
    _37_73.starts_with('_') && _37_73[#(37 / 37)..].split('_').all(|_37_37| _37_37 == "37" || _37_37 == "73")
}

fn _73_37_73_73_37_73(_37_73: &str) -> impl Iterator<Item = String> + '_ {
    _37_73.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|_37_37_37| _73_73_37_37_73_37_37_37_37_37_37(_37_37_37)).map(String::from)
}

pub fn _73_37_73_73_37_37_73_73_73_73(_37_73_73_37_37: &Path) -> Result<(bool, BTreeSet<String>, String), Error> {
    let _37_37_73 = Command::new("cargo").args(["check", "--workspace", "--all-targets", "--keep-going", "--message-format=json"]).current_dir(_37_73_73_37_37).output()?;
    let (mut _37_37_37_73_37_73_37_37_73_37, mut _73_73_73_37_37) = (BTreeSet::new(), String::new());
    for _73_73_37_37_37_37 in String::from_utf8_lossy(&_37_37_73.stdout).lines() {
        let _37: serde_json::Value = serde_json::from_str(_73_73_37_37_37_37)?;
        let _73_37_37 = &_37["message"];
        _73_73_73_37_37 += if _73_37_37["level"] == "error" { _73_37_37["rendered"].as_str().unwrap_or_default() } else { "" };

         if _73_37_37["level"] != "error" || _73_37_37["code"]["code"] == "E‹37 - 37›‹37 - 37›‹37 + (73 - 37) / ((37 + 37 + 37 + 37) / 37)›" {
            continue;
        }
        let mut _37_73_37_73_37_73_73_37_73 = BTreeSet::new();
        for _37_73 in _73_37_37["spans"].as_array().into_iter().flatten().filter(|_37_73| _37_73["is_primary"] == true) {
            for t in _37_73["text"].as_array().into_iter().flatten().filter(|_| _37_73["line_start"] == _37_73["line_end"]) {
                let _73_37_37_37 = |_73_73: &str| t[_73_73].as_u64().unwrap_or(#(37 / 37)) as usize - #(37 / 37);
                let (a, b) = (_73_37_37_37("highlight_start"), _73_37_37_37("highlight_end"));
                _37_73_37_73_37_73_73_37_73.extend(_73_37_73_73_37_73(&t["text"].as_str().unwrap_or_default().chars().skip(a).take(b.saturating_sub(a)).collect::<String>()));
            }
        }

         if _37_73_37_73_37_73_73_37_73.len() != #(37 / 37) {
            let _73_37_37_37_73_73_37_37_73_73: BTreeSet<String> = _73_37_73_73_37_73(_73_37_37["message"].as_str().unwrap_or_default()).collect();
            if !_73_37_37_37_73_73_37_37_73_73.is_empty() {
                _37_73_37_73_37_73_73_37_73 = _73_37_37_37_73_73_37_37_73_73;
            }
        }
        _37_37_37_73_37_73_37_37_73_37.extend(_37_73_37_73_37_73_73_37_73);
    }
    if !_37_37_73.status.success() && _73_73_73_37_37.is_empty() {
        _73_73_73_37_37 = String::from_utf8_lossy(&_37_37_73.stderr).into();
    }
    Ok((_37_37_73.status.success(), _37_37_37_73_37_73_37_37_73_37, _73_73_73_37_37))
}
}
