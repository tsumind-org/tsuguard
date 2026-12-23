# ADR-0032: Tác giả commit là chủ dự án; giữ tài khoản máy; quy trình trước khi xoá một tài khoản GitHub

- **Trạng thái**: Chấp nhận (10/12/2026)
- **Người quyết định**: chủ dự án (chọn phương án A của phiếu XD-0048, 10/12/2026); phiên bộ quy ước soạn
- **Nguồn**: phiếu XD-0048 (phiên UBND `xanuicam/ubnd`)
- **Sửa**:
  - `AGENT_PROTOCOL.md` mục 6.3.1 điểm 2a: email tác giả commit của máy đổi từ noreply `tsumind-tsudev` sang noreply `nguyentrangtinhsu`.
  - Hook `phase-context.py` (`danh_tinh_git`): chấp nhận noreply của login vai trò `agent` HOẶC `nguoi-duyet`.
  - ADR-0004, ADR-0005: thêm dẫn chiếu, không đổi vai trò.
  - Bổ sung 11/12/2026 (bộ quy ước v13.82.0, phiếu XD-0049 của tsutramon): mục 2.4 khoá ký commit; `duyet-pr.py` rào 4b (commit chưa
    Verified ở nhánh bắt buộc ký ⇒ trượt trước Approve, in lý do); hook `phase-context.py` dòng `[ADR-0032 2.4]`; sửa tiêu chí kiểm sau gộp.
- **Sửa bởi**: [ADR-0043](0043-danh-tinh-chu-so-huu-va-dong-ban-quyen.md) (23/12/2026) - `user.name` là `TsuMIND`, viết liền.
- **Không thay**:
  - Vai trò tài khoản (ADR-0004/0005): `tsumind-tsudev` = `agent` (đẩy nhánh, mở PR, gộp); `nguyentrangtinhsu` = `nguoi-duyet` (Approve,
    không bao giờ active); `tsudev-tsudev` = `cam` (giữ tên).
  - Kiểm "PR của máy" (`kiem-tai-khoan-may.sh --pr`): đã chấp nhận commit có tác giả `agent` hoặc `nguoi-duyet` từ trước.
  - Luật BẤT KHẢ XÂM PHẠM của tên repo/tài khoản cũ (`TSUMIND_MIGRATION.md` 0.6, D-19).

## 1. Bối cảnh

Chủ dự án muốn đóng góp và huy hiệu GitHub dồn về MỘT tài khoản cá nhân `nguyentrangtinhsu`, và định xoá `dieuhanhcongviecxanuicam`,
`tsumind-tsudev`, `b4djl1h` (có thể cả `tsudev-tsudev`). Phiên UBND đo trạng thái thật (XD-0048 mục 2); phiên bộ quy ước đo thêm:

- Đóng góp tính theo email **tác giả hoặc đồng tác giả** (`Co-authored-by`) của commit trên nhánh mặc định. Gộp squash: GitHub ghi tác giả
  commit squash là tác giả PR (`tsumind-tsudev`; PR Dependabot thì `dependabot[bot]`) và tự thêm dòng `Co-authored-by` cho tác giả các
  commit trong PR khác tác giả PR (đo trên `main`, 10/12/2026) ⇒ đóng góp đến `nguyentrangtinhsu` qua dòng đồng tác giả đó; gộp merge
  commit/rebase giữ nguyên commit gốc nên tác giả đến thẳng.
- Máy đang ghi tác giả `291851597+tsumind-tsudev@users.noreply.github.com` ở 32 repo (XD-0035) ⇒ mọi đóng góp đang dồn cho tài khoản máy.
- `b4djl1h` là tên cũ của tài khoản giữ tên `tsudev-tsudev` (id `245447864`, D-19), không phải tài khoản riêng.
- Xoá `dieuhanhcongviecxanuicam` ngay làm chết `ttpvhcc.xanuicam.vn` (GitHub Pages, 92 mã QR đã in) và để CNAME trỏ `<tên>.github.io` bỏ
  ngỏ ⇒ lỗ chiếm tên miền con. Xoá `tsudev-tsudev` gãy chuyển hướng tên repo cũ (updater bản app đã cài). Xoá `tsumind-tsudev` dừng mọi
  lệnh ghi của máy và mất fork `winget-pkgs`.

Phương án B (chỉ còn `nguyentrangtinhsu`, máy dùng token của nó) bị loại vì hạ bảo mật: token toàn quyền của người chủ nằm trên máy agent,
và GitHub không cho tự duyệt PR mình mở ⇒ mất người duyệt độc lập, phải gỡ yêu cầu duyệt ở ruleset mọi repo (ADR-0011).

## 2. Quyết định

### 2.1. Tác giả commit của máy là chủ dự án

- MỌI repo trên máy dùng `git config user.name "TsuMIND"` và
  `git config user.email 75172546+nguyentrangtinhsu@users.noreply.github.com` (noreply của `nguyentrangtinhsu`; đối chiếu ID bằng
  `gh api users/nguyentrangtinhsu --jq .id`). Cấu hình toàn cục `~/.gitconfig` đặt cùng giá trị cho repo mới.
- Tài khoản đẩy, mở PR, gộp vẫn là `tsumind-tsudev` (vai trò `agent`). Người Approve vẫn là `nguyentrangtinhsu` qua `duyet-pr.py`:
  GitHub chỉ chặn tác giả PR và người đẩy cuối tự duyệt, không chặn tác giả commit, nên ruleset ADR-0011 giữ nguyên.
- Commit cũ mang tác giả `tsumind-tsudev` giữ nguyên, KHÔNG viết lại lịch sử `main`. Nhánh PR đang mở trộn hai tác giả vẫn là PR của máy
  (cả hai vai trò được `--pr` chấp nhận) - không cần reset-author.
- Agent không tự viết dòng `Co-Authored-By` nào (quy tắc máy "Sản phẩm đứng tên chủ dự án" cấm đồng tác giả AI). Dòng
  `Co-authored-by: ... nguyentrangtinhsu ...` do GitHub sinh khi gộp squash là của chủ dự án, không vi phạm quy tắc đó.
- Phụ thuộc: gộp squash phải để GitHub tự sinh thông điệp (repo `squash_merge_commit_message` = `PR_BODY` hoặc `COMMIT_MESSAGES`;
  `duyet-pr.py` gọi `PUT .../merge` không truyền `commit_message`). Công cụ gộp nào tự đặt `commit_message` `MUST` giữ các dòng
  `Co-authored-by` GitHub sinh, nếu không đóng góp mất.

### 2.2. Giữ tài khoản

| Tài khoản | Quyết định |
| --- | --- |
| `tsumind-tsudev` | GIỮ làm tài khoản máy (bot). Đổi tên hiển thị được, KHÔNG đổi login (gãy `gh` nhãn, `tai-khoan-may.tsv`, fork winget). **HD-0249 (23/12/2026)**: chỉ chủ dự án đổi, sau khi máy đã cài `duyet-pr.py` và `duyet-moi-truong.py` từ `v13.126.1`. |
| `nguyentrangtinhsu` | Tài khoản cá nhân nhận đóng góp + người duyệt. Muốn huy hiệu PR thì chủ dự án tự mở PR bằng tài khoản này (không qua máy). |
| `tsudev-tsudev` (tên cũ `b4djl1h`) | KHÔNG BAO GIỜ xoá, đổi tên (D-19). Chỉ xét lại ở `TSUMIND_MIGRATION.md` 0.6 bước 5. |
| `dieuhanhcongviecxanuicam` | GIỮ (chủ dự án đổi quyết định 18/12/2026, XD-0079): chủ sở hữu dự phòng của org `xanuicam`, không dùng trên máy agent. |

### 2.3. Danh mục bắt buộc trước khi xoá MỘT tài khoản GitHub

Áp mọi tài khoản trong `tai-khoan-may.tsv`. Mỗi dòng phải đủ `[x]` trong phiếu của repo sở hữu, mới được xoá:

1. Repo sở hữu (kể cả private, fork làm nguồn PR như `winget-pkgs`) đã chuyển (transfer) sang org, không xoá.
2. GitHub Pages + CNAME: tên miền con trỏ `<tên>.github.io` đã đổi sang `<org>.github.io` và **xác minh tên miền ở org** (chống chiếm
   tên miền con) TRƯỚC khi xoá.
3. Thành viên/quản trị org: org còn ít nhất một quản trị khác; không org nào mất chủ.
4. Tham chiếu tên trong `CODEOWNERS`, `dependabot.yml`, `FUNDING.yml`, ruleset bypass, tài liệu: đã đổi sang team/org.
5. Đăng nhập OAuth "Sign in with GitHub" ở nền tảng (Cloudflare, Render, Vercel, Supabase, Upstash, Sentry, Resend...) và tích hợp
   deploy GitHub App: đã chuyển sang tài khoản/org khác (👤 chủ dự án nếu cần đăng nhập).
6. Tên login nằm trong luật BẤT KHẢ XÂM PHẠM ⇒ KHÔNG xoá (chuyển hướng tên chết ngay khi tên được tạo lại).
7. Đo >= 14 ngày sau bước 1-5 không còn gì gọi tới (log Pages, lỗi deploy, webhook), rồi mới xoá. Xoá xong: dòng trong `tai-khoan-may.tsv`
   gỡ, `gh auth logout --user <nhãn>`.

### 2.4. Khoá ký commit (bổ sung 11/12/2026, XD-0049)

GitHub chỉ đánh dấu chữ ký commit **Verified** khi khoá ký được đăng ký làm *Signing key* trên **chính tài khoản có email đã xác minh trùng
email COMMITTER** (không phải tài khoản đẩy). Trên máy author và committer cùng lấy `user.email` (mục 2.1); rebase/amend/cherry-pick hay
`GIT_COMMITTER_EMAIL` khác làm lệch thì GitHub báo `bad_email`/`unknown_key`. Sau mục 2.1, khoá ký SSH cũ đăng ký trên `tsumind-tsudev` cho kết quả `unknown_key` ⇒ ruleset có luật
`required_signatures` chặn gộp (tsutramon PR #143 `BLOCKED` dù check xanh và đã Approve).

- Repo có ruleset `required_signatures` hoặc tự bật `commit.gpgsign` `MUST` ký bằng **khoá SSH riêng chỉ để ký**
  (`~/.ssh/tsumind_ky_commit_ed25519`, ed25519, tệp khoá riêng `600` trên ổ Linux). `MUST NOT` dùng lại khoá xác thực (đẩy/SSH): khoá
  *Signing key* không đẩy hay xác thực được, lộ thì thiệt hại thấp nhất.
- Khoá công khai `.pub` đăng ký loại **Signing Key** trên `nguyentrangtinhsu` (tài khoản của email committer = tác giả, mục 2.1). Đây là việc 👤 chủ dự
  án qua web (Settings › SSH and GPG keys › New SSH key › Key type: *Signing Key*): token người duyệt không có `admin:ssh_signing_key` và
  KHÔNG được nới (ADR-0005). Khoá cũ trên `tsumind-tsudev` giữ nguyên để commit cũ vẫn Verified.
- Cấu hình repo: `gpg.format ssh`, `user.signingkey` = đường dẫn THẬT của tệp `.pub` (không qua symlink tên người dùng cũ như
  `/home/devtsuitstmy`), `commit.gpgsign true`, `gpg.ssh.allowedSignersFile ~/.ssh/allowed_signers` (dòng `<email noreply> <khoá công
  khai>`) để kiểm tại máy bằng `git log --show-signature`.
- Xoay khoá ký commit (lộ, mất): agent tạo khoá mới + cấu hình lại; 👤 chủ dự án đăng ký khoá mới và xoá khoá cũ trên GitHub. Khoá này
  KHÔNG thuộc nhóm khoá ký phát hành (updater, keystore, code signing).
- Rào chắn: `duyet-pr.py` (rào 4b, chẩn đoán sớm - rào thực thi vẫn là ruleset + gộp chỉ khi `clean`) đọc luật ruleset của nhánh đích;
  có `required_signatures` mà commit của PR chưa Verified ⇒ trượt TRƯỚC Approve, in sha + lý do GitHub (`unknown_key`, `unsigned`,
  `bad_email`...); gộp gặp `blocked` in lý do chữ ký, "không do chữ ký" hoặc "không xác định" (đọc luật lỗi). Bảo vệ nhánh kiểu cũ
  (`branches/<b>/protection`) không được đọc - repo hệ dùng ruleset (ADR-0011). Hook SessionStart
  `phase-context.py` in dòng `[ADR-0032 2.4]` khi repo bật ký SSH mà khoá `.pub` chưa có trong danh sách Signing key công khai của login
  trong `user.email` (API công khai, không token, luồng giới hạn 2,5 giây; đệm 24 giờ khi đã đăng ký, 30 phút khi chưa; lỗi mạng im lặng).
- Mọi thay đổi `user.email` của máy về sau `MUST` kèm danh mục "repo nào ký commit" và kiểm khoá ký trước khi áp.

**Kiểm sau gộp (sửa tiêu chí ghi ở STATE 13.76.0)**: gộp squash ⇒ commit trên nhánh mặc định có tác giả là người gộp (agent `tsumind-tsudev`,
cũng là tác giả PR),
committer `web-flow` (GitHub ký, Verified) và dòng `Co-authored-by: Tsu MIND <75172546+nguyentrangtinhsu@users.noreply.github.com>` do
GitHub sinh (từ ADR-0043 tên trong dòng này là `TsuMIND`). Đó là kết quả ĐÚNG của mục 2.1, đóng góp tính cho `nguyentrangtinhsu` qua dòng đồng tác giả; KHÔNG kỳ vọng `author.login` =
`nguyentrangtinhsu` ở gộp squash. Gộp merge/rebase thì `author.login` = `nguyentrangtinhsu`. Đo 11/12/2026 trên `main` (#387-#390): đạt.

## 3. Hệ quả

- Tốt: đóng góp dồn về `nguyentrangtinhsu` ngay từ commit kế, không gãy URL nào, không đổi tư thế bảo mật (người duyệt vẫn tách khỏi tài
  khoản đẩy).
- Ghi nhận: commit "của chủ dự án" do máy tạo - đúng quy tắc sản phẩm đứng tên chủ dự án; tệp điều phối nội bộ vẫn gọi đúng tên agent.
- Rủi ro còn lại: một phiên quên cấu hình ⇒ commit ghi tác giả `tsumind-tsudev` (vẫn hợp lệ, chỉ mất đóng góp) - hook `[6.3.1]` không cảnh
  báo trường hợp này; khác email noreply của hai vai trò trên thì hook vẫn cảnh báo như trước.
- Đảo lại: đổi `user.email` về noreply `tsumind-tsudev`; không cần sửa script.
