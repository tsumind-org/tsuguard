# ADR-0001: Sản phẩm tên là "Tsu Guard", định danh máy `tsuguard`

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 26/11/2026
- **Người quyết định**: chủ dự án (uỷ quyền chọn phương án cho agent, 26/11/2026)
- **Liên quan**: `docs/PLAN.md` (đầu tệp), phiếu `logs/handover/20261119-01_khoi-tao-ke-hoach.md`,
  `~/.claude/CLAUDE.md` mục "tên repo cũ bất khả xâm phạm"

## 1. Bối cảnh

Cần một tên cho phần mềm chạy ngầm phát hiện secret sắp bị đưa ra ngoài (commit, push, publish, prompt agent AI) và
chỉ báo tư thế máy. Ràng buộc:

- Tiền lệ đổi tên 13-16/11/2026: tên hiển thị "Tsu X", định danh máy `tsux` (TsuFiles `tsufiles`, Tsu Contact
  `tsucontact`, Tsu Swico `tsuswico`, Tsu Cwico `tsucwico`, Tsu Tramon `tsutramon`).
- `tsuscan` đã là sản phẩm quét tài liệu, không được trùng.
- Tên trong `tsudev-org` phải còn trống và KHÔNG được là tên cũ bất khả xâm phạm.
- Mức phân loại dữ liệu: tên là thông tin công khai (D0).

## 2. Các phương án đã cân nhắc

| Phương án | Ưu | Nhược | Chi phí |
| --- | --- | --- | --- |
| A. Tsu Guard / `tsuguard` | Ngắn, nói đúng vai trò "gác cổng", đúng quy ước Tsu X | "guard" phổ biến, dễ trùng thương hiệu nước ngoài (chỉ ảnh hưởng nếu đăng ký nhãn hiệu) | 0 |
| B. Tsu Shield / `tsushield` | Gợi bảo vệ | Gợi antivirus, trái mục 7 của PLAN (không phải antivirus) | 0 |
| C. Tsu Sentry / `tsusentry` | Gợi canh gác | Trùng tên Sentry (giám sát lỗi) gây nhầm lẫn | 0 |
| D. Tsu Secret / `tsusecret` | Rõ phạm vi secret | Hẹp: S8 tư thế máy, S9 vệ sinh nằm ngoài nghĩa | 0 |
| E. System Security Scan / `tsuscan` | - | Trùng sản phẩm có sẵn | - |

## 3. Quyết định

Chọn **A. Tsu Guard / `tsuguard`**. Repo dự kiến `tsudev-org/tsuguard`, crate `tsuguard-*`, lệnh CLI `tsuguard`,
website `guard.tsudev.com` (P7). Ngày 19/11/2026 đã kiểm: bốn tên A-D đều còn trống trong `tsudev-org`.

## 4. Hệ quả

**Tích cực:** đồng bộ với các sản phẩm đã đổi tên; không phải đổi tên lần nữa.

**Tiêu cực:** cần kiểm lại tên còn trống ngay trước khi tạo repo (sau P-1); tên hiển thị tiếng Anh.

**Việc phát sinh cần làm:**
- [ ] Ngay trước khi tạo repo: `gh api repos/tsudev-org/tsuguard` phải trả 404 (từ máy sạch, theo ADR-0002).
- [ ] Đề xuất PR `tsudev-standards`: `ECOSYSTEM_IDENTITY.md` mục 3 còn ghi `tsudev-<san-pham>`, lệch với các ADR đổi tên.

## 5. Đường lùi

Tên bị trùng nhãn hiệu hoặc chủ dự án đổi ý trước P7: đổi tên khi chưa có bản cài nào thì gần như miễn phí. Sau khi có
bản cài, phải giữ tên cũ làm chuyển hướng (bài học từ các ADR đổi tên 13-16/11).
