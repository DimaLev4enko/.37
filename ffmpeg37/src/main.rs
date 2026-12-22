//! ffmpeg37 - відкриває все, перетворює тільки у .37.

mod gui;
mod job;
mod media;
mod player;
mod tui;

use f37::Error;
use media::Opts;
use std::path::PathBuf;

const USAGE: &str = "\
ffmpeg37 - відкриває відео, фото, звук і .37, а перетворює тільки у .37

  ffmpeg37 [ФАЙЛ]                     вікно
  ffmpeg37 tui [ТЕКА або ФАЙЛ]        у терміналі
  ffmpeg37 info ФАЙЛ...               що це за файл
  ffmpeg37 -i ФАЙЛ [-i ФАЙЛ...] [ВИХІД.37]
      -q 1..100       якість (фото 75, відео 50)
      --height N      зменшити відео до N рядків
      -t СЕКУНДИ      лише початок
      --no-motion     не ловити рух камери
      -y              перезаписати вихідний файл

З .37 в інші формати не можна: .37 ідеальний.";

fn main() {
    if let Err(e) = run() {
        eprintln!("ffmpeg37: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{USAGE}");
            return Ok(());
        }
        Some("tui") => return tui::run(args.get(1).map_or(".".into(), PathBuf::from)),
        Some("info") => {
            for f in &args[1..] {
                println!("{f}: {}", media::open(f.as_ref())?.0.line());
            }
            return Ok(());
        }
        _ => {}
    }
    let (mut inputs, mut out, mut o, mut force) = (vec![], None, Opts::default(), false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or(format!("{a}: немає значення"));
        let num = |v: &String| v.parse::<f64>().map_err(|_| format!("{a}: «{v}» не число"));
        match a.as_str() {
            "-i" => inputs.push(PathBuf::from(val()?)),
            "-q" => o.quality = Some(num(val()?)?),
            "--height" => o.height = num(val()?)?.max(16.0) as usize,
            "-t" => o.seconds = Some(num(val()?)?),
            "--no-motion" => o.motion = false,
            "-y" => force = true,
            _ if a.starts_with('-') => return Err(format!("не знаю «{a}»\n\n{USAGE}").into()),
            _ if out.is_none() => out = Some(PathBuf::from(a)),
            _ => return Err(format!("зайве «{a}»: вхідні файли пишуться через -i").into()),
        }
    }
    if inputs.is_empty() {
        return gui::run(out);
    }
    if out.is_some() && inputs.len() > 1 {
        return Err("кілька файлів - без імені виходу, кожен ляже поруч зі своїм".into());
    }
    if o.quality.is_some_and(|q| !(1.0..=100.0).contains(&q)) {
        return Err("якість - від 1 до 100".into());
    }
    let mut failed = 0;
    for i in &inputs {
        let to = out.clone().unwrap_or_else(|| media::default_out(i));
        if to.exists() && !force {
            return Err(format!("{} уже є (перезаписати: -y)", to.display()).into());
        }
        let r = media::convert(i, &to, &o, &Default::default(), &mut |p| eprint!("\r{}: {:3.0}% ", to.display(), p * 100.0));
        match r {
            Ok(s) => eprintln!("\r{}: {s}", to.display()),
            Err(e) => {
                failed += 1;
                eprintln!("\r{}: {e}", i.display());
            }
        }
    }
    if failed > 0 { Err(format!("не вийшло файлів: {failed}").into()) } else { Ok(()) }
}
