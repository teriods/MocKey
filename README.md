# MộcKey

Bộ gõ tiếng Việt cho Windows, viết bằng Rust, không dùng thư viện ngoài. Chỉ một tệp
`mockey.exe` khoảng 600 KB, không cần cài đặt.

![Bảng điều khiển MộcKey](docs/images/panel.png)

- **Kiểu gõ:** Telex, Telex đơn giản, VNI, VIQR.
- **Bảng mã:** Unicode dựng sẵn, TCVN3 (ABC), VNI Windows, VIQR, Unicode tổ hợp, CP1258, VISCII,
  UTF-8 literal, NCR thập phân, NCR thập lục, chuỗi C.
- **Khi gõ:** gõ dấu ở cuối từ, đặt dấu kiểu cũ hoặc mới, kiểm tra chính tả, tự trả lại từ tiếng
  Anh (`windows`, `google`), sửa lỗi lặp chữ trong trình duyệt và Excel.
- **Tiện ích:** gõ tắt, chuyển mã clipboard và tệp, icon khay hệ thống, khởi động cùng Windows.

## Tải về

Tải [`mockey.exe`](https://github.com/teriods/MocKey/raw/main/dist/mockey.exe) rồi chạy. Cần
Windows 10 hoặc 11 bản 64-bit.

Thoát UniKey, EVKey, OpenKey hay bộ gõ khác trước khi dùng, vì hai bộ gõ chạy cùng lúc sẽ làm
sai chữ.

**[Đọc hướng dẫn sử dụng đầy đủ](docs/HUONG_DAN.md)**

## Dùng nhanh

| Thao tác | Tác dụng |
| --- | --- |
| Ctrl+Shift (hoặc Alt+Z) | Bật/tắt tiếng Việt |
| Bấm icon khay | Bật/tắt tiếng Việt |
| Bấm đúp icon khay | Mở bảng điều khiển |
| Bấm phải icon khay | Menu: kiểu gõ, bảng mã, gõ tắt, chuyển mã |
| Ctrl+Shift+F6 | Mở bộ chuyển mã |
| Ctrl+Shift+F9 | Chuyển mã ngay nội dung clipboard |

| Telex | VNI | Ra chữ |
| --- | --- | --- |
| `tieengs Vieetj` | `tie61ng Vie65t` | tiếng Việt |
| `nguowif` | `nguo72i` | người |
| `dd` | `d9` | đ |

## Dữ liệu

Cấu hình (`mockey.ini`) và gõ tắt (`macros.txt`) nằm trong `%APPDATA%\MocKey`. Nếu cạnh
`mockey.exe` có sẵn tệp `mockey.ini` thì chương trình dùng thư mục đó, tiện mang theo USB.

## Build

Cần Rust (bản MSVC) và Windows SDK.

```powershell
cargo build --release
cargo test
```

Chạy thử với phím thật trên một desktop Windows riêng. Máy phải đang mở khóa, và màn hình sẽ
chuyển sang desktop trống trong vài giây:

```powershell
cargo run --example e2e -- target\release\mockey.exe $env:TEMP\mockey-e2e
```

## Giới hạn

- Không gõ được vào cửa sổ chạy quyền quản trị, trừ khi MộcKey cũng chạy quyền quản trị.
- Bộ chuyển mã xử lý văn bản thuần, không giữ định dạng của Word/RTF.
- Chưa có các bảng mã VPS, BK HCM và Vietware.
- TCVN3 không có mã cho chữ hoa mang thanh, nên `Ấ` thành `ấ` (cần phông chữ hoa như .VnTimeH).
- Không dùng từ điển: từ tiếng Anh trùng âm tiết tiếng Việt (`his` → `hí`) vẫn bị bỏ dấu.
- Tệp `mockey.exe` chưa có chữ ký số, nên Windows SmartScreen có thể cảnh báo lần đầu chạy.

## Cấu trúc

| Tệp | Nội dung |
| --- | --- |
| `src/syllable.rs` | Luật âm tiết và vị trí đặt dấu |
| `src/engine.rs` | Biến phím gõ thành thao tác sửa chữ |
| `src/charset.rs`, `src/convert.rs` | Bảng mã và chuyển mã |
| `src/macros.rs`, `src/config.rs` | Gõ tắt và cấu hình |
| `src/win/hook.rs` | Hook bàn phím |
| `src/win/app.rs`, `*_window.rs` | Giao diện và khay hệ thống |
| `tests/`, `examples/e2e.rs` | Kiểm thử tự động và kiểm thử với phím thật |

## Tác giả và giấy phép

MộcKey do [teriods](https://github.com/teriods) làm, mã nguồn viết cùng Claude (trợ lý AI của
Anthropic). Chương trình được viết mới hoàn toàn, không dùng mã nguồn của bộ gõ nào khác.

Phát hành theo [giấy phép MIT](LICENSE): ai cũng được dùng, sửa và phân phối lại, kể cả cho mục
đích thương mại, miễn là giữ lại thông báo bản quyền và giấy phép. Phần mềm được cung cấp
nguyên trạng, không kèm bảo hành.
