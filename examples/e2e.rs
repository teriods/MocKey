//! Chạy thử mockey.exe thật với phím thật, trên một desktop Windows riêng để không đụng tới
//! các cửa sổ và bộ gõ đang mở.
//!
//! Cách dùng: cargo run --example e2e -- <đường dẫn mockey.exe> <thư mục kết quả>
//! Màn hình chuyển sang desktop trống trong vài giây rồi tự quay lại.

use mockey::config::Config;
use mockey::win::ffi::*;
use mockey::win::util::{wide, window_text};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

#[repr(C)]
#[derive(Default)]
struct StartupInfo {
    cb: u32,
    reserved: isize,
    desktop: isize,
    title: isize,
    geometry: [u32; 8],
    show: u16,
    reserved2: [u16; 3],
    reserved3: isize,
    std: [Handle; 3],
}

#[link(name = "user32")]
extern "system" {
    fn CreateDesktopW(n: *const u16, d: isize, m: isize, f: u32, access: u32, a: isize) -> Handle;
    fn OpenDesktopW(name: *const u16, flags: u32, inherit: i32, access: u32) -> Handle;
    fn SwitchDesktop(desktop: Handle) -> i32;
    fn PrintWindow(hwnd: Handle, dc: Handle, flags: u32) -> i32;
    fn GetDC(hwnd: Handle) -> Handle;
    fn GetWindowRect(hwnd: Handle, r: *mut RECT) -> i32;
    fn PeekMessageW(msg: *mut MSG, hwnd: Handle, min: u32, max: u32, remove: u32) -> i32;
    fn VkKeyScanW(c: u16) -> i16;
    fn MapVirtualKeyW(code: u32, kind: u32) -> u32;
    fn SetProcessDPIAware() -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn SelectObject(dc: Handle, obj: Handle) -> Handle;
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateProcessW(
        app: *const u16, cmd: *mut u16, pa: isize, ta: isize, inherit: i32, flags: u32, env: isize,
        dir: *const u16, si: *const StartupInfo, pi: *mut [isize; 3],
    ) -> i32;
    fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
    fn TerminateProcess(h: Handle, code: u32) -> i32;
}

const DESKTOP: &str = "mockey_test";
const ALL_ACCESS: u32 = 0x1000_0000;

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("child") => child(Path::new(&args[2]), Path::new(&args[3])),
        Some("watchdog") => {
            thread::sleep(Duration::from_secs(45));
            go_home();
        }
        Some(exe) => parent(exe, &args[2]),
        None => eprintln!("e2e <mockey.exe> <thư mục kết quả>"),
    }
}

fn go_home() {
    unsafe { SwitchDesktop(OpenDesktopW(wide("Default").as_ptr(), 0, 0, 0x100)) };
}

fn parent(exe: &str, out: &str) {
    let me = env::current_exe().unwrap();
    let mut watchdog = Command::new(&me).arg("watchdog").spawn().unwrap();
    let log = Path::new(out).join("log.txt");
    let _ = fs::remove_file(&log);
    unsafe {
        let desktop = CreateDesktopW(wide(DESKTOP).as_ptr(), 0, 0, 0, ALL_ACCESS, 0);
        assert!(desktop != 0, "không tạo được desktop: {}", GetLastError());
        let name = wide(DESKTOP);
        let si = StartupInfo {
            cb: size_of::<StartupInfo>() as u32,
            desktop: name.as_ptr() as isize,
            ..Default::default()
        };
        let mut pi = [0isize; 3];
        let mut cmd = wide(&format!("\"{}\" child \"{exe}\" \"{out}\"", me.display()));
        let ok = CreateProcessW(null(), cmd.as_mut_ptr(), 0, 0, 0, 0, 0, null(), &si, &mut pi);
        assert!(ok != 0, "không chạy được tiến trình con: {}", GetLastError());
        if WaitForSingleObject(pi[0], 40_000) != 0 {
            TerminateProcess(pi[0], 1);
            println!("QUÁ GIỜ");
        }
    }
    go_home();
    let _ = watchdog.kill();
    println!("{}", fs::read_to_string(log).unwrap_or_else(|_| "không có log".into()));
}

struct Test {
    edit: Handle,
    log: String,
    failed: usize,
    out: PathBuf,
}

fn pump(ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    let mut msg = MSG::default();
    loop {
        while unsafe { PeekMessageW(&mut msg, 0, 0, 0, 1) } != 0 {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if Instant::now() >= end {
            return;
        }
        thread::sleep(Duration::from_millis(1));
    }
}

fn press(vk: u16, up: bool) {
    let ki = KEYBDINPUT {
        wVk: vk,
        wScan: unsafe { MapVirtualKeyW(vk as u32, 0) } as u16,
        dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
        ..Default::default()
    };
    unsafe { SendInput(1, &INPUT { kind: 1, ki, pad: [0; 8] }, size_of::<INPUT>() as i32) };
}

fn tap(vk: u16) {
    press(vk, false);
    press(vk, true);
}

impl Test {
    fn say(&mut self, line: String) {
        self.log.push_str(&line);
        self.log.push('\n');
        let _ = fs::write(self.out.join("log.txt"), &self.log);
    }

    fn check(&mut self, name: &str, got: &str, want: &str) {
        let ok = got == want;
        self.failed += !ok as usize;
        let mark = if ok { "ok  " } else { "SAI " };
        self.say(format!("{mark} {name}: {got:?}{}", if ok { String::new() } else { format!(" cần {want:?}") }));
    }

    /// Gõ một chuỗi; '<' là Backspace, '\n' là Enter.
    fn type_keys(&self, keys: &str) -> String {
        unsafe { SendMessageW(self.edit, 0xB1, 0, -1) };
        tap(0x2E);
        // Mũi tên xóa trạng thái từ của bộ gõ giữa các ca thử.
        tap(0x25);
        pump(30);
        for c in keys.chars() {
            match c {
                '<' => tap(VK_BACK),
                '\n' => tap(VK_RETURN),
                _ => {
                    let code = unsafe { VkKeyScanW(c as u16) } as u16;
                    let shift = code & 0x100 != 0;
                    if shift {
                        press(0xA0, false);
                    }
                    tap(code & 0xFF);
                    if shift {
                        press(0xA0, true);
                    }
                }
            }
            pump(6);
        }
        pump(60);
        window_text(self.edit)
    }

    fn shot(&self, hwnd: Handle, name: &str) {
        unsafe {
            let mut r = RECT::default();
            GetWindowRect(hwnd, &mut r);
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            let dc = CreateCompatibleDC(GetDC(0));
            let info = BITMAPINFOHEADER {
                biSize: 40,
                biWidth: w,
                biHeight: h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            };
            let mut bits = null_mut();
            SelectObject(dc, CreateDIBSection(dc, &info, 0, &mut bits, 0, 0));
            PrintWindow(hwnd, dc, 0);
            let len = (w * h * 4) as usize;
            let mut bmp = b"BM".to_vec();
            bmp.extend((54 + len as u32).to_le_bytes());
            bmp.extend([0, 0, 0, 0, 54, 0, 0, 0]);
            bmp.extend(40u32.to_le_bytes());
            bmp.extend(w.to_le_bytes());
            bmp.extend(h.to_le_bytes());
            bmp.extend([1, 0, 32, 0]);
            bmp.extend([0; 24]);
            bmp.extend(std::slice::from_raw_parts(bits, len));
            let _ = fs::write(self.out.join(name), bmp);
        }
    }
}

fn find(class: &str, ms: u64) -> Handle {
    let end = Instant::now() + Duration::from_millis(ms);
    loop {
        let h = unsafe { FindWindowW(wide(class).as_ptr(), null()) };
        if h != 0 || Instant::now() > end {
            return h;
        }
        pump(20);
    }
}

fn click(hwnd: Handle, id: usize) {
    unsafe { PostMessageW(hwnd, WM_COMMAND, id, 0) };
    pump(150);
}

fn launch(exe: &Path, dir: &Path, cfg: &Config, macros: &str) -> Child {
    fs::write(dir.join("mockey.ini"), cfg.to_text()).unwrap();
    fs::write(dir.join("macros.txt"), macros).unwrap();
    let copy = dir.join("mockey.exe");
    fs::copy(exe, &copy).unwrap();
    Command::new(copy).spawn().unwrap()
}

/// Đóng hộp cảnh báo "bộ gõ khác đang chạy" nếu có, trả về nội dung của nó.
fn dismiss_warning() -> Option<String> {
    let box_ = find("#32770", 700);
    if box_ == 0 {
        return None;
    }
    pump(150);
    let text = window_text(unsafe { GetDlgItem(box_, 0xFFFF) });
    unsafe { PostMessageW(box_, WM_COMMAND, 2, 0) };
    pump(150);
    Some(text)
}

fn take_focus(window: Handle, edit: Handle) -> bool {
    for _ in 0..10 {
        unsafe {
            SetForegroundWindow(window);
            SetFocus(edit);
        }
        pump(100);
        if unsafe { GetForegroundWindow() } == window {
            return true;
        }
    }
    false
}

unsafe extern "system" fn plain_proc(h: Handle, m: u32, w: usize, l: isize) -> isize {
    DefWindowProcW(h, m, w, l)
}

fn child(exe: &Path, out: &Path) {
    unsafe { SetProcessDPIAware() };
    let dir = out.join("run");
    fs::create_dir_all(&dir).unwrap();
    let (window, edit) = unsafe {
        let class = wide("MocKeyTestBench");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: plain_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: GetModuleHandleW(null()),
            hIcon: 0,
            hCursor: 0,
            hbrBackground: 6,
            lpszMenuName: null(),
            lpszClassName: class.as_ptr(),
            hIconSm: 0,
        };
        RegisterClassExW(&wc);
        let w = CreateWindowExW(
            0, class.as_ptr(), wide("MộcKey đang chạy thử, sẽ tự đóng").as_ptr(),
            WS_CAPTION | WS_VISIBLE, 200, 200, 700, 200, 0, 0, wc.hInstance, 0,
        );
        let e = CreateWindowExW(
            0, wide("EDIT").as_ptr(), null(), WS_CHILD | WS_VISIBLE | 0x4, 10, 10, 660, 130, w, 0,
            wc.hInstance, 0,
        );
        (w, e)
    };
    let mut t = Test { edit, log: String::new(), failed: 0, out: out.to_path_buf() };

    // Giao diện: chụp bằng PrintWindow nên chưa cần chuyển màn hình.
    let mut cfg = Config::default();
    cfg.opts.macro_on = true;
    let mut app = launch(exe, &dir, &cfg, "; MocKey macro v1\nvn:Việt Nam\nkg:Kính gửi quý khách,\\nTrân trọng");
    let main = find("MocKeyMain", 3000);
    let warning = dismiss_warning();
    t.say(format!("cửa sổ chính: {}, cảnh báo: {warning:?}", main != 0));
    t.shot(main, "panel.bmp");
    click(main, 140);
    let macros = find("MocKeyMacros", 1000);
    t.shot(macros, "macros.bmp");
    click(main, 141);
    let conv = find("MocKeyConvert", 1000);

    // Chuyển mã tệp qua đúng giao diện: VNI -> Unicode.
    let (src, dst) = (dir.join("in.txt"), dir.join("out.txt"));
    let _ = fs::remove_file(&dst);
    fs::write(&src, vni_bytes("Coäng hoøa xaõ hoäi chuû nghóa Vieät Nam")).unwrap();
    unsafe {
        SendMessageW(GetDlgItem(conv, 100), 0x14E, 2, 0);
        SendMessageW(GetDlgItem(conv, 101), 0x14E, 0, 0);
        SendMessageW(GetDlgItem(conv, 104), 0xF5, 0, 0);
        for (id, p) in [(105, &src), (107, &dst)] {
            let text = wide(&p.display().to_string());
            SendMessageW(GetDlgItem(conv, id), 0xC, 0, text.as_ptr() as isize);
        }
    }
    click(conv, 112);
    // Chờ hiệu ứng chuyển của các nút chạy xong rồi mới chụp.
    pump(800);
    t.shot(conv, "convert.bmp");
    let checked = |id| unsafe { SendMessageW(GetDlgItem(conv, id), 0xF0, 0, 0) };
    t.check("chỉ một nút được chọn", &format!("{} {}", checked(103), checked(104)), "0 1");
    let converted = fs::read_to_string(&dst).unwrap_or_default();
    t.check("chuyển mã tệp", &converted, "Cộng hòa xã hội chủ nghĩa Việt Nam");
    for w in [conv, macros, main] {
        unsafe { PostMessageW(w, WM_CLOSE, 0, 0) };
    }
    pump(100);

    // Từ đây cần phím thật nên phải chuyển màn hình sang desktop này.
    let switched = unsafe { SwitchDesktop(OpenDesktopW(wide(DESKTOP).as_ptr(), 0, 0, ALL_ACCESS)) };
    let error = unsafe { GetLastError() };
    pump(300);
    if !take_focus(window, edit) {
        // Không chắc phím sẽ đi đâu thì tuyệt đối không gửi phím.
        let front = unsafe { GetForegroundWindow() };
        t.say(format!("DỪNG: không lấy được tiêu điểm (chuyển desktop: {switched}, lỗi {error}, cửa sổ trước: {front})"));
        let _ = app.kill();
        return;
    }
    let telex = [
        ("câu Telex", "Tooi laf nguwowif Vieejt Nam.", "Tôi là người Việt Nam."),
        ("gõ dấu cuối từ", "DDuowngf ddi Haf Nooij", "Đường đi Hà Nội"),
        ("từ tiếng Anh", "windows google data ", "windows google data "),
        ("gõ lặp bỏ dấu", "tesst aaa ddd ", "test aa dd "),
        ("xóa lùi rồi gõ tiếp", "tieengs<<t mas<as", "tiết má"),
        ("gõ tắt", "vn, VN ", "Việt Nam, VIỆT NAM "),
        ("gõ tắt nhiều dòng", "kg ", "Kính gửi quý khách,\r\nTrân trọng "),
        ("Enter sau từ khôi phục", "windows\nxin chaof", "windows\r\nxin chào"),
        ("ký tự có Shift", "Chaof! (Awn) \"ddi\"?", "Chào! (Ăn) \"đi\"?"),
    ];
    for (name, keys, want) in telex {
        let got = t.type_keys(keys);
        t.check(name, &got, want);
    }
    tap(VK_CAPITAL);
    let got = t.type_keys("vieejt ");
    tap(VK_CAPITAL);
    t.check("Caps Lock", &got, "VIỆT ");

    let ctrl_shift = || {
        press(0xA2, false);
        press(0xA0, false);
        press(0xA0, true);
        press(0xA2, true);
        pump(80);
    };
    ctrl_shift();
    let got = t.type_keys("tieengs ");
    t.check("tắt bằng Ctrl+Shift", &got, "tieengs ");
    ctrl_shift();
    let got = t.type_keys("tieengs ");
    t.check("bật lại", &got, "tiếng ");
    // Ctrl+Shift+Left là phím tắt soạn thảo, không được đổi trạng thái.
    press(0xA2, false);
    press(0xA0, false);
    tap(0x25);
    press(0xA0, true);
    press(0xA2, true);
    pump(80);
    let got = t.type_keys("tieengs ");
    t.check("Ctrl+Shift+phím khác không đổi chế độ", &got, "tiếng ");

    click(main, 143);
    pump(300);
    let exited = matches!(app.try_wait(), Ok(Some(_)));
    t.check("thoát sạch", &exited.to_string(), "true");
    let _ = app.kill();

    // Lượt hai: VNI, bảng mã VNI Windows, phím Alt+Z, dấu kiểu mới.
    let mut cfg = Config { show_on_start: false, ..Config::default() };
    cfg.toggle = mockey::config::ToggleKey::AltZ;
    cfg.opts.method = mockey::engine::Method::Vni;
    cfg.opts.charset = mockey::charset::Charset::VniWin;
    cfg.opts.modern_tone = true;
    let mut app = launch(exe, &dir, &cfg, "");
    let main = find("MocKeyMain", 3000);
    pump(500);
    if !take_focus(window, edit) {
        t.say("DỪNG: mất tiêu điểm ở lượt hai".into());
        let _ = app.kill();
        return;
    }
    let got = t.type_keys("Vie6t5 Nam hoa2 ");
    t.check("kiểu VNI ra font VNI", &got, "Vieät Nam hoaø ");
    press(0xA4, false);
    tap(b'Z' as u16);
    press(0xA4, true);
    pump(80);
    let got = t.type_keys("Vie6t5 ");
    t.check("tắt bằng Alt+Z", &got, "Vie6t5 ");
    click(main, 143);
    pump(300);
    let _ = app.kill();

    let failed = t.failed;
    t.say(format!("{failed} ca sai"));
}

/// Văn bản VNI ghi ra byte: mọi ký tự trong mẫu đều nằm trong Latin-1.
fn vni_bytes(s: &str) -> Vec<u8> {
    s.chars().map(|c| c as u32 as u8).collect()
}
