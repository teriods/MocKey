//! Bảng điều khiển, icon khay hệ thống và vòng đời chương trình.

use super::ffi::*;
use super::util::{self, inform, warn, wide, APP_NAME};
use super::{convert_window, hook, macro_window, ui};
use crate::charset::Charset;
use crate::config::{Config, ToggleKey};
use crate::convert::{convert_text, Case};
use crate::engine::Method;
use crate::macros::MacroTable;
use std::cell::RefCell;
use std::path::PathBuf;
use std::ptr::null;
use std::sync::OnceLock;

const CLASS: &str = "MocKeyMain";
const WM_TRAY: u32 = WM_APP + 2;
/// Bản chạy thứ hai gửi thông điệp này để bản đang chạy hiện bảng điều khiển.
const WM_SHOW_PANEL: u32 = WM_APP + 3;

const ID_STATUS: u16 = 100;
const ID_METHOD: u16 = 101;
const ID_CHARSET: u16 = 102;
const ID_CTRL_SHIFT: u16 = 103;
const ID_ALT_Z: u16 = 104;
const ID_FREE: u16 = 110;
const ID_MODERN: u16 = 111;
const ID_SPELL: u16 = 112;
const ID_RESTORE: u16 = 113;
const ID_FIX_HINT: u16 = 114;
const ID_MACRO_ON: u16 = 120;
const ID_MACRO_OFF_TOO: u16 = 121;
const ID_AUTOSTART: u16 = 130;
const ID_SHOW_ON_START: u16 = 131;
const ID_OPEN_MACROS: u16 = 140;
const ID_OPEN_CONVERT: u16 = 141;
const ID_CLOSE: u16 = 142;
const ID_EXIT: u16 = 143;
const ID_OPEN_PANEL: u16 = 144;
const ID_QUICK_CONVERT: u16 = 145;
/// Các mục kiểu gõ và bảng mã trong menu khay.
const ID_MENU_METHOD: u16 = 200;
const ID_MENU_CHARSET: u16 = 300;

const HOTKEY_CONVERT: usize = 1;
const HOTKEY_QUICK: usize = 2;

pub struct App {
    pub cfg: Config,
    pub macros: MacroTable,
    dir: PathBuf,
    main: Handle,
    tray_icon: Handle,
    skip_next_click: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Mượn trạng thái chương trình. Không gọi hàm Win32 nào phát thông điệp bên trong `f`.
pub fn with<T>(f: impl FnOnce(&mut App) -> T) -> T {
    APP.with(|a| f(a.borrow_mut().as_mut().expect("chương trình đã khởi động")))
}

/// Thư mục dữ liệu: cạnh tệp exe nếu ở đó có sẵn mockey.ini, nếu không thì %APPDATA%\MocKey.
fn data_dir() -> PathBuf {
    let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from));
    if let Some(dir) = beside.filter(|d| d.join("mockey.ini").exists()) {
        return dir;
    }
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default().join("MocKey")
}

/// Lưu cấu hình và gõ tắt, rồi áp dụng ngay cho bàn phím.
pub fn save_and_apply() {
    let (cfg, macros, dir) = with(|a| (a.cfg.clone(), a.macros.clone(), a.dir.clone()));
    hook::configure(&cfg, &macros);
    let saved = std::fs::create_dir_all(&dir)
        .and_then(|_| std::fs::write(dir.join("mockey.ini"), cfg.to_text()))
        .and_then(|_| std::fs::write(dir.join("macros.txt"), macros.to_text()));
    if let Err(e) = saved {
        warn(with(|a| a.main), &format!("Không lưu được cấu hình vào {}:\n{e}", dir.display()));
    }
}

pub fn run() {
    let tray_only = std::env::args().any(|a| a == "--tray");
    unsafe {
        CreateMutexW(0, 0, wide("Local\\MocKeySingleInstance").as_ptr());
        if GetLastError() == 183 {
            PostMessageW(FindWindowW(wide(CLASS).as_ptr(), null()), WM_SHOW_PANEL, 0, 0);
            return;
        }
        // Bảng danh sách và các điều khiển chuẩn.
        InitCommonControlsEx(&INITCOMMONCONTROLSEX { dwSize: 8, dwICC: 0x1 | 0x4000 });
    }
    let dir = data_dir();
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_default();
    let cfg = Config::parse(&read("mockey.ini"));
    let macros = MacroTable::parse(&read("macros.txt"));

    let panel = ui::Panel::new(CLASS, "MộcKey - Bộ gõ tiếng Việt", window_proc, 440, 494);
    let main = panel.hwnd;
    build(&panel);
    hook::configure(&cfg, &macros);
    hook::set_vietnamese(cfg.vietnamese);
    let show_panel = cfg.show_on_start && !tray_only;
    APP.with(|a| {
        *a.borrow_mut() =
            Some(App { cfg, macros, dir, main, tray_icon: 0, skip_next_click: false });
    });
    if !hook::start(main) {
        warn(0, "Windows không cho cài hook bàn phím nên MộcKey không thể chạy.");
        return;
    }
    refresh();
    update_tray(NIM_ADD);
    unsafe {
        // Ctrl+Shift+F6 và Ctrl+Shift+F9. Nếu ứng dụng khác đã giữ phím thì vẫn còn menu khay.
        RegisterHotKey(main, HOTKEY_CONVERT as i32, 0x6, 0x75);
        RegisterHotKey(main, HOTKEY_QUICK as i32, 0x6, 0x78);
    }
    if show_panel {
        ui::show(main);
    }
    if let Some(name) = util::other_input_tool() {
        let text = format!(
            "{name} đang chạy. Hai bộ gõ cùng xử lý bàn phím sẽ làm chữ bị sai.\n\
             Hãy thoát {name} rồi dùng MộcKey."
        );
        if show_panel {
            warn(main, &text);
        } else {
            balloon(&text);
        }
    }
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            let windows = [main, macro_window::handle(), convert_window::handle()];
            if !windows.iter().any(|&w| w != 0 && IsDialogMessageW(w, &msg) != 0) {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn build(p: &ui::Panel) {
    p.button(ID_STATUS, "", [12, 12, 416, 34]);

    p.group("Cách gõ", [12, 54, 416, 116]);
    p.label(0, "Kiểu gõ", [26, 79, 90, 18]);
    p.combo(ID_METHOD, Method::ALL.iter().map(|m| m.label()), [124, 75, 290, 200]);
    p.label(0, "Bảng mã", [26, 109, 90, 18]);
    p.combo(ID_CHARSET, Charset::ALL.iter().map(|c| c.label()), [124, 105, 290, 300]);
    p.label(0, "Phím bật/tắt", [26, 139, 90, 18]);
    p.radio(ID_CTRL_SHIFT, "Ctrl + Shift", true, [124, 137, 110, 22]);
    p.radio(ID_ALT_Z, "Alt + Z", false, [244, 137, 100, 22]);

    p.group("Tùy chọn gõ", [12, 178, 416, 140]);
    let row = |i: i32| [26, 196 + i * 23, 390, 22];
    p.check(ID_FREE, "Cho gõ dấu ở cuối từ (toans → toán)", row(0));
    p.check(ID_MODERN, "Đặt dấu kiểu mới: hoà, thuý thay vì hòa, thúy", row(1));
    p.check(ID_SPELL, "Kiểm tra chính tả", row(2));
    p.check(ID_RESTORE, "Tự trả lại phím gốc khi từ không phải tiếng Việt", row(3));
    p.check(ID_FIX_HINT, "Sửa lỗi lặp chữ do gợi ý của trình duyệt và Excel", row(4));

    p.group("Gõ tắt", [12, 326, 416, 50]);
    p.check(ID_MACRO_ON, "Bật gõ tắt", [26, 345, 100, 22]);
    p.check(ID_MACRO_OFF_TOO, "Cả khi tắt tiếng Việt", [130, 345, 160, 22]);
    p.button(ID_OPEN_MACROS, "Bảng gõ tắt…", [304, 343, 112, 26]);

    p.group("Hệ thống", [12, 384, 416, 64]);
    p.check(ID_AUTOSTART, "Khởi động cùng Windows", [26, 401, 390, 22]);
    p.check(ID_SHOW_ON_START, "Hiện bảng này khi mở MộcKey", [26, 422, 390, 22]);

    p.button(ID_OPEN_CONVERT, "Chuyển mã…", [12, 456, 112, 28]);
    p.button(ID_CLOSE, "Đóng", [222, 456, 98, 28]);
    p.button(ID_EXIT, "Thoát", [330, 456, 98, 28]);
}

/// Đưa cấu hình lên các điều khiển.
fn refresh() {
    let (h, c) = with(|a| (a.main, a.cfg.clone()));
    let o = &c.opts;
    let status = if c.vietnamese { "Tiếng Việt: BẬT" } else { "Tiếng Việt: TẮT" };
    ui::set_text(h, ID_STATUS, status);
    ui::select(h, ID_METHOD, Method::ALL.iter().position(|m| *m == o.method));
    ui::select(h, ID_CHARSET, Charset::ALL.iter().position(|x| *x == o.charset));
    for (id, on) in [
        (ID_CTRL_SHIFT, c.toggle == ToggleKey::CtrlShift),
        (ID_ALT_Z, c.toggle == ToggleKey::AltZ),
        (ID_FREE, o.free_marking),
        (ID_MODERN, o.modern_tone),
        (ID_SPELL, o.spell_check),
        (ID_RESTORE, o.auto_restore),
        (ID_FIX_HINT, c.fix_autocomplete),
        (ID_MACRO_ON, o.macro_on),
        (ID_MACRO_OFF_TOO, o.macro_when_off),
        (ID_AUTOSTART, util::autostart_enabled()),
        (ID_SHOW_ON_START, c.show_on_start),
    ] {
        ui::set_checked(h, id, on);
    }
    ui::enable(h, ID_RESTORE, o.spell_check);
    ui::enable(h, ID_MACRO_OFF_TOO, o.macro_on);
}

/// Đọc lại toàn bộ điều khiển vào cấu hình sau mỗi lần người dùng bấm.
fn collect(h: Handle) {
    let on = |id| ui::is_checked(h, id);
    let method = Method::ALL[ui::selected(h, ID_METHOD).min(Method::ALL.len() - 1)];
    let charset = Charset::ALL[ui::selected(h, ID_CHARSET).min(Charset::ALL.len() - 1)];
    let toggle = if on(ID_ALT_Z) { ToggleKey::AltZ } else { ToggleKey::CtrlShift };
    let flags = [
        ID_FREE, ID_MODERN, ID_SPELL, ID_RESTORE, ID_MACRO_ON, ID_MACRO_OFF_TOO, ID_FIX_HINT,
        ID_SHOW_ON_START,
    ]
    .map(on);
    with(|a| {
        let o = &mut a.cfg.opts;
        o.method = method;
        o.charset = charset;
        [
            o.free_marking, o.modern_tone, o.spell_check, o.auto_restore, o.macro_on,
            o.macro_when_off, a.cfg.fix_autocomplete, a.cfg.show_on_start,
        ] = flags;
        a.cfg.toggle = toggle;
    });
    commit();
}

fn commit() {
    save_and_apply();
    refresh();
    update_tray(NIM_MODIFY);
}

const NIM_ADD: u32 = 0;
const NIM_MODIFY: u32 = 1;
const NIM_DELETE: u32 = 2;

fn tray_data(hwnd: Handle) -> NOTIFYICONDATAW {
    let mut d: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    d.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    d.hWnd = hwnd;
    d.uID = 1;
    d
}

fn copy_wide(dst: &mut [u16], text: &str) {
    let last = dst.len() - 1;
    for (d, s) in dst[..last].iter_mut().zip(text.encode_utf16()) {
        *d = s;
    }
}

fn update_tray(message: u32) {
    let (hwnd, cfg, old) = with(|a| (a.main, a.cfg.clone(), a.tray_icon));
    let mut d = tray_data(hwnd);
    d.uFlags = 0x1 | 0x2 | 0x4;
    d.uCallbackMessage = WM_TRAY;
    d.hIcon = ui::small_icon(cfg.vietnamese);
    let tip = if cfg.vietnamese {
        format!("{APP_NAME}: {}, {}", cfg.opts.method.label(), cfg.opts.charset.label())
    } else {
        format!("{APP_NAME}: đang tắt tiếng Việt")
    };
    copy_wide(&mut d.szTip, &tip);
    unsafe {
        Shell_NotifyIconW(message, &d);
        DestroyIcon(old);
    }
    with(|a| a.tray_icon = d.hIcon);
}

pub fn balloon(text: &str) {
    let mut d = tray_data(with(|a| a.main));
    d.uFlags = 0x10;
    d.dwInfoFlags = 1;
    copy_wide(&mut d.szInfo, text);
    copy_wide(&mut d.szInfoTitle, APP_NAME);
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &d) };
}

fn tray_menu(hwnd: Handle) {
    const CHECKED: u32 = 0x8;
    const POPUP: u32 = 0x10;
    const SEPARATOR: u32 = 0x800;
    let cfg = with(|a| a.cfg.clone());
    let mark = |on: bool| if on { CHECKED } else { 0 };
    unsafe {
        let add = |menu: Handle, flags: u32, id: usize, text: &str| {
            AppendMenuW(menu, flags, id, wide(text).as_ptr());
        };
        let (menu, methods, charsets) = (CreatePopupMenu(), CreatePopupMenu(), CreatePopupMenu());
        for (i, m) in Method::ALL.iter().enumerate() {
            add(methods, mark(*m == cfg.opts.method), ID_MENU_METHOD as usize + i, m.label());
        }
        for (i, c) in Charset::ALL.iter().enumerate() {
            // '&' trong nhãn NCR phải nhân đôi, nếu không menu hiểu là phím tắt.
            let label = c.label().replace('&', "&&");
            add(charsets, mark(*c == cfg.opts.charset), ID_MENU_CHARSET as usize + i, &label);
        }
        add(menu, mark(cfg.vietnamese), ID_STATUS as usize, "Gõ tiếng Việt");
        add(menu, POPUP, methods as usize, "Kiểu gõ");
        add(menu, POPUP, charsets as usize, "Bảng mã");
        add(menu, SEPARATOR, 0, "");
        add(menu, 0, ID_OPEN_PANEL as usize, "Bảng điều khiển…");
        add(menu, 0, ID_OPEN_MACROS as usize, "Bảng gõ tắt…");
        add(menu, 0, ID_OPEN_CONVERT as usize, "Bộ chuyển mã…\tCtrl+Shift+F6");
        add(menu, 0, ID_QUICK_CONVERT as usize, "Chuyển mã clipboard\tCtrl+Shift+F9");
        add(menu, SEPARATOR, 0, "");
        add(menu, 0, ID_EXIT as usize, "Thoát");
        SetMenuDefaultItem(menu, ID_OPEN_PANEL as u32, 0);
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        // Không có dòng này thì menu không tự đóng khi bấm ra ngoài.
        SetForegroundWindow(hwnd);
        let id = TrackPopupMenu(menu, 0x100 | 0x2, p.x, p.y, 0, hwnd, 0);
        DestroyMenu(menu);
        if id > 0 {
            command(hwnd, id as u16);
        }
    }
}

fn quick_convert(hwnd: Handle) {
    let (from, to) = with(|a| (a.cfg.conv_from, a.cfg.conv_to));
    let done = util::clipboard_text(hwnd)
        .map(|t| convert_text(&t, from, to, Case::Keep, false))
        .is_some_and(|t| util::set_clipboard_text(hwnd, &t));
    balloon(&if done {
        format!("Đã chuyển clipboard từ {} sang {}.", from.label(), to.label())
    } else {
        "Clipboard không có văn bản để chuyển.".to_string()
    });
}

fn command(hwnd: Handle, id: u16) {
    match id {
        ID_STATUS => hook::set_vietnamese(!hook::is_vietnamese()),
        ID_OPEN_PANEL => ui::show(hwnd),
        ID_OPEN_MACROS => macro_window::open(),
        ID_OPEN_CONVERT => convert_window::open(),
        ID_QUICK_CONVERT => quick_convert(hwnd),
        ID_CLOSE => ui::hide(hwnd),
        ID_EXIT => unsafe {
            DestroyWindow(hwnd);
        },
        ID_AUTOSTART => {
            if !util::set_autostart(ui::is_checked(hwnd, ID_AUTOSTART)) {
                inform(hwnd, "Windows không cho thay đổi danh sách khởi động cùng máy.");
            }
            refresh();
        }
        ID_CTRL_SHIFT..=ID_SHOW_ON_START => collect(hwnd),
        _ => {
            let i = id.wrapping_sub(ID_MENU_METHOD) as usize;
            let j = id.wrapping_sub(ID_MENU_CHARSET) as usize;
            if let Some(m) = Method::ALL.get(i) {
                with(|a| a.cfg.opts.method = *m);
            } else if let Some(c) = Charset::ALL.get(j) {
                with(|a| a.cfg.opts.charset = *c);
            } else {
                return;
            }
            commit();
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();
    let taskbar = *TASKBAR_CREATED
        .get_or_init(|| RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
    // Trong lúc dựng cửa sổ chưa có trạng thái chương trình.
    if APP.with(|a| a.try_borrow().map_or(true, |a| a.is_none())) {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    match msg {
        WM_COMMAND => {
            let (id, code) = (wp as u16, (wp >> 16) as u16);
            let combo = matches!(id, ID_METHOD | ID_CHARSET);
            if combo && code == 1 {
                collect(hwnd);
            } else if id == 2 {
                // Phím Esc.
                ui::hide(hwnd);
            } else if !combo && code == 0 {
                command(hwnd, id);
            }
        }
        hook::WM_STATE_CHANGED => {
            with(|a| a.cfg.vietnamese = hook::is_vietnamese());
            save_and_apply();
            refresh();
            update_tray(NIM_MODIFY);
        }
        WM_TRAY => match lp as u32 {
            WM_LBUTTONUP => {
                if !with(|a| std::mem::take(&mut a.skip_next_click)) {
                    command(hwnd, ID_STATUS);
                }
            }
            WM_LBUTTONDBLCLK => {
                // Lần bấm đầu của bấm đúp đã đổi trạng thái, trả lại như cũ rồi mở bảng.
                with(|a| a.skip_next_click = true);
                command(hwnd, ID_STATUS);
                ui::show(hwnd);
            }
            WM_RBUTTONUP => tray_menu(hwnd),
            _ => {}
        },
        WM_HOTKEY if wp == HOTKEY_CONVERT => convert_window::open(),
        WM_HOTKEY if wp == HOTKEY_QUICK => quick_convert(hwnd),
        WM_SHOW_PANEL => ui::show(hwnd),
        WM_CLOSE => ui::hide(hwnd),
        WM_DESTROY => {
            Shell_NotifyIconW(NIM_DELETE, &tray_data(hwnd));
            PostQuitMessage(0);
        }
        m if m == taskbar => update_tray(NIM_ADD),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}
