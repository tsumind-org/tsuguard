# ADR-0008: Dữ liệu tuyệt đối ở thiết bị - sản phẩm chỉ dùng mạng để kiểm phiên bản

- **Trạng thái**: ĐÃ CHẤP NHẬN - 02/12/2026, chủ dự án quyết (phiếu `20261202-NB1` mục 2: D-NB1 "Tuyệt đối - chỉ kiểm phiên bản",
  D-NB2, D-NB5). Bộ quy ước `v12.0.0` (MAJOR)
- **Ngày**: 02/12/2026
- **Sửa bởi**: [ADR-0044](0044-he-thong-lam-viec-nhom-cua-to-chuc.md) (23/12/2026) - ngoại lệ đích danh cho hệ thống làm việc nhóm của tổ chức
- **Thay thế một phần**: `PRODUCT_POLICY.md` (v4.x) mục 3.4, 6, 7.1 (N2, N4, N6, N7), 7.4, 7.6, 7.7; `APP_INTEGRITY.md` I1, I3, I4 (vế chứng thực),
  I5, mục 3, 4; `AUTH_AND_ACCOUNT.md` và `CROSS_DEVICE_LOGIN.md` (thành LỊCH SỬ với người dùng sản phẩm)
- **Liên quan**: `LOCAL_SYNC.md` (E4), `DISTRIBUTION_TRUST.md` 2.5 (gói ký), `LEGAL_COMPLIANCE.md`, `SECURITY_BASELINE.md` 12.4, ADR-0009

## 1. Bối cảnh

Từ v2.0.0 `PRODUCT_POLICY` (25/11/2026) dữ liệu người dùng đã "chỉ ở thiết bị", nhưng còn ba đường đưa dữ liệu ra internet: tài khoản
TsuMIND (định danh, quyền lợi Pro, "sản phẩm đã dùng" kèm mã cài đặt), báo lỗi qua mạng khi người dùng bật, và chứng thực app gửi chuỗi
chứng thư + khoá thiết bị lên máy chủ. Không có cổng tự kiểm, nên mỗi repo tự hiểu "dữ liệu người dùng" theo cách riêng.

Chủ dự án yêu cầu (02/12/2026, nguyên ý): mọi lập trình viên/agent tuân thủ tuyệt đối - **không có đường đưa dữ liệu/tài nguyên người
dùng lên internet**.

## 2. Quyết định

### 2.1. Danh sách đóng đường mạng ĐƯỢC PHÉP của sản phẩm (app, phần mềm, công cụ, trò chơi, website sản phẩm)

| Mã | Đường | Điều kiện |
| --- | --- | --- |
| **E1** | `GET` bản kê phiên bản có chữ ký (`APP_INTEGRITY.md` 2.1) | Chỉ header `X-Tsu-App: <sản phẩm>/<phiên bản>/<kênh>[/<nền tảng>]`; KHÔNG mã cài đặt, cookie, token, định danh thiết bị/người dùng, ngôn ngữ, múi giờ. Không thân yêu cầu |
| **E2** | Tải gói cập nhật đã ký, hoặc tài nguyên cố định của chính sản phẩm | Từ GitHub Releases / CDN TsuMIND / cửa hàng. Gói cập nhật: kiểm SHA-256 + chữ ký + phiên bản tăng dần TRƯỚC khi cài (`DISTRIBUTION_TRUST.md` 2.5). Tài nguyên cố định tải theo yêu cầu (engine, mô hình, bộ từ điển...): SHA-256 ghim sẵn trong bản app đã ký thay cho chữ ký rời; sai hash ⇒ xoá, không dùng. Không gửi gì ngoài yêu cầu GET tệp |
| **E3** | Cơ chế do hệ điều hành/cửa hàng tự chạy | Play In-App Updates, Play Billing, Microsoft Store (cập nhật gói, giấy phép add-on), App Store khi tới giai đoạn. App chỉ gọi thư viện chính thức của cửa hàng, không chuyển tiếp dữ liệu sang máy chủ khác |
| **E4** | Mạng NỘI BỘ không qua internet | `LOCAL_SYNC.md`: Wi-Fi cùng mạng, Bluetooth, QR; đích chỉ trong lớp địa chỉ riêng/link-local đã ghép đôi |
| **E5** | Ngoại lệ chức năng chính (khuôn mẫu) | Chỉ khi chức năng chính của sản phẩm CẦN internet. ADR riêng của repo + chủ dự án duyệt ADR đó; điều kiện tối thiểu mục 2.3 |

Mọi đường khác `MUST NOT`. Thêm đường mới vào danh sách đóng ⇒ sửa ADR này (MAJOR bộ quy ước), không sửa từng repo.

### 2.2. `MUST NOT` trong sản phẩm

- Tài khoản/đăng nhập (TsuMIND, Google, GitHub, Apple...) để dùng sản phẩm (trừ tài khoản do tổ chức cấp ở sản phẩm có tên tại mục 4 [ADR-0044](0044-he-thong-lam-viec-nhom-cua-to-chuc.md)); mã cài đặt gửi đi; "sản phẩm đã dùng".
- Telemetry, phân tích sử dụng, báo lỗi/crash qua mạng (kể cả khi người dùng bật). Thay bằng **"Xuất báo lỗi ra tệp"**: app ghi tệp chẩn
  đoán cục bộ (không nội dung người dùng), người dùng tự xem rồi tự gửi qua email/GitHub nếu muốn.
- Cấu hình từ xa, cờ tính năng từ xa, thử nghiệm A/B, quảng cáo, SDK bên thứ ba có mạng (Firebase, Sentry, Crashlytics, Amplitude,
  Mixpanel, Google Analytics, Supabase, AppCenter, OneSignal...). Riêng gói nhắn tin FCM: theo ADR-0044 mục 2.2, chỉ sản phẩm có tên ở đó.
- Phông chữ, biểu tượng, thư viện JS/CSS tải lúc chạy từ CDN (đóng gói sẵn trong bản phát hành).
- API AI/đám mây/dịch/OCR nhận dữ liệu người dùng; WebView tải trang ngoài kèm dữ liệu người dùng; mở URL có dữ liệu người dùng trong tham số.
- Chứng thực app gửi lên máy chủ (Key Attestation, Play Integrity, App Attest) - không còn tài nguyên máy chủ để bảo vệ (mục 2.5).
- Lưu dữ liệu app vào thư mục đồng bộ đám mây (OneDrive Known Folder Move, iCloud Drive) hoặc bật sao lưu đám mây của hệ điều hành cho dữ
  liệu app (`INSTALL_LOCATIONS.md` khi có, `allowBackup="false"` trên Android).

**Hành động người dùng tự làm, ngoài phạm vi E1-E5 (được phép)**: bấm liên kết mở trình duyệt tới trang tĩnh (website, chính sách, trang
cửa hàng) KHÔNG kèm dữ liệu người dùng; tự xuất tệp rồi tự gửi đi bằng ứng dụng khác; tự chọn lưu tệp xuất vào thư mục bất kỳ.

### 2.3. Khuôn ngoại lệ E5 (D-NB5, Tsu Tmy LINK là trường hợp đầu tiên)

ADR repo `MUST` nêu: chức năng chính nào cần internet, vì sao không làm được bằng E1-E4, và đạt ĐỦ:

1. Phương thức tối thiểu (vd. chỉ `HEAD` - không `GET` thân, không `POST`/`PUT`).
2. Đích chỉ là địa chỉ người dùng tự nhập hoặc trong gói/danh bạ người dùng tự nạp - không đích do nhà phát triển cài cứng ngoài E1/E2.
3. Tắt mặc định; người dùng bật rõ ràng cho từng mục hoặc từng nhóm; tắt lại được bất cứ lúc nào.
   Bổ sung `v13.7.0` (phiếu `20261203-KN-tsutmylink`, ADR-0007 mục 9 trong repo tsutmylink): dữ liệu nhập từ bên ngoài (gói cấu hình, danh bạ,
   tệp nhập, mã QR, liên kết sâu) - kể cả gói **đã ký bằng khoá đã ghim** - chỉ được **gợi ý** bật; cờ bật thật luôn do người dùng chọn
   trên màn đối chiếu (ô chọn mặc định KHÔNG chọn, nêu rõ đích + phương thức sẽ gửi). Bộ nhập `MUST` bỏ qua/đặt lại mọi cờ bật mạng
   trong dữ liệu nhập; test có ca "gói khai bật ⇒ sau nhập vẫn tắt". Chữ ký chứng minh nguồn gói, không thay người dùng đồng ý.
4. Chặn loopback, link-local, dải IP riêng, IP kim loại đám mây (`169.254.169.254`); kiểm lại từng bước chuyển hướng (giới hạn số bước).
   Bổ sung `v12.1.0` (chủ dự án ủy quyền duyệt 02/12/2026, mẫu: ADR-0007 repo tsutmylink): dải IP riêng chặn MẶC ĐỊNH; được mở cho
   từng đích chỉ khi gói/danh bạ **đã ký bằng khoá đã ghim** khai đích hẹp (IPv4 ≤ `/24`, IPv6 ≤ `/64`, ≤ 16 mục; khai rộng hơn ⇒ từ chối
   cả gói) và người dùng xác nhận riêng trên màn đối chiếu. Loopback, link-local, `169.254.169.254` và chuyển hướng công khai → riêng
   vẫn LUÔN chặn. Kiểm trên địa chỉ sau phân giải DNS (chống DNS rebinding).
5. Không cookie, không header định danh, User-Agent chung (`TsuMIND/<sản phẩm>`), không gửi phiên bản chi tiết.
6. Kết quả chỉ lưu trên thiết bị, không gửi đi đâu.
7. Khai miền/lớp địa chỉ + phương thức trong `network-egress.json` mục `exceptions` để cổng egress nhận diện (mục 2.6).

### 2.4. Pro và Ủng hộ không cần tài khoản

> **ĐÃ THAY bởi [ADR-0030](0030-go-pro-chi-ung-ho-mo-ngoai-app-qua-modal.md) (10/12/2026)**: không còn Pro, quyền lợi, `.tsulic`,
> Play Billing; Ủng hộ chỉ trên `tsumind.com/ung-ho`, không đổi lấy gì. Mục này giữ làm lịch sử. E3 không còn gồm Play Billing.

- Kênh **cửa hàng**: Play Billing / Microsoft Store add-on; app xác minh quyền bằng thư viện của cửa hàng trên thiết bị (Play Billing
  `queryPurchasesAsync`, Store `StoreContext.GetAppLicenseAsync`). Không gửi biên nhận về máy chủ TsuMIND; không `obfuscatedAccountId`
  gắn tài khoản. GIỮ mã SKU đã công bố (`tsudev_pro`, `ung_ho_*`) - đổi mã làm mất giao dịch đã có.
- Kênh **ngoài cửa hàng** (GitHub, winget, Scoop, APT, web): **mã kích hoạt ngoại tuyến** - tệp giấy phép `.tsulic` (JSON chuẩn hoá +
  chữ ký Ed25519, `kid` = `tsu-lic-<năm>`, khoá công khai ghim lúc dựng như khoá bản kê). Nội dung: `v`, `product` (`*` = mọi sản phẩm),
  `kind` (`pro`|`donor`), `pro_until` (giây Unix), `issued_at`, `lic_id` (ngẫu nhiên 128 bit). `MUST NOT` chứa email, tên, số điện
  thoại hay định danh thiết bị. App kiểm chữ ký + hạn **ngoại tuyến**; người dùng nhập bằng chọn tệp, dán chuỗi hoặc quét QR.
- Khoá ký giấy phép là **khoá ký phát hành**: chỉ chủ dự án giữ, ký trên máy chủ dự án (ngoài máy agent); agent KHÔNG tạo/xoay. Cấp mã sau
  khi chủ dự án đối soát chuyển khoản VietQR là việc thủ công của chủ dự án, gửi qua email người mua tự cung cấp - dữ liệu đó thuộc hồ sơ
  kế toán của chủ dự án, không thuộc sản phẩm.
- Huy hiệu Pro/Ủng hộ chỉ hiện **trên thiết bị** (Giới thiệu, Cài đặt) - không còn hồ sơ công khai. Quyền lợi Q1-Q2 giữ danh sách đóng.
- Hệ quả chấp nhận: mã kích hoạt có thể bị chia sẻ. Pro là ủng hộ tự nguyện và chỉ mở tiện nghi giao diện (Q1-Q2), nên rủi ro này nhỏ
  hơn rủi ro giữ dữ liệu người dùng trên máy chủ. `lic_id` lộ công khai ⇒ chủ dự án đưa vào danh sách thu hồi tĩnh nằm TRONG bản kê phiên
  bản có chữ ký (trường `revoked_lic`), app kiểm khi E1 chạy - không thêm đường mạng.

### 2.5. Toàn vẹn ứng dụng sau khi bỏ máy chủ

- Không còn tài nguyên máy chủ sản phẩm ⇒ bỏ chứng thực app/DPoP/`426` từ máy chủ sản phẩm. GIỮ: bản kê phiên bản có chữ ký (khoá bản cũ
  ngay, Q-I1), gói cập nhật đã ký, làm rối mã cho dự án PRIVATE, cấm né antivirus (I7).
- Máy chủ của hệ thu về: bản kê tĩnh (`versions.json` + `.sig`), trang tải, website tĩnh. Không nhận dữ liệu từ app.
- `id.tsumind.com`/`tsudev.com/oidc` KHÔNG phục vụ người dùng sản phẩm; `console.` (`CONTROL_PLANE.md`) giữ cho chủ dự án.

### 2.6. Cổng tự kiểm `check-network-egress.sh`

Mỗi repo sản phẩm có `network-egress.json` ở gốc (mẫu `templates/network-egress.json`), khai miền E1/E2, nền tảng, ngoại lệ E5. Cổng
(chạy trong `check-standards.sh` của repo khi có tệp khai, bắt buộc với repo sản phẩm từ bản phát hành kế tiếp):

1. Quét mã nguồn (trừ test, tài liệu, `vendor`/`node_modules`/`build`) tìm URL `http(s)://`/`ws(s)://` có máy chủ ngoài danh sách cho
   phép + miền tài liệu tĩnh được liệt kê ở `allow_open_in_browser` ⇒ TRƯỢT.
2. Tìm SDK/thư viện mạng bên thứ ba đã biết trong mã và tệp phụ thuộc (`package.json`, `pubspec.yaml`, `Cargo.toml`, `*.csproj`,
   `build.gradle*`) ⇒ TRƯỢT.
3. Web: CSP `connect-src` chỉ chứa `'self'` + miền đã khai; không `*`, không `https:` trần.
4. Android: `allowBackup` không `true`; không quyền mạng thừa (`ACCESS_WIFI_STATE`/`CHANGE_WIFI_MULTICAST_STATE` chỉ khi khai E4).
5. Loại repo (`"kind"`, v12.3.0, phiếu LO2 03/12/2026): `app` (mặc định) bắt buộc `update_hosts` khác rỗng (E1); `library` (thư viện/crate/gói
   dùng chung, không updater, không bản kê) được `update_hosts: []` - các kiểm 1-4 vẫn áp nguyên. Không khai miền phát hành mã nguồn
   (`github.com`) chỉ để qua cổng.
   `event-web` (bổ sung `v13.57.0`, phiếu XD-0026): web sự kiện riêng tư có máy chủ theo ADR-0028. Chỉ nhận khi `product` có trong bảng mục 4
   ADR-0028 (chủ dự án duyệt; cổng đọc bảng từ bộ quy ước, không từ repo). Bắt buộc `"adr"` trỏ tài liệu RIÊNG trong repo (không phải
   `.standards/`, không symlink ra ngoài) có nhắc ADR-0028; đích máy chủ ↔ dịch vụ và đích trình duyệt tải tài nguyên khai ở `"server_egress"`:
   `[{"hosts": [...], "from": "server" | "browser" | "server+browser", "purpose": "..."}]` - tên miền trần (không scheme/cổng/đường dẫn/`*`),
   `purpose` khác rỗng; đích lấy từ biến môi trường (DB, cache, lưu trữ) cũng `MUST` liệt kê dù cổng không thấy trong mã. `update_hosts` (nguồn
   chính của trang) được rỗng. `server_egress` ở kind khác ⇒ thoát 2. Mọi danh sách máy chủ của tệp khai (`update_hosts`,
   `allow_open_in_browser`, `neutral_hosts`, `exceptions`, `server_egress`) chỉ nhận tên miền đủ điều kiện (>= 2 nhãn): khai `com` sẽ mở cả vùng. Kiểm 1-4 (kể cả cấm SDK telemetry) vẫn áp nguyên. Mẫu
   `templates/network-egress.event-web.json`.
   `hub-web` (bổ sung `v13.149.0`, phiếu XD-0094): website chính theo [ADR-0054](0054-duong-mang-website-chinh-hub-web.md). Khuôn như `event-web`, nhưng cổng duyệt từng
   máy chủ theo bảng mục 4 ADR-0054; báo động qua Telegram phải có `redaction_test`.
   `org_identity` (bổ sung `v13.96.0`, phiếu XD-0068): app công vụ đăng nhập bằng định danh của đơn vị chủ quản và đồng bộ với máy chủ của
   đơn vị đó, theo ADR-0035. Giữ `kind` `app`; `product` và miền đơn vị phải có trong bảng mục 4 ADR-0035 (từ `v13.101.0` không còn sản phẩm nào). Đây là
   ngoại lệ thứ nhất cho phép đăng nhập trong sản phẩm (mục 2.2); ngoại lệ thứ hai là `org_workspace`.
   `signed_feed` (bổ sung `v13.101.0`, phiếu XD-0075): app `GET` bộ dữ liệu dùng chung, công khai, có chữ ký Ed25519, do quản trị viên sửa ở
   trang quản trị riêng, theo [ADR-0037](0037-danh-ba-ky-so-va-may-chu-quan-tri-rieng.md). Giữ `kind` `app`; `product` và máy chủ phát phải có
   trong bảng mục 4 ADR-0037 (hiện chỉ `tsutmylink`). Không cho đăng nhập trong app, không gửi dữ liệu người dùng, không cấu hình từ xa.
   `org_workspace` (bổ sung `v13.123.0`, phiếu XD-0088): app của một tổ chức đăng nhập bằng tài khoản tổ chức cấp và đồng bộ với máy chủ API riêng, theo
   [ADR-0044](0044-he-thong-lam-viec-nhom-cua-to-chuc.md). Giữ `kind` `app`; `product` và máy chủ phải có trong bảng mục 4 ADR-0044 (hiện chỉ `tsutmylink`). `push_wake` mở đúng gói nhắn tin FCM.
6. Cổng có test bằng dữ liệu giả trong bộ quy ước (`scripts/test-check-network-egress.sh`), fail-closed (tệp khai sai JSON ⇒ thoát 2).

Cổng tĩnh không bắt được mọi đường (URL ghép chuỗi, mã nhị phân). Bổ sung bằng **test chế độ máy bay** (`TESTING_QUALITY.md`): app chạy đủ
tính năng trừ kiểm cập nhật; và đo bằng proxy trước phát hành (0 yêu cầu ngoài E1-E5).

### 2.7. Kết nối của thành phần hệ điều hành (bổ sung `v13.4.0`, phiếu `20261203-KN6` từ tsuguard)

Thành phần do hệ điều hành cung cấp mà app nhúng (WebView2 Evergreen Runtime trên Windows; sau này Android System WebView, WKWebView,
WebKitGTK) có thể tự mở kết nối mà mã sản phẩm không khởi tạo, không chọn đích, không truyền dữ liệu. Đo 03/12/2026 (tsuguard ADR-0014):
tiến trình chính `msedgewebview2.exe` giữ **một kết nối TCP thẳng tới Microsoft** suốt thời gian WebView2 sống, bỏ qua `--proxy-server`,
không cờ dòng lệnh nào tắt được. Đây **không phải đường E1-E5** và **không khai vào `exceptions`** (khuôn E5 đòi đích người dùng nhập,
`HEAD`/`GET`, tắt mặc định - khai vào đó là khai sai). Quy định:

1. **`SHOULD` không giữ WebView chạy nền**: app có khay/tiến trình nền tạo WebView khi người dùng mở cửa sổ, đóng cửa sổ ⇒ huỷ WebView
   (không ẩn). Tauri 2: cửa sổ `"create": false` trong `tauri.conf.json` + `WebviewWindowBuilder::from_config` (CSP, cờ ở một chỗ); chặn
   `RunEvent::ExitRequested { code: None }` để khay sống khi đóng cửa sổ cuối. Giữ WebView nền ⇒ ADR repo nêu lý do + chủ dự án duyệt.
2. **`MUST` làm cứng**: WebView chỉ nạp tài nguyên đóng gói sẵn (CSP `connect-src` theo mục 2.6); WebView2 bật cờ tắt mạng nền của
   Chromium (Tauri: `additionalBrowserArgs` của cửa sổ, hoặc `additional_browser_args` khi tạo trong mã), tối thiểu:
   `--disable-background-networking --disable-component-update --disable-domain-reliability --no-pings --disable-sync
   --disable-client-side-phishing-detection --disable-breakpad --metrics-recording-only
   --disable-features=msSmartScreenProtection,msWebOOUI,msPdfOOUI,msEdgeDiagnosticData,msImplicitSignin,msEdgeTranslate,AutofillServerCommunication,OptimizationHints,MediaRouter,SpareRendererForSitePerProcess`
   (mẫu: `apps/tray/src-tauri/tauri.conf.json` repo tsuguard). Bẫy: biến môi trường `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` **thay**
   (không cộng) cờ app tự đặt - app không đặt biến đó; đo mạng phải chạy khi biến đó trống.
3. **`MUST` khai + công bố**: `network-egress.json` mục `os_components` (mỗi thành phần: `name`, `when` = `window-open`|`background`,
   `adr` = ADR repo mô tả số đo, `disclosed_in` = trang quyền riêng tư nêu rõ cho người dùng); `PRIVACY.md`/`/privacy` nói kết nối là của
   thành phần hệ điều hành, khi nào có, và đường dùng không kết nối nếu có (CLI, thông báo/menu khay). Không sửa chính sách Edge/WebView2
   toàn máy người dùng để "tắt" (vượt phạm vi app, cần admin, ảnh hưởng app khác).
4. **Đo đủ**: proxy KHÔNG đủ trên Windows - lấy mẫu kết nối TCP theo tiến trình (`Get-NetTCPConnection` + `OwningProcess`), kể cả tiến
   trình con WebView2 (lọc dòng lệnh chứa `--user-data-dir` của app). Pha nền (cửa sổ chưa mở) ⇒ 0 yêu cầu, 0 TCP, 0 tiến trình WebView;
   pha mở ⇒ 0 yêu cầu qua proxy, chỉ kết nối của thành phần đã khai; đóng cửa sổ ⇒ WebView thoát. Mẫu: `scripts/do-mang.sh khay` repo
   tsuguard. Runtime đổi hành vi ⇒ đo lại, cập nhật ADR repo.
5. Cổng (mục 2.6) TRƯỢT khi repo dùng WebView2 (`tauri.conf.json`/`Tauri.toml`, `wry`, `Microsoft.Web.WebView2`, `webview_windows`) mà
   không khai `os_components` `webview2`, hoặc dùng Tauri mà thiếu cờ `--disable-background-networking`.

## 3. Chuyển tiếp

- Sản phẩm đã phát hành có tài khoản/báo lỗi mạng/chứng thực ⇒ **bản phát hành kế tiếp** gỡ. Không cần ân hạn với đường chưa có người
  dùng thật.
- Dữ liệu tài khoản đã có trên máy chủ ⇒ xoá theo Luật Bảo vệ dữ liệu cá nhân 91/2025/QH15: thông báo trước trên website + trong app (một
  lần, ở bản gỡ), cho người dùng xuất nếu yêu cầu trong hạn thông báo, rồi xoá và ghi nhật ký xoá. Câu chữ pháp lý đối chiếu văn bản gốc.
- Người đã mua Pro qua web theo tài khoản ⇒ chủ dự án cấp mã `.tsulic` có `pro_until` giữ nguyên.
- Mỗi repo sản phẩm kiểm kê (phiếu con NB1R): đường mạng hiện có, tài khoản, báo lỗi, SDK, phông CDN, vị trí dữ liệu; lập Phase gỡ.

## 4. Hệ quả

- (+) Không có dữ liệu người dùng trên máy chủ ⇒ không có gì để rò, không chi phí theo người dùng, `/privacy` đơn giản và kiểm chứng được.
- (+) Bề mặt tấn công máy chủ chỉ còn tệp tĩnh có chữ ký.
- (-) Mất: đồng bộ quyền lợi giữa thiết bị qua tài khoản (người dùng nhập cùng `.tsulic` trên từng thiết bị), số liệu sử dụng, báo lỗi tự
  động. Chấp nhận theo quyết định chủ dự án.
- (-) Mã kích hoạt chia sẻ được (mục 2.4).

## 5. Phương án đã loại

- Giữ tài khoản tuỳ chọn + báo lỗi tự bật (hiện trạng v11): còn đường dữ liệu; chủ dự án đã chọn "tuyệt đối".
- Giấy phép gắn thiết bị (vân tay phần cứng): cần định danh thiết bị - trái N6 và vô ích khi ngoại tuyến.
- Kích hoạt trực tuyến một lần: thêm đường mạng gửi mã + định danh lên máy chủ - trái E1-E4.
