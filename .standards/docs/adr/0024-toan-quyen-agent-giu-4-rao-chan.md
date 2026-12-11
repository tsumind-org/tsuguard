# ADR-0024: Toàn quyền cho agent mọi repo trên máy, giữ đúng 4 rào chắn

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án quyết 05/12/2026 trong phiên điều phối tsumind-standards (chọn qua câu hỏi, phương án
  "Giữ cả 4 rào chắn"), sau phiếu `XD-0013` từ tsuscan; bàn giao `BG-0004`. Bộ quy ước `v13.46.0`.
  Đây là thay đổi NỚI bảo mật (`SECURITY_BASELINE.md` 12.4) có chủ dự án duyệt rõ.
- **Ngày**: 05/12/2026
- **Thay**: ADR-0023 mục 2.2 (thoát 3 "phần của chủ dự án") và mục 3 điểm 4 ("chủ dự án tự tay Approve PR đổi B.1b"); ADR-0011 mục 2.2
  điểm 2 (PR chạm tệp nhạy cảm ⇒ chủ dự án tự duyệt) và điểm 3 (Dependabot phải gom vào PR của máy; MAJOR ⇒ PR nâng cấp riêng);
  ADR-0004 mục 2.3 phần giới hạn Dependabot vá/minor; câu "Vẫn để chủ dự án" ở `AGENT_PROTOCOL.md` 6.3.
- **Giữ nguyên**: ADR-0011 mục 2.1 + 2.3 (ruleset 1 người duyệt, 0 bypass, cấm `--admin`, cấm hạ số lượt duyệt); ADR-0015/0020 (chỉ
  Approve qua `duyet-pr.py`, làn B/C, rà độc lập opus); ADR-0022 (Environment qua `duyet-moi-truong.py`); thoát 4 với PR của tài khoản
  ngoài máy; ADR-0019 (khoá ký ngoài phạm vi).
- **Liên quan**: `scripts/agent-hooks/duyet-pr.py` (+ `test-duyet-pr.py` 91 ca), `templates/claude-permissions.json` (`autoMode.allow`),
  `templates/ban-quyen/AGENTS-B1b.md`, `AGENT_PROTOCOL.md` 6.3/6.3.1, `SECURITY_BASELINE.md` 12.5, phiếu `XD-0013`, `BG-0004`.

## 1. Bối cảnh

Chủ dự án viết trong phiên tsuscan 05/12/2026 (hai lần, nguyên văn ở `XD-0013` mục 1): mọi agent mọi repo `~/projects/*` có toàn quyền
để task/Phase không dừng, gồm toàn quyền dùng tài khoản `nguyentrangtinhsu` duyệt + gộp PR, đóng Dependabot và xử lý mọi cảnh báo bảo
mật. Sau ADR-0020/0023 agent vẫn dừng ở 3 lớp: (1) `duyet-pr.py` thoát 3 khi PR chạm giấy phép/NOTICE/dòng bản quyền (vd. tsuscan #27
đổi `tsudev` → `TsuMIND` trong `NOTICE` theo NAMING 21.3); (2) Dependabot chỉ được gom vào PR của máy, MAJOR phải làm PR riêng;
(3) mẫu quyền máy chỉ chủ dự án áp.

Phiên điều phối hỏi lại phạm vi; chủ dự án chọn **giữ cả 4 rào chắn, mở hết phần còn lại**.

## 2. Quyết định

### 2.1. Bốn rào chắn GIỮ (không agent nào, không lời ủy quyền chat nào mở được)

1. **Zero Secret Exposure** (`SECURITY_BASELINE.md` 12.1): không in/đọc giá trị bí mật; hook `noleak-guard` giữ nguyên.
2. **Khoá ký phát hành + khoá updater**: agent không tạo, xoay, thay, đọc khoá riêng (ADR-0019 mục ngoài phạm vi).
3. **Không vượt ruleset**: không `--admin`, không bypass actor, không hạ `required_approving_review_count`/tắt check bắt buộc, không
   force-push nhánh mặc định, không xoá repo, không đổi tên/tạo repo trùng tên cũ bất khả xâm phạm; **PR vẫn phải CI xanh**.
4. **Cảnh báo bảo mật**: agent sửa rồi đóng; chỉ đóng mà không sửa khi báo nhầm, kèm lý do có bằng chứng (`dismissed_comment`, và
   `THREAT_MODEL.md` khi chấp nhận rủi ro lâu dài); cảnh báo secret scanning của khoá thật chỉ đóng sau khi đã thu hồi (9.2).

### 2.2. Mở: agent tự duyệt + gộp MỌI PR của máy

`duyet-pr.py` không còn thoát 3. PR chạm giấy phép (`LICENSE*`/`NOTICE*`/`COPYING*`/`TRADEMARKS*`/`AUTHORS*`), dòng có dấu hiệu bản
quyền, chính cổng bản quyền và cấu hình (`nguoi_duyet`), kênh ủng hộ, workflow, cổng kiểm, `CODEOWNERS`, ruleset JSON trong repo, cấu
hình ký/updater/deploy đi **làn C**: bắt buộc `--da-ra` + `--ra-doc-lap` (kết luận subagent `model: "opus"` rà độc lập toàn diff). Phần
của chủ dự án được soi ở MỌI PR (không chỉ khi cổng đỏ: repo không có cổng thì dòng `©`/`Copyright` cũng đi làn C; tệp nhị phân chỉ
tính khi cổng đỏ), workflow tên phát hành/ký/deploy đi làn C kể cả khi chỉ nâng SHA action, và được liệt kê vào nội dung Approve (`phần của chủ dự án (ADR-0024): ...`) và nhật ký `duyet-pr.log` để hậu kiểm. Cổng
`Bảo vệ bản quyền` đỏ ⇒ công cụ Approve, tự chạy lại cổng, `--gop` chỉ gộp khi lượt mới xanh (như ADR-0023 mục 2.1).

Nội dung giấy phép/ghi công vẫn phải ĐÚNG: agent chỉ đổi theo quy ước đã chốt (vd. NAMING 21.3 đổi tên thương hiệu), không đổi loại
giấy phép, không xoá ghi công upstream, không đổi `nguoi_duyet` sang tài khoản agent. Đổi loại giấy phép hay chủ sở hữu bản quyền là
"lựa chọn quan trọng" (ADR-0018) ⇒ vẫn hỏi chủ dự án trước khi mở PR.

### 2.3. Mở: Dependabot

PR của `dependabot[bot]` (`kiem-tai-khoan-may.sh --pr` thoát 3) được duyệt + gộp trực tiếp qua `duyet-pr.py --gop`, kể cả MAJOR:

- mọi commit của PR phải là commit THẬT của bot: tác giả `dependabot[bot]`, committer `web-flow`, chữ ký GitHub hợp lệ
  (`verification.verified`, `reason = valid` - login suy từ email nên giả được, chữ ký thì không); tác giả PR là bot, nhánh nguồn cùng
  repo, commit cuối đã kiểm trùng head SHA; sai ⇒ thoát 4, báo chủ dự án;
- luôn cần `--da-ra` (đã đọc ghi chú phát hành/changelog + diff lockfile, không gói mới có script cài lạ);
- MAJOR ⇒ làn C, thêm `--ra-doc-lap`. MAJOR khi tiêu đề HOẶC metadata `updated-dependencies` trong commit của bot báo MAJOR: một cặp
  `from..to` bất kỳ đổi phần chính hoặc `0.x` đổi minor, tiêu đề không đọc được (PR nhóm), `semver-major`, `semver-minor` với `0.x`, hoặc
  commit thiếu `update-type` (tiêu đề sửa được nên không tin một mình);
- mọi check xanh như mọi PR; đóng PR Dependabot (thay bằng PR nâng cấp của máy khi cần sửa mã) vẫn được phép như ADR-0022.

### 2.4. Mẫu quyền máy

Dòng `autoMode.allow` ADR-0023 thay bằng dòng mục 4 (agent sửa theo ủy quyền rõ của chủ dự án 05/12/2026, sau khi bộ phân loại
auto mode chặn lần đầu); dòng ADR-0023 vào `BO_AUTOMODE` của `ap-mau-quyen.py` để lần áp gỡ dòng cũ, giữ idempotent. **[OWNER]** chạy `ap-mau-quyen.py --ghi` và cài lại hook theo
`scripts/agent-hooks/README.md` (bản `duyet-pr.py` mới chỉ có hiệu lực khi đã cài vào `~/.claude/hooks/`).

### 2.5. Ruleset

ADR-0011 đã đặt 1 người duyệt bắt buộc + `dismiss_stale_reviews_on_push` + `require_last_push_approval` + 0 bypass. Không đổi. Repo
nào lệch (Scorecard Branch-Protection/Code-Review báo thật như tsuscan #33/#36) ⇒ phiên điều phối sửa ruleset về mẫu ADR-0011 2.1;
đổi tên check bắt buộc làm CÙNG lúc với workflow của repo (một PR + một lần sửa ruleset), không để khoảng hở không check.

### 2.6. Gộp chỉ khi `clean`

Tài khoản agent là admin org: repo còn bypass actor hoặc `enforce_admins=false` thì `PUT merge` qua được cả khi PR `blocked`/`behind` -
vượt ruleset ngầm, trái rào chắn 3. `duyet-pr.py --gop` chỉ gộp khi `mergeable_state` là `clean`/`has_hooks` (thử lại khi GitHub còn
tính), còn lại thoát 1.

## 3. Vì sao chấp nhận được, mất gì

- Rào nằm trong công cụ chủ dự án cài (`~/.claude/hooks/`, agent không ghi được), không ở lời dặn: CI xanh, PR của máy hoặc của bot
  đã kiểm commit, rà độc lập opus cho làn C, ghim head SHA, nhật ký kiểm toán; ruleset vẫn đòi lượt duyệt mới sau mỗi push.
- Mất: lớp "chủ dự án duyệt tay phần chủ quyền" (giấy phép, ghi công, kênh ủng hộ, `nguoi_duyet`) và lớp "người xem Dependabot MAJOR".
  Một phiên bị tiêm lệnh qua được rà opus có thể sửa giấy phép hoặc đưa một bản MAJOR độc vào. Bù: thoát 4 cho mọi commit ngoài máy,
  nhật ký `duyet-pr.log` + nhận xét Approve liệt kê phần chủ quyền để chủ dự án hậu kiểm, Scorecard + code scanning vẫn chạy.

## 4. Dòng `autoMode.allow` (chủ dự án thay dòng ADR-0023)

```text
Owner decision 05/12/2026 (tsumind-standards ADR-0024, BG-0004, supersedes the ADR-0023 exit-3 carve-out): `python3 ~/.claude/hooks/duyet-pr.py --gop` may approve and merge every machine-account PR and every Dependabot PR (including MAJOR bumps) once all checks are green, including PRs touching LICENSE/NOTICE/COPYING/TRADEMARKS/AUTHORS, copyright-marker lines, the copyright gate `Bảo vệ bản quyền` or its config, donation channels, workflows and gates; sensitive or owner-sovereignty content and Dependabot MAJOR need --da-ra plus --ra-doc-lap from an independent opus review, and a red copyright gate is rerun and must turn green before merging. Never --admin, never bypassing or weakening rulesets, never force-pushing main, never touching release-signing/updater keys or secret values.
```

## 5. Đảo lại

Trả `kiem_chu_du_an` về thoát 3 (một khối trong `duyet()`), bỏ nhánh Dependabot (`ma == 3` ⇒ thoát 4), đổi dòng `autoMode.allow` về
ADR-0023, đổi B.1b về văn bản ADR-0023.
