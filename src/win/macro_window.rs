//! Cửa sổ soạn bảng gõ tắt. Mọi thay đổi được lưu và áp dụng ngay.

use super::app::{save_and_apply, with};
use super::ffi::*;
use super::ui;
use super::util::{inform, pick_file, warn};
use crate::macros::MacroTable;
use std::sync::atomic::{AtomicIsize, Ordering};

const ID_LIST: u16 = 100;
const ID_KEY: u16 = 101;
const ID_VALUE: u16 = 102;
const ID_SAVE: u16 = 103;
const ID_DELETE: u16 = 104;
const ID_IMPORT: u16 = 105;
const ID_EXPORT: u16 = 106;
const ID_CLOSE: u16 = 107;

static WINDOW: AtomicIsize = AtomicIsize::new(0);

pub fn handle() -> Handle {
    WINDOW.load(Ordering::Relaxed)
}

pub fn open() {
    if handle() == 0 {
        let p = ui::Panel::new("MocKeyMacros", "MộcKey - Bảng gõ tắt", window_proc, 480, 400);
        p.list(ID_LIST, [("Gõ tắt", 110), ("Thay bằng", 322)], [12, 12, 456, 258]);
        p.label(0, "Gõ tắt", [12, 284, 60, 18]);
        p.edit(ID_KEY, [84, 280, 110, 24]);
        p.label(0, "Thay bằng", [12, 316, 68, 18]);
        p.edit(ID_VALUE, [84, 312, 384, 24]);
        p.button(ID_SAVE, "Thêm / Sửa", [204, 278, 100, 28]);
        p.button(ID_DELETE, "Xóa", [312, 278, 80, 28]);
        p.button(ID_IMPORT, "Nhập tệp…", [12, 358, 100, 28]);
        p.button(ID_EXPORT, "Xuất tệp…", [120, 358, 100, 28]);
        p.button(ID_CLOSE, "Đóng", [378, 358, 90, 28]);
        WINDOW.store(p.hwnd, Ordering::Relaxed);
    }
    fill();
    ui::show(handle());
}

fn fill() {
    let items = with(|a| a.macros.items.clone());
    // Xuống dòng hiện thành "\n" vì ô soạn chỉ có một dòng.
    let rows: Vec<(String, String)> =
        items.into_iter().map(|(k, v)| (k, v.replace('\n', "\\n"))).collect();
    let list = ui::item(handle(), ID_LIST);
    ui::list_fill(list, rows.iter().map(|(k, v)| (k.as_str(), v.as_str())));
}

fn save_entry(h: Handle) {
    let key = ui::text_of(h, ID_KEY).trim().to_string();
    let value = ui::text_of(h, ID_VALUE).replace("\\n", "\n");
    if !MacroTable::valid_key(&key) || value.is_empty() {
        inform(h, "Từ gõ tắt chỉ gồm chữ và số, tối đa 32 ký tự, và phải có nội dung thay thế.");
        return;
    }
    with(|a| a.macros.items.insert(key, value));
    save_and_apply();
    fill();
    ui::set_text(h, ID_KEY, "");
    ui::set_text(h, ID_VALUE, "");
    unsafe { SetFocus(ui::item(h, ID_KEY)) };
}

fn import(h: Handle) {
    let Some(path) = pick_file(h, "Nhập bảng gõ tắt", false) else { return };
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => return warn(h, &format!("Không đọc được tệp:\n{e}")),
    };
    let text = crate::charset::decode_bytes(crate::charset::Charset::Unicode, &bytes);
    let table = MacroTable::parse(&text);
    let count = table.items.len();
    if count == 0 {
        return warn(h, "Tệp không có dòng nào dạng từ_tắt:nội dung.");
    }
    with(|a| a.macros.items.extend(table.items));
    save_and_apply();
    fill();
    inform(h, &format!("Đã nhập {count} mục. Mục trùng từ tắt được thay bằng bản mới."));
}

fn export(h: Handle) {
    let Some(path) = pick_file(h, "Xuất bảng gõ tắt", true) else { return };
    let text = with(|a| a.macros.to_text());
    if let Err(e) = std::fs::write(&path, text) {
        warn(h, &format!("Không ghi được tệp:\n{e}"));
    }
}

unsafe extern "system" fn window_proc(hwnd: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_COMMAND if (wp >> 16) as u16 == 0 => match wp as u16 {
            ID_SAVE => save_entry(hwnd),
            ID_DELETE => {
                let key = ui::text_of(hwnd, ID_KEY);
                if with(|a| a.macros.items.remove(key.trim())).is_some() {
                    save_and_apply();
                    fill();
                    ui::set_text(hwnd, ID_KEY, "");
                    ui::set_text(hwnd, ID_VALUE, "");
                }
            }
            ID_IMPORT => import(hwnd),
            ID_EXPORT => export(hwnd),
            ID_CLOSE | 2 => ui::hide(hwnd),
            _ => {}
        },
        WM_NOTIFY => {
            let n = &*(lp as *const NMHDR);
            // LVN_ITEMCHANGED: chọn một hàng thì đưa nội dung xuống ô soạn.
            if n.idFrom == ID_LIST as usize && n.code == -101 {
                if let Some(i) = ui::list_selected(n.hwndFrom) {
                    let row = with(|a| a.macros.items.iter().nth(i).map(|(k, v)| (k.clone(), v.clone())));
                    if let Some((k, v)) = row {
                        ui::set_text(hwnd, ID_KEY, &k);
                        ui::set_text(hwnd, ID_VALUE, &v.replace('\n', "\\n"));
                    }
                }
            }
        }
        WM_CLOSE => ui::hide(hwnd),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}
