// speed ролик ш в кадрів крок
use std::process::{Command, Stdio}; use std::io::Read; use std::time::Instant; use f37::flow::*;
fn main(){ let a: Vec<String> = std::env::args().collect(); let n=|i:usize| a[i].parse::<usize>().unwrap(); let (w,h)=(n(2),n(3));
 let mut c = Command::new("ffmpeg").args(["-v","error","-i",&a[1],"-f","rawvideo","-pix_fmt","rgb24","-"]).stdout(Stdio::piped()).spawn().unwrap(); let mut o=c.stdout.take().unwrap(); let mut b=vec![0u8;w*h*3]; let mut raw=vec![]; while raw.len()<n(4) && o.read_exact(&mut b).is_ok(){raw.push(b.clone())} let _=c.kill();
 let f:Vec<Picture>=raw.iter().map(|r|Picture::from_rgb(r,w,h)).collect();
 let t=Instant::now(); let (p,_)=encode(&f,&vec![(0,0);f.len()],n(5) as i64,true); let e=t.elapsed().as_secs_f64();
 let t=Instant::now(); let s=Segment::read(&p).unwrap(); let r=t.elapsed().as_secs_f64(); let t=Instant::now(); let (mut x,mut i)=(0f64,0); s.draw(w,h,&mut |q|{ let v=q.to_rgb(w,h,w,h); x+=v.iter().zip(&raw[i]).map(|(a,b)|(*a as f64-*b as f64).powi(2)).sum::<f64>(); i+=1; true}).unwrap();
 let k=f.len() as f64; println!("{:.2} КБ {:.2} дБ | запис {:.2} к/с, розпаковка {:.1} к/с, малювання {:.1} к/с", p.len() as f64/1e3, 10.0*(65025.0*k*(w*h*3) as f64/x).log10(), k/e, k/r, k/t.elapsed().as_secs_f64()); }
