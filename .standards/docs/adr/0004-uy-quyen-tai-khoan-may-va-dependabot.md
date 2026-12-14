# ADR-0004: Danh sách tài khoản máy làm nguồn sự thật; agent tự gộp PR Dependabot bản vá/minor có rào chắn

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án chốt 02/12/2026 trong phiên điều phối (trả lời trực tiếp hai câu hỏi: "Cho, có rào
  chắn" cho Dependabot vá/minor; "Đăng xuất khỏi máy" cho tài khoản người duyệt) và ủy quyền làm tiếp tới khi xong; bộ quy ước `v11.2.0`
- **Ngày**: 02/12/2026
- **Người quyết định**: chủ dự án; phiếu `20261202-AM2` (phiên `lotus-share-aa`) đề xuất, phiên điều phối soạn rào chắn
- **Mở rộng**: ADR-0002 (giữ nguyên mọi điều kiện và điều cấm; ADR này chỉ thêm mục 2.1-2.3)
- **Thay thế một phần bởi**: ADR-0005 (02/12/2026, chiều): vai trò `nguoi-duyet` ĐƯỢC đăng nhập (không active) và agent Approve code
  owner có rào chắn - thay định nghĩa `nguoi-duyet` ở mục 2.1, câu "không Approve bằng tài khoản thứ hai" ở mục 2.4 (chỉ với `nguoi-duyet`)
- **Thay thế một phần bởi**: ADR-0011 (03/12/2026): ruleset nhánh mặc định đòi 1 người duyệt ⇒ mục 2.3 không còn "gộp thẳng PR bot";
  PR Dependabot đủ điều kiện 1-5 được gom vào MỘT PR của máy (`git cherry-pick -x`), PR đó đi luồng duyệt ADR-0005 rồi gộp (2.3.7)
- **Liên quan**: `AGENT_PROTOCOL.md` 6.3, `SECURITY_BASELINE.md` 12.4-12.5, `scripts/kiem-tai-khoan-may.sh`, `templates/tai-khoan-may.tsv`

## 1. Bối cảnh

ADR-0002 cho agent tự gộp PR của tài khoản máy, còn mọi PR tài khoản khác (kể cả Dependabot) chờ chủ dự án. Thực tế 02/12/2026:
hàng chục PR Dependabot bản vá chờ người (43 PR toàn hệ ngày 01/12), mỗi repo `strict` mất 15-20 phút/PR cập nhật nhánh + CI.
Chủ dự án yêu cầu agent tự làm việc cơ bản bằng tài khoản của máy, giữ an toàn tuyệt đối; yêu cầu từ tài khoản không ở trên máy
thì tổng hợp báo.

Đo 02/12/2026: `gh auth status` có 4 nhãn, trong đó **`nguyentrangtinhsu` - tài khoản người duyệt cổng "Bảo vệ bản quyền" - đang
đăng nhập** (STATE 01/12 ghi đã gỡ). Agent dùng được tài khoản đó thì cổng duyệt mất ý nghĩa (một máy bị chiếm = duyệt được mọi
thứ). Chủ dự án chọn đăng xuất; đã chạy `gh auth logout --user nguyentrangtinhsu` (chỉ gỡ khỏi máy).

## 2. Quyết định

### 2.1. Danh sách tài khoản máy (nguồn sự thật)

- Tệp `~/.local/share/tsumind/tai-khoan-may.tsv` (CHỈ siêu dữ liệu: login, nhãn `gh`, vai trò, phạm vi; không token - nên đặt cạnh
  sổ hạn, không trong `~/.config/tsumind/` là thư mục bí mật). Mẫu: `templates/tai-khoan-may.tsv`.
- Vai trò: `agent` (tạo PR, tự gộp theo ADR-0002/0004), `cam` (không bao giờ dùng - tài khoản giữ tên `tsudev-tsudev`),
  `ngoai-pham-vi` (hệ khác trên máy, vd. UBND; không dùng cho repo TsuMIND), `nguoi-duyet` (người duyệt cổng; `MUST NOT` đăng
  nhập trên máy).
- `scripts/kiem-tai-khoan-may.sh` thoát 1 khi có tài khoản lạ hoặc người duyệt đang đăng nhập; `--vai-tro <login>` phân loại tác
  giả PR (`ngoai` = không trong danh sách ⇒ không tự xử lý). Phiên điều phối chạy đầu phiên; phiên repo chạy trước khi tự gộp.
- Chỉ chủ dự án thêm/đổi vai trò trong danh sách. Agent `MUST NOT` tự thêm tài khoản hay nâng vai trò.

### 2.2. Được tự làm (thêm vào ADR-0002 mục 2)

Với PR tác giả vai trò `agent` (kể cả PR do phiên KHÁC trên máy mở): cập nhật nhánh (`gh pr update-branch`) khi ruleset `strict`,
gộp lần lượt; chờ bằng tiến trình nền tự báo (`gh pr checks --watch` chạy nền), không vòng `sleep`. Deploy chỉ qua CI tầng 0 hoặc
script có `--kiem` (ADR-0003). Điều kiện ADR-0002 mục 2 giữ nguyên (mọi check xanh, `CLEAN`, đã đọc toàn diff, không bí mật).

### 2.3. Dependabot bản vá/minor (ngoại lệ có rào chắn)

Agent tự gộp PR tác giả `dependabot[bot]` ở repo TsuMIND khi **đủ mọi** điều kiện (thiếu một ⇒ thống kê báo chủ dự án như cũ):

1. Mọi gói trong PR (kể cả PR nhóm) là bản **vá hoặc minor** theo semver. Phiên bản `0.x`: đổi minor (`0.14 → 0.15`) tính là MAJOR.
2. Mọi check xanh, `mergeStateStatus = CLEAN`; agent đọc toàn diff.
3. Diff CHỈ ở tệp khai phụ thuộc/lockfile (`package.json` mục phụ thuộc, `*-lock.*`, `Cargo.toml/lock`, `pubspec.yaml/lock`,
   `*.csproj` `PackageReference`, `go.mod/sum`) hoặc dòng `uses:` trong `.github/workflows/`. Đổi `scripts`, cấu hình build, mã
   ⇒ không tự gộp.
4. Action GitHub: SHA mới `MUST` bằng `gh api repos/<owner>/<action>/commits/<tag> --jq .sha` của đúng tag ghi chú cạnh `uses:`,
   action thuộc chủ sở hữu đã dùng trước đó (không thêm action/nhà phát hành mới).
5. Không chạm workflow phát hành/ký/deploy production (tệp có `environment: production`, secret ký, khoá/URL updater) và không có
   gói mới thêm script cài đặt (lockfile thêm `hasInstallScript: true`, `build.rs` mới của crate mới).
6. Agent KHÔNG checkout/chạy mã PR trên máy (CI chạy). Gộp bằng tài khoản `agent`, bình luận
   `Tự gộp theo ADR-0004 (Dependabot vá/minor) - mọi check xanh, đã đối chiếu`, ghi một dòng `logs/STATE.md`.

7. (ADR-0011) Repo đòi người duyệt: thay "gộp PR bot" bằng gom các PR bot đủ điều kiện 1-5 vào MỘT nhánh của máy (`git cherry-pick -x`
   từng commit bot - chỉ áp commit, KHÔNG cài/chạy gói trên máy), mở PR tài khoản `agent` liệt kê PR bot, chạy một vòng CI, duyệt theo
   ADR-0005 (PR chạm `.github/workflows/` ⇒ chủ dự án duyệt), gộp, rồi đóng PR bot kèm liên kết. Lỗ hổng bắc cầu gói cha chưa nâng ⇒
   `overrides`/`resolutions`/`[patch]` lên bản vá trong cùng PR, ghi lý do, gỡ khi gói cha đã nâng (`SECURITY_BASELINE.md` 4.5).

MAJOR ⇒ agent mở PR riêng (tài khoản `agent`) nâng cấp + sửa mã, rồi đóng PR bot dẫn link. Repo `SHOULD` đặt
`cooldown: default-days: 3` trong `dependabot.yml` (khi sửa tệp đó) để bản phát hành độc bị gỡ trước khi tới máy.

### 2.4. Giữ nguyên (không nới)

Mọi điều cấm ADR-0002 mục 3; PR tài khoản `ngoai` (người ngoài, Renovate, bot khác, tài khoản lạ) vẫn chỉ thống kê + gợi ý; không
Approve bằng tài khoản thứ hai; ruleset đòi review ⇒ không hạ, vào hàng đợi `AGENT_PROTOCOL.md` 6.2; PR làm yếu bảo mật, khoá ký
vẫn chờ chủ dự án.

## 3. Hệ quả

- Tốt: PR Dependabot vá/minor không còn chờ người; tài khoản trên máy kiểm được bằng máy; người duyệt tách khỏi máy agent.
- Rủi ro còn lại: gói phụ thuộc bị chiếm ở bản vá (chuỗi cung ứng) ⇒ giảm bằng điều kiện 2.3 (chỉ lockfile, SHA action đối chiếu
  tag, cấm script cài mới, cooldown, CI + CodeQL + gitleaks xanh), không chạy mã PR trên máy, nhật ký STATE + bình luận PR.
- OAuth "GitHub CLI" của `nguyentrangtinhsu` có thể còn hiệu lực trên GitHub dù đã đăng xuất ở máy ⇒ chủ dự án thu hồi ở
  Settings → Applications.
- Theo dõi: `kiem-tai-khoan-may.sh` báo tài khoản lạ ⇒ dừng tự gộp, báo chủ dự án (có thể là dấu hiệu máy bị chiếm).
- **Bổ sung 10/12/2026** ([ADR-0032](0032-tac-gia-commit-la-chu-du-an.md), XD-0048): tác giả commit của máy là noreply của
  `nguyentrangtinhsu` (đóng góp về chủ dự án); `tsumind-tsudev` vẫn là tài khoản `agent`, KHÔNG xoá; trước khi xoá bất kỳ tài khoản nào
  trong danh sách phải đủ danh mục ADR-0032 mục 2.3.
