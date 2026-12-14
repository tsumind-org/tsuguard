# TOÀN VẸN ỨNG DỤNG - CHỐNG CAN THIỆP, BẮT BUỘC CẬP NHẬT, LÀM RỐI MÃ (v2.9.0)

> **Bắt buộc cho mọi website, phần mềm, tool, app, trò chơi của hệ TsuMIND** (chủ dự án 25/11/2026, bộ quy ước
> v7.0.0). Mục tiêu: một bản app bị sửa, bị dịch ngược hay quá cũ **không lấy được gì** từ hệ thống - không tài khoản,
> không quyền lợi, không tài nguyên, không dữ liệu của người khác. Ký hiệu `MUST`/`SHOULD`/`MAY` theo RFC 2119.
> Liên quan: [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md), [`DISTRIBUTION_TRUST.md`](DISTRIBUTION_TRUST.md),
> [`AUTH_AND_ACCOUNT.md`](AUTH_AND_ACCOUNT.md), [`LOCAL_SYNC.md`](LOCAL_SYNC.md), [`PRODUCT_POLICY.md`](PRODUCT_POLICY.md) mục 7.

| Mục | Giá trị |
| :-- | :-- |
| **Phiên bản** | **2.10.0** (14/12/2026, bộ quy ước v13.91.0, phiếu HD-0210 từ tsumind): mục 2.1.3 bí mật nâng bản kê RIÊNG từng sản phẩm (tsumind cấp bằng `bi-mat-nang-ban-ke.sh`), cấm bí mật chung; `dat-versions-env.sh --chi-moi-truong`. Trước đó: **2.9.0** (12/12/2026, bộ quy ước v13.89.0, phiếu XD-0059 từ tsuswico): mục 8.1 `install_scope` nhận `"per-machine"` kèm `admin_required` (INSTALL_LOCATIONS.md mục 1A). Trước đó: **2.8.0** (12/12/2026, bộ quy ước v13.88.0, phiếu HD-0202 từ tsufiles): mục 2.2 modal khoá CHỈ khoá vùng giao diện sản phẩm, không toàn màn/luôn-trên-cùng, không ngăn thu nhỏ/ẩn/đóng; mục 6 sửa test. Trước đó: **2.7.0** (09/12/2026, bộ quy ước v13.71.0, phiếu KN-0050 từ tsufiles): mục 2.1.3 **CI tự nâng `latest`** (Environment `versions`, secret `TSU_VERSIONS_TOKEN`, script dùng chung `nang-ban-ke.py`, mẫu `templates/versions-raise/`, `version_raise` trong `app-integrity.json`, cổng 5e); ví dụ `url` mục 2.1/2.1.1/2.6 đổi sang `releases/tag/v<V>`. Trước đó: **2.6.0** (09/12/2026, bộ quy ước v13.70.0, phiếu KN-0049 từ lotus-share): chỉ đạo chủ dự án 09/12 (bảng quyết định), mục 0.1 chống can thiệp nói cho người không chuyên, mục 2.7 cổng chặn phát hành + Android đổi `applicationId` + `update_gate.silent_test`, mục 8.1. Trước đó: **2.5.0** (09/12/2026, bộ quy ước v13.69.0, KN-0046): mục 2.1.2. Trước đó: **2.4.0** (04/12/2026, bộ quy ước v13.31.0, phiếu KN-0021 từ tsulink): mục 5.2 ngoại lệ `panic = "unwind"` cho thư viện Rust có biên FFI. Trước đó: **2.3.1** (04/12/2026, bộ quy ước v13.26.1, phiếu KN-0013): mục 2.7.1 cho phép Environment riêng giữ khoá updater. Trước đó: **2.3.0** (04/12/2026, bộ quy ước v13.24.0, phiếu KN-0009 từ tsutmylink): mục 2.7 bước 2 sửa nguồn SHA-256 (bản kê không có trường băm) + mục 2.7.1 **mô tả gói có chữ ký** làm cách mặc định cho kênh không có updater tự ký (Velopack, Flutter, .NET, Rust ngoài Tauri); test (f) chống phát lại mô tả gói bản cũ. Trước đó: **2.2.0** (04/12/2026, bộ quy ước v13.22.0, phiếu NB1 D-NB2/D-NB3, Phase CN2): cập nhật một chạm mục 2.7 (tải + kiểm + cài ngầm + tự mở lại trong modal, theo kênh/nền tảng), `install_scope` + `silent_update` trong `app-integrity.json` (8.1), vị trí cài đặt ở [`INSTALL_LOCATIONS.md`](INSTALL_LOCATIONS.md); dòng Web/PWA mục 2.6 chỉ áp khi có service worker (phiếu HD9R). Trước đó: **2.1.1** (03/12/2026, bộ quy ước v13.17.2, phiếu KN-0001): ngoại lệ Tauri cho chuỗi mô tả overlay (mục 2.6). Trước đó: **2.1.0** (03/12/2026, bộ quy ước v13.14.0, phiếu `20261203-HD9`): huy hiệu "bản cũ" chấm than vàng/đỏ mục 2.6 (`MUST`), trường `recent` của bản kê để đếm số bản chậm, bộ biểu tượng chung `templates/update-badge/`, `update_gate.badge` trong `app-integrity.json` (8.1). 2.0.0 (02/12/2026, bộ quy ước v12.0.0, ADR-0008 "dữ liệu tuyệt đối ở thiết bị"): sản phẩm không còn máy chủ nhận lượt gọi ⇒ bỏ chứng thực app gửi máy chủ (I3, mục 3 thành lịch sử), DPoP, `426`/`403` từ máy chủ sản phẩm; I1 thu về "app không tin dữ liệu ngoài, kiểm chữ ký"; I5 = danh sách đóng E1-E5; mục 4 thu về máy chủ tệp tĩnh. GIỮ: bản kê có chữ ký, khoá bản cũ ngay (Q-I1), gói ký, làm rối mã PRIVATE, cấm né antivirus. 1.2.0 (02/12/2026, bộ quy ước v11.6.0, phiếu `20261127-CN1`): `latest` theo kênh + nền tảng (mục 2.1.1), bản đã phát hành chưa có cổng (2.4), chuyển tiếp cơ chế riêng (2.5), cổng phát hành `MUST` + tệp khai `app-integrity.json` (8.1); giữ Q-I1 "khoá ngay". 1.1.0 (01/12/2026, bộ quy ước v10.10.0, phiếu `20261201-TM7X`): đổi chữ thương hiệu TsuDEV → TsuMIND trong chuỗi hợp đồng hiển thị, gói `tsudev_ui`/`@tsudev/ui` → `tsumind_ui`/`@tsumind/ui` (D-16); tên miền giữ `tsudev.com` tới khi đích mới trả `200` (D-15). 1.0.0 - bộ quy ước v7.0.0 (25/11/2026) |
| **Căn cứ pháp lý** | Luật An ninh mạng số 116/2025/QH15 (hiệu lực 01/7/2026); Luật Bảo vệ dữ liệu cá nhân số 91/2025/QH15 (hiệu lực 01/01/2026). Trích điều khoản cụ thể ⇒ đọc bản gốc trên Công báo/CSDL quốc gia, không trích từ trí nhớ |
| **Quyết định chủ dự án (09/12/2026)** | Mọi phần mềm/app/công cụ: có bản mới (kho ứng dụng, website, repo) ⇒ bản đã cài **hiện yêu cầu cập nhật**; bấm cập nhật ⇒ thiết bị **tự tải và tự cài đúng bản** cho thiết bị/hệ điều hành/kiến trúc, không thao tác thủ công (mục 2.2, 2.7); **ngăn can thiệp** trong giới hạn mục 0.1; cài/lưu/cập nhật ở chỗ thống nhất `TsuMIND` ([`INSTALL_LOCATIONS.md`](INSTALL_LOCATIONS.md) mục 1 luật 5). Mọi lập trình viên/agent tuân thủ tuyệt đối; thi hành bằng cổng chặn phát hành `check-install-update.sh` (mục 8.1) |
| **Quyết định chủ dự án (25/11/2026)** | Q-I1 mọi bản phát hành mới **khoá ngay** bản cũ; Q-I2 modal khoá chỉ còn **Cập nhật** + **Xuất dữ liệu**; Q-I3 dự án **PRIVATE** làm rối mã mạnh, không hỏng tính năng, không bị antivirus báo nhầm; Q-I4 không gửi dữ liệu người dùng lên internet hay tài khoản bên thứ ba - **v2.0.0: tuyệt đối, chỉ kiểm phiên bản (D-NB1, ADR-0008)** |

## 0. Nói thật về giới hạn (đọc trước)

- **Không có chống can thiệp "tuyệt đối"** trên thiết bị nằm trong tay kẻ tấn công: mã chạy trên máy người dùng luôn
  đọc, sửa, hook được nếu đủ công sức. Bảo vệ thật nằm ở **máy chủ**: máy chủ không tin bất cứ gì app tự khai, và chỉ
  phục vụ bản đã chứng thực, đúng phiên bản (mục 1-3). Làm rối mã (mục 5) chỉ làm việc dịch ngược đắt hơn.
- Ví dụ hay gặp: app tài xế bị sửa để can thiệp điều phối là lỗi **thiết kế tin client** (máy chủ nhận vị trí, trạng
  thái, kết quả tính toán do app gửi mà không kiểm) hoặc **không kiểm chứng thực app** ở máy chủ. Chuẩn này chặn cả hai.
- Dự án **OPEN** công khai mã trên GitHub: không giấu được thuật toán, và không cần giấu - an toàn dựa vào khoá và máy
  chủ (nguyên lý Kerckhoffs). Giấy phép mã nguồn mở cho phép người dùng sửa và tự dựng bản của họ; ta không cấm việc đó,
  ta **từ chối kết nối** bản đó với máy chủ TsuMIND.
- Bản tải từ nguồn chính thức (website, GitHub Releases, cửa hàng) luôn công khai: ai cũng tải được bản **gốc chưa
  sửa** - đó là điều mong muốn. Điều chuẩn này bảo đảm: **bản đã bị sửa** không nhận được cập nhật qua kênh trong app,
  không kết nối được tài khoản/tài nguyên của hệ thống.

### 0.1. "Ngăn can thiệp" nghĩa là gì - nói cho người không chuyên (KN-0049)

Không phần mềm nào chặn được tuyệt đối người đang cầm máy sửa app của họ - kể cả phần mềm của các hãng lớn. Ta cũng **không** dùng cách
"khoá cứng" kiểu DRM, chống gỡ lỗi làm treo máy, gửi dấu vân tay thiết bị đi kiểm (trái [ADR-0008](adr/0008-du-lieu-tuyet-doi-o-thiet-bi.md)
và mục 5.3 - antivirus sẽ coi là mã độc). Điều hệ thống **bảo đảm** là:

1. **Bản bị sửa KHÔNG nhận được cập nhật trong app**: app chỉ cài gói có chữ ký khớp khoá updater ghim sẵn trong app (mô tả gói ký mục 2.7.1
   hoặc chữ ký Tauri); kẻ sửa app không có khoá riêng nên không giả được bản cập nhật, và bản sửa không đi được qua kênh cập nhật chính thức.
2. **Android**: chỉ cài cập nhật khi chứng thư ký APK trùng vân tay đã ghim; hệ điều hành cũng từ chối cài đè APK khác chữ ký.
3. **Chống hạ cấp**: không bao giờ cài bản cũ hơn bản đang chạy hoặc khác `latest` của bản kê có chữ ký (mục 2.7 bước 2, 2.7.1).
4. **Luôn có bản gốc sạch**: người dùng tải lại từ nguồn chính thức (website, Release, cửa hàng) là có bản chưa bị sửa.
5. Dự án PRIVATE thêm làm rối mã (mục 5) để việc sửa đắt hơn - không phải để chặn tuyệt đối.

Chỉ đạo "ngăn can thiệp tuyệt đối" của chủ dự án được thi hành bằng 1-5; agent `MUST NOT` hiểu thành DRM/anti-debug/RASP.

## 1. Luật cứng

| # | Luật |
| :-: | :-- |
| I1 | **Không tin dữ liệu từ ngoài, chỉ tin chữ ký** (v2.0.0). Không còn máy chủ sản phẩm nhận lượt gọi (ADR-0008). Mọi dữ liệu app nhận từ ngoài - bản kê phiên bản, gói cập nhật, tệp nhập, dữ liệu ghép đôi nội bộ - `MUST` kiểm chữ ký/lược đồ (kiểu, độ dài, miền giá trị) trước khi dùng, từ chối mặc định. Trò chơi có xếp hạng trực tuyến ⇒ không có (cần máy chủ - trái ADR-0008) |
| I2 | **Nguyên tắc vàng - phiên bản mới nhất.** Có bản mới trên kênh của người dùng (theo bản kê có chữ ký) ⇒ bản cũ bị **khoá ngay** bằng modal toàn màn (mục 2). Không hạn chờ, không nút bỏ qua. |
| I3 | **(Bỏ từ v2.0.0)** Chứng thực app gửi máy chủ (Key Attestation, Play Integrity, App Attest) - không còn tài nguyên máy chủ để bảo vệ, và gửi chứng thư thiết bị đi là đường dữ liệu trái ADR-0008. Mục 3 giữ làm lịch sử. |
| I4 | **Chỉ cập nhật bằng gói đã ký.** Updater kiểm chữ ký Ed25519/Authenticode/notarization + SHA-256 + phiên bản tăng dần (chống hạ cấp) trước khi cài (`DISTRIBUTION_TRUST` mục 2.5). |
| I5 | **Chỉ đường mạng E1-E5** (v2.0.0, ADR-0008). Kiểm phiên bản chỉ gửi header `X-Tsu-App` (sản phẩm/phiên bản/kênh/nền tảng) - không mã cài đặt, cookie, định danh. `MUST NOT` gửi bất cứ thứ gì khác. Không SDK chống gian lận/RASP/phân tích của bên thứ ba (vd freeRASP gửi telemetry về Talsec ⇒ cấm). Cổng `check-network-egress.sh` + `network-egress.json`. |
| I6 | **Dữ liệu là của người dùng.** Modal khoá (mục 2) và modal "không chính thức" luôn có **Xuất dữ liệu** ra tệp (`LOCAL_SYNC.md` mục 9) - không bao giờ giam dữ liệu để ép cập nhật. |
| I7 | **Không né antivirus, không mã độc giả dạng bảo vệ.** Cấm packer/protector, tự giải mã rồi chạy mã, mã tự sửa, chống gỡ lỗi kiểu giết tiến trình/làm treo máy, ẩn tiến trình, tiêm vào tiến trình khác (mục 5.3). |

## 2. Cổng phiên bản (nguyên tắc vàng)

### 2.1. Bản kê phiên bản có chữ ký

- Một tệp duy nhất cho cả hệ: `https://tsudev.com/.well-known/tsudev/versions.json` + chữ ký tách
  `versions.json.sig` (Ed25519, khoá riêng `kid` = `tsu-versions-<năm>`, khoá công khai ghim trong app lúc dựng; xoay
  khoá theo `SECURITY_BASELINE`). App `MUST` kiểm chữ ký trước khi đọc.

```json
{
  "v": 1,
  "issued_at": 1764057600,
  "expires_at": 1764662400,
  "products": {
    "<ma-san-pham>": {
      "channels": {
        "github": { "latest": "26.11.2501", "url": "https://github.com/tsumind-org/<repo>/releases/tag/v26.11.2501" },
        "play":   { "latest": "26.11.2501", "url": "https://play.google.com/store/apps/details?id=com.tsudev.<ma>" },
        "msstore": { "latest": "26.11.2501", "url": "ms-windows-store://pdp/?productid=<id>" },
        "web":    { "latest": "26.11.2501" }
      }
    }
  }
}
```

- `expires_at` ≤ `issued_at` + 7 ngày; bản kê hết hạn hoặc có `issued_at` CŨ hơn bản đã đệm ⇒ bỏ (chống phát lại bản
  kê cũ). So phiên bản theo [`VERSIONING.md`](VERSIONING.md) mục 2.
- **Chốt chặn theo kênh (`MUST`):** `latest` của một kênh chỉ được nâng **sau khi** bản đó tải được thật trên kênh
  đó (đã qua duyệt cửa hàng, đã lên Release, winget/Scoop/APT đã có). Pipeline phát hành đo URL tải rồi mới ký bản kê.
  Nâng sớm ⇒ người dùng bị khoá mà không có bản để cập nhật - lỗi nghiêm trọng nhất của chuẩn này. Nâng **bằng CI**, không tay
  (mục 2.1.3); quên nâng ⇒ bản cũ không bao giờ bị khoá (I2 vô hiệu, im lặng).
- **`url` của kênh không phải cửa hàng `MUST` chứa số bản** (`releases/tag/v<V>`, tên tệp có `<V>`): máy chủ tsumind GET thật `url` và đòi
  phiên bản có trong URL ở một chặng; `releases/latest` bị từ chối (`409 download_unverified`).
- **Chốt chặn theo nền tảng (`MUST`, mục 2.1.1):** một kênh phục vụ nhiều hệ điều hành mà các nền tảng không luôn ra bản cùng lúc
  ⇒ khai `platforms`; không có bản cho một nền tảng thì nền tảng đó KHÔNG bị khoá.
- Máy chủ sản phẩm/tsumind.com đọc cùng bản kê. Mọi lượt gọi API của app gửi header
  `X-Tsu-App: <ma-san-pham>/<phiên bản>/<kênh>`; phiên bản < `latest` của kênh ⇒ `426`
  `{"error":"update_required","latest":"<phiên bản>","url":"<url>"}`. Header thiếu/sai ⇒ `400`.

### 2.1.1. `latest` theo kênh + nền tảng (từ v1.2.0, phiếu CN1)

Kênh `github` (và mọi kênh dùng chung cho Windows/Linux/macOS: `winget` chỉ Windows nên không cần) có MỘT `latest`. Khi một nền tảng
tạm dừng phát hành (vd. TsuFiles tạm dừng macOS tới Q1/2027, ADR-0005 của tsufiles), nâng `latest` cho Windows/Linux sẽ khoá bản macOS
mà không có gì để cập nhật. Cách khai:

```json
"github": {
  "latest": "26.11.2501",
  "url": "https://github.com/tsumind-org/<repo>/releases/tag/v26.11.2501",
  "platforms": {
    "windows": { "latest": "26.12.0101" },
    "linux":   { "latest": "26.12.0101" },
    "macos":   { "latest": "26.11.2501", "paused": true, "url": "https://github.com/tsumind-org/<repo>/releases/tag/v26.11.2501" }
  }
}
```

- Tên nền tảng cố định: `windows`, `linux`, `macos`, `android`, `ios`, `web`. App biết nền tảng của mình lúc dựng.
- **Hiện trạng máy chủ (09/12/2026)**: bộ ký bản kê của tsumind đã kiểm `platforms` nhưng API nâng (mục 2.1.3) chỉ nhận cấp KÊNH, bản kê
  CHƯA phát `platforms`. Tới khi tsumind có API nâng theo nền tảng: pipeline nâng cấp kênh, nền tảng tạm dừng thì KHÔNG nâng kênh đó (giữ
  chốt chặn); app vẫn `MUST` đọc `platforms` nếu có.
- App (bản có cổng từ v1.2.0) đọc `platforms.<nền tảng>` nếu có; không có ⇒ dùng `latest` của kênh. `url` cấp nền tảng (nếu có) thay `url`
  của kênh cho nút **Cập nhật ngay**.
- **Tương thích ngược (`MUST`):** bản đã phát hành chỉ đọc `latest` cấp kênh. Khi có `platforms`, `latest` cấp kênh `MUST` bằng phiên bản
  **NHỎ NHẤT** trong mọi `platforms.*.latest` (kể cả nền tảng `paused`) - bản cũ không bao giờ bị khoá vì một nền tảng khác ra bản. Pipeline ký
  bản kê kiểm điều này, sai ⇒ không ký.
- `paused: true`: pipeline KHÔNG nâng `latest` của nền tảng đó; bỏ `paused` khi nền tảng có bản mới đã đo tải được (mục 2.1).
- (Lịch sử - không còn máy chủ sản phẩm nhận lượt gọi từ v2.0.0) Máy chủ: header `X-Tsu-App: <ma-san-pham>/<phiên bản>/<kênh>[/<nền tảng>]` - phần nền tảng tuỳ chọn; có ⇒ so với `platforms.<nền tảng>`,
  không có ⇒ so với `latest` cấp kênh. Nền tảng lạ ⇒ `400`.

### 2.1.2. Công cụ nâng `latest` qua API (`MUST`, từ v2.5.0, phiếu KN-0046)

Áp cho mọi script/workflow gọi `POST .../api/versions/raise/...` của tsumind.com (mẫu: `tsudisk` `packaging/tools/raise-latest.mjs`,
tsutmylink `packaging/tools/nang_ban_ke.py`).

1. **KHÔNG theo chuyển hướng HTTP** (`MUST`): Python `urllib` - `HTTPRedirectHandler` riêng có `redirect_request` trả `None`; Node `fetch` -
   `redirect: 'error'` (hoặc `'manual'` rồi coi 3xx là lỗi). Trả 3xx ⇒ job ĐỎ. Lý do: thư viện HTTP chép nguyên header xác thực TỰ ĐẶT
   (`x-...-token`) sang `Location` (Node `fetch` chỉ bỏ `Authorization`/`Cookie` khi đổi máy chủ; Python `urllib` không bỏ cả `Authorization`).
2. **Hiểu đúng 409**: máy chủ chỉ trả 409 `version_not_newer` khi bản gửi NHỎ HƠN `latest` hiện có. Gửi lại ĐÚNG bản ⇒ 200, ghi thêm một
   dòng `TrustAuditLog` và ký lại bản kê - "chạy lại an toàn" nhưng có tác dụng phụ. Chú thích mã `MUST NOT` ghi "gửi lại cùng bản ⇒ 409".
3. **Bỏ qua khi đã đủ** (`SHOULD`): đọc `versions.json` công khai trước; `latest` của kênh (và nền tảng, mục 2.1.1) >= bản định nâng ⇒ bỏ
   qua, in `bỏ qua: bản kê đang ở <x>`. `SHOULD` xác minh chữ ký bản kê (mục 2.1) trước khi tin để bỏ qua; đọc hoặc xác minh lỗi ⇒ vẫn gọi API (máy chủ là trọng tài).
4. **Thời điểm**: Release do `release.yml` tạo ở dạng NHÁP thì `MUST NOT` nâng trong `release.yml` (trang nháp 404 ⇒ máy chủ đo URL tải trả
   `download_unverified`). Dùng workflow riêng `on: release: types: [published]` + lịch bù (vd. 6 giờ) + `workflow_dispatch`, giữ chốt chặn
   theo kênh ở mục 2.1.
5. Khoá gọi API là Environment secret của repo (tầng 0, ADR-0003); nạp không in: `gh secret set -f <tệp KEY=VALUE> --env <env>` (tên secret lấy từ khoá trong tệp).

### 2.1.3. Nâng `latest` bằng CI (`MUST` mọi repo có `app-integrity.json`, từ v2.7.0, phiếu KN-0050)

Thao tác lặp mỗi bản phát hành mà không có bước tự động thì sẽ bị quên - và quên nâng là lỗ hổng IM LẶNG (bản cũ không bao giờ bị khoá).

1. **Environment GitHub riêng tên `versions`** chỉ chứa secret **`TSU_VERSIONS_TOKEN`** - bí mật **RIÊNG của sản phẩm**, máy chủ tsumind
   chỉ giữ băm kèm danh sách kênh được nâng (từ v2.10.0, HD-0210; bí mật của sản phẩm này dùng cho sản phẩm khác ⇒ 401, kênh ngoài danh sách
   ⇒ 403). `MUST NOT` dùng bí mật chung cũ `VERSIONS_RAISE_TOKEN` của máy chủ cho repo nào; chính sách triển khai = nhánh `main` + thẻ `v*`, không người duyệt (chạy tự động). `MUST NOT` đặt token này vào `release`/
   `production` (cô lập với khoá ký updater mục 2.7.1 và token deploy: lộ một bí mật không kéo theo cái khác). Chính sách thẻ `v*` chỉ cô lập
   được khi repo có **ruleset thẻ đang bật** chặn tạo/sửa/xoá `v*` trừ tài khoản máy (không có ⇒ người ghi repo đẩy thẻ trỏ commit nhánh phụ
   có workflow bị sửa là đọc được token); `dat-versions-env.sh --kiem` TRƯỢT khi thiếu ruleset, thừa chính sách hay thừa secret.
2. **Script dùng chung** `.standards/scripts/nang-ban-ke.py` (đồng bộ từ bộ quy ước, không chép riêng): đọc `app-integrity.json`, thoả
   mục 2.1.2 (không theo chuyển hướng, bỏ qua khi bản kê đã đủ, 409 đúng nghĩa), chốt chặn theo kênh: `github` = Release đã xuất bản (không
   nháp/pre-release), `url` `releases/tag/v<V>`; `scoop` CHỈ khi `tsumind-org/scoop-bucket` có đúng bản và `url` tệp
   `releases/download/v<V>/<asset>`; `winget` CHỈ khi manifest đã gộp vào `microsoft/winget-pkgs`; kênh cửa hàng (`play`, `msstore`, ...)
   bỏ qua - pipeline của kênh đó tự xác nhận đã duyệt (API cửa hàng) rồi mới gọi API nâng. Không in token (mọi dòng qua bộ che).
3. **Hai workflow** (mẫu [`templates/versions-raise/`](../templates/versions-raise/README.md)):
   - Job `nang-latest` cuối `release.yml` (`environment: versions`, `permissions: contents: read, issues: write`): chạy SAU job xuất bản
     Release (không phải job tạo nháp - mục 2.1.2 điểm 4), bỏ qua pre-release, bước nâng `continue-on-error` + mở Issue khi lỗi (không làm
     đỏ việc xuất bản). Cần job này vì Release do `GITHUB_TOKEN` xuất bản KHÔNG kích hoạt sự kiện `release` cho workflow khác.
   - `kenh-phat-hanh.yml`: `release: published` + lịch 6 giờ + `workflow_dispatch`, `--channel tu-dong` - bù lượt lỗi và nâng `scoop`/`winget`
     khi bucket/winget-pkgs có bản sau. Chạy lại bao nhiêu lần cũng an toàn.
4. **Khai** trong `app-integrity.json` (mục 8.1): `"version_raise": {"environment": "versions", "workflow": ".github/workflows/kenh-phat-hanh.yml"}`
   + `"winget": "<mã winget>"` khi `channels` có `winget`, `"scoop": {"manifest": "<tên>", "asset": "<tệp có {version}>"}` khi có `scoop`,
   `"repo"` khi khác repo chạy workflow. Không nâng qua CI (vd. chỉ cửa hàng tự quản phiên bản) ⇒ `{"na": "<lý do>"}`.
5. **Thiết lập một lần mỗi repo do phiên điều phối** (không phải lệnh rời cho chủ dự án gõ):
   `<bộ quy ước>/scripts/dat-versions-env.sh --chi-moi-truong tsumind-org/<repo>` tạo Environment + hai chính sách (không đặt secret;
   mã 1 kèm "chưa có secret" ở bước này là bình thường);
   rồi gửi phiếu cho website chính `tsumind-org/tsumind` (mã sản phẩm, repo, kênh) - phiên đó cấp bí mật riêng bằng `scripts/bi-mat-nang-ban-ke.sh
   --dat <sp> <repo> <kênh,...>` (sinh, đặt secret repo qua stdin TRƯỚC rồi mới đăng ký băm ở máy chủ - mục máy chủ có hiệu lực thì bí mật chung thôi nâng được sản phẩm đó; `--xoay` khi cần xoay); cuối cùng `--kiem` (chỉ
   đọc, kiểm CHỈ bằng tên) ĐẠT. Script từ chối `VERSIONS_RAISE_TOKEN` chung; tự đặt chỉ với `TSU_VERSIONS_TOKEN`/`VERSIONS_RAISE_SECRET`
   từ tệp riêng sản phẩm `~/.config/tsumind/versions-raise-<sp>.env`. Repo mới cần kênh tự nâng ⇒ phiếu cho tsumind.
6. **Kiểm sau phát hành** (`MUST`): GET `https://tsumind.com/.well-known/tsudev/versions.json` (công khai) thấy `latest` kênh `github` =
   bản vừa xuất bản (tóm tắt job hoặc tay); chưa thấy sau 6 giờ ⇒ đọc Issue/lượt `Kenh phat hanh`.
7. **Cổng 5e** (`check-standards.sh`): có `app-integrity.json` ⇒ `version_raise` đúng khuôn, workflow có thật, có job `environment:
   versions` và gọi `nang-ban-ke.py`/`/api/versions/raise/`; tệp gọi API nâng không gửi `releases/latest`. LƯU Ý tới hết 31/12/2026,
   **TRƯỢT từ 01/01/2027**.

### 2.2. Kiểm bản kê trong app + modal khoá

- Kiểm khi mở app, khi quay lại sau ≥ 30 phút ở nền, và mỗi 6 giờ khi đang chạy; thời hạn 5 giây; lỗi mạng ⇒ dùng bản
  kê đã đệm (còn hạn chữ ký), không chặn.
- Bản kê (đệm hoặc mới) cho biết có bản mới hơn trên kênh của mình ⇒ hiện **modal khoá**:
  - **Chỉ khoá vùng giao diện của chính sản phẩm** (`MUST`, v2.8.0, HD-0202): bẫy focus trong sản phẩm, chặn thao tác với cửa sổ/màn
    của sản phẩm, đọc được bằng trình đọc màn hình, đúng Sáng/Tối/cỡ chữ/tương phản cao (`ACCESSIBILITY.md`). KHÔNG hiện hay che khuất phần
    mềm khác: desktop dùng cửa sổ cỡ vừa giữa màn hình, KHÔNG phóng to toàn màn, KHÔNG luôn-trên-cùng (`Topmost`/always-on-top) so với cửa sổ
    ứng dụng khác, không chặn chuyển cửa sổ; di động dùng màn/sheet trong app, không overlay hệ thống đè lên app khác; web chỉ phủ trang
    của mình. Cũng áp cho thẻ báo "có bản mới", toast và thẻ báo cập nhật engine: không luôn-trên-cùng.
  - **KHÔNG ngăn người dùng đóng hoặc ẩn sản phẩm** (`MUST`): thu nhỏ được; nút X/Alt+F4/Quay lại chỉ ẨN modal vào khay/nền (mở lại từ khay
    hoặc lần chạy thứ hai), "Thoát" ở khay đóng hẳn; hệ điều hành tắt máy/đóng app thì đóng thật. Phần "khoá" là: bản cũ không dùng được
    chức năng cho tới khi cập nhật (dừng dịch vụ nền, ẩn cửa sổ khác của sản phẩm), không phải giữ người dùng trong sản phẩm.
  - Hai nút, không thêm: **Cập nhật ngay** (Play: In-App Updates `IMMEDIATE`; App Store/Microsoft Store: mở trang
    sản phẩm; GitHub/winget/Scoop: cập nhật một chạm mục 2.7; APT/RPM: một lệnh sao chép được; web/PWA: tải lại sau khi service worker nhận bản mới)
    và **Xuất dữ liệu** (`LOCAL_SYNC.md` mục 9).
  - Nội dung nguyên văn (`{mới}`, `{cũ}` là chuỗi phiên bản):

    | | vi (bắt buộc) | en (chỉ khi có Phase thêm ngôn ngữ, ADR-0021) |
    | --- | --- | --- |
    | Tiêu đề | Cần cập nhật ứng dụng | Update required |
    | Thân | Đã có phiên bản {mới}. Để bảo vệ an toàn cho bạn và hệ thống, phiên bản {cũ} không còn được sử dụng. Vui lòng cập nhật lên phiên bản mới nhất. | Version {mới} is available. To keep you and the system safe, version {cũ} can no longer be used. Please update to the latest version. |
    | Nút chính | Cập nhật ngay | Update now |
    | Nút phụ | Xuất dữ liệu | Export data |

- **Không có mạng**: app chạy đủ tính năng (ADR-0008); không biết có bản mới thì không khoá. Bản kê đệm còn hạn chữ ký vẫn áp dụng.
- Web/PWA: luôn phục vụ bản mới nhất; service worker phát hiện bản mới ⇒ cùng modal (nút chính = tải lại).
- Mọi trò chơi/app `MUST` kiểm bản kê (E1: một GET, không gửi dữ liệu người dùng).

### 2.3. Modal "Phiên bản không chính thức"

Hiện khi kiểm chữ ký của chính gói cài đặt thất bại ở nền tảng có cơ chế cục bộ (Authenticode/`PackageManager` chữ ký APK khác khoá ghim; v2.0.0: không còn chứng thực máy chủ). Hai nút: **Tải bản chính
thức** (mở trang tải trên tsumind.com) và **Xuất dữ liệu**.

| | vi | en |
| --- | --- | --- |
| Tiêu đề | Phiên bản không chính thức | Unofficial version |
| Thân | Ứng dụng này đã bị sửa đổi hoặc không được tải từ nguồn chính thức nên không thể kết nối với hệ thống TsuMIND. Hãy tải bản chính thức tại tsumind.com. | This app has been modified or was not downloaded from an official source, so it cannot connect to TsuMIND. Please download the official version from tsumind.com. |
| Nút chính | Tải bản chính thức | Download official version |
| Nút phụ | Xuất dữ liệu | Export data |

### 2.4. Bản đã phát hành TRƯỚC khi có cổng (không hứa điều không làm được)

Bản đã cài không có mã kiểm bản kê thì không thể tự hiện modal. Thứ tự biện pháp:

1. App có gọi API của hệ ⇒ máy chủ trả `426` (mục 2.1) - bản cũ hiện lỗi chung của nó; ghi chú phát hành + website nói rõ cách cập nhật.
2. Kênh tự nâng cấp (Play, Microsoft Store, winget/Scoop/APT/Homebrew khi người dùng chạy lệnh nâng cấp): đảm bảo bản mới có trên kênh.
3. Không gọi API, không kênh tự nâng ⇒ thông báo ở website sản phẩm, ghi chú phát hành và trang Release. Không ghi trong tài liệu/website rằng
   "bản cũ sẽ tự thông báo".

### 2.5. Chuyển tiếp sản phẩm có cơ chế riêng

Sản phẩm đã có cơ chế riêng nhẹ hơn chuẩn (vd. TsuFiles `files.tsumind.com/phien-ban.json` chỉ khoá dưới `toiThieu`, thẻ nhắc có "Để sau"):

- `MUST` giữ đường cũ phục vụ được cho bản đã cài (không 404, không đổi định dạng) tới khi Phase TM11 gỡ tài nguyên cũ; nâng `toiThieu`
  của đường cũ cùng lúc với bản kê chung.
- **Bản phát hành kế tiếp** `MUST` đọc bản kê chung và hiện modal khoá theo mục 2.2 + 2.1.1. Không có ân hạn: Q-I1 "khoá ngay" giữ nguyên
  (phiếu CN1 hỏi lại 27/11; chủ dự án ủy quyền chọn 02/12 - chọn giữ, chỉ thêm điều kiện theo nền tảng).

### 2.6. Huy hiệu "bản cũ" - chấm than vàng/đỏ (`MUST`, từ v2.1.0, phiếu `20261203-HD9`)

Chủ dự án chốt 03/12/2026 (qua tsuguard): app chưa lên bản mới nhất **MUST** mang huy hiệu dấu chấm than ở góc dưới phải biểu tượng của
chính nó, thống nhất toàn hệ, dùng ĐÚNG bộ biểu tượng chung [`templates/update-badge/`](../templates/update-badge/README.md) (bóng kính 3D,
gradient). Huy hiệu là **chỉ báo**, KHÔNG thay modal khoá mục 2.2: mở app vẫn hiện modal.

**Mức** (tính từ bản kê đã kiểm chữ ký - mục 2.1, 2.1.1; `k` = số bản phát hành mới hơn bản đang chạy trên kênh + nền tảng của app):

| `k` | Huy hiệu | Nhãn trợ năng bắt buộc (tooltip / `aria-label` / `contentDescription`) |
| --- | --- | --- |
| 0 | không | - |
| 1 | `warning` vàng | vi: `Có phiên bản mới - cần cập nhật` · en: `Update available - please update` |
| ≥ 2 | `critical` đỏ | vi: `Đã cũ nhiều phiên bản - cần cập nhật ngay` · en: `Several versions behind - update now` |

**Đếm `k` - trường `recent` của bản kê** (thêm, không đổi `v`; TRƯỚC khi ký bản kê đầu tiên có `recent`, repo bản kê kiểm
mọi app đã phát hành có cổng không từ chối trường lạ - từ chối ⇒ chờ các app đó ra bản đọc được rồi mới thêm):

```json
"github": {
  "latest": "26.12.1501",
  "recent": ["26.12.1501", "26.12.0101", "26.11.2501"],
  "url": "https://github.com/tsumind-org/<repo>/releases/tag/v26.12.1501",
  "platforms": { "windows": { "latest": "26.12.1501", "recent": ["26.12.1501", "26.12.0101", "26.11.2501"] } }
}
```

- `recent` (ở kênh hoặc `platforms.<nền tảng>`) = các phiên bản **đã tải được thật** trên đúng kênh/nền tảng đó (chốt chặn mục 2.1), giảm
  dần, không trùng, `recent[0]` == `latest` cùng cấp, tối đa 10 mục. Pipeline ký bản kê kiểm các điều này, sai ⇒ không ký. Có `platforms`:
  `recent` cấp kênh chỉ gồm phiên bản ≤ `latest` cấp kênh (giữ tương thích ngược mục 2.1.1).
- App đọc `platforms.<nền tảng>.recent` nếu có, không có ⇒ `recent` cấp kênh. `k` = số phần tử của `recent` lớn hơn bản đang chạy (so theo
  [`VERSIONING.md`](VERSIONING.md) mục 2).
- Không có `recent` (bản kê chưa nâng cấp) mà bản đang chạy < `latest` ⇒ `k` = 1 (vàng): không đoán số bản bằng hiệu số phiên bản (khuôn
  `YY.M.DDNN` là ngày, không phải số thứ tự).
- Bản kê không đọc được/hết hạn/không có bản kê đệm ⇒ không huy hiệu (không biết thì không báo - giống mục 2.2 "không mạng").
- KHÔNG thêm lượt mạng: dùng đúng lượt kiểm mục 2.2 (khi mở, quay lại sau ≥ 30 phút, mỗi 6 giờ) + bản kê đã đệm (E1, ADR-0008).

**Nơi hiện (`MUST` ở mọi nơi app tự vẽ được biểu tượng):**

| Nền tảng | Nơi | Cách |
| --- | --- | --- |
| Windows | biểu tượng khay | đổi sang biểu tượng đã ghép (`ghep-huy-hieu.mjs`), tooltip = nhãn trợ năng |
| Windows | nút thanh tác vụ | `ITaskbarList3::SetOverlayIcon` với `ico/badge-update-<mức>.ico` + chuỗi mô tả = nhãn trợ năng (Tauri: xem ngoại lệ dưới) |
| mọi nền tảng | trong app (đầu trang / hộp Giới thiệu / cạnh số phiên bản) | biểu tượng đã ghép hoặc huy hiệu đặt góc dưới phải logo |
| mọi nền tảng | thông báo hệ điều hành (nếu app gửi) | ảnh lớn = biểu tượng đã ghép |
| Android | thông báo | biểu tượng nhỏ thanh trạng thái phải đơn sắc ⇒ huy hiệu ở **ảnh lớn** (`setLargeIcon`) |
| Web/PWA (chỉ khi có service worker đệm trang - v2.2.0) | favicon + `navigator.setAppBadge()` (nếu trình duyệt hỗ trợ) | favicon đã ghép; `setAppBadge` chỉ là chấm phụ, không thay favicon. Website không service worker luôn phục vụ bản mới nhất ⇒ không bao giờ "cũ" ⇒ không áp (phiếu HD9R tsumind) |

- **Ngoại lệ (ghi rõ, không phải lỗi):** biểu tượng launcher Android / Start menu / lối tắt màn hình nền / Dock là tĩnh, app không đổi được
  lúc chạy ⇒ không áp. Sản phẩm không có giao diện (CLI thuần) ⇒ in một dòng cảnh báo cùng nhãn trợ năng khi chạy, khai `badge.na`.
- **Ngoại lệ Tauri (v2.1.1, phiếu KN-0001):** `WebviewWindow::set_overlay_icon` không nhận chuỗi mô tả của `SetOverlayIcon` ⇒ nhãn trợ
  năng đặt ở **tiêu đề cửa sổ** (và tooltip khay); ghi lý do trong ADR/tài liệu của repo. Không gọi thẳng COM chỉ để thêm chuỗi mô tả.
- App chạy nền (khay, dịch vụ) **SHOULD NOT** tự bật cửa sổ chỉ để báo cập nhật; MAY gửi **một** thông báo hệ điều hành cho mỗi phiên bản
  mới (không lặp). Modal khoá hiện khi người dùng mở app (mục 2.2).
- Chế độ tương phản cao (Windows High Contrast / CSS `forced-colors`) ⇒ dùng bản `-hc`. Huy hiệu ≤ 24 px ⇒ bản `-small` (công cụ ghép tự
  chọn). Gỡ huy hiệu ngay khi bản kê cho `k` = 0 (sau cập nhật).
- Test (`MUST`, khai ở `app-integrity.json` `update_gate.badge.test` - mục 8.1): ba ca bản kê giả có chữ ký thử ⇒ `k` = 0 không huy hiệu,
  `k` = 1 vàng, `k` ≥ 2 đỏ; thêm ca thiếu `recent` ⇒ vàng.

### 2.7. Cập nhật một chạm (`MUST`, từ v2.2.0, phiếu NB1 D-NB2, Phase CN2)

Chủ dự án chốt 02/12/2026 (D-NB2): bấm **Cập nhật ngay** (modal khoá mục 2.2, hộp Giới thiệu, thông báo) ⇒ app **tự** tải, kiểm, cài và mở
lại - người dùng không phải làm thêm bước nào. Vị trí cài đặt + dữ liệu theo [`INSTALL_LOCATIONS.md`](INSTALL_LOCATIONS.md).

**Luồng chuẩn (trong chính modal, không mở cửa sổ khác):**

1. Thanh tiến trình tải: phần trăm + dung lượng; nút **Huỷ** quay về modal (modal khoá vẫn khoá).
2. Kiểm theo thứ tự, sai bước nào dừng ngay, xoá tệp tạm: gói khớp **nguồn đã ký** (khoá updater ghim trong app, `DISTRIBUTION_TRUST.md`
   mục 2 điểm 5) - Tauri: chữ ký của `tauri-plugin-updater` trên chính gói; kênh khác: **mô tả gói có chữ ký** (mục 2.7.1) ⇒ kích thước +
   SHA-256 tệp tải về trùng mô tả gói ⇒ phiên bản trong gói **lớn hơn** bản đang chạy (chống hạ cấp, `VERSIONING.md` mục 2). Bản kê
   (mục 2.1) chỉ cho biết `latest`, KHÔNG có trường băm - không "kiểm SHA-256 với bản kê".
3. Cài ngầm vào đúng thư mục chương trình theo người dùng (không UAC, không cửa sổ trình cài đặt, không chạm dữ liệu người dùng).
4. Tự khởi động lại; mở lại đúng màn hình/tài liệu trước khi cập nhật (lưu trạng thái trước khi thoát). Dữ liệu đang sửa dở `MUST` được
   lưu hoặc hỏi lưu TRƯỚC bước 3.
5. Lỗi (mạng, kiểm sai, hết chỗ, tệp bị khoá) ⇒ thông báo ngắn một câu + nút **Thử lại** + liên kết **Tải thủ công** (trang Release/cửa
   hàng); bản đang chạy giữ nguyên, chạy được (cài nguyên tử hoặc có bản lùi).

`MUST NOT` ở luồng chuẩn: mở trình duyệt, chạy trình cài đặt có giao diện, gây hộp thoại UAC/sudo/mật khẩu, yêu cầu gỡ bản cũ, tải từ URL
không có trong bản kê. Tải chỉ qua E1/E2 (ADR-0008): không gửi dữ liệu người dùng, không định danh thiết bị.

**Theo kênh/nền tảng** (cách làm đúng; giới hạn của nền tảng ghi rõ - không phải lỗi của app):

| Kênh | Cách cài ngầm | Giới hạn nền tảng (được phép) |
| --- | --- | --- |
| Windows - GitHub Release (Tauri) | `tauri-plugin-updater` + gói NSIS `installMode: "currentUser"`, updater `windows.installMode: "quiet"` | - |
| Windows - GitHub Release (.NET, Flutter, Rust khác) | Velopack (cài theo người dùng vào `%LOCALAPPDATA%`, cập nhật delta, tự khởi động lại); Velopack KHÔNG tự có chữ ký gói khi thiếu Authenticode ⇒ app kiểm mô tả gói ký (mục 2.7.1) TRƯỚC khi giao gói cho Velopack | Không Authenticode (chi phí 0) ⇒ SmartScreen có thể cảnh báo lần cài đầu - không ảnh hưởng cập nhật ngầm |
| Windows - MSIX / Microsoft Store | API cập nhật gói của Store (`StoreContext.TrySilentDownloadAndInstallStorePackageUpdatesAsync`) | Store có thể hiện xác nhận riêng |
| Windows - winget / Scoop | gọi ngầm `winget upgrade --id <id> --silent --accept-package-agreements --accept-source-agreements` / `scoop update <app>` rồi khởi động lại; `MUST NOT` tự ghi đè tệp do trình quản lý gói quản lý | winget cần bản trên kho winget đã duyệt (có thể trễ bản kê) ⇒ hiện "đang chờ kho winget" thay vì lỗi |
| Android - GitHub/APK | `PackageInstaller` phiên cài đặt, cùng chữ ký | Android bắt buộc một xác nhận của hệ điều hành |
| Android - Google Play | In-App Updates `IMMEDIATE` | Màn hình của Google |
| Linux - AppImage ⏸ | tải sang tệp tạm cùng thư mục, kiểm, `rename` nguyên tử, chạy lại | - |
| Linux - APT/RPM ⏸ | hiện **một** lệnh sao chép được (`sudo apt upgrade <gói>`) | Không có quyền root ngầm |
| macOS / iOS - App Store ⏸ | mở trang sản phẩm trên cửa hàng | Apple không cho cài ngầm |
| Web/PWA | service worker `skipWaiting` + `clients.claim` rồi tải lại trang | - |

⏸ = nền tảng đang dừng theo ADR-0009 (ghi sẵn để không phải soạn lại khi mở).

- **Đúng bản cho thiết bị** (chỉ đạo 09/12/2026): app chọn gói theo hệ điều hành + kiến trúc **đang chạy** (lấy từ runtime, vd.
  `RuntimeInformation.OSArchitecture`, `Platform`/`SysInfo` của Dart, `std::env::consts::ARCH`), không hỏi người dùng; thiếu gói cho kiến
  trúc đó ⇒ lỗi rõ + **Tải thủ công**, `MUST NOT` cài gói kiến trúc khác.
- **Android đổi `applicationId`** (vd. `com.tsudev.<x>` → `com.tsumind.<x>`, Lotus Share PLAN TM7b làm mẫu): hệ điều hành coi là app khác nên
  không "cập nhật" được. Bản **cầu nối** cuối cùng của ID cũ: (1) modal khoá giải thích một câu; (2) hướng dẫn **xuất sao lưu** (mục I6) trước;
  (3) **kênh APK trực tiếp** (GitHub/website): tải APK ID mới qua luồng chuẩn (kiểm mô tả gói ký + vân tay chứng thư) rồi cài bằng
  `PackageInstaller` (một xác nhận của hệ điều hành; app cần quyền `REQUEST_INSTALL_PACKAGES`, người dùng bật "cài ứng dụng không rõ nguồn" cho app);
  (4) sau khi app mới mở được, hướng dẫn **nhập sao lưu** ở app mới; (5) mở Cài đặt ứng dụng (`ACTION_APPLICATION_DETAILS_SETTINGS`) của ID cũ
  để người dùng gỡ - app `MUST NOT` tự gỡ hay yêu cầu quyền `REQUEST_DELETE_PACKAGES` trước bước 4. Test: bản cầu nối thấy modal, cài app mới,
  dữ liệu nhập lại đủ. **Google Play**: không đổi được `applicationId` của một trang ⇒ trang mới; bản cầu nối trên Play bỏ bước (3) tự tải -
  chỉ mở trang Play của ID mới (`market://details?id=<id mới>`), vì app từ Play tự tải/cài APK ngoài Play trái chính sách Play (Device and
  Network Abuse) và `REQUEST_INSTALL_PACKAGES` là quyền Play hạn chế.
- CLI thuần (không giao diện): lệnh `<app> update` làm cùng luồng (tiến trình trên dòng lệnh); cài qua winget/Scoop ⇒ in đúng lệnh của
  trình quản lý gói thay vì tự ghi đè.
- Ứng dụng nền (khay, dịch vụ) cập nhật khi người dùng bấm, không tự cài lúc đang chạy việc dài (sao lưu, đồng bộ) - hoàn tất việc trước.
- **Test (`MUST`, khai `app-integrity.json` `silent_update` + `update_gate.silent_test` trỏ tệp test - mục 8.1)**: (a) gói hợp lệ ⇒ cài + khởi động lại đúng màn hình; (b) SHA-256
  sai ⇒ dừng, bản cũ chạy được; (c) chữ ký sai ⇒ dừng; (d) phiên bản trong gói ≤ bản đang chạy ⇒ dừng; (e) huỷ giữa chừng ⇒ về modal,
  không tệp tạm sót; (f) (kênh dùng mô tả gói) mô tả gói ký đúng nhưng `version` ≠ `latest` của bản kê ⇒ dừng. Kiểm tay một lần mỗi bản phát hành lớn trên máy Windows thật: không UAC, không cửa sổ trình cài đặt.

### 2.7.1. Mô tả gói có chữ ký (`MUST` cho kênh không có updater tự ký, từ v2.3.0, phiếu KN-0009)

Áp cho mọi kênh tải gói trực tiếp mà công cụ cập nhật không tự kiểm chữ ký gói bằng khoá ghim trong app (Velopack, Flutter, .NET, Rust
ngoài Tauri, AppImage). Mẫu đã chạy: tsutmylink ADR-0011 + `crates/tmylink-core/src/integrity/update.rs`.

- Mỗi Release đính **mô tả gói** `<repo>_<V>_update-<nền tảng>-<kiến trúc>.json` + chữ ký tách `.sig` cùng định dạng chữ ký của bản kê
  (mục 2.1, Ed25519), ký bằng **khoá updater riêng sản phẩm** (Environment secret `production` của repo, chủ dự án tạo; khoá công khai ghim
  trong app lúc dựng). Khoá này KHÔNG phải khoá bản kê, KHÔNG dùng chung giữa sản phẩm.

```json
{ "v": 1, "product": "<ma-san-pham>", "platform": "windows", "arch": "x64", "version": "26.12.0401",
  "asset": "<repo>_26.12.0401_windows-x64-setup.exe", "size": 12345678, "sha256": "<64 ký tự hex>" }
```

- App: bản kê (đã kiểm chữ ký) ⇒ `latest`; URL mô tả gói + URL gói **dựng từ hằng số trong app + `latest` đã kiểm cú pháp**, không lấy từ
  dữ liệu tải về ⇒ kiểm chữ ký mô tả gói ⇒ `product`/`platform`/`arch` khớp bản đang chạy, `version == latest` (chặn phát lại mô tả gói hợp lệ
  của bản CŨ đặt dưới thư mục bản mới = tấn công hạ cấp dù chữ ký đúng) và `version` > bản đang chạy ⇒ `asset` đúng khuôn tên ⇒ tải ⇒ đối
  chiếu `size` (dừng sớm khi vượt) + SHA-256.
- Khoá ghim RỖNG (chưa tạo khoá) ⇒ **fail closed**: chỉ hiện **Tải thủ công**, KHÔNG BAO GIỜ "tạm bỏ qua chữ ký".
- Mạng: chuyển hướng GitHub Release đi qua `release-assets.githubusercontent.com` (đo 04/12/2026) ⇒ khai trong `network-egress.json` (E2).
- **Environment giữ khoá**: mặc định `production`. `production` đã giữ bí mật khác (vd. token deploy website) ⇒ `SHOULD` dùng Environment riêng
  (vd. `release`) chỉ chứa khoá updater, chỉ nhận thẻ `v*`, có người duyệt là chủ dự án; `MUST NOT` mở `production` cho thẻ chỉ để ký. Trước
  khi ký, job `MUST` đối chiếu khoá công khai suy ra từ secret với khoá ghim trong app; lệch ⇒ dừng phát hành.
- Pipeline phát hành sinh mô tả gói từ tệp đã dựng (sau ký Authenticode nếu có), ký trong job khai Environment đó, đính cùng gói;
  đo URL tải được rồi mới nâng `latest` bản kê (mục 2.1).
- Không thêm trường băm vào bản kê `versions.json`: bản kê một tệp cho cả hệ, ký bằng khoá hệ thống; băm gói thuộc từng sản phẩm, ký bằng khoá
  của sản phẩm đó (cô lập: lộ khoá một sản phẩm không giả được gói sản phẩm khác).

## 3. (LỊCH SỬ - bỏ từ v2.0.0, ADR-0008) Chứng thực app và thiết bị

> Không áp dụng cho mã mới. Giữ để gỡ đúng chỗ ở sản phẩm đã có (Key Attestation, Play Integrity, App Attest, DPoP `jkt`).

| Nền tảng | Cơ chế (`MUST` trừ khi ghi khác) | Máy chủ kiểm |
| :-- | :-- | :-- |
| **Android - mọi kênh** (APK GitHub, APT, Play) | **Android Key Attestation**: tạo khoá DPoP P-256 trong AndroidKeyStore (StrongBox nếu có) với `setAttestationChallenge(<nonce máy chủ>)`, gửi chuỗi chứng thư | Chuỗi về gốc chứng thực Google (danh sách gốc ghim theo tài liệu Android, cập nhật khi Google xoay gốc); danh sách thu hồi chứng thực của Google; `attestationChallenge` = nonce (một lần, 60 giây); `attestationApplicationId`: đúng `packageName` + SHA-256 chứng thư ký app của **kênh đó**; `attestationSecurityLevel` ≥ TEE; `verifiedBootState` = Verified, bootloader khoá |
| Android - kênh Play (thêm) | **Play Integrity API** (yêu cầu chuẩn, hạn mức miễn phí) | `appRecognitionVerdict` = `PLAY_RECOGNIZED`, `deviceRecognitionVerdict` có `MEETS_DEVICE_INTEGRITY`, nonce/`requestHash` khớp |
| iOS/iPadOS (sau H1, 02/2027) | **App Attest** (`DCAppAttestService`), khoá gắn với khoá DPoP | Theo tài liệu Apple: chuỗi về gốc App Attest, `appId` = Team ID + Bundle ID, bộ đếm tăng |
| Web/PWA | Không có chứng thực app | Khoá DPoP WebCrypto không xuất được; máy chủ tự quyết (I1), hạn mức chặt hơn |
| Windows/macOS/Linux desktop | Không có chứng thực app phổ dụng | Chỉ nhận bản đã ký (I4); khoá DPoP trong TPM/Keychain/Secret Service khi có; máy chủ tự quyết (I1), hạn mức chặt hơn; `MUST NOT` giả vờ "đã chứng thực" |

- **Gắn kết quả vào khoá**: chứng thực đạt ⇒ máy chủ ghi thumbprint khoá DPoP (`jkt`) với trạng thái `attested` + hạn
  30 ngày; JWS quyền lợi/phiên chỉ cấp cho `jkt` đó (`PRODUCT_POLICY` 7.4). Hết hạn, đổi phiên bản, đổi kênh ⇒ chứng
  thực lại. Không đạt ⇒ `403 untrusted_client`, thu hồi `jkt`, ghi nhật ký kiểm toán (không ghi dữ liệu cá nhân thừa).
- **Tín hiệu phía app** (root/jailbreak, Frida/Xposed, trình gỡ lỗi, giả lập): `MAY` thu bằng mã của chính repo, gửi
  kèm yêu cầu chứng thực như tín hiệu; `MUST NOT` là căn cứ duy nhất (vượt được) và `MUST NOT` làm treo/thoát app.
- Mã chứng thực phía máy chủ dùng chung: một mô-đun ở tsumind.com (Workers) - repo sản phẩm không tự viết lại.

## 4. Máy chủ tệp tĩnh (v2.0.0)

Máy chủ của hệ chỉ phục vụ tệp tĩnh: bản kê `versions.json` + `.sig`, gói cập nhật, website. Không nhận dữ liệu từ app, không nhật ký theo
người dùng; nhật ký truy cập của CDN để mặc định của nền tảng, không ghép với định danh. Khoá ký bản kê chỉ ở chủ dự án,
ngoài máy agent. Phần dưới là LỊCH SỬ (máy chủ sản phẩm v1.x):

### 4.0. (Lịch sử) Máy chủ - phòng thủ chiều sâu

- Giới hạn tần suất theo `jkt` + tài khoản + IP (`CF-Connecting-IP`); phát hiện bất thường (tần suất, mẫu thời gian,
  giá trị phi lý) ⇒ khoá `jkt` tạm thời, báo chủ dự án.
- Nhật ký kiểm toán cho mọi hành động có giá trị (cấp/thu hồi quyền lợi, chứng thực thất bại, `426`, `403`), lưu theo
  hạn ở `PRODUCT_POLICY` 7.7, không chứa nội dung người dùng.
- Nonce chứng thực, `jti` DPoP: một lần, lưu ≤ 5 phút. Đồng hồ máy chủ là chuẩn, không tin `iat` của client quá ±60 giây.
- Bí mật chỉ ở máy chủ: app `MUST NOT` mang khoá API, khoá ký, chuỗi kết nối - kể cả khi đã làm rối mã.

## 5. Làm rối mã và gia cố bản phát hành

### 5.1. Theo nhãn dự án (`PRODUCT_POLICY` 3.7.7)

| Nhãn | Quy định |
| :-- | :-- |
| **OPEN** | **Không** làm rối mã (mã đã công khai; làm rối chỉ tăng báo nhầm antivirus). `MUST` gia cố bản phát hành (mục 5.2 cột "Gia cố") |
| **PRIVATE** | `MUST` gia cố + **làm rối mã mạnh** bằng đúng công cụ ở mục 5.2, cấu hình an toàn với antivirus; `MUST` qua cổng kiểm mục 5.4 trước mọi bản phát hành |

### 5.2. Theo công nghệ

| Công nghệ | Gia cố (mọi dự án) | Làm rối mạnh (PRIVATE) | Cấm |
| :-- | :-- | :-- | :-- |
| JS/TS (web, PWA, mặt trước Tauri/Electron - các trò chơi TsuGameLabs) | Dựng sản phẩm (Vite/esbuild minify), không công khai source map, CSP chặt | `javascript-obfuscator` (BSD-2, ghim phiên bản) chạy SAU khi dựng, cấu hình: `identifierNamesGenerator: 'hexadecimal'`, `stringArray: true`, `stringArrayEncoding: ['rc4']`, `stringArrayThreshold: 0.75`, `stringArrayRotate/Shuffle: true`, `splitStrings: true` (`splitStringsChunkLength: 8`), `controlFlowFlattening: true` (`Threshold: 0.5`, loại trừ vòng lặp khung hình nặng), `deadCodeInjection: true` (`Threshold: 0.2`), `numbersToExpressions: true`, `transformObjectKeys: true`, `simplify: true`. Source map sinh ra giữ RIÊNG ngoài repo | `selfDefending`, `debugProtection`, `debugProtectionInterval`, `domainLock` (làm hỏng app/treo trình duyệt), mọi thứ cần `eval`/`new Function` (vỡ CSP) |
| Rust (lõi, mặt sau Tauri) | `[profile.release]`: `strip = "symbols"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"` (thư viện có biên FFI dựa vào `catch_unwind`: `MUST` `"unwind"`, xem `TESTING_QUALITY.md` mục 5), `debug = false`; `--remap-path-prefix` bỏ đường dẫn máy dựng | Chuỗi nhạy cảm qua `obfstr` (mã hoá lúc biên dịch); tên ký hiệu đã strip | Packer, mã tự giải nén |
| Dart/Flutter | Dựng release AOT; Android R8 `minifyEnabled` + `shrinkResources`, quy tắc ProGuard có test | `flutter build ... --obfuscate --split-debug-info=<ngoài repo>`; R8 full mode (`android.enableR8.fullMode=true`) | Gửi tệp ký hiệu lên dịch vụ crash bên thứ ba |
| .NET (C#) | Trimming, `DebugType=none` cho bản phát hành | **Native AOT** (`PublishAot=true`, `StripSymbols=true`) - không còn IL để dịch ngược; không AOT được ⇒ **Obfuscar** (MIT) đổi tên | ConfuserEx, .NET Reactor, Eazfuscator chế độ ảo hoá (antivirus gắn cờ dày) |
| C/C++ | `-O2 -flto -fvisibility=hidden`, strip; MSVC `/GL /LTCG`, không phát hành PDB | Chuỗi nhạy cảm mã hoá lúc biên dịch | Như trên |
| Python | Không dùng cho bản phát hành PRIVATE (`LANGUAGE_SELECTION`); OPEN theo `DISTRIBUTION_TRUST` mục 3 | - (chuyển sang Rust/.NET) | PyArmor, PyInstaller `--onefile` |

### 5.3. Cấm ở mọi dự án (an toàn với antivirus)

UPX, MPRESS, Themida, VMProtect, Enigma và mọi packer/protector; tải-giải mã-chạy mã lúc chạy; mã tự sửa; chống gỡ lỗi
kiểu thoát/treo/ăn CPU; ẩn tiến trình/cửa sổ; tiêm vào tiến trình khác; tắt/né Windows Defender; tự thêm khởi động cùng
hệ thống khi người dùng chưa chọn (`DISTRIBUTION_TRUST` mục 3).

### 5.4. Cổng kiểm bản PRIVATE đã làm rối (MUST, mỗi bản phát hành)

1. **Không hỏng tính năng**: chạy TOÀN BỘ test + E2E/smoke trên **chính tệp phát hành đã làm rối** (không phải bản dev),
   trên mọi nền tảng phát hành; so hiệu năng khung hình/khởi động với bản chưa làm rối (chậm hơn > 10% ⇒ hạ ngưỡng
   `controlFlowFlattening`/loại trừ hàm nóng).
2. **Không báo nhầm**: quét cục bộ bằng Microsoft Defender (`MpCmdRun.exe -Scan -ScanType 3 -File <tệp>` qua
   `/mnt/c`) và ClamAV; VirusTotal **chỉ tra theo SHA-256, KHÔNG tải tệp lên** (tải lên = chia sẻ tệp với mọi hãng
   bảo mật ⇒ lộ bản PRIVATE). Bị gắn cờ ⇒ dừng phát hành, gỡ kỹ thuật gây cờ; gửi báo nhầm cho Microsoft chỉ khi chủ dự
   án đồng ý.
3. **Bí mật dựng**: tệp ký hiệu/source map/bản đồ đổi tên lưu ở `~/.config/tsudev/keys/<repo>/symbols/<phiên bản>/`
   (chmod 700, ngoài git, sao lưu `age`), không đưa lên dịch vụ nào.
4. Ghi kết quả 3 bước vào ghi chú phát hành nội bộ (`logs/`) của repo.

## 6. Kiểm thử bắt buộc

- Cổng phiên bản: bản kê chữ ký sai ⇒ bỏ; hết hạn ⇒ bỏ; `issued_at` cũ hơn bản đệm ⇒ bỏ; có bản mới ⇒ modal khoá, không
  che màn hình/không luôn-trên-cùng, X chỉ ẩn vào khay, hai nút đúng nguyên văn tiếng Việt; `426` từ máy chủ ⇒ modal khoá; ngoại tuyến + bản đệm cũ ⇒ không chặn; chốt
  chặn theo kênh (bản kê có `latest` mới ở `play` không ảnh hưởng bản `github`); chốt chặn theo nền tảng (nâng `platforms.windows` không
  khoá bản macOS; nền tảng `paused` không bị khoá; thiếu `platforms` ⇒ dùng `latest` của kênh).
- **"Bản cũ thấy yêu cầu cập nhật"** (`MUST`, mỗi bản phát hành): chạy bản vừa dựng với phiên bản giả lập thấp hơn (biến dựng/cờ test)
  trên bản kê test có `latest` cao hơn ⇒ modal khoá hiện, hai nút đúng nguyên văn. Đây là test cổng phát hành mục 8.1.
- Máy chủ: thiếu/sai `X-Tsu-App` ⇒ 400; phiên bản cũ ⇒ 426; chứng thực sai gói/chữ ký/nonce/boot state ⇒ 403 + thu hồi
  `jkt`; giá trị client gửi vượt miền ⇒ 422, không ghi.
- Bản PRIVATE: mục 5.4 chạy trong CI hoặc script phát hành cục bộ (repo private, 0 đồng).

## 7. Triển khai

Phiếu toàn hệ `20261125-INT1`. **Hạn chót mỗi repo = bản phát hành kế tiếp** (phiếu CN1): không phát hành bản mới thiếu cổng.
Pipeline phát hành thêm/nâng mục sản phẩm trong bản kê chỉ SAU KHI đo URL tải được (mục 2.1). Thứ tự: (1) tsumind.com: bản kê có chữ ký + mô-đun chứng thực + `426`/`403`; (2) thư viện
dùng chung: `tsumind_ui` (modal + kiểm bản kê + Key Attestation), `@tsumind/ui` (modal web/PWA), .NET/Rust dùng chung;
(3) từng repo. App iOS dùng App Attest khi có H1.

## 8. Nghiệm thu (DoD từng repo)

- [ ] Kiểm bản kê có chữ ký + modal khoá đúng mục 2, có test.
- [ ] Không tài khoản, không chứng thực gửi máy chủ, không API nhận dữ liệu từ app (ADR-0008); mọi dữ liệu nhận vào kiểm chữ ký/lược đồ (I1).
- [ ] `network-egress.json` + `check-network-egress.sh` đạt; test chế độ máy bay đạt; không SDK bên thứ ba có mạng (I5).
- [ ] OPEN: gia cố mục 5.2. PRIVATE: làm rối mục 5.2 + cổng 5.4 đạt.
- [ ] Bản kê theo nền tảng mục 2.1.1 nếu kênh phục vụ nhiều hệ điều hành; cổng phát hành 8.1 đạt.
- [ ] Huy hiệu "bản cũ" vàng/đỏ mục 2.6 bằng bộ biểu tượng chung, có nhãn trợ năng + test ba mức.
- [ ] Cập nhật một chạm mục 2.7 (không UAC/trình cài/trình duyệt) + test sáu ca (`update_gate.silent_test`); cài theo người dùng vào `TsuMIND`,
      dữ liệu đúng `INSTALL_LOCATIONS.md`; workflow phát hành chạy `check-install-update.sh` (8.1).
- [ ] CI tự nâng `latest` mục 2.1.3: Environment `versions` có `TSU_VERSIONS_TOKEN` (`<bộ quy ước>/scripts/dat-versions-env.sh --kiem` ĐẠT), job `nang-latest` +
      `kenh-phat-hanh.yml`, `version_raise` khai; sau bản phát hành, `versions.json` công khai thấy `latest` = bản vừa xuất bản.

### 8.1. Cổng phát hành (`MUST`, từ v1.2.0 - phiếu CN1)

Không phát hành bản mới trên BẤT KỲ kênh nào khi bản đó chưa có cổng phiên bản (mục 2) và test "bản cũ thấy yêu cầu cập nhật" (mục 6)
chưa đạt. Repo có sản phẩm phát hành khai tệp gốc `app-integrity.json`:

```json
{
  "v": 1,
  "product": "<ma-san-pham trong bản kê>",
  "channels": ["github", "winget", "scoop", "play"],
  "platforms": ["windows", "linux"],
  "update_gate": {
    "since": "<phiên bản đầu tiên có cổng>",
    "test": "<đường dẫn test bản cũ thấy modal>",
    "badge": { "icons": "<thư mục biểu tượng đã ghép huy hiệu>", "test": "<đường dẫn test huy hiệu vàng/đỏ>" },
    "silent_test": "<đường dẫn test 6 ca cập nhật một chạm mục 2.7 (bắt buộc khi silent_update = true)>"
  },
  "legacy_mechanism": "<URL cơ chế riêng còn giữ theo mục 2.5, hoặc null>",
  "version_raise": { "environment": "versions", "workflow": ".github/workflows/kenh-phat-hanh.yml", "winget": "tsumind.<Ten>",
                     "scoop": { "manifest": "<tên>", "asset": "<tên>_{version}_windows-x64-portable.exe" } },
  "install_scope": "per-user",
  "silent_update": true
}
```

`install_scope` + `silent_update` (từ v2.2.0, mục 2.7 + [`INSTALL_LOCATIONS.md`](INSTALL_LOCATIONS.md)): `install_scope` = `"per-user"`
(bắt buộc khi `platforms` có `windows`/`linux`/`macos`) hoặc `"sandbox"` (chỉ Android/iOS/Web) hoặc `"per-machine"` kèm `"admin_required": {"reason", "manifest"}` (ngoại lệ tệp chạy `requireAdministrator`,
[`INSTALL_LOCATIONS.md`](INSTALL_LOCATIONS.md) mục 1A, từ v2.9.0); `silent_update` = `true` (đã có luồng
mục 2.7 + test) hoặc `{"na": "<lý do>"}` khi mọi kênh chỉ cho mở trang cửa hàng/in lệnh (vd. chỉ App Store, chỉ APT). Thiếu/sai ⇒ cổng chặn
phát hành dưới đây TRƯỢT; cổng 5e LƯU Ý tới hết 22/12/2026, TRƯỢT từ 23/12/2026.

**Cổng chặn phát hành** (`MUST`, từ v2.6.0, KN-0049 - chuẩn `MUST` mà cổng chỉ "LƯU Ý" thì repo trôi khỏi chuẩn nhiều tuần không ai biết):
workflow phát hành chạy `.standards/scripts/check-install-update.sh` (đồng bộ từ bộ quy ước) TRƯỚC bước tạo Release/đẩy cửa hàng. Cổng TRƯỢT
khi: thiếu `app-integrity.json` mà repo có workflow phát hành/bộ cài; `install_scope`/`silent_update` sai; `silent_update: true` thiếu
`update_gate.silent_test` có thật; bộ cài Inno/NSIS/WiX/Tauri sai [`INSTALL_LOCATIONS.md`](INSTALL_LOCATIONS.md) mục 3 (không theo người
dùng, ngoài `TsuMIND`, lối tắt ngoài nhóm Start Menu `TsuMIND`, Tauri gói MSI hoặc updater không `quiet`; Tauri gộp `tauri.windows.conf.json`
đè lên `tauri.conf.json` như Tauri; JSON5/TOML chưa đọc được ⇒ TRƯỢT). Ngoài phạm vi đọc của cổng (electron-builder, Velopack, MSIX, bộ cài
tự viết khác): repo tự rà theo `INSTALL_LOCATIONS.md` mục 3, ghi kết quả trong `docs/ARCHITECTURE.md`. `check-standards.sh` 5e chạy cùng
cổng ở mọi PR: LƯU Ý tới hết 22/12/2026, từ 23/12/2026 TRƯỢT (kể cả workflow phát hành chưa gọi cổng).

```yaml
      - name: Cổng cài đặt + cập nhật một chạm (APP_INTEGRITY.md 8.1)
        run: .standards/scripts/check-install-update.sh
```

`version_raise` (từ v2.7.0, mục 2.1.3): CI tự nâng `latest` bản kê; `{"na": "<lý do>"}` khi không nâng qua CI. Cổng 5e LƯU Ý tới hết
31/12/2026, TRƯỢT từ 01/01/2027.

`update_gate.badge` (từ v2.1.0, mục 2.6): `icons` + `test` trỏ tệp/thư mục có thật; sản phẩm không giao diện khai `{"na": "<lý do>"}`.
Cổng 5e báo LƯU Ý khi thiếu (hạn chót = bản phát hành kế tiếp của từng repo).

Workflow phát hành `MUST` chạy test `update_gate.test` (và `update_gate.badge.test`) trước khi tạo Release/đẩy lên cửa hàng. Thư viện, bộ quy ước, gói chỉ chứa
manifest (scoop-bucket, homebrew-tap, linux-packages) không có sản phẩm chạy được ⇒ không cần tệp này.

**Checklist phát hành (một dòng mọi agent phải tự hỏi):** *"Bản cũ mở lên có thấy yêu cầu cập nhật không?"* - không trả lời "có" kèm test ⇒
chưa phát hành.
