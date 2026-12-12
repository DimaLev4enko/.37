//! 37dec - .37 -> звук. Без -o пише WAV у stdout: `37dec x.37 | mpv -`

const USAGE: &str = "37dec ФАЙЛ.37 [-o ВИХІД.wav] [--raw]   (--raw: s16le моно без заголовка)";

fn main() {
    if let Err(e) = run() {
        eprintln!("37dec: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), f37::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut input, mut out, mut raw) = (None, None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" => out = Some(it.next().ok_or(USAGE)?.clone()),
            "--raw" => raw = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => input = Some(a.clone()),
        }
    }
    let input = input.ok_or(USAGE)?;
    let (h, prog) = f37::read_file(&std::fs::read(&input)?)?;
    let (pcm, sr) = f37::decode_pcm(&h, &prog)?;
    let w: Box<dyn std::io::Write> = match &out {
        Some(p) => Box::new(std::io::BufWriter::new(std::fs::File::create(p)?)),
        None => Box::new(std::io::BufWriter::new(std::io::stdout().lock())),
    };
    if raw {
        f37::io::write_raw(w, &pcm)?;
    } else {
        f37::io::write_wav(w, &pcm, sr)?;
    }
    if out.is_some() || raw {
        eprintln!("{input}: {:.1} с, {sr} Гц", pcm.len() as f64 / sr as f64);
    }
    Ok(())
}
