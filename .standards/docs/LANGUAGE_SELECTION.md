# CHỌN NGÔN NGỮ VÀ NỀN TẢNG THEO LOẠI PROJECT (v4.7.0)

> **Bắt buộc** với mọi project/tool/phần mềm trong hệ sinh thái TsuMIND, áp dụng
> cho cả lập trình viên và agent AI. Muốn đi ra ngoài bảng này thì theo quy trình
> ngoại lệ ở mục 7, không tự quyết.
>
> Ký hiệu mức độ: `MUST` = bắt buộc, `SHOULD` = nên, `MAY` = tùy chọn.
>
> **v4.6.0** (15/12/2026, bộ quy ước v13.96.0, phiếu KN-0062 từ lotus-share): mục 5.5 điểm 1a - rustls có cả hai provider thì panic lúc chạy.
>
> **v4.5.0** (15/12/2026, bộ quy ước v13.95.0, phiếu KN-0059 từ tsuguard): mục 5.5 MỚI - provider mật mã của rustls (`ring` lỗi thời
> từ 0.23.48) chọn theo dữ liệu đi qua kênh; PowerShell 5 cần UTF-8 có BOM.
>
> **v4.3.0** (10/12/2026, bộ quy ước v13.79.0, phiếu `HD-0151`): mục 5.3 điểm 2 - giao diện không hiện nền tảng đã dừng (thay câu
> "website ghi 'Tạm dừng phát triển'"), `PRODUCT_POLICY.md` 5.1 điểm 4a.
>
> **v4.2.0** (03/12/2026, bộ quy ước v13.10.0, phiếu `KN5`): mục 5.3 điểm 7 - Windows một target `x64`, kiến trúc phụ chỉ chạy tay,
> vòng lập trình Debug x64 (ADR-0009 mục 2.2.1, `TESTING_QUALITY.md` mục 9).
>
> **v4.1.0** (03/12/2026, bộ quy ước v13.7.0, phiếu `KN-tsutmylink`): mục 5.4 MỚI - bẫy lõi Rust + Flutter trên Android (verifier
> TLS của `reqwest`/rustls, tên tham số FFI trùng từ khoá Dart, quyền do plugin tự chèn vào manifest).
>
> **v4.0.0** (02/12/2026, bộ quy ước v12.0.0, ADR-0009, phiếu `UT1`): mục 5.3 viết lại - thứ tự TUYỆT ĐỐI Website → Windows →
> Android; Linux/macOS/iOS **dừng ngay**, chỉ làm khi chủ dự án ấn định thời gian (riêng Lotus Share làm Linux song song).
>
> **v3.0.0** (02/12/2026, bộ quy ước v11.0.0, phiếu `NN1`): mục 5.2 ngôn ngữ mạnh theo định hướng sản phẩm + kiến trúc
> bảo mật từ bản đầu; mục 5.3 thứ tự nền tảng theo giai đoạn (Web/Windows/Android → Linux → macOS/iOS); mục 6, 9 thêm bước.

## Mục lục

- [1. Sáu nguyên tắc](#1-sáu-nguyên-tắc)
- [2. Bảng tra cứu nhanh](#2-bảng-tra-cứu-nhanh)
- [3. Website và ứng dụng web](#3-website-và-ứng-dụng-web)
- [4. Ứng dụng di động](#4-ứng-dụng-di-động)
- [5. Phần mềm desktop và công cụ](#5-phần-mềm-desktop-và-công-cụ)
- [5.2. Ngôn ngữ mạnh và kiến trúc bảo mật](#52-ngôn-ngữ-mạnh-và-kiến-trúc-bảo-mật-theo-định-hướng-sản-phẩm-từ-v300)
- [5.3. Thứ tự nền tảng: Website → Windows → Android](#53-thứ-tự-nền-tảng-website--windows--android-v400-adr-0009)
- [5.4. Lõi Rust + Flutter trên Android: bẫy đã gặp](#54-lõi-rust--flutter-trên-android-bẫy-đã-gặp-v410)
- [6. Quy trình trước khi khởi tạo project](#6-quy-trình-trước-khi-khởi-tạo-project)
- [7. Quy trình ngoại lệ](#7-quy-trình-ngoại-lệ)
- [8. Yêu cầu riêng cho agent AI](#8-yêu-cầu-riêng-cho-agent-ai)
- [9. Checklist tuân thủ](#9-checklist-tuân-thủ)

**Ký hiệu mức ưu tiên trong các bảng:**

| Ký hiệu | Ý nghĩa |
| --- | --- |
| ⭐ | Lựa chọn mặc định. Chọn cái này nếu không có lý do khác |
| ✅ | Được chấp nhận, phù hợp trong ngữ cảnh đã nêu |
| ⚠️ | Chỉ khi có lý do kỹ thuật hoặc nghiệp vụ rõ ràng, `MUST` ghi lý do vào `docs/ARCHITECTURE.md` |
| ⛔ | Không dùng cho loại project này |

---

## 1. Sáu nguyên tắc

1. **Đúng công cụ, đúng việc.** `MUST NOT` chọn ngôn ngữ chỉ vì quen tay. Chọn
   theo đặc tính kỹ thuật của project: hiệu năng, bảo mật, hệ sinh thái thư
   viện, khả năng bảo trì dài hạn.
2. **Nhất quán trong hệ sinh thái.** Project cùng loại `SHOULD` dùng chung stack
   đã chuẩn hóa ở mục 2. Mỗi lần lệch là một lần chi phí học lại cho người sau.
3. **Minh bạch quyết định.** Mọi lựa chọn ngôn ngữ/framework `MUST` được ghi vào
   `docs/ARCHITECTURE.md` (mục "Tech Stack") kèm lý do và các phương án đã cân nhắc.
4. **Ưu tiên khả năng bảo trì.** Project có vòng đời dự kiến trên 3 tháng hoặc
   có từ 2 người tham gia `MUST` dùng ngôn ngữ có hệ thống kiểu rõ ràng
   (TypeScript thay vì JavaScript thuần).
5. **Bảo mật theo mặc định.** Hệ thống xử lý dữ liệu mức D2/D3 theo
   [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 2 `MUST` ưu tiên ngôn ngữ
   và framework có hệ sinh thái bảo mật trưởng thành, thay vì ưu tiên tốc độ
   phát triển ban đầu.
6. **Đọc được bởi cả người và máy.** Cấu trúc project, tên biến, comment và tài
   liệu `MUST` viết sao cho cả lập trình viên lẫn agent AI hiểu ngay, không phải
   suy đoán ngữ cảnh ẩn nằm ngoài file.

**Ràng buộc bắt buộc thứ bảy:** mọi lựa chọn `MUST` chạy được trong hạn mức 0
đồng theo [`FREE_TIER_STACK.md`](FREE_TIER_STACK.md). Một stack tuyệt vời nhưng
chỉ chạy được trên hạ tầng trả phí là stack sai cho hệ sinh thái này.

---

## 2. Bảng tra cứu nhanh

### 2.1. Website và ứng dụng web

| Thành phần | Ngôn ngữ / Framework | Mức | Ghi chú |
| --- | --- | --- | --- |
| Frontend | TypeScript + React / Next.js | ⭐ | Mặc định cho mọi frontend mới |
| Frontend | TypeScript + Vue.js | ✅ | Khi đội đã có kinh nghiệm Vue |
| Frontend | JavaScript thuần | ⚠️ | Chỉ cho trang tĩnh hoặc trang giới thiệu nhỏ. `MUST` chuyển sang TypeScript khi project mở rộng |
| Backend - AI/dữ liệu | Python (FastAPI) | ⭐ | Web có tích hợp AI, học máy, xử lý dữ liệu |
| Backend - AI/dữ liệu | Python (Django) | ✅ | Khi cần sẵn trang quản trị và ORM mạnh |
| Backend - doanh nghiệp/tài chính | Java (Spring Boot) | ⭐ | Hệ thống cần độ tin cậy và kiểm soát lỗi tại thời điểm biên dịch |
| Backend - doanh nghiệp/tài chính | C# (.NET) | ✅ | Tương đương Java; ưu tiên nếu đã ở hệ sinh thái Microsoft |
| Backend - nội dung/bán hàng vừa và nhỏ | PHP (Laravel) | ✅ | Blog, tin tức, thương mại điện tử quy mô vừa |
| Backend - nội dung/bán hàng vừa và nhỏ | WordPress (PHP) | ⚠️ | Chỉ khi cần CMS dựng nhanh, ít tùy biến logic. `MUST` có kế hoạch vá bảo mật định kỳ - đây là nền tảng bị tấn công nhiều nhất |
| Backend - hiệu năng cao/thời gian thực | Go | ✅ | API tốc độ cao, dịch vụ nhỏ, WebSocket |
| Backend - hiệu năng cao/thời gian thực | Node.js (TypeScript) | ✅ | Khi muốn dùng chung kiểu dữ liệu với frontend |
| Hàm biên (edge function) | TypeScript trên Cloudflare Workers | ⭐ | Mặc định cho API nhẹ. Xem `FREE_TIER_STACK.md` |

### 2.2. Ứng dụng di động

| Thành phần | Ngôn ngữ / Framework | Mức | Ghi chú |
| --- | --- | --- | --- |
| iOS gốc | Swift | ⭐ | Khi cần hiệu năng và trải nghiệm nền tảng tối đa |
| Android gốc | Kotlin | ⭐ | Ngôn ngữ được Google khuyến nghị chính thức |
| Android gốc | Java | ⚠️ | Chỉ khi bảo trì mã cũ. `MUST NOT` dùng cho project mới |
| Đa nền tảng | Dart (Flutter) | ⭐ | Mặc định cho đa nền tảng, một mã nguồn, hiệu năng gần với gốc |
| Đa nền tảng | TypeScript (React Native) | ✅ | Khi đội đã mạnh về Web/React |

### 2.3. Desktop và công cụ

| Thành phần | Ngôn ngữ / Framework | Mức | Ghi chú |
| --- | --- | --- | --- |
| Ứng dụng Windows/doanh nghiệp | C# (.NET MAUI / WPF) | ⭐ | Tối ưu cho hệ sinh thái Windows |
| Đồ họa, kỹ thuật, game engine | C++ | ⭐ | Cần truy cập phần cứng trực tiếp, hiệu năng tối đa |
| Đồ họa, kỹ thuật, game engine | Rust | ⭐ | Thay C++ khi an toàn bộ nhớ là yêu cầu quan trọng |
| Công cụ tiện ích, tự động hóa | Python | ⭐ | Script nhanh, hệ sinh thái thư viện lớn |
| Desktop đa nền tảng | TypeScript (Electron) | ✅ | Khi cần tái dùng kỹ năng và mã Web |
| Desktop đa nền tảng | TypeScript (Tauri) | ✅ | Khi Electron quá nặng - bản build nhỏ hơn nhiều, lõi Rust |
| Desktop đa nền tảng | Dart (Flutter Desktop) | ✅ | Khi đã dùng Flutter cho di động và muốn dùng chung mã |

---

## 3. Website và ứng dụng web

**Frontend.** TypeScript là mặc định bắt buộc cho mọi frontend từ mức trung bình
trở lên. JavaScript thuần chỉ chấp nhận cho trang tĩnh đơn giản. Chọn framework:

- **React** khi cần hệ sinh thái lớn nhất và nhiều người biết làm.
- **Next.js** khi cần dựng sẵn ở máy chủ (SSR) hoặc SEO tốt.
- **Vue.js** khi đội đã quen, hoặc cần đường học ngắn hơn.

**Backend.** Chọn theo bản chất nghiệp vụ, không theo sở thích:

- **Python (FastAPI/Django)** khi backend cần tích hợp AI/học máy, xử lý dữ liệu
  lớn, hoặc cần đi nhanh với hệ sinh thái thư viện khoa học dữ liệu.
- **Java/C#** cho ngân hàng, tài chính, doanh nghiệp lớn - nơi bảo mật, bắt lỗi
  tại thời điểm biên dịch và độ ổn định dài hạn quan trọng hơn tốc độ khởi động
  dự án.
- **PHP (Laravel)** cho trang tin tức, blog, thương mại điện tử vừa và nhỏ, nhất
  là khi cần triển khai nhanh trên hạ tầng lưu trữ phổ thông.
- **Go** khi cần thông lượng cao với mức tiêu thụ bộ nhớ thấp.

**Ràng buộc bắt buộc cho mọi lựa chọn web:**

- `MUST` áp dụng đủ header bảo mật tại [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 7.2.
- `MUST` đạt WCAG 2.1 AA theo [`ACCESSIBILITY.md`](ACCESSIBILITY.md).
- `MUST` dùng token giao diện, cấm hard-code màu và cỡ chữ.
- Có chức năng soạn thảo nội dung: `MUST` theo [`RICH_TEXT_EDITOR.md`](RICH_TEXT_EDITOR.md).
- Có chức năng tìm kiếm/lọc: `MUST` theo [`SEARCH_AND_FILTER.md`](SEARCH_AND_FILTER.md).

---

## 4. Ứng dụng di động

**Ứng dụng gốc (native)** - chọn khi hiệu năng và trải nghiệm nền tảng là ưu
tiên cao nhất:

- **iOS**: Swift.
- **Android**: Kotlin.

**Đa nền tảng** - chọn khi cần tối ưu chi phí và thời gian trên cả hai nền tảng:

- **Dart + Flutter**: mặc định. Giao diện nhất quán, hiệu năng gần với gốc, một
  mã nguồn duy nhất.
- **TypeScript + React Native**: khi đội đã có nền tảng Web/React và muốn tái
  dùng kiến thức.

**Ràng buộc bắt buộc:**

- `MUST NOT` lưu token hay khóa API trong mã nguồn ứng dụng - mọi ứng dụng di
  động đều dịch ngược được.
- `MUST` dùng kho lưu trữ an toàn của hệ điều hành (Keychain trên iOS,
  EncryptedSharedPreferences trên Android) cho dữ liệu nhạy cảm.
- `MUST` ghim chứng chỉ (certificate pinning) cho ứng dụng xử lý dữ liệu D3.
- Khóa ký ứng dụng `MUST NOT` nằm trong repo - xem nhóm 2 của
  [`GITIGNORE_POLICY.md`](GITIGNORE_POLICY.md).

---

## 5. Phần mềm desktop và công cụ

- **Ứng dụng Windows/doanh nghiệp**: **C#** với **.NET MAUI** hoặc **WPF**.
- **Công cụ đồ họa, kỹ thuật, game engine**: **C++** và **Rust**. Rust được ưu
  tiên khi an toàn bộ nhớ là yêu cầu quan trọng - phần lớn lỗ hổng nghiêm trọng
  trong phần mềm hệ thống là lỗi quản lý bộ nhớ.
- **Công cụ tiện ích và tự động hóa**: **Python**.
- **Desktop đa nền tảng**: **Electron** khi cần tái dùng mã Web; **Tauri** khi
  kích thước bản cài và mức tiêu thụ bộ nhớ quan trọng.

**Ràng buộc bắt buộc:**

- Tên file phát hành `MUST` theo khuôn tại [`VERSIONING.md`](VERSIONING.md) mục 2.
- `MUST` công bố SHA-256 của mỗi file cài để người dùng kiểm chứng.
- Ứng dụng có cơ chế tự cập nhật `MUST` xác minh chữ ký của bản cập nhật trước
  khi cài. Kênh cập nhật không xác minh là đường thẳng để phát tán mã độc.
- Electron `MUST` bật `contextIsolation`, tắt `nodeIntegration` ở tiến trình
  render, và không bao giờ nạp nội dung từ xa vào cửa sổ có đặc quyền.

---

## 5.1. Rust cho mã mới và đường nóng, ngân sách tốc độ (từ v2.1.0)

Chủ dự án chốt 24/11/2026: ưu tiên ngôn ngữ mạnh, mã nhẹ, tải nhanh - **không** viết lại hàng loạt.

- Mã **mới** thuộc các nhóm sau `MUST` cân nhắc Rust trước (ghi lý do trong PR nếu không chọn Rust): mật mã/E2EE,
  phân tích tệp và dữ liệu nhị phân, lõi đồng bộ, xử lý ảnh/âm thanh, CLI, Worker Cloudflare cần CPU (Rust ⇒ WASM).
  Lõi Rust dùng chung cho Flutter qua `flutter_rust_bridge`, cho web qua WASM, cho desktop qua Tauri.
- Stack đang chạy giữ nguyên; viết lại một phần sang Rust `MUST` có ADR với số đo trước/sau (thời gian, bộ nhớ,
  kích thước gói) trên máy thật.
- Ngân sách `MUST`, đo trong CI hoặc trước phát hành, vượt ⇒ chặn:

  | Loại | Chỉ số | Ngưỡng |
  | --- | --- | --- |
  | Web | LCP (4G chậm, máy tầm trung) / JS tải ban đầu (gzip) / CLS | ≤ 2,5 giây / ≤ 170 KB / ≤ 0,1 |
  | App di động | Khởi động nguội tới khung đầu / APK mỗi ABI | ≤ 1,5 giây / ≤ 25 MB |
  | Desktop | Khởi động tới cửa sổ dùng được / bộ cài | ≤ 1 giây / ≤ 30 MB (Tauri), ghi ngoại lệ nếu Qt/.NET |

## 5.2. Ngôn ngữ mạnh và kiến trúc bảo mật theo định hướng sản phẩm (từ v3.0.0)

Chủ dự án chốt 02/12/2026 (phiếu `NN1`): mọi dự án TsuMIND `MUST` dùng **ngôn ngữ mạnh phù hợp định hướng của sản
phẩm** và dựng theo **kiến trúc bảo mật** ngay từ bản đầu. "Ngôn ngữ mạnh" ở đây nghĩa là đủ cả bốn: an toàn bộ nhớ,
kiểu tĩnh chặt, công cụ phân tích tĩnh trưởng thành, cảnh báo bị chặn trong CI. Không phải "ngôn ngữ thời thượng".

**Bảng chọn theo định hướng** (bổ sung bảng mục 2, không thay; dự án đang chạy giữ stack theo mục 8 điểm 5):

| Định hướng sản phẩm | Lõi (nghiệp vụ, mật mã, phân tích tệp, đồng bộ) | Giao diện | Máy chủ / biên |
| --- | --- | --- | --- |
| Website, web app | TypeScript `strict`; Rust → WASM khi tính toán nặng | Astro / React (TypeScript) | Cloudflare Workers (TypeScript; Rust → WASM khi cần CPU) |
| App điện thoại | Rust (qua `flutter_rust_bridge`) hoặc Dart thuần | Flutter (Dart); Kotlin/Swift chỉ cho phần riêng nền tảng | Workers |
| Phần mềm máy tính (Windows trước) | Rust | Tauri (TypeScript) hoặc Flutter desktop; C# .NET (WinUI/WPF) khi gắn sâu Windows | - |
| Công cụ dòng lệnh, tiện ích hệ thống | Rust ⭐ | - | - |
| Trò chơi | TypeScript `strict` (web) / ngôn ngữ chính của engine; logic thuần tách khỏi engine | Engine | Workers |
| Fork có sẵn (C++, .NET...) | Giữ ngôn ngữ gốc; mô-đun MỚI đọc dữ liệu không tin cậy viết bằng ngôn ngữ an toàn bộ nhớ | Giữ | Giữ |

**Quy tắc `MUST`:**

1. Mã phát hành tới người dùng `MUST NOT` viết bằng ngôn ngữ kiểu động không kiểm: TypeScript bật `strict` +
   `noUncheckedIndexedAccess`; Python chỉ cho script nội bộ/tự động hoá (sống > 3 tháng ⇒ `mypy --strict` hoặc pyright strict).
2. Mã **mới** đọc dữ liệu không tin cậy (tệp người dùng, mạng, QR, IPC, clipboard) `MUST` viết bằng ngôn ngữ an toàn bộ
   nhớ (Rust, C#, Kotlin, Swift, Dart, TypeScript); `MUST NOT` viết mới bằng C/C++. Bộ phân tích định dạng `MUST` có
   fuzz (`cargo-fuzz`/libFuzzer, chạy định kỳ hoặc trước phát hành) và test với tệp hỏng.
3. Rust: crate lõi `#![forbid(unsafe_code)]`; `unsafe` chỉ ở mô-đun FFI riêng, mỗi khối có chú thích `// SAFETY:`;
   CI chạy `cargo clippy -- -D warnings`, `cargo audit` hoặc `cargo deny`.
4. Cảnh báo là lỗi trong CI: `tsc --noEmit`, `flutter analyze --fatal-infos`, C# `<Nullable>enable</Nullable>` +
   `TreatWarningsAsErrors`, Kotlin `allWarningsAsErrors`. Tắt một cảnh báo `MUST` có chú thích lý do tại chỗ.
5. **Kiến trúc bảo mật từ bản đầu** (chi tiết `SECURITY_BASELINE.md`, `PRODUCT_POLICY.md` mục 6):
   - `docs/THREAT_MODEL.md` (STRIDE) viết **trước** mã của mỗi tính năng chạm dữ liệu, mạng hay quyền; cập nhật khi đổi.
   - Tách lớp giao diện ↔ lõi thuần (có test, không phụ thuộc nền tảng) ↔ hạ tầng; lõi dùng lại cho mọi nền tảng ở mục 5.3.
   - Đặc quyền tối thiểu theo nền tảng: capability/allowlist của Tauri, quyền Android tối thiểu, MSIX sandbox, CSP chặt.
   - Kiểm dữ liệu đầu vào ở biên bằng lược đồ (schema), máy chủ tự quyết; mật mã chỉ dùng thư viện đã kiểm định, không tự chế.
   - Chuỗi cung ứng: lockfile, ghim phiên bản/SHA, SBOM, ký bản phát hành, chứng thực nguồn gốc dựng.
6. **Phòng thủ cho tương lai** (`SHOULD`, thành `MUST` cho định dạng/giao thức mới từ v3.0.0): định dạng tệp và giao thức
   mang **số phiên bản + tên thuật toán** (crypto-agility) để thay thuật toán mà không làm vỡ dữ liệu cũ; theo dõi mật mã
   hậu lượng tử (ML-KEM/ML-DSA, FIPS 203/204) và chuyển sang chế độ lai khi thư viện Rust/nền tảng đạt ổn định.

## 5.3. Thứ tự nền tảng: Website → Windows → Android (v4.0.0, ADR-0009)

Chủ dự án chốt 02/12/2026 (thay bản v3.0.0 "GĐ1 Web/Windows/Android → GĐ2 Linux → GĐ3 macOS/iOS"). Mọi lập trình viên và agent
`MUST` tuân thủ **tuyệt đối**; chi tiết, lý do và lịch ngoại lệ ở [`adr/0009-thu-tu-nen-tang-website-windows-android.md`](adr/0009-thu-tu-nen-tang-website-windows-android.md).

| Định hướng sản phẩm | Thứ tự bắt buộc |
| --- | --- |
| Mọi dự án phát hành cho người dùng | **Website giới thiệu riêng** trước/cùng bản đầu: chuyên nghiệp, hiện đại, ưu tiên gọn gàng/tối giản, được dùng giao diện website chung của hệ (`PRODUCT_POLICY.md` 5.1) |
| Chỉ Windows | Website → phần mềm Windows **hoàn thiện**: tệp cài `.exe` (theo người dùng, ký) + lệnh cài qua terminal (`winget install --id <id> -e`, `scoop install tsumind/<app>`) + cập nhật một chạm + đủ quy ước hệ |
| Windows + Android | Website → Windows (hoàn thiện, qua cổng) → Android |
| Windows + Android + iOS/macOS/Linux | Website → Windows → Android → **DỪNG, hỏi chủ dự án** ngày bắt đầu từng nền tảng còn lại |
| Chỉ Android | Website → Android (bản máy tính nếu có: Windows trước) |
| Web app, trò chơi trình duyệt | Website + bản web/PWA; bản cài (nếu có): Windows trước Android |
| Công cụ dòng lệnh | Website (hoặc trang trong website hệ) → Windows |

**Quy tắc:**

1. **Linux, macOS, iOS dừng ngay từ 02/12/2026** (trừ Lotus Share - Linux song song): không dựng, ký, công chứng, kiểm thử trên thiết bị
   hay phát hành; gỡ/tắt job CI macOS/iOS/đóng gói Linux (cổng `check-standards.sh` 5g). Job CI chạy test/lint trên runner Linux mặc
   định KHÔNG phải nền tảng - giữ.
2. **Không gỡ bản đã phát hành**: Release/gói APT/RPM/Homebrew giữ; bản kê phiên bản đặt `paused: true` cho nền tảng đang dừng
   (`APP_INTEGRITY.md` 2.1.1); website, app, README **không hiện** nền tảng đã dừng (`PRODUCT_POLICY.md` 5.1 điểm 4a, ADR-0009 mục 2.4
   điểm 2a). Lỗi bảo mật mức cao ở bản đó ⇒ báo chủ dự án quyết.
3. **Cổng Windows → Android**: bản Windows phát hành ổn định trên winget hoặc Microsoft Store + Release GitHub, 0 lỗi mức cao, đạt
   `APP_INTEGRITY.md` 8.1 + cổng egress (ADR-0008); ghi ngày đạt vào `docs/ARCHITECTURE.md` mục "Nền tảng". Sản phẩm đã có Android
   phát hành: giữ bảo trì/vá, tính năng mới làm Windows trước tới khi qua cổng.
4. **Hỏi chủ dự án, không tự chọn ngày**: tới lúc cần nền tảng đang dừng ⇒ `AskUserQuestion`; có ngày ⇒ thêm Phase `⏰ <ngày>` vào
   `docs/PLAN.md` của repo, dòng `Lịch nền tảng (ADR-0009): <Linux|macOS|iOS> từ DD/MM/YYYY` vào `docs/ARCHITECTURE.md`, gửi phiếu để
   phiên điều phối ghi vào ADR-0009 mục 4.
5. **Khả năng chuyển giữ từ đầu**: lõi không phụ thuộc nền tảng, `MUST NOT` gọi API riêng một hệ điều hành ở lõi; định danh
   (`com.tsumind.<x>`, bundle id) chốt sẵn để sau này không phải đổi (bẫy `TSUMIND_MIGRATION.md` 0.5.1). Mã `ios/`/`macos/`/`linux/`
   đã có `MAY` giữ trong repo, không dựng.
6. Ngoại lệ thứ tự (vd. sản phẩm chỉ có ý nghĩa trên điện thoại) ⇒ chủ dự án quyết, ghi vào ADR-0009 mục 4.
7. **Windows: một target `x64` cho mọi stack** (.NET `win-x64`, Rust `x86_64-pc-windows-msvc`, Flutter dựng trên `windows-latest`).
   ARM64 chỉ khi ngoại lệ (a) driver, (b) thành phần nạp vào tiến trình ARM64 gốc, (c) tải nặng có số đo - ADR repo + chủ dự án duyệt +
   dòng `Ngoại lệ ARM64:` trong `docs/ARCHITECTURE.md`. Job ARM64 trong CI chỉ chạy tay (`workflow_dispatch`, cổng 5j); vòng lập trình
   Debug x64 theo `TESTING_QUALITY.md` mục 9. Chi tiết: ADR-0009 mục 2.2.1.

## 5.4. Lõi Rust + Flutter trên Android: bẫy đã gặp (v4.1.0)

Nguồn: phiếu `20261203-KN-tsutmylink` (P6 tsutmylink, PR #8; AKB `tsutmylink#LES-20261203-1218-89a1`, `-c091`, `-5ab6`). Áp cho mọi
lõi Rust gọi qua `flutter_rust_bridge` (mục 5.1, 5.2) khi tới bước Android (mục 5.3).

1. **TLS của lõi Rust trên Android** (`MUST`): `reqwest` 0.13 + rustls mặc định dùng `rustls-platform-verifier`; trên Android verifier
   này cần khởi tạo JNI + gói AAR Kotlin đi kèm, thiếu ⇒ mọi yêu cầu HTTPS lỗi lúc chạy. Không dựa vào verifier mặc định trên Android:
   dưới `#[cfg(target_os = "android")]` nạp kho gốc Mozilla từ crate `webpki-root-certs` và giao cho `ClientBuilder::tls_certs_only(...)`;
   Windows (và nền tảng khác) giữ kho chứng chỉ của hệ điều hành. Mẫu: `crates/tmylink-core/src/monitor/net.rs` (`mozilla_roots`) repo
   tsutmylink. Ghim phiên bản crate kho gốc trong lockfile và để Dependabot cập nhật (kho gốc hết hạn/thu hồi theo thời gian).
2. **Kiểm trên thiết bị/giả lập Android** (`MUST` trước khi qua bước Android): test Rust chạy trên Linux/Windows KHÔNG phát hiện bẫy
   điểm 1 (verifier có kho hệ điều hành ở đó). Mã mạng, tệp, đường dẫn của lõi phải có ít nhất một lần chạy thật trên Android (thiết bị
   hoặc giả lập) trong checklist phát hành.
3. **Tên trong API FFI** (`MUST`): `flutter_rust_bridge` đổi tham số/trường Rust trùng từ khoá Dart (`on`, `in`, `is`, `if`, `default`,
   `class`, `new`, `switch`...) thành dạng có hậu tố `_` (vd. `on` ⇒ `on_`), làm API Dart khó đọc và dễ lệch tài liệu. Hàm/kiểu trong
   mô-đun API FFI đặt tên mô tả, không trùng từ khoá Dart (vd. `enabled` thay `on`); tra danh sách từ khoá Dart khi thêm API.
4. **Quyền do plugin tự chèn** (`MUST`): plugin Flutter có thể gộp quyền vào `AndroidManifest.xml` cuối (vd. `workmanager` chèn
   `FOREGROUND_SERVICE*`) - quyền thừa làm hỏng nguyên tắc quyền tối thiểu (mục 5.2 điểm 5) và gây câu hỏi khai báo trên Play Console.
   Kiểm manifest đã gộp (`build/app/intermediates/merged_manifests/` hoặc `aapt dump permissions` trên APK) trước phát hành; quyền không
   dùng ⇒ gỡ bằng `<uses-permission android:name="..." tools:node="remove" />` (khai `xmlns:tools`), ghi lý do trong `docs/ARCHITECTURE.md`.
5. **Sinh trắc `local_auth` trên Android 8/9** (`MUST` khi minSdk < 29, v4.4.0, phiếu KN-0057 từ tsuscan): `local_auth_android` 2.3.x kéo
   `androidx.biometric:biometric:1.1.0`, trên API <= 28 thư viện này hỏi `FingerprintManagerCompat` của `androidx.core`; từ core **1.18.0**
   lớp đó là bản rỗng (luôn `false`) ⇒ plugin nào kéo core >= 1.18 làm app báo "chưa cài sinh trắc" dù đã đăng ký vân tay, không log nào
   (`isDeviceSupported()` đúng, `getAvailableBiometrics()` rỗng). Ép `implementation("androidx.biometric:biometric:1.4.0")` trong
   `android/app/build.gradle.kts` (có `FingerprintManagerCompat` nội bộ, kèm quy tắc R8) tới khi `local_auth_android` tự kéo >= 1.4.0; thử thật
   trên giả lập API 28 (điểm 2). Luôn truyền `AndroidAuthMessages(signInTitle, signInHint, cancelButton)` tiếng Việt - không truyền thì
   plugin hiện chữ tiếng Anh, trái ADR-0021.

## 5.5. Rust: provider mật mã của rustls, script Windows (v4.5.0, phiếu KN-0059 từ tsuguard)

1. **`rustls::crypto::ring::default_provider` lỗi thời từ rustls 0.23.48** ("no support for post-quantum algorithms") ⇒ `clippy -D warnings`
   đỏ ở mọi repo đặt provider `ring` tường minh (thường lộ ra ở PR Dependabot nhóm cargo-minor). Chọn theo **dữ liệu thật đi qua kênh**, không
   đổi thư viện theo phản xạ:
   - Client chỉ tải dữ liệu CÔNG KHAI đã ký (bản kê phiên bản + gói có chữ ký/sha256, ADR-0008 E1-E2) **được giữ** `ring` với
     `#[expect(deprecated, reason = "...")]` tại đúng chỗ gọi + ghi ADR repo. Lý do: trao đổi khoá hậu lượng tử chỉ bảo vệ tính BÍ MẬT
     ("thu trước, giải mã sau"); dữ liệu công khai đã ký không có gì để giữ bí mật, tính toàn vẹn do chữ ký lo. Mẫu: tsuguard
     `crates/tsuguard-cli/src/update_cmd.rs`, `docs/adr/0013-*.md` (mục 4.1) của repo tsuguard.
   - Client mang dữ liệu bí mật (đồng bộ nội bộ có nội dung người dùng, khoá, mã ghép đôi) `MUST` chuyển `aws-lc-rs` với
     `prefer-post-quantum`.
   - `MUST NOT` dùng `#[allow(deprecated)]` phủ cả crate/mô-đun: `#[expect]` đặt hẹp sẽ tự báo khi cảnh báo hết (rustls bỏ hẳn `ring`).
   **1a. Đổi sang `aws-lc-rs` mà cây phụ thuộc còn `ring` ⇒ panic lúc chạy** (`MUST` kiểm, v4.6.0, phiếu KN-0062 từ lotus-share): rustls có
   HAI provider thì không tự chọn; `ClientConfig::builder()`, `ServerConfig::builder()`, `WebPki*Verifier::builder()` gọi khi chưa có provider
   mặc định của tiến trình sẽ panic. Dựng và test xanh không chứng minh được vì đường đó có thể chưa chạy trong test.
   - Sau khi đổi: `cargo tree -e features -i rustls --target all` (thiếu `--target all` chỉ xét máy đang chạy, sót Windows/Android). Còn feature `ring` (kéo gián tiếp) ⇒ làm cả hai: kênh mang dữ liệu bí mật ghim provider
     tường minh (`builder_with_provider(Arc::new(aws_lc_rs::default_provider()))` + `with_safe_default_protocol_versions()`, cả
     `WebPki*Verifier::builder_with_provider`); và gọi `aws_lc_rs::default_provider().install_default()` ở MỌI lối vào (app, CLI, FFI, test)
     cho thư viện tự dựng config.
   - `install_default()` phải chạy TRƯỚC mọi lần dựng config, và trả `Err` khi tiến trình đã có provider: kiểm đúng provider rồi mới bỏ qua.
   - Test: `provider.kx_groups[0].name() == NamedGroup::X25519MLKEM768`, và ít nhất một test đi qua từng thư viện tự mở TLS.
   - Dựng: Windows x64 cần NASM hoặc `AWS_LC_SYS_PREBUILT_NASM=1`; Windows ARM64 cần clang-cl. Mẫu: lotus-share PR #181, ADR-0005 repo đó.
2. **PowerShell 5 (`powershell.exe`) đọc `.ps1` UTF-8 KHÔNG BOM theo mã trang cũ** ⇒ chuỗi tiếng Việt vỡ hoặc lỗi cú pháp. Script `.ps1` có
   tiếng Việt `MUST` lưu UTF-8 có BOM (PowerShell 7 `pwsh` không cần, nhưng máy người dùng có thể chỉ có bản 5).
3. **Gọi `cmd.exe` từ WSL** khi thư mục hiện tại là đường dẫn WSL (UNC `\\wsl$\...`): `cmd` không vào được thư mục hiện tại, biến như
   `%TEMP%` trả rỗng ⇒ `cd /mnt/c` trước khi gọi.

## 6. Quy trình trước khi khởi tạo project

Mọi project mới `MUST` đi hết 8 bước sau **trước khi** viết dòng mã đầu tiên:

1. **Xác định loại project**: Website / Di động / Desktop-Công cụ.
2. **Xác định ràng buộc nghiệp vụ**: dữ liệu ở mức phân loại nào? có yêu cầu
   thời gian thực không? đội hiện có kỹ năng gì? vòng đời dự kiến bao lâu?
3. **Chọn ngôn ngữ/framework** theo bảng mục 2 và bảng định hướng mục 5.2, ưu tiên mức ⭐; xác định
   **thứ tự nền tảng** theo mục 5.3 (Website → Windows → Android; nền tảng đang dừng ghi "chờ chủ dự án ấn định").
4. **Đối chiếu hạn mức 0 đồng** theo [`FREE_TIER_STACK.md`](FREE_TIER_STACK.md)
   mục 4 - trả lời đủ 6 câu hỏi ở đó.
5. **Ghi quyết định** vào `docs/ARCHITECTURE.md`: đã chọn gì, vì sao, đã cân
   nhắc phương án nào khác.
6. **Khởi tạo cấu trúc chuẩn** theo [`PROJECT_STRUCTURE.md`](PROJECT_STRUCTURE.md)
   và checklist khởi tạo tại [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 10.1.
7. **Viết `docs/THREAT_MODEL.md`** bản đầu (mục 5.2 điểm 5) và đăng ký website sản phẩm `<ten>.tsumind.com` 
   (giao diện: `PRODUCT_POLICY.md` mục 5.1).
8. **Rà soát bởi ít nhất một người hoặc agent khác** trước khi merge cấu trúc
   khởi tạo vào nhánh chính.

---

## 7. Quy trình ngoại lệ

Khi project cần ngôn ngữ/framework nằm ngoài bảng (mức ⛔ hoặc chưa được liệt kê):

1. Người đề xuất `MUST` viết mục **"Lý do ngoại lệ"** trong `docs/ARCHITECTURE.md`,
   nêu rõ:
   - Vì sao các lựa chọn ⭐/✅ không đáp ứng được.
   - Rủi ro và cách giảm thiểu: ai bảo trì được, tài liệu ra sao, nếu người đó
     nghỉ thì sao.
   - Ràng buộc 0 đồng có còn giữ được không.
2. Ngoại lệ `MUST` được ghi nhận qua Pull Request vào thư mục `exceptions/` của
   repo `tsumind-standards`, để làm tiền lệ tham chiếu cho project sau.
3. Nếu cùng một ngoại lệ được chấp nhận từ **3 lần trở lên** cho cùng một loại
   nhu cầu, `MUST` mở đề xuất cập nhật chính thức bảng ở mục 2. Ngoại lệ lặp lại
   ba lần không còn là ngoại lệ - đó là quy ước đang thiếu.

### 7.1. Mức chuẩn công cụ chung (ADR-0041, từ v4.7.0)

Chọn xong ngôn ngữ thì phiên bản công cụ **không** tự chọn: mọi repo `MUST` ghim chính xác bản trong
[`toolchains.json`](toolchains.json) (bản chuẩn N hoặc bản liền trước N-1) bằng tệp gốc của công cụ
(`rust-toolchain.toml`, `.nvmrc`, `flutter-version`/`FLUTTER_VERSION`, `java-version`). `MUST NOT` ghim trôi (`stable`,
`lts/*`, chỉ bản lớn). Lệch thì có 30 ngày từ ngày trung tâm nâng, `TRƯỢT` từ ngày thứ 30; dưới `toi_thieu_bao_mat` thì cổng đỏ ngay. Ngoại lệ có hạn:
`.tsu/toolchain-ngoai-le.json`. Chỉ phiên điều phối bộ quy ước nâng mức chuẩn (mỗi tháng + ngay khi có vá bảo mật, bản thường
chờ 7 ngày, thử 1-2 repo trước). Thư viện của dự án không bị ép cùng bản (lockfile + Dependabot, ADR-0004). Cổng: mục 5p của
`check-standards.sh`.

**Nâng lên Flutter 3.50** (đã gặp ở 5 repo, 24/12/2026):

- Android đòi AGP từ 9.1.1, Kotlin từ 2.4.10, Gradle từ 9.3.1; bộ đang dùng chung là AGP 9.3.1, Kotlin 2.4.20, Gradle 9.5.0. App còn khối `kotlinOptions` thì đổi sang
  `kotlin { compilerOptions { ... } }`; plugin cũ cần `android.newDsl=false` và `android.builtInKotlin=false`.
- Gradle 9 gỡ `Project.exec` và `jcenter()`: cargokit nằm trong repo phải dùng `ExecOperations`. `compileSdk` từ 36.1 có số phụ (`android-37.0`), cargokit phải cắt phần sau dấu chấm.
- Dựng bản release bằng JDK 21: lint của AGP 9.3 gọi `List.removeLast()`, JDK 17 (mặc định của `ubuntu-24.04`) thì lỗi. Bản debug không lộ lỗi này.
- `tray_manager` dưới 0.9 không biên dịch được với Dart 3.14.
- Sinh lại chuỗi và mã cầu nối bằng đúng bản công cụ repo ghim, khác bản là CI đỏ. `flutter/material.dart` bị báo lỗi thời: bỏ qua theo từng dòng, không tắt luật cho cả repo.
- `MUST` dựng thử APK **release** (không chỉ debug) trước khi gộp nếu CI của repo không dựng: ba lỗi trên chỉ lộ khi dựng.

---

## 8. Yêu cầu riêng cho agent AI

Agent AI được giao khởi tạo hoặc phát triển project `MUST`:

1. **Đọc hết tài liệu này** trước khi đề xuất hay chọn ngôn ngữ/framework cho bất
   kỳ project nào trong hệ sinh thái TsuMIND.
2. **Không tự ý bỏ qua lựa chọn ⭐** khi người dùng không nêu ràng buộc khác.
   Cần dùng mức ✅ hoặc ⚠️ thì `MUST` giải thích lý do trước khi thực hiện.
3. **Luôn ghi lựa chọn** vào `docs/ARCHITECTURE.md`, kể cả khi được yêu cầu
   "làm nhanh". Làm nhanh rút gọn phạm vi, không rút gọn việc ghi lại quyết định.
4. **Không đề xuất thứ nằm ngoài bảng** trừ khi tài liệu chưa bao phủ nhu cầu đó.
   Khi phải làm vậy, `MUST` nói rõ đây là **đề xuất bổ sung, chưa phải quy ước**,
   và khuyến nghị mở PR cập nhật tài liệu này.
5. **Giữ tính nhất quán trong project đang có.** Nếu project đã dùng ngôn ngữ
   khác với khuyến nghị hiện tại, `MUST NOT` tự đề xuất viết lại toàn bộ. Chỉ áp
   quy ước này cho phần mã mới, hoặc khi được yêu cầu refactor rõ ràng.
6. **Giữ mã, comment, tên biến ở trạng thái đọc được bởi cả người và máy**: rõ
   ràng, không viết tắt mơ hồ, không phụ thuộc ngữ cảnh ẩn nằm ngoài file.
7. **Đối chiếu ràng buộc 0 đồng** mỗi khi đề xuất một dịch vụ hoặc thư viện có
   phần trả phí.

---

## 9. Checklist tuân thủ

Dùng trước khi khởi tạo hoặc rà soát một project mới:

- [ ] Đã xác định đúng loại project (Website / Di động / Desktop-Công cụ).
- [ ] Đã tra bảng mục 2 và chọn ngôn ngữ/framework phù hợp.
- [ ] Ngôn ngữ mạnh đúng mục 5.2: `strict`, cảnh báo = lỗi trong CI, mã mới đọc dữ liệu không tin cậy an toàn bộ nhớ + fuzz,
      Rust `forbid(unsafe_code)` ở lõi, định dạng/giao thức mới có số phiên bản + tên thuật toán.
- [ ] `docs/ARCHITECTURE.md` có mục "Nền tảng" (Website → Windows → Android, ngày qua cổng Windows, dòng `Lịch nền tảng (ADR-0009)` nếu chủ dự án đã ấn định); CI không dựng macOS/iOS/đóng gói Linux khi chưa có lịch (mục 5.3).
- [ ] Có Android + lõi Rust: đã qua 4 điểm mục 5.4 (TLS Android, chạy thật trên Android, tên FFI, manifest đã gộp không thừa quyền).
- [ ] Có `docs/THREAT_MODEL.md` và website sản phẩm riêng (`PRODUCT_POLICY.md` mục 5.1).
- [ ] Lựa chọn đã ghi vào `docs/ARCHITECTURE.md` kèm lý do và phương án thay thế.
- [ ] Đã đối chiếu hạn mức 0 đồng và ghi mục "Hạn mức đang dùng".
- [ ] Đã phân loại dữ liệu theo `SECURITY_BASELINE.md` mục 2.
- [ ] Nếu dùng mức ⚠️ hoặc ngoại lệ: đã hoàn thành quy trình mục 7.
- [ ] Cấu trúc project theo `PROJECT_STRUCTURE.md`.
- [ ] Đã hoàn thành checklist khởi tạo repo tại `SECURITY_BASELINE.md` mục 10.1.
- [ ] Đã qua rà soát của ít nhất một người hoặc agent khác.

---

## 10. Từ khóa tra cứu

`ngon-ngu-lap-trinh` `lua-chon-cong-nghe` `tech-stack` `website` `web-app`
`frontend` `backend` `mobile-app` `ios` `android` `swift` `kotlin` `flutter`
`dart` `react-native` `desktop-app` `electron` `tauri` `tools` `automation`
`python` `typescript` `javascript` `java` `csharp` `php` `cpp` `rust` `go`
`quy-uoc-trung-tam` `tsumind-standards` `ai-agent-guideline` `ngon-ngu-manh` `an-toan-bo-nho`
`kien-truc-bao-mat` `giai-doan-nen-tang` `windows-truoc` `android-truoc`
