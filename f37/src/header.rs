//! Заголовок .37 - рівно 37 байт.

use std::fmt;

pub const HEADER_LEN: usize = 37;
/// 37, 73, "37", \r\n, ^Z, \n - пастка для битих переводів рядка, як у PNG.
pub const MAGIC: [u8; 8] = [0x25, 0x49, 0x33, 0x37, 0x0D, 0x0A, 0x1A, 0x0A];
/// «73 37» дзеркально.
pub const TAIL: [u8; 2] = [0x49, 0x25];

/// Тип вмісту (байт 8). Значення теж з 37 і 73.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// 37
    Audio,
    /// 73
    Image,
    /// 37 + 73 = 110
    Formula,
    /// 73 - 37 = 36
    Video,
    /// 37 · 73 mod (73 + 73 + 73 + 37) = 141
    Container,
}

impl Kind {
    pub const fn byte(self) -> u8 {
        match self {
            Kind::Audio => 37,
            Kind::Image => 73,
            Kind::Formula => 37 + 73,
            Kind::Video => 73 - 37,
            Kind::Container => (37u32 * 73 % 256) as u8,
        }
    }

    pub fn from_byte(b: u8) -> Option<Kind> {
        [Kind::Audio, Kind::Image, Kind::Formula, Kind::Video, Kind::Container]
            .into_iter()
            .find(|k| k.byte() == b)
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Audio => "аудіо",
            Kind::Image => "картинка",
            Kind::Formula => "формула",
            Kind::Video => "відео",
            Kind::Container => "контейнер",
        }
    }
}

/// Кодек аудіо v0: синуси + шум.
pub const CODEC_AUDIO_SMS: u8 = 37;
/// Формула y(t), що рендериться у звук.
pub const CODEC_FORMULA_WAVE: u8 = 37;

/// Картинка: косинусні хвилі через усе фото.
pub const CODEC_IMAGE_COS: u8 = 37;
/// Відео: ті самі хвилі, ще й у часі.
pub const CODEC_VIDEO_COS: u8 = 37;
/// Відео: попередній кадр, що рухається, + хвилі.
pub const CODEC_VIDEO_FLOW: u8 = 73;

pub const VERSION: [u8; 2] = [0, 1];

/// Payload стиснутий zstd.
pub const FLAG_ZSTD: u16 = 1 << 0;
/// Останні 4 байти даних - CRC32 решти даних.
pub const FLAG_DATA_CRC: u16 = 1 << 1;
/// Payload - токени, стиснуті нашим `pack` (замість zstd).
pub const FLAG_PACK: u16 = 1 << 2;

/// Сирий заголовок. Лише байтові масиви, тож `repr(C)` без вирівнювання = рівно 37 байт.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHeader {
    pub magic: [u8; 8],
    pub kind: u8,
    pub codec: u8,
    pub version: [u8; 2],
    pub flags: [u8; 2],
    pub header_len: [u8; 4],
    pub data_len: [u8; 8],
    pub reserved: [u8; 5],
    pub crc: [u8; 4],
    pub tail: [u8; 2],
}

const _: () = assert!(std::mem::size_of::<RawHeader>() == HEADER_LEN);
const _: () = assert!(std::mem::align_of::<RawHeader>() == 1);

impl RawHeader {
    pub fn to_bytes(self) -> [u8; HEADER_LEN] {
        // SAFETY: структура з одних u8-масивів, розмір перевірено вище.
        unsafe { std::mem::transmute(self) }
    }

    pub fn from_bytes(b: [u8; HEADER_LEN]) -> Self {
        // SAFETY: будь-які байти - валідний RawHeader.
        unsafe { std::mem::transmute(b) }
    }
}

/// Розібраний і перевірений заголовок.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub kind: Kind,
    pub codec: u8,
    pub version: [u8; 2],
    pub flags: u16,
    pub header_len: u32,
    pub data_len: u64,
}

#[derive(Debug)]
pub enum HeaderError {
    Short,
    Magic,
    Tail,
    Crc,
    UnknownKind(u8),
    BadHeaderLen(u32),
}

impl fmt::Display for HeaderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            HeaderError::Short => write!(f, "файл коротший за 37 байт"),
            HeaderError::Magic => write!(f, "це не .37: неправильна сигнатура"),
            HeaderError::Tail => write!(f, "зіпсований заголовок: немає закривашки 73 37"),
            HeaderError::Crc => write!(f, "зіпсований заголовок: CRC не збігається"),
            HeaderError::UnknownKind(b) => write!(f, "невідомий тип {b}"),
            HeaderError::BadHeaderLen(n) => write!(f, "дивна довжина заголовка {n}"),
        }
    }
}

impl std::error::Error for HeaderError {}

impl Header {
    pub fn new(kind: Kind, codec: u8, flags: u16, data_len: u64) -> Self {
        Header { kind, codec, version: VERSION, flags, header_len: HEADER_LEN as u32, data_len }
    }

    pub fn to_bytes(&self) -> [u8; HEADER_LEN] {
        let mut raw = RawHeader {
            magic: MAGIC,
            kind: self.kind.byte(),
            codec: self.codec,
            version: self.version,
            flags: self.flags.to_le_bytes(),
            header_len: self.header_len.to_le_bytes(),
            data_len: self.data_len.to_le_bytes(),
            reserved: [0; 5],
            crc: [0; 4],
            tail: TAIL,
        };
        let crc = crc32fast::hash(&raw.to_bytes()[..31]);
        raw.crc = crc.to_le_bytes();
        raw.to_bytes()
    }

    pub fn parse(bytes: &[u8]) -> Result<Header, HeaderError> {
        let b: [u8; HEADER_LEN] = bytes.get(..HEADER_LEN).ok_or(HeaderError::Short)?.try_into().unwrap();
        let raw = RawHeader::from_bytes(b);
        if raw.magic != MAGIC {
            return Err(HeaderError::Magic);
        }
        if raw.tail != TAIL {
            return Err(HeaderError::Tail);
        }
        if crc32fast::hash(&b[..31]).to_le_bytes() != raw.crc {
            return Err(HeaderError::Crc);
        }
        let kind = Kind::from_byte(raw.kind).ok_or(HeaderError::UnknownKind(raw.kind))?;
        let header_len = u32::from_le_bytes(raw.header_len);
        if (header_len as usize) < HEADER_LEN {
            return Err(HeaderError::BadHeaderLen(header_len));
        }
        Ok(Header {
            kind,
            codec: raw.codec,
            version: raw.version,
            flags: u16::from_le_bytes(raw.flags),
            header_len,
            data_len: u64::from_le_bytes(raw.data_len),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let h = Header::new(Kind::Audio, CODEC_AUDIO_SMS, FLAG_ZSTD, 12345);
        let b = h.to_bytes();
        assert_eq!(b.len(), 37);
        assert_eq!(&b[..8], &MAGIC);
        assert_eq!(b[8], 37);
        assert_eq!(&b[35..], &[0x49, 0x25]);
        assert_eq!(Header::parse(&b).unwrap(), h);
        let mut bad = b;
        bad[20] ^= 1;
        assert!(matches!(Header::parse(&bad), Err(HeaderError::Crc)));
    }

    #[test]
    fn kinds() {
        assert_eq!(Kind::Formula.byte(), 110);
        assert_eq!(Kind::Video.byte(), 36);
        assert_eq!(Kind::Container.byte(), 141);
    }
}
