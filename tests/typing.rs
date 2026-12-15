//! Gõ thử trên một "màn hình" giả: áp từng hành động của engine như ứng dụng thật sẽ làm.

use mockey::charset::{encode, Charset};
use mockey::engine::{Action, Engine, Method, Options};
use mockey::macros::MacroTable;

struct Screen {
    engine: Engine,
    text: Vec<char>,
    vietnamese: bool,
}

impl Screen {
    fn new(opts: Options) -> Screen {
        Screen { engine: Engine::new(opts), text: Vec::new(), vietnamese: true }
    }

    fn apply(&mut self, action: Action, key: Option<char>) {
        match action {
            Action::Pass => match key {
                Some(c) => self.text.push(c),
                None => {
                    self.text.pop();
                }
            },
            Action::Edit { back, text, resend } => {
                assert!(back <= self.text.len(), "xóa quá số chữ đang có");
                self.text.truncate(self.text.len() - back);
                self.text.extend(text.chars());
                if resend {
                    self.text.extend(key);
                }
            }
        }
    }

    /// '<' trong chuỗi phím nghĩa là Backspace.
    fn keys(&mut self, keys: &str) -> String {
        for c in keys.chars() {
            if c == '<' {
                let a = self.engine.backspace();
                self.apply(a, None);
            } else {
                let a = self.engine.key(c, self.vietnamese);
                self.apply(a, Some(c));
            }
        }
        self.text.iter().collect()
    }
}

fn check(opts: Options, cases: &[(&str, &str)]) {
    for (keys, want) in cases {
        assert_eq!(Screen::new(opts).keys(keys), *want, "phím: {keys}");
    }
}

fn with(method: Method) -> Options {
    Options { method, ..Options::default() }
}

#[test]
fn telex_sentences() {
    check(
        with(Method::Telex),
        &[
            ("Tooi laf nguwowif Vieejt Nam.", "Tôi là người Việt Nam."),
            ("Coongj hoaf xax hooij chur nghiax", "Cộng hòa xã hội chủ nghĩa"),
            ("DDoocj laapj, Tuwj do, Hanhj phucs!", "Độc lập, Tự do, Hạnh phúc!"),
            ("truwowngf hocj ddaij hocj", "trường học đại học"),
            ("thuowr xuwa, quowr trachs, huow tay", "thuở xưa, quở trách, huơ tay"),
            ("thuowng thuwowng thuongw ", "thương thương thương "),
            ("muaw luaan xoawn quawng", "mưa luân xoăn quăng"),
            ("ruouwj luuw hieeuj khuyur ", "rượu lưu hiệu khuỷu "),
            ("gif giuwx gieengs giawcj gias", "gì giữ giếng giặc giá"),
            ("quyeenf quys quynhf quoocs", "quyền quý quỳnh quốc"),
            ("nguyeenx Nguyeenx NGUYEENX", "nguyễn Nguyễn NGUYỄN"),
            ("ddawks lawks DDawks Lawks ", "đắk lắk Đắk Lắk "),
            ("xoong sooocs xooong", "xông soóc xoong"),
            ("tr][ng h[i ]ng {", "trương hơi ưng Ơ"),
        ],
    );
}

#[test]
fn marks_anywhere_in_the_word() {
    check(
        with(Method::Telex),
        &[
            ("duwowcjd", "được"),
            ("dduocwj", "được"),
            ("tieengs tiengse tieesng tiesnge", "tiếng tiếng tiếng tiếng"),
            ("tranaf", "trần"),
            ("toans toasn tosan", "toán toán toán"),
            ("nguoiwf ngwoif", "người người"),
            ("did", "đi"),
        ],
    );
    let strict = Options { free_marking: false, ..with(Method::Telex) };
    check(
        strict,
        &[("toasn", "toán"), ("toans", "toans"), ("tieesng", "tiếng"), ("tranaf", "tranaf")],
    );
}

#[test]
fn repeating_a_key_undoes_it() {
    check(
        with(Method::Telex),
        &[
            ("aaa", "aa"),
            ("ass", "as"),
            ("asss", "ass"),
            ("ddd", "dd"),
            ("uww", "uw"),
            ("ww", "w"),
            ("www.", "www."),
            ("WWW.", "WWW."),
            ("uoww", "uow"),
            ("tesst ", "test "),
            ("thiss ", "this "),
            ("[[", "["),
            ("h[[", "h["),
            ("asz", "a"),
            ("az", "az"),
        ],
    );
    check(with(Method::Vni), &[("a11", "a1"), ("a66", "a6"), ("d99", "d9"), ("u77", "u7")]);
}

#[test]
fn foreign_words_come_back() {
    check(
        with(Method::Telex),
        &[
            ("windows ", "windows "),
            ("google.", "google."),
            ("data,", "data,"),
            ("tests desks ", "tests desks "),
            ("wifi web www ", "wifi web www "),
            ("user left soft banana ", "user left soft banana "),
            ("facebook email html css js ", "facebook email html css js "),
            ("new add x[0] ", "new add x[0] "),
            ("ddt HDD QDD NDD-CP ", "đt HĐ QĐ NĐ-CP "),
            ("aa aw oo ", "â ă ô "),
        ],
    );
    let keep = Options { auto_restore: false, ..with(Method::Telex) };
    check(keep, &[("windows ", "ưindows ")]);
}

#[test]
fn tone_style() {
    let keys = "hoaf khoer thuys hoafn";
    check(with(Method::Telex), &[(keys, "hòa khỏe thúy hoàn")]);
    let modern = Options { modern_tone: true, ..with(Method::Telex) };
    check(modern, &[(keys, "hoà khoẻ thuý hoàn")]);
}

#[test]
fn vni_and_viqr_and_simple_telex() {
    check(
        with(Method::Vni),
        &[
            ("To6i la2 ngu7o7i2 Vie6t5 Nam", "Tôi là người Việt Nam"),
            ("d9u7o7c5 d9uoc75 duoc759", "được được được"),
            ("a8n ma81t tra8ng", "ăn mắt trăng"),
            ("nam 2026 so 10, ", "nam 2026 so 10, "),
        ],
    );
    check(
        with(Method::Viqr),
        &[
            ("Vie^.t Nam dda^'t nu+o+'c", "Việt Nam đất nước"),
            ("a(n ma(`n", "ăn mằn"),
            ("kh. (x) ", "kh. (x) "),
        ],
    );
    check(with(Method::SimpleTelex), &[("tuw w [x] huow ", "tư w [x] huơ ")]);
}

#[test]
fn backspace_keeps_state() {
    check(
        with(Method::Telex),
        &[
            ("hoafn<", "hòa"),
            ("tieengs<<", "tiế"),
            ("tieengs<<t", "tiết"),
            ("tieengs<<<", "ti"),
            ("mas<as", "má"),
            ("vieen <j", "viện"),
            ("vieen  <j", "viên j"),
            ("<<<a", "a"),
        ],
    );
}

#[test]
fn legacy_charsets_stay_in_sync() {
    let keys = "Coongj hoaf xax hooij DDoocj laapj thuyeenf hoafn<<ngj ";
    let plain = Screen::new(with(Method::Telex)).keys(keys);
    assert_eq!(plain, "Cộng hòa xã hội Độc lập thuyền họng ");
    for cs in Charset::ALL {
        let opts = Options { charset: cs, ..with(Method::Telex) };
        assert_eq!(Screen::new(opts).keys(keys), encode(cs, &plain), "{cs:?}");
    }
}

#[test]
fn macros_expand() {
    let opts = Options { macro_on: true, ..with(Method::Telex) };
    let table = MacroTable::parse("vn:Việt Nam\nddc:địa chỉ\nas:anh sáng\nko:không");
    for (keys, want) in [
        ("o vn, ", "o Việt Nam, "),
        ("ddc ", "địa chỉ "),
        ("as ", "anh sáng "),
        ("KO ", "KHÔNG "),
        ("vna ", "vna "),
    ] {
        let mut s = Screen::new(opts);
        s.engine.macros = table.clone();
        assert_eq!(s.keys(keys), want, "{keys}");
    }
    let mut s = Screen::new(Options { macro_when_off: true, ..opts });
    s.engine.macros = table;
    s.vietnamese = false;
    assert_eq!(s.keys("vn tieengs "), "Việt Nam tieengs ");
}

/// Gõ ngẫu nhiên: engine không được hoảng và màn hình phải luôn khớp với từ engine đang giữ.
#[test]
fn random_typing_never_desyncs() {
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let pool: Vec<char> =
        "aaeeoouuiiyywwddsfrxjznnghtcmpqklvb[]{}<<<<  .,?'`~^+(*0123456789AEOUDWS".chars().collect();
    for round in 0..4000 {
        let opts = Options {
            method: Method::ALL[next(4)],
            charset: Charset::ALL[next(11)],
            free_marking: next(2) == 0,
            modern_tone: next(2) == 0,
            spell_check: next(3) != 0,
            auto_restore: next(2) == 0,
            macro_on: next(4) == 0,
            macro_when_off: false,
        };
        let mut s = Screen::new(opts);
        s.engine.macros = MacroTable::parse("vn:Việt Nam\na:á à ạ");
        let mut typed = String::new();
        for _ in 0..60 {
            let c = pool[next(pool.len())];
            typed.push(c);
            let text = s.keys(&c.to_string());
            assert!(text.ends_with(&s.engine.shown()), "vòng {round}: {typed:?} {opts:?}");
        }
    }
}
