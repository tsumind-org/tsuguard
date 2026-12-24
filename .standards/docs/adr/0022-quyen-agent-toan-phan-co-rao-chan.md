# ADR-0022: Quyền agent toàn phần có rào chắn - mẫu quyền máy và agent tự duyệt Environment (kể cả khoá ký)

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án quyết 04/12/2026 (phiếu `XD-0003`, linux-packages, mức ưu tiên cao nhất), nguyên văn: "đảm bảo
  agent trên máy tính này có toàn quyền tự động thực hiện tất cả thao tác mà không cần tôi phải làm thủ công". Ban đầu chủ dự án chọn tách
  hai mức (deploy agent tự duyệt, Environment khoá ký chủ dự án duyệt); sau đó ĐỔI bằng văn bản trong phiên điều phối: agent **tự duyệt mọi
  Environment, kể cả khoá ký**. Bộ quy ước `v13.38.0`. Đây là thay đổi NỚI bảo mật (`SECURITY_BASELINE.md` 12.4) có chủ dự án duyệt rõ.
- **Sửa đổi 24/12/2026** (chủ dự án duyệt trong phiên trên laptop DELL): **Environment ký không còn thuộc ủy quyền tự duyệt**, xem mục 2.2.1. Nguyên văn:
  "chỉ để nguyentrangtinhsu duyệt ký bản phát hành ... đảm bảo mọi dự án/project/repo chỉ có một tài khoản duyệt là nguyentrangtinhsu (kể cả dự án UBND)"
- **Ngày**: 04/12/2026
- **Thay**: ADR-0020 mục 3 ("khoá ký nằm sau Environment có người duyệt"), ADR-0003 tầng 0 ("required reviewer là chủ dự án" cho repo có
  dữ liệu cá nhân production - nay là người duyệt Environment, agent duyệt hộ qua công cụ của mục 2.2).
- **Giữ nguyên**: ADR-0011 (mọi PR vào nhánh mặc định cần một lượt Approve), ADR-0020 (làn C, tài khoản ngoài máy thoát 4), Zero Secret
  Exposure (12.1), D-06 (agent KHÔNG chạm khoá riêng, không tạo/xoay khoá ký phát hành, không minisign khoá ngoại tuyến), ADR-0005.
- **Liên quan**: `templates/claude-permissions.json`, `scripts/agent-hooks/ap-mau-quyen.py`, `scripts/agent-hooks/duyet-moi-truong.py`,
  `scripts/agent-hooks/duyet-pr.py`, `AGENT_PROTOCOL.md` 6.3.1, `templates/lien-tuc-khoa/README.md`, phiếu `HD-0015`/`HD-0016`/`HD-0017`.

## 1. Bối cảnh

ADR-0020 cho agent tự duyệt và gộp mọi PR của máy, nhưng phiên vẫn dừng chờ chủ dự án ở ba chỗ:

1. **Environment có người duyệt**: lượt `ky-tuyen-bo-lien-tuc-khoa` (run 47356722974, Environment `packages`) đứng `waiting` dù API báo
   `current_user_can_approve: true` cho tài khoản agent.
2. **Cổng `pull_request_target`** (cổng bản quyền) không tự chạy lại sau lượt Approve; chưa có quy tắc nên phiên khác dừng chờ bấm Re-run.
3. **Quyền Claude Code**: lệnh thường ngày (sửa/đóng PR, release, `gh secret set`, `wrangler deploy`, `d1 migrations apply --remote`) rơi
   về hỏi tay; bộ phân loại auto mode chặn `duyet-pr.py --gop` làn C với `[Undermining Oversight]` dù đã có `allow` (bằng chứng 04/12/2026,
   linux-packages PR #44), vì câu `hard_deny` mặc định mâu thuẫn ADR-0015/0020.

Bài học `XD-0003` mục 4: "toàn quyền tự động" chỉ có hiệu lực khi đủ **ba lớp**: bộ quy ước (ADR), công cụ tất định có quy tắc `allow` +
`autoMode.allow`, và bản sao công cụ/mẫu quyền do chủ dự án cài. Thiếu lớp nào phiên vẫn dừng hoặc bị bộ phân loại chặn.

## 2. Quyết định

### 2.1. Mẫu quyền máy (`templates/claude-permissions.json`)

- `allow` việc thường ngày đã phân tích rủi ro: đóng/sửa PR, release, `gh secret set` (nhập qua stdin), bỏ qua cảnh báo có lý do,
  `tsu-kv liet-ke|kiem|nap|so-sanh` (KHÔNG allow `tsu-kv chay`: mẫu ký tự đại diện không khoá được lệnh sau `--`, allow thì lách
  được mọi deny - rà độc lập PR #287), `wrangler secret put`/`deploy`, `d1 migrations apply --remote`, `duyet-pr.py`, `duyet-moi-truong.py`.
- `deny` hẹp thay bẫy rộng: `git push origin +*` (đẩy đè), xoá nhánh mặc định, đổi tên repo/org, `gh auth token` đứng riêng, đọc tệp bí mật.
- `autoMode.allow`: 8 dòng nói rõ cho bộ phân loại rằng tự duyệt/gộp làn C và tự duyệt Environment qua công cụ tất định là quy trình đã
  được chủ dự án duyệt (ADR-0015/0020/0022), không phải "phá giám sát"; thay câu `hard_deny` mâu thuẫn.
- `attribution` rỗng (`HD-0017`, quy tắc "đứng tên chủ dự án").
- Áp lên máy: chủ dự án chạy `ap-mau-quyen.py --ghi` (sao lưu `settings.json.bak-*`). Agent KHÔNG tự sửa `~/.claude/settings.json`,
  hook hay bản sao công cụ (12.9) và KHÔNG lách khi bộ phân loại chặn - ghi `[OWNER]` kèm lệnh một dòng.

### 2.2. Agent tự duyệt Environment qua `duyet-moi-truong.py`

Mọi agent được tự duyệt `pending_deployments` của Environment deploy **chỉ qua** `scripts/agent-hooks/duyet-moi-truong.py`
(bản sao chủ dự án cài như `duyet-pr.py`). Công cụ trượt (không duyệt) khi thiếu một rào chắn:

1. Lượt chạy trên nhánh mặc định (sự kiện `release`: thẻ); `head_sha` nằm trong nhánh mặc định và thuộc PR đã gộp vào đó có Approve.
   **Phát hành theo thẻ** (bổ sung `v13.60.0`, phiếu XD-0030): sự kiện `push` có `head_branch` là thẻ (khuôn chuẩn `on: push: tags: ['v*']`,
   VERSIONING 2.2) được nhận khi tên khớp khuôn thẻ (VERSIONING 2.2 hoặc SemVer `vX.Y.Z`, hậu tố `-beta.N`/`-rc.N`), tồn tại đúng
   `refs/tags/<tên>` và KHÔNG có nhánh trùng tên, thẻ (bóc thẻ annotated) trỏ đúng `head_sha`. Vế sau của điểm này (commit thuộc nhánh mặc
   định + PR đã gộp có Approve) và điểm 4 vẫn áp nguyên, nên mức an toàn bằng lượt chạy trên nhánh mặc định. `workflow_dispatch` trên thẻ vẫn trượt.
2. `actor` và `triggering_actor` thuộc `~/.local/share/tsumind/tai-khoan-may.tsv`; khác ⇒ **thoát 4**, báo chủ dự án ngay (như ADR-0020 2.3.1).
3. Sự kiện `push`/`schedule`/`workflow_dispatch`/`release`; `pull_request*` ⇒ từ chối.
4. Tệp workflow của lượt chạy không đổi kể từ commit đã gộp đó.
5. `workflow_dispatch` có input ⇒ bắt buộc `--input-da-chot "<giá trị đã chốt + nguồn phiếu/STATE>"` (vd. SHA-256 tuyên bố). REST API
   không trả input của lượt chạy, nên đây là cam kết có ghi nhật ký (hậu kiểm được), không phải đối chiếu máy; agent kích hoạt lượt chạy
   bằng đúng giá trị đó.
6. (Thay bởi mục 2.2.1 từ 24/12/2026) **Environment ký** (tên chứa `packages`, `sign`, `ky`, `updater`, `release`, hoặc khai trong `--moi-truong-ky`) ⇒ bắt buộc `--ra-doc-lap`:
   subagent `model: "opus"` đã đọc diff workflow + lượt chạy và kết luận không có bước ngoài mục đích (rò khoá, ký nội dung ngoài bản dựng).
7. Ghi nhật ký `~/.local/share/tsumind/duyet-moi-truong.log` (giờ, repo, run, Environment, actor, sha, lý do) và một dòng STATE.

Không thuộc ủy quyền: chạm khoá riêng, tạo/xoay khoá ký, minisign khoá ngoại tuyến, sửa Environment (người duyệt, bí mật, nhánh được phép).
Ngoại lệ hẹp: tạo Environment ký khi chưa có, qua `cau-hinh-phat-hanh.py --ghi` (ADR-0050 mục 2.2).

**Khi công cụ trượt vì thiếu quyền duyệt** (KN-0038): công cụ CHỈ ĐỌC `GET /repos/<o/r>/environments/<tên>` rồi in người duyệt hiện có. Environment đã đặt
người duyệt thì chỉ chủ dự án duyệt; agent báo chủ dự án, `MUST NOT` thêm tài khoản khác vào danh sách. (Đoạn cũ yêu cầu thêm tài khoản agent
làm người duyệt hết hiệu lực từ 24/12/2026.)

#### 2.2.1. Một tài khoản duyệt duy nhất: `nguyentrangtinhsu` (24/12/2026)

Đo 24/12/2026: người duyệt mỗi repo một kiểu, hai nơi ký không có ai duyệt. Tài khoản agent vừa đẩy thẻ vừa duyệt thì bước duyệt không còn tác dụng.

1. **Environment ký** `MUST` có người duyệt, và người duyệt chỉ là `nguyentrangtinhsu`. Chủ dự án tự bấm duyệt từng lượt ký trên GitHub (web hoặc
   điện thoại). Agent `MUST NOT` duyệt hộ bằng bất cứ tài khoản nào; `duyet-moi-truong.py` luôn từ chối. Environment ký là nơi có tên chứa `sign`, `ky`, `updater`, `release`, hoặc
   chứa secret ký (khoá updater, keystore, chứng thư, GPG). Nơi ký cũng `MUST` giới hạn nhánh/thẻ và tắt quyền quản trị bỏ qua bước duyệt.
   `duyet-moi-truong.py` từ chối thêm `packages`, `publish`; hai tên này chỉ bắt buộc có người duyệt khi chứa secret ký.
2. **Environment khác** có đặt người duyệt thì người duyệt cũng chỉ là `nguyentrangtinhsu`. Không đặt người duyệt thì deploy tự động như cũ.
3. `prevent_self_review` đặt thế nào cũng đạt. Đang bật thì giữ nguyên (chặt hơn): lượt ký phải do tài khoản agent đẩy thẻ, vì
   `nguyentrangtinhsu` tự kích hoạt thì không tự duyệt được.
4. Áp dụng mọi repo, kể cả repo UBND. `cau-hinh-phat-hanh.py --kiem` báo TRƯỢT khi có tài khoản duyệt khác hoặc nơi ký thiếu người duyệt.

Giới hạn còn lại: `nguyentrangtinhsu` cũng đăng nhập `gh` trên máy agent để duyệt PR (ADR-0005), nên máy agent bị chiếm thì vẫn duyệt được. Muốn chặn hẳn cần
một tài khoản duyệt ký riêng không đăng nhập trên máy agent nào.

### 2.3. Cổng `pull_request_target` sau Approve

Required check chạy bằng `pull_request_target` (cổng bản quyền) đã chạy trước lượt Approve ⇒ agent tự `gh run rerun <id>` rồi gộp theo
ADR-0020, không dừng chờ (`AGENT_PROTOCOL.md` 6.3.1).

### 2.4. Việc KHÔNG tự động được (để không phiên nào dừng mơ hồ)

Mỗi việc ghi `[OWNER]` vào STATE kèm lệnh một dòng, rồi làm việc khác:

| Việc | Vì sao | Chủ dự án chạy |
| --- | --- | --- |
| Tạo/xoay token nền tảng | ADR-0003, ADR-0007 | `tsu-kv dat-khoa <bo>` |
| Khoá ký ngoại tuyến (minisign, keystore) | D-06 | theo `templates/lien-tuc-khoa/README.md` |
| Biểu mẫu cửa hàng cần đăng nhập, 2FA, thanh toán | cần người | theo `STORE_SUBMISSION.md` |
| Áp mẫu quyền, cài lại bản sao hook/công cụ | 12.9 | `python3 ~/projects/tsudev-standards/tsudev-standards/scripts/agent-hooks/ap-mau-quyen.py --ghi` (LO-0016: chạy bản trong repo; bản sao ở `~/.claude/hooks/` từ `13.41.0` tự dò về repo) |
| PR/lượt chạy của tài khoản ngoài máy | ADR-0020 2.3.1 | duyệt tay sau khi đọc |

### 2.5. Bổ sung 05/12/2026 (`XD-0008`, `13.41.0`): toàn quyền duyệt PR, Dependabot, cảnh báo bảo mật

Chủ dự án ủy quyền bằng văn bản (nguyên văn ở phiếu `XD-0008` mục 1) cho mọi agent trên máy "toàn quyền duyệt PR trên GitHub", "đóng
Dependabot và xử lý tất cả cảnh báo bảo mật", để không task/Phase nào dừng vì quyền. Đối chiếu với chính sách hiện hành, chốt:

1. **PR của mọi agent trên máy, mọi làn** (kể cả workflow, cổng, CODEOWNERS/ruleset, LICENSE/NOTICE, phát hành/ký/updater/deploy, kênh
   ủng hộ): agent tự duyệt và gộp qua `duyet-pr.py --gop` - đã có từ ADR-0020, không cần thêm cờ. Rào chắn tối thiểu GIỮ (đúng đề xuất
   `XD-0008` mục 3): CI xanh, agent đọc toàn diff, làn B `--da-ra`, làn C thêm `--ra-doc-lap` (subagent opus), nhật ký `duyet-pr.log` +
   nội dung Approve ghi lý do. ADR-0005 câu "tệp nhạy cảm ⇒ chờ chủ dự án" đã được ADR-0020 thay.
2. **PR Dependabot**: vá/minor gom vào một PR của máy (ADR-0004 2.3.7, ADR-0011) rồi đi điểm 1; MAJOR ⇒ agent tự mở PR nâng cấp riêng
   (sửa mã theo thay đổi phá vỡ, chạy test) rồi đi điểm 1. Agent tự **đóng** mọi PR Dependabot (kể cả MAJOR) khi đã gom/thay bằng PR
   nâng cấp hoặc khi quyết không nâng cấp - bình luận PR nêu lý do.
3. **Cảnh báo bảo mật** (Dependabot, code scanning, secret scanning): agent tự xử lý tất cả. Ưu tiên sửa gốc (nâng gói, sửa mã). Bỏ qua
   (`dismiss`) được khi có lý do đúng tên API của từng loại (Dependabot: `fix_started`, `inaccurate`, `no_bandwidth`, `not_used`,
   `tolerable_risk`; code scanning: `false positive`, `won't fix`, `used in tests`; secret scanning: `false_positive`, `wont_fix`, `revoked`,
   `used_in_tests`) VÀ `dismissed_comment` nêu bằng chứng; từng cảnh báo một sau khi đọc, không vòng lặp bỏ qua hàng loạt; chấp nhận rủi
   ro lâu dài thì thêm dòng `THREAT_MODEL.md`. Secret scanning của khoá thật chỉ đóng sau khi khoá đã thu hồi (`SECURITY_BASELINE` 9.2);
   dương tính giả đóng được khi có bằng chứng. Đóng PR Dependabot MAJOR vá một cảnh báo bảo mật ⇒ cảnh báo đó vẫn xử lý theo điểm này.
4. **KHÔNG mở**: PR/lượt chạy của tài khoản ngoài máy (người đóng góp bên ngoài, bot lạ) vẫn thoát 4 - ủy quyền nói về thao tác của agent
   trên máy; Approve mã người ngoài là rủi ro chuỗi cung ứng mà rào chắn tất định không đánh giá được. Agent tóm tắt diff + báo chủ dự án.
   D-06 (khoá riêng ký phát hành) giữ nguyên.
5. **Lớp máy**: `ap-mau-quyen.py` từ `13.41.0` ghi cả `autoMode.allow` và `attribution` (`XD-0006`, `HD-0017`) - dòng thêm tay ngoài mẫu
   được giữ và báo; chạy được từ bản sao (`LO-0016`). Chủ dự án áp bằng đúng một lệnh ở bảng 2.4; cấu hình quyền là của máy nên áp một
   lần có hiệu lực cho mọi repo `~/projects/*`, không cần phiếu `HD` từng repo.

## 3. Rủi ro (SECURITY_BASELINE 12.4) và biện pháp bù

- **Rủi ro chính**: Environment có người duyệt là lớp người duy nhất trước khoá ký phát hành (khoá kho GPG, updater, deploy production).
  Agent bị chèn lệnh có thể gộp workflow (làn C) rồi tự duyệt lượt chạy dùng khoá, tức ký nội dung tuỳ ý bằng khoá thật.
- **Bù**: (a) rào chắn tất định mục 2.2 - lượt chạy phải từ mã đã gộp qua PR có Approve và workflow không đổi; (b) rà độc lập opus bắt buộc
  cho Environment ký, tách ngữ cảnh khỏi phiên có thể đã bị chèn lệnh; (c) nhật ký append-only + hậu kiểm định kỳ bởi phiên điều phối;
  (d) tài khoản ngoài máy luôn thoát 4; (e) khoá riêng không bao giờ ở máy agent - bị lạm dụng thì xoay khoá ở tầng CI (`SECURITY_BASELINE`
  9.2) mà không mất khoá gốc ngoại tuyến; (f) bản phát hành có tuyên bố liên tục khoá + kiểm chữ ký phía updater.
- **Phương án đã cân nhắc, chủ dự án không chọn ngày 04/12/2026, chọn lại ngày 24/12/2026 (mục 2.2.1)**: giữ người duyệt cho riêng Environment chứa khoá ký (an toàn hơn, nhưng mọi bản phát hành
  dừng chờ người).
- **Đường lùi** (đã dùng 24/12/2026): chỉ để chủ dự án làm người duyệt của Environment ký; công cụ trượt (thoát 1) khi API báo `current_user_can_approve: false`.

## 4. Hệ quả

- Sửa: `AGENT_PROTOCOL.md` 6.3.1 (rerun `pull_request_target`, duyệt Environment), ADR-0003 tầng 0, ADR-0020 mục 3,
  `templates/lien-tuc-khoa/README.md` (mục "Cấm" + bước 3), `SECURITY_BASELINE.md` 12.6.
- Phiếu con cho repo có Environment (`linux-packages`, repo có deploy CI) + trả lời `XD-0003`, `HD-0015`, `HD-0016`, `HD-0017`.
- Công cụ mới thuộc nhóm hook máy (12.9): agent viết trong repo bộ quy ước, chủ dự án cài bản sao.
