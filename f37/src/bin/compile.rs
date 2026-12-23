//! 37c - компілятор .37. Число, що не 37 і не 73, - великий гріх, і файл не збереться.

use f37::consts::ConstCompiler;
use f37::expr::{Node, Op, Program};
use f37::header::{CODEC_AUDIO_SMS, CODEC_FORMULA_WAVE, CODEC_IMAGE_COS, Kind};
use f37::sins::{self, Sin};
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
37c ФАЙЛ [ВИХІД.37]            зібрати .37 з тексту формули; готовий .37 або будь-який інший файл - перевірити на гріхи
37c ФАЙЛ ВИХІД.37 --покаяння   самому переписати кожне чуже число через 37 і 73

У тексті: y(t) з 37, 73, t, + - · / ^ √ ! sin cos arccos arctan exp ln floor mod, π; або вся формула
wave(...), image(...), audio(...), як її друкує `37show ФАЙЛ.37 --full`. Після # - коментар (гріхи рахуються і там).

Вихід: 37 - знайдено гріх, 73 - формула безгрішна, але з помилкою.";

/// Стільки гріхів показуємо, решту лише рахуємо.
const SHOWN: usize = 7;

struct Paint(bool);
impl Paint {
    fn on(&self, code: &str, s: impl std::fmt::Display) -> String {
        if self.0 { format!("\x1b[{code}m{s}\x1b[0m") } else { s.to_string() }
    }
    fn red(&self, s: impl std::fmt::Display) -> String {
        self.on("1;31", s)
    }
    fn gold(&self, s: impl std::fmt::Display) -> String {
        self.on("1;33", s)
    }
}

fn main() -> ExitCode {
    let p = Paint(std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none());
    let (flags, files): (Vec<String>, Vec<String>) = std::env::args().skip(1).partition(|a| a.starts_with("--") || a == "-h");
    let repent = flags.iter().any(|f| f == "--покаяння");
    if files.is_empty() || files.len() > 2 || flags.iter().any(|f| f != "--покаяння") {
        println!("{USAGE}");
        return ExitCode::from(if flags.iter().any(|f| f == "-h" || f == "--help") { 0 } else { 73 });
    }
    let done = match std::fs::read(&files[0]) {
        Err(e) => Err(format!("{}: {e}", files[0])),
        Ok(b) if b.starts_with(b"\x25I37") => check(&files[0], &b, &p),
        Ok(b) => match String::from_utf8(b) {
            Ok(t) if !t.contains('\0') => compile(&files, &t, repent, &p),
            Ok(t) => Ok(foreign(&files[0], t.as_bytes(), &p)),
            Err(e) => Ok(foreign(&files[0], e.as_bytes(), &p)),
        },
    };
    match done {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(37),
        Err(e) => {
            eprintln!("{} {e}", p.red("помилка (не гріх):"));
            ExitCode::from(73)
        }
    }
}

/// Готовий .37: чужих чисел у ньому бути не може, але довіряй і перевіряй.
fn check(name: &str, bytes: &[u8], p: &Paint) -> Result<bool, String> {
    let (_, prog) = f37::read_file(bytes).map_err(|e| format!("{name}: {e}"))?;
    let text = prog.to_string();
    let found = sins::find(&text);
    if !found.is_empty() {
        shout(name, &text, &found, p);
        return Ok(false);
    }
    let (a, b) = (text.matches("37").count(), text.matches("73").count());
    eprintln!("{} {name}: 37 - {a} разів, 73 - {b}, інших чисел 0", p.gold("✦ БЕЗГРІШНИЙ"));
    Ok(true)
}

/// Не .37 і не текст: mp4, png та інша єресь.
fn foreign(name: &str, bytes: &[u8], p: &Paint) -> bool {
    let holy = bytes.iter().filter(|b| matches!(b, 37 | 73)).count();
    eprintln!("{}", p.red("✝ ЦЕЙ ФАЙЛ МАЄ В СОБІ ВЕЛИКИЙ ГРІХ ✝"));
    eprintln!("  {name}: це взагалі не .37");
    eprintln!("  байтів {}, з них праведних (37 або 73) лише {holy}, грішних {}", bytes.len(), bytes.len() - holy);
    eprintln!("  {} ffmpeg37 -i '{name}'", p.gold("спокута:"));
    false
}

fn compile(files: &[String], source: &str, repent: bool, p: &Paint) -> Result<bool, String> {
    let name = &files[0];
    let mut cc = ConstCompiler::default();
    let mut text = source.to_string();
    let found = sins::find(source);
    if !found.is_empty() {
        shout(name, source, &found, p);
        if !repent {
            eprintln!("{} Покайся або додай --покаяння", p.red("НЕ ЗІБРАНО."));
            return Ok(false);
        }
        // Коментарі у файл не йдуть, тож каятись треба лише за формулу.
        let Some(clean) = sins::absolve(&code(source), &mut cc) else {
            eprintln!("{} Є гріх, якого не відпустити: перепиши його сам", p.red("НЕ ЗІБРАНО."));
            return Ok(false);
        };
        text = clean;
        eprintln!("{} гріхи відпущено, формула переписана:\n  {}", p.gold("✦"), text.trim());
    }
    let node = f37::parse::parse(&code(&text)).map_err(|e| format!("{name}: {e}"))?;
    let (kind, codec, root) = match node {
        Node::Op(Op::Wave, _) => (Kind::Formula, CODEC_FORMULA_WAVE, node),
        Node::Op(Op::Image, _) => (Kind::Image, CODEC_IMAGE_COS, node),
        Node::Op(Op::Audio, _) | Node::List(_) => (Kind::Audio, CODEC_AUDIO_SMS, node),
        Node::Op(Op::Video, _) => return Err("відео з тексту не збираю, його робить ffmpeg37".into()),
        y => (Kind::Formula, CODEC_FORMULA_WAVE, Node::op(Op::Wave, vec![cc.int(48000), cc.int(3), y])),
    };
    let prog = Program { pool: vec![], root };
    let bytes = f37::write_file(kind, codec, &prog);
    // Формула може бути безгрішною, але безглуздою: пробуємо прочитати те, що вийшло.
    match kind {
        Kind::Formula => f37::render_formula(&prog).map(drop),
        Kind::Image => f37::eval::eval_program(&prog).and_then(|v| f37::image::Image::from_value(&v)).map(drop).map_err(Into::into),
        _ => f37::decode_sound(&bytes, 0).map(drop),
    }
    .map_err(|e| format!("{name}: {e}"))?;
    let out = files.get(1).map_or_else(|| PathBuf::from(name).with_extension("37"), PathBuf::from);
    if out == PathBuf::from(name) {
        return Err("вихід збігається з входом".into());
    }
    std::fs::write(&out, &bytes).map_err(|e| format!("{}: {e}", out.display()))?;
    eprintln!("{} {name} -> {}: {}, {} байт", p.gold("✦ БЕЗГРІШНО"), out.display(), kind.name(), bytes.len());
    Ok(true)
}

/// Без коментарів; рядки лишаються на місцях.
fn code(t: &str) -> String {
    t.lines().map(|l| l.split('#').next().unwrap()).collect::<Vec<_>>().join("\n")
}

fn shout(name: &str, text: &str, found: &[Sin], p: &Paint) {
    const CRIES: [&str; 5] = ["ГРІХ", "ЄРЕСЬ", "БОГОХУЛЬСТВО", "ГАНЬБА", "СКВЕРНА"];
    eprintln!("{}\n", p.red("✝ ЦЕЙ ФАЙЛ МАЄ В СОБІ ВЕЛИКИЙ ГРІХ ✝"));
    let mut cc = ConstCompiler::default();
    for (i, s) in found.iter().take(SHOWN).enumerate() {
        let word = &text[s.at.clone()];
        let line: Vec<char> = text.lines().nth(s.line - 1).unwrap_or("").chars().collect();
        // Довгий рядок показуємо лише навколо гріха.
        let from = (s.col - 1).saturating_sub(40);
        let part: String = line[from..line.len().min(s.col + 40)].iter().map(|c| if *c == '\t' { ' ' } else { *c }).collect();
        let pad = " ".repeat(s.line.to_string().len());
        eprintln!("{}: число {word} - не 37 і не 73", p.red(CRIES[i % CRIES.len()]));
        eprintln!("{pad}--> {name}:{}:{}", s.line, s.col);
        eprintln!("{} | {part}", s.line);
        eprintln!("{pad} | {}{}", " ".repeat(s.col - 1 - from), p.red("^".repeat(word.chars().count())));
        match sins::penance(word, &mut cc) {
            Some(e) => eprintln!("{pad} = {} {word} = {e}\n", p.gold("спокута:")),
            None => eprintln!("{pad} = {} такому прощення нема\n", p.gold("спокута:")),
        }
    }
    if found.len() > SHOWN {
        eprintln!("... і ще {} гріхів", found.len() - SHOWN);
    }
    eprintln!("Усього гріхів: {}.", found.len());
}
