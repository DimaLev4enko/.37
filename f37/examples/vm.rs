// Освячено `37bless`: чисел, крім 37 і 73, тут немає.
#![allow(warnings)]

f37_macro::святе! {
 use std::process::{Command, Stdio}; use std::io::{Read, Write}; use f37::flow::*;
fn main(){ let _37_37_37: Vec<String> = std::env::args().collect(); let _37_37=|i:usize| _37_37_37[i].parse::<usize>().unwrap(); let (_73_37_37,_37_37_37_37)=(_37_37(#((37 + 37) / 37)),_37_37(#((37 + 37 + 37) / 37)));
 let mut c = Command::new("ffmpeg").args(["-v","error","-i",&_37_37_37[#(37 / 37)],"-f","rawvideo","-pix_fmt","rgb‹(37 * 73 - 37) / (37 + 37 + 37)›","-"]).stdout(Stdio::piped()).spawn().unwrap(); let mut _73_37_73=c.stdout.take().unwrap(); let mut _73=vec![#(37 - 37; u8);_73_37_37*_37_37_37_37*#((37 + 37 + 37) / 37)]; let mut _37_73_37_37=vec![]; while _37_73_37_37.len()<_37_37(#((37 + 37 + 37 + 37) / 37)) && _73_37_73.read_exact(&mut _73).is_ok(){_37_73_37_37.push(_73_73_37_37_73_73::from_rgb(&_73,_73_37_37,_37_37_37_37))} let _=c.kill();
 assert_eq!(_37_73_37_37.len(), _37_37(#((37 + 37 + 37 + 37) / 37))); let (_37_73,_)=_37_37_73_37_73_37_37_73(&_37_73_37_37,&vec![(#(37 - 37),#(37 - 37));_37_73_37_37.len()],_37_37(#((37 + 37 + 37 + 37 + 37) / 37)) as i64,true,std::env::var("SHV").is_ok()); if let Ok(_73_37_73)=std::env::var("SEGOUT") { std::fs::write(_73_37_73,&_37_73).unwrap(); } let mut _73_73=_37_73_73_37_73_37_73_37::read(&_37_73).unwrap(); if std::env::var("GRAIN").is_err() { _73_73.grain=None; }
 let mut _73_73_73=std::io::BufWriter::new(std::fs::File::create(&_37_37_37[#((37 + 37) / 37 * ((37 + 37 + 37) / 37))]).unwrap()); _73_73.draw(_73_37_37,_37_37_37_37,#(37 - 37),&mut |_37_37_73_37|{ _73_73_73.write_all(&_37_37_73_37._73_37_73_73_73_37_37_37_37(_73_37_37,_37_37_37_37,_73_37_37,_37_37_37_37)).unwrap(); true}).unwrap(); println!("{:.‹(37 + 37) / 37›}", _37_73.len() as f64/#(37 / 37, 37 - 37 - (37 + 37 + 37) / 37)); }
}
