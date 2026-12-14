# ADR-0029: Đổi tên tài nguyên nền tảng `tsudev-*` → `tsumind-*` (cụ thể hoá P5-T03)

- **Trạng thái**: ĐÃ CHẤP NHẬN - phiên điều phối, phiếu `XD-0032` từ phiên `tsudev` (repo `tsumind-org/tsumind`), bộ quy ước `v13.65.0`.
  Chủ dự án yêu cầu đổi tên mọi tài nguyên còn mang `tsudev` và uỷ quyền tự động hoá các bước (08/12/2026, ghi trong phiếu).
- **Ngày**: 08/12/2026
- **Liên quan**: `TSUMIND_MIGRATION.md` D-07, mục 0.5, 0.6, P5-T01..T06, RK-05; ADR-0003 (token theo tài khoản × nhóm quyền), ADR-0007
  (`tsu-kv`), ADR-0018 (tự chọn phương án), ADR-0024 (4 rào chắn); `NAMING_CONVENTION.md` mục 21.

## 1. Bối cảnh

D-07 cấm đổi tên tài nguyên nội bộ có trạng thái khi chưa có migration an toàn; P5-T03 cho phép đổi tên Worker "nếu có ADR". Chưa có ADR nào,
nên các phiên sản phẩm dừng ở tên hiển thị. Kiểm kê 08/12/2026 (mục 5) cho thấy tên `tsudev` còn ở hai tầng khác hẳn nhau:

- **Tên hiển thị**: nhãn, mô tả, tên project trên dashboard. Đổi không làm gãy gì.
- **Định danh**: tên Worker, dự án Pages, bucket, CSDL, username bot, tên dịch vụ trong blueprint. Đổi = tạo tài nguyên mới; secret, route,
  cron, binding, dữ liệu không tự đi theo. Riêng `<tên>.pages.dev` là **tên toàn cầu**: xoá dự án là nhả tên cho người khác chiếm, và mọi
  CNAME/link cũ trỏ vào đó thành lỗ chiếm tên miền con (subdomain takeover).

## 2. Quyết định

### 2.1. Tên hiển thị: đổi ngay, không cần ADR riêng

Mô tả/homepage/topics repo, tên project Neon/Google Cloud/OAuth App, tên hiển thị bot, mô tả gói: đổi `TsuDEV`/`tsudev.com` →
`TsuMIND`/`tsumind.com` theo `NAMING_CONVENTION.md` mục 21 khi chạm tới. Không đổi định danh đi kèm (id project, username bot, client id).

### 2.2. Định danh: đổi theo sổ tay từng nền tảng

| Nền tảng | Quyết định | Cách làm (MUST theo đúng thứ tự) |
| --- | --- | --- |
| Worker **không** Durable Object | ĐƯỢC đổi | (1) Thêm `name` mới `tsumind-<x>` vào wrangler, deploy bản mới **không** route/custom domain/cron. (2) Đặt lại từng secret từ nguồn: `tsu-kv chay <bo> -- wrangler secret put` hoặc tệp `.env` trên máy qua stdin - **không đọc secret ra**. Secret không có nguồn trên máy: chỉ **token gọi API bên ngoài** mới được xoay ngay lúc chuyển (tạo giá trị mới ở nhà cung cấp); **khoá mã hoá dữ liệu** (D1/KV/R2), **khoá ký phiên/JWT/cookie** và **khoá ký updater/gói** `MUST NOT` xoay - thiếu nguồn thì DỪNG, giữ Worker cũ, ghi 👤 cho chủ dự án nạp vào `tsu-kv`. (3) Kiểm bản mới bằng `wrangler dev --remote`; Worker sau Cloudflare Access hoặc chạm dữ liệu cá nhân (`console`, `id`) `MUST NOT` bật `*.workers.dev` dù chỉ để kiểm. Kiểm xong đặt `workers_dev = false` + `preview_urls = false` cho cả Worker mới lẫn Worker cũ giữ làm đường lùi. (4) Chuyển custom domain/route sang Worker mới (gắn bằng PUT ghi đè sang Worker mới; route thì gỡ ở cũ rồi gắn ở mới trong cùng lượt). Queue consumer (mỗi queue một consumer), Email Routing, tail consumer trỏ tên Worker: chuyển cùng bước này. (5) Chuyển cron: **gỡ cron ở Worker cũ trước rồi mới gắn ở mới** - không để hai Worker cùng chạy một lịch (gửi trùng thông báo, ghi trùng D1). (6) Sửa service binding tự trỏ (`service: "<tên cũ>"`) và binding của Worker khác trỏ vào. (7) Worker cũ giữ, không route, làm đường lùi tới TM11, rồi mới xoá. |
| Worker **có** Durable Object | GIỮ tên | Chỉ đổi theo ADR riêng dùng migration chính thức (`transferred_classes`/`renamed_classes`) có test trên bản sao. |
| Pages | ĐƯỢC tạo dự án mới; **KHÔNG BAO GIỜ xoá dự án cũ** | Pages không đổi tên được. (1) Tạo dự án `tsumind-<x>`, deploy cùng bản. (2) Chuyển custom domain sang dự án mới; sửa CNAME trong `tsumind-infra/dns/*.zone` trỏ `tsumind-<x>.pages.dev`. (3) Sửa workflow `--project-name`. (4) Dự án cũ **giữ vĩnh viễn**: ngắt Git integration/tắt tự deploy (không thì lần push kế deploy đè), deploy một bản chỉ có `_redirects` `/* https://<tên miền chuẩn>/:splat 301`, rồi xoá các deployment cũ (bản cũ vẫn mở được qua `<hash>.`/`<nhánh>.tsudev-<x>.pages.dev`) - xoá deployment, không xoá dự án. `tsudev-<x>.pages.dev` là tên bất khả xâm phạm như tên repo GitHub cũ. |
| Render | ĐƯỢC đổi tên dịch vụ | Tắt auto-sync của Blueprint → đổi tên trên dashboard → commit `name:` mới trong `render.yaml` → kiểm → bật lại auto-sync (lệch nhau khi auto-sync bật ⇒ blueprint sinh dịch vụ thứ hai). URL `*.onrender.com` giữ nguyên - không tạo lại dịch vụ, không xoá. Kiểm lại mọi `BACKEND_URL`. |
| Mọi nền tảng | Rà host cũ TRƯỚC khi chuyển và TRƯỚC TM11 | `git grep -nE '\.(pages|workers)\.dev|\.onrender\.com'` trong repo (lọc bằng mắt - bắt cả dạng `<worker>.<subdomain>.workers.dev`) + rà tên biến môi trường/`vars` (allowlist CORS/origin, CSP `connect-src`, `redirect_uri`, URL gọi giữa Worker, nguồn APT, bản kê updater). Host cũ còn được tham chiếu ⇒ sửa trước rồi mới chuyển. |
| Subdomain `workers.dev` của tài khoản | GIỮ | `MUST NOT` đổi (đổi = mọi `<worker>.<subdomain>.workers.dev` đổi theo, tên cũ nhả ra). |
| R2, D1, KV | GIỮ tên (D-07) | Tên bucket/CSDL chỉ có nghĩa trong tài khoản, không ai thấy. Tên `binding` trong mã đổi tự do. Đổi tên thật chỉ khi có lý do ngoài thẩm mỹ, theo đường sao chép + ADR + sao lưu. |
| Neon, Google Cloud project | Chỉ tên hiển thị | Id/project ref ghim trong repo không đổi. |
| Telegram bot | Chỉ `setMyName`/`setMyDescription` | Username mới = bot mới, cấu hình lại khoá ⇒ không làm. |
| GitHub OAuth App, Google OAuth client | Chỉ tên hiển thị, thao tác web | Không có API quản trị; secret mới (nếu xoay) nhận qua `tsu-nhan-bi-mat`. Không xin token rộng hơn cho việc này. |
| Repo GitHub, org | Ngoài ADR này | Theo `TSUMIND_MIGRATION.md` mục 0.6 (phiên điều phối làm một lần). |
| Định danh app (`com.tsudev.*`, thư mục dữ liệu) | Ngoài ADR này | Theo mục 0.5, 0.5.1. |

### 2.3. Thứ tự và nhịp

1. Mỗi repo sở hữu tài nguyên làm phần mình theo phiếu con (mục 5), một Phase `TM-REN` trong `docs/PLAN.md` của repo đó.
2. Trong một repo: tài nguyên ít rủi ro trước (cron, studio, trò chơi ít người chơi), tài nguyên có người dùng/đăng nhập sau cùng.
3. **Một tài nguyên mỗi lượt**: chuyển xong, kiểm (HTTP 200 trên mọi custom domain, cron chạy đúng một lần, log không lỗi) rồi mới sang cái kế.
4. Tài nguyên giữ phiên đăng nhập/OAuth (Worker `tsudev` website chính, `tsudev-id`): chuyển ngoài giờ cao điểm; callback URL OAuth không đổi
   vì gắn với tên miền, không gắn tên Worker - kiểm lại trước khi chuyển.

### 2.4. Quyền nền tảng

Xác nhận bảng mục 3.4 của phiếu XD-0032: không tạo token mới cho việc đổi tên. Cloudflare dùng nhóm `workers` tầng 1 đã có (Worker + Pages
của tài khoản); DNS do phiên điều phối sửa trong `tsumind-infra` (nhóm ghi DNS chỉ phiên điều phối, ADR-0003); Render dùng token đã có;
đổi tên tài khoản Cloudflare và OAuth App là thao tác web của chủ dự án. Thiếu quyền ⇒ dòng 👤 trong STATE ghi đúng tầng + nhóm quyền.

## 3. Hệ quả

- Tên `tsudev` biến khỏi mọi thứ người dùng và nhà phát triển thấy; tài nguyên có trạng thái giữ tên nên không có migration dữ liệu.
- Thêm một lớp tên bất khả xâm phạm: `tsudev-*.pages.dev` (mục 5.2). Xoá dự án Pages cũ ⇒ vi phạm ADR này.
- Mỗi Worker đổi tên tốn một lượt đặt lại secret; secret không có nguồn trên máy bị xoay - đây là lợi ích phụ (thu hẹp secret dài hạn).
- Đường lùi: Worker cũ giữ tới TM11 (gắn lại route là xong); Pages cũ giữ vĩnh viễn (trỏ CNAME về là xong); Render chỉ đổi tên.

## 4. Phương án đã loại

- **Giữ nguyên mọi định danh, chỉ đổi hiển thị** (D-07 nguyên bản): an toàn nhất nhưng trái yêu cầu của chủ dự án, và tên Worker/Pages
  lộ ra ở `*.pages.dev`, log, URL xem trước của PR.
- **Xoá dự án Pages cũ sau khi chuyển**: gọn hơn nhưng nhả tên `tsudev-*.pages.dev` cho người khác chiếm - loại vì lý do bảo mật.
- **Một phiên điều phối tự làm hết**: nhanh hơn nhưng chạm mã và deploy của 10 repo đang có phiên riêng - trái quy tắc "chỉ sửa repo mình".

## 5. Kiểm kê 08/12/2026 và phiếu con

Nguồn: `wrangler.*`, `render.yaml`, workflow trong `~/projects`, `tsumind-infra/dns/*.zone`, mô tả repo GitHub. Token Cloudflare chỉ đọc
hiện có không thấy Worker/Pages/R2/D1 (chỉ DNS/Analytics) ⇒ mỗi phiên repo đối chiếu thêm dashboard khi làm.

### 5.1. Theo repo

| Repo (thư mục máy) | Tài nguyên mang `tsudev` | Việc |
| --- | --- | --- |
| `tsumind-org/tsumind` (`~/projects/tsudev`) | Worker `tsudev`, `tsudev-id`, `tsudev-console`, `tsudev-newsroom-cron`; Render `tsudev-backend`, `tsudev-sso-2pvu` (`auth.tsudev.com`); R2 `tsudev-next-cache`, D1 `tsudev-luot-xem` (giữ); Neon `tsudev` (hiển thị) | Đổi 4 Worker + 2 Render theo 2.2; thứ tự cron → console → id → website chính |
| `TsuGameLabs/tsumind-nuicam3d` (`tsugamelabs/tsudev-nuicam3d`, `ban-do-3d`) | Worker `tsudev-nuicam3d`; Pages `tsudev-nuicam3d`, `tsudev-nuicam3d-studio`, `tsudev-ban-do-3d`, `tsudev-ban-do-3d-studio` | Worker + 4 Pages |
| `TsuGameLabs/tsumind-chu-chim-vo-canh` | Pages `tsudev-chu-chim-vo-canh` | Pages |
| `TsuGameLabs/tsumind-lat-manh-ghep` | Pages `tsudev-lat-manh-ghep` | Pages |
| `TsuGameLabs/tsumind-luyen-go-phim` | Pages `tsudev-luyen-go-phim` | Pages |
| `TsuGameLabs/tsumind-noi-hinh-giong-nhau` | Pages `tsudev-noi-hinh-giong-nhau` | Pages |
| `TsuGameLabs/tsumind-xin-chao-nui-cam` | Pages `tsudev-xin-chao-nui-cam` | Pages |
| `tsumind-org/tsutramon` | Pages `tsudev-trafficmonitor` (`tramon.tsudev.com`, `trafficmonitor.tsudev.com`) | Pages; trước khi chuyển xác định updater các bản đã cài gọi host nào: tên miền tuỳ chỉnh hoặc GitHub ⇒ `_redirects` là đủ; gọi thẳng `tsudev-trafficmonitor.pages.dev` ⇒ dự án cũ giữ đủ tệp và deploy song song mỗi lần phát hành tới khi bản kê đã ký trỏ hết sang host mới |
| `tsumind-org/linux-packages` | Worker + R2 `pkg-tsudev` (đã `TMNC-EXCEPTION`) | Worker theo 2.2; bucket giữ (2.2 R2) |
| `tsumind-org/tsusync` | Mô tả repo "TsuDEV Sync ... sản phẩm tsudev ... TsuDEV Pro" | Tên hiển thị (2.1) |
| `tsumind-org/tsumind-infra` (phiên điều phối) | CNAME trỏ `tsudev-*.pages.dev`, `tsudev-sso-2pvu.onrender.com`; Worker `tsudev-mta-sts` (`mta-sts.tsudev.com`, bổ sung 09/12 - phiếu XD-0039) | Sửa CNAME khi từng repo báo dự án mới sẵn sàng; `tsudev-mta-sts` giữ tới khi zone `tsudev.com` không còn nhận thư (đã có `tsumind-mta-sts`) |
| `tsumind-org/tsuswico` | Worker `tsudev-swico` (bổ sung 09/12 - phiếu XD-0038; đã có `tsuswico`) | Xác minh không còn route/cron rồi xử lý như Worker cũ ở 2.2 bước 7 |

### 5.2. Tên bất khả xâm phạm mới

`tsudev-nuicam3d`, `tsudev-nuicam3d-studio`, `tsudev-ban-do-3d`, `tsudev-ban-do-3d-studio`, `tsudev-chu-chim-vo-canh`, `tsudev-lat-manh-ghep`,
`tsudev-luyen-go-phim`, `tsudev-noi-hinh-giong-nhau`, `tsudev-xin-chao-nui-cam`, `tsudev-trafficmonitor`, `tsudev` (bổ sung 09/12) (`.pages.dev`):
`MUST NOT` xoá dự án Pages mang tên này.

### 5.3. Bổ sung 09/12/2026 (phiếu HD-0064 từ tsutmylink - kiểm kê GET toàn tài khoản)

- HD-0064 trùng phạm vi ADR này ⇒ gộp vào phiếu mẹ `HD-0062` và các phiếu con đã phát, không mở đợt mới. Kiểm kê GET 09/12 thêm 2 Worker
  (`tsudev-mta-sts`, `tsudev-swico`, mục 5.1) và dự án Pages `tsudev` (repo `tsumind-org/tsumind` đối chiếu trong phiếu con của mình).
- Tên tiếng Việt bỏ dấu (`la-ban-*`, `ban-do-3d-*`): KHÔNG đổi trong đợt này. `NAMING_CONVENTION.md` mục 20 chỉ áp định danh mới; đổi tên
  Pages = tạo dự án mới + thêm tên bất khả xâm phạm mà không có lợi ích cho người dùng. Xét lại khi chính sản phẩm đó đổi tên có kế hoạch.
- Mô tả/tên hiển thị mọi dự án (HD-0064 mục 2 điểm 7) đã thuộc mục 2.1: mỗi repo tự rà khi nhận phiếu con, cổng `check-naming.sh`.
