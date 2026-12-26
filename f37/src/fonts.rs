// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
const _37_73_37_37_73_73_73_37_73_73: [&str; #((37 + 37 + 37 + 37) / 37)] =
    ["/usr/share/fonts/TTF", "/usr/share/fonts/truetype/dejavu", "/usr/share/fonts/dejavu", "/usr/local/share/fonts/dejavu"];

pub fn load(file: &str) -> Result<Vec<u8>, crate::Error> {
    for _37_73_37 in _37_73_37_37_73_73_73_37_73_73 {
        let _37_37 = std::path::Path::new(_37_73_37).join(file);
        if _37_37.exists() {
            return Ok(std::fs::read(_37_37)?);
        }
    }
    Err(format!("не знайшов шрифт {file}").into())
}
}
