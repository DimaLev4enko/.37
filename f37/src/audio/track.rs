//! Звукові доріжки: `track([назва], [мова], audio(...))`, скільки завгодно в одному файлі.
//!
//! Кожна доріжка - дві окремі частини `pack`: коротка шапка з назвою і сам звук. Тому список доріжок
//! видно одразу, звук читається лише коли треба, а додати чи прибрати доріжку можна, не чіпаючи решти.
//! Перша доріжка - основна.

use super::synth::Synth;
use super::{Audio, AudioConsts};
use crate::Error;
use crate::eval::{Value, eval_const};
use crate::expr::{Op, T_END, T_LIST};
use crate::header::{CODEC_AUDIO_SMS, Kind};
use crate::pack;
use crate::tokens::{self, Writer};

#[derive(Clone)]
enum Body {
    /// Частина `pack` з `audio(...)`.
    Packed(Vec<u8>),
    Ready(Box<Audio>),
}

#[derive(Clone)]
pub struct Track {
    pub name: String,
    /// Код мови, як у відеофайлах: ukr, eng...
    pub lang: String,
    body: Body,
}

const EMPTY: [u8; 2] = [T_LIST, T_END];

fn eval(before: &[u8], part: &[u8], after: &[u8]) -> Result<Value, Error> {
    let nib = pack::unpack(part).ok_or("доріжка зіпсована")?;
    Ok(tokens::eval(&[before, &nib, after].concat())?)
}

fn text(v: &Value) -> Result<String, Error> {
    Ok(v.nums()?.into_iter().map(|c| char::from_u32(c as u32).unwrap_or('?')).collect())
}

impl Track {
    /// Одразу стискає звук.
    pub fn new(name: &str, lang: &str, audio: &Audio) -> Track {
        let mut o = Writer::default();
        audio.write(&mut o, &AudioConsts::default());
        Track { name: name.into(), lang: lang.into(), body: Body::Packed(pack::pack(&o.out)) }
    }

    pub fn audio(&self) -> Result<Audio, Error> {
        match &self.body {
            Body::Ready(a) => Ok((**a).clone()),
            Body::Packed(b) => Ok(Audio::from_value(&eval(&EMPTY, b, &[])?)?),
        }
    }
    pub fn synth(&self) -> Result<Synth, Error> {
        Ok(Synth::new(self.audio()?))
    }

    /// «Дубляж, ukr» або «Доріжка 2».
    pub fn title(&self, number: usize) -> String {
        title(&self.name, &self.lang, number)
    }

    fn from_audio(audio: Audio) -> Track {
        Track { name: String::new(), lang: String::new(), body: Body::Ready(Box::new(audio)) }
    }

    fn parts(&self) -> Result<Vec<u8>, Error> {
        let mut o = Writer::default();
        o.op(Op::Track);
        for s in [&self.name, &self.lang] {
            o.open();
            s.chars().for_each(|c| o.int(c as i64));
            o.close();
        }
        let mut data = pack::pack(&o.out);
        match &self.body {
            Body::Packed(b) => data.extend(b),
            // Старий файл: числа ті самі, лише без спільного пулу.
            Body::Ready(a) => {
                let c = AudioConsts::default();
                if [a.lam_a, a.beta, a.lam_f] != [&c.lam_a, &c.beta, &c.lam_f].map(eval_const) {
                    return Err("у доріжки незвична сітка, переписати її не вмію".into());
                }
                let Body::Packed(b) = Track::new("", "", a).body else { unreachable!() };
                data.extend(b);
            }
        }
        Ok(data)
    }
}

pub fn title(name: &str, lang: &str, number: usize) -> String {
    match (name, lang) {
        ("", "") => format!("Доріжка {number}"),
        ("", l) => format!("Доріжка {number}, {l}"),
        (n, "") => n.into(),
        (n, l) => format!("{n}, {l}"),
    }
}

/// `before` + `[` доріжки `]`, готові частини.
pub(crate) fn write_list(before: &[u8], tracks: &[Track]) -> Result<Vec<u8>, Error> {
    let mut data = pack::pack(&[before, &[T_LIST]].concat());
    for t in tracks {
        data.extend(t.parts()?);
    }
    data.extend(pack::pack(&[T_END]));
    Ok(data)
}

/// Доріжки з частин між `[` і `]`.
pub(crate) fn read_list(data: &[u8], parts: &[std::ops::Range<usize>]) -> Result<Vec<Track>, Error> {
    if parts.len() % 2 != 0 {
        return Err("список доріжок обірваний".into());
    }
    let read = |p: &[std::ops::Range<usize>]| {
        let v = eval(&EMPTY, &data[p[0].clone()], &EMPTY)?;
        let Value::Tagged(Op::Track, a) = &v else { return Err("це не доріжка".into()) };
        Ok(Track { name: text(&a[0])?, lang: text(&a[1])?, body: Body::Packed(data[p[1].clone()].to_vec()) })
    };
    parts.chunks(2).map(read).collect()
}

/// Старий запис: просто `audio(...)` або порожній список.
pub(crate) fn from_value(v: &Value) -> Result<Vec<Track>, Error> {
    match v {
        Value::List(l) if l.is_empty() => Ok(vec![]),
        v => Ok(vec![Track::from_audio(Audio::from_value(v)?)]),
    }
}

/// Готовий звуковий файл.
pub fn write_file(tracks: &[Track]) -> Result<Vec<u8>, Error> {
    Ok(crate::write_packed(Kind::Audio, CODEC_AUDIO_SMS, write_list(&EMPTY, tracks)?))
}

/// Доріжки звукового файлу, нового чи старого.
pub fn read_file(bytes: &[u8]) -> Result<Vec<Track>, Error> {
    let (h, data) = crate::read_data(bytes)?;
    if h.kind != Kind::Audio {
        return Err("це не звук".into());
    }
    if h.flags & crate::header::FLAG_PACK != 0 {
        let parts = pack::parts(data).ok_or("блоки обірвані")?;
        if let [_, tracks @ .., _] = &parts[..] {
            return read_list(data, tracks);
        }
    }
    from_value(&tokens::eval(&crate::read_tokens(bytes)?.1)?)
}

#[cfg(test)]
mod tests {
    use super::super::analysis;
    use super::*;

    const SR: u32 = 48000;

    fn tone(f: f64, secs: f64, gains: &[f64]) -> Vec<f32> {
        let y = |i: usize| (i as f64 * f * std::f64::consts::TAU / SR as f64).sin();
        (0..(secs * SR as f64) as usize).flat_map(|i| gains.iter().map(move |g| (g * y(i)) as f32)).collect()
    }
    fn coded(x: &[f32], ch: usize) -> Audio {
        analysis::analyze(x, ch, SR, &Default::default(), &AudioConsts::default())
    }
    fn rms(x: &[f32], ch: usize, c: usize) -> f64 {
        let v: Vec<f64> = x.chunks(ch).map(|s| s[c] as f64).collect();
        let v = &v[v.len() / 4..v.len() * 3 / 4];
        (v.iter().map(|x| x * x).sum::<f64>() / v.len() as f64).sqrt()
    }

    #[test]
    fn channels_keep_their_places() {
        // Два тони в різних боках, а третій - однаково в протифазі: при зведенні в моно він би зник.
        let mix: Vec<f32> = tone(440.0, 1.0, &[0.4, 0.1])
            .iter()
            .zip(tone(1500.0, 1.0, &[0.0, 0.3]))
            .zip(tone(3000.0, 1.0, &[0.2, -0.2]))
            .map(|((a, b), c)| a + b + c)
            .collect();
        let y = super::super::synth::render(&coded(&mix, 2));
        for c in 0..2 {
            let db = 20.0 * (rms(&y, 2, c) / rms(&mix, 2, c)).log10();
            assert!(db.abs() < 1.2, "канал {c}: {db:.2} дБ");
        }
    }

    #[test]
    fn six_channels_and_false_stereo() {
        let y = coded(&tone(500.0, 0.6, &[0.0, 0.0, 0.5, 0.0, 0.0, 0.1]), 6);
        assert_eq!(y.channels, 6);
        let y = super::super::synth::render(&y);
        let r: Vec<f64> = (0..6).map(|c| rms(&y, 6, c)).collect();
        assert!(r[2] > 0.3 && r[5] > 0.05 && r[5] < 0.1 && r[0] < 1e-3, "{r:?}");
        let same = coded(&tone(500.0, 0.6, &[0.5, 0.5]), 2);
        assert_eq!(same.channels, 1);
        let k = rms(&super::super::synth::render(&same), 1, 0) / (0.5 / 2f64.sqrt());
        assert!((k - 1.0).abs() < 0.1, "{k}");
    }

    #[test]
    fn any_block_equals_whole() {
        let s = coded(&tone(700.0, 1.0, &[0.5, 0.2]), 2);
        let (all, s) = (super::super::synth::render(&s), Synth::new(s));
        assert_eq!(all.len(), s.len * 2);
        for (from, n) in [(0, 100), (511, 1027), (30000, 5000), (s.len - 10, 500)] {
            let b = s.block(from, n);
            assert_eq!(b, all[from * 2..from * 2 + b.len()], "від {from}");
        }
        assert!(s.block(s.len, 10).is_empty());
    }

    #[test]
    fn file_with_many_tracks() {
        let tracks: Vec<Track> = (0..37)
            .map(|i| Track::new(&format!("Дубляж №{i} 🎬"), "ukr", &coded(&tone(300.0 + 20.0 * i as f64, 0.2, &[0.5]), 1)))
            .collect();
        let bytes = write_file(&tracks).unwrap();
        let back = read_file(&bytes).unwrap();
        assert_eq!(back.len(), 37);
        assert_eq!((back[36].name.as_str(), back[36].lang.as_str()), ("Дубляж №36 🎬", "ukr"));
        let f = |t: &Track| super::super::synth::render(&t.audio().unwrap());
        assert_eq!(f(&back[20]), f(&tracks[20]));
        // Увесь файл - одна правильна формула, і в ній лише 37 і 73.
        let text = crate::read_file(&bytes).unwrap().1.to_string();
        assert!(text.contains("track("));
        assert!(text.split(|c: char| !c.is_ascii_digit()).all(|s| matches!(s, "" | "37" | "73")));
        // Обірваний файл - помилка, а не паніка.
        assert!(read_file(&bytes[..bytes.len() - 9]).is_err());
    }
}
