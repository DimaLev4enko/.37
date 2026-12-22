//! Формат .37: медіа, де у формулах з чисел трапляються лише 37 і 73.
//! Специфікація: `docs/SPEC-37.md`, рішення: `docs/DECISIONS.md`.

pub mod audio;
pub mod consts;
pub mod eval;
pub mod expr;
pub mod fonts;
pub mod header;
pub mod image;
pub mod io;
pub mod pack;
pub mod parse;
pub mod refs;
pub mod typeset;

use expr::{Node, Op, Program};
use header::{FLAG_DATA_CRC, FLAG_PACK, FLAG_ZSTD, Header, Kind};

/// Декодує будь-який підтримуваний .37 у семпли моно + частоту дискретизації.
pub fn decode_pcm(h: &Header, p: &Program) -> Result<(Vec<f32>, u32), Error> {
    match h.kind {
        Kind::Audio => {
            let a = audio::Audio::from_value(&eval::eval_program(p)?)?;
            Ok((audio::synth::render(&a), a.sr))
        }
        Kind::Formula => render_formula(p),
        Kind::Image => Err("це картинка, а не звук".into()),
        k => Err(format!("тип «{}» ще не вмію", k.name()).into()),
    }
}

/// `wave(sr, секунди, y(t))`: y рахується по семплах, t у секундах.
pub fn render_formula(p: &Program) -> Result<(Vec<f32>, u32), Error> {
    let Node::Op(Op::Wave, a) = &p.root else { return Err("корінь формули не wave(...)".into()) };
    let num = |n: &Node| -> Result<f64, Error> {
        match eval::fold(n, &p.pool)? {
            eval::Folded::C(v) => Ok(v),
            _ => Err("sr і тривалість не можуть залежати від t".into()),
        }
    };
    let sr = num(&a[0])?;
    let secs = num(&a[1])?;
    if !(1.0..=1e6).contains(&sr) || !(0.0..=3600.0).contains(&secs) {
        return Err(format!("дивні sr={sr} секунди={secs}").into());
    }
    let y = eval::fold(&a[2], &p.pool)?;
    let n = (sr * secs).round() as usize;
    let out = (0..n).map(|i| y.at(i as f64 / sr) as f32).collect();
    Ok((out, sr.round() as u32))
}

pub type Error = Box<dyn std::error::Error>;

/// Збирає повний файл: заголовок + (zstd) байткод + CRC даних.
pub fn write_file(kind: Kind, codec: u8, prog: &Program) -> Vec<u8> {
    let raw = prog.to_bytes();
    let packed = zstd::encode_all(&raw[..], 19).expect("zstd у пам'ять");
    // Маленькі формули zstd лише роздуває.
    let own = pack::pack(&prog.to_nibbles());
    // Беремо найменше з трьох.
    let (mut data, flags) = [(raw, 0), (packed, FLAG_ZSTD), (own, FLAG_PACK)]
        .into_iter()
        .min_by_key(|q| q.0.len())
        .map(|(d, f)| (d, f | FLAG_DATA_CRC))
        .unwrap();
    data.extend_from_slice(&crc32fast::hash(&data).to_le_bytes());
    let h = Header::new(kind, codec, flags, data.len() as u64);
    let mut out = h.to_bytes().to_vec();
    out.extend_from_slice(&data);
    out
}

/// Читає файл: перевіряє заголовок, CRC, розпаковує і розбирає дерево.
pub fn read_file(bytes: &[u8]) -> Result<(Header, Program), Error> {
    let h = Header::parse(bytes)?;
    match h.kind {
        Kind::Video | Kind::Container => {
            return Err(format!("тип «{}» зарезервовано, ще не вмію", h.kind.name()).into());
        }
        Kind::Audio | Kind::Formula | Kind::Image => {}
    }
    let start = h.header_len as usize;
    let end = start.checked_add(h.data_len as usize).ok_or("завелика довжина даних")?;
    let mut data = bytes.get(start..end).ok_or("файл обрізаний")?;
    if h.flags & FLAG_DATA_CRC != 0 {
        let (body, crc) = data.split_at(data.len().checked_sub(4).ok_or("немає CRC даних")?);
        if crc32fast::hash(body).to_le_bytes() != crc {
            return Err("дані зіпсовані: CRC не збігається".into());
        }
        data = body;
    }
    if h.flags & FLAG_PACK != 0 {
        let nib = pack::unpack(data).ok_or("токени обірвалися")?;
        return Ok((h, Program::from_nibbles(&nib)?));
    }
    let raw = if h.flags & FLAG_ZSTD != 0 { zstd::decode_all(data)? } else { data.to_vec() };
    Ok((h, Program::from_bytes(&raw)?))
}
