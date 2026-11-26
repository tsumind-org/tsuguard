# ADR-0003: Thông báo từ WSL lên Windows bằng một tiến trình `powershell.exe` thường trực, dữ liệu đã che đi qua stdin

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 26/11/2026
- **Người quyết định**: chủ dự án (uỷ quyền chọn phương án cho agent, 26/11/2026)
- **Liên quan**: `docs/PLAN.md` Phase P0b (P0-1), P3 (thông báo < 2 giây); `spikes/p0-1-toast/`; ADR-0002

## 1. Bối cảnh

Daemon Tsu Guard chạy trong WSL phải hiện thông báo trên màn hình Windows khi phát hiện secret. Thông báo chứa
thông tin nhạy cảm: tên tệp, loại secret. **Giá trị** secret thì không bao giờ được rời tiến trình quét.
Ràng buộc:

- argv của mọi tiến trình đọc được bởi mọi tiến trình khác (`Win32_Process.CommandLine`, `/proc/<pid>/cmdline`)
  ⇒ dữ liệu thông báo `MUST NOT` đi qua argv.
- Không thêm tệp nhị phân bên thứ ba (wsl-notify-send, snoretoast) vào chuỗi cung ứng; 0 đồng.
- P3 yêu cầu thông báo hiện trong < 2 giây.

## 2. Các phương án đã cân nhắc

| Phương án | Ưu | Nhược | Chi phí |
| --- | --- | --- | --- |
| A. `powershell.exe -EncodedCommand <mã>` + JSON qua stdin, dựng XML toast bằng DOM WinRT | Có sẵn trên mọi Windows 10/11; argv chỉ chứa mã; không cài gì thêm | Khởi động chậm (~0,7 s); phụ thuộc interop WSL | 0 |
| B. Module BurntToast | Tiện | Tải module từ PowerShell Gallery (chuỗi cung ứng); vẫn phải tự che dữ liệu | 0 |
| C. Tệp nhị phân bên thứ ba (wsl-notify-send...) | Nhanh | Thêm tệp `.exe` không ký vào chuỗi cung ứng của phần mềm bảo mật | 0 |
| D. Ứng dụng khay Tauri (P4) nhận sự kiện qua named pipe/localhost | Đúng đích lâu dài: AUMID riêng, bấm vào thông báo mở chi tiết | Chưa có (P4) | 0 |

## 3. Quyết định

Chọn **A ở chế độ thường trực** cho P3, chuyển sang **D** khi ứng dụng khay P4 có:

1. Daemon giữ **một** `powershell.exe -NoProfile -NonInteractive -EncodedCommand <toast.ps1>`, gửi mỗi thông báo
   là một dòng JSON `{id,title,body,source}` qua stdin; tiến trình chết thì khởi động lại, có thời hạn chờ.
2. Che **trước** khi gửi: chỉ còn loại + tiền tố công khai của nhà cung cấp + độ dài (vd. `GitHub PAT ghp_… (40 ký
   tự)`); không giữ ký tự đầu/cuối nào của phần bí mật.
3. Script chỉ dùng kiểu .NET/WinRT (`JavaScriptSerializer`, `XmlDocument`, `ToastNotification`), **không** dùng
   cmdlet của `Microsoft.PowerShell.Utility`; lỗi chỉ báo tên kiểu ngoại lệ (thông điệp lỗi có thể chứa dữ liệu).
4. Không tới được Windows (interop hỏng, không phải WSL) ⇒ `notify-send` trên Linux, rồi ghi sự kiện vào lịch sử; không
   bao giờ im lặng bỏ qua.

## 4. Số đo (26/11/2026, máy dev, Windows 10.0.26200, PowerShell 5.1, chạy từ WSL2)

| Đo | Kết quả |
| --- | --- |
| Một-lần: spawn tới khi script sẵn sàng | p50 670 ms, p95 780 ms (n=5) |
| Một-lần: spawn tới khi `Show()` trả về | p50 897 ms, p95 961 ms (đạt < 2 s) |
| Thường trực: mỗi thông báo | p50 9 ms, p95 128 ms (n=5) |
| argv (`-EncodedCommand`) | 7 212 byte (giới hạn 32 767) |
| Đọc `CommandLine` của mọi `powershell.exe` khi đang chạy | 2 tiến trình, **0** dòng chứa dấu nhận biết hay tiền tố secret |
| Chuỗi độc (thẻ `<toast>` chèn, `$(...)`/backtick, tiếng Việt + emoji, 5 000 ký tự) | 4/4 hiện an toàn, không lỗi XML |
| Kích thước spike (release) | 0,6 MB |

## 5. Hệ quả

**Tích cực:** không thêm tệp nhị phân nào; dữ liệu không đi qua argv; độ trễ thường trực không đáng kể.

**Tiêu cực / điều phát hiện:**
- Trên máy này `Microsoft.PowerShell.Commands.Utility.dll` trong GAC **bị hỏng** (header MZ bị xoá, mtime 11/11/2026),
  nên mọi script dùng `ConvertFrom-Json`/`New-Object`/`Out-File` đều chết. Đây cũng là lý do script `.ps1` tắt task
  `\infatica` lần đầu không chạy. Bằng chứng: `~/.local/share/tsuguard-forensics/20261126/gac-utility-dll-hong.txt`.
  S8 nên kiểm cả tính toàn vẹn của công cụ hệ thống mà Tsu Guard dựa vào.
- Interop WSL thỉnh thoảng lỗi `UtilAcceptVsock: accept4 failed 110`, làm mất đầu ra của `.exe`
  ⇒ mọi lời gọi sang Windows `MUST` có thời hạn chờ + thử lại + đường lùi.
- AUMID đang mượn của PowerShell ⇒ thông báo hiện tên "Windows PowerShell". Sản phẩm cần AUMID riêng (lối tắt Start
  menu do bộ cài tạo, P3/P7).
- Agent không nhìn được màn hình: `Show()` trả về OK cho 14 thông báo, nhưng **chủ dự án cần xác nhận bằng mắt** là toast
  đã hiện (Focus Assist có thể ẩn).

**Việc phát sinh:**
- [ ] P3: tiến trình thường trực + khởi động lại + thời hạn chờ; test grep bảo đảm giá trị secret không nằm trong argv,
      log, SQLite.
- [ ] P3/P7: AUMID `TsuDEV.TsuGuard` qua lối tắt Start menu.
- [ ] P6 (S8): kiểm header/chữ ký các DLL PowerShell trong GAC.

## 6. Đường lùi

Nếu PowerShell bị chặn (AppLocker/WDAC, Constrained Language Mode): chuyển ngay sang D (khay Tauri, P4), hoặc tạm thời
build một `tsuguard-notify.exe` từ chính repo (crate `windows`), ký cùng khoá phát hành sau P-1.
