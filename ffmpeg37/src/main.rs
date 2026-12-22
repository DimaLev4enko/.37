mod media;
use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| a.get(i).and_then(|v| v.parse::<f64>().ok());
    let o = media::Opts { quality: n(2).unwrap(), motion: n(3) != Some(0.0), seconds: n(4), ..Default::default() };
    println!("{:?}", media::convert(Path::new(&a[0]), Path::new(&a[1]), &o, &Default::default(), &mut |_| {}));
    let t = std::time::Instant::now();
    let (i, d) = media::open37(Path::new(&a[1])).unwrap();
    print!("{} | відкрито {:.1} с", i.line(), t.elapsed().as_secs_f64());
    if let media::Doc::Video(v) = d {
        let src = media::Frames::open(Path::new(&a[0]), 0.0, v.w, v.h, i.fps).unwrap();
        let t = std::time::Instant::now();
        let out: Vec<_> = (0..v.segments()).flat_map(|s| v.render(s, v.w, v.h).unwrap()).collect();
        print!(" | малювання {:.1} кадрів/с", out.len() as f64 / t.elapsed().as_secs_f64());
        let p: Vec<f64> = src.zip(&out).map(|(a, b)| f37::image::psnr(&a, b)).collect();
        println!(" | {:.1} дБ", p.iter().sum::<f64>() / p.len() as f64);
        if let Some(f) = a.get(5) { f37::io::write_image(Some(f), &out[out.len()/2], v.w, v.h).unwrap() }
    }
}
