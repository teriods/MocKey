//! Các tiện ích Win32 nhỏ: chuỗi, clipboard, hộp thoại chọn tệp, tiến trình, khởi động cùng Windows.

use super::ffi::*;
use std::path::PathBuf;
use std::ptr::{null, null_mut};

pub const APP_NAME: &str = "MộcKey";

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn from_wide(buf: &[u16]) -> String {
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

pub fn window_text(hwnd: Handle) -> String {
    unsafe {
        let mut buf = vec![0u16; GetWindowTextLengthW(hwnd) as usize + 1];
        GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        from_wide(&buf)
    }
}

pub fn set_window_text(hwnd: Handle, text: &str) {
    unsafe { SetWindowTextW(hwnd, wide(text).as_ptr()) };
}

pub fn inform(owner: Handle, text: &str) {
    unsafe { MessageBoxW(owner, wide(text).as_ptr(), wide(APP_NAME).as_ptr(), 0x40) };
}

pub fn warn(owner: Handle, text: &str) {
    unsafe { MessageBoxW(owner, wide(text).as_ptr(), wide(APP_NAME).as_ptr(), 0x30) };
}

/// Hỏi Có/Không, mặc định là Không.
pub fn confirm(owner: Handle, text: &str) -> bool {
    unsafe { MessageBoxW(owner, wide(text).as_ptr(), wide(APP_NAME).as_ptr(), 0x4 | 0x20 | 0x100) == 6 }
}

const CF_UNICODETEXT: u32 = 13;

/// Ứng dụng khác có thể đang giữ clipboard trong chốc lát nên thử lại vài lần.
fn open_clipboard(owner: Handle) -> bool {
    (0..10).any(|i| {
        if i > 0 {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        unsafe { OpenClipboard(owner) != 0 }
    })
}

pub fn clipboard_text(owner: Handle) -> Option<String> {
    if !open_clipboard(owner) {
        return None;
    }
    unsafe {
        let mem = GetClipboardData(CF_UNICODETEXT);
        let p = if mem != 0 { GlobalLock(mem) } else { null_mut() };
        let text = (!p.is_null()).then(|| {
            let s = from_wide(std::slice::from_raw_parts(p, GlobalSize(mem) / 2));
            GlobalUnlock(mem);
            s
        });
        CloseClipboard();
        text
    }
}

pub fn set_clipboard_text(owner: Handle, text: &str) -> bool {
    let data = wide(text);
    if !open_clipboard(owner) {
        return false;
    }
    unsafe {
        let mem = GlobalAlloc(2, data.len() * 2);
        let p = GlobalLock(mem);
        let mut ok = false;
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
            GlobalUnlock(mem);
            EmptyClipboard();
            ok = SetClipboardData(CF_UNICODETEXT, mem) != 0;
            if !ok {
                GlobalFree(mem);
            }
        }
        CloseClipboard();
        ok
    }
}

pub fn pick_file(owner: Handle, title: &str, save: bool) -> Option<PathBuf> {
    let mut path = [0u16; 1024];
    let title = wide(title);
    let filter = wide("Tệp văn bản (*.txt)\0*.txt\0Mọi tệp\0*.*\0");
    let ext = wide("txt");
    // OFN_NOCHANGEDIR, cộng hỏi ghi đè khi lưu hoặc bắt buộc tồn tại khi mở.
    let flags = 0x8 | if save { 0x2 } else { 0x1000 };
    let mut ofn = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        hInstance: 0,
        lpstrFilter: filter.as_ptr(),
        lpstrCustomFilter: null_mut(),
        nMaxCustFilter: 0,
        nFilterIndex: 1,
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        lpstrFileTitle: null_mut(),
        nMaxFileTitle: 0,
        lpstrInitialDir: null(),
        lpstrTitle: title.as_ptr(),
        Flags: flags,
        nFileOffset: 0,
        nFileExtension: 0,
        lpstrDefExt: ext.as_ptr(),
        lCustData: 0,
        lpfnHook: 0,
        lpTemplateName: null(),
        pvReserved: 0,
        dwReserved: 0,
        FlagsEx: 0,
    };
    let ok = unsafe { if save { GetSaveFileNameW(&mut ofn) } else { GetOpenFileNameW(&mut ofn) } };
    (ok != 0).then(|| PathBuf::from(from_wide(&path)))
}

/// Tên tệp exe (chữ thường) của tiến trình sở hữu cửa sổ.
pub fn process_name_of(hwnd: Handle) -> Option<String> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let process = OpenProcess(0x1000, 0, pid);
        if process == 0 {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(process);
        let path = from_wide(&buf);
        (ok != 0).then(|| path.rsplit('\\').next().unwrap_or("").to_lowercase())
    }
}

/// Bộ gõ tiếng Việt khác đang chạy, nếu có.
pub fn other_input_tool() -> Option<String> {
    const KNOWN: [&str; 10] = [
        "unikeynt.exe", "unikey.exe", "evkey.exe", "evkey32.exe", "evkey64.exe", "openkey.exe",
        "openkey32.exe", "openkey64.exe", "gotiengviet.exe", "vietkey.exe",
    ];
    unsafe {
        let snap = CreateToolhelp32Snapshot(2, 0);
        if snap == -1 {
            return None;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snap, &mut entry);
        let mut found = None;
        while more != 0 && found.is_none() {
            let name = from_wide(&entry.szExeFile);
            if KNOWN.contains(&name.to_lowercase().as_str()) {
                found = Some(name);
            }
            more = Process32NextW(snap, &mut entry);
        }
        CloseHandle(snap);
        found
    }
}

const RUN_VALUE: &str = "MocKey";

fn with_run_key<T>(f: impl FnOnce(Handle) -> T) -> Option<T> {
    const HKCU: Handle = 0x8000_0001u32 as i32 as isize;
    const READ_WRITE: u32 = 0x0002_0019 | 0x0002_0006;
    let sub = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    unsafe {
        let mut key = 0;
        let rc = RegCreateKeyExW(HKCU, sub.as_ptr(), 0, null(), 0, READ_WRITE, 0, &mut key, null_mut());
        if rc != 0 {
            return None;
        }
        let out = f(key);
        RegCloseKey(key);
        Some(out)
    }
}

pub fn autostart_enabled() -> bool {
    with_run_key(|key| unsafe {
        RegQueryValueExW(key, wide(RUN_VALUE).as_ptr(), 0, null_mut(), null_mut(), null_mut()) == 0
    })
    .unwrap_or(false)
}

pub fn set_autostart(on: bool) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    with_run_key(|key| unsafe {
        let name = wide(RUN_VALUE);
        if on {
            let command = wide(&format!("\"{}\" --tray", exe.display()));
            RegSetValueExW(key, name.as_ptr(), 0, 1, command.as_ptr(), command.len() as u32 * 2) == 0
        } else {
            matches!(RegDeleteValueW(key, name.as_ptr()), 0 | 2)
        }
    })
    .unwrap_or(false)
}
