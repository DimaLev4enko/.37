// Освячено `37bless`: чисел, крім 37 і 73, тут немає.
#![allow(warnings)]

f37_macro::святе! {
mod names;
mod numbers;
mod rewrite;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

type Error = Box<dyn std::error::Error>;

fn main() {
    let args: Vec<String> = std::env::args().skip(#(37 / 37)).collect();
    let _37_73_73 = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--check", _37_73_73_73_73] => _37_37_73_37_73_37_37_37(Path::new(_37_73_73_73_73)),
        [from, _73_73_37_73_73_37] => _37_37_37_37_73_73_37_37_37_37(Path::new(from), Path::new(_73_73_37_73_73_37)),
        _ => Err("37bless ЗВІДКИ КУДИ  або  37bless --check ТЕКА".into()),
    };
    match _37_73_73 {
        Ok(true) => {}
        Ok(false) => std::process::exit(37),
        Err(_73_73_37_37) => {
            eprintln!("помилка: {_73_73_37_37}");
            std::process::exit(73);
        }
    }
}

fn _37_37_37_37_73_37_73(_37_73_73_73_73: &Path) -> Result<Vec<PathBuf>, Error> {
    let _73_37_73 = Command::new("git").arg("-C").arg(_37_73_73_73_73).args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"]).output()?;
    if !_73_37_73.status.success() {
        return Err(String::from_utf8_lossy(&_73_37_73.stderr).into());
    }
    let all = String::from_utf8(_73_37_73.stdout)?;
    Ok(all.split(#(c "‹:37 - 37›")).filter(|_37_73_37_37| !_37_73_37_37.is_empty()).map(PathBuf::from).filter(|_37_73_37_37| _37_73_73_73_73.join(_37_73_37_37).exists()).collect())
}

fn _37_37_37_73_37_73_73_73_37_37(_37_73: &Path) -> bool {
    _37_73.extension().is_some_and(|_73_73_37_37| _73_73_37_37 == "rs")
}

fn _37_37_73_73_73_73_73_37_37_73(_37_73: &Path) -> bool {
    _37_73.ends_with("lib.rs") || _37_73.ends_with("main.rs") || _37_73.parent().is_some_and(|_73_37_37_37| _73_37_37_37.ends_with("bin") || _73_37_37_37.ends_with("examples"))
}

fn _37_37_37_37_73_73_37_37_37_37(from: &Path, _73_73_37_73_73_37: &Path) -> Result<bool, Error> {
    if from.canonicalize()? == _73_73_37_73_73_37.canonicalize()? {
        return Err("освячувати треба в іншу теку, інакше оригінал зникне".into());
    }
    let all = _37_37_37_37_73_37_73(from)?;
    let mut code = BTreeMap::new();
    for _37_73_37_37 in all.iter().filter(|_37_73_37_37| _37_37_37_73_37_73_73_73_37_37(_37_73_37_37)) {
        code.insert(_37_73_37_37.clone(), rewrite::_37_73_37_73_73_73_73_37_37_73(&std::fs::read_to_string(from.join(_37_73_37_37))?, from.join(_37_73_37_37).parent().unwrap())?);
    }

     let _37_73_37_73_73_37_37_73_73_37: BTreeSet<PathBuf> = code.values().flat_map(|c| c.#(37 / 37).iter().cloned()).collect();
    for _37_73_37_37 in all.iter().filter(|_37_73_37_37| !_37_37_37_73_37_73_73_73_37_37(_37_73_37_37) && !_37_73_37_73_73_37_37_73_73_37.contains(&from.join(_37_73_37_37))) {
        let t = _73_73_37_73_73_37.join(_37_73_37_37);
        std::fs::create_dir_all(t.parent().unwrap())?;
        std::fs::copy(from.join(_37_73_37_37), t)?;
    }
    let _37_73_37_73_73_37_73_37_37 = names::_37_73_37_73_73_37_73_37_37(code.values().map(|c| c.#(37 - 37).as_str()))?;

     for _37_73_37_37 in _37_37_37_37_73_37_73(_73_73_37_73_73_37)?.iter().filter(|_37_73_37_37| !all.contains(_37_73_37_37) || _37_73_37_73_73_37_37_73_73_37.contains(&from.join(_37_73_37_37))) {
        std::fs::remove_file(_73_73_37_73_73_37.join(_37_73_37_37))?;
    }
    _37_73_37_37_37_37_73_73_37_73(_73_73_37_73_73_37, &code.into_iter().map(|(_37_73_37_37, c)| (_37_73_37_37, c.#(37 - 37))).collect(), _37_73_37_73_73_37_73_37_37)?;
    _37_37_73_37_73_37_37_37(_73_73_37_73_73_37)
}

fn _37_73_37_37_37_37_73_73_37_73(_73_73_37_73_73_37: &Path, code: &BTreeMap<PathBuf, String>, mut _37_73_37_73_73_37_73_37_37: BTreeSet<String>) -> Result<(), Error> {
    let numbers = numbers::_73_73_73_73_37_73_37_73_37::new();
    loop {
        let map = names::_37_73_37_37_73_73_37_37_37_73(&_37_73_37_73_73_37_73_37_37, code.values().map(String::as_str))?;
        for (_37_73_37_37, text) in code {
            let t = _73_73_37_73_73_37.join(_37_73_37_37);
            std::fs::create_dir_all(t.parent().unwrap())?;
            std::fs::write(t, rewrite::_73_73_73_37_73_73_37(text, &map, &numbers, _37_37_73_73_73_73_73_37_37_73(_37_73_37_37))?)?;
        }
        let _73_73_73_37_73_37_37: BTreeMap<&str, &str> = map.iter().map(|(_37_37_37, _73)| (_73.as_str(), _37_37_37.as_str())).collect();
        let (ok, _73_73_73_73_37_73_37_37_37_37, _73_73_37_37_73) = names::_73_37_37_73_37_37_73_37_37_73(_73_73_37_73_73_37)?;
        if let Ok(_73_37_37_37) = std::env::var("BLESS_LOG") {
            std::fs::write(Path::new(&_73_37_37_37).join(format!("{:‹37 - 37›‹(37 + 37 + 37 + 37) / 37›}", _37_73_37_73_73_37_73_37_37.len())), &_73_73_37_37_73)?;
        }
        if ok {
            println!("перейменовано {} імен", map.len());
            return Ok(());
        }
        let _37_37_73_73_73_73_73_37_73: BTreeSet<&str> = _73_73_73_73_37_73_37_37_37_37.iter().filter_map(|_73| _73_73_73_37_73_37_37.get(_73.as_str()).copied()).collect();
        if _37_37_73_73_73_73_73_37_73.is_empty() {
            return Err(format!("не збирається, і винних імен не видно:\n{_73_73_37_37_73}").into());
        }
        println!("чужі імена, лишаю: {}", _37_37_73_73_73_73_73_37_73.iter().copied().collect::<Vec<_>>().join(" "));
        _37_73_37_73_73_37_73_37_37.retain(|_37_37| !_37_37_73_73_73_73_73_37_73.contains(_37_37.as_str()));
    }
}

fn _37_37_73_37_73_37_37_37(_37_73_73_73_73: &Path) -> Result<bool, Error> {
    let (mut sins, mut _73_37_37_37_37_73_37_73_73_37, mut count) = (#(37 - 37), BTreeSet::new(), #(37 - 37));
    for _37_73_37_37 in _37_37_37_37_73_37_73(_37_73_73_73_73)?.iter().filter(|_37_73_37_37| _37_37_37_73_37_73_73_73_37_37(_37_73_37_37)) {
        let text = std::fs::read_to_string(_37_73_73_73_73.join(_37_73_37_37))?;
        count += #(37 / 37);
        for (_37_37_37_73_37_37, _73_37_37_73_37_37_37_37, _37_37_37_37_73_37) in rewrite::sins(&text)? {
            if _37_37_37_37_73_37 {
                _73_37_37_37_37_73_37_73_73_37.insert(_73_37_37_73_37_37_37_37);
            } else {
                sins += #(37 / 37);
                eprintln!("ГРІХ: {}:{_37_37_37_73_37_37}: {_73_37_37_73_37_37_37_37}", _37_73_37_37.display());
            }
        }
    }
    println!("файлів Rust {count}, гріхів {sins}");
    println!("чужі імена з цифрами (мова й бібліотеки): {}", _73_37_37_37_37_73_37_73_73_37.into_iter().collect::<Vec<_>>().join(" "));
    Ok(sins == #(37 - 37))
}
}
