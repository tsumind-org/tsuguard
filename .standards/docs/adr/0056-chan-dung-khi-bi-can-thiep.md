# ADR-0056: Chặn dùng app khi có dấu hiệu can thiệp

- **Trạng thái**: ĐỀ XUẤT 25/12/2026 - chờ chủ dự án chọn phương án ở mục 3. Chưa chấp nhận thì `APP_INTEGRITY.md` mục 0.1 và I7 giữ nguyên, repo sản phẩm `MUST NOT` tự thêm mã chặn.
- **Sẽ sửa nếu chấp nhận**: `APP_INTEGRITY.md` mục 0.1, 2.3, 3
- **Phiếu**: HD-0261 (chủ dự án yêu cầu 24/12/2026)

## 1. Bối cảnh

Chủ dự án yêu cầu app bị sửa, máy có công cụ thứ ba hoặc bật chế độ nhà phát triển thì cấm mở. Chuẩn hiện hành chỉ có modal "Phiên bản không chính thức" khi chữ ký sai, và nói rõ không chống
gỡ lỗi. Hai bên mâu thuẫn nên cần quyết định mới.

## 2. Điều đo và tra được

| Dấu hiệu | Phát hiện được không | Rủi ro khoá nhầm |
| --- | --- | --- |
| Gói bị sửa, chữ ký khác khoá ghim | Có, ngay trên máy (Android; Windows sau khi ký Authenticode) | Rất thấp |
| Trình gỡ lỗi đang gắn vào app; Frida, Xposed nằm trong tiến trình | Có, người sửa app vẫn vượt được | Thấp ở bản phát hành |
| Máy đã root | Một phần, công cụ ẩn root vượt được | Vừa: máy dùng ROM khác |
| Máy ảo, giả lập | Một phần | Cao: Windows chạy app Android, máy thử, CI |
| **Chế độ nhà phát triển, gỡ lỗi USB** | **Không.** Tài liệu Android ghi `DEVELOPMENT_SETTINGS_ENABLED` và `ADB_ENABLED` "will always return 0 for all third-party apps" | - |
| Quyền quản trị, trình gỡ lỗi có mặt trên Windows | Có, nhưng là chuyện bình thường của máy tính | Rất cao |

- Nguồn dòng chế độ nhà phát triển: `https://developer.android.com/reference/android/provider/Settings.Global`, đọc 25/12/2026. Đây là tài liệu, chưa đo trên máy thật hay máy Android cũ. Vượt giới hạn này phải dùng cách lách hệ điều hành, trái I7.
- App ngân hàng Việt Nam phải tự dừng khi gặp máy root, trình gỡ lỗi, giả lập (Thông tư 77/2025/TT-NHNN, theo báo chí, chưa đối chiếu bản gốc). Quy định này không áp cho sản phẩm TsuMIND.
- Mọi phép kiểm trong app đều vượt được bởi người đã sửa app (`APP_INTEGRITY.md` mục 0). Không hứa "tuyệt đối".

## 3. Phương án, chờ chủ dự án chọn

| Phương án | Chặn dùng khi | Người bị ảnh hưởng |
| --- | --- | --- |
| A. Giữ như hiện nay | Chữ ký gói sai | Chỉ người dùng bản sửa |
| **B. Chặn khi app đang bị can thiệp** (đề xuất) | A, thêm: trình gỡ lỗi đang gắn vào app, Frida hoặc Xposed trong tiến trình. Máy root: hiện cảnh báo một lần, vẫn dùng được | Gần như chỉ người đang can thiệp |
| C. Chặn rộng | B, thêm: máy root, máy ảo | Cả người dùng bình thường có máy root hoặc chạy app trên máy tính |

Đề xuất B: chặn đúng hành vi can thiệp, ít khoá nhầm. C khiến người dùng hợp lệ mất app mà người biết sửa app vẫn vượt được.

## 4. Rào giữ nguyên ở mọi phương án

1. Kiểm tại máy, `MUST NOT` gửi kết quả hay dữ liệu thiết bị đi (ADR-0008, I5); không SDK bên thứ ba có mạng.
2. Màn chặn luôn có **Xuất dữ liệu** (I6) và nói rõ lý do bằng tiếng Việt.
3. `MUST NOT` giết tiến trình, làm treo máy, lách hệ điều hành hay dùng cách khiến antivirus coi là mã độc (I7).
4. Chỉ áp cho bản phát hành; bản dựng thử và CI không chặn.
5. Windows, Linux: chỉ xét trình gỡ lỗi đang gắn vào chính app. Quyền quản trị hay công cụ có trên máy không phải dấu hiệu.

## 5. Sau khi chấp nhận

Sửa `APP_INTEGRITY.md`, thêm trường khai và luật vào `check-install-update.sh` có hạn, viết mô-đun dùng chung ở `tsumind_ui`, rồi mới gửi phiếu con. Không để từng repo tự viết.
