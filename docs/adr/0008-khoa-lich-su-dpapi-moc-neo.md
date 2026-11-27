# ADR-0008: Khoá HMAC của lịch sử bọc bằng DPAPI (WSL/Windows) + mốc neo ở ba nơi

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 27/11/2026
- **Người quyết định**: chủ dự án (chọn DPAPI cho WSL, 27/11/2026)
- **Liên quan**: `docs/PLAN.md` Phase P3; `docs/THREAT_MODEL.md` T-T3b; ADR-0002, ADR-0003

## 1. Bối cảnh

Lịch sử P1a là chuỗi băm SHA-256 thuần: sửa giữa bị bắt, nhưng **viết lại cả chuỗi** hoặc **cắt đuôi** thì không.
PLAN P3 yêu cầu HMAC với khoá trong kho khoá hệ điều hành + mốc neo. Trên WSL của máy dev **không có Secret Service**
(không gnome-keyring, không `secret-tool`); cài thêm cần sudo và mở khoá keyring khi đăng nhập (dễ kẹt hộp thoại khi
daemon chạy ngầm).

## 2. Các phương án

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| A. DPAPI `CurrentUser` qua `powershell.exe` (ADR-0003), blob 600 trong WSL | Có sẵn, không sudo, không cài gì; chép VHDX/bản sao lưu đi nơi khác không mở được khoá | Mỗi lần mở khoá tốn ~0,7-3 s; phụ thuộc interop |
| B. gnome-keyring + Secret Service | Đúng chuẩn Linux | Cần sudo, mở khoá keyring headless khó |
| C. Giữ tệp 600 như P1 | Nhanh | Không đạt yêu cầu PLAN |

## 3. Quyết định

Chọn **A** (chủ dự án chốt 27/11/2026):

1. Khoá 32 byte ngẫu nhiên, bọc bằng `ProtectedData.Protect(..., entropy "TsuDEV.TsuGuard.history-key.v1", CurrentUser)`;
   trên đĩa chỉ có `history.key.dpapi` (600). Khoá đi qua stdin/stdout của powershell, **không** qua argv; script chỉ dùng
   kiểu .NET; lỗi chỉ báo tên kiểu ngoại lệ.
2. Trước khi ghi blob: bọc → mở lại → so khớp. Blob đã có mà không mở được ⇒ **lỗi, không bao giờ tự sinh khoá mới**;
   `posture` không ghi lịch sử lần đó và trả mã 2.
3. Mỗi mục lịch sử mới có `mac = HMAC-SHA256(khoá, "tsuguard-history-v2\n" + hash)`. Mục cũ không `mac` (P1a) chỉ hợp lệ
   là tiền tố trước mục có `mac` đầu tiên.
4. Mốc neo `{seq, hash, mac}` ghi sau mỗi lần ghi lịch sử, ở: (a) cạnh lịch sử, (b) thư mục cấu hình, (c)
   `%LOCALAPPDATA%\TsuGuard` phía Windows (bỏ qua khi đặt `TSUGUARD_HOME`). Số mục < `seq` của mốc neo ⇒ "cắt đuôi";
   mục tại `seq` khác `hash` ⇒ "viết lại"; chuỗi đã có MAC mà không còn mốc neo nào ⇒ hỏng.
5. Không có PowerShell (Linux thuần): tệp 600 `history.key`, `posture`/`history` hiện rõ "CHƯA ở kho khoá hệ điều hành".
   Lần sau có PowerShell thì tự chuyển sang DPAPI và xoá tệp thô.

## 4. Ngoài phạm vi (ghi rõ để không mất)

- **Secret Service trên Linux thuần**: chưa làm ở P3 (máy dev không có để kiểm chứng; mã không test được thì không đưa
  vào phần mềm bảo mật). Chuyển sang P7 (đóng gói Linux/macOS) cùng Keychain macOS.
- **Khoá vân tay `fingerprint.key`** vẫn là tệp 600: hook pre-commit/Claude cần < 300 ms, gọi DPAPI mỗi lần (~0,7 s+) là
  quá chậm. Xét lại khi daemon giữ khoá trong bộ nhớ và hook hỏi qua IPC (P4a/P4b).

## 5. Hệ quả

- **Tích cực**: viết lại chuỗi cần khoá DPAPI; cắt đuôi bị bắt nếu kẻ tấn công không xoá/sửa đủ cả ba mốc neo (mốc neo
  có MAC nên không giả được, chỉ xoá được - xoá hết cũng bị bắt).
- **Giới hạn (THREAT_MODEL)**: mã độc chạy dưới **cùng người dùng Windows** gọi được DPAPI như ta ⇒ HMAC không chống được
  kẻ đã chiếm phiên người dùng; chỉ nâng chi phí và chống sửa offline. Chống đầy đủ cần mốc neo ngoài máy (P7: tuỳ chọn
  gửi băm đầu chuỗi lên dịch vụ của chủ dự án) - chưa làm.
- Đo trên máy dev (27/11/2026): `history` lần đầu (sinh + bọc + kiểm) 3,0 s; blob 262 byte.
