//! Lớp mỏng để dựng cửa sổ và điều khiển Win32. Mọi tọa độ tính theo 96 DPI.

use super::ffi::*;
use super::util::{wide, window_text};
use crate::icon_art;
use std::ptr::{null, null_mut};

pub struct Panel {
    pub hwnd: Handle,
    font: Handle,
}

fn scale(v: i32) -> i32 {
    v * unsafe { GetDpiForSystem() } as i32 / 96
}

/// Phông chữ giao diện của Windows, tạo một lần cho cả chương trình.
fn ui_font() -> Handle {
    static FONT: std::sync::OnceLock<Handle> = std::sync::OnceLock::new();
    *FONT.get_or_init(|| unsafe {
        let mut m: NONCLIENTMETRICSW = std::mem::zeroed();
        m.cbSize = size_of::<NONCLIENTMETRICSW>() as u32;
        SystemParametersInfoW(0x29, m.cbSize, &mut m, 0);
        CreateFontIndirectW(&m.lfMessageFont)
    })
}

pub fn make_icon(size: i32, vietnamese: bool) -> Handle {
    unsafe {
        let n = size as usize;
        let mut pixels = icon_art::render(n, vietnamese);
        let info = BITMAPINFOHEADER {
            biSize: 40,
            biWidth: size,
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let mut bits = null_mut();
        let color = CreateDIBSection(0, &info, 0, &mut bits, 0, 0);
        if color == 0 || bits.is_null() {
            return 0;
        }
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits, pixels.len());
        pixels.fill(0);
        let mask = CreateBitmap(size, size, 1, 1, pixels.as_ptr());
        let icon = CreateIconIndirect(&ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: color,
        });
        DeleteObject(mask);
        DeleteObject(color);
        icon
    }
}

pub fn small_icon(vietnamese: bool) -> Handle {
    make_icon(unsafe { GetSystemMetrics(49) }, vietnamese)
}

impl Panel {
    /// Tạo cửa sổ kích thước cố định ở giữa màn hình, chưa hiện ra.
    pub fn new(class: &str, title: &str, proc: WndProc, w: i32, h: i32) -> Panel {
        unsafe {
            let instance = GetModuleHandleW(null());
            let name = wide(class);
            let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
            RegisterClassExW(&WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: 0,
                lpfnWndProc: proc,
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: instance,
                hIcon: make_icon(GetSystemMetrics(11), true),
                hCursor: LoadCursorW(0, 32512),
                hbrBackground: 16,
                lpszMenuName: null(),
                lpszClassName: name.as_ptr(),
                hIconSm: small_icon(true),
            });
            let mut r = RECT { left: 0, top: 0, right: scale(w), bottom: scale(h) };
            AdjustWindowRectEx(&mut r, style, 0, 0);
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            let x = (GetSystemMetrics(0) - w) / 2;
            let y = (GetSystemMetrics(1) - h) / 2;
            let title = wide(title);
            let hwnd = CreateWindowExW(
                0, name.as_ptr(), title.as_ptr(), style, x, y.max(0), w, h, 0, 0, instance, 0,
            );
            Panel { hwnd, font: ui_font() }
        }
    }

    fn add(&self, class: &str, text: &str, style: u32, id: u16, r: [i32; 4]) -> Handle {
        let edge = if class == "EDIT" || class == "SysListView32" { WS_EX_CLIENTEDGE } else { 0 };
        let [x, y, w, h] = r.map(scale);
        unsafe {
            let c = CreateWindowExW(
                edge, wide(class).as_ptr(), wide(text).as_ptr(), WS_CHILD | WS_VISIBLE | style, x, y,
                w, h, self.hwnd, id as Handle, GetModuleHandleW(null()), 0,
            );
            SendMessageW(c, WM_SETFONT, self.font as usize, 1);
            c
        }
    }

    pub fn group(&self, text: &str, r: [i32; 4]) {
        self.add("BUTTON", text, 7, 0, r);
    }

    pub fn label(&self, id: u16, text: &str, r: [i32; 4]) {
        self.add("STATIC", text, 0x80, id, r);
    }

    pub fn button(&self, id: u16, text: &str, r: [i32; 4]) {
        self.add("BUTTON", text, WS_TABSTOP, id, r);
    }

    pub fn check(&self, id: u16, text: &str, r: [i32; 4]) {
        self.add("BUTTON", text, WS_TABSTOP | 3, id, r);
    }

    pub fn radio(&self, id: u16, text: &str, first: bool, r: [i32; 4]) {
        let group = if first { WS_GROUP | WS_TABSTOP } else { 0 };
        self.add("BUTTON", text, group | 9, id, r);
    }

    pub fn edit(&self, id: u16, r: [i32; 4]) {
        self.add("EDIT", "", WS_TABSTOP | 0x80, id, r);
    }

    pub fn combo<'a>(&self, id: u16, items: impl Iterator<Item = &'a str>, r: [i32; 4]) {
        let c = self.add("COMBOBOX", "", WS_TABSTOP | WS_VSCROLL | 3, id, r);
        for s in items {
            unsafe { SendMessageW(c, 0x143, 0, wide(s).as_ptr() as isize) };
        }
    }

    /// Bảng hai cột chỉ chọn được một hàng.
    pub fn list(&self, id: u16, columns: [(&str, i32); 2], r: [i32; 4]) {
        let l = self.add("SysListView32", "", WS_TABSTOP | 1 | 4 | 8, id, r);
        unsafe { SendMessageW(l, 0x1036, 0x21, 0x21) };
        for (i, (text, width)) in columns.into_iter().enumerate() {
            let text = wide(text);
            let col = LVCOLUMNW {
                mask: 0x2 | 0x4,
                fmt: 0,
                cx: scale(width),
                pszText: text.as_ptr(),
                cchTextMax: 0,
                iSubItem: 0,
                iImage: 0,
                iOrder: 0,
                cxMin: 0,
                cxDefault: 0,
                cxIdeal: 0,
            };
            unsafe { SendMessageW(l, 0x1061, i, &col as *const _ as isize) };
        }
    }
}

pub fn item(hwnd: Handle, id: u16) -> Handle {
    unsafe { GetDlgItem(hwnd, id as i32) }
}

pub fn is_checked(hwnd: Handle, id: u16) -> bool {
    unsafe { SendMessageW(item(hwnd, id), 0xF0, 0, 0) == 1 }
}

pub fn set_checked(hwnd: Handle, id: u16, on: bool) {
    unsafe { SendMessageW(item(hwnd, id), 0xF1, on as usize, 0) };
}

pub fn selected(hwnd: Handle, id: u16) -> usize {
    unsafe { SendMessageW(item(hwnd, id), 0x147, 0, 0).max(0) as usize }
}

pub fn select(hwnd: Handle, id: u16, index: Option<usize>) {
    unsafe { SendMessageW(item(hwnd, id), 0x14E, index.unwrap_or(0), 0) };
}

pub fn enable(hwnd: Handle, id: u16, on: bool) {
    unsafe { EnableWindow(item(hwnd, id), on as i32) };
}

pub fn text_of(hwnd: Handle, id: u16) -> String {
    window_text(item(hwnd, id))
}

pub fn set_text(hwnd: Handle, id: u16, text: &str) {
    super::util::set_window_text(item(hwnd, id), text);
}

pub fn show(hwnd: Handle) {
    unsafe {
        ShowWindow(hwnd, 9);
        SetForegroundWindow(hwnd);
    }
}

pub fn hide(hwnd: Handle) {
    unsafe { ShowWindow(hwnd, 0) };
}

pub fn list_fill<'a>(list: Handle, rows: impl Iterator<Item = (&'a str, &'a str)>) {
    unsafe { SendMessageW(list, 0x1009, 0, 0) };
    for (i, (a, b)) in rows.enumerate() {
        for (col, text) in [a, b].into_iter().enumerate() {
            let text = wide(text);
            let item = LVITEMW {
                mask: 1,
                iItem: i as i32,
                iSubItem: col as i32,
                state: 0,
                stateMask: 0,
                pszText: text.as_ptr(),
                cchTextMax: 0,
                iImage: 0,
                lParam: 0,
                iIndent: 0,
                iGroupId: 0,
                cColumns: 0,
                puColumns: 0,
                piColFmt: 0,
                iGroup: 0,
            };
            // Cột đầu thì chèn hàng mới, cột sau thì điền vào hàng đó.
            let msg = if col == 0 { 0x104D } else { 0x104C };
            unsafe { SendMessageW(list, msg, 0, &item as *const _ as isize) };
        }
    }
}

/// Hàng đang chọn trong bảng.
pub fn list_selected(list: Handle) -> Option<usize> {
    usize::try_from(unsafe { SendMessageW(list, 0x100C, usize::MAX, 2) }).ok()
}
