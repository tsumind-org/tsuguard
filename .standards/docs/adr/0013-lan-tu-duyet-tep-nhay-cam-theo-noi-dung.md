# ADR-0013: Làn tự duyệt có điều kiện cho tệp nhạy cảm rủi ro thấp - phân làn theo NỘI DUNG thay đổi

- **Trạng thái**: ĐỀ XUẤT - chủ dự án yêu cầu 03/12/2026 ("bổ sung vào bộ quy ước để lập trình viên/agent có thể tự thực hiện mà không
  cần tôi thao tác nhằm tiết kiệm thời gian"); CÓ HIỆU LỰC khi chủ dự án duyệt + gộp PR mang ADR này (PR chạm `scripts/kiem-*` và
  workflow nên chính nó đi làn B). Bộ quy ước `v13.6.0`
- **Ngày**: 03/12/2026
- **Người quyết định**: chủ dự án; phiếu `20261203-KN7` (phiên `tsufiles`) đề xuất, phiên điều phối soạn rào chắn + script
- **Sửa một phần**: ADR-0005 mục 2.3 (danh sách tệp nhạy cảm "khớp tên ⇒ chờ người") và điều kiện 2.2.5. Phần còn lại của ADR-0005,
  ADR-0002, ADR-0004, ADR-0011 GIỮ NGUYÊN.
- **Liên quan**: `scripts/kiem-lan-a.py` (+ `scripts/test-kiem-lan-a.sh`), `scripts/kiem-tai-khoan-may.sh --tep-nhay-cam`,
  `SECURITY_BASELINE.md` 12.4, `GIT_WORKFLOW.md`, `AGENT_PROTOCOL.md` 6.3.1, ADR-0009 (nền tảng đã dừng)

## 1. Bối cảnh

- Danh sách ADR-0005 2.3 khớp theo TÊN tệp. Ở tsufiles 03/12/2026, 4/4 PR đang mở kẹt chờ chủ dự án dù rủi ro thấp: #198 (Markdown
  `docs/CODE_SIGNING_POLICY.md` khớp vì chữ `sign`), #200 (thu hẹp ma trận CI, thêm job `format`), #206 (chia UI test 3 mảnh song song),
  #207 (chỉ THÊM 8 dòng `.gitleaksignore` đã phân loại).
- Mọi việc tăng tốc build gần như luôn chạm `.github/workflows/**`, nên đúng phần chủ dự án muốn bỏ lại là phần luôn chờ người.
- Bỏ hẳn workflow khỏi danh sách thì hạ bảo mật (`permissions`, `pull_request_target`, action lạ, bước ký/deploy) - không chấp nhận
  (12.4). Cần phân làn theo NỘI DUNG thay đổi, bằng script tất định, fail-closed.

## 2. Quyết định

> **Sửa bởi ADR-0014 (03/12/2026)**: tệp nhạy cảm/làn B không còn bắt buộc chờ chủ dự án - agent trên máy tự Approve + gộp với rào
> chắn bù ADR-0014 2.2; chỉ nhóm DỪNG tối thiểu ADR-0014 2.3 vẫn chờ.

### 2.1. Hai làn

- **Làn A - tự duyệt có điều kiện**: tệp nhạy cảm mà `scripts/kiem-lan-a.py` xếp làn A. Người duyệt trên máy (ADR-0005 2.1) được
  Approve thay khi đủ rào chắn mục 2.4.
- **Làn B - giữ nguyên chờ chủ dự án** (mọi tệp nhạy cảm còn lại, gồm): khoá/chứng thư; bước/job ký, updater, deploy production (job có
  `environment:`); `permissions`, bí mật, token; action bên thứ ba mới hoặc đổi SHA (Dependabot vẫn đi ADR-0004); workflow mới;
  `.github/actions/**`; script cổng `scripts/check-*`/`scripts/kiem-*`; `.gitleaks.toml`, CodeQL, `dependabot.yml`; CODEOWNERS, ruleset;
  bản quyền (`LICENSE*`, `NOTICE*`, `ban-quyen`); kênh ủng hộ; `wrangler.*`, `tauri.conf.json`, `ForkConfig.h`; mọi PR làm YẾU bảo mật.

### 2.2. Làn A gồm đúng ba nhóm (script quyết, không phải agent)

1. **Workflow "chỉ hiệu năng"** - `.github/workflows/*.yml|yaml` đã có ở base, so bản base với head (YAML đã phân tích):
   - không đổi `permissions`, `env`, `defaults` cấp tệp; `on` giữ nguyên sự kiện và bộ lọc, chỉ được đổi `paths`/`paths-ignore`;
   - job đã có: không đổi `permissions`, `environment`, `secrets`, `uses` (gọi workflow khác), `container`, `services`; job có
     `environment` không được sửa gì; job mới không khai các khoá đó;
   - mọi `uses:` ở bản head ghim SHA 40 ký tự VÀ đã có nguyên văn ở bản base (chép bước checkout/cache sang job mới được, thêm action
     hay đổi SHA thì không);
   - số lần xuất hiện các chuỗi nguy hiểm không tăng: `secrets.`, `github.token`/`GITHUB_TOKEN`/`id-token`, `permissions:`,
     `environment:`, `pull_request_target`/`workflow_run`/`issue_comment`/`repository_dispatch`, lệnh đẩy/ký/phát hành (`git push`,
     `gh release`, `gh api`, `wrangler`, `signtool`, `minisign`, SignPath, `npm|cargo publish`, `docker push`...), `curl` ghi mạng,
     biểu thức chèn dữ liệu PR (`github.event.`, `github.head_ref`, `inputs.`), `GITHUB_ENV`/`GITHUB_PATH`, `persist-credentials: true`;
   - xoá cả tệp hoặc cả job chỉ khi tên chứa nền tảng đã dừng (`macos`/`ios`/`darwin`/`apple`, ADR-0009) và job không có `environment`;
   - `actionlint` + `zizmor` (bản ghim sha256) có trên PATH và đạt trên bản head; thiếu công cụ ⇒ thoát 2 (không quyết).
   Được phép nhờ vậy: ma trận, `needs`, `concurrency`, `timeout-minutes`, cache, `paths`, chia mảnh test, tách job `format` song song.
2. **Tài liệu khớp vì tên** - `*.md` dưới `docs/` chỉ khớp do từ khoá phát hành/ký/updater trong tên (không thực thi). `LICENSE*`,
   `NOTICE*`, CODEOWNERS, `FUNDING.yml`, `ban-quyen` vẫn làn B vì lý do khớp khác.
3. **`.gitleaksignore` chỉ thêm** - không xoá/sửa dòng cũ; mỗi dòng mới đúng `<sha40>:<tệp>:<luật>:<dòng>`, luật thuộc nhóm chung
   (`generic-*`, `tsuguard-generic-*`), `<sha>` có trong lịch sử git (chạy trong bản clone đủ lịch sử). Luật của nhà cung cấp cụ thể
   (AWS, GitHub, Cloudflare...) ⇒ làn B + phiếu XK (`SECURITY_BASELINE.md` 12.3).

Lệnh: `.standards/scripts/kiem-lan-a.py --pr <số> [--repo <o/r>]` (chỉ GET qua `gh`). Thoát 0 = mọi tệp nhạy cảm của PR thuộc làn A;
1 = có tệp làn B; 2 = không quyết được (fail-closed, coi như làn B).

### 2.3. Điều kiện 2.2.5 của ADR-0005 đọc lại thành

"Không tệp nhạy cảm (`--tep-nhay-cam` thoát 0), **hoặc** mọi tệp nhạy cảm thuộc làn A (`kiem-lan-a.py --pr <số>` thoát 0) và đủ rào
chắn ADR-0013 2.4" - kèm vế cũ: agent đọc diff không thấy nội dung nhạy cảm nằm trong tệp thường.

### 2.4. Rào chắn bù cho làn A (giữ hoặc nâng tư thế bảo mật, 12.4)

1. Đủ điều kiện 2.2.1-2.2.4 và 2.2.6 của ADR-0005 (tác giả `agent`, tài khoản máy OK, mọi check xanh, đã đọc toàn diff).
2. Có ít nhất một lần chạy THẬT của mỗi job bị đổi trên commit head của PR (không chỉ `SKIPPED`), trừ job bị xoá.
3. Rà độc lập: một subagent `model: "opus"` đọc riêng diff các tệp làn A, kết luận đăng thành bình luận PR (`Rà làn A - ADR-0013:
   <kết luận>`) TRƯỚC khi Approve. Subagent nêu bất kỳ nghi ngờ nào ⇒ làn B.
4. Bình luận duyệt: `Approve theo ADR-0005 + ADR-0013 làn A - <nhóm 1/2/3>, kiem-lan-a thoát 0, rà độc lập đạt`.
5. **Hậu kiểm**: mỗi PR gộp theo làn A ghi một dòng vào `logs/STATE.md` của repo (`làn A: #<số> <nhóm> <tóm tắt>`) và bản tin tuần của
   phiên điều phối; chủ dự án phản đối ⇒ agent revert ngay bằng PR mới (làn B).
6. Không đổi ruleset/CODEOWNERS, không `--admin`, không bypass - làn A chỉ thay NGƯỜI bấm Approve, không thay cổng.

## 3. Hệ quả

- Tối ưu CI và tài liệu phát hành không còn chờ chủ dự án; phần có thể gây hại thật (quyền, bí mật, ký, deploy, action lạ) vẫn chờ.
- Rủi ro còn lại: lệnh `run:` mới mà danh sách chuỗi nguy hiểm không bắt được. Bù bằng: token PR vẫn chỉ `contents: read` (không đổi
  được `permissions` ở làn A), `zizmor` bắt chèn biểu thức, rà độc lập + hậu kiểm. Thêm mẫu vào `DANGER` khi gặp - sửa script = làn B.
- Script là tệp `scripts/kiem-*` nên mọi thay đổi của chính nó luôn làn B (không tự nới được).
- Tăng tốc build dùng chung: khuôn "CI PR <= 10 phút" ở `GIT_WORKFLOW.md` mục 4.7.
