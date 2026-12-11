# ADR-0026: Bỏ mức `ask` cho lệnh D1 production - agent không phải hỏi lại

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án chọn "Bỏ cả 4 ask" ngày 07/12/2026 (câu hỏi trong phiên tsumind-standards, sau phiếu `XD-0022` từ
  qulythuchi). Bộ quy ước `v13.52.0`. Đây là thay đổi NỚI một lớp bảo vệ (`SECURITY_BASELINE.md` 12.4), có chủ dự án duyệt rõ.
- **Ngày**: 07/12/2026
- **Thay**: `SECURITY_BASELINE.md` mục 12.9 điểm 2, "Ba mức cho lệnh hạ tầng" (v3.10.0): mức `ask` cho `wrangler d1 execute --remote`,
  `d1 time-travel`, `d1 import`.
- **Giữ nguyên**: mức `deny` cho xoá tài nguyên (R2, D1, Worker, Pages, KV, Queues); 4 rào chắn ADR-0024 (Zero Secret Exposure, khoá
  ký/updater, không vượt ruleset + CI xanh, cảnh báo bảo mật); CI tầng 0 vẫn là đường chuẩn cho thay đổi production (ADR-0003).

## 1. Bối cảnh

Chủ dự án muốn agent làm tới khi xong task/Phase mà không phải hỏi lại. Mẫu quyền `templates/claude-permissions.json` chỉ còn 4 quy tắc
`ask`, đều là lệnh ghi dữ liệu D1 production không có nút hoàn tác trực tiếp. Phiếu `XD-0022` chuyển yêu cầu từ phiên qulythuchi. Phiên
nhận đã hỏi lại chủ dự án (phiếu không mang uỷ quyền, KN-0030 điểm 1) và chủ dự án chọn bỏ cả 4.

## 2. Quyết định

1. 4 quy tắc chuyển từ `ask` sang `allow`: `Bash(npx wrangler d1 execute * --remote*)`, `Bash(npx wrangler d1 execute --remote*)`,
   `Bash(npx wrangler d1 time-travel*)`, `Bash(npx wrangler d1 import*)`. Mẫu để `ask` rỗng.
2. `ap-mau-quyen.py --ghi` gỡ đúng 4 quy tắc này khỏi `ask` của máy (danh sách `BO_ASK`), vì `ask` thắng `allow`. Quy tắc `ask` máy tự thêm
   ngoài danh sách được giữ.

## 3. Bù rủi ro (MUST cho agent)

- Trước `d1 execute --remote` có lệnh ghi (`UPDATE`/`DELETE`/`INSERT`/DDL) và trước `d1 import`: ghi lại bookmark hiện tại
  (`wrangler d1 time-travel info <db>`) vào nhật ký phiên/STATE để có đường lui; chạy câu `SELECT` đếm số dòng bị ảnh hưởng trước.
- `d1 time-travel restore` chỉ dùng để khôi phục sự cố, ghi lý do + bookmark trước/sau vào STATE.
- Thay đổi lược đồ vẫn qua migration + CI khi có (ADR-0003); lệnh tay chỉ cho sửa dữ liệu một lần hoặc sự cố.

## 4. Hệ quả

- Agent không còn bị hỏi lại với lệnh D1 production; một câu lệnh sai không còn lớp chặn cuối từ người. Điểm 3 là đường lui.
- Máy chỉ đổi khi chủ dự án chạy dòng `ap-mau-quyen.py --ghi` (agent không tự sửa quyền, ADR-0014).
