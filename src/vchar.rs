//! Mô hình một chữ cái tiếng Việt: chữ gốc + dấu phụ + thanh điệu + hoa/thường.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Mark {
    None,
    /// â ê ô
    Hat,
    /// ă
    Breve,
    /// ơ ư
    Horn,
    /// đ
    Stroke,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Tone {
    None = 0,
    Acute = 1,
    Grave = 2,
    Hook = 3,
    Tilde = 4,
    Dot = 5,
}

impl Tone {
    pub const ALL: [Tone; 6] = [
        Tone::None,
        Tone::Acute,
        Tone::Grave,
        Tone::Hook,
        Tone::Tilde,
        Tone::Dot,
    ];
}

/// Mỗi hàng là một nguyên âm, cột theo thứ tự `Tone`.
const VOWELS: [(char, Mark, [char; 6]); 12] = [
    ('a', Mark::None, ['a', 'á', 'à', 'ả', 'ã', 'ạ']),
    ('a', Mark::Breve, ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
    ('a', Mark::Hat, ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
    ('e', Mark::None, ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ']),
    ('e', Mark::Hat, ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ']),
    ('i', Mark::None, ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị']),
    ('o', Mark::None, ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ']),
    ('o', Mark::Hat, ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
    ('o', Mark::Horn, ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
    ('u', Mark::None, ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ']),
    ('u', Mark::Horn, ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự']),
    ('y', Mark::None, ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
];

pub fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

pub fn to_upper(c: char) -> char {
    c.to_uppercase().next().unwrap_or(c)
}

pub fn to_lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct VChar {
    /// Chữ gốc, luôn là ASCII thường.
    pub base: char,
    pub mark: Mark,
    pub tone: Tone,
    pub upper: bool,
}

impl VChar {
    pub fn to_char(self) -> char {
        let lower = if self.base == 'd' && self.mark == Mark::Stroke {
            'đ'
        } else {
            VOWELS
                .iter()
                .find(|(b, m, _)| *b == self.base && *m == self.mark)
                .map(|(_, _, forms)| forms[self.tone as usize])
                .unwrap_or(self.base)
        };
        if self.upper {
            to_upper(lower)
        } else {
            lower
        }
    }

    /// Tách một ký tự Unicode dựng sẵn. Chỉ trả về kết quả với nguyên âm và d/đ.
    pub fn from_char(c: char) -> Option<VChar> {
        let lower = to_lower(c);
        let upper = lower != c;
        if lower == 'd' || lower == 'đ' {
            let mark = if lower == 'đ' { Mark::Stroke } else { Mark::None };
            return Some(VChar { base: 'd', mark, tone: Tone::None, upper });
        }
        VOWELS.iter().find_map(|(base, mark, forms)| {
            let i = forms.iter().position(|f| *f == lower)?;
            Some(VChar { base: *base, mark: *mark, tone: Tone::ALL[i], upper })
        })
    }
}

/// Mọi ký tự tiếng Việt ngoài ASCII (134 ký tự, cả hoa lẫn thường).
pub fn all_accented() -> Vec<VChar> {
    let mut out = Vec::with_capacity(134);
    for upper in [false, true] {
        for (base, mark, _) in VOWELS {
            for tone in Tone::ALL {
                if mark == Mark::None && tone == Tone::None {
                    continue;
                }
                out.push(VChar { base, mark, tone, upper });
            }
        }
        out.push(VChar { base: 'd', mark: Mark::Stroke, tone: Tone::None, upper });
    }
    out
}

pub fn strip_marks(c: char) -> char {
    match VChar::from_char(c) {
        Some(v) => VChar { mark: Mark::None, tone: Tone::None, ..v }.to_char(),
        None => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_all() {
        let all = all_accented();
        assert_eq!(all.len(), 134);
        for v in all {
            let c = v.to_char();
            assert!(!c.is_ascii(), "{v:?}");
            assert_eq!(VChar::from_char(c), Some(v), "{c}");
        }
    }

    #[test]
    fn strip() {
        let s: String = "Đường Nguyễn Huệ".chars().map(strip_marks).collect();
        assert_eq!(s, "Duong Nguyen Hue");
    }
}
