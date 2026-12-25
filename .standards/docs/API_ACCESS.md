# API_ACCESS.md - Cấp quyền API để agent tự động thao tác nền tảng (v1.2.0)

> Phiếu KN-0044 (tsutmylink, chủ dự án giao 09/12/2026). Bổ sung, không thay thế:
> [ADR-0003](adr/0003-pham-vi-token-theo-tai-khoan-nhom-quyen.md) (token theo tài khoản × nhóm quyền, `SECURITY_BASELINE.md` mục 12.6) và
> [ADR-0007](adr/0007-kho-bi-mat-cli-may-agent.md) (kho `tsu-kv`, mục 12.7). Tài liệu này trả lời: **chủ dự án tạo gì, một lần, ở đâu**, để
> agent tự làm phần còn lại mà không cần thao tác tay lặp lại.

## 0. Nguyên tắc

1. "Tự động hoàn toàn" luôn có **một điểm khởi đầu thủ công cho mỗi nền tảng**. Từ v1.1.0 ([ADR-0031](adr/0031-token-goc-agent-tu-quan-ly-token-va-tai-nguyen.md),
   chủ dự án 10/12/2026), điểm đó là **token gốc**: chủ dự án tạo một lần, cất trong kho. Có token gốc thì agent tự tạo, xoay, thu hồi
   token con và tài nguyên của nền tảng đó (mục 8). Nền tảng chưa có token gốc thì agent soạn sẵn mọi giá trị chính xác (tên, URL,
   callback, phạm vi quyền, hạn) để chủ dự án chỉ dán/bấm.
2. Quyền **tự tạo token khác** (Cloudflare `Account API Tokens: Edit`, Google `roles/iam.serviceAccountKeyAdmin`) CHỈ được nằm trong token
   gốc: bó `<nen-tang>-<tai-khoan>-tao-token`, chỉ trong kho, hạn <= 30 ngày, lọc IP (ADR-0031 mục 2.1). Nền tảng có quyền quản lý token
   riêng (Cloudflare) thì token gốc chỉ có đúng quyền đó. Nền tảng không có quyền riêng thì token gốc theo phạm vi nhỏ nhất ở mục 8 (ADR-0031
   mục 2.1 điểm 2). `MUST NOT` cấp quyền tự tạo token cho token tầng 1-3 hay token con, và `MUST NOT` dùng `Owner`/`Editor`: token như vậy
   vô hiệu hoá mọi giới hạn còn lại.
3. `MUST NOT` dùng token quyền rộng (Global API Key, PAT classic `repo`+`admin:org`, Owner) hay đăng nhập trình duyệt bằng tài khoản chủ dự án
   để agent làm thay: lộ một khoá = mất cả hệ (12.4).
4. Production deploy ưu tiên CI tầng 0 (Environment secret từng repo, OIDC khi nền tảng có). Token máy agent là tầng 1-3.
5. Tạo hoặc hướng dẫn tạo token dùng trên máy: `MUST` nhắc điền IP hợp lệ khi nền tảng hỗ trợ; IP thật chỉ nằm trong kho, `MUST NOT` ghi vào repo hay hội thoại
   ([ADR-0053](adr/0053-loc-ip-cho-token-dung-tren-may.md)).

## 1. Quy trình chung (chủ dự án)

1. Tạo token/ứng dụng trên trang nền tảng theo bảng giá trị agent soạn (mục 3-6).
2. Dán giá trị **TRỰC TIẾP** vào Bitwarden Secrets Manager (không qua chat/terminal): tên `<BO>__<BIEN>`, ghi chú `quyền tóm tắt; han=YYYY-MM-DD`,
   project theo tầng - `tsumind-doc` (chỉ đọc) · `tsumind-ghi` (tầng 1/2) · `tsumind-dieu-phoi` (DNS, WAF, Access, ruleset, IAM). Chi tiết:
   `scripts/kv/README.md` mục 1.2.
3. Ghi sổ hạn: `python3 ~/.claude/hooks/so-han.py them ...` (phiên điều phối nhắc từ 3 ngày trước hạn, `AGENT_PROTOCOL.md` mục 7.5). Hạn: ghi production <= 30 ngày, còn lại <= 90 ngày.
   Nền tảng không đặt được hạn (Telegram, khoá JSON Google không có Organization) ⇒ vẫn ghi sổ 90 ngày để xoay.
4. Báo agent **tên bó**. Agent dùng `tsu-kv [--tai-khoan <tk>] chay <bo> -- <lệnh>`, chạy bước chỉ đọc (`--kiem`, kế hoạch) trước mọi lệnh ghi.

## 2. Bảng: việc gì tự động được

| Việc | Tự động? | Ghi chú |
| --- | --- | --- |
| Tạo/xoay token con khi nền tảng đã có token gốc | CÓ | ADR-0031, mục 8; token gốc do chủ dự án tạo/gia hạn |
| Tạo/gia hạn chính token gốc | KHÔNG (theo thiết kế) | Chủ dự án làm trên web; agent báo khi hết hạn/thiếu quyền (ADR-0031 mục 2.4) |
| GitHub: repo, ruleset, Environment, secret, Pages, nhãn, PR | CÓ | `gh` tài khoản máy `tsumind-dev` (ADR-0004/0005); thiếu quyền org ⇒ PAT chi tiết (mục 3.1) |
| GitHub **OAuth App**: tạo/sửa | KHÔNG | GitHub không có API; agent soạn bảng giá trị, chủ dự án dán trên web (~2 phút) |
| GitHub **App**: tạo | Gần như có | Luồng manifest: chủ dự án bấm MỘT lần "Create", agent đổi `code` lấy thông tin xác thực (mục 3.2) |
| Google: màn hình đồng ý OAuth, OAuth client ID, xác minh thương hiệu | KHÔNG | Chỉ trên Console; xác minh do Google duyệt tay |
| Google: bật API, Cloud Run, Storage, Secret Manager, IAM dự án | CÓ | Tài khoản dịch vụ quyền tối thiểu (mục 4) |
| Cloudflare: DNS, Workers, Pages, R2, D1, Turnstile, Access, ruleset | CÓ | Account API token theo nhóm quyền (mục 5) |
| Telegram: tạo bot, đổi `@username`, ảnh đại diện | KHÔNG | Chỉ qua @BotFather |
| Telegram: tên hiển thị, mô tả, lệnh, webhook, gửi tin | CÓ | Bot API (mục 6) |

## 3. GitHub

### 3.1. Tự động hoá repo/org

- Mặc định: `GH_TOKEN=$(gh auth token --user tsumind-dev) <lệnh>` - không cần token mới.
- Thiếu quyền ⇒ **fine-grained PAT do org sở hữu**: Settings › Developer settings › Fine-grained tokens › Resource owner `tsumind-org`;
  chỉ chọn repo cần; quyền theo việc (ruleset: Administration Read and write; secret: Secrets Read and write; Environment: Environments Read
  and write); hạn <= 90 ngày (<= 30 nếu chạm production). Bó: `github-tsumind-<nhom>`, biến `GH_TOKEN`.
- `MUST NOT` PAT classic; `MUST NOT` cấp `Administration` cấp org (tạo/xoá repo) nếu việc không cần.

### 3.2. Đăng nhập bằng GitHub (chỉ cổng hệ thống)

ADR-0008: sản phẩm dữ liệu-ở-thiết-bị KHÔNG có tài khoản/đăng nhập. Mục này chỉ cho cổng hệ thống (`id.tsumind.com`, `console.` -
`CONTROL_PLANE.md`, `AUTH_AND_ACCOUNT.md`).

- Ưu tiên **GitHub App** thay OAuth App: quyền chi tiết, token cài đặt hết hạn sau 1 giờ, cài theo repo.
  1. Agent soạn manifest JSON (`name`, `url`, `callback_urls`, `redirect_url`, `hook_attributes`, `default_permissions` tối thiểu,
     `public: false`) và tạo trang HTML cục bộ gửi biểu mẫu POST tới `https://github.com/organizations/tsumind-org/settings/apps/new`.
  2. Chủ dự án mở trang, kiểm tên + quyền, bấm **Create GitHub App**.
  3. GitHub chuyển về `redirect_url` kèm `code` (hiệu lực 1 giờ); agent gọi `POST /app-manifests/{code}/conversions` và ghi App ID, client
     secret, private key **thẳng vào tệp 600** (không in), rồi tạo tệp nhập kho (`tsu-kv tao-tep-nhap`) để chủ dự án nhập vào kho. Private
     key PEM mã hoá theo 12.2 (`noleak-inspect.py --ma-hoa-pem`).
- Thư viện bắt buộc OAuth App ⇒ chủ dự án tạo trên web theo bảng agent soạn: Homepage URL, Authorization callback URL chỉ `https://`, đúng
  đường dẫn, không ký tự đại diện; sinh **client secret** rồi dán vào kho. Phía máy chủ dùng PKCE + `state`.

## 4. Google Cloud

- Một project GCP cho mỗi sản phẩm cần (vd. `tsumind-id`); bật thanh toán chỉ khi chứng minh gói miễn phí không đủ (AGENTS.md mục 5).
- **Tài khoản dịch vụ** `agent-<nhom>@<project>.iam.gserviceaccount.com`, vai trò tối thiểu theo việc (vd. `roles/run.developer`,
  `roles/serviceusage.serviceUsageAdmin`); `MUST NOT` `Owner`/`Editor`/`roles/iam.serviceAccountKeyAdmin`.
- **CI**: Workload Identity Federation với GitHub OIDC, điều kiện giới hạn `assertion.repository` + `assertion.environment`; không khoá JSON.
- **Máy agent**: khoá JSON tài khoản dịch vụ là bí mật dài hạn; tài khoản Gmail cá nhân không có Organization nên không đặt được chính sách tự
  hết hạn khoá ⇒ sổ hạn 90 ngày, xoá khoá cũ khi xoay. Cất cả tệp JSON dưới một biến `GOOGLE_SA_KEY_JSON_B64` (base64 khi nhập kho).
  Bó: `google-<project>-<nhom>`.
- Màn hình đồng ý OAuth + OAuth client ID: chủ dự án tạo trên Console theo bảng agent soạn (tên app, miền được ủy quyền, URI chuyển hướng
  chính xác, phạm vi tối thiểu `openid email`); client secret dán vào kho. API quản trị OAuth brand/client của IAP đã bị Google thông báo
  ngừng - không xây tự động hoá dựa vào nó.

## 5. Cloudflare

- Tạo **Account API token** (Manage Account › Account API Tokens; My Profile › API Tokens chỉ cho token người dùng - không dùng khi account
  token làm được). Mỗi nhóm quyền một token, lọc IP máy khi được, hạn theo mục 1 điểm 3.
- Nhóm hiện có trên máy (tầng 1/3): `cloudflare-tsumind-{pages,workers,turnstile,chi-doc}`, `cloudflare-tsumind-dns`.
- Nhóm điều phối (chỉ phiên điều phối dùng, project kho `tsumind-dieu-phoi`, KHÔNG gộp vào token Pages/Workers): Zone › DNS: Edit,
  Zone › Workers Routes: Edit, Account › Workers Scripts: Edit (Custom Domain), Zone › Config Rules/Transform Rules/WAF: Edit cho
  `apply-zone.sh` của tsumind-infra - chỉ đúng zone `tsumind.com`/`tsudev.com`.
- `MUST NOT` cấp `User › API Tokens: Edit` (token người dùng) cho token nào của agent. Token gốc Cloudflare là **Account** API token chỉ
  `Account API Tokens: Edit` (mục 8).
- Cloudflare chưa có OIDC cho GitHub Actions ⇒ CI dùng Environment secret từng repo.

## 6. Telegram

- Bot mới: @BotFather › `/newbot` › tên hiển thị `TsuMIND <vai trò>` › username kết thúc `bot` › dán token vào kho (`TELEGRAM_BOT_TOKEN`,
  bó `telegram-tsumind-<vai-tro>`). Trong BotFather: `/setjoingroups` Disable (bot chỉ nhắn riêng), `/setprivacy` Enable.
- Token Telegram không có hạn ⇒ sổ hạn 90 ngày, xoay bằng `/revoke`.
- Agent tự làm qua Bot API: `setMyName`, `setMyDescription`, `setMyShortDescription`, `setMyCommands`, `setWebhook` (bắt buộc
  `secret_token`; máy chủ `MUST` so khớp header `X-Telegram-Bot-Api-Secret-Token` bằng so sánh thời gian hằng).
- Bot đã có: `telegram-tsumind-canh` (cảnh báo).

## 7. Tồn đọng đã biết (09/12/2026)

- `render.env`: Render API key phủ CẢ tài khoản, Render không có token phạm vi hẹp ⇒ coi như nhóm điều phối; chủ dự án chuyển vào kho
  project `tsumind-dieu-phoi`.
- Nhiều token còn ở tệp `.env` máy, chưa vào kho ⇒ chuyển theo `scripts/kv/README.md` (`tsu-kv tao-tep-nhap`).
- Bó `cloudflare-tsumind-dns` đang ở project `tsumind-ghi` với ghi chú `han=2026-02-01` (sai) ⇒ chủ dự án sửa ghi chú + sổ hạn và chuyển sang
  `tsumind-dieu-phoi` theo mục 5.

## 8. Token gốc theo nền tảng (ADR-0031, 10/12/2026)

Máy TSUMIND-DEV, laptop DELL và laptop LM nối kho với quyền như nhau, mỗi máy access token riêng ([ADR-0052](adr/0052-ba-may-agent-cung-quyen.md)).

Chủ dự án tạo một token gốc cho mỗi nền tảng và dán vào kho, project `tsumind-ghi`, bó `<nen-tang>-<tai-khoan>-tao-token`, ghi chú
`quyền tóm tắt; han=YYYY-MM-DD`. Hạn <= 30 ngày, lọc IP máy khi nền tảng hỗ trợ. Agent ghi sổ hạn `so-han.py them kho:<bo> ...` rồi tự làm
mọi việc còn lại. Mẫu tạo token con không lộ giá trị: `scripts/kv/README.md` mục 4.

| Nền tảng | Token gốc (phạm vi nhỏ nhất) | Bó | Trạng thái |
| --- | --- | --- | --- |
| Cloudflare | Account API token, đúng một quyền `Account API Tokens: Edit` | `cloudflare-tsumind-tao-token` | Có, hạn 16/01/2027 (đọc từ Cloudflare 24/12/2026) |
| GitHub | Fine-grained PAT, Resource owner `tsumind-org`, mọi repo; Secrets, Environments, Variables: Read and write (Administration CHỈ thêm khi cần ruleset/cài đặt repo) | `github-tsumind-tao-token` | Chưa - 👤 khi cần |
| Vercel | Team token phạm vi đúng team TsuMIND (Vercel không có quyền hẹp hơn) | `vercel-tsumind-tao-token` | Chưa - 👤 khi cần |
| Render | API key (phủ cả tài khoản - Render không có phạm vi hẹp, không đặt được hạn) | `render-tsumind-tao-token` | Chưa - 👤 khi cần |

- GitHub fine-grained PAT không tạo được token khác qua API. Nó là token gốc theo nghĩa **quản lý tài nguyên** (secret, Environment,
  ruleset) cho mọi repo, thay cho từng PAT theo việc ở mục 3.1. Thao tác thường ngày vẫn dùng `gh` của tài khoản máy. `Administration`
  đủ để xoá, đổi tên, chuyển repo: agent `MUST NOT` dùng token gốc cho các thao tác đó (rào chắn tên repo bất khả xâm phạm); hook chặn ở
  `quyen-guard.py` là việc kế tiếp (STATE).
- Vercel/Render không có phạm vi hẹp hơn cả team/tài khoản, nên agent dùng thẳng token gốc để làm việc. Dù vậy nó vẫn là token gốc: chỉ ở
  kho, chỉ nạp qua `tsu-kv chay`, `MUST NOT` chép ra `~/.config/tsumind/*.env` (tầng 1). Agent không tạo token con rộng hơn việc cần; mọi lệnh
  ghi chạy `--kiem` chỉ đọc trước (12.6 điểm 2).
- Render không đặt được hạn: sổ hạn ghi hạn 30 ngày nhân tạo, tới hạn chủ dự án xoay (tạo mới, đặt trong kho, thu hồi cũ) - bước 👤 lặp lại
  (ADR-0031 mục 2.1 điểm 3).
- Token gốc hết hạn hoặc thiếu quyền: agent báo chủ dự án nền tảng, tên trên dashboard, bó, quyền/hạn cần thêm, việc bị chặn; tạo phiếu `XD` ở
  bộ quy ước (ADR-0031 mục 2.4).
