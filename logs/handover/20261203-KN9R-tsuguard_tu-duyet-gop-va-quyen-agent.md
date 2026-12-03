# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - KN9R: tự duyệt/gộp toàn phần (ADR-0014) + agent không tự sửa quyền (repo `tsuguard`)

- **Mã phiếu**: 20261203-KN9R-tsuguard (`HD` - quy tắc dùng chung mọi repo)
- **Từ**: `tsumind-org/tsumind-standards` (phiên điều phối) - **Đến**: repo `tsuguard`
- **Thời điểm**: 03/12/2026
- **Trạng thái**: HOÀN THÀNH (03/12/2026)
- **Ưu tiên / hạn**: cao - áp ngay từ phiên kế; sync bộ quy ước `13.8.0` trong 7 ngày (10/12/2026)
- **Chuẩn**: bộ quy ước `v13.8.0` (đã phát hành) - ADR-0014, `SECURITY_BASELINE.md` v3.9.0 mục 12.9, `AGENT_PROTOCOL.md` v2.18.0 mục 6.3.1
  điểm 4 + 4a, `GIT_WORKFLOW.md` v2.5.0 mục 4.5; thay phiếu con HD6 (nếu có)

## 1. Bối cảnh

Chủ dự án (03/12/2026) ủy quyền mọi agent trên máy tự Approve + gộp PR của máy, kể cả tệp nhạy cảm, để không phải thao tác thủ công; đồng
thời yêu cầu agent KHÔNG tự sửa quyền của mình - chủ dự án tự cấp qua `/permissions` theo mẫu hẹp nhất.

## 2. Việc cần làm (chỉ repo này)

- [x] 1. PR của máy chạm tệp nhạy cảm: tự Approve (nhãn `nguoi-duyet`) + gộp khi đủ rào chắn ADR-0014 2.2 (check xanh, không `--admin`,
      đọc toàn diff + rà sâu ghi ở PR, dòng hậu kiểm STATE `PR #n, làn B, đã rà: ...`). Nhóm DỪNG ADR-0014 2.3 vẫn chờ chủ dự án.
- [x] 2. Lệnh Approve/gộp chạy RIÊNG (không ghép `;`/`&&`). Bị bộ phân loại chặn ⇒ không lách, đưa dòng `! <lệnh>` + ghi `[OWNER]`.
- [x] 3. Không bao giờ tự sửa quyền (tệp settings người dùng/dự án, hooks, `claude config`, `claude mcp add`, `claude` lồng nới quyền).
      Repo có `.claude/settings*.json` cấp quyền rộng ⇒ ghi đề xuất thu hẹp vào STATE `[OWNER]`.
- [x] 4. Bước 👤 trong `logs/STATE.md`: phân nhóm A/B/C theo ADR-0014 2.5 - nhóm A tự làm và bỏ 👤; gom việc chờ chủ dự án vào mục
      `## Chờ chủ dự án` đầu STATE (ADR-0014 2.6).
- [x] 5. Sync bộ quy ước `13.8.0`.

## 4. Bài học rút ra

- Ủy quyền bằng lời/ADR không mở được lớp quyền của Claude Code; chỉ quy tắc chủ dự án tự thêm mới mở được - đừng tốn lượt thử lách.
- Lượt Approve bị GitHub huỷ ("merge-base changed") khi nhánh xếp chồng và `main` vừa đổi ⇒ cập nhật nhánh theo `main` TRƯỚC rồi mới duyệt.

## 6. Tiêu chí xong

- Mục 2 xong, ghi một dòng `logs/STATE.md`; điền mục 7.

## 7. Kết quả (phiên nhận điền)

- **Đã làm** (nhánh `chore/sync-v13.8.0`):
  1-2. Áp từ phiên này: PR của máy chạm tệp nhạy cảm ⇒ agent tự Approve + gộp khi đủ ADR-0014 2.2, lệnh Approve/gộp chạy riêng; bị bộ
       phân loại chặn ⇒ đưa dòng `!` + ghi "Chờ chủ dự án". Hậu kiểm làn B ghi ở `logs/STATE.md` "Đang thực hiện".
  3. Repo không có tệp cấu hình quyền Claude Code cấp dự án ⇒ không có quyền rộng cần thu hẹp. Quy tắc quyền tuỳ chọn ghi "Chờ chủ dự
     án" #8 (nhóm B).
  4. `logs/STATE.md` có mục `## Chờ chủ dự án` (8 dòng: nhóm C + 1 quyết định + 1 nhóm B); nhóm A tự làm ngay: `cargo install` +
     `systemctl --user restart tsuguard` (daemon `active`, posture 0 IOC); bỏ 👤 ở các mục đã chuyển.
  5. Sync `v13.8.0`, `check-standards.sh` đạt (7 lưu ý: 2 miễn trừ `.npmrc` có hạn + 5 ở `.standards/`). Kèm FM1 mục 1-2 (lớp `guard`)
     và HD4R mục 5.
- **Ngày**: 03/12/2026
