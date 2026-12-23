// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
const _73_37_73_73_37_37_37_37_73_37: [&str; #((37 + 37 + 37 + 37) / 37)] =
    ["/usr/share/fonts/TTF", "/usr/share/fonts/truetype/dejavu", "/usr/share/fonts/dejavu", "/usr/local/share/fonts/dejavu"];

pub fn load(_37_73_73_73_73_73_37: &str) -> Result<Vec<u8>, crate::Error> {
    for _73_37_73_37 in _73_37_73_73_37_37_37_37_73_37 {
        let _73_73 = std::path::Path::new(_73_37_73_37).join(_37_73_73_73_73_73_37);
        if _73_73.exists() {
            return Ok(std::fs::read(_73_73)?);
        }
    }
    Err(format!("не знайшов шрифт {_37_73_73_73_73_73_37}").into())
}
}
