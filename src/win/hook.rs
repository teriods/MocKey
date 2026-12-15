//! Hook bàn phím toàn hệ thống: đưa phím vào engine rồi phát lại chữ đã sửa.
//!
//! Hook chạy trên một luồng riêng để giao diện có bận cũng không làm trễ bàn phím.

use super::ffi::*;
use crate::config::{Config, ToggleKey};
use crate::engine::{Action, Engine};
use crate::macros::MacroTable;
use std::ptr::{addr_of, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Đánh dấu phím do chính MộcKey phát ra để hook bỏ qua.
const OWN_INPUT: usize = 0x4D4F_434B;
/// Mã phím không gán cho phím nào, dùng để Alt+Z không mở thanh menu của ứng dụng.
const VK_UNASSIGNED: u16 = 0xE8;

/// Ứng dụng hay tự bôi đen phần gợi ý ngay sau con trỏ.
const AUTOCOMPLETE_APPS: [&str; 9] = [
    "chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "opera.exe", "vivaldi.exe",
    "browser.exe", "coccoc.exe", "excel.exe",
];

struct State {
    engine: Option<Engine>,
    toggle: ToggleKey,
    fix_autocomplete: bool,
    /// Ctrl và Shift đang cùng được giữ, chưa có phím nào khác xen vào.
    armed: bool,
    swallowed: [bool; 256],
    /// Cửa sổ gần nhất đã tra và nó có thuộc AUTOCOMPLETE_APPS không.
    front: (Handle, bool),
}

static STATE: Mutex<State> = Mutex::new(State {
    engine: None,
    toggle: ToggleKey::CtrlShift,
    fix_autocomplete: true,
    armed: false,
    swallowed: [false; 256],
    front: (0, false),
});
static VIETNAMESE: AtomicBool = AtomicBool::new(true);
static LISTENER: AtomicIsize = AtomicIsize::new(0);

/// Gửi tới cửa sổ chính mỗi khi trạng thái bật/tắt thay đổi.
pub const WM_STATE_CHANGED: u32 = WM_APP + 1;

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn is_vietnamese() -> bool {
    VIETNAMESE.load(Ordering::Relaxed)
}

pub fn set_vietnamese(on: bool) {
    VIETNAMESE.store(on, Ordering::Relaxed);
    if let Some(e) = &mut state().engine {
        e.reset();
    }
    notify();
}

fn notify() {
    unsafe { PostMessageW(LISTENER.load(Ordering::Relaxed), WM_STATE_CHANGED, 0, 0) };
}

pub fn configure(cfg: &Config, macros: &MacroTable) {
    let mut s = state();
    let mut engine = Engine::new(cfg.opts);
    engine.macros = macros.clone();
    s.engine = Some(engine);
    s.toggle = cfg.toggle;
    s.fix_autocomplete = cfg.fix_autocomplete;
}

/// Cài hook và chạy vòng lặp thông điệp của nó. Trả về `false` nếu Windows từ chối.
pub fn start(listener: Handle) -> bool {
    LISTENER.store(listener, Ordering::Relaxed);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let keyboard = SetWindowsHookExW(13, on_keyboard, module, 0);
        let mouse = SetWindowsHookExW(14, on_mouse, module, 0);
        // EVENT_SYSTEM_FOREGROUND, gọi ngoài ngữ cảnh tiến trình kia.
        SetWinEventHook(3, 3, 0, on_foreground, 0, 0, 0);
        let _ = tx.send(keyboard != 0);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
        UnhookWindowsHookEx(keyboard);
        UnhookWindowsHookEx(mouse);
    });
    rx.recv().unwrap_or(false)
}

unsafe extern "system" fn on_foreground(_: Handle, _: u32, _: Handle, _: i32, _: i32, _: u32, _: u32) {
    forget_word();
}

unsafe extern "system" fn on_mouse(code: i32, wp: usize, lp: isize) -> isize {
    if code == 0 && matches!(wp as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
        forget_word();
    }
    CallNextHookEx(0, code, wp, lp)
}

fn forget_word() {
    let mut s = state();
    s.armed = false;
    if let Some(e) = &mut s.engine {
        e.reset();
    }
}

unsafe extern "system" fn on_keyboard(code: i32, wp: usize, lp: isize) -> isize {
    if code == 0 {
        let k = &*(lp as *const KBDLLHOOKSTRUCT);
        if k.dwExtraInfo != OWN_INPUT && on_key(wp as u32, k) {
            return 1;
        }
    }
    CallNextHookEx(0, code, wp, lp)
}

fn held(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(vk as i32) < 0 }
}

/// Một sự kiện phím cùng trạng thái các phím bổ trợ ngay trước nó.
#[derive(Clone, Copy, Default)]
struct KeyEvent {
    vk: u16,
    scan: u16,
    down: bool,
    extended: bool,
    /// Phím này vốn đang được giữ (tự lặp).
    repeat: bool,
    ctrl: bool,
    shift: bool,
    alt: bool,
    win: bool,
    ch: Option<char>,
}

#[derive(Default)]
struct Outcome {
    swallow: bool,
    toggled: bool,
    edit: Option<(usize, String, bool)>,
    /// Gõ một phím trống để Alt không mở thanh menu.
    mask_alt: bool,
}

/// Trả về `true` nếu phải nuốt phím này.
fn on_key(msg: u32, k: &KBDLLHOOKSTRUCT) -> bool {
    let shift = held(VK_SHIFT);
    let down = matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN);
    let vk = k.vkCode as u16;
    let e = KeyEvent {
        vk,
        scan: k.scanCode as u16,
        down,
        extended: k.flags & LLKHF_EXTENDED != 0,
        repeat: held(vk),
        ctrl: held(VK_CONTROL),
        shift,
        alt: held(VK_MENU),
        win: held(VK_LWIN) || held(VK_RWIN),
        ch: if down { translate(k, shift) } else { None },
    };
    let mut s = state();
    let out = decide(&mut s, &e, is_vietnamese());
    if out.toggled {
        VIETNAMESE.fetch_xor(true, Ordering::Relaxed);
        notify();
    }
    if out.mask_alt {
        send(&[key(VK_UNASSIGNED, 0, 0), key(VK_UNASSIGNED, 0, KEYEVENTF_KEYUP)]);
    }
    if let Some((back, text, resend)) = out.edit {
        let close_hint = back > 0 && s.fix_autocomplete && front_has_autocomplete(&mut s.front);
        send(&replacement(back, &text, close_hint, resend.then_some(&e)));
    }
    out.swallow
}

/// Toàn bộ logic của hook, không gọi Windows nên kiểm thử được.
fn decide(s: &mut State, e: &KeyEvent, vietnamese: bool) -> Outcome {
    let slot = (e.vk & 0xFF) as usize;
    let is_ctrl = matches!(e.vk, VK_CONTROL | 0xA2 | 0xA3);
    let is_shift = matches!(e.vk, VK_SHIFT | 0xA0 | 0xA1);
    let mut out = Outcome::default();

    if !e.down {
        if is_ctrl || is_shift {
            out.toggled = std::mem::take(&mut s.armed) && s.toggle == ToggleKey::CtrlShift;
        }
        out.swallow = std::mem::take(&mut s.swallowed[slot]);
    } else if is_ctrl || is_shift {
        if !e.repeat {
            s.armed = (is_ctrl || e.ctrl) && (is_shift || e.shift) && !e.alt && !e.win;
        }
    } else {
        s.armed = false;
        let alt_z = e.vk == b'Z' as u16 && e.alt && !e.ctrl && !e.shift && !e.win;
        if s.toggle == ToggleKey::AltZ && alt_z {
            out.toggled = !e.repeat;
            out.mask_alt = true;
            out.swallow = true;
        } else if !matches!(e.vk, VK_CAPITAL | VK_MENU | 0xA4 | 0xA5 | VK_LWIN | VK_RWIN) {
            out.edit = type_key(s, e, vietnamese);
            out.swallow = out.edit.is_some();
        }
        s.swallowed[slot] = out.swallow;
    }
    if let (true, Some(engine)) = (out.toggled, &mut s.engine) {
        engine.reset();
    }
    out
}

/// Đưa một phím thường vào engine.
fn type_key(s: &mut State, e: &KeyEvent, vietnamese: bool) -> Option<(usize, String, bool)> {
    let engine = s.engine.as_mut()?;
    if !vietnamese && !(engine.opts.macro_on && engine.opts.macro_when_off) {
        return None;
    }
    let numpad = (VK_NUMPAD0..=VK_DIVIDE).contains(&e.vk);
    let ch = match e.vk {
        _ if e.ctrl || e.alt || e.win || numpad || e.vk == VK_PACKET => None,
        VK_RETURN => Some('\n'),
        VK_TAB => Some('\t'),
        _ => e.ch,
    };
    let plain_back = e.vk == VK_BACK && !e.ctrl && !e.alt && !e.win;
    let action = match ch {
        _ if plain_back => engine.backspace(),
        Some(c) => engine.key(c, vietnamese),
        None => {
            // Mũi tên, phím tắt, F1...: con trỏ có thể đã đi chỗ khác.
            engine.reset();
            return None;
        }
    };
    match action {
        Action::Pass => None,
        Action::Edit { back, text, resend } => Some((back, text, resend)),
    }
}

/// Ký tự mà phím này sẽ gõ ra theo bố cục bàn phím của cửa sổ đang dùng.
fn translate(k: &KBDLLHOOKSTRUCT, shift: bool) -> Option<char> {
    let mut keys = [0u8; 256];
    let mut buf = [0u16; 8];
    let n = unsafe {
        if shift {
            keys[VK_SHIFT as usize] = 0x80;
        }
        keys[VK_CAPITAL as usize] = (GetKeyState(VK_CAPITAL as i32) & 1) as u8;
        let thread = GetWindowThreadProcessId(GetForegroundWindow(), null_mut());
        // Cờ 4: không làm thay đổi trạng thái phím chết của bàn phím.
        ToUnicodeEx(k.vkCode, k.scanCode, keys.as_ptr(), buf.as_mut_ptr(), 8, 4, GetKeyboardLayout(thread))
    };
    if n != 1 {
        return None;
    }
    char::from_u32(buf[0] as u32).filter(|c| !c.is_control())
}

fn front_has_autocomplete(cache: &mut (Handle, bool)) -> bool {
    unsafe {
        let hwnd = GetForegroundWindow();
        if cache.0 != hwnd {
            let name = super::util::process_name_of(hwnd).unwrap_or_default();
            *cache = (hwnd, AUTOCOMPLETE_APPS.contains(&name.as_str()));
        }
        cache.1
    }
}

fn replacement(back: usize, text: &str, close_hint: bool, resend: Option<&KeyEvent>) -> Vec<INPUT> {
    let mut out = Vec::with_capacity((back + text.len() + 2) * 2);
    let mut press = |vk: u16, scan: u16, flags: u32| {
        out.push(key(vk, scan, flags));
        out.push(key(vk, scan, flags | KEYEVENTF_KEYUP));
    };
    if close_hint {
        // Gõ một ký tự phụ để thay phần gợi ý đang bôi đen, rồi xóa luôn nó.
        press(0, 0x202F, KEYEVENTF_UNICODE);
    }
    for _ in 0..back + close_hint as usize {
        press(VK_BACK, 0x0E, 0);
    }
    for unit in text.encode_utf16() {
        match unit {
            0x0A => press(VK_RETURN, 0x1C, 0),
            0x09 => press(VK_TAB, 0x0F, 0),
            _ => press(0, unit, KEYEVENTF_UNICODE),
        }
    }
    if let Some(e) = resend {
        press(e.vk, e.scan, if e.extended { KEYEVENTF_EXTENDEDKEY } else { 0 });
    }
    out
}

fn key(vk: u16, scan: u16, flags: u32) -> INPUT {
    let ki = KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: OWN_INPUT };
    INPUT { kind: 1, ki, pad: [0; 8] }
}

fn send(inputs: &[INPUT]) {
    unsafe { SendInput(inputs.len() as u32, addr_of!(inputs[0]), size_of::<INPUT>() as i32) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Method, Options};

    /// Bàn phím và ô soạn thảo giả: áp các sự kiện phát ra như Windows sẽ làm.
    struct Bench {
        s: State,
        on: bool,
        text: String,
        ctrl: bool,
        shift: bool,
        alt: bool,
    }

    impl Bench {
        fn new(opts: Options, toggle: ToggleKey) -> Bench {
            let s = State {
                engine: Some(Engine::new(opts)),
                toggle,
                fix_autocomplete: false,
                armed: false,
                swallowed: [false; 256],
                front: (0, false),
            };
            Bench { s, on: true, text: String::new(), ctrl: false, shift: false, alt: false }
        }

        fn event(&mut self, vk: u16, ch: Option<char>, down: bool) -> bool {
            let (ctrl, shift, alt) = (self.ctrl, self.shift, self.alt);
            let e = KeyEvent { vk, ch, down, ctrl, shift, alt, ..Default::default() };
            let out = decide(&mut self.s, &e, self.on);
            self.on ^= out.toggled;
            match vk {
                0xA2 => self.ctrl = down,
                0xA0 => self.shift = down,
                0xA4 => self.alt = down,
                _ => {}
            }
            let sent = out.edit.map(|(back, text, resend)| {
                replacement(back, &text, false, resend.then_some(&e))
            });
            for i in sent.iter().flatten().filter(|i| i.ki.dwFlags & KEYEVENTF_KEYUP == 0) {
                assert_eq!(i.ki.dwExtraInfo, OWN_INPUT);
                if i.ki.dwFlags & KEYEVENTF_UNICODE != 0 {
                    self.text.push(char::from_u32(i.ki.wScan as u32).unwrap());
                } else {
                    self.app_gets(i.ki.wVk, ch);
                }
            }
            if down && !out.swallow && !self.ctrl && !self.alt {
                self.app_gets(vk, ch);
            }
            out.swallow
        }

        fn app_gets(&mut self, vk: u16, ch: Option<char>) {
            match vk {
                VK_BACK => drop(self.text.pop()),
                VK_RETURN => self.text.push('\n'),
                _ => self.text.extend(ch),
            }
        }

        fn tap(&mut self, vk: u16, ch: Option<char>) {
            let down = self.event(vk, ch, true);
            // Phím nhấn bị nuốt thì phím nhả cũng phải bị nuốt, và ngược lại.
            assert_eq!(self.event(vk, ch, false), down);
        }

        fn keys(&mut self, keys: &str) -> &str {
            self.text.clear();
            for c in keys.chars() {
                match c {
                    '<' => self.tap(VK_BACK, None),
                    '\n' => self.tap(VK_RETURN, None),
                    _ => self.tap(c.to_ascii_uppercase() as u16, Some(c)),
                }
            }
            &self.text
        }
    }

    const CTRL: u16 = 0xA2;
    const SHIFT: u16 = 0xA0;
    const ALT: u16 = 0xA4;
    const LEFT: u16 = 0x25;

    #[test]
    fn types_through_the_hook() {
        let mut b = Bench::new(Options::default(), ToggleKey::CtrlShift);
        assert_eq!(b.keys("Tieengs Vieejt windows\nxin "), "Tiếng Việt windows\nxin ");
        assert_eq!(b.keys("tieengs<<t mas<as "), "tiết má ");
    }

    #[test]
    fn ctrl_shift_alone_toggles() {
        let mut b = Bench::new(Options::default(), ToggleKey::CtrlShift);
        for (first, second) in [(CTRL, SHIFT), (SHIFT, CTRL)] {
            for (want_on, want) in [(false, "as "), (true, "á ")] {
                b.event(first, None, true);
                b.event(second, None, true);
                b.event(first, None, false);
                b.event(second, None, false);
                assert_eq!(b.on, want_on);
                assert_eq!(b.keys("as "), want);
            }
        }
    }

    #[test]
    fn shortcuts_do_not_toggle() {
        let mut b = Bench::new(Options::default(), ToggleKey::CtrlShift);
        b.event(CTRL, None, true);
        b.event(SHIFT, None, true);
        b.tap(LEFT, None);
        b.event(SHIFT, None, false);
        b.event(CTRL, None, false);
        assert!(b.on);
        // Chỉ Shift hoặc chỉ Ctrl cũng không.
        b.event(SHIFT, None, true);
        b.event(SHIFT, None, false);
        assert!(b.on);
    }

    #[test]
    fn alt_z_toggles_and_is_hidden_from_the_app() {
        let mut b = Bench::new(Options::default(), ToggleKey::AltZ);
        b.event(ALT, None, true);
        assert!(b.event(b'Z' as u16, Some('z'), true));
        assert!(b.event(b'Z' as u16, Some('z'), false));
        b.event(ALT, None, false);
        assert!(!b.on);
        assert_eq!(b.keys("as "), "as ");
    }

    #[test]
    fn moving_the_caret_ends_the_word() {
        let mut b = Bench::new(Options::default(), ToggleKey::CtrlShift);
        b.keys("a");
        b.tap(LEFT, None);
        b.tap(b'S' as u16, Some('s'));
        assert_eq!(b.text, "as");
    }

    #[test]
    fn numpad_digits_are_not_vni_marks() {
        let opts = Options { method: Method::Vni, ..Options::default() };
        let mut b = Bench::new(opts, ToggleKey::CtrlShift);
        b.keys("a");
        b.tap(VK_NUMPAD0 + 1, Some('1'));
        assert_eq!(b.text, "a1");
        assert_eq!(b.keys("a1"), "á");
    }

    #[test]
    fn autocomplete_hint_is_replaced_then_erased() {
        let sent = replacement(2, "é", true, None);
        let downs: Vec<(u16, u16)> =
            sent.iter().step_by(2).map(|i| (i.ki.wVk, i.ki.wScan)).collect();
        let back = (VK_BACK, 0x0E);
        assert_eq!(downs, [(0, 0x202F), back, back, back, (0, 'é' as u16)]);
    }
}
