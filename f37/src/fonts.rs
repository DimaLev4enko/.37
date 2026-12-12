//! Пошук системних шрифтів DejaVu (Linux і FreeBSD).

const DIRS: [&str; 4] =
    ["/usr/share/fonts/TTF", "/usr/share/fonts/truetype/dejavu", "/usr/share/fonts/dejavu", "/usr/local/share/fonts/dejavu"];

/// Читає файл шрифту, напр. `DejaVuSerif.ttf`.
pub fn load(file: &str) -> Result<Vec<u8>, crate::Error> {
    for d in DIRS {
        let p = std::path::Path::new(d).join(file);
        if p.exists() {
            return Ok(std::fs::read(p)?);
        }
    }
    Err(format!("не знайшов шрифт {file}").into())
}
