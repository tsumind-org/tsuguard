# PHIẾU - AM1: agent tự xử lý và merge PR của máy này; PR tài khoản khác thì thống kê, xin ý kiến (ADR-0002)

- **Mã phiếu**: 20261201-AM1 - **Từ**: phiên điều phối `tsumind-standards` (01/12/2026, chủ dự án yêu cầu trực tiếp)
- **Đến**: phiên agent của repo này - **Trạng thái**: HIỆU LỰC NGAY (áp từ phiên kế tiếp, không cần chờ đồng bộ bộ quy ước)
- **Căn cứ**: `tsumind-standards` `docs/adr/0002-agent-tu-merge-pr-cua-may.md`, `AGENT_PROTOCOL.md` mục 6.3, `SECURITY_BASELINE.md` 12.5

## 1. Được làm (không chờ chủ dự án)

PR do phiên agent tạo bằng tài khoản agent của máy (`tsumind-tsudev`; lệnh `GH_TOKEN=$(gh auth token --user tsudev-tsudev) gh ...`
- nhãn `gh` cũ, tài khoản thật là `tsumind-tsudev`): tự sửa check đỏ, giải xung đột, rồi tự merge khi ĐỦ:
1. Mọi check chạy xong và xanh (CodeQL, gitleaks, GitGuardian, cổng quy ước, cổng bản quyền...). Đỏ ⇒ sửa nguyên nhân thật.
2. `gh pr view <n> --json mergeStateStatus` = `CLEAN` (repo đòi cập nhật nhánh ⇒ `gh pr update-branch` rồi chờ CI lại).
3. Đã đọc toàn bộ diff: không bí mật, không thay đổi ngoài phạm vi.
4. PR chồng: merge từ dưới lên bằng merge commit; ĐỔI BASE PR phía trên sang nhánh mặc định TRƯỚC khi xoá nhánh PR dưới
   (GitHub tự đóng PR có base bị xoá).
Sau merge: bình luận PR `Tự merge theo ADR-0002 - mọi check xanh`, ghi một dòng vào `logs/STATE.md`.

## 2. Cấm

`gh pr merge --admin` / bypass ruleset; sửa ruleset, branch protection, `CODEOWNERS`, cấu hình cổng để PR mình qua; Approve bằng
tài khoản thứ hai (nhãn `gh` `b4djl1h` = tài khoản giữ tên `tsudev-tsudev`, D-19); dùng tài khoản `dieuhanhcongviecxanuicam`;
force-push nhánh mặc định; tắt/sửa check hay test cho xanh giả.

## 3. Vẫn để chủ dự án

- PR làm yếu bảo mật (`SECURITY_BASELINE.md` 12.4), khoá ký/updater/keystore (không tạo/xoay/thay).
- Ruleset đòi >= 1 review hoặc cổng "Bảo vệ bản quyền" đòi `nguyentrangtinhsu`: không hạ, không lách - vào hàng đợi (mục 6.2).
- **PR/đề nghị của tài khoản KHÔNG đăng nhập trên máy** (người ngoài, Dependabot/Renovate, tài khoản lạ): KHÔNG merge, KHÔNG
  Approve, KHÔNG checkout/chạy mã PR trên máy. Thống kê một lần cuối phiên cho chủ dự án:

  | Repo | PR | Tác giả | Thay đổi / tệp nhạy cảm | Check | Rủi ro | Gợi ý xử lý an toàn |
  | --- | --- | --- | --- | --- | --- | --- |

  Tệp nhạy cảm: `.github/workflows/*`, script cài/phát hành, lockfile, `package.json` `scripts`, Dockerfile, khoá/URL updater,
  `LICENSE`/`NOTICE`. Gợi ý mẫu: Dependabot bản vá/minor, check xanh, action ghim sha ⇒ "merge được"; MAJOR (vd. vitest 2→5,
  tailwind 3→4, typescript 5→7) ⇒ "agent mở PR riêng nâng cấp + sửa mã, đóng PR bot"; check đỏ ⇒ "agent điều tra trên nhánh riêng
  của máy"; người ngoài chạm workflow/script cài ⇒ "đóng hoặc yêu cầu tách, không chạy workflow với secret".

## 4. Kết quả (phiên repo điền)

-
