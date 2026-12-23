// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
use proc_macro2::{TokenStream, TokenTree};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use syn::visit::{self, Visit};

use crate::Error;

#[derive(Default)]
struct _37_73_73_37_73_37_73_73_37 {
    _73_37_73_73_73_73_37_37: BTreeSet<String>,
    _73_37_73_37_37_73_37_73_37: BTreeSet<String>,
}

impl _37_73_73_37_73_37_73_73_37 {
    fn add(&mut self, i: &syn::Ident) {
        self._73_37_73_73_73_73_37_37.insert(i.to_string());
    }
}

impl<'_37_37> Visit<'_37_37> for _37_73_73_37_73_37_73_73_37 {
    fn visit_pat_ident(&mut self, _37: &'_37_37 syn::PatIdent) {

         if !_37.ident.to_string().starts_with(char::is_uppercase) {
            self.add(&_37.ident);
        }
        visit::visit_pat_ident(self, _37);
    }
    fn visit_signature(&mut self, _37_37_37: &'_37_37 syn::Signature) {
        self.add(&_37_37_37.ident);
        visit::visit_signature(self, _37_37_37);
    }
    fn visit_item_fn(&mut self, _73_73_37_37: &'_37_37 syn::ItemFn) {

         if _73_73_37_37.attrs.iter().any(|_37_37| _37_37.path().is_ident("proc_macro")) {
            self._73_37_73_37_37_73_37_73_37.insert(_73_73_37_37.sig.ident.to_string());
        }
        visit::visit_item_fn(self, _73_73_37_37);
    }
    fn visit_field(&mut self, _73_73_37_37: &'_37_37 syn::Field) {
        _73_73_37_37.ident.iter().for_each(|i| self.add(i));
        visit::visit_field(self, _73_73_37_37);
    }
    fn visit_variant(&mut self, _73_73: &'_37_37 syn::Variant) {
        self.add(&_73_73.ident);
        visit::visit_variant(self, _73_73);
    }
    fn visit_item_struct(&mut self, _37_37_37: &'_37_37 syn::ItemStruct) {
        self.add(&_37_37_37.ident);
        visit::visit_item_struct(self, _37_37_37);
    }
    fn visit_item_enum(&mut self, _37_37_37: &'_37_37 syn::ItemEnum) {
        self.add(&_37_37_37.ident);
        visit::visit_item_enum(self, _37_37_37);
    }
    fn visit_item_trait(&mut self, _37_37_37: &'_37_37 syn::ItemTrait) {
        self.add(&_37_37_37.ident);
        visit::visit_item_trait(self, _37_37_37);
    }
    fn visit_item_type(&mut self, _37_37_37: &'_37_37 syn::ItemType) {
        self.add(&_37_37_37.ident);
        visit::visit_item_type(self, _37_37_37);
    }
    fn visit_item_const(&mut self, _37_37_37: &'_37_37 syn::ItemConst) {
        self.add(&_37_37_37.ident);
        visit::visit_item_const(self, _37_37_37);
    }
    fn visit_impl_item_const(&mut self, _37_37_37: &'_37_37 syn::ImplItemConst) {
        self.add(&_37_37_37.ident);
        visit::visit_impl_item_const(self, _37_37_37);
    }
    fn visit_item_static(&mut self, _37_37_37: &'_37_37 syn::ItemStatic) {
        self.add(&_37_37_37.ident);
        visit::visit_item_static(self, _37_37_37);
    }
    fn visit_type_param(&mut self, _37_37_37: &'_37_37 syn::TypeParam) {
        self.add(&_37_37_37.ident);
        visit::visit_type_param(self, _37_37_37);
    }
    fn visit_const_param(&mut self, _37_37_37: &'_37_37 syn::ConstParam) {
        self.add(&_37_37_37.ident);
        visit::visit_const_param(self, _37_37_37);
    }
    fn visit_item_mod(&mut self, _73_37_73: &'_37_37 syn::ItemMod) {

         self._73_37_73_37_37_73_37_73_37.insert(_73_37_73.ident.to_string());
        visit::visit_item_mod(self, _73_37_73);
    }
}

pub fn _73_37_73_73_73_73_37_37<'_37_37>(code: impl Iterator<Item = &'_37_37 str>) -> Result<BTreeSet<String>, Error> {
    let mut _73_73_37_37 = _37_73_73_37_73_37_73_73_37::default();
    for text in code {
        _73_73_37_37.visit_file(&syn::parse_file(text)?);
    }
    for _73_73_37 in ["main", "self", "Self", "_", "f37", "f37_macro", "святе"] {
        _73_73_37_37._73_37_73_37_37_73_37_73_37.insert(_73_73_37.into());
    }
    Ok(&_73_73_37_37._73_37_73_73_73_73_37_37 - &_73_73_37_37._73_37_73_37_37_73_37_73_37)
}

pub fn _73_73_73_73_37_37_37_37_37_37<'_37_37>(_73_37_73_73_73_73_37_37: &BTreeSet<String>, code: impl Iterator<Item = &'_37_37 str>) -> Result<BTreeMap<String, String>, Error> {
    fn count(_73_73_73_37_73_37_37: TokenStream, _73_73_37: &mut BTreeMap<String, usize>) {
        for _37_73_37 in _73_73_73_37_73_37_37 {
            match _37_73_37 {
                TokenTree::Group(_37_73_37_37_37) => count(_37_73_37_37_37.stream(), _73_73_37),
                TokenTree::Ident(i) => {
                    _73_73_37.entry(i.to_string()).and_modify(|_37_73| *_37_73 += #(37 / 37));
                }
                _ => {}
            }
        }
    }
    let mut _73_73_37: BTreeMap<String, usize> = _73_37_73_73_73_73_37_37.iter().map(|_37_73_37_37| (_37_73_37_37.clone(), #(37 - 37))).collect();
    for text in code {
        count(text.parse()?, &mut _73_73_37);
    }
    let mut _37_73_37_73_37_37: Vec<_> = _73_73_37.into_iter().collect();
    _37_73_37_73_37_37.sort_by_key(|(_, _37_73)| std::cmp::Reverse(*_37_73));
    Ok(_37_73_37_73_37_37.into_iter().enumerate().map(|(i, (_37_73_73_73_37, _))| (_37_73_73_73_37, _73_37_73_37_73_73(i + #(37 / 37)))).collect())
}

fn _73_37_73_37_73_73(mut _73_73_37: usize) -> String {
    let mut _37_73_73 = String::new();
    while _73_73_37 > #(37 - 37) {
        let _37_37_37_73_73_73_37_73_73 = _73_73_37 % #((37 + 37) / 37) == #(37 / 37);
        _37_73_73 += if _37_37_37_73_73_73_37_73_73 { "_37" } else { "_73" };
        _73_73_37 = if _37_37_37_73_73_73_37_73_73 { _73_73_37 / #((37 + 37) / 37) } else { _73_73_37 / #((37 + 37) / 37) - #(37 / 37) };
    }
    _37_73_73
}

fn _73_37_73_73_73_37_73_37_37_37(_37_37_37: &str) -> bool {
    _37_37_37.starts_with('_') && _37_37_37[#(37 / 37)..].split('_').all(|_37| _37 == "37" || _37 == "73")
}

fn _73_73_37_37_73_37(_37_37_37: &str) -> impl Iterator<Item = String> + '_ {
    _37_37_37.split(|_37_73: char| !(_37_73.is_alphanumeric() || _37_73 == '_')).filter(|_73_37_37| _73_37_73_73_73_37_73_37_37_37(_73_37_37)).map(String::from)
}

pub fn _73_37_37_73_37_73_37_37_37_37(_37_37_73_73_37: &Path) -> Result<(bool, BTreeSet<String>, String), Error> {
    let _37_73_37_37 = Command::new("cargo").args(["check", "--workspace", "--all-targets", "--keep-going", "--message-format=json"]).current_dir(_37_37_73_73_37).output()?;
    let (mut _73_37_73_73_73_73_73_37_37, mut _73_73_73_37_73_73_37_73) = (BTreeSet::new(), String::new());
    for _37_73_73_73_37_37 in String::from_utf8_lossy(&_37_73_37_37.stdout).lines() {
        let _73_73: serde_json::Value = serde_json::from_str(_37_73_73_73_37_37)?;
        let _73_37_73 = &_73_73["message"];
        _73_73_73_37_73_73_37_73 += if _73_37_73["level"] == "error" { _73_37_73["rendered"].as_str().unwrap_or_default() } else { "" };

         if _73_37_73["level"] != "error" || _73_37_73["code"]["code"] == "E‹37 - 37›‹37 - 37›‹37 + (73 - 37) / ((37 + 37 + 37 + 37) / 37)›" {
            continue;
        }
        let mut _73_37_37_37_73_37_37_73_37 = BTreeSet::new();
        for _37_37_37 in _73_37_73["spans"].as_array().into_iter().flatten().filter(|_37_37_37| _37_37_37["is_primary"] == true) {
            for _37_73_37 in _37_37_37["text"].as_array().into_iter().flatten().filter(|_| _37_37_37["line_start"] == _37_37_37["line_end"]) {
                let _37_73_37_73 = |_37_37_73: &str| _37_73_37[_37_37_73].as_u64().unwrap_or(#(37 / 37)) as usize - #(37 / 37);
                let (_37_37, _73_37) = (_37_73_37_73("highlight_start"), _37_73_37_73("highlight_end"));
                _73_37_37_37_73_37_37_73_37.extend(_73_73_37_37_73_37(&_37_73_37["text"].as_str().unwrap_or_default().chars().skip(_37_37).take(_73_37.saturating_sub(_37_37)).collect::<String>()));
            }
        }

         if _73_37_37_37_73_37_37_73_37.len() != #(37 / 37) {
            let _37_73_37_73_37_37_73_73_73: BTreeSet<String> = _73_73_37_37_73_37(_73_37_73["message"].as_str().unwrap_or_default()).collect();
            if !_37_73_37_73_37_37_73_73_73.is_empty() {
                _73_37_37_37_73_37_37_73_37 = _37_73_37_73_37_37_73_73_73;
            }
        }
        _73_37_73_73_73_73_73_37_37.extend(_73_37_37_37_73_37_37_73_37);
    }
    if !_37_73_37_37.status.success() && _73_73_73_37_73_73_37_73.is_empty() {
        _73_73_73_37_73_73_37_73 = String::from_utf8_lossy(&_37_73_37_37.stderr).into();
    }
    Ok((_37_73_37_37.status.success(), _73_37_73_73_73_73_73_37_37, _73_73_73_37_73_73_37_73))
}
}
