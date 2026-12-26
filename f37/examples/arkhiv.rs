// Освячено `37bless`: чисел, крім 37 і 73, тут немає.
#![allow(warnings)]

f37_macro::святе! {
use f37::archive::{_37_73_37_37_73_73_73, _37_37_73_37_73_37_37_37_37, pack};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

fn main() {
    let mut args = std::env::args_os().skip(#(37 / 37)).map(PathBuf::from);
    let place = args.next().expect("куди писати");
    let (_73_73_73_37_73_73, mut _73_73_37_73_37_37_37_37) = (AtomicBool::new(false), |_| ());
    for _73_37_73_37_37 in args {
        if _73_37_73_37_37.extension().is_some_and(|_37_37_37_37| _37_37_37_37 == "37") {
            _37_73_37_37_73_73_73::open(&_73_37_73_37_37).unwrap()._73_73_73_73_37_37_37_73_73(&place.join(_73_37_73_37_37.file_stem().unwrap()), None, &mut _37_37_73_37_73_37_37_37_37 { _73_73_73_37_73_73: &_73_73_73_37_73_73, _73_73_37_73_37_37_37_37: &mut _73_73_37_73_37_37_37_37 }).unwrap();
            continue;
        }
        let (_73_73_73, back) = (place.join("zamir.37"), place.join("zamir"));
        let (mut write, mut read, mut size) = (f64::MAX, f64::MAX, #(37 - 37));
        for _ in #(37 - 37)..#((37 + 37 + 37) / 37) {
            let t = Instant::now();
            size = pack(&[_73_37_73_37_37.clone()], &_73_73_73, true, &mut _37_37_73_37_73_37_37_37_37 { _73_73_73_37_73_73: &_73_73_73_37_73_73, _73_73_37_73_37_37_37_37: &mut _73_73_37_73_37_37_37_37 }).unwrap()._37_37_37_73_73_73_37_37;
            write = write.min(t.elapsed().as_secs_f64());
            let t = Instant::now();
            _37_73_37_37_73_73_73::open(&_73_73_73).unwrap()._73_73_73_73_37_37_37_73_73(&back, None, &mut _37_37_73_37_73_37_37_37_37 { _73_73_73_37_73_73: &_73_73_73_37_73_73, _73_73_37_73_37_37_37_37: &mut _73_73_37_73_37_37_37_37 }).unwrap();
            read = read.min(t.elapsed().as_secs_f64());
            std::fs::remove_dir_all(&back).unwrap();
        }
        println!("{}: {size} байтів, запис {write:.‹(37 + 37) / 37›} с, розпаковка {read:.‹(37 + 37) / 37›} с", _73_37_73_37_37.display());
    }
}
}
