//! Vẽ icon, rồi gắn icon + manifest + thông tin phiên bản vào tệp exe bằng rc.exe của Windows SDK.

#[path = "src/icon_art.rs"]
mod icon_art;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

fn icon_file() -> Vec<u8> {
    const SIZES: [usize; 6] = [16, 24, 32, 48, 64, 256];
    let mut head = vec![0, 0, 1, 0, SIZES.len() as u8, 0];
    let mut body = Vec::new();
    for size in SIZES {
        let pixels = icon_art::render(size, true);
        let mask_len = size.div_ceil(32) * 4 * size;
        let mut image = Vec::new();
        image.extend(40u32.to_le_bytes());
        image.extend((size as i32).to_le_bytes());
        // Chiều cao trong ICO tính cả phần mặt nạ.
        image.extend((size as i32 * 2).to_le_bytes());
        image.extend(1u16.to_le_bytes());
        image.extend(32u16.to_le_bytes());
        image.extend([0; 24]);
        for row in pixels.chunks_exact(size * 4).rev() {
            image.extend(row);
        }
        image.resize(image.len() + mask_len, 0);
        head.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        head.extend((image.len() as u32).to_le_bytes());
        head.extend(((6 + 16 * SIZES.len() + body.len()) as u32).to_le_bytes());
        body.extend(image);
    }
    head.extend(body);
    head
}

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="MocKey" version="0.1.0.0"/>
  <dependency><dependentAssembly>
    <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
      processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
  </dependentAssembly></dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
    <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
    <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
  </application></compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
    <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true</dpiAware>
  </windowsSettings></application>
</assembly>
"#;

const RC: &str = r#"#pragma code_page(65001)
1 ICON "mockey.ico"
1 24 "mockey.manifest"
1 VERSIONINFO
FILEVERSION 0,1,0,0
PRODUCTVERSION 0,1,0,0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "042A04B0"
    BEGIN
      VALUE "FileDescription", "MộcKey - bộ gõ tiếng Việt"
      VALUE "FileVersion", "0.1.0"
      VALUE "ProductName", "MộcKey"
      VALUE "ProductVersion", "0.1.0"
      VALUE "OriginalFilename", "mockey.exe"
      VALUE "LegalCopyright", "Copyright (c) 2026 teriods. Giấy phép MIT."
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x042A, 1200
  END
END
"#;

/// rc.exe mới nhất trong Windows SDK.
fn find_rc() -> Option<PathBuf> {
    let root = PathBuf::from(env::var_os("ProgramFiles(x86)")?).join("Windows Kits/10/bin");
    let mut found: Vec<PathBuf> = fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|e| e.path().join("x64/rc.exe"))
        .filter(|p| p.exists())
        .collect();
    found.sort();
    found.pop()
}

fn compile(dir: &Path) -> Result<PathBuf, String> {
    let write = |name: &str, data: &[u8]| fs::write(dir.join(name), data).map_err(|e| e.to_string());
    write("mockey.ico", &icon_file())?;
    write("mockey.manifest", MANIFEST.as_bytes())?;
    write("mockey.rc", RC.as_bytes())?;
    let rc = find_rc().ok_or("không tìm thấy rc.exe, hãy cài Windows SDK")?;
    let out = Command::new(rc)
        .current_dir(dir)
        .args(["/nologo", "/fo", "mockey.res", "mockey.rc"])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    Ok(dir.join("mockey.res"))
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon_art.rs");
    let dir = PathBuf::from(env::var_os("OUT_DIR").expect("cargo đặt OUT_DIR"));
    match compile(&dir) {
        Ok(res) => {
            println!("cargo:rustc-link-arg-bins={}", res.display());
            // Manifest đã nằm trong .res, không để trình liên kết tự sinh thêm.
            println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
        }
        // Thiếu manifest thì giao diện hỏng, nên dừng hẳn thay vì build ra bản lỗi.
        Err(e) => panic!("không tạo được tài nguyên cho mockey.exe: {e}"),
    }
}
