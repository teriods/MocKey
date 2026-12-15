//! Bảng gõ tắt. Tệp văn bản UTF-8, mỗi dòng `từ_tắt:nội dung`.

use crate::vchar::to_upper;
use std::collections::BTreeMap;

const HEADER: &str = "; MocKey macro v1";

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct MacroTable {
    pub items: BTreeMap<String, String>,
}

impl MacroTable {
    /// Đọc cả tệp của MộcKey lẫn tệp `từ:nội dung` thông thường. Chỉ tệp của MộcKey
    /// mới có mã thoát `\n`, để đường dẫn kiểu `C:\new` ở tệp khác không bị hỏng.
    pub fn parse(text: &str) -> MacroTable {
        let text = text.trim_start_matches('\u{FEFF}');
        let own = text.lines().next().is_some_and(|l| l.trim() == HEADER);
        let mut items = BTreeMap::new();
        for line in text.lines().filter(|l| !l.starts_with(';')) {
            let Some((key, value)) = line.split_once(':') else { continue };
            let key = key.trim();
            if Self::valid_key(key) && !value.is_empty() {
                let value = if own { unescape(value) } else { value.to_string() };
                items.insert(key.to_string(), value);
            }
        }
        MacroTable { items }
    }

    pub fn to_text(&self) -> String {
        let mut out = format!("{HEADER}\r\n");
        for (k, v) in &self.items {
            let v = v.replace('\\', "\\\\").replace("\r\n", "\\n").replace('\n', "\\n");
            out.push_str(&format!("{k}:{v}\r\n"));
        }
        out
    }

    /// Từ tắt chỉ gồm chữ và số vì dấu câu luôn kết thúc một từ.
    pub fn valid_key(key: &str) -> bool {
        !key.is_empty() && key.chars().count() <= 32 && key.chars().all(char::is_alphanumeric)
    }

    /// Khớp nguyên văn trước; nếu không thì bỏ qua hoa/thường và áp kiểu hoa của từ đã gõ.
    pub fn expand(&self, typed: &str) -> Option<String> {
        if typed.is_empty() {
            return None;
        }
        if let Some(v) = self.items.get(typed) {
            return Some(v.clone());
        }
        let lower = typed.to_lowercase();
        let value = self.items.iter().find(|(k, _)| k.to_lowercase() == lower).map(|(_, v)| v)?;
        let letters: Vec<char> = typed.chars().filter(|c| c.is_alphabetic()).collect();
        if letters.len() > 1 && letters.iter().all(|c| c.is_uppercase()) {
            return Some(value.to_uppercase());
        }
        if letters.first().is_some_and(|c| c.is_uppercase()) {
            let mut it = value.chars();
            return it.next().map(|c| std::iter::once(to_upper(c)).chain(it).collect());
        }
        Some(value.clone())
    }
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('n') => out.push('\n'),
            Some(x) => out.push(x),
            None => out.push('\\'),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_load() {
        let mut t = MacroTable::default();
        t.items.insert("vn".into(), "Việt Nam".into());
        t.items.insert("dc".into(), "số 1: C:\\new\nHà Nội".into());
        assert_eq!(MacroTable::parse(&t.to_text()), t);
    }

    #[test]
    fn foreign_file() {
        let t = MacroTable::parse("\u{FEFF};some header\r\nvn:Việt Nam\r\np:C:\\new\r\nbad line\r\n");
        assert_eq!(t.items.len(), 2);
        assert_eq!(t.items["p"], "C:\\new");
    }

    #[test]
    fn case_follows_typing() {
        let t = MacroTable::parse("vn:việt nam\nHN:Hà Nội");
        assert_eq!(t.expand("vn").unwrap(), "việt nam");
        assert_eq!(t.expand("Vn").unwrap(), "Việt nam");
        assert_eq!(t.expand("VN").unwrap(), "VIỆT NAM");
        assert_eq!(t.expand("hn").unwrap(), "Hà Nội");
        assert_eq!(t.expand("xyz"), None);
    }
}
