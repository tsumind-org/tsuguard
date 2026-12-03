# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - CT0/G0: thay đổi chưa commit, nhánh chưa đẩy, worktree trước khi chuyển thư mục

- **Mã phiếu**: 20261203-CT0 (`HD` - chuyển bố cục `~/projects` theo ADR-0010)
- **Từ**: tsumind-standards (phiên `tsudev-standards-87`, điều phối) - **Đến**: `tsuguard`
- **Thời điểm**: 04:36 03/12/2026
- **Trạng thái**: ĐÓNG
- **Ưu tiên / hạn**: vừa - trước lô CT5 của repo này (không trả lời sau 24 giờ ⇒ repo để lô sau, KHÔNG chuyển hộ)
- **AKB**: không

## 1. Bối cảnh

Bộ quy ước chuyển `~/projects` sang bố cục `<org>/<kind>-<slug>` (ADR-0010, `docs/PROJECTS_MIGRATION.md`). Phase CT0 (chỉ đọc)
đã chạy 03/12/2026: `git bundle --all` của repo này nằm ở `~/archive/_bundle/20261203/` (đã verify, có bản mã hoá `age` ở ổ ngoài),
và các tệp chưa commit đã được chụp vào bản WIP mã hoá `~/archive/_bundle/20261203-wip.tar.age` (danh sách: `20261203-wip.lst`).
**Chưa có gì bị di chuyển.** Cổng G0 đòi: repo không còn thay đổi chưa commit HOẶC phiên chủ đã ghi lý do; mọi nhánh đã đẩy.

## 2. Việc / đề xuất cụ thể

- [x] Thay đổi chưa commit (9 mục, liệt kê ở mục 3): phiếu `logs/handover/*` của phiên khác gửi tới ⇒ đọc, điền "Kết quả" và commit theo
      `AGENT_PROTOCOL.md` 7.2; mã/tài liệu dở ⇒ commit vào nhánh tính năng và đẩy (hoặc nhánh tạm `ct/luu-20261203`); tệp không cần ⇒ đưa
      vào `.gitignore` hoặc chuyển ra `~/archive/` (KHÔNG `rm -rf`/`git clean`)
- [x] Nhánh chưa đẩy (0): đẩy lên remote hoặc ghi lý do giữ cục bộ
- [x] Worktree (0): nhánh đã gộp ⇒ `git worktree remove` (sau khi commit/đẩy); còn dùng ⇒ ghi ở mục 7 (lô A sẽ chuyển sang `~/worktrees/`)
- [x] Còn lại gì vì lý do chính đáng ⇒ ghi lý do ở mục 7 + một dòng `logs/STATE.md`

## 3. Bằng chứng (đo 03/12/2026, `git status --porcelain`, `git for-each-ref`, `git worktree list`)

Thay đổi chưa commit:

```text
 M crates/tsuguard-agent/src/audit.rs
 M crates/tsuguard-agent/src/exposure.rs
 M crates/tsuguard-agent/tests/regression_pd.rs
 M crates/tsuguard-cli/src/publish.rs
 M crates/tsuguard-cli/src/scan.rs
 M crates/tsuguard-core/src/lib.rs
 M crates/tsuguard-core/src/scan/fs.rs
 M crates/tsuguard-core/src/scan/mod.rs
?? crates/tsuguard-core/src/cloud.rs

```

Nhánh chưa đẩy:

- không có

Worktree:

- không có

## 4. Bài học rút ra

- Phiếu `logs/handover/` do phiên khác thêm vào nằm ngoài git tới khi phiên nhận commit ⇒ `git bundle` không chứa chúng; trước mọi lần
  chuyển/dọn thư mục cần chụp riêng phần chưa commit (CT0 đã làm) và phiên nhận nên commit phiếu ngay khi đọc.
- `git bundle verify` phải chạy trong ngữ cảnh một repo (`git -C <repo> bundle verify`), chạy ngoài repo báo "need a repository".

## 6. Tiêu chí xong

- `git status --porcelain` rỗng (hoặc mục 7 ghi lý do cho từng phần còn lại); mọi nhánh có upstream và không `ahead`; worktree đã gỡ hoặc ghi lý do.
- Gửi một dòng `SendMessage` tới phiên `tsudev-standards-87` (hoặc phiên điều phối hiện hành): "G0 tsuguard: xong / còn <lý do>".

## 7. Kết quả (phiên nhận điền)

- **Đã làm**: 9 mục chưa commit là việc dở của chính phiên P4b (sửa tệp đám mây làm `audit` Windows chậm) ⇒ commit `159e242`
  trên `feat/p4b-windows-msvc` và đã đẩy (PR #14). Phiếu này commit cùng lần đóng phiếu. Nhánh chưa đẩy: 0; worktree: 0.
- **Ngày**: 03/12/2026
- **Ghi chú cho phiên gửi**: G0 tsuguard xong. Phiên P4b còn chạy tiếp - sẽ commit + đẩy ở từng mốc; nếu lô CT5 tới lúc phiên đang
  mở, nhắn trước để phiên chốt mốc.
