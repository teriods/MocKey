//! Engine gõ: nhận từng phím, trả về cách sửa đoạn chữ đang hiện trên màn hình.

use crate::charset::{self, Charset};
use crate::macros::MacroTable;
use crate::syllable::{self, Letter};
use crate::vchar::{is_vowel, Mark, Tone, VChar};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Method {
    Telex,
    SimpleTelex,
    Vni,
    Viqr,
}

impl Method {
    pub const ALL: [Method; 4] = [Method::Telex, Method::SimpleTelex, Method::Vni, Method::Viqr];

    pub fn label(self) -> &'static str {
        match self {
            Method::Telex => "Telex",
            Method::SimpleTelex => "Telex đơn giản",
            Method::Vni => "VNI",
            Method::Viqr => "VIQR",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Method::Telex => "telex",
            Method::SimpleTelex => "simple-telex",
            Method::Vni => "vni",
            Method::Viqr => "viqr",
        }
    }

    pub fn from_id(id: &str) -> Option<Method> {
        Method::ALL.into_iter().find(|m| m.id() == id)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Options {
    pub method: Method,
    pub charset: Charset,
    /// Cho gõ dấu ở cuối từ, sau cả phụ âm cuối.
    pub free_marking: bool,
    /// hoà, thuý thay vì hòa, thúy.
    pub modern_tone: bool,
    pub spell_check: bool,
    pub auto_restore: bool,
    pub macro_on: bool,
    pub macro_when_off: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            method: Method::Telex,
            charset: Charset::Unicode,
            free_marking: true,
            modern_tone: false,
            spell_check: true,
            auto_restore: true,
            macro_on: false,
            macro_when_off: false,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Action {
    /// Để phím gốc đi thẳng tới ứng dụng.
    Pass,
    /// Nuốt phím gốc, xóa lùi `back` ký tự rồi chèn `text`.
    /// `resend`: sau đó phát lại phím gốc (phím kết thúc từ).
    Edit { back: usize, text: String, resend: bool },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Key {
    Tone(Tone),
    Hat(Option<char>),
    /// w của Telex: vừa là móc vừa là trăng.
    HornBreve,
    Horn,
    Breve,
    Stroke,
    /// Phím sinh thẳng ra ơ hoặc ư.
    Insert(char),
    Literal,
}

fn classify(method: Method, c: char) -> Key {
    let lower = c.to_ascii_lowercase();
    match method {
        Method::Telex | Method::SimpleTelex => match lower {
            's' => Key::Tone(Tone::Acute),
            'f' => Key::Tone(Tone::Grave),
            'r' => Key::Tone(Tone::Hook),
            'x' => Key::Tone(Tone::Tilde),
            'j' => Key::Tone(Tone::Dot),
            'z' => Key::Tone(Tone::None),
            'a' | 'e' | 'o' => Key::Hat(Some(lower)),
            'w' => Key::HornBreve,
            'd' => Key::Stroke,
            '[' | '{' if method == Method::Telex => Key::Insert('o'),
            ']' | '}' if method == Method::Telex => Key::Insert('u'),
            _ => Key::Literal,
        },
        Method::Vni => match c {
            '0' => Key::Tone(Tone::None),
            '1' => Key::Tone(Tone::Acute),
            '2' => Key::Tone(Tone::Grave),
            '3' => Key::Tone(Tone::Hook),
            '4' => Key::Tone(Tone::Tilde),
            '5' => Key::Tone(Tone::Dot),
            '6' => Key::Hat(None),
            '7' => Key::Horn,
            '8' => Key::Breve,
            '9' => Key::Stroke,
            _ => Key::Literal,
        },
        Method::Viqr => match lower {
            '0' => Key::Tone(Tone::None),
            '\'' => Key::Tone(Tone::Acute),
            '`' => Key::Tone(Tone::Grave),
            '?' => Key::Tone(Tone::Hook),
            '~' => Key::Tone(Tone::Tilde),
            '.' => Key::Tone(Tone::Dot),
            '^' => Key::Hat(None),
            '+' | '*' => Key::Horn,
            '(' => Key::Breve,
            'd' => Key::Stroke,
            _ => Key::Literal,
        },
    }
}

/// Phím đã gõ thuộc về chữ nào, để xóa lùi biết bỏ phím nào khỏi chuỗi gốc.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Owner {
    Letter(usize),
    Tone,
}

#[derive(Clone, Debug)]
struct Word {
    letters: Vec<Letter>,
    tone: Tone,
    /// Chữ đang mang thanh; giữ nguyên khi từ không còn hợp lệ để dấu không nhảy lung tung.
    anchor: Option<usize>,
    raw: Vec<(char, Owner)>,
    /// Người dùng đã gõ lặp để bỏ dấu: phần còn lại của từ gõ nguyên văn.
    mark_off: bool,
    tone_off: bool,
}

impl Word {
    fn new() -> Word {
        Word {
            letters: Vec::new(),
            tone: Tone::None,
            anchor: None,
            raw: Vec::new(),
            mark_off: false,
            tone_off: false,
        }
    }

    fn is_possible(&self) -> bool {
        syllable::possible(&self.letters, self.tone)
    }

    fn repeats(&self, c: char) -> bool {
        self.raw.last().is_some_and(|(k, _)| k.eq_ignore_ascii_case(&c))
    }

    fn raw_text(&self) -> String {
        self.raw.iter().map(|(c, _)| *c).collect()
    }

    fn text(&self) -> String {
        self.letters
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let tone = if self.anchor == Some(i) { self.tone } else { Tone::None };
                VChar { base: l.ch, mark: l.mark, tone, upper: l.upper }.to_char()
            })
            .collect()
    }

    /// Cụm nguyên âm đang gõ: [đầu, cuối).
    fn vowels(&self) -> Option<(usize, usize)> {
        syllable::vowel_span(&self.letters)
    }

    fn push(&mut self, letter: Letter, key: char) {
        self.letters.push(letter);
        self.raw.push((key, Owner::Letter(self.letters.len() - 1)));
    }

    fn push_plain(&mut self, c: char) {
        self.push(Letter::plain(c.to_ascii_lowercase(), c.is_ascii_uppercase()), c);
    }

    /// "ưo"/"uơ" có chữ theo sau thì thành "ươ"; "thươ", "hươ" chưa có gì theo sau thì là "uơ".
    fn fix_uo(&mut self) {
        let Some((v, f)) = self.vowels() else { return };
        for i in v..f.saturating_sub(1) {
            if self.letters[i].ch != 'u' || self.letters[i + 1].ch != 'o' {
                continue;
            }
            let horns = [self.letters[i].mark, self.letters[i + 1].mark].map(|m| m == Mark::Horn);
            if i + 2 < self.letters.len() {
                if horns[0] != horns[1] && self.letters[i + 1].mark != Mark::Hat {
                    self.letters[i].mark = Mark::Horn;
                    self.letters[i + 1].mark = Mark::Horn;
                }
            } else if horns == [true, true] {
                let init: String = self.letters[..v].iter().map(|x| x.ch).collect();
                if matches!(init.as_str(), "h" | "kh" | "th") {
                    self.letters[i].mark = Mark::None;
                }
            }
        }
    }

    fn settle(&mut self, modern: bool) {
        if self.vowels().is_none() {
            self.tone = Tone::None;
            self.anchor = None;
            return;
        }
        let stale = self.tone == Tone::None
            || !self.anchor.and_then(|i| self.letters.get(i)).is_some_and(|l| is_vowel(l.ch));
        if stale || self.is_possible() {
            self.anchor = syllable::tone_position(&self.letters, modern);
        }
    }

    fn pop(&mut self) {
        let Some(last) = self.letters.len().checked_sub(1) else { return };
        self.letters.pop();
        self.raw.retain(|(_, o)| *o != Owner::Letter(last));
        if self.anchor == Some(last) {
            self.tone = Tone::None;
            self.anchor = None;
            self.raw.retain(|(_, o)| *o != Owner::Tone);
        }
        if self.letters.is_empty() {
            *self = Word::new();
        }
    }
}

/// Một từ dài hơn mức này chắc chắn không phải tiếng Việt; thôi theo dõi.
const MAX_LETTERS: usize = 40;

pub struct Engine {
    pub opts: Options,
    pub macros: MacroTable,
    word: Word,
    /// Từ ngay trước một dấu cách, để xóa lùi qua dấu cách rồi sửa tiếp được.
    previous: Option<Word>,
}

impl Engine {
    pub fn new(opts: Options) -> Engine {
        Engine { opts, macros: MacroTable::default(), word: Word::new(), previous: None }
    }

    pub fn reset(&mut self) {
        self.word = Word::new();
        self.previous = None;
    }

    /// Chữ engine tin là đang hiện trên màn hình cho từ hiện tại.
    pub fn shown(&self) -> String {
        self.encoded(&self.word.text())
    }

    fn encoded(&self, s: &str) -> String {
        s.chars().map(|c| charset::encode_char(self.opts.charset, c)).collect()
    }

    /// Xử lý một ký tự. `vietnamese = false` chỉ theo dõi từ để phục vụ gõ tắt.
    pub fn key(&mut self, c: char, vietnamese: bool) -> Action {
        self.previous = None;
        if !c.is_ascii() {
            self.reset();
            return Action::Pass;
        }
        let before = self.shown();
        if vietnamese {
            if let Some(rest) = self.undo_bracket(c) {
                let after = format!("{}{c}", self.encoded(&rest.text()));
                self.reset();
                return edit(&before, &after, c, false);
            }
            if let Some(mut next) = self.transform(c) {
                next.fix_uo();
                next.settle(self.opts.modern_tone);
                self.word = next;
                return edit(&before, &self.shown(), c, false);
            }
        }
        if !c.is_ascii_alphanumeric() {
            return self.finish_word(c, vietnamese, &before);
        }
        if self.word.letters.len() >= MAX_LETTERS {
            self.reset();
            return Action::Pass;
        }
        // "www" là địa chỉ web: trả lại chữ w đã bị dùng để hoàn tác "ư".
        if self.word.mark_off
            && self.word.letters.len() == 1
            && c.eq_ignore_ascii_case(&'w')
            && self.word.raw_text().eq_ignore_ascii_case("ww")
        {
            let upper = self.word.letters[0].upper;
            self.word.letters.push(Letter::plain('w', upper));
        }
        self.word.push_plain(c);
        if vietnamese {
            self.word.fix_uo();
        }
        self.word.settle(self.opts.modern_tone);
        edit(&before, &self.shown(), c, false)
    }

    pub fn backspace(&mut self) -> Action {
        if self.word.letters.is_empty() {
            if let Some(w) = self.previous.take() {
                self.word = w;
            }
            return Action::Pass;
        }
        let before = self.shown();
        self.word.pop();
        self.word.settle(self.opts.modern_tone);
        match edit(&before, &self.shown(), '\0', false) {
            Action::Edit { back: 1, text, .. } if text.is_empty() => Action::Pass,
            a => a,
        }
    }

    fn finish_word(&mut self, c: char, vietnamese: bool, before: &str) -> Action {
        let word = std::mem::replace(&mut self.word, Word::new());
        let o = self.opts;
        if o.macro_on && (vietnamese || o.macro_when_off) {
            let hit =
                self.macros.expand(&word.text()).or_else(|| self.macros.expand(&word.raw_text()));
            if let Some(text) = hit {
                return edit(before, &self.encoded(&text), c, true);
            }
        }
        if vietnamese && o.spell_check && o.auto_restore && should_restore(&word) {
            return edit(before, &word.raw_text(), c, true);
        }
        if c == ' ' && !word.letters.is_empty() {
            self.previous = Some(word);
        }
        Action::Pass
    }

    fn allowed(&self, w: &Word) -> bool {
        !self.opts.spell_check || w.is_possible()
    }

    /// Chọn phương án đầu tiên đúng chính tả; nếu tắt kiểm tra thì lấy phương án đầu.
    fn pick(&self, options: Vec<Word>) -> Option<Word> {
        let best = options.iter().position(Word::is_possible);
        let i = best.or((!self.opts.spell_check && !options.is_empty()).then_some(0))?;
        options.into_iter().nth(i)
    }

    fn undo_bracket(&self, c: char) -> Option<Word> {
        let Key::Insert(_) = classify(self.opts.method, c) else { return None };
        if self.word.letters.last()?.origin != Some(c) {
            return None;
        }
        let mut w = self.word.clone();
        w.pop();
        w.settle(self.opts.modern_tone);
        Some(w)
    }

    fn transform(&self, c: char) -> Option<Word> {
        match classify(self.opts.method, c) {
            Key::Literal => None,
            Key::Tone(t) => self.apply_tone(c, t),
            Key::Hat(filter) => self.apply_hat(c, filter),
            Key::HornBreve => self.apply_horn(c, true, true),
            Key::Horn => self.apply_horn(c, true, false),
            Key::Breve => self.apply_horn(c, false, true),
            Key::Stroke => self.apply_stroke(c),
            Key::Insert(base) => self.insert_horn_letter(c, base),
        }
    }

    /// Khi tắt gõ dấu tự do, phím dấu phải đi ngay sau cụm nguyên âm.
    fn reachable(&self, vowel_end: usize) -> bool {
        self.opts.free_marking || vowel_end == self.word.letters.len()
    }

    fn apply_tone(&self, c: char, t: Tone) -> Option<Word> {
        let (_, end) = self.word.vowels()?;
        if self.word.tone_off || !self.reachable(end) {
            return None;
        }
        let mut w = self.word.clone();
        if t == self.word.tone {
            // Chỉ hoàn tác khi gõ lặp liền nhau, để "tests" không thành "tets".
            if t == Tone::None || !self.word.repeats(c) {
                return None;
            }
            w.tone = Tone::None;
            w.tone_off = true;
            w.push_plain(c);
            return Some(w);
        }
        w.tone = t;
        w.anchor = syllable::tone_position(&w.letters, self.opts.modern_tone);
        w.raw.push((c, Owner::Tone));
        (t == Tone::None || self.allowed(&w)).then_some(w)
    }

    fn apply_hat(&self, c: char, filter: Option<char>) -> Option<Word> {
        if self.word.mark_off {
            return None;
        }
        let (start, end) = self.word.vowels()?;
        if !self.reachable(end) {
            return None;
        }
        let l = &self.word.letters;
        let targets: Vec<usize> = (start..end)
            .rev()
            .filter(|&i| matches!(l[i].ch, 'a' | 'e' | 'o') && filter.is_none_or(|f| f == l[i].ch))
            .collect();
        if let Some(&i) = targets.iter().find(|&&i| l[i].mark == Mark::Hat) {
            return self.undo_marks(c, &[i]);
        }
        let options = targets
            .into_iter()
            .map(|i| {
                let mut w = self.word.clone();
                w.letters[i].mark = Mark::Hat;
                if i > start && w.letters[i - 1].ch == 'u' {
                    w.letters[i - 1].mark = Mark::None;
                }
                w.raw.push((c, Owner::Letter(i)));
                w
            })
            .collect();
        self.pick(options)
    }

    fn apply_horn(&self, c: char, horn: bool, breve: bool) -> Option<Word> {
        if self.word.mark_off {
            return None;
        }
        let l = &self.word.letters;
        // Gõ lặp phím đã tự sinh ra "ư": trả về đúng chữ "w".
        if l.last().is_some_and(|x| x.origin == Some('w')) && self.word.repeats(c) {
            let mut w = self.word.clone();
            let upper = w.letters.pop()?.upper;
            w.letters.push(Letter::plain('w', upper));
            w.raw.push((c, Owner::Letter(w.letters.len() - 1)));
            w.mark_off = true;
            return Some(w);
        }
        let mut options = Vec::new();
        if let Some((start, end)) = self.word.vowels().filter(|v| self.reachable(v.1)) {
            let set = |at: &[usize], mark: Mark| {
                let mut w = self.word.clone();
                for &i in at {
                    w.letters[i].mark = mark;
                    w.raw.push((c, Owner::Letter(i)));
                    w.raw.truncate(self.word.raw.len() + 1);
                }
                w
            };
            let pair = (start..end - 1).find(|&i| l[i].ch == 'u' && l[i + 1].ch == 'o');
            if let Some(i) = pair.filter(|&i| horn && l[i + 1].mark != Mark::Horn) {
                options.push(set(&[i + 1, i], Mark::Horn));
            }
            let marked: Vec<usize> = (start..end)
                .filter(|&i| {
                    (horn && l[i].mark == Mark::Horn) || (breve && l[i].mark == Mark::Breve)
                })
                .collect();
            if options.is_empty() && !marked.is_empty() {
                return self.undo_marks(c, &marked);
            }
            for (base, mark, on) in
                [('u', Mark::Horn, horn), ('o', Mark::Horn, horn), ('a', Mark::Breve, breve)]
            {
                let hits = (start..end).filter(|&i| on && l[i].ch == base && l[i].mark != mark);
                options.extend(hits.map(|i| set(&[i], mark)));
            }
        }
        if let Some(w) = self.pick(options) {
            return Some(w);
        }
        // Telex đầy đủ: "w" đứng riêng là "ư".
        if self.opts.method == Method::Telex {
            return self.insert_letter(c, 'u', c.is_ascii_uppercase(), 'w');
        }
        None
    }

    /// Gõ lặp phím dấu: bỏ dấu trên các chữ `at` và in ra chính phím đó.
    fn undo_marks(&self, c: char, at: &[usize]) -> Option<Word> {
        if !self.word.repeats(c) {
            return None;
        }
        let mut w = self.word.clone();
        for &i in at {
            w.letters[i].mark = Mark::None;
        }
        w.mark_off = true;
        w.push_plain(c);
        Some(w)
    }

    fn apply_stroke(&self, c: char) -> Option<Word> {
        let l = &self.word.letters;
        if self.word.mark_off || l.is_empty() {
            return None;
        }
        let last = l.len() - 1;
        let is_d = |i: usize, m: Mark| l[i].ch == 'd' && l[i].mark == m;
        for i in [last, 0] {
            if is_d(i, Mark::Stroke) {
                return self.undo_marks(c, &[i]);
            }
        }
        // "dd" liền nhau luôn được, kể cả trong chữ viết tắt như HĐ, NĐ; trừ sau nguyên âm ("add").
        let adjacent = is_d(last, Mark::None) && (last == 0 || !is_vowel(l[last - 1].ch));
        let free = self.opts.free_marking && is_d(0, Mark::None);
        if !adjacent && !free {
            return None;
        }
        let i = if adjacent { last } else { 0 };
        let mut w = self.word.clone();
        w.letters[i].mark = Mark::Stroke;
        w.raw.push((c, Owner::Letter(i)));
        (adjacent || self.allowed(&w)).then_some(w)
    }

    fn insert_horn_letter(&self, c: char, base: char) -> Option<Word> {
        if self.word.mark_off {
            return None;
        }
        self.insert_letter(c, base, matches!(c, '{' | '}'), c)
    }

    fn insert_letter(&self, key: char, base: char, upper: bool, origin: char) -> Option<Word> {
        let mut w = self.word.clone();
        w.push(Letter { ch: base, mark: Mark::Horn, upper, origin: Some(origin) }, key);
        w.is_possible().then_some(w)
    }
}

fn should_restore(w: &Word) -> bool {
    if w.mark_off || w.tone_off || w.letters.is_empty() || w.raw_text() == w.text() {
        return false;
    }
    // Viết tắt toàn phụ âm có đ: đt, HĐ, QĐ.
    if w.letters.iter().all(|l| l.ch.is_ascii_lowercase() && !is_vowel(l.ch)) {
        return false;
    }
    !syllable::complete(&w.letters, w.tone)
}

/// Tính số lần xóa lùi và phần cần gõ lại để đi từ `before` sang `after`.
fn edit(before: &str, after: &str, key: char, resend: bool) -> Action {
    let same: usize = before
        .chars()
        .zip(after.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    let back = before[same..].chars().count();
    let text = &after[same..];
    let unchanged = if resend { text.is_empty() } else { text.chars().eq([key]) };
    if back == 0 && unchanged {
        return Action::Pass;
    }
    Action::Edit { back, text: text.to_string(), resend }
}
