# Nhật ký thay đổi - Tsu Guard

Mỗi bản phát hành có một mục `## YY.M.DDNN`; mục đó cũng là ghi chú phát hành.

## 26.12.2901

- Hook Claude Code phản hồi nhanh hơn, nhất là trên Windows: chỉ gọi git khi gốc dự án có tệp cấu hình của Tsu Guard.
- Không còn báo nhầm "đã nằm trong ngữ cảnh" khi bí mật chỉ được lệnh ghi vào tệp; thay vào đó báo đúng tệp cần xử lý.
- Tệp mà lệnh của agent vừa sửa được kiểm ngay, kể cả khi chương trình nền không chạy; tệp chưa kiểm kịp được nêu tên.
- Dùng WSL: sau khi cập nhật, chạy `tsuguard.exe wsl sync` trên Windows. Không cần cài lại hook nếu đang dùng 26.12.2701.

## 26.12.2701

- Cảnh báo của hook Claude Code nay tới cả agent, không chỉ hiện cho người dùng.
- Quét đầu ra công cụ: agent đọc hoặc in ra bí mật thì được nhắc không lặp lại và báo người dùng.
- Trong WSL, cảnh báo theo dõi tệp được chuyển tới agent đang sửa đúng dự án đó.
- Hook nhận thêm công cụ PowerShell trên Windows.
- Sửa lỗi `project_roots` viết dạng `~/...` làm chương trình nền không theo dõi thư mục nào.
- Tệp nén tar khai kích thước phi lý nay được báo là hỏng, không còn bị đọc tiếp sai chỗ.
- Văn bản quyền riêng tư lên phiên bản 7: ai đã bật theo dõi bộ nhớ tạm cần đọc và đồng ý lại.
- Dùng WSL: sau khi cập nhật, chạy `tsuguard.exe wsl sync` trên Windows trước.
- Chạy lại `tsuguard install --claude` ở từng nơi đã cài hook (Windows, từng bản WSL) rồi mở lại phiên Claude Code.

## 26.12.2401

Bản phát hành đầu tiên.

- Chặn bí mật trước khi lộ qua Git, trợ lý AI, dòng lệnh, lệnh xuất bản và bộ nhớ tạm (bộ nhớ tạm tắt sẵn).
- Kiểm tư thế máy, tệp nhạy cảm và ổ ngoài theo lịch.
- Ứng dụng khay trên Windows, dùng được cả trong WSL.
- Cập nhật một chạm: chỉ cài gói có chữ ký đúng khoá của Tsu Guard.
