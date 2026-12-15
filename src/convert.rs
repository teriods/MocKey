//! Biến đổi văn bản trong bộ chuyển mã: đổi hoa/thường và bỏ dấu.

use crate::charset::{decode, encode, Charset};
use crate::vchar::{strip_marks, to_upper};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Case {
    Keep,
    Upper,
    Lower,
    Sentence,
}

impl Case {
    pub const ALL: [Case; 4] = [Case::Keep, Case::Upper, Case::Lower, Case::Sentence];

    pub fn label(self) -> &'static str {
        match self {
            Case::Keep => "Giữ nguyên",
            Case::Upper => "CHỮ HOA",
            Case::Lower => "chữ thường",
            Case::Sentence => "Viết hoa đầu câu",
        }
    }
}

/// Áp lên văn bản Unicode dựng sẵn.
pub fn restyle(text: &str, case: Case, strip: bool) -> String {
    let text: String = if strip { text.chars().map(strip_marks).collect() } else { text.into() };
    match case {
        Case::Keep => text,
        Case::Upper => text.to_uppercase(),
        Case::Lower => text.to_lowercase(),
        Case::Sentence => {
            let mut start = true;
            text.to_lowercase()
                .chars()
                .map(|c| {
                    if start && c.is_alphanumeric() {
                        start = false;
                        return to_upper(c);
                    }
                    if matches!(c, '.' | '!' | '?' | '\n') {
                        start = true;
                    }
                    c
                })
                .collect()
        }
    }
}

pub fn convert_text(text: &str, from: Charset, to: Charset, case: Case, strip: bool) -> String {
    encode(to, &restyle(&decode(from, text), case, strip))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles() {
        let s = "xin CHÀO. tôi ở Đà Nẵng!\nvâng";
        assert_eq!(restyle(s, Case::Upper, false), "XIN CHÀO. TÔI Ở ĐÀ NẴNG!\nVÂNG");
        assert_eq!(restyle(s, Case::Lower, true), "xin chao. toi o da nang!\nvang");
        assert_eq!(restyle(s, Case::Sentence, false), "Xin chào. Tôi ở đà nẵng!\nVâng");
    }

    #[test]
    fn between_charsets() {
        let out = convert_text("Vieät Nam", Charset::VniWin, Charset::Tcvn3, Case::Keep, false);
        assert_eq!(out, "ViÖt Nam");
    }
}
