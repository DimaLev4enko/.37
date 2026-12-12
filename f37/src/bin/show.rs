//! 37show - заголовок і формула всередині .37

const USAGE: &str = "37show ФАЙЛ.37 [--full]";

fn main() {
    if let Err(e) = run() {
        eprintln!("37show: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), f37::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let full = args.iter().any(|a| a == "--full");
    let input = args.iter().find(|a| !a.starts_with("--")).ok_or(USAGE)?;
    let bytes = std::fs::read(input)?;
    let (h, prog) = f37::read_file(&bytes)?;
    println!(
        "{input}: .37 v{}.{}, тип «{}», кодек {}, {} байт даних, {} токенів, пул {}",
        h.version[0],
        h.version[1],
        h.kind.name(),
        h.codec,
        h.data_len,
        prog.to_nibbles().len(),
        prog.pool.len()
    );
    let text = prog.to_string();
    let bad = text.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty() && *s != "37" && *s != "73").count();
    println!("чисел, крім 37 і 73: {bad}");
    if full || text.chars().count() <= 3000 {
        println!("{text}");
    } else {
        let head: String = text.chars().take(3000).collect();
        println!("{head}\n… ще {} символів (--full)", text.chars().count() - 3000);
    }
    Ok(())
}
