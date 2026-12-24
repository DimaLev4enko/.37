// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
const _73_37_37_37_37_37_37_37_37_73: [&str; #((37 + 37 + 37 + 37) / 37)] =
    ["/usr/share/fonts/TTF", "/usr/share/fonts/truetype/dejavu", "/usr/share/fonts/dejavu", "/usr/local/share/fonts/dejavu"];

pub fn load(_73_73_73_37_73_73_37: &str) -> Result<Vec<u8>, crate::Error> {
    for _73_37_37_37 in _73_37_37_37_37_37_37_37_37_73 {
        let _37_73 = std::path::Path::new(_73_37_37_37).join(_73_73_73_37_73_73_37);
        if _37_73.exists() {
            return Ok(std::fs::read(_37_73)?);
        }
    }
    Err(format!("не знайшов шрифт {_73_73_73_37_73_73_37}").into())
}
}
