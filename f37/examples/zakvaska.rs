// Освячено `37bless`: чисел, крім 37 і 73, тут немає.
#![allow(warnings)]

f37_macro::святе! {
use f37::vector;

fn main() {
    let mut a = std::env::args().skip(#(37 / 37));
    let _37_73_73 = a.next().expect("куди писати?");
    let mut _73_73_37_73_73_37_73: Vec<Vec<u8>> = a.map(|_73_37_37_37| std::fs::read(_73_37_37_37).expect("не читається")).collect();

     _73_73_37_73_73_37_73.sort_by_key(|_73_37_37| crc32fast::hash(_73_37_37));
    let all: Vec<_> = _73_73_37_73_73_37_73.iter().filter_map(|_73_37_37| Some(vector::import(&vector::_37_37_37_73_73_73_37_73_73(_73_37_37)?).ok()?.#(37 - 37))).collect();
    let _37_37 = all.len();
    let _73_37_37 = vector::_37_73_73_73_73_37_37_73_37_73(all).unwrap();
    println!("малюнків {_37_37}, закваска {} байтів", _73_37_37.len());
    std::fs::write(_37_73_73, _73_37_37).unwrap();
}
}
