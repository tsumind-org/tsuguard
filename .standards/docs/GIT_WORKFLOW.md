# QUY TRÌNH GIT - nhánh, commit, PR, phát hành (v2.9.0)

> **v2.8.0** (11/12/2026, bộ quy ước v13.84.0, phiếu KN-0053): mục 4.8 workflow dữ liệu định kỳ chỉ kiểm + mở issue; mẫu `templates/workflow-chi-kiem/`.

> **v2.7.0** (03/12/2026, bộ quy ước v13.18.0, sự cố #239): mục 4.5 PR xếp chồng luôn đặt base `main`.

> **v2.6.0** (03/12/2026, bộ quy ước v13.11.0, phiếu KN10): mục 4.5 thứ tự gộp khi check ghim lượt duyệt theo head SHA; mục 4.1 hook
> pre-push chạy test theo tệp đổi phải đối chiếu ref được đẩy với `HEAD`.
>
> **v2.5.0** (03/12/2026, bộ quy ước v13.8.0, ADR-0014, phiếu KN9): mục 4.5 - PR của máy chạm tệp nhạy cảm cũng tự Approve + gộp
> (rà sâu, hậu kiểm STATE), từ ADR-0020 (13.35.0) cả làn C (ký/updater, quyền workflow, CODEOWNERS, hook, cổng) cũng tự gộp sau rà độc lập.
>
> **v2.4.0** (03/12/2026, bộ quy ước v13.6.0, phiếu KN7): mục 4.5 làn A tự duyệt tệp nhạy cảm rủi ro thấp (ADR-0013); mục 4.7 khuôn
> "CI PR <= 10 phút".
> **v2.3.0** (03/12/2026, bộ quy ước v13.3.0, phiếu HD3): mục 4.5 ủy quyền thường trực - PR của tài khoản trên máy agent tự làm
> trọn PR → CI → Approve → gộp → deploy; PR ngoài máy báo chủ dự án ngay (`AGENT_PROTOCOL.md` 6.3.1).
> **v2.2.0** (03/12/2026, bộ quy ước v12.3.0, phiếu KN1/KN2/KN3 03/12): mục 4.1 test theo đồ thị phụ thuộc + chạy đủ test sau
> sync đổi nguyên văn; mục 4.6 CI và sự cố GitHub (`workflow_dispatch` bắt buộc cho workflow PR, `scripts/ci-cho.sh`); mục 6 cấm lách
> ruleset khi sự cố.

## 1. Nhánh

| Nhánh | Vai trò | Quy tắc |
| --- | --- | --- |
| `main` | Luôn ở trạng thái phát hành được | Cấm push thẳng. Chỉ vào bằng PR đã qua cổng kiểm |
| `feat/<mô-tả>` | Tính năng mới | Tách từ `main`, sống ngắn |
| `fix/<mô-tả>` | Sửa lỗi | |
| `chore/<mô-tả>` | Việc hạ tầng, phụ thuộc, quy ước | |
| `docs/<mô-tả>` | Chỉ tài liệu | |
| `hotfix/<mô-tả>` | Sửa khẩn cho production | Được rút gọn quy trình duyệt, nhưng không bỏ cổng kiểm |

- Tên nhánh dùng `kebab-case`, tiếng Việt không dấu hoặc tiếng Anh:
  `feat/tim-kiem-khong-dau`, `fix/mat-dau-khi-go-nhanh`.
- Nhánh `SHOULD` sống dưới **3 ngày**. Nhánh sống lâu là nhánh sẽ xung đột.
- Xóa nhánh ngay sau khi merge.

## 2. Cấu hình bảo vệ nhánh `main` (bắt buộc)

Tại `Settings -> Branches -> Add rule` cho `main`:

- [x] Require a pull request before merging - **số người duyệt theo mục 4.4**
- [x] Require status checks to pass - chọn cổng kiểm quy ước và test
- [x] Require branches to be up to date before merging
- [x] Require conversation resolution before merging
- [x] Do not allow bypassing the above settings
- [ ] Allow force pushes - **để tắt**
- [ ] Allow deletions - **để tắt**

## 3. Commit

Định dạng: `loại(phạm-vi): mô tả ngắn`

```
feat(search): tìm không dấu ra kết quả có dấu
fix(auth): sửa hết hạn token khi đổi múi giờ
chore(deps): nâng vite lên 5.4.11
docs(security): bổ sung quy trình ứng phó lộ secret
```

| Loại | Dùng khi |
| --- | --- |
| `feat` | Thêm tính năng người dùng thấy được |
| `fix` | Sửa lỗi |
| `docs` | Chỉ tài liệu |
| `style` | Định dạng mã, không đổi hành vi |
| `refactor` | Đổi cấu trúc mã, không đổi hành vi và không sửa lỗi |
| `perf` | Cải thiện hiệu năng |
| `test` | Thêm hoặc sửa test |
| `build` | Hệ thống build, phụ thuộc |
| `ci` | Cấu hình CI |
| `chore` | Việc còn lại |
| `revert` | Hoàn nguyên commit trước |

**Quy tắc:**

- Dòng đầu tối đa **72 ký tự**, viết thường sau dấu hai chấm, không chấm cuối câu.
- Dùng thể mệnh lệnh: "sửa", "thêm", "bỏ" - không dùng "đã sửa", "đang thêm".
- Thay đổi phá vỡ: thêm `!` sau phạm vi và một đoạn `BREAKING CHANGE:` trong thân:
  ```
  feat(tokens)!: đổi giá trị text-muted cho đạt WCAG AA

  BREAKING CHANGE: ảnh chụp giao diện và test tương phản của mọi repo con
  cần chạy lại. Xem hướng dẫn nâng cấp trong CHANGELOG.
  ```
- Một commit làm **một việc**. Commit trộn 3 việc thì không hoàn nguyên riêng
  được việc nào.
- Chỉ dùng gạch ngang ngắn `-` trong mọi phần của commit message.

## 4. Pull Request

### 4.1. Trước khi mở

- [ ] Đã chạy `./scripts/check-standards.sh` và đạt.
- [ ] Đã chạy `gitleaks detect --redact` và sạch.
- [ ] Đã chạy lint và test **theo đồ thị phụ thuộc** (`MUST`, v2.2.0): workspace bị chạm + mọi workspace phụ thuộc nó (lan truyền tới
      hết) + test đọc `.standards/` khi PR có sync. Không chọn test theo TÊN tệp. Gợi ý: npm workspaces - script kiểu
      `tsumind/scripts/test-cham.js`; Cargo - `cargo test --workspace`; Flutter melos -
      `melos run test --diff=origin/main --include-dependents`. Nên gắn vào hook `pre-push`. Hook `pre-push` chạy test theo tệp đổi
      `MUST` so `local_sha` của MỌI ref được đẩy (stdin của hook) với `HEAD`: khác ⇒ chặn, báo "checkout nhánh đó rồi đẩy" - không thì
      đẩy nhánh A khi cây làm việc đang mở nhánh B sẽ cho qua im lặng (phiếu KN10, tsumind #475).
- [ ] PR sync bộ quy ước có đổi nguyên văn chuẩn (APP_INTEGRITY, PRODUCT_POLICY, mẫu...) ⇒ chạy **đủ test của mọi workspace** trong
      cùng PR (test so nguyên văn ở repo con hay đỏ sau sync - phiếu KN1 03/12/2026).
- [ ] Đã tự đọc lại toàn bộ diễn biến của chính mình.
- [ ] Đã nhả khóa của mình trong `logs/LOCKS.md`.

### 4.2. Kích thước

PR `SHOULD` dưới **400 dòng thay đổi**. Số liệu ngành cho thấy chất lượng rà
soát rơi rất nhanh sau ngưỡng này - người duyệt bắt đầu bấm "Approve" thay vì
đọc. PR lớn hơn `MUST` được tách, hoặc `MUST` ghi rõ trong phần mô tả vì sao
không tách được.

### 4.3. Mô tả PR

Theo mẫu `.github/pull_request_template.md`. Tối thiểu phải trả lời được:

1. **Vì sao** cần thay đổi này (vấn đề, không phải giải pháp).
2. **Làm gì** (tóm tắt cách tiếp cận, không liệt kê từng file).
3. **Kiểm chứng ra sao** (bước tái hiện, ảnh chụp trước/sau nếu đụng giao diện).
4. **Rủi ro và đường lùi**.

### 4.4. Rà soát

**Số người duyệt bắt buộc, theo quy mô đội:**

| Repo có bao nhiêu người ghi được | `required_approving_review_count` | Vì sao |
| --- | --- | --- |
| Từ 2 người trở lên | **1** | Luôn có người khác đọc được diễn biến |
| Một người | **0** | GitHub `MUST NOT` cho tự duyệt PR của chính mình. Đặt 1 ở repo một người là tự khóa hoàn toàn: PR không bao giờ đủ điều kiện merge |

Đặt `0` **KHÔNG** phải bỏ rà soát. Ở repo một người, những thứ sau vẫn `MUST`
giữ nguyên - chúng mới là phần chặn thật:

- Bắt buộc mở PR, `MUST NOT` đẩy thẳng vào `main`.
- Bắt buộc cổng kiểm xanh (`Require status checks to pass`).
- Bắt buộc giải quyết hết thảo luận.
- Bắt buộc áp cả với admin (`Do not allow bypassing the above settings`).
- Người mở PR tự đọc lại toàn bộ diễn biến của mình theo mục 4.1.

Khi repo có người thứ hai ghi được, `MUST` nâng lại thành `1` **ngay trong ngày
cấp quyền** - đây là bước dễ quên nhất khi mở rộng đội.

**Cách rà soát:**

- Người duyệt `MUST` thực sự chạy thử khi PR đụng luồng người dùng.
- Góp ý `MUST` nói rõ mức: `Bắt buộc sửa` / `Nên sửa` / `Góp ý thêm`. Người mở
  PR không phải đoán ý.
- Góp ý nhắm vào mã, không nhắm vào người viết.
- PR đụng xác thực, phân quyền, tải file lên, hoặc dữ liệu D2/D3 `MUST` có thêm
  một lượt rà soát bảo mật theo `templates/SECURITY_REVIEW.md`.

### 4.5. Cách merge

- **Squash and merge** là mặc định. Lịch sử `main` sạch, mỗi PR một commit.
- **Rebase and merge** khi chuỗi commit thực sự có ý nghĩa riêng và đã được dọn.
- **Merge commit**: chỉ cho nhánh phát hành.
- **Ai bấm gộp** (hệ TsuMIND, `AGENT_PROTOCOL.md` 6.3.1, phiếu HD3): PR của tài khoản trên máy (`kiem-tai-khoan-may.sh --pr <n>`
  thoát 0) ⇒ agent tự làm trọn: đẩy nhánh, mở PR, chờ CI, Approve bằng `nguoi-duyet` khi đủ rào chắn ADR-0005 2.2, gộp bằng `agent`,
  tag/release/deploy theo quy trình repo - không hỏi lại chủ dự án. PR chạm tệp nhạy cảm (làn A hay B của ADR-0013) cũng tự Approve
  + gộp theo **ADR-0014**: check xanh, đọc toàn diff + rà sâu (làn B: quyền, trigger, action, ký/deploy, bí mật), kết luận ghi ở PR,
  hậu kiểm một dòng `logs/STATE.md`. **Làn C** (ADR-0020: ký/updater, thêm/nới `permissions`/bí mật/`environment`/
  `pull_request_target`, action bên thứ ba mới, `CODEOWNERS`/ruleset, hook, cổng) tự gộp qua `duyet-pr.py --gop` khi có thêm kết luận rà độc lập
  của subagent opus; làm yếu bảo mật vẫn cần ADR trước. PR/deploy của tài khoản ngoài máy (`duyet-pr.py` thoát 4) ⇒ không Approve/gộp/deploy, báo chủ dự án NGAY kèm gợi ý theo mẫu 6.3.1 điểm 5.
- **Thứ tự gộp** (v2.6.0, ADR-0014 2.4.1): repo có check ghim lượt duyệt theo head SHA + nhánh `strict` ⇒ PR cần người duyệt gộp CUỐI:
  gộp mọi PR khác → `gh pr update-branch` → CI xanh → Approve → chạy lại riêng check ghim duyệt nếu đỏ → gộp ngay, không gộp xen giữa.
- **PR xếp chồng** (v2.7.0): nhánh làm tiếp trên nhánh của PR chưa gộp ⇒ mở PR với base **`main`** (ghi "Xếp sau #n" trong mô tả), KHÔNG
  đặt base là nhánh của PR dưới - gộp PR dưới bằng `--delete-branch` làm GitHub **đóng** PR trên (đo 03/12/2026: #239 đóng, phải mở lại
  #240). PR dưới gộp xong ⇒ `gh pr update-branch` PR trên ngay, rồi mới chờ CI/duyệt.

### 4.6. CI và sự cố GitHub (`MUST`, v2.2.0 - phiếu KN2/KN3 03/12/2026)

- Mọi workflow chạy cho `pull_request` (nhất là workflow tạo check bắt buộc của ruleset) `MUST` có `workflow_dispatch:` và job không
  dựa vào `github.event.pull_request` để chạy được khi kích tay. Lý do: lúc Actions/Webhooks sự cố, sự kiện `pull_request` không sinh run
  (ruleset BLOCKED hàng giờ) nhưng `gh workflow run <wf> --ref <nhánh>` đi qua API vẫn tạo run ngay, gắn SHA đầu nhánh nên ruleset
  tính (đo 03/12/2026 ở tsulink, tsufiles, bộ quy ước #192/#193). Cổng `check-standards.sh` mục 5h LƯU Ý workflow thiếu.
- Chờ CI bằng `.standards/scripts/ci-cho.sh <PR|SHA>` chạy MỘT lần trong tiến trình nền (AGENT_PROTOCOL 4.3.2): đọc check-run theo SHA,
  10 phút không có run ⇒ tra githubstatus + dispatch một lần, xong ⇒ in job đỏ + dòng lỗi. Kết luận theo check-run **mới nhất theo tên**
  (đúng cách ruleset xét): chạy lại job chập chờn trên cùng SHA (`gh run rerun --failed`) thì check đỏ cũ không còn tính; run trùng
  (dispatch + sự kiện PR tới trễ) không đếm đôi. Đã dispatch ⇒ sau khi xanh chờ thêm `CI_CHO_SAU_KICH` (mặc định 300s) cho run trễ; đích
  là PR ⇒ đối chiếu check bắt buộc của ruleset nhánh đích, thiếu ⇒ thoát 5 (phiếu KN4).
- Bằng chứng đo 03/12/2026 (PR #194 bộ quy ước, SHA `8d9ae8d`, UTC 02/12, sự cố "Incident with Webhooks and Actions" còn mở) - lần chạy
  thật đầu tiên của `ci-cho.sh`, agent không can thiệp lần nào:

  | Thời điểm | Sự kiện |
  | --- | --- |
  | 19:17:21 | Mở PR; `ci-cho.sh` bắt đầu chờ (`TRE=300`) |
  | 19:20:26 | Chỉ có check ứng dụng ngoài (GitGuardian), 0 check `github-actions` - không coi là "CI đã chạy" |
  | ~19:22:3x | Hết 300s ⇒ githubstatus báo sự cố ⇒ dispatch `security.yml` + `standards.yml` |
  | 19:22:44 → 19:23:52 | Hai run dispatch chạy và XANH |
  | 19:25:50 | Run của sự kiện `pull_request` mới tới (trễ 8 phút 29 giây so với lúc mở PR) - run trùng, XANH lúc 19:27:00 |

  Run trễ tới SAU lúc bản đầu của script đã báo xanh; nếu nó đỏ thì ruleset chặn gộp dù agent đã nhận "XANH" ⇒ lý do của
  `CI_CHO_SAU_KICH`. Lúc đó `actions/runs?head_sha=` và `gh run list --branch` chỉ liệt kê 2 run `pull_request`, không thấy 2 run dispatch
  dù check-run có thật ⇒ nguồn sự thật khi sự cố là `commits/<sha>/check-runs`. Thành phần githubstatus đã `operational` nhưng sự cố còn
  `investigating` thì hàng đợi sự kiện vẫn trễ ⇒ đọc cả `incidents`.
- Cũng đo 03/12 (#192): check bắt buộc (bảo vệ nhánh cổ điển) đều xanh qua dispatch, check suite gắn đúng PR, PR đã duyệt - GitHub vẫn
  `BLOCKED` vì bảng check phía PR (statusCheckRollup) chưa cập nhật trong lúc sự cố. `ci-cho.sh` đọc cả ruleset lẫn bảo vệ nhánh cổ điển
  và in `LƯU Ý` khi xanh mà PR còn `blocked`; cách đúng là chờ (tiến trình nền có trần) rồi gộp thường, không `--admin`.
- Nhận dạng: PR 0 run sau 10 phút; run `queued` lâu; run `cancelled` do `concurrency` (đẩy commit mới huỷ run cũ); runner chập chờn; lỗi
  thật. Bốn loại đầu là phía GitHub - xem `https://www.githubstatus.com/api/v2/components.json` TRƯỚC khi đụng workflow.
- **Lượt phát hành treo vì lượt cũ chờ duyệt** (KN-0025): lượt `waiting` giữ nhóm `concurrency`, lượt mới xếp hàng mãi. Tìm bằng
  `gh api "repos/<repo>/actions/runs?status=waiting"`; `head_sha` của nó là tổ tiên của `main` (`git merge-base --is-ancestor`) thì đã bị lượt mới bao trùm. Huỷ lượt cũ là
  việc 👤 khi bộ phân loại chặn agent.
- "Đường nhanh" (khuyến nghị): repo có thể cho PR chỉ sửa tài liệu/`.standards/` vẫn thoả check bắt buộc bằng job nhẹ (lọc `paths` trong
  job, không `paths-ignore` ở `on:` - check bắt buộc bị bỏ qua sẽ treo PR) để hàng đợi sau sự cố tan nhanh.

### 4.7. Khuôn "CI PR <= 10 phút" (`SHOULD`, v2.4.0 - gom KN2, KN5, tsufiles TG2 #200/#206)

Mục tiêu: PR mã thường xanh trong <= 10 phút, PR tài liệu <= 2 phút. Đổi workflow theo khuôn này thường thuộc làn A (ADR-0013) nếu
không chạm quyền/bí mật/action mới.

1. **Một target chính** cho PR (vd. tsufiles ADR-0010: chỉ `win-x64`); target khác chạy ở `push` vào `main`/lịch/phát hành. Nền tảng đã
   dừng (ADR-0009) xoá hẳn khỏi ma trận.
2. **Job `changes`** (lọc `paths` TRONG job, không ở `on:`) ⇒ PR chỉ tài liệu bỏ qua build/test nhưng check bắt buộc vẫn báo
   `SUCCESS` (mục 4.6 "đường nhanh").
3. **Chia mảnh test chậm** (UI/tích hợp) bằng `strategy.matrix.shard` song song; gộp kết quả bằng job nhẹ `needs` mọi mảnh để ruleset chỉ
   cần một tên check (đo tsufiles #206: ~65 ⇒ ~22 phút).
4. **Cache gói theo lock file** (`actions/cache` hoặc `setup-*` `cache:`) với khoá `hashFiles('**/packages.lock.json')`,
   `Cargo.lock`, `package-lock.json`...
5. **`format`/lint tách job song song** với build, không nối đuôi.
6. **`concurrency: { group: <workflow>-${{ github.ref }}, cancel-in-progress: true }`** cho PR (không đặt cho workflow phát hành/deploy).
7. `timeout-minutes` cho mọi job (mặc định 360 phút giữ runner treo); đo trước/sau bằng `gh run view --json jobs` ghi vào mô tả PR.

### 4.8. Workflow dữ liệu định kỳ: CHỈ KIỂM + mở issue, không để bot commit + mở PR (`MUST`, v2.8.0 - phiếu KN-0053)

Áp cho mọi job định kỳ hay thủ công có thể đổi tệp trong repo (chụp số liệu GitHub của trang bản quyền BQ1, bản kê, danh sách phụ thuộc...).

1. **`MUST NOT`** để job tự commit bằng `github-actions[bot]` rồi đẩy nhánh/mở PR: commit đó không qua cổng "chỉ duyệt PR của tài khoản máy"
   (`duyet-pr.py` trả `NGOÀI-MÁY`, ADR-0004/0005), và repo thường tắt "Allow GitHub Actions to create and approve pull requests" - PR
   tuần nào cũng kẹt, cách duy nhất để gộp là nới cổng ⇒ hạ bảo mật.
2. **Khuôn đúng**: job chạy lệnh `--check` chỉ đọc (mã 0 khớp, **3 lệch**, khác = lỗi mạng/API ⇒ job đỏ, KHÔNG mở issue nhầm); lệch ⇒ mở hoặc
   cập nhật issue có nhãn riêng. Quyền job chỉ `contents: read` + `issues: write`; không token trong URL push.
3. Agent thấy issue mở ⇒ chạy lệnh cập nhật trên máy, commit bằng danh tính máy, PR qua `duyet-pr.py`; gộp xong đóng issue.
4. Thân issue chỉ gồm số liệu + login đã lọc (`[A-Za-z0-9-]`), không chứa tên hiển thị người khác đặt (tránh @mention hàng loạt).
5. Chạy `workflow_dispatch` NGAY sau khi gộp workflow mới và thử cả nhánh lệch: lỗi thiết kế loại này chỉ lộ ở lần đổi dữ liệu đầu tiên.
6. Mẫu: [`templates/workflow-chi-kiem/chi-kiem-mo-issue.yml`](../templates/workflow-chi-kiem/chi-kiem-mo-issue.yml) (gốc: lotus-share #169).

## 5. Phát hành

1. Cập nhật `CHANGELOG.md`.
2. Cập nhật chuỗi phiên bản theo `VERSIONING.md`.
3. Chạy toàn bộ cổng kiểm.
4. Tạo nhãn có chú thích, đẩy nhãn lên.
5. Tạo GitHub Release kèm phần CHANGELOG tương ứng.
6. Với app desktop: đính kèm file cài đặt đặt tên đúng khuôn của `VERSIONING.md`
   mục 2, kèm SHA-256 của từng file để người tải kiểm chứng.
7. Sản phẩm chạy được (app, tool, game, web): **"Bản cũ mở lên có thấy yêu cầu cập nhật không?"** - test cổng phát hành
   `APP_INTEGRITY.md` mục 8.1 phải đạt trước bước 4 (từ bộ quy ước v11.6.0).

## 6. Việc cấm

- `MUST NOT` push thẳng vào `main`.
- `MUST NOT` `git push --force` vào nhánh chung. Khi thật sự cần, dùng
  `--force-with-lease` và báo trước cho những người đang làm trên nhánh đó.
- `MUST NOT` commit bản build, `node_modules/`, file `.env`.
- `MUST NOT` sửa lịch sử đã merge vào `main`, trừ trường hợp dọn secret bị lộ
  theo `SECURITY_BASELINE.md` mục 9.2.
- `MUST NOT` merge PR của chính mình khi repo có từ 2 người trở lên.
- `MUST NOT` tắt cổng kiểm CI để merge cho kịp. Cổng kiểm đỏ nghĩa là chưa xong.
- `MUST NOT` (sự cố CI/GitHub, mục 4.6): `gh pr merge --admin`, thêm `bypass_actors`, tắt/nới check bắt buộc hay ruleset, nhờ phiên khác
  duyệt/gộp hộ, đẩy commit rỗng hoặc đóng/mở PR lặp lại. Sự cố CI không phải lý do hạ tư thế bảo mật (`SECURITY_BASELINE.md` 12.4) -
  dispatch bằng `ci-cho.sh` hoặc chờ GitHub khôi phục.

## 7. Tên tài khoản, org và `CODEOWNERS` (từ `v10.8.0`, D-19)

Tên tài khoản/org GitHub là một phần của URL công khai: updater đã cài, manifest Scoop/winget/Homebrew, `git remote`, link
tài liệu. Đổi tên làm tên cũ **trống**; ai chiếm được tên cũ thì cắt mọi chuyển hướng hoặc dựng repo giả cùng tên.

- `MUST NOT` đổi tên tài khoản/org khi còn URL công khai, updater đã cài hay manifest gói phụ thuộc tên đó. Chỉ đổi sau danh
  mục kiểm kê: `scripts/b11/gh-url-audit.sh --owner <tên>` = 0 (trừ log lịch sử, tài liệu bản cũ neo thẻ) hoặc ADR chấp nhận rủi ro.
- Đổi tên xong `MUST` giữ tên cũ **cùng lúc** bằng tài khoản/org trống mang tên cũ, rồi thêm tên cũ vào danh sách bất khả xâm
  phạm (`AGENTS.md` mục 4). Tài khoản/org giữ tên `MUST NOT` chứa repo trùng tên repo cũ (tạo repo cùng tên cắt chuyển hướng).
- `CODEOWNERS`, ruleset bypass actor, danh sách người duyệt `MUST` dùng **team của org** (`@tsumind-org/maintainers`; tên chuyển tiếp
  `chu-so-huu` - `NAMING_CONVENTION.md` mục 20.2), `MUST NOT`
  dùng tên người: đổi tên người làm quy tắc mất hiệu lực im lặng (`Unknown owner`) hoặc trỏ sang tài khoản khác chiếm tên.
- Link updater, manifest, tài liệu tải về `MUST` dùng URL org (`github.com/tsumind-org/<repo>`), không dùng tài khoản cá nhân.
- Kiểm: `check-standards.sh` mục 5c (tên người trong `CODEOWNERS` + `GET repos/{owner}/{repo}/codeowners/errors` khi có `gh`).
  Quy trình đầy đủ và hiện trạng tài khoản: `TSUMIND_MIGRATION.md` mục 0.6.2.
