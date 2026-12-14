# ADR-0003: Token nền tảng phân tầng theo (tài khoản × nhóm quyền), production deploy qua CI

- **Trạng thái**: ĐÃ CHẤP NHẬN - 02/12/2026, chủ dự án tự merge PR #134 (`SECURITY_BASELINE.md` 12.5: tác giả và người duyệt tách
  nhau); bộ quy ước `v10.11.0`. Quy tắc 30/11/2026 ("mỗi dự án một token") hết hiệu lực từ ngày này.
- **Ngày**: 01/12/2026
- **Người quyết định**: chủ dự án (chốt HƯỚNG 01/12/2026 trong phiên game-kit: "đi theo đề xuất; dùng phương án chuyên nghiệp,
  hiện đại, tối ưu và đảm bảo tuyệt đối an toàn bảo mật, bảo vệ dữ liệu mọi dự án"); phiên game-kit soạn nháp, phiên
  `tsudev-standards` viết ADR
- **Phạm vi**: MỌI dự án trên máy (`~/projects/*`, kể cả `tsugamelabs/*`); dự án khách/tài khoản khác giữ tầng 2 (mục 3.3)
- **Thay thế**: quy tắc "🔑 Token triển khai theo DỰ ÁN" (CLAUDE.md toàn máy, 30/11/2026); `SECURITY_BASELINE.md` 12.2 hàng "Phạm vi"
- **Liên quan**: `SECURITY_BASELINE.md` 12.1-12.6, `FREE_TIER_STACK.md`, phiếu `logs/handover/20261201-TK1_*.md`, sự cố
  qulythuchi 30/11/2026

## 1. Bối cảnh

- **Sự cố 30/11/2026 (qulythuchi)**: deploy nhầm/dừng giữa chừng do **phiên OAuth chung** (`wrangler login`) đứng ở tài khoản khác,
  KHÔNG do dùng chung token. Ba biện pháp chặn đúng lỗi đó: không dựa login chung, ghim `account_id`/`project_ref` trong repo,
  script deploy `--kiem` chỉ đọc trước khi ghi. ADR này giữ nguyên cả ba.
- **Quy tắc 30/11/2026**: mỗi dự án một tệp `~/.config/tsumind/<repo>-<nền tảng>.env`. Hệ có ~40 repo, 6+ nền tảng ⇒ tiềm năng
  hàng trăm token hạn 30-90 ngày. Gánh xoay lớn ⇒ xu hướng đặt hạn dài/bỏ xoay ⇒ yếu đi thật.
- **Cô lập giả**: trên nền tảng chỉ cấp quyền theo cả tài khoản (Cloudflare Pages/Workers/D1, Vercel, Render...) token riêng dự án
  có đúng quyền như token chung - tách theo dự án không cô lập được gì (mục 2).
- **Bề mặt tấn công chính**: máy phát triển chạy nhiều phiên agent song song, phiên nào cũng đọc được `~/.config/tsumind/`.
- Ràng buộc 0 đồng (`FREE_TIER_STACK.md`): GitHub Actions, Environment secret, OIDC đều miễn phí cho repo public/gói hiện có.
- Dữ liệu production có dữ liệu cá nhân (qulythuchi, ubnd, wedding...) - mức cao nhất `SECURITY_BASELINE.md` mục 2.

## 2. Phạm vi cô lập thực tế theo nền tảng

Ô "(đo lại)" là sự thật phải đo trên tài liệu chính thức/API trước khi dựa vào; **chưa đo ⇒ coi như KHÔNG cô lập được theo dự án**
(tầng 1) nhưng vẫn tách nhóm quyền.

| Nền tảng | Nhỏ nhất có thể giới hạn | Tách theo dự án có ích? |
| --- | --- | --- |
| Cloudflare Pages / Workers / D1 | Cả account (nhóm quyền "Account") | **Không** |
| Cloudflare DNS / WAF / cache | Từng zone | Có, nếu dự án sở hữu riêng zone |
| Cloudflare R2 (S3 token) | Từng bucket | **Có** |
| Cloudflare chung | Lọc IP nguồn + TTL; Account API token (sở hữu bởi account, không gắn người) | Áp mọi token |
| GitHub | Fine-grained PAT theo repo; GitHub App token 1 giờ; Actions OIDC | **Có** |
| Resend | Khoá "sending access" giới hạn một domain | **Có** theo domain |
| Vercel, Render | Team/account (đo lại) | Không (tới khi đo) |
| Supabase | Access token theo tài khoản; khoá `service_role` riêng từng dự án (đo lại) | Khoá dự án: có |
| Neon | Khoá org/cá nhân; khoá theo project (đo lại) | Có nếu nền tảng hỗ trợ |

## 3. Các phương án đã cân nhắc

| Phương án | Ưu | Nhược | Chi phí |
| --- | --- | --- | --- |
| A. Mỗi dự án một token (hiện hành) | Cô lập ở nền tảng có hỗ trợ | Cô lập giả ở nền tảng không hỗ trợ; số token bùng nổ ⇒ xoay không nổi | 0 |
| B. Một token cho cả hệ | Đơn giản | Lộ một token = mất mọi thứ; trái tối thiểu quyền - **loại** | 0 |
| **C. Phân tầng (chọn)** | Cô lập thật ở chỗ làm được; ít token; production không cần token dài hạn trên máy agent | Phải dựng deploy CI cho từng repo (làm dần) | 0 |

## 4. Quyết định

Chọn phương án **C - bốn tầng**. Vì sao: cô lập đặt đúng chỗ nền tảng cô lập được, số token đủ ít để xoay đúng hạn, và token ghi
production rời máy agent - nơi bề mặt tấn công lớn nhất.

### 4.1. Tầng 0 - Production deploy qua CI (đích chuẩn)

- Deploy production chạy trong GitHub Actions khi merge `main`, `environment: production` (protection rules, chỉ nhánh `main`).
- Secret ở **Environment secret `production` của TỪNG repo**. Repo có dữ liệu cá nhân production thêm **required reviewer** cho
  Environment (từ ADR-0022: agent duyệt hộ qua công cụ rào chắn `duyet-moi-truong.py`; chủ dự án muốn tự duyệt thì bật
  `prevent_self_review` + chỉ mình là người duyệt). `MUST NOT` dùng org secret dùng chung cho token ghi.
- Token CI **tách khỏi** token máy agent: cùng nhóm quyền, khác token (lộ một bên không kéo theo bên kia).
- Action ghim SHA (`SECURITY_BASELINE.md` mục 5); OIDC/thông tin xác thực ngắn hạn ở nền tảng nào hỗ trợ.
- Thứ tự triển khai: repo có dữ liệu cá nhân production trước (qulythuchi, repo đồng bộ/Pro), rồi web tĩnh/Pages.
- Token production KHÔNG nằm trên máy agent về lâu dài; deploy từ máy chỉ còn cho bản xem trước/khẩn cấp.

### 4.2. Tầng 1 - Token máy agent theo (tài khoản × nhóm quyền)

- Một tệp cho mỗi cặp: `~/.config/tsumind/<nen-tang>-<tai-khoan>-<nhom-quyen>.env` (vd. `cloudflare-tsumind-pages.env`,
  `cloudflare-tsumind-dns.env`). Không tạo `<repo>-<nền tảng>.env` trừ khi đạt tiêu chí tầng 2.
- **Token sở hữu bởi account** (Cloudflare Account API token) bắt buộc nơi nền tảng hỗ trợ; token người dùng chỉ khi không có.
- **Hạn**: nhóm ghi production <= 30 ngày; không ghi/ghi không phải production <= 90 ngày; token tạm thu hồi ngay khi xong; không
  token vô hạn.
- Lọc IP nguồn khi nền tảng cho phép và IP ổn định.
- Nhóm quyền ghi/xoá hạ tầng nhạy (DNS, WAF, Access, ruleset) chỉ phiên điều phối dùng.

### 4.3. Tầng 2 - Token theo dự án CHỈ khi cô lập được thật

Một trong ba điều kiện:

1. Nền tảng giới hạn được theo tài nguyên: R2 bucket, zone, repo GitHub, domain Resend, khoá dự án Supabase/Neon.
2. Dự án ở tài khoản khác/của khách (`ubnd*`, `wedding-sumy`, `b4djl1h-*`, `quansu-xanuicam`, `mieubathuong`, và repo phiên điều
   phối xác định là khách) - **không gộp vào token TsuMIND**; vẫn bắt buộc ghim tài khoản + `--kiem` + hạn ngắn.
3. Dự án chứa dữ liệu cá nhân production (trong lúc chưa lên tầng 0).

Tệp tầng 2 giữ tên `~/.config/tsumind/<repo>-<nền tảng>.env` và ghi lý do (điều kiện nào) trong phiếu/`AGENTS.md` của repo.

**Zone/tài khoản khách do agent dự án vận hành** (bổ sung 05/12/2026, phiếu XD-0012, chủ dự án chọn): với dự án theo điều kiện 2 mà chủ
dự án đã ủy quyền agent dự án tự vận hành hạ tầng nền tảng của khách, agent của repo khách ĐƯỢC dùng nhóm ghi DNS/Redirect/WAF/ruleset
của **đúng tài khoản/zone khách đó** - ngoại lệ của dòng "chỉ phiên điều phối" ở mục 4.2, vì bên vận hành zone khách là agent dự án.
Điều kiện: token chỉ phạm vi zone/account khách, ghi <= 30 ngày, chỉ đọc <= 90 ngày; nạp qua kho riêng của khách (ADR-0007 mục 3
điểm 9), không qua token hay kho TsuMIND; script mặc định xem trước, `--ap-dung` mới ghi. Hiện áp cho: `xanuicam/ubnd` (zone
`xanuicam.vn`). Một repo khách cần nhiều nhóm quyền thì tên bó mở rộng thành `<repo>-<nền tảng>-<nhóm>` (vd. `ubnd-cloudflare-ten-mien`). Nhóm ghi hạ tầng nhạy của tài khoản TsuMIND vẫn chỉ phiên điều phối dùng.

### 4.4. Tầng 3 - Chỉ đọc/kiểm tra

Token chỉ đọc riêng cho `--kiem`, giám sát, kiểm kê; được dùng rộng hơn; hạn <= 90 ngày.

### 4.5. Giữ nguyên bắt buộc

- Không `wrangler login`/`vercel login`/`supabase login` dùng chung; không tự đổi tài khoản đăng nhập chung.
- Ghim `account_id`/`project_ref` trong repo; script deploy chạy `--kiem` chỉ đọc trước khi ghi, báo lỗi nếu tài khoản của token
  khác giá trị ghim.
- GitHub: `GH_TOKEN=$(gh auth token --user <tk>) <lệnh>` theo từng lệnh.
- Zero Secret Exposure `SECURITY_BASELINE.md` 12.1-12.3 không đổi. Agent không tự tạo/xoay token nền tảng - chủ dự án tạo theo ADR. **Sửa bởi ADR-0019 (04/12/2026)**: agent tự xoay nhóm A/B; câu này chỉ còn áp cho bước cần đăng nhập web (nhóm C). **Sửa bởi ADR-0031 (10/12/2026)**: nền tảng có token gốc trong kho thì agent tự tạo/sửa/xoay/thu hồi token con và tài nguyên; chủ dự án chỉ tạo/gia hạn token gốc.

### 4.6. Ngoài phạm vi

Khoá ký phát hành (updater, keystore APK, code signing, GPG kho gói, `tsufiles-khoa-*`): **không** gộp, **không** xoay, không xếp tầng
theo ADR này - vẫn theo `SECURITY_BASELINE.md` 12.3 ý 4.

## 5. Hệ quả

**Tích cực:**

- Số token giảm từ (dự án × nền tảng) về (tài khoản × nhóm quyền) + số ít token tầng 2 ⇒ xoay đúng hạn khả thi.
- Token ghi production rời máy agent (tầng 0) ⇒ giảm bề mặt tấn công lớn nhất.
- Cô lập thật thay cho cô lập giả.

**Tiêu cực và chi phí phải trả:**

- Token tầng 1 phạm vi account: lộ một token ảnh hưởng mọi dự án trên account đó ⇒ bù bằng hạn ngắn, lọc IP, tách nhóm quyền,
  token sở hữu bởi account, tầng 0 dần thay thế.
- Công dựng workflow deploy CI cho từng repo.

**Công cụ:** script deploy đọc theo thứ tự `<repo>-<nền tảng>.env` (tầng 2, nếu có lý do) → `<nen-tang>-<tai-khoan>-<nhom-quyen>.env`;
báo lỗi nếu `account_id` của token khác giá trị ghim; không in giá trị token.

**Việc phát sinh cần làm (lộ trình):**

- [ ] Kiểm kê token (chỉ `noleak-inspect`): `logs/TK1_TOKEN_INVENTORY.md`.
- [ ] 👤 Chủ dự án tạo token tầng 1 còn thiếu theo nhóm quyền kiểm kê cần (Pages đã có từ 01/12/2026).
- [ ] Phiếu TK1 cho từng repo dùng token nền tảng: xếp tầng từng token, chuyển script deploy, đích tầng 0.
- [ ] Token dự án cũ trùng phạm vi: để hết hạn tự nhiên hoặc thu hồi **chỉ sau khi** mọi chỗ dùng đã chuyển + kiểm chứng
      (không gián đoạn dịch vụ).
- [ ] Đo các ô "(đo lại)" ở mục 2.
- [ ] Thay khối "🔑 Token" trong CLAUDE.md toàn máy bằng tóm tắt ADR này (phiên điều phối, sau khi chấp nhận).

## 6. Đường lùi

Dấu hiệu sai: token tầng 1 bị dùng nhầm sang dự án ngoài ý định (log kiểm toán Cloudflare/GitHub), hoặc sự cố lộ ảnh hưởng nhiều dự
án. Quay lại phương án A cho đúng nền tảng/nhóm quyền đó trong 1 ngày: chủ dự án tạo token dự án, script đổi thứ tự đọc (tầng 2 đứng
trước sẵn nên chỉ cần thêm tệp).
