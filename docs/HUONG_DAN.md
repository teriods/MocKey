# Hướng dẫn sử dụng MộcKey

MộcKey là bộ gõ tiếng Việt cho Windows. Hướng dẫn này đi từ lúc tải về đến các tính năng nâng
cao.

**Mục lục**

1. [Cài đặt và chạy lần đầu](#1-cài-đặt-và-chạy-lần-đầu)
2. [Bật, tắt tiếng Việt](#2-bật-tắt-tiếng-việt)
3. [Cách gõ](#3-cách-gõ)
4. [Bảng điều khiển](#4-bảng-điều-khiển)
5. [Chọn bảng mã](#5-chọn-bảng-mã)
6. [Gõ tắt](#6-gõ-tắt)
7. [Chuyển mã](#7-chuyển-mã)
8. [Mang theo USB](#8-mang-theo-usb)
9. [Gỡ bỏ](#9-gỡ-bỏ)
10. [Xử lý sự cố](#10-xử-lý-sự-cố)

---

## 1. Cài đặt và chạy lần đầu

MộcKey không cần cài đặt. Cần Windows 10 hoặc 11 bản 64-bit.

1. Tải [`mockey.exe`](https://github.com/teriods/MocKey/raw/main/dist/mockey.exe) và để ở một
   thư mục cố định, ví dụ `D:\Apps\MocKey\`. Nếu bật "Khởi động cùng Windows" thì đừng di chuyển
   tệp này nữa.
2. **Thoát bộ gõ khác** như UniKey, EVKey, OpenKey: bấm phải icon của nó ở khay đồng hồ rồi chọn
   Thoát. Hai bộ gõ chạy cùng lúc sẽ làm chữ bị lặp hoặc sai dấu. Nếu MộcKey thấy một bộ gõ khác
   đang chạy, nó sẽ hiện cảnh báo.
3. Bấm đúp vào `mockey.exe`.

**Nếu Windows cảnh báo "Windows đã bảo vệ máy tính của bạn":** tệp chưa có chữ ký số nên
SmartScreen cảnh báo ở lần chạy đầu. Bấm **Thông tin bổ sung** rồi **Vẫn chạy**. Trình duyệt
hoặc phần mềm diệt virus cũng có thể cảnh báo, vì bộ gõ nào cũng phải theo dõi bàn phím để
làm việc. Mã nguồn để công khai trong kho này nếu anh chị muốn kiểm tra.

Sau khi chạy, bảng điều khiển hiện ra và một icon nhỏ xuất hiện ở khay đồng hồ (góc dưới bên
phải màn hình). Nếu không thấy icon, bấm vào mũi tên `^` cạnh đồng hồ.

Bấm **Đóng** hoặc dấu ✕ chỉ ẩn bảng điều khiển; MộcKey vẫn chạy ở khay. Muốn tắt hẳn thì bấm
**Thoát**. Chạy `mockey.exe` thêm lần nữa khi nó đang chạy sẽ mở lại bảng điều khiển chứ không
chạy hai bản.

## 2. Bật, tắt tiếng Việt

| Cách | Làm thế nào |
| --- | --- |
| Phím tắt | Nhấn rồi nhả **Ctrl+Shift** (hoặc **Alt+Z**, tùy lựa chọn trong bảng điều khiển) |
| Chuột | Bấm một lần vào icon ở khay |
| Menu | Bấm phải icon ở khay, chọn **Gõ tiếng Việt** |

Icon cho biết trạng thái:

- Ô màu nâu gỗ, chữ **V**: đang gõ tiếng Việt.
- Ô màu xám, chữ **E**: đang gõ tiếng Anh.

Đưa chuột lên icon sẽ thấy kiểu gõ và bảng mã đang dùng.

Ctrl+Shift chỉ đổi chế độ khi anh chị nhấn hai phím này rồi nhả ra mà không nhấn phím nào khác.
Các tổ hợp như Ctrl+Shift+T trong trình duyệt vẫn dùng bình thường.

## 3. Cách gõ

Chọn kiểu gõ trong bảng điều khiển hoặc menu khay. Mặc định là Telex.

### Telex

| Gõ | Ra | | Gõ | Ra |
| --- | --- | --- | --- | --- |
| `aa` | â | | `s` | dấu sắc: `as` → á |
| `aw` | ă | | `f` | dấu huyền: `af` → à |
| `ee` | ê | | `r` | dấu hỏi: `ar` → ả |
| `oo` | ô | | `x` | dấu ngã: `ax` → ã |
| `ow` | ơ | | `j` | dấu nặng: `aj` → ạ |
| `uw` | ư | | `z` | xóa dấu thanh |
| `dd` | đ | | `w` | ư (khi đứng riêng) |
| `[` | ơ | | `]` | ư |

Ví dụ: `tieengs Vieetj` → tiếng Việt, `nguowif` → người, `dduowngf` → đường.

**Telex đơn giản** giống Telex nhưng `w`, `[`, `]` đứng riêng vẫn ra chính nó. Hợp với người hay
gõ tiếng Anh hoặc viết code.

### VNI

| Gõ | Ra | | Gõ | Ra |
| --- | --- | --- | --- | --- |
| `a6` | â | | `1` | dấu sắc: `a1` → á |
| `a8` | ă | | `2` | dấu huyền: `a2` → à |
| `e6` | ê | | `3` | dấu hỏi: `a3` → ả |
| `o6` | ô | | `4` | dấu ngã: `a4` → ã |
| `o7` | ơ | | `5` | dấu nặng: `a5` → ạ |
| `u7` | ư | | `0` | xóa dấu thanh |
| `d9` | đ | | | |

Ví dụ: `tie61ng Vie65t` → tiếng Việt, `nguo72i` → người, `tru7o72ng` → trường.

### VIQR

| Gõ | Ra | | Gõ | Ra |
| --- | --- | --- | --- | --- |
| `a^` | â | | `'` | dấu sắc: `a'` → á |
| `a(` | ă | | `` ` `` | dấu huyền: ``a` `` → à |
| `e^` | ê | | `?` | dấu hỏi: `a?` → ả |
| `o^` | ô | | `~` | dấu ngã: `a~` → ã |
| `o+` | ơ | | `.` | dấu nặng: `a.` → ạ |
| `u+` | ư | | `0` | xóa dấu thanh |
| `dd` | đ | | | |

Ví dụ: `tie^'ng Vie^.t` → tiếng Việt, ``nguo+`i`` → người.

### Mẹo khi gõ

- **Gõ dấu ở cuối từ:** gõ hết chữ rồi mới gõ dấu, MộcKey tự đặt dấu đúng chỗ. `toans` → toán,
  `tieengs` → tiếng. Gõ dấu ngay sau nguyên âm (`toasn`) cũng được.
- **Gõ lặp để lấy lại phím gốc:** gõ phím dấu hai lần liền nhau thì dấu bị bỏ và ra chính phím
  đó. Telex: `ass` → as, `aaa` → aa, `ddd` → dd, `tesst` → test. VNI: `a11` → a1.
- **Xóa dấu thanh:** `z` (Telex) hoặc `0` (VNI, VIQR): `tieengsz` → tiêng.
- **Viết hoa:** dùng Shift hoặc Caps Lock như bình thường. `DDaf Nawngx` → Đà Nẵng.
- **Sửa từ đang gõ:** xóa lùi bằng Backspace rồi gõ tiếp, MộcKey vẫn nhớ từ đó.
  `tieengs`, xóa 2 ký tự, gõ `t` → tiết.
- **Từ tiếng Anh:** khi bật "Tự trả lại phím gốc", những từ không thể là tiếng Việt sẽ trở lại
  nguyên văn khi gõ dấu cách: `windows` vẫn là windows, `google` vẫn là google.
  Từ trùng âm tiết tiếng Việt như `his` vẫn thành hí, khi đó hãy tắt tiếng Việt tạm thời.

## 4. Bảng điều khiển

Mở bằng cách bấm đúp icon ở khay, hoặc bấm phải icon rồi chọn **Bảng điều khiển…**.

![Bảng điều khiển](images/panel.png)

| Mục | Ý nghĩa |
| --- | --- |
| **Tiếng Việt: BẬT/TẮT** | Bấm để bật/tắt tiếng Việt |
| **Kiểu gõ** | Telex, Telex đơn giản, VNI, VIQR |
| **Bảng mã** | Bảng mã của chữ gõ ra, xem [mục 5](#5-chọn-bảng-mã) |
| **Phím bật/tắt** | Ctrl+Shift hoặc Alt+Z |
| **Cho gõ dấu ở cuối từ** | Bỏ chọn thì phải gõ dấu ngay sau nguyên âm (`toasn`), còn `toans` giữ nguyên |
| **Đặt dấu kiểu mới** | Chọn: hoà, thuý. Bỏ chọn: hòa, thúy |
| **Kiểm tra chính tả** | Chỉ thêm dấu khi từ đang gõ còn có thể là tiếng Việt |
| **Tự trả lại phím gốc** | Từ không phải tiếng Việt trở lại đúng các phím đã gõ khi kết thúc từ. Cần bật cả Kiểm tra chính tả |
| **Sửa lỗi lặp chữ** | Dùng cho thanh địa chỉ trình duyệt, ô tìm kiếm, Excel: những chỗ tự gợi ý chữ hay làm chữ bị lặp |
| **Bật gõ tắt** | Bật bảng gõ tắt, xem [mục 6](#6-gõ-tắt) |
| **Cả khi tắt tiếng Việt** | Vẫn thay từ tắt cả khi đang gõ tiếng Anh |
| **Khởi động cùng Windows** | MộcKey tự chạy (chỉ hiện icon ở khay) khi đăng nhập Windows |
| **Hiện bảng này khi mở MộcKey** | Bỏ chọn nếu chỉ muốn thấy icon ở khay khi mở chương trình |

Mọi thay đổi có tác dụng ngay và được lưu lại, không cần bấm Lưu.

## 5. Chọn bảng mã

Bảng mã phải khớp với phông chữ đang dùng, nếu không chữ sẽ hiện thành ký tự lạ.

| Bảng mã | Dùng khi |
| --- | --- |
| **Unicode (dựng sẵn)** | Hầu hết mọi trường hợp: Word, Excel, trình duyệt, Zalo, email, phông Arial, Times New Roman… **Nên dùng bảng mã này.** |
| **TCVN3 (ABC)** | Văn bản cũ dùng phông `.VnTime`, `.VnArial`… |
| **VNI Windows** | Văn bản cũ dùng phông `VNI-Times`, `VNI-Helve`… |
| **VIQR** | Chỉ có ký tự tiếng Anh, dấu viết bằng ký hiệu: `Vie^.t` |
| **Unicode tổ hợp** | Chữ và dấu tách thành nhiều ký tự Unicode; ít khi cần |
| **Vietnamese CP1258** | Bảng mã tiếng Việt của Windows; ít khi cần |
| **VISCII** | Văn bản cũ theo chuẩn VISCII |
| **UTF-8 literal, NCR, chuỗi C** | Cho lập trình viên: `&#7879;`, `&#x1EC7;`, `\u1EC7` |

Lưu ý với TCVN3: bảng mã này không có chữ hoa mang dấu thanh, nên `Ấ` thành `ấ`. Muốn chữ hoa
có dấu thì dùng phông chữ hoa như `.VnTimeH`.

## 6. Gõ tắt

Gõ tắt thay một từ ngắn bằng một cụm dài khi anh chị gõ xong từ đó (bằng dấu cách, dấu phẩy,
Enter…).

1. Trong bảng điều khiển, chọn **Bật gõ tắt**.
2. Bấm **Bảng gõ tắt…**.

![Bảng gõ tắt](images/macros.png)

- **Thêm:** nhập từ tắt vào ô **Gõ tắt**, nội dung vào ô **Thay bằng**, bấm **Thêm / Sửa**.
- **Sửa:** bấm vào một dòng, sửa nội dung, bấm **Thêm / Sửa**.
- **Xóa:** bấm vào một dòng rồi bấm **Xóa**.
- **Xuống dòng:** gõ `\n` trong nội dung. Ví dụ `Kính gửi quý khách,\nTrân trọng` thành hai dòng.

Từ tắt chỉ gồm chữ và số, tối đa 32 ký tự. Kiểu chữ hoa theo cách anh chị gõ từ tắt. Ví dụ với
`vn` → Việt Nam:

| Gõ | Ra |
| --- | --- |
| `vn` | Việt Nam |
| `Vn` | Việt Nam |
| `VN` | VIỆT NAM |

**Nhập tệp… / Xuất tệp…** dùng tệp văn bản UTF-8, mỗi dòng một mục dạng `từ_tắt:nội dung`:

```text
; MocKey macro v1
vn:Việt Nam
hn:Hà Nội
kg:Kính gửi quý khách,\nTrân trọng
```

Dòng đầu `; MocKey macro v1` cho biết đây là tệp của MộcKey, khi đó `\n` mới được hiểu là xuống
dòng. Tệp xuất từ MộcKey luôn có dòng này. Khi nhập, mục trùng từ tắt sẽ được thay bằng mục mới.

## 7. Chuyển mã

Dùng để chuyển văn bản cũ (TCVN3, VNI…) sang Unicode hoặc ngược lại.

### Chuyển nhanh clipboard

1. Mở bộ chuyển mã một lần (**Ctrl+Shift+F6**) và chọn **Từ** / **Sang**, ví dụ TCVN3 → Unicode.
   MộcKey nhớ lựa chọn này.
2. Từ đó, mỗi lần cần chuyển: bôi đen văn bản, **Ctrl+C**, nhấn **Ctrl+Shift+F9**, rồi
   **Ctrl+V** để dán. Một thông báo nhỏ ở khay cho biết đã chuyển xong.

Khi dán vào Word, văn bản đã chuyển là chữ thuần. Hãy chọn phông Unicode (Arial, Times New
Roman…) cho đoạn vừa dán.

### Bộ chuyển mã

Mở bằng **Ctrl+Shift+F6**, nút **Chuyển mã…** trong bảng điều khiển, hoặc menu khay.

![Bộ chuyển mã](images/convert.png)

1. Chọn bảng mã **Từ** và **Sang**. Nút **Đảo chiều** đổi chỗ hai bảng mã.
2. Chọn nguồn:
   - **Trong clipboard:** chuyển những gì đang copy, kết quả nằm lại trong clipboard để dán.
   - **Trong tệp:** chọn tệp **Nguồn** và tệp **Lưu vào** bằng nút `…`.
3. Nếu cần, chọn **Kiểu chữ** (Giữ nguyên, CHỮ HOA, chữ thường, Viết hoa đầu câu) hoặc
   **Bỏ dấu tiếng Việt** (`Việt Nam` → `Viet Nam`).
4. Bấm **Chuyển**.

Bộ chuyển mã chỉ xử lý **văn bản thuần** (`.txt` và nội dung clipboard). Nó không đọc được tệp
Word `.doc`/`.docx` và không giữ định dạng như in đậm, bảng biểu. Với tài liệu Word, hãy dùng
cách chuyển nhanh clipboard ở trên. Tệp Unicode được lưu dạng UTF-8.

## 8. Mang theo USB

Bình thường MộcKey lưu cấu hình và gõ tắt trong `%APPDATA%\MocKey` (dán đường dẫn này vào thanh
địa chỉ của File Explorer để mở).

Muốn mang theo USB, tạo một tệp trống tên `mockey.ini` cạnh `mockey.exe`. Khi thấy tệp này,
MộcKey lưu mọi thứ ngay trong thư mục đó, nên cắm USB vào máy khác vẫn giữ nguyên cài đặt.

## 9. Gỡ bỏ

1. Trong bảng điều khiển, bỏ chọn **Khởi động cùng Windows**.
2. Bấm **Thoát**.
3. Xóa tệp `mockey.exe` và thư mục `%APPDATA%\MocKey`.

MộcKey không ghi gì khác vào máy, ngoài mục khởi động cùng Windows ở bước 1.

## 10. Xử lý sự cố

**Chữ bị lặp, nhảy dấu lung tung (`Vieejt` thành `VViệt`)**
Kiểm tra xem còn bộ gõ nào khác đang chạy không, kể cả bộ gõ tiếng Việt có sẵn của Windows. Chỉ
để một bộ gõ chạy. Nếu chỉ lỗi ở trình duyệt hoặc Excel, bật **Sửa lỗi lặp chữ**.

**Chữ ra ký tự lạ như `Vi?t`, `ViÖt`**
Bảng mã không khớp phông chữ. Với văn bản bình thường, chọn **Unicode (dựng sẵn)**.

**Không gõ được tiếng Việt trong một số chương trình**
Chương trình đó đang chạy bằng quyền quản trị (Run as administrator), còn MộcKey thì không.
Windows không cho chương trình thường can thiệp vào chương trình quản trị. Hãy bấm phải
`mockey.exe` và chọn **Run as administrator**.

**Từ tiếng Anh bị thêm dấu**
Gõ lặp phím dấu để bỏ (`tesst` → test), hoặc tắt tiếng Việt tạm thời bằng Ctrl+Shift. Với những
từ ngắn trùng âm tiết tiếng Việt như `his`, MộcKey không thể tự đoán được.

**Phím tắt Ctrl+Shift làm phiền khi chơi game hay dùng phần mềm đồ họa**
Đổi **Phím bật/tắt** sang Alt+Z, hoặc tắt tiếng Việt trước khi chơi.

**Bật "Khởi động cùng Windows" nhưng MộcKey không tự chạy**
Có thể anh chị đã di chuyển hoặc đổi tên `mockey.exe` sau khi bật. Bỏ chọn rồi chọn lại mục này.

**Gặp lỗi khác**
Hãy [tạo một issue](https://github.com/teriods/MocKey/issues) kèm tên chương trình đang gõ, kiểu
gõ, bảng mã, các phím đã gõ và chữ hiện ra.
