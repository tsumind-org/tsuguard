# PHIẾU XOAY KHOÁ - <tên bí mật>

> Mẫu theo `SECURITY_BASELINE.md` mục 12.3. Đặt tên tệp `logs/handover/YYYYMMDD_XK-<NNNN>_xoay-<nen-tang>.md` (mã cấp bằng `tsu-phieu moi XK xoay-<nen-tang>`, ADR-0017; tên tệp ghi NỀN TẢNG, không ghi tên biến bí mật) ở repo sở hữu bí
> mật. Còn `MỞ` thì hook `SessionStart` nhắc mọi phiên; agent nhắc chủ dự án trước khi làm task.
> **KHÔNG ghi giá trị bí mật, kể cả một phần, vào phiếu này.**

- **Mã phiếu**: XK-NNNN
- **Trạng thái**: MỞ | ĐANG XOAY | ĐÓNG
- **Người phát hiện**: <phiên/agent> - **Thời điểm**: HH:mm DD/MM/YYYY
- **Mức độ**: Nghiêm trọng | Cao | Trung bình | Thấp

## 1. Bí mật

| Tên biến / loại | Dịch vụ + phạm vi quyền | Nơi lưu hiện tại | Nơi đang dùng (phải cập nhật khi xoay) |
| --- | --- | --- | --- |
| | | | |

## 2. Lộ ở đâu, khi nào

- <nơi lộ: lịch sử phiên agent / chat / log / commit / ổ Windows...> - <thời điểm> - <cách phát hiện>

## 3. Việc xoay (ADR-0019: nhóm A/B agent tự làm ngay; C chủ dự án chỉ bước web; D chỉ chủ dự án)

- [ ] Phân nhóm từng bí mật ở mục 1: A tự sinh / B tạo + thu hồi qua API / C cần đăng nhập web / D khoá ký phát hành
- [ ] Tạo bí mật mới (CSPRNG hoặc nền tảng; phạm vi không rộng hơn, có hạn) - nhóm C: 👤 tạo trên web, nạp bằng `tsu-nhan-bi-mat`
- [ ] Cập nhật mọi nơi dùng ở mục 1 qua stdin/kho (không in, không dán vào chat); chồng khoá (`*_PREV`, `kid` mới) khi có
- [ ] Kiểm chứng dịch vụ chạy bằng bí mật mới
- [ ] Thu hồi / xoá bí mật cũ trên dịch vụ (chưa thu hồi = chưa xoay); cập nhật sổ hạn `so-han.py`
- [ ] Ghi một dòng kiểm toán mỗi bí mật vào mục 4, đổi Trạng thái -> ĐÓNG

## 4. Kết quả

- <ngày> - <tên bí mật> - <nhóm> - <nơi đã cập nhật> - <cách kiểm chứng> - <đã thu hồi cũ: có/chưa> - <ai>
