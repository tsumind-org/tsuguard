# Chính sách bảo mật - Tsu Guard

## 1. Phạm vi

Chính sách này áp dụng cho Tsu Guard: phần mềm trên Windows (kể cả phần chạy trong WSL) và website `guard.tsumind.com`. Mã nguồn không chứa
bí mật hay dữ liệu cá nhân; dữ liệu kiểm thử chỉ là bí mật giả. Nếu bạn tìm thấy một bí mật thật, đó là sự cố: báo ngay theo mục 3.

## 2. Phiên bản được hỗ trợ

Chỉ bản phát hành mới nhất nhận bản vá bảo mật. Hiện sản phẩm chưa có bản phát hành.

## 3. Báo cáo lỗ hổng

**Không báo lỗ hổng ở nơi công khai.** Gửi thư riêng tới <security@tsumind.com>, tiêu đề bắt đầu bằng `[SECURITY] Tsu Guard`.

Xin ghi rõ: thành phần bị ảnh hưởng, phiên bản, các bước tái hiện, tác động, và bản vá đề xuất nếu có. **Không gửi kèm bí mật thật**: hãy
che bớt trước khi gửi.

## 4. Cam kết phản hồi

| Mốc | Thời hạn |
| --- | --- |
| Xác nhận đã nhận báo cáo | 72 giờ |
| Đánh giá sơ bộ và phân mức độ | 7 ngày |
| Bản vá cho lỗ hổng Nghiêm trọng, Cao | 14 ngày |
| Bản vá cho lỗ hổng Trung bình, Thấp | 60 ngày |
| Công bố (sau khi đã có bản vá) | Thống nhất với người báo cáo |

## 5. Phân mức độ

Theo điểm CVSS v3.1.

| Mức | Điểm | Ví dụ với Tsu Guard |
| --- | --- | --- |
| Nghiêm trọng | 9.0 - 10.0 | Thực thi mã từ xa, cài được gói cập nhật không có chữ ký hợp lệ |
| Cao | 7.0 - 8.9 | Lộ giá trị bí mật mà Tsu Guard đã quét, vượt quyền trên máy |
| Trung bình | 4.0 - 6.9 | Bỏ qua được cổng chặn, sửa lịch sử phát hiện mà không bị báo |
| Thấp | 0.1 - 3.9 | Lộ thông tin phiên bản, thông báo sai không ảnh hưởng an toàn |

## 6. Phạm vi được thử nghiệm

**Được phép**: đọc mã, phân tích tĩnh, thử nghiệm trên bản sao và máy của chính bạn.

**Không được phép**: tấn công từ chối dịch vụ, gửi thư rác, lừa đảo nhân sự TsuMIND, thử nghiệm trên hệ thống đang phục vụ người dùng khác,
truy cập hoặc làm lộ dữ liệu của người khác.

## 7. Biện pháp đang áp dụng

Mỗi thay đổi đều qua quét bí mật, phân tích tĩnh, kiểm lỗ hổng phụ thuộc và kiểm thử tự động trước khi được nhận.
