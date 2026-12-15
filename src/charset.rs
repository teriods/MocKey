//! Các bảng mã tiếng Việt và chuyển đổi qua lại.
//!
//! Bảng mã 8 bit (TCVN3, VNI, ...) có hai dạng: byte thật trong tệp, và "dạng chữ" là
//! cách Windows hiển thị các byte đó theo CP1252 (ví dụ "Vieät"). Bàn phím và clipboard
//! dùng dạng chữ.

use crate::vchar::{all_accented, to_lower, Mark, Tone, VChar};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Charset {
    Unicode,
    Tcvn3,
    VniWin,
    Viqr,
    Compound,
    Cp1258,
    Viscii,
    Utf8Literal,
    NcrDec,
    NcrHex,
    CString,
}

impl Charset {
    pub const ALL: [Charset; 11] = [
        Charset::Unicode,
        Charset::Tcvn3,
        Charset::VniWin,
        Charset::Viqr,
        Charset::Compound,
        Charset::Cp1258,
        Charset::Viscii,
        Charset::Utf8Literal,
        Charset::NcrDec,
        Charset::NcrHex,
        Charset::CString,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Charset::Unicode => "Unicode (dựng sẵn)",
            Charset::Tcvn3 => "TCVN3 (ABC)",
            Charset::VniWin => "VNI Windows",
            Charset::Viqr => "VIQR",
            Charset::Compound => "Unicode tổ hợp",
            Charset::Cp1258 => "Vietnamese CP1258",
            Charset::Viscii => "VISCII",
            Charset::Utf8Literal => "UTF-8 literal",
            Charset::NcrDec => "NCR thập phân: &#7879;",
            Charset::NcrHex => "NCR thập lục: &#x1EC7;",
            Charset::CString => "Chuỗi C: \\u1EC7",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Charset::Unicode => "unicode",
            Charset::Tcvn3 => "tcvn3",
            Charset::VniWin => "vni",
            Charset::Viqr => "viqr",
            Charset::Compound => "compound",
            Charset::Cp1258 => "cp1258",
            Charset::Viscii => "viscii",
            Charset::Utf8Literal => "utf8",
            Charset::NcrDec => "ncr-dec",
            Charset::NcrHex => "ncr-hex",
            Charset::CString => "cstring",
        }
    }

    pub fn from_id(id: &str) -> Option<Charset> {
        Charset::ALL.into_iter().find(|c| c.id() == id)
    }

    fn is_8bit(self) -> bool {
        matches!(self, Charset::Tcvn3 | Charset::VniWin | Charset::Cp1258 | Charset::Viscii)
    }
}

// Thứ tự cột: không dấu, sắc, huyền, hỏi, ngã, nặng. Số 0 = dùng chữ ASCII.
type Row = (char, Mark, [u8; 6]);

const TCVN3: [Row; 12] = [
    ('a', Mark::None, [0, 0xB8, 0xB5, 0xB6, 0xB7, 0xB9]),
    ('a', Mark::Breve, [0xA8, 0xBE, 0xBB, 0xBC, 0xBD, 0xC6]),
    ('a', Mark::Hat, [0xA9, 0xCA, 0xC7, 0xC8, 0xC9, 0xCB]),
    ('e', Mark::None, [0, 0xD0, 0xCC, 0xCE, 0xCF, 0xD1]),
    ('e', Mark::Hat, [0xAA, 0xD5, 0xD2, 0xD3, 0xD4, 0xD6]),
    ('i', Mark::None, [0, 0xDD, 0xD7, 0xD8, 0xDC, 0xDE]),
    ('o', Mark::None, [0, 0xE3, 0xDF, 0xE1, 0xE2, 0xE4]),
    ('o', Mark::Hat, [0xAB, 0xE8, 0xE5, 0xE6, 0xE7, 0xE9]),
    ('o', Mark::Horn, [0xAC, 0xED, 0xEA, 0xEB, 0xEC, 0xEE]),
    ('u', Mark::None, [0, 0xF3, 0xEF, 0xF1, 0xF2, 0xF4]),
    ('u', Mark::Horn, [0xAD, 0xF8, 0xF5, 0xF6, 0xF7, 0xF9]),
    ('y', Mark::None, [0, 0xFD, 0xFA, 0xFB, 0xFC, 0xFE]),
];

const VISCII_LOWER: [Row; 12] = [
    ('a', Mark::None, [0, 0xE1, 0xE0, 0xE4, 0xE3, 0xD5]),
    ('a', Mark::Breve, [0xE5, 0xA1, 0xA2, 0xC6, 0xC7, 0xA3]),
    ('a', Mark::Hat, [0xE2, 0xA4, 0xA5, 0xA6, 0xE7, 0xA7]),
    ('e', Mark::None, [0, 0xE9, 0xE8, 0xEB, 0xA8, 0xA9]),
    ('e', Mark::Hat, [0xEA, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE]),
    ('i', Mark::None, [0, 0xED, 0xEC, 0xEF, 0xEE, 0xB8]),
    ('o', Mark::None, [0, 0xF3, 0xF2, 0xF6, 0xF5, 0xF7]),
    ('o', Mark::Hat, [0xF4, 0xAF, 0xB0, 0xB1, 0xB2, 0xB5]),
    ('o', Mark::Horn, [0xBD, 0xBE, 0xB6, 0xB7, 0xDE, 0xFE]),
    ('u', Mark::None, [0, 0xFA, 0xF9, 0xFC, 0xFB, 0xF8]),
    ('u', Mark::Horn, [0xDF, 0xD1, 0xD7, 0xD8, 0xE6, 0xF1]),
    ('y', Mark::None, [0, 0xFD, 0xCF, 0xD6, 0xDB, 0xDC]),
];

const VISCII_UPPER: [Row; 12] = [
    ('a', Mark::None, [0, 0xC1, 0xC0, 0xC4, 0xC3, 0x80]),
    ('a', Mark::Breve, [0xC5, 0x81, 0x82, 0x02, 0x05, 0x83]),
    ('a', Mark::Hat, [0xC2, 0x84, 0x85, 0x86, 0x06, 0x87]),
    ('e', Mark::None, [0, 0xC9, 0xC8, 0xCB, 0x88, 0x89]),
    ('e', Mark::Hat, [0xCA, 0x8A, 0x8B, 0x8C, 0x8D, 0x8E]),
    ('i', Mark::None, [0, 0xCD, 0xCC, 0x9B, 0xCE, 0x98]),
    ('o', Mark::None, [0, 0xD3, 0xD2, 0x99, 0xA0, 0x9A]),
    ('o', Mark::Hat, [0xD4, 0x8F, 0x90, 0x91, 0x92, 0x93]),
    ('o', Mark::Horn, [0xB4, 0x95, 0x96, 0x97, 0xB3, 0x94]),
    ('u', Mark::None, [0, 0xDA, 0xD9, 0x9C, 0x9D, 0x9E]),
    ('u', Mark::Horn, [0xBF, 0xBA, 0xBB, 0xBC, 0xFF, 0xB9]),
    ('y', Mark::None, [0, 0xDD, 0x9F, 0x14, 0x19, 0x1E]),
];

const CP1252_HIGH: [u16; 32] = [
    0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
    0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014,
    0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
];

fn byte_to_char(b: u8) -> char {
    match b {
        0x80..=0x9F => char::from_u32(CP1252_HIGH[(b - 0x80) as usize] as u32).unwrap_or('?'),
        _ => b as char,
    }
}

fn char_to_byte(c: char) -> Option<u8> {
    let n = c as u32;
    if let Some(i) = CP1252_HIGH.iter().position(|&x| x as u32 == n) {
        return Some(0x80 + i as u8);
    }
    u8::try_from(n).ok().filter(|b| !(0x80..=0x9F).contains(b))
}

fn lookup(table: &[Row], v: VChar) -> u8 {
    table
        .iter()
        .find(|(b, m, _)| *b == v.base && *m == v.mark)
        .map_or(0, |(_, _, codes)| codes[v.tone as usize])
}

fn vni_encode(v: VChar) -> String {
    let special = match (v.base, v.mark, v.tone) {
        ('d', Mark::Stroke, _) => "ñ",
        ('i', _, Tone::Acute) => "í",
        ('i', _, Tone::Grave) => "ì",
        ('i', _, Tone::Hook) => "æ",
        ('i', _, Tone::Tilde) => "ó",
        ('i', _, Tone::Dot) => "ò",
        ('y', _, Tone::Dot) => "î",
        _ => "",
    };
    let s = if !special.is_empty() {
        special.to_string()
    } else {
        // ơ, ư chiếm hẳn một mã riêng; các dấu còn lại nằm ở ký tự thứ hai.
        let base = match (v.base, v.mark) {
            ('o', Mark::Horn) => 'ô',
            ('u', Mark::Horn) => 'ö',
            (b, _) => b,
        };
        let marks = match v.mark {
            Mark::Hat => ["â", "á", "à", "å", "ã", "ä"],
            Mark::Breve => ["ê", "é", "è", "ú", "ü", "ë"],
            _ => ["", "ù", "ø", "û", "õ", "ï"],
        };
        format!("{base}{}", marks[v.tone as usize])
    };
    if v.upper {
        s.to_uppercase()
    } else {
        s
    }
}

/// Chữ cái có dấu phụ nhưng chưa có thanh, ví dụ ệ -> ê.
fn without_tone(v: VChar) -> char {
    VChar { tone: Tone::None, ..v }.to_char()
}

const COMBINING: [&str; 6] = ["", "\u{301}", "\u{300}", "\u{309}", "\u{303}", "\u{323}"];

fn encode_vchar(cs: Charset, v: VChar) -> String {
    let c = v.to_char();
    let upper_if = |s: &str| if v.upper { s.to_uppercase() } else { s.to_string() };
    match cs {
        Charset::Unicode => c.to_string(),
        Charset::Tcvn3 => {
            // Font ABC không có chữ hoa mang thanh: "Ấ" dùng chung mã với "ấ".
            let code = match (v.upper && v.tone == Tone::None, v.base, v.mark) {
                (true, 'a', Mark::Breve) => 0xA1,
                (true, 'a', Mark::Hat) => 0xA2,
                (true, 'e', Mark::Hat) => 0xA3,
                (true, 'o', Mark::Hat) => 0xA4,
                (true, 'o', Mark::Horn) => 0xA5,
                (true, 'u', Mark::Horn) => 0xA6,
                (true, 'd', Mark::Stroke) => 0xA7,
                (false, 'd', Mark::Stroke) => 0xAE,
                _ => lookup(&TCVN3, v),
            };
            byte_to_char(code).to_string()
        }
        Charset::VniWin => vni_encode(v),
        Charset::Viqr => {
            let mark = match v.mark {
                Mark::Hat => "^",
                Mark::Breve => "(",
                Mark::Horn => "+",
                Mark::Stroke => "d",
                Mark::None => "",
            };
            let tone = ["", "'", "`", "?", "~", "."][v.tone as usize];
            upper_if(&format!("{}{mark}{tone}", v.base))
        }
        Charset::Compound => format!("{}{}", without_tone(v), COMBINING[v.tone as usize]),
        Charset::Cp1258 => {
            let base = match (v.base, v.mark) {
                ('a', Mark::Breve) => 'ã',
                ('a', Mark::Hat) => 'â',
                ('e', Mark::Hat) => 'ê',
                ('o', Mark::Hat) => 'ô',
                ('o', Mark::Horn) => 'õ',
                ('u', Mark::Horn) => 'ý',
                ('d', Mark::Stroke) => 'ð',
                (b, _) => b,
            };
            let tone = ["", "\u{EC}", "\u{CC}", "\u{D2}", "\u{DE}", "\u{F2}"][v.tone as usize];
            format!("{}{tone}", upper_if(&base.to_string()))
        }
        Charset::Viscii => {
            let code = match (v.base, v.upper) {
                ('d', false) => 0xF0,
                ('d', true) => 0xD0,
                (_, false) => lookup(&VISCII_LOWER, v),
                (_, true) => lookup(&VISCII_UPPER, v),
            };
            byte_to_char(code).to_string()
        }
        Charset::Utf8Literal => c.to_string().bytes().map(byte_to_char).collect(),
        Charset::NcrDec => format!("&#{};", c as u32),
        Charset::NcrHex => format!("&#x{:X};", c as u32),
        Charset::CString => format!("\\u{:04X}", c as u32),
    }
}

fn accented(c: char) -> Option<VChar> {
    VChar::from_char(c).filter(|v| v.mark != Mark::None || v.tone != Tone::None)
}

/// Chuỗi ký tự cần gửi ra bàn phím để hiện `c` trong bảng mã `cs`.
pub fn encode_char(cs: Charset, c: char) -> String {
    let Some(v) = accented(c) else { return c.to_string() };
    let s = encode_vchar(cs, v);
    // Sáu chữ hoa VISCII rơi vào mã điều khiển, không thể gõ ra được.
    if cs == Charset::Viscii && s.chars().any(|x| x < ' ') {
        return encode_vchar(cs, VChar { upper: false, ..v });
    }
    s
}

/// Unicode dựng sẵn -> dạng chữ của bảng mã `cs`.
pub fn encode(cs: Charset, text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let mut prev = ' ';
    for c in text.chars() {
        match accented(c) {
            Some(v) => out.push_str(&encode_vchar(cs, v)),
            None if cs == Charset::Viqr => {
                // Dấu câu đứng ngay sau nguyên âm phải có '\' để không bị hiểu là dấu chữ.
                let clash = match c {
                    '.' | '?' | '\'' | '`' | '~' | '^' | '(' | '+' | '*' => {
                        VChar::from_char(prev).is_some_and(|v| v.base != 'd')
                    }
                    'd' | 'D' => matches!(prev, 'd' | 'D'),
                    '\\' => true,
                    _ => false,
                };
                if clash {
                    out.push('\\');
                }
                out.push(c);
            }
            None if c.is_ascii() => out.push(c),
            None => match cs {
                Charset::Utf8Literal => out.extend(c.to_string().bytes().map(byte_to_char)),
                Charset::NcrDec => out.push_str(&format!("&#{};", c as u32)),
                Charset::NcrHex => out.push_str(&format!("&#x{:X};", c as u32)),
                Charset::CString => {
                    for u in c.encode_utf16(&mut [0u16; 2]) {
                        out.push_str(&format!("\\u{u:04X}"));
                    }
                }
                _ => out.push(c),
            },
        }
        prev = c;
    }
    out
}

struct DecodeMap {
    map: HashMap<String, char>,
    longest: usize,
}

fn decode_map(cs: Charset) -> &'static DecodeMap {
    static MAPS: [OnceLock<DecodeMap>; 11] = [const { OnceLock::new() }; 11];
    MAPS[cs as usize].get_or_init(|| {
        let mut map = HashMap::new();
        let mut extra = Vec::new();
        for v in all_accented() {
            let c = v.to_char();
            let code = encode_vchar(cs, v);
            if cs == Charset::VniWin && v.upper {
                // Văn bản cũ hay viết "Aù" thay vì "AÙ" ở đầu câu.
                let mut it = code.chars();
                if let (Some(a), Some(b)) = (it.next(), it.next()) {
                    extra.push((format!("{a}{}", to_lower(b)), c));
                }
            }
            if cs == Charset::Compound && matches!(v.mark, Mark::Hat | Mark::Breve | Mark::Horn) {
                // Dạng tách hoàn toàn (NFD), cả hai thứ tự dấu.
                let m = match v.mark {
                    Mark::Hat => "\u{302}",
                    Mark::Breve => "\u{306}",
                    _ => "\u{31B}",
                };
                let t = COMBINING[v.tone as usize];
                let b = VChar { mark: Mark::None, tone: Tone::None, ..v }.to_char();
                extra.push((format!("{b}{m}{t}"), c));
                extra.push((format!("{b}{t}{m}"), c));
            }
            // TCVN3 dùng chung mã hoa/thường: chữ thường đứng trước trong danh sách nên được giữ.
            map.entry(code).or_insert(c);
        }
        for (k, c) in extra {
            map.entry(k).or_insert(c);
        }
        let longest = map.keys().map(|k: &String| k.chars().count()).max().unwrap_or(1);
        DecodeMap { map, longest }
    })
}

/// Dạng chữ của bảng mã `cs` -> Unicode dựng sẵn.
pub fn decode(cs: Charset, text: &str) -> String {
    match cs {
        Charset::Unicode => return text.to_string(),
        Charset::Utf8Literal => return decode_utf8_literal(text),
        Charset::NcrDec | Charset::NcrHex => return decode_ncr(text),
        Charset::CString => return decode_cstring(text),
        _ => {}
    }
    let dm = decode_map(cs);
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let mut key = String::new();
    while i < chars.len() {
        if cs == Charset::Viqr && chars[i] == '\\' && i + 1 < chars.len() {
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        let mut step = 0;
        for n in (1..=dm.longest.min(chars.len() - i)).rev() {
            key.clear();
            key.extend(&chars[i..i + n]);
            if cs == Charset::Viqr {
                key = key.replace('*', "+");
                if key.eq_ignore_ascii_case("dd") {
                    key = if key.starts_with('D') { "DD".into() } else { "dd".into() };
                }
            }
            if let Some(c) = dm.map.get(&key) {
                out.push(*c);
                step = n;
                break;
            }
        }
        if step == 0 {
            out.push(chars[i]);
            step = 1;
        }
        i += step;
    }
    out
}

fn decode_utf8_literal(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let len = match char_to_byte(chars[i]) {
            Some(0xC2..=0xDF) => 2,
            Some(0xE0..=0xEF) => 3,
            Some(0xF0..=0xF4) => 4,
            _ => 1,
        };
        let bytes: Option<Vec<u8>> =
            chars.get(i..i + len).map(|s| s.iter().filter_map(|c| char_to_byte(*c)).collect());
        match bytes.as_deref().map(std::str::from_utf8) {
            Some(Ok(s)) if len > 1 && s.len() == len && s.chars().count() == 1 => {
                out.push_str(s);
                i += len;
            }
            _ => {
                out.push(chars[i]);
                i += 1;
            }
        }
    }
    out
}

fn decode_ncr(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(p) = rest.find("&#") {
        out.push_str(&rest[..p]);
        let body = &rest[p + 2..];
        let parsed = body.find(';').filter(|&e| e <= 8).and_then(|e| {
            let num = &body[..e];
            let code = match num.strip_prefix(['x', 'X']) {
                Some(h) => u32::from_str_radix(h, 16).ok()?,
                None => num.parse().ok()?,
            };
            Some((char::from_u32(code)?, e + 1))
        });
        match parsed {
            Some((c, used)) => {
                out.push(c);
                rest = &body[used..];
            }
            None => {
                out.push_str("&#");
                rest = body;
            }
        }
    }
    out.push_str(rest);
    out
}

fn decode_cstring(text: &str) -> String {
    let mut units: Vec<u16> = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let hex = rest
            .strip_prefix("\\u")
            .or_else(|| rest.strip_prefix("\\x"))
            .and_then(|r| r.get(..4))
            .filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()))
            .and_then(|h| u16::from_str_radix(h, 16).ok());
        match hex {
            Some(u) => {
                units.push(u);
                rest = &rest[6..];
            }
            None => {
                units.extend_from_slice(c.encode_utf16(&mut [0u16; 2]));
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    String::from_utf16_lossy(&units)
}

/// Đọc nội dung tệp theo bảng mã nguồn, trả về Unicode dựng sẵn.
pub fn decode_bytes(cs: Charset, bytes: &[u8]) -> String {
    if cs.is_8bit() {
        let text: String = bytes.iter().map(|b| byte_to_char(*b)).collect();
        return decode(cs, &text);
    }
    let utf16 = |read: fn([u8; 2]) -> u16| -> String {
        let units: Vec<u16> = bytes[2..].as_chunks().0.iter().map(|p| read(*p)).collect();
        String::from_utf16_lossy(&units)
    };
    let text = if bytes.starts_with(&[0xFF, 0xFE]) {
        utf16(u16::from_le_bytes)
    } else if bytes.starts_with(&[0xFE, 0xFF]) {
        utf16(u16::from_be_bytes)
    } else {
        let b = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
        String::from_utf8_lossy(b).into_owned()
    };
    // Trong tệp, "UTF-8 literal" chính là UTF-8 bình thường.
    if cs == Charset::Utf8Literal {
        return text;
    }
    decode(cs, &text)
}

/// Ghi Unicode dựng sẵn ra byte của bảng mã đích, kèm số ký tự không biểu diễn được.
pub fn encode_bytes(cs: Charset, text: &str) -> (Vec<u8>, usize) {
    if cs.is_8bit() {
        let mut lost = 0;
        let bytes = encode(cs, text)
            .chars()
            .map(|c| {
                // Mã điều khiển của VISCII nằm dưới 0x20 nên đi qua char_to_byte nguyên vẹn.
                char_to_byte(c).unwrap_or_else(|| {
                    lost += 1;
                    b'?'
                })
            })
            .collect();
        return (bytes, lost);
    }
    if cs == Charset::Utf8Literal {
        return (text.as_bytes().to_vec(), 0);
    }
    (encode(cs, text).into_bytes(), 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "Cộng hòa xã hội chủ nghĩa Việt Nam. Độc lập - Tự do - Hạnh phúc";

    #[test]
    fn known_renderings() {
        assert_eq!(
            encode(Charset::VniWin, SAMPLE),
            "Coäng hoøa xaõ hoäi chuû nghóa Vieät Nam. Ñoäc laäp - Töï do - Haïnh phuùc"
        );
        assert_eq!(
            encode(Charset::Tcvn3, SAMPLE),
            "Céng hßa x· héi chñ nghÜa ViÖt Nam. §éc lËp - Tù do - H¹nh phóc"
        );
        assert_eq!(encode(Charset::Viqr, "Việt Nam đẹp."), "Vie^.t Nam dde.p.");
        assert_eq!(encode(Charset::NcrDec, "Việt"), "Vi&#7879;t");
        assert_eq!(encode(Charset::NcrHex, "Việt"), "Vi&#x1EC7;t");
        assert_eq!(encode(Charset::CString, "Việt"), "Vi\\u1EC7t");
        assert_eq!(encode(Charset::Utf8Literal, "Việt"), "Viá»‡t");
        assert_eq!(encode(Charset::Compound, "ệ"), "ê\u{323}");
    }

    #[test]
    fn every_letter_round_trips() {
        for cs in Charset::ALL {
            for v in all_accented() {
                let c = v.to_char();
                let shared = cs == Charset::Tcvn3 && v.upper && v.tone != Tone::None;
                let want = format!("t{}n", if shared { to_lower(c) } else { c });
                let word = format!("t{c}n");
                assert_eq!(decode(cs, &encode(cs, &word)), want, "{cs:?} {c}");
                let (bytes, lost) = encode_bytes(cs, &word);
                assert_eq!(lost, 0);
                assert_eq!(decode_bytes(cs, &bytes), want, "{cs:?} {c} bytes");
            }
        }
    }

    #[test]
    fn viqr_punctuation_survives() {
        let s = "Ở nhà à? Đi đi. add (a) c:\\a";
        assert_eq!(decode(Charset::Viqr, &encode(Charset::Viqr, s)), s);
    }

    #[test]
    fn nfd_input() {
        assert_eq!(decode(Charset::Compound, "Vie\u{323}\u{302}t"), "Việt");
        assert_eq!(decode(Charset::Compound, "Vie\u{302}\u{323}t"), "Việt");
    }

    #[test]
    fn broken_escapes_pass_through() {
        for s in ["&#", "&#xZZ;", "&#99999999999;", "\\u12", "\\", "a\\uZZZZ", "ớ&#x1", "\\uớớ", "á»"] {
            for cs in Charset::ALL {
                let _ = decode(cs, s);
            }
        }
        assert_eq!(decode(Charset::NcrHex, "&# &#xZZ; a"), "&# &#xZZ; a");
    }

    /// In bảng byte để đối chiếu với iconv (chạy tay với --ignored --nocapture).
    #[test]
    #[ignore]
    fn dump_tables() {
        for cs in [Charset::Tcvn3, Charset::Viscii, Charset::Cp1258] {
            for v in all_accented() {
                let c = v.to_char();
                let hex: String = encode_bytes(cs, &c.to_string())
                    .0
                    .iter()
                    .map(|b| format!("{b:02X}"))
                    .collect();
                println!("@{}\t{c}\t{hex}", cs.id());
            }
        }
    }
}
