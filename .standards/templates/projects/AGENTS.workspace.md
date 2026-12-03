# ~/projects - bản đồ workspace (L1, PROJECTS_LAYOUT.md mục 6)

> Tệp này đặt ở `~/projects/AGENTS.md`; `~/projects/CLAUDE.md` chỉ chứa `@AGENTS.md`. Tối đa 40 dòng, không quy tắc kỹ thuật chi tiết.

- Bố cục: `~/projects/<org>/<kind>-<slug>` - một thư mục = một repo git. Org: `tsumind` (TsuMIND), `xanuicam` (UBND xã Núi Cấm),
  `personal` (cá nhân), `external` (bên thứ ba). Chuẩn đầy đủ: `tsumind/std-standards/docs/PROJECTS_LAYOUT.md`.
- Gọi dự án bằng tên chuẩn `<org>/<kind>-<slug>` (vd. `tsumind/app-files`) trong phiếu, STATE, AKB, tin nhắn giữa phiên.
- Tìm dự án: `tsu find <từ khoá>` (tra cả tên cũ/remote). Chưa có `tsu`: `tsumind/std-standards/scripts/projects-inventory.sh --tim <từ khoá>`.
- KHÔNG tạo thư mục/tệp mới ở `~/projects` hoặc `~/projects/<org>/` ngoài repo đúng tên. Worktree: `~/worktrees/<org>/<kind>-<slug>/<nhanh>`.
  Log/trạng thái: `~/.local/state/tsumind/`. Bí mật: `~/.config/tsumind/` hoặc `tsu-kv` - không bao giờ trong `~/projects`.
- Trước khi sửa một dự án: đọc `AGENTS.md` của org (`~/projects/<org>/AGENTS.md`) rồi của repo.
- Đổi tên/chuyển thư mục dự án: CHỈ theo `PROJECTS_MIGRATION.md` mục 4, khi không phiên nào mở dự án đó.
