//! Формат .37: медіа, де у формулах з чисел трапляються лише 37 і 73.
//! Специфікація: `docs/SPEC-37.md`, рішення: `docs/DECISIONS.md`.

pub mod audio;
pub mod consts;
pub mod eval;
pub mod expr;
pub mod flow;
mod flowpack;
pub mod fonts;
pub mod header;
pub mod image;
pub mod io;
pub mod pack;
pub mod parse;
pub mod refs;
pub mod sins;
pub mod tokens;
pub mod typeset;
pub mod video;

use expr::{Node, Op, Program};
use header::{FLAG_DATA_CRC, FLAG_PACK, FLAG_ZSTD, Header, Kind};

/// Звук однієї доріжки (від 0): семпли (канали вперемішку), канали, частота.
pub fn decode_sound(bytes: &[u8], track: usize) -> Result<(Vec<f32>, usize, u32), Error> {
    let (h, data) = read_data(bytes)?;
    let tracks = match h.kind {
        Kind::Audio => audio::track::read_file(bytes)?,
        Kind::Video => video::Video::open(h.codec, data)?.tracks,
        Kind::Formula => return render_formula(&read_file(bytes)?.1).map(|(x, sr)| (x, 1, sr)),
        _ => return Err("це не звук".into()),
    };
    let t = tracks.get(track).ok_or(format!("доріжки {} нема, усього їх {}", track + 1, tracks.len()))?;
    let a = t.audio()?;
    Ok((audio::synth::render(&a), a.channels, a.sr))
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

/// Збирає повний файл: заголовок + стиснуті токени + CRC даних.
pub fn write_file(kind: Kind, codec: u8, prog: &Program) -> Vec<u8> {
    write_tokens(kind, codec, &prog.to_nibbles())
}

/// Те саме з готових токенів.
pub fn write_tokens(kind: Kind, codec: u8, nib: &[u8]) -> Vec<u8> {
    write_packed(kind, codec, pack::pack(nib))
}

/// Те саме з уже стиснутих блоків `pack`.
pub fn write_packed(kind: Kind, codec: u8, mut data: Vec<u8>) -> Vec<u8> {
    data.extend_from_slice(&crc32fast::hash(&data).to_le_bytes());
    let h = Header::new(kind, codec, FLAG_PACK | FLAG_DATA_CRC, data.len() as u64);
    let mut out = h.to_bytes().to_vec();
    out.extend_from_slice(&data);
    out
}

/// Читає файл і розбирає дерево.
pub fn read_file(bytes: &[u8]) -> Result<(Header, Program), Error> {
    let (h, nib) = read_tokens(bytes)?;
    Ok((h, Program::from_nibbles(&nib)?))
}

/// Перевіряє заголовок і CRC. Повертає ще стиснуті дані.
pub fn read_data(bytes: &[u8]) -> Result<(Header, &[u8]), Error> {
    let h = Header::parse(bytes)?;
    if h.kind == Kind::Container {
        return Err(format!("тип «{}» зарезервовано, ще не вмію", h.kind.name()).into());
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
    Ok((h, data))
}

/// Перевіряє файл і розпаковує токени. Дерево не будується.
pub fn read_tokens(bytes: &[u8]) -> Result<(Header, Vec<u8>), Error> {
    let (h, data) = read_data(bytes)?;
    if h.flags & FLAG_PACK != 0 {
        let nib = pack::unpack(data).ok_or("токени обірвалися")?;
        return Ok((h, nib));
    }
    let raw = if h.flags & FLAG_ZSTD != 0 { zstd::decode_all(data)? } else { data.to_vec() };
    Ok((h, raw.iter().flat_map(|b| [b >> 4, b & 0xF]).collect()))
}
