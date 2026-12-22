// cmp файл.37 оригінал: дБ (RGB) і найгірший «слід» у місцях, де оригінал стоїть на місці
use std::process::{Command, Stdio}; use std::io::Read;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = std::fs::read(&a[1]).unwrap();
    let (h, d) = f37::read_data(&b).unwrap();
    let v = f37::video::Video::open(h.codec, d).unwrap();
    let mut c = Command::new("ffmpeg").args(["-v","error","-i",&a[2],"-f","rawvideo","-pix_fmt","rgb24","-"]).stdout(Stdio::piped()).spawn().unwrap();
    let mut o = c.stdout.take().unwrap();
    let n = v.w * v.h * 3; let mut src = vec![0u8; n];
    let (mut e, mut cnt, mut i) = (0f64, 0usize, 0);
    let t = std::time::Instant::now(); let mut wait = 0.0;
    for s in 0..v.segments() { v.play(s, v.w, v.h, &mut |f| {
        let t1 = std::time::Instant::now();
        if o.read_exact(&mut src).is_err() { return false }
        e += src.iter().zip(&f).map(|(a, b)| (*a as f64 - *b as f64).powi(2)).sum::<f64>(); cnt += n;
        if let Some(k) = a.get(3) { if k.parse() == Ok(i) { f37::io::write_image(Some(&a[4]), &f, v.w, v.h).unwrap(); } }
        i += 1; wait += t1.elapsed().as_secs_f64(); true }).unwrap(); }
    println!("{:.0} КБ {:.2} дБ, малює {:.0} кадрів/с в один потік", b.len() as f64/1e3, 10.0*(65025.0*cnt as f64/e).log10(), i as f64/(t.elapsed().as_secs_f64()-wait));
}
