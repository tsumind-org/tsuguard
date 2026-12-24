# ~/projects - bản đồ workspace (L1, PROJECTS_LAYOUT.md mục 6)

> Tệp này đặt ở `~/projects/AGENTS.md`; `~/projects/CLAUDE.md` chỉ chứa `@AGENTS.md`. Tối đa 40 dòng, không quy tắc kỹ thuật chi tiết.

- Bố cục (`MUST`, ADR-0049): `~/projects/<owner>/<repo>`, trùng từng ký tự với `owner/repo` trên GitHub. Một thư mục = một repo git.
- Owner của TsuMIND: `tsumind-org`, `TsuGameLabs`, `TsuTmyLINK`. Owner khác: hệ khách hàng, dự án cá nhân, mã bên thứ ba; tài khoản và token tách riêng.
- Chuẩn đầy đủ: `tsumind-org/tsumind-standards/docs/PROJECTS_LAYOUT.md`.
- Gọi dự án bằng `<owner>/<repo>` trong phiếu, STATE, AKB, tin nhắn giữa phiên.
- Tìm dự án: `tsumind-org/tsumind-standards/scripts/projects-inventory.sh --tim <từ khoá>`.
- `MUST NOT` tạo thư mục/tệp mới ở `~/projects` hoặc `~/projects/<owner>/` ngoài repo đúng tên. Worktree: `~/worktrees/<owner>/<repo>/<nhánh>`.
  Log/trạng thái: `~/.local/state/tsumind/`. Bí mật: `~/.config/tsumind/` hoặc `tsu-kv` - không bao giờ trong `~/projects`.
- Dự án mới: tạo repo trên GitHub trước, rồi clone. Không `git init` ở đây.
- Đổi tên/dời: chỉ bằng `scripts/projects-move.py`, không `mv` tay. Xoá: theo `PROJECTS_LAYOUT.md` mục 7.5, không chắc thì hỏi chủ dự án.
- Trước khi sửa một dự án: đọc `AGENTS.md` của owner rồi của repo.
