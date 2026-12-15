//! Luật cấu tạo âm tiết tiếng Việt: phụ âm đầu + phần vần + phụ âm cuối.
//!
//! Có hai mức kiểm tra:
//! * `possible`: những gì đã gõ còn có thể trở thành một âm tiết đúng hay không
//!   (nguyên âm chưa có dấu phụ được coi là "sẽ thêm dấu sau").
//! * `complete`: từ đã là một âm tiết đúng hoàn chỉnh.

use crate::vchar::{is_vowel, Mark, Tone, VChar};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Letter {
    /// Chữ thường gốc, hoặc ký tự bất kỳ (chữ số...) không thuộc tiếng Việt.
    pub ch: char,
    pub mark: Mark,
    pub upper: bool,
    /// Phím đã tự sinh ra cả chữ này (w, [, ]), dùng để hoàn tác khi gõ lặp.
    pub origin: Option<char>,
}

impl Letter {
    pub fn plain(ch: char, upper: bool) -> Letter {
        Letter { ch, mark: Mark::None, upper, origin: None }
    }
}

const INITIALS: &[&str] = &[
    "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
    "nh", "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
];

/// Phần vần và các phụ âm cuối được phép; "" nghĩa là được phép để trống.
const RIMES: &[(&str, &[&str])] = &[
    ("a", &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"]),
    ("ă", &["c", "m", "n", "ng", "p", "t", "k"]),
    ("â", &["c", "m", "n", "ng", "p", "t"]),
    ("e", &["", "c", "m", "n", "ng", "p", "t"]),
    ("ê", &["", "ch", "m", "n", "nh", "p", "t"]),
    ("i", &["", "ch", "m", "n", "nh", "p", "t"]),
    ("o", &["", "c", "m", "n", "ng", "p", "t"]),
    ("ô", &["", "c", "m", "n", "ng", "p", "t"]),
    ("ơ", &["", "m", "n", "p", "t"]),
    ("u", &["", "c", "m", "n", "ng", "p", "t"]),
    ("ư", &["", "c", "m", "n", "ng", "t"]),
    ("y", &[""]),
    ("iê", &["c", "m", "n", "ng", "p", "t"]),
    ("yê", &["m", "n", "ng", "t"]),
    ("oa", &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"]),
    ("oă", &["c", "m", "n", "ng", "t"]),
    ("oe", &["", "m", "n", "ng", "t"]),
    ("oo", &["c", "ng"]),
    ("uâ", &["n", "ng", "t"]),
    ("uê", &["", "ch", "nh"]),
    ("uô", &["c", "m", "n", "ng", "t"]),
    ("uơ", &[""]),
    ("ươ", &["c", "m", "n", "ng", "p", "t"]),
    ("uy", &["", "ch", "n", "nh", "p", "t"]),
    ("uyê", &["n", "t"]),
    // Các vần kết thúc bằng bán nguyên âm không nhận phụ âm cuối.
    ("ai", &[""]),
    ("ao", &[""]),
    ("au", &[""]),
    ("ay", &[""]),
    ("âu", &[""]),
    ("ây", &[""]),
    ("eo", &[""]),
    ("êu", &[""]),
    ("ia", &[""]),
    ("iu", &[""]),
    ("iêu", &[""]),
    ("yêu", &[""]),
    ("oi", &[""]),
    ("ôi", &[""]),
    ("ơi", &[""]),
    ("oai", &[""]),
    ("oao", &[""]),
    ("oay", &[""]),
    ("oeo", &[""]),
    ("ua", &[""]),
    ("ưa", &[""]),
    ("ui", &[""]),
    ("ưi", &[""]),
    ("ưu", &[""]),
    ("uôi", &[""]),
    ("ươi", &[""]),
    ("ươu", &[""]),
    ("uây", &[""]),
    ("uya", &[""]),
    ("uyu", &[""]),
];

/// Ranh giới trong `letters`: đầu = [0, v), vần = [v, f), cuối = [f, len).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Split {
    v: usize,
    f: usize,
}

/// Tách âm tiết; `None` nếu sau phụ âm cuối lại có nguyên âm hoặc có ký tự lạ.
fn split(l: &[Letter]) -> Option<Split> {
    if l.iter().any(|x| !x.ch.is_ascii_lowercase()) {
        return None;
    }
    let vowel = |i: usize| l.get(i).is_some_and(|x| is_vowel(x.ch));
    let mut v = 0;
    while v < l.len() && !vowel(v) {
        v += 1;
    }
    // "qu" luôn là phụ âm đầu; "gi" chỉ khi sau nó còn nguyên âm khác.
    if v == 1 && vowel(1) {
        let second = (l[1].ch, l[1].mark);
        if (l[0].ch == 'q' && second == ('u', Mark::None))
            || (l[0].ch == 'g' && second.0 == 'i' && vowel(2))
        {
            v = 2;
        }
    }
    let mut f = v;
    while vowel(f) {
        f += 1;
    }
    if (f..l.len()).any(vowel) {
        return None;
    }
    Some(Split { v, f })
}

/// Cụm nguyên âm chính [đầu, cuối); với từ sai cấu tạo thì lấy cụm cuối cùng.
pub fn vowel_span(l: &[Letter]) -> Option<(usize, usize)> {
    if let Some(s) = split(l) {
        return (s.v < s.f).then_some((s.v, s.f));
    }
    let end = l.iter().rposition(|x| is_vowel(x.ch))? + 1;
    let start = l[..end].iter().rposition(|x| !is_vowel(x.ch)).map_or(0, |i| i + 1);
    Some((start, end))
}

/// So khớp chữ. `loose`: chữ chưa có dấu phụ được coi là khớp với chữ có dấu.
/// `prefix`: chỉ cần khớp phần đầu của `text`.
fn fits(l: &[Letter], text: &str, loose: bool, prefix: bool) -> bool {
    let mut it = text.chars();
    for x in l {
        let Some(c) = it.next() else { return false };
        let (base, mark) = VChar::from_char(c).map_or((c, Mark::None), |v| (v.base, v.mark));
        if x.ch != base || !(x.mark == mark || (loose && x.mark == Mark::None)) {
            return false;
        }
    }
    prefix || it.next().is_none()
}

/// c/k, g/gh, ng/ngh chia nhau các nguyên âm đứng sau.
fn initial_ok(init: &[Letter], first_vowel: char) -> bool {
    let Some(text) = INITIALS.iter().find(|i| fits(init, i, false, false)) else { return false };
    match *text {
        "c" | "ng" => !matches!(first_vowel, 'e' | 'i' | 'y'),
        "g" => !matches!(first_vowel, 'e' | 'y'),
        "gh" | "ngh" => matches!(first_vowel, 'e' | 'i'),
        _ => true,
    }
}

/// Phụ âm cuối "k" chỉ có trong địa danh như Đắk Lắk.
fn final_k_ok(l: &[Letter], s: Split) -> bool {
    !l.get(s.f).is_some_and(|x| x.ch == 'k')
        || (s.v == 1 && matches!((l[0].ch, l[0].mark), ('d', Mark::Stroke) | ('l' | 'p', _)))
}

fn is_stop(fin: &[Letter]) -> bool {
    fin.first().is_some_and(|x| matches!(x.ch, 'c' | 'p' | 't' | 'k'))
}

/// Có vần nào hợp với phụ âm đầu đã gõ và thỏa `pred(vần đã gõ, vần mẫu, phụ âm cuối)` không.
fn any_rime(l: &[Letter], s: Split, pred: impl Fn(&[Letter], &str, &[&str]) -> bool) -> bool {
    let first = l[s.v].ch;
    let two = if s.v == 2 { (l[0].ch, l[1].ch) } else { (' ', ' ') };
    let wide = &l[s.v.saturating_sub(1)..s.f];
    // Sau "qu", chữ y đi theo luật của "uy": quỳnh, quýt, quyết.
    if two == ('q', 'u') && first == 'y' {
        return RIMES.iter().any(|(r, fins)| r.starts_with("uy") && pred(wide, r, fins));
    }
    // "giêng", "giết": gi + ê mang luật của "iê".
    if two == ('g', 'i')
        && first == 'e'
        && RIMES.iter().any(|(r, fins)| r.starts_with("iê") && pred(wide, r, fins))
    {
        return true;
    }
    RIMES.iter().any(|(r, fins)| pred(&l[s.v..s.f], r, fins))
}

pub fn possible(l: &[Letter], tone: Tone) -> bool {
    let Some(s) = split(l) else { return false };
    if s.v == s.f {
        return tone == Tone::None && INITIALS.iter().any(|i| fits(l, i, false, true));
    }
    let fin = &l[s.f..];
    if !initial_ok(&l[..s.v], l[s.v].ch) || !final_k_ok(l, s) {
        return false;
    }
    if is_stop(fin) && matches!(tone, Tone::Grave | Tone::Hook | Tone::Tilde) {
        return false;
    }
    any_rime(l, s, |nucleus, rime, fins| {
        fits(nucleus, rime, true, fin.is_empty())
            && (fin.is_empty() || fins.iter().any(|f| fits(fin, f, false, true)))
    })
}

pub fn complete(l: &[Letter], tone: Tone) -> bool {
    let Some(s) = split(l) else { return false };
    let fin = &l[s.f..];
    if s.v == s.f || !initial_ok(&l[..s.v], l[s.v].ch) || !final_k_ok(l, s) {
        return false;
    }
    // Âm tiết khép (c, ch, p, t) bắt buộc mang thanh sắc hoặc nặng; riêng "Đăk" được miễn.
    if is_stop(fin) && fin[0].ch != 'k' && !matches!(tone, Tone::Acute | Tone::Dot) {
        return false;
    }
    // Tên chữ cái "ă", "â" đứng một mình.
    if l.len() == 1 && l[0].ch == 'a' {
        return true;
    }
    any_rime(l, s, |nucleus, rime, fins| {
        fits(nucleus, rime, false, false) && fins.iter().any(|f| fits(fin, f, false, false))
    })
}

/// Chỉ số của chữ mang thanh điệu.
/// `modern`: hoà, thuý; ngược lại: hòa, thúy.
pub fn tone_position(l: &[Letter], modern: bool) -> Option<usize> {
    let (v, f) = vowel_span(l)?;
    if let Some(i) = (v..f).rev().find(|&i| l[i].mark != Mark::None) {
        return Some(i);
    }
    let has_final = f < l.len();
    let text: String = l[v..f].iter().map(|x| x.ch).collect();
    Some(match f - v {
        1 => v,
        2 if has_final => v + 1,
        2 => match text.as_str() {
            "oa" | "oe" | "uy" if !modern => v,
            "oa" | "oe" | "uy" | "ie" | "ye" | "uo" | "ue" => v + 1,
            _ => v,
        },
        _ if has_final || text == "uye" => f - 1,
        _ => v + 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(word: &str) -> (Vec<Letter>, Tone) {
        let mut tone = Tone::None;
        let letters = word
            .chars()
            .map(|c| match VChar::from_char(c) {
                Some(v) => {
                    if v.tone != Tone::None {
                        tone = v.tone;
                    }
                    Letter { ch: v.base, mark: v.mark, upper: v.upper, origin: None }
                }
                None => Letter::plain(c, false),
            })
            .collect();
        (letters, tone)
    }

    #[test]
    fn accepts_real_words() {
        let words = "nghiêng giếng giữa giường gì gìn giết giễu quốc quỳnh quýt quyết quyền quý \
            quơ quở thuở huơ khuya khuỷu khuấy ngoằn ngoèo ngoáy xoèn xoẹt loạng choạng khuếch \
            nguệch ngoạc huỵch xuềnh xoàng xoong boong goòng soóc moóc yểu yếm yên yết ỷ ỉa ỉu \
            uyển uống ướt oẳn oái oăm rượu hươu người nguyễn nguyệt thuyền được đắk lắk đăk kon \
            tuýp xuất xuân khuâng luật ừ ờ à ạ hừm rưỡi trưởng phượng ngoạm ngoáp nhuộm chuệnh \
            kỹ mỹ lý ý ă â của mưa cứu tựu quạu quều quào huýt suýt tiệc việc nghiệp";
        for w in words.split_whitespace() {
            let (l, t) = parse(w);
            assert!(possible(&l, t), "possible: {w}");
            assert!(complete(&l, t), "complete: {w}");
            // Mọi đoạn đầu của một từ đúng cũng phải "còn có thể".
            for n in 1..l.len() {
                assert!(possible(&l[..n], Tone::None), "prefix {n} of {w}");
            }
        }
    }

    #[test]
    fn rejects_non_words() {
        for w in ["lèt", "dât", "ưin", "ưindows", "cê", "ngé", "ghá", "bânn", "tuóng", "mâ", "ăk"] {
            let (l, t) = parse(w);
            assert!(!complete(&l, t), "{w}");
        }
    }

    #[test]
    fn tone_goes_to_the_right_vowel() {
        for (w, old, new) in [
            ("hoa", 1, 2),
            ("hoe", 1, 2),
            ("thuy", 2, 3),
            ("quy", 2, 2),
            ("hoan", 2, 2),
            ("cua", 1, 1),
            ("gia", 2, 2),
            ("người", 3, 3),
            ("khuyu", 3, 3),
            ("ngoai", 3, 3),
            ("toan", 2, 2),
            ("tiên", 2, 2),
            ("mưa", 1, 1),
        ] {
            let (l, _) = parse(w);
            assert_eq!(tone_position(&l, false), Some(old), "{w} kiểu cũ");
            assert_eq!(tone_position(&l, true), Some(new), "{w} kiểu mới");
        }
    }
}
