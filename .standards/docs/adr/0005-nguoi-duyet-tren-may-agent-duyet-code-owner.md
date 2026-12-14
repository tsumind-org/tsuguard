# ADR-0005: Tài khoản người duyệt đăng nhập trên máy (không bao giờ active); agent Approve code owner có rào chắn

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án chốt 02/12/2026 (~13:00) trực tiếp với phiên điều phối, chọn **"Đổi ADR, có rào chắn"**
  (không phải nguyên văn đề xuất phiếu AM3); bộ quy ước `v11.3.0`
- **Ngày**: 02/12/2026
- **Người quyết định**: chủ dự án; phiếu `20261202-AM3` (phiên `tsufiles-d8`) đề xuất, phiên điều phối soạn rào chắn
- **Thay thế một phần**: ADR-0004 mục 2.1 (định nghĩa vai trò `nguoi-duyet` "`MUST NOT` đăng nhập trên máy") và mục 2.4 câu "không
  Approve bằng tài khoản thứ hai" (chỉ với tài khoản vai trò `nguoi-duyet`, trong rào chắn mục 2.3 dưới đây). ADR-0002 mục 3 ý
  "Approve bằng tài khoản thứ hai" vẫn cấm với MỌI tài khoản khác (nhất là tài khoản giữ tên `tsudev-tsudev`, `ngoai-pham-vi`).
  Phần còn lại của ADR-0002/0004 GIỮ NGUYÊN.
- **Liên quan**: `AGENT_PROTOCOL.md` 6.3, `SECURITY_BASELINE.md` 12.5, `scripts/kiem-tai-khoan-may.sh`, `templates/tai-khoan-may.tsv`,
  ADR-0001 (cổng bản quyền)

## 1. Bối cảnh

ADR-0004 (sáng 02/12/2026) đăng xuất `nguyentrangtinhsu` khỏi máy agent. Chiều cùng ngày, chủ dự án tự đăng nhập lại tài khoản đó
vào `gh` và yêu cầu agent tự phê duyệt/gộp PR do agent các tài khoản trên máy tạo: nhiều repo có vùng code owner (`.github/`, cổng
kiểm) đòi Approve của `nguyentrangtinhsu`, khiến PR máy móc chờ người cả ngày. PR của tài khoản KHÔNG ở trên máy thì agent báo lại.

Phiên tsufiles hỏi lại (mâu thuẫn ADR-0004, rủi ro "máy bị chiếm = duyệt được mọi thứ"); chủ dự án vẫn chọn đổi ADR. Phiên điều phối
hỏi tiếp mức rào chắn; chủ dự án chọn **có rào chắn**: tệp nhạy cảm vẫn chờ chính chủ dự án duyệt trên web.

**Bẫy đã gặp 02/12** (tsufiles): `gh auth login` làm tài khoản mới thành **active** ⇒ `gh pr create` của agent tạo PR #175 đứng tên
người duyệt (đã đóng, mở lại #176 bằng tài khoản agent). Điều phối đã `gh auth switch --user tsudev-tsudev` lúc 13:00.

## 2. Quyết định

### 2.1. Vai trò `nguoi-duyet` (thay định nghĩa ở ADR-0004 mục 2.1)

- `nguoi-duyet`: tài khoản người duyệt code owner/cổng (`nguyentrangtinhsu`). **Được** đăng nhập trong `gh` trên máy nhưng
  `MUST NOT` là tài khoản **active**. Agent chỉ dùng nó cho đúng MỘT lệnh:
  `GH_TOKEN=$(gh auth token --user nguyentrangtinhsu) gh pr review <số> --repo <owner/repo> --approve --body "..."`.
  `MUST NOT` dùng nó để tạo PR, push, gộp, bình luận khác, sửa cài đặt, git credential hay trình duyệt.
- Tài khoản **active** của `gh` `MUST` luôn có vai trò `agent` (`tsumind-tsudev`, nhãn `tsudev-tsudev`). Sau mọi `gh auth login`:
  `gh auth switch --user tsudev-tsudev`. Thao tác ghi trong script/agent `SHOULD` đặt `GH_TOKEN=$(gh auth token --user tsudev-tsudev)`
  thay vì dựa vào tài khoản active.
  > **Cập nhật 03/12/2026**: nhãn `gh` nay khớp tên thật - dùng `--user tsumind-tsudev` (agent) thay `--user tsudev-tsudev` (nay là
  > tài khoản `cam`) ở mọi lệnh trên; xem `TSUMIND_MIGRATION.md` mục (c), `AGENT_PROTOCOL.md` 6.3.
- `scripts/kiem-tai-khoan-may.sh` thoát 1 khi: tài khoản lạ; tài khoản active không phải vai trò `agent` (kể cả `nguoi-duyet` active).
  `nguoi-duyet` đăng nhập nhưng không active ⇒ OK. Chỉ chủ dự án thêm/đổi vai trò trong danh sách (giữ nguyên ADR-0004).

### 2.2. Được Approve thay khi ĐỦ mọi điều kiện (thiếu một ⇒ không Approve, vào hàng đợi chủ dự án)

1. Tác giả PR có vai trò `agent` theo `kiem-tai-khoan-may.sh --vai-tro <login>` (kể cả PR phiên khác trên máy mở). PR của
   `nguoi-duyet` (như #175), `cam`, `ngoai-pham-vi`, `bot-dependabot`, `ngoai` ⇒ KHÔNG Approve thay.
2. `kiem-tai-khoan-may.sh` (không đối số) OK ngay trước khi Approve.
3. Mọi check xanh (`SUCCESS`/`SKIPPED`/`NEUTRAL`), `mergeStateStatus` chỉ còn chờ review (không xung đột, không check đỏ).
4. Agent đã đọc TOÀN BỘ diff: không bí mật, không đổi ngoài phạm vi PR, không làm yếu bảo mật (`SECURITY_BASELINE.md` 12.4).
5. Không tệp nhạy cảm (mục 2.3): `gh pr diff <số> --name-only | kiem-tai-khoan-may.sh --tep-nhay-cam` thoát 0 **và** agent đọc diff
   không thấy nội dung nhạy cảm nằm trong tệp thường (khoá/URL updater, khoá công khai ký, `environment: production`, kênh ủng hộ).
6. Bình luận duyệt: `Approve theo ADR-0005 - tác giả agent, mọi check xanh, đã đọc toàn diff, không tệp nhạy cảm`; ghi MỘT dòng
   `logs/STATE.md` (repo, PR, người duyệt, lý do). Gộp sau đó bằng tài khoản `agent` theo ADR-0002.

### 2.3. Tệp nhạy cảm - VẪN chờ chủ dự án tự duyệt trên web/GitHub Mobile

> **Sửa bởi ADR-0014 (03/12/2026)**: tệp nhạy cảm/làn B không còn bắt buộc chờ chủ dự án - agent trên máy tự Approve + gộp với rào
> chắn bù ADR-0014 2.2; chỉ nhóm DỪNG tối thiểu ADR-0014 2.3 vẫn chờ.

- Workflow và cổng kiểm: `.github/workflows/**`, `.github/actions/**` (gồm workflow phát hành/ký/deploy production), script cổng
  (`scripts/check-*`, `scripts/kiem-*`), cấu hình cổng (`.gitleaks*`, `.github/codeql/**`, `dependabot.yml`), mọi tệp có `ban-quyen`
  trong đường dẫn (`config/ban-quyen.json`, `scripts/bao-ve-ban-quyen*.mjs`, `templates/ban-quyen/**`).
- Ngoại lệ `.standards/**` (bản đồng bộ bộ quy ước): duyệt thay được khi `.standards/MANIFEST.sha256` của PR TRÙNG BYTE với tệp cùng
  tên ở tag `v<.standards/VERSION>` của `tsumind-org/tsumind-standards` (`gh api .../contents/MANIFEST.sha256?ref=v<X>`) và
  `sha256sum --check` đạt trong CI (`check-standards.sh`); lệch ⇒ chờ chủ dự án.
- Quyền duyệt: `CODEOWNERS` (mọi vị trí), ruleset/branch protection (`.github/rulesets/**`).
- Bản quyền: `LICENSE*`, `NOTICE*`, `COPYING*`, `AUTHORS*` - và mọi PR mà cổng "Bảo vệ bản quyền" (ADR-0001) đòi duyệt.
- Phát hành, ký, updater: tệp có `release`/`publish`/`deploy`/`sign`/`updater` trong tên, `wrangler.toml`/`wrangler.json*`,
  `tauri.conf.json`, `ForkConfig.h`, khoá/chứng thư (`*.keystore`, `*.jks`, `*.pfx`, `*.p12`, `*.snk`, `*.pem`, `*.pub`,
  `*.asc`, `*.gpg`, `key.properties`).
- Kênh ủng hộ: `FUNDING.yml`, tệp có `ung-ho`/`donat`/`sponsor` trong tên.

Danh sách tất định này là lớp lọc đầu (thoát 1 ⇒ chắc chắn chờ người); thoát 0 không thay việc đọc diff (điều kiện 2.2.5).

> **Sửa bởi ADR-0013 (03/12/2026, bộ quy ước v13.6.0)**: tệp nhạy cảm chia làn A (tự duyệt có điều kiện - workflow chỉ đổi hiệu
> năng, `docs/*.md` khớp vì tên, `.gitleaksignore` chỉ thêm luật chung; quyết bằng `scripts/kiem-lan-a.py`) và làn B (giữ nguyên mục
> này). Điều kiện 2.2.5 đọc theo ADR-0013 mục 2.3.

### 2.4. Giữ nguyên

Cấm `--admin`/bypass; cấm sửa ruleset/`CODEOWNERS`/cổng/team để PR của mình qua; cấm Approve bằng tài khoản `cam`/`ngoai-pham-vi`;
ruleset đòi review không bao giờ hạ; PR tài khoản ngoài máy (người ngoài, bot khác ngoài rào chắn Dependabot ADR-0004 2.3, tài khoản
lạ) ⇒ thống kê + báo chủ dự án (`node scripts/hang-doi-phe-duyet.mjs`); khoá ký/updater, PR làm yếu bảo mật chờ chủ dự án.

## 3. Hệ quả

- Tốt: PR máy móc chạm vùng code owner không còn chờ người; tệp nhạy cảm vẫn có người thật duyệt.
- **Rủi ro chấp nhận**: máy agent bị chiếm ⇒ duyệt được vùng code owner (mất lớp "người khác duyệt" cho tệp thường). Giảm bằng:
  rào chắn 2.2-2.3 (loại workflow, khoá ký, updater, bản quyền, kênh ủng hộ, PR hạ bảo mật); token OAuth của `gh` chỉ trên ổ Linux
  quyền 600; `kiem-tai-khoan-may.sh` đầu phiên (tài khoản lạ / active sai ⇒ dừng tự duyệt + báo, có thể là dấu hiệu bị chiếm);
  nhật ký STATE + bình luận PR; mọi check (CodeQL, gitleaks, GitGuardian) vẫn bắt buộc.
- Ngoại lệ ghi nhận: tsufiles#176 (chạm `.github/workflows/website.yml`, deploy production) được Approve + gộp TRƯỚC khi có rào chắn;
  diff giống #175 đã được điều phối rà an toàn ⇒ không hoàn tác. Từ nay PR loại này chờ chủ dự án.
- Việc `[OWNER]` của ADR-0004 "thu hồi OAuth GitHub CLI của `nguyentrangtinhsu`" **hết hiệu lực** (tài khoản nay dùng có chủ đích
  trên máy). Chủ dự án `SHOULD` giữ 2FA và xem định kỳ Settings → Security log của tài khoản đó.
- Đảo lại (đăng xuất người duyệt) chỉ cần: `gh auth logout --user nguyentrangtinhsu` + đổi vai trò trong danh sách; không cần sửa script.
- **Bổ sung 10/12/2026** ([ADR-0032](0032-tac-gia-commit-la-chu-du-an.md), XD-0048): email noreply của `nguyentrangtinhsu` là tác
  giả commit do máy tạo; tài khoản vẫn KHÔNG BAO GIỜ active, vẫn chỉ Approve. GitHub không chặn tác giả commit tự duyệt (chỉ chặn tác giả
  PR và người đẩy cuối) nên rào chắn ADR-0011 giữ nguyên.
