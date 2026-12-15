//! Cấu hình người dùng, lưu thành tệp `khóa=giá trị`.

use crate::charset::Charset;
use crate::engine::{Method, Options};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToggleKey {
    CtrlShift,
    AltZ,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Config {
    pub vietnamese: bool,
    pub toggle: ToggleKey,
    pub opts: Options,
    /// Đóng gợi ý tự điền của trình duyệt/Excel trước khi sửa chữ.
    pub fix_autocomplete: bool,
    pub show_on_start: bool,
    pub conv_from: Charset,
    pub conv_to: Charset,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            vietnamese: true,
            toggle: ToggleKey::CtrlShift,
            opts: Options::default(),
            fix_autocomplete: true,
            show_on_start: true,
            conv_from: Charset::Tcvn3,
            conv_to: Charset::Unicode,
        }
    }
}

impl Config {
    pub fn parse(text: &str) -> Config {
        let mut c = Config::default();
        for line in text.trim_start_matches('\u{FEFF}').lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            let flag = v == "1";
            match k {
                "vietnamese" => c.vietnamese = flag,
                "toggle" => {
                    c.toggle = if v == "alt-z" { ToggleKey::AltZ } else { ToggleKey::CtrlShift }
                }
                "method" => c.opts.method = Method::from_id(v).unwrap_or(c.opts.method),
                "charset" => c.opts.charset = Charset::from_id(v).unwrap_or(c.opts.charset),
                "free_marking" => c.opts.free_marking = flag,
                "modern_tone" => c.opts.modern_tone = flag,
                "spell_check" => c.opts.spell_check = flag,
                "auto_restore" => c.opts.auto_restore = flag,
                "macro_on" => c.opts.macro_on = flag,
                "macro_when_off" => c.opts.macro_when_off = flag,
                "fix_autocomplete" => c.fix_autocomplete = flag,
                "show_on_start" => c.show_on_start = flag,
                "conv_from" => c.conv_from = Charset::from_id(v).unwrap_or(c.conv_from),
                "conv_to" => c.conv_to = Charset::from_id(v).unwrap_or(c.conv_to),
                _ => {}
            }
        }
        c
    }

    pub fn to_text(&self) -> String {
        let b = |x: bool| if x { "1" } else { "0" };
        let toggle = match self.toggle {
            ToggleKey::CtrlShift => "ctrl-shift",
            ToggleKey::AltZ => "alt-z",
        };
        let o = &self.opts;
        [
            ("vietnamese", b(self.vietnamese)),
            ("toggle", toggle),
            ("method", o.method.id()),
            ("charset", o.charset.id()),
            ("free_marking", b(o.free_marking)),
            ("modern_tone", b(o.modern_tone)),
            ("spell_check", b(o.spell_check)),
            ("auto_restore", b(o.auto_restore)),
            ("macro_on", b(o.macro_on)),
            ("macro_when_off", b(o.macro_when_off)),
            ("fix_autocomplete", b(self.fix_autocomplete)),
            ("show_on_start", b(self.show_on_start)),
            ("conv_from", self.conv_from.id()),
            ("conv_to", self.conv_to.id()),
        ]
        .iter()
        .map(|(k, v)| format!("{k}={v}\r\n"))
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut c = Config { vietnamese: false, toggle: ToggleKey::AltZ, ..Config::default() };
        c.opts.method = Method::Vni;
        c.opts.charset = Charset::VniWin;
        c.opts.modern_tone = true;
        c.opts.spell_check = false;
        c.conv_to = Charset::NcrHex;
        assert_eq!(Config::parse(&c.to_text()), c);
        assert_eq!(Config::parse("rác\n=\nmethod=xyz"), Config::default());
    }
}
