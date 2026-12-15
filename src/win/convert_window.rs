//! Cửa sổ chuyển mã cho clipboard hoặc tệp văn bản.

use super::app::{save_and_apply, with};
use super::ffi::*;
use super::ui;
use super::util::{clipboard_text, confirm, pick_file, set_clipboard_text};
use crate::charset::{decode_bytes, encode_bytes, Charset};
use crate::convert::{convert_text, restyle, Case};
use std::path::Path;
use std::sync::atomic::{AtomicIsize, Ordering};

const ID_FROM: u16 = 100;
const ID_TO: u16 = 101;
const ID_SWAP: u16 = 102;
const ID_CLIPBOARD: u16 = 103;
const ID_FILE: u16 = 104;
const ID_SOURCE: u16 = 105;
const ID_PICK_SOURCE: u16 = 106;
const ID_TARGET: u16 = 107;
const ID_PICK_TARGET: u16 = 108;
const ID_CASE: u16 = 109;
const ID_STRIP: u16 = 110;
const ID_RESULT: u16 = 111;
const ID_CONVERT: u16 = 112;
const ID_CLOSE: u16 = 113;

static WINDOW: AtomicIsize = AtomicIsize::new(0);

pub fn handle() -> Handle {
    WINDOW.load(Ordering::Relaxed)
}

pub fn open() {
    if handle() == 0 {
        let p = ui::Panel::new("MocKeyConvert", "MộcKey - Chuyển mã", window_proc, 440, 342);
        let charsets = || Charset::ALL.iter().map(|c| c.label());
        p.group("Bảng mã", [12, 8, 416, 84]);
        p.label(0, "Từ", [26, 33, 40, 18]);
        p.combo(ID_FROM, charsets(), [72, 29, 240, 300]);
        p.label(0, "Sang", [26, 63, 40, 18]);
        p.combo(ID_TO, charsets(), [72, 59, 240, 300]);
        p.button(ID_SWAP, "Đảo chiều", [324, 43, 90, 28]);

        p.group("Văn bản", [12, 98, 416, 112]);
        p.radio(ID_CLIPBOARD, "Trong clipboard", true, [26, 117, 140, 22]);
        p.radio(ID_FILE, "Trong tệp", false, [180, 117, 120, 22]);
        p.label(0, "Nguồn", [26, 150, 44, 18]);
        p.edit(ID_SOURCE, [72, 146, 300, 24]);
        p.button(ID_PICK_SOURCE, "…", [380, 145, 34, 26]);
        p.label(0, "Lưu vào", [26, 180, 46, 18]);
        p.edit(ID_TARGET, [72, 176, 300, 24]);
        p.button(ID_PICK_TARGET, "…", [380, 175, 34, 26]);

        p.label(0, "Kiểu chữ", [26, 225, 60, 18]);
        p.combo(ID_CASE, Case::ALL.iter().map(|c| c.label()), [92, 221, 160, 200]);
        p.check(ID_STRIP, "Bỏ dấu tiếng Việt", [270, 222, 150, 22]);

        p.label(ID_RESULT, "", [12, 258, 416, 36]);
        p.button(ID_CONVERT, "Chuyển", [222, 302, 98, 28]);
        p.button(ID_CLOSE, "Đóng", [330, 302, 98, 28]);
        ui::select(p.hwnd, ID_CASE, None);
        ui::set_checked(p.hwnd, ID_CLIPBOARD, true);
        WINDOW.store(p.hwnd, Ordering::Relaxed);
        update_mode(p.hwnd);
    }
    let h = handle();
    let (from, to) = with(|a| (a.cfg.conv_from, a.cfg.conv_to));
    select_charsets(h, from, to);
    ui::set_text(h, ID_RESULT, "");
    ui::show(h);
}

fn select_charsets(h: Handle, from: Charset, to: Charset) {
    ui::select(h, ID_FROM, Charset::ALL.iter().position(|c| *c == from));
    ui::select(h, ID_TO, Charset::ALL.iter().position(|c| *c == to));
}

fn charset_at(h: Handle, id: u16) -> Charset {
    Charset::ALL[ui::selected(h, id).min(Charset::ALL.len() - 1)]
}

fn remember(h: Handle) {
    let (from, to) = (charset_at(h, ID_FROM), charset_at(h, ID_TO));
    with(|a| (a.cfg.conv_from, a.cfg.conv_to) = (from, to));
    save_and_apply();
}

fn update_mode(h: Handle) {
    let file = ui::is_checked(h, ID_FILE);
    for id in [ID_SOURCE, ID_PICK_SOURCE, ID_TARGET, ID_PICK_TARGET] {
        ui::enable(h, id, file);
    }
}

fn convert(h: Handle) -> String {
    let (from, to) = (charset_at(h, ID_FROM), charset_at(h, ID_TO));
    let case = Case::ALL[ui::selected(h, ID_CASE).min(Case::ALL.len() - 1)];
    let strip = ui::is_checked(h, ID_STRIP);
    if !ui::is_checked(h, ID_FILE) {
        let Some(text) = clipboard_text(h) else {
            return "Clipboard không có văn bản để chuyển.".into();
        };
        let out = convert_text(&text, from, to, case, strip);
        return if set_clipboard_text(h, &out) {
            format!("Đã chuyển {} ký tự. Dán ra để dùng.", text.chars().count())
        } else {
            "Không ghi được vào clipboard, hãy thử lại.".into()
        };
    }
    let (source, target) = (ui::text_of(h, ID_SOURCE), ui::text_of(h, ID_TARGET));
    if source.trim().is_empty() || target.trim().is_empty() {
        return "Hãy chọn cả tệp nguồn và tệp lưu kết quả.".into();
    }
    let bytes = match std::fs::read(source.trim()) {
        Ok(b) => b,
        Err(e) => return format!("Không đọc được tệp nguồn: {e}"),
    };
    let target = Path::new(target.trim());
    if target.exists() && !confirm(h, &format!("{} đã có sẵn. Ghi đè?", target.display())) {
        return "Chưa chuyển gì.".into();
    }
    let (out, lost) = encode_bytes(to, &restyle(&decode_bytes(from, &bytes), case, strip));
    match std::fs::write(target, out) {
        Ok(()) if lost > 0 => {
            format!("Đã lưu, nhưng {lost} ký tự không có trong {} nên thành dấu ?.", to.label())
        }
        Ok(()) => "Đã chuyển và lưu tệp.".into(),
        Err(e) => format!("Không ghi được tệp: {e}"),
    }
}

unsafe extern "system" fn window_proc(hwnd: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_COMMAND => match (wp as u16, (wp >> 16) as u16) {
            (ID_FROM | ID_TO, 1) => remember(hwnd),
            (ID_SWAP, 0) => {
                select_charsets(hwnd, charset_at(hwnd, ID_TO), charset_at(hwnd, ID_FROM));
                remember(hwnd);
            }
            (ID_CLIPBOARD | ID_FILE, 0) => update_mode(hwnd),
            (id @ (ID_PICK_SOURCE | ID_PICK_TARGET), 0) => {
                let save = id == ID_PICK_TARGET;
                let title = if save { "Lưu kết quả vào" } else { "Chọn tệp nguồn" };
                if let Some(path) = pick_file(hwnd, title, save) {
                    let edit = if save { ID_TARGET } else { ID_SOURCE };
                    ui::set_text(hwnd, edit, &path.display().to_string());
                }
            }
            (ID_CONVERT, 0) => ui::set_text(hwnd, ID_RESULT, &convert(hwnd)),
            (ID_CLOSE | 2, 0) => ui::hide(hwnd),
            _ => {}
        },
        WM_CLOSE => ui::hide(hwnd),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}
