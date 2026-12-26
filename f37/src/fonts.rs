// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
const _37_37_73_37_37_37_37_37_37_37_37: [&str; #((37 + 37 + 37 + 37) / 37)] =
    ["/usr/share/fonts/TTF", "/usr/share/fonts/truetype/dejavu", "/usr/share/fonts/dejavu", "/usr/local/share/fonts/dejavu"];

pub fn load(file: &str) -> Result<Vec<u8>, crate::Error> {
    for _73_37_37 in _37_37_73_37_37_37_37_37_37_37_37 {
        let _73 = std::path::Path::new(_73_37_37).join(file);
        if _73.exists() {
            return Ok(std::fs::read(_73)?);
        }
    }
    Err(format!("не знайшов шрифт {file}").into())
}
}
