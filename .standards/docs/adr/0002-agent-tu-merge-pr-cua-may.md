# ADR-0002: Agent tự xử lý và merge PR do tài khoản của máy này tạo; PR của tài khoản khác thì thống kê, xin ý kiến

- **Trạng thái**: CHẤP NHẬN - chủ dự án quyết định 01/12/2026 (lệnh trực tiếp trong phiên điều phối)
- **Ngày**: 01/12/2026
- **Người quyết định**: chủ dự án; phiên điều phối soạn rào chắn
- **Thay thế một phần**: ADR-0001 mục 3 câu "Bác bỏ A" (agent không bao giờ Approve). Phần còn lại của ADR-0001 (miễn trừ tất định
  trong cổng bản quyền, hàng đợi) GIỮ NGUYÊN.
- **Mở rộng bởi**: ADR-0004 (02/12/2026: danh sách tài khoản máy, Dependabot vá/minor). Mục 4 ý `nguyentrangtinhsu` "không có
  trên máy" nay là quy tắc `MUST`, kiểm bằng `scripts/kiem-tai-khoan-may.sh`. ADR-0005 (02/12/2026, chiều) đảo ý đó: người duyệt
  đăng nhập (không active), agent Approve code owner thay có rào chắn; mục 3 vẫn cấm Approve bằng mọi tài khoản khác.
- **Thay thế một phần bởi**: ADR-0011 (03/12/2026): ruleset nhánh mặc định MỌI repo đòi 1 người duyệt (`require_last_push_approval`,
  bỏ duyệt cũ khi push mới, 0 bypass) ⇒ mục 1 nay là "agent gộp PR của máy SAU khi có lượt Approve hợp lệ" (ADR-0005 hoặc chủ dự án);
  mục 3 "Theo dõi" (không hạ ruleset về 0) nay áp cho MỌI repo và là điều cấm ở ADR-0011 mục 2.3.
- **Liên quan**: `AGENT_PROTOCOL.md` mục 6.2, `SECURITY_BASELINE.md` mục 12.4-12.5, `GIT_WORKFLOW.md`, D-19

## 1. Bối cảnh

Đợt đổi tên TsuDEV → TsuMIND sinh hàng chục PR máy móc mỗi ngày; chủ dự án phải merge tay từng PR. Chủ dự án yêu cầu: agent tự
xử lý/khắc phục/merge PR do phiên agent trên máy này tạo; PR do tài khoản **không** đăng nhập trên máy này tạo thì agent thống kê,
báo kèm gợi ý xử lý an toàn.

Đo 01/12/2026: ruleset `main` của các repo `tsumind-org` đòi PR nhưng `required_approving_review_count = 0` ⇒ merge được bằng
chính tài khoản tác giả, **không cần Approve giả** bằng tài khoản thứ hai. Tài khoản trên máy: `tsumind-tsudev` (tài khoản chính,
nhãn `gh` cũ `tsudev-tsudev`), `tsudev-tsudev` (tài khoản GIỮ TÊN, nhãn `gh` `b4djl1h` - D-19), `dieuhanhcongviecxanuicam` (hệ UBND,
ngoài phạm vi).

## 2. Quyết định

1. **Phạm vi tự merge**: PR có tác giả `tsumind-tsudev` (tài khoản agent của máy) do phiên agent tạo, ở repo thuộc hệ TsuMIND
   (`tsumind-org`, `TsuGameLabs`). Agent merge bằng chính tài khoản đó.
2. **Điều kiện bắt buộc trước khi merge** (thiếu một ⇒ không merge, sửa tiếp hoặc báo):
   - MỌI check đã chạy xong và `SUCCESS`/`SKIPPED`/`NEUTRAL` (kể cả CodeQL, gitleaks, GitGuardian, cổng bản quyền, cổng quy ước);
     check đỏ ⇒ agent sửa nguyên nhân thật, không tắt check, không sửa test cho xanh giả.
   - `mergeStateStatus = CLEAN` (không xung đột, không BEHIND khi repo đòi cập nhật); không còn bình luận review chưa giải quyết.
   - Agent đã đọc toàn bộ diff (không có bí mật, không đổi ngoài phạm vi PR).
   - Có lượt Approve hợp lệ còn hiệu lực sau push cuối (ADR-0011; tài khoản `nguoi-duyet` theo rào chắn ADR-0005, hoặc chủ dự án).
   - Kiểu gộp theo cài đặt repo (đọc `gh repo view --json mergeCommitAllowed,squashMergeAllowed,rebaseMergeAllowed` trước): mặc định
     merge commit; repo chỉ cho squash ⇒ `gh pr merge --squash` (gặp thật ở tsudisk 03/12/2026: `--merge` bị từ chối "Merge commits
     are not allowed").
   - PR xếp chồng: merge từ dưới lên (merge commit nếu repo cho phép; repo chỉ squash ⇒ squash từng PR rồi `git rebase --onto` nhánh
     phía trên lên nhánh mặc định trước khi gộp tiếp, vì commit PR dưới đã bị nén thành commit khác); **đổi base PR phía trên sang nhánh mặc định TRƯỚC khi xoá nhánh PR
     phía dưới** (GitHub tự ĐÓNG PR có base bị xoá - gặp thật ở #114, phải tạo lại nhánh để mở lại).
3. **Cấm tuyệt đối**: `gh pr merge --admin` / bypass ruleset; sửa ruleset, branch protection, `CODEOWNERS`, cấu hình cổng để PR
   của chính mình qua; Approve bằng tài khoản thứ hai để giả review (đặc biệt tài khoản giữ tên `tsudev-tsudev` - D-19 gỡ quyền
   ghi của nó); dùng tài khoản `dieuhanhcongviecxanuicam` cho repo TsuMIND; force-push nhánh mặc định.
4. **Vẫn phải chủ dự án quyết định** (agent chuẩn bị PR, báo, không merge):
   - PR làm YẾU bảo mật (`SECURITY_BASELINE.md` 12.4): nới quyền, gỡ cổng/kiểm tra, mở công khai repo, đổi ruleset theo hướng lỏng.
   - Khoá ký phát hành/updater, keystore, code signing: không tạo/xoay/thay (CLAUDE.md, 12.3).
   - Cổng "Bảo vệ bản quyền" đòi duyệt của `nguyentrangtinhsu` (tài khoản không có trên máy): giữ nguyên - PR đổi tên đã được miễn
     trừ tất định (ADR-0001); PR chạm `LICENSE*`/`NOTICE*`/workflow cổng vẫn vào hàng đợi chủ dự án.
5. **PR/đề nghị của tài khoản KHÁC** (người ngoài, cộng tác viên, bot như Dependabot/Renovate, tài khoản lạ): agent KHÔNG merge,
   KHÔNG Approve, KHÔNG chạy mã của PR trên máy. Thống kê bảng: repo, PR, tác giả, loại thay đổi, tệp nhạy cảm (workflow, script cài,
   lockfile, `package.json` scripts, khoá/URL updater), trạng thái check, mức rủi ro, **gợi ý xử lý** (ví dụ: Dependabot bản vá nhỏ,
   check xanh, chỉ đổi phiên bản đã ghim sha ⇒ gợi ý merge; PR người ngoài chạm workflow ⇒ gợi ý đóng hoặc yêu cầu tách, không chạy
   `pull_request_target`). Công cụ: `node scripts/hang-doi-phe-duyet.mjs`.
6. **Nhật ký**: mỗi lần tự merge, agent ghi một dòng vào `logs/STATE.md` (PR, commit merge, check) và bình luận PR
   `Tự merge theo ADR-0002 - mọi check xanh` để kiểm toán.

## 3. Hệ quả

- Tốt: hết thao tác tay cho PR máy móc; không tài khoản nào Approve giả; ruleset và mọi check giữ nguyên.
- Rủi ro còn lại: phiên agent bị chèn lệnh có thể merge PR độc ⇒ giảm bằng: check bắt buộc xanh (gitleaks, CodeQL, GitGuardian),
  cấm bypass, cấm sửa cổng, PR tài khoản khác không bao giờ tự merge, nhật ký kiểm toán; chủ dự án xem `logs/STATE.md`/lịch sử PR.
- Theo dõi: nếu ruleset repo nào sau này đòi >= 1 review, agent KHÔNG hạ xuống 0 - báo chủ dự án.
