//! Khai báo tối thiểu các hàm và cấu trúc Win32 mà MộcKey dùng.
//! Handle được giữ dưới dạng `isize` (cùng kích thước với con trỏ).
#![allow(non_snake_case, clippy::upper_case_acronyms, clippy::too_many_arguments)]

pub type Handle = isize;
pub type WndProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;
pub type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;
pub type WinEventProc = unsafe extern "system" fn(Handle, u32, Handle, i32, i32, u32, u32);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MSG {
    pub hwnd: Handle,
    pub message: u32,
    pub wParam: usize,
    pub lParam: isize,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: WndProc,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: Handle,
    pub hIcon: Handle,
    pub hCursor: Handle,
    pub hbrBackground: Handle,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: Handle,
}

#[repr(C)]
pub struct KBDLLHOOKSTRUCT {
    pub vkCode: u32,
    pub scanCode: u32,
    pub flags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct KEYBDINPUT {
    pub wVk: u16,
    pub wScan: u16,
    pub dwFlags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

/// `INPUT` thật là một union; phần đệm bù cho thành viên lớn nhất (MOUSEINPUT).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct INPUT {
    pub kind: u32,
    pub ki: KEYBDINPUT,
    pub pad: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LOGFONTW {
    pub metrics: [i32; 5],
    pub flags: [u8; 8],
    pub lfFaceName: [u16; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NONCLIENTMETRICSW {
    pub cbSize: u32,
    pub border_scroll_caption: [i32; 5],
    pub lfCaptionFont: LOGFONTW,
    pub small_caption: [i32; 2],
    pub lfSmCaptionFont: LOGFONTW,
    pub menu: [i32; 2],
    pub lfMenuFont: LOGFONTW,
    pub lfStatusFont: LOGFONTW,
    pub lfMessageFont: LOGFONTW,
    pub iPaddedBorderWidth: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BITMAPINFOHEADER {
    pub biSize: u32,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: u16,
    pub biBitCount: u16,
    pub biCompression: u32,
    pub biSizeImage: u32,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: u32,
    pub biClrImportant: u32,
}

#[repr(C)]
pub struct ICONINFO {
    pub fIcon: i32,
    pub xHotspot: u32,
    pub yHotspot: u32,
    pub hbmMask: Handle,
    pub hbmColor: Handle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NOTIFYICONDATAW {
    pub cbSize: u32,
    pub hWnd: Handle,
    pub uID: u32,
    pub uFlags: u32,
    pub uCallbackMessage: u32,
    pub hIcon: Handle,
    pub szTip: [u16; 128],
    pub dwState: u32,
    pub dwStateMask: u32,
    pub szInfo: [u16; 256],
    pub uVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
    pub guidItem: [u32; 4],
    pub hBalloonIcon: Handle,
}

#[repr(C)]
pub struct OPENFILENAMEW {
    pub lStructSize: u32,
    pub hwndOwner: Handle,
    pub hInstance: Handle,
    pub lpstrFilter: *const u16,
    pub lpstrCustomFilter: *mut u16,
    pub nMaxCustFilter: u32,
    pub nFilterIndex: u32,
    pub lpstrFile: *mut u16,
    pub nMaxFile: u32,
    pub lpstrFileTitle: *mut u16,
    pub nMaxFileTitle: u32,
    pub lpstrInitialDir: *const u16,
    pub lpstrTitle: *const u16,
    pub Flags: u32,
    pub nFileOffset: u16,
    pub nFileExtension: u16,
    pub lpstrDefExt: *const u16,
    pub lCustData: isize,
    pub lpfnHook: isize,
    pub lpTemplateName: *const u16,
    pub pvReserved: isize,
    pub dwReserved: u32,
    pub FlagsEx: u32,
}

#[repr(C)]
pub struct LVCOLUMNW {
    pub mask: u32,
    pub fmt: i32,
    pub cx: i32,
    pub pszText: *const u16,
    pub cchTextMax: i32,
    pub iSubItem: i32,
    pub iImage: i32,
    pub iOrder: i32,
    pub cxMin: i32,
    pub cxDefault: i32,
    pub cxIdeal: i32,
}

#[repr(C)]
pub struct LVITEMW {
    pub mask: u32,
    pub iItem: i32,
    pub iSubItem: i32,
    pub state: u32,
    pub stateMask: u32,
    pub pszText: *const u16,
    pub cchTextMax: i32,
    pub iImage: i32,
    pub lParam: isize,
    pub iIndent: i32,
    pub iGroupId: i32,
    pub cColumns: u32,
    pub puColumns: isize,
    pub piColFmt: isize,
    pub iGroup: i32,
}

#[repr(C)]
pub struct NMHDR {
    pub hwndFrom: Handle,
    pub idFrom: usize,
    pub code: i32,
}

#[repr(C)]
pub struct PROCESSENTRY32W {
    pub dwSize: u32,
    pub cntUsage: u32,
    pub th32ProcessID: u32,
    pub th32DefaultHeapID: usize,
    pub th32ModuleID: u32,
    pub cntThreads: u32,
    pub th32ParentProcessID: u32,
    pub pcPriClassBase: i32,
    pub dwFlags: u32,
    pub szExeFile: [u16; 260],
}

#[repr(C)]
pub struct INITCOMMONCONTROLSEX {
    pub dwSize: u32,
    pub dwICC: u32,
}

#[link(name = "user32")]
extern "system" {
    pub fn SetWindowsHookExW(id: i32, proc: HookProc, module: Handle, thread: u32) -> Handle;
    pub fn UnhookWindowsHookEx(hook: Handle) -> i32;
    pub fn CallNextHookEx(hook: Handle, code: i32, wp: usize, lp: isize) -> isize;
    pub fn SetWinEventHook(
        min: u32, max: u32, module: Handle, proc: WinEventProc, pid: u32, tid: u32, flags: u32,
    ) -> Handle;
    pub fn GetMessageW(msg: *mut MSG, hwnd: Handle, min: u32, max: u32) -> i32;
    pub fn TranslateMessage(msg: *const MSG) -> i32;
    pub fn DispatchMessageW(msg: *const MSG) -> isize;
    pub fn IsDialogMessageW(hwnd: Handle, msg: *const MSG) -> i32;
    pub fn PostMessageW(hwnd: Handle, msg: u32, wp: usize, lp: isize) -> i32;
    pub fn SendMessageW(hwnd: Handle, msg: u32, wp: usize, lp: isize) -> isize;
    pub fn PostQuitMessage(code: i32);
    pub fn SendInput(count: u32, inputs: *const INPUT, size: i32) -> u32;
    pub fn GetAsyncKeyState(vk: i32) -> i16;
    pub fn GetKeyState(vk: i32) -> i16;
    pub fn ToUnicodeEx(
        vk: u32, scan: u32, state: *const u8, buf: *mut u16, len: i32, flags: u32, layout: Handle,
    ) -> i32;
    pub fn GetKeyboardLayout(thread: u32) -> Handle;
    pub fn GetForegroundWindow() -> Handle;
    pub fn GetWindowThreadProcessId(hwnd: Handle, pid: *mut u32) -> u32;
    pub fn RegisterClassExW(class: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32,
        parent: Handle, menu: Handle, instance: Handle, param: isize,
    ) -> Handle;
    pub fn DestroyWindow(hwnd: Handle) -> i32;
    pub fn DefWindowProcW(hwnd: Handle, msg: u32, wp: usize, lp: isize) -> isize;
    pub fn ShowWindow(hwnd: Handle, cmd: i32) -> i32;
    pub fn SetForegroundWindow(hwnd: Handle) -> i32;
    pub fn SetWindowTextW(hwnd: Handle, text: *const u16) -> i32;
    pub fn GetWindowTextW(hwnd: Handle, buf: *mut u16, len: i32) -> i32;
    pub fn GetWindowTextLengthW(hwnd: Handle) -> i32;
    pub fn GetDlgItem(hwnd: Handle, id: i32) -> Handle;
    pub fn EnableWindow(hwnd: Handle, enable: i32) -> i32;
    pub fn SetFocus(hwnd: Handle) -> Handle;
    pub fn GetDpiForSystem() -> u32;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn AdjustWindowRectEx(rect: *mut RECT, style: u32, menu: i32, ex: u32) -> i32;
    pub fn SystemParametersInfoW(action: u32, param: u32, data: *mut NONCLIENTMETRICSW, ini: u32) -> i32;
    pub fn LoadCursorW(module: Handle, name: usize) -> Handle;
    pub fn CreateIconIndirect(info: *const ICONINFO) -> Handle;
    pub fn DestroyIcon(icon: Handle) -> i32;
    pub fn CreatePopupMenu() -> Handle;
    pub fn AppendMenuW(menu: Handle, flags: u32, id: usize, text: *const u16) -> i32;
    pub fn SetMenuDefaultItem(menu: Handle, item: u32, by_pos: u32) -> i32;
    pub fn TrackPopupMenu(
        menu: Handle, flags: u32, x: i32, y: i32, reserved: i32, hwnd: Handle, rect: isize,
    ) -> i32;
    pub fn DestroyMenu(menu: Handle) -> i32;
    pub fn GetCursorPos(p: *mut POINT) -> i32;
    pub fn RegisterHotKey(hwnd: Handle, id: i32, mods: u32, vk: u32) -> i32;
    pub fn OpenClipboard(hwnd: Handle) -> i32;
    pub fn CloseClipboard() -> i32;
    pub fn EmptyClipboard() -> i32;
    pub fn GetClipboardData(format: u32) -> Handle;
    pub fn SetClipboardData(format: u32, mem: Handle) -> Handle;
    pub fn MessageBoxW(hwnd: Handle, text: *const u16, title: *const u16, flags: u32) -> i32;
    pub fn RegisterWindowMessageW(name: *const u16) -> u32;
    pub fn FindWindowW(class: *const u16, title: *const u16) -> Handle;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> Handle;
    pub fn GetLastError() -> u32;
    pub fn CreateMutexW(attrs: isize, owner: i32, name: *const u16) -> Handle;
    pub fn CloseHandle(h: Handle) -> i32;
    pub fn GlobalAlloc(flags: u32, size: usize) -> Handle;
    pub fn GlobalFree(mem: Handle) -> Handle;
    pub fn GlobalLock(mem: Handle) -> *mut u16;
    pub fn GlobalUnlock(mem: Handle) -> i32;
    pub fn GlobalSize(mem: Handle) -> usize;
    pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    pub fn QueryFullProcessImageNameW(p: Handle, flags: u32, buf: *mut u16, len: *mut u32) -> i32;
    pub fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
    pub fn Process32FirstW(snap: Handle, entry: *mut PROCESSENTRY32W) -> i32;
    pub fn Process32NextW(snap: Handle, entry: *mut PROCESSENTRY32W) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateFontIndirectW(font: *const LOGFONTW) -> Handle;
    pub fn DeleteObject(obj: Handle) -> i32;
    pub fn CreateDIBSection(
        dc: Handle, info: *const BITMAPINFOHEADER, usage: u32, bits: *mut *mut u8, section: Handle,
        offset: u32,
    ) -> Handle;
    pub fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const u8) -> Handle;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(msg: u32, data: *const NOTIFYICONDATAW) -> i32;
}

#[link(name = "comdlg32")]
extern "system" {
    pub fn GetOpenFileNameW(ofn: *mut OPENFILENAMEW) -> i32;
    pub fn GetSaveFileNameW(ofn: *mut OPENFILENAMEW) -> i32;
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(init: *const INITCOMMONCONTROLSEX) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegCreateKeyExW(
        key: Handle, sub: *const u16, reserved: u32, class: *const u16, options: u32, access: u32,
        attrs: isize, out: *mut Handle, disposition: *mut u32,
    ) -> i32;
    pub fn RegSetValueExW(
        key: Handle, name: *const u16, reserved: u32, kind: u32, data: *const u16, len: u32,
    ) -> i32;
    pub fn RegQueryValueExW(
        key: Handle, name: *const u16, reserved: isize, kind: *mut u32, data: *mut u16,
        len: *mut u32,
    ) -> i32;
    pub fn RegDeleteValueW(key: Handle, name: *const u16) -> i32;
    pub fn RegCloseKey(key: Handle) -> i32;
}

pub const WM_CLOSE: u32 = 0x0010;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_ENDSESSION: u32 = 0x0016;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_SETICON: u32 = 0x0080;
pub const WM_NOTIFY: u32 = 0x004E;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MBUTTONDOWN: u32 = 0x0207;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_APP: u32 = 0x8000;

pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_TABSTOP: u32 = 0x0001_0000;
pub const WS_GROUP: u32 = 0x0002_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_EX_CLIENTEDGE: u32 = 0x0200;

pub const VK_BACK: u16 = 0x08;
pub const VK_TAB: u16 = 0x09;
pub const VK_RETURN: u16 = 0x0D;
pub const VK_SHIFT: u16 = 0x10;
pub const VK_CONTROL: u16 = 0x11;
pub const VK_MENU: u16 = 0x12;
pub const VK_CAPITAL: u16 = 0x14;
pub const VK_LWIN: u16 = 0x5B;
pub const VK_RWIN: u16 = 0x5C;
pub const VK_NUMPAD0: u16 = 0x60;
pub const VK_DIVIDE: u16 = 0x6F;
pub const VK_PACKET: u16 = 0xE7;

pub const KEYEVENTF_EXTENDEDKEY: u32 = 1;
pub const KEYEVENTF_KEYUP: u32 = 2;
pub const KEYEVENTF_UNICODE: u32 = 4;
pub const LLKHF_EXTENDED: u32 = 1;

const _: () = {
    assert!(size_of::<INPUT>() == if cfg!(target_pointer_width = "64") { 40 } else { 28 });
    assert!(size_of::<NONCLIENTMETRICSW>() == 504);
    #[cfg(target_pointer_width = "64")]
    {
        assert!(size_of::<NOTIFYICONDATAW>() == 976);
        assert!(size_of::<OPENFILENAMEW>() == 152);
        assert!(size_of::<WNDCLASSEXW>() == 80);
        assert!(size_of::<PROCESSENTRY32W>() == 568);
        assert!(size_of::<MSG>() == 48);
    }
};
