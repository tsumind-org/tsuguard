# CHÍNH SÁCH SẢN PHẨM TOÀN HỆ TSUMIND (v5.4.0)

> Áp dụng cho MỌI phần mềm / tool / app / trò chơi / website sản phẩm của hệ sinh thái TsuMIND, ở mọi giai đoạn xây
> dựng và phát triển. Quyết định của chủ dự án ngày **19/11/2026**. Tài liệu này nói **sản phẩm phải như thế nào**;
> **v5.4.0** (03/12/2026, bộ quy ước v13.10.0, phiếu `KN5`): mục 2 - Windows một target `x64` (ARM64 chỉ ngoại lệ a/b/c, ADR-0009
> mục 2.2.1); mục 2.2 tinh gọn không đổi lấy độ chính xác.
>
> **v5.3.0** (03/12/2026, bộ quy ước v13.7.0, phiếu `KN-tsutmylink`): mục 7.1 N2 - dữ liệu nhập (gói cấu hình, tệp, QR) chỉ **gợi ý**
> bật tính năng có mạng, cờ thật do người dùng chọn (ADR-0008 mục 2.3 điểm 3).
>
> **v5.2.0** (03/12/2026, bộ quy ước v13.4.0, phiếu `KN6`): mục 6 - app dùng WebView2 không giữ WebView nền, làm cứng, khai
> `os_components` (ADR-0008 mục 2.7).
>
> **v5.1.0** (02/12/2026, bộ quy ước v12.1.0, phiếu `PH3`): mục 5.1 điểm 7 - website sản phẩm thay đổi ⇒ phiếu `WEB` cho website chính.
>
> **v5.0.0** (02/12/2026, bộ quy ước v12.0.0, phiếu `NB1` + `UT1`): **dữ liệu tuyệt đối ở thiết bị** - sản phẩm chỉ dùng mạng để kiểm
> phiên bản/tải gói đã ký ([ADR-0008](adr/0008-du-lieu-tuyet-doi-o-thiet-bi.md)): bỏ tài khoản, báo lỗi qua mạng, chứng thực gửi máy chủ;
> Pro qua cửa hàng hoặc mã kích hoạt ngoại tuyến `.tsulic` (mục 3.7.1, 7.2, 7.4, 7.6; 7.7 thành lịch sử). Mục 2 - thứ tự nền tảng TUYỆT ĐỐI
> Website → Windows → Android, Linux/macOS/iOS dừng chờ chủ dự án ấn định ([ADR-0009](adr/0009-thu-tu-nen-tang-website-windows-android.md)).
> Mục 5.1 - website tối giản, `/og-image.png`, bỏ header tài khoản. Chỗ nào bên dưới còn nhắc tài khoản/JWS/máy chủ quyền lợi mà chưa
> sửa ⇒ ADR-0008 thắng.
>
> **v4.0.0** (02/12/2026, bộ quy ước v11.0.0, phiếu `NN1`): mục 2 - nền tảng đi theo giai đoạn (Web/Windows/Android →
> Linux → macOS/iOS, `LANGUAGE_SELECTION.md` mục 5.3); mục 2.1 - iOS sang GĐ3, bỏ yêu cầu dựng iOS song song Android;
> mục 5.1 MỚI - mọi sản phẩm có website riêng, bố cục không trùng lặp.
>
> **v3.1.0** (01/12/2026, bộ quy ước v10.10.0, phiếu `20261201-TM7X`): đổi chữ thương hiệu TsuDEV → TsuMIND trong chuỗi hợp đồng hiển thị, gói `tsudev_ui`/`@tsudev/ui` → `tsumind_ui`/`@tsumind/ui` (D-16); tên miền giữ `tsudev.com` tới khi đích mới trả `200` (D-15). Ứng dụng đã phát hành chuỗi cũ đổi ở bản kế tiếp, không cần ân hạn.
>
> **v3.0.0 (26/11/2026, phiếu `20261126-LG4`)**: mục 3.8 MỚI - không thông báo làm phiền; mục 7.7 bỏ nhắc đăng nhập
> tự động (`AUTH_AND_ACCOUNT.md` v4.0.0 mục 14.4). Thay v2.1.0.
> **v2.1.0 (26/11/2026, phiếu `20261126-LG3`, ĐÃ THAY)**: mục 7.7 - nhắc đăng nhập khi có internet.
> **v2.0.0 (25/11/2026, phiếu `20261125-SYN1`, `20261125-INT1`)**: bỏ Pro Q3 và mọi đồng bộ/sao lưu đám mây - dữ
> liệu chỉ ở thiết bị, đồng bộ trực tiếp qua Wi-Fi/Bluetooth/QR ([`LOCAL_SYNC.md`](LOCAL_SYNC.md)); bắt buộc cập nhật +
> chống can thiệp ([`APP_INTEGRITY.md`](APP_INTEGRITY.md)); mục đích đăng nhập 7.7; điều khoản 7.5 và nhắc 7.6 đổi nguyên văn.
> **v1.4.0 (25/11/2026, phiếu `20261125-ECO2`)**: nhãn **OPEN / PRIVATE** theo trạng thái thật của repo GitHub - mục 3.7.7.
> **v1.3.0 (25/11/2026, phiếu `20261125-PRO3`)**: mọi sản phẩm miễn phí, mã nguồn mở; **Pro là gói KHÔNG bắt buộc để
> ủng hộ tác giả** - quyền lợi, lời mời mua, màn thanh toán và nghĩa vụ pháp lý ở **mục 3.7**.
> cách đưa sản phẩm tới người dùng không bị chặn ở [`DISTRIBUTION_TRUST.md`](DISTRIBUTION_TRUST.md); cách agent hỗ
> trợ điền hồ sơ nộp duyệt ở [`STORE_SUBMISSION.md`](STORE_SUBMISSION.md).

## Mục lục

1. Mặc định khi cài lần đầu: ngôn ngữ và giao diện theo hệ thống
2. Nền tảng: thứ tự ưu tiên và kế hoạch iOS (2.2: tinh gọn không đổi lấy độ chính xác)
3. Không quảng cáo - chỉ gói Pro và Ủng hộ (3.7: Pro là gói tự nguyện ủng hộ tác giả; 3.8: không thông báo làm phiền)
4. Huy hiệu Pro / Ủng hộ
5. Website của từng sản phẩm: hình ảnh và video
6. Kiến trúc và bảo mật - mức tối thiểu cho mọi sản phẩm
7. Dữ liệu chỉ ở thiết bị - đồng bộ trực tiếp giữa thiết bị
8. Checklist nghiệm thu

---

## 1. Mặc định khi cài lần đầu: ngôn ngữ và giao diện theo hệ thống

1. **Ngôn ngữ:** lần chạy đầu (chưa có lựa chọn đã lưu) sản phẩm `MUST` dùng **ngôn ngữ của hệ điều hành / trình
   duyệt** (`Accept-Language`, `navigator.languages`, `Locale.getDefault()`, `GetUserDefaultUILanguage`,
   `QLocale::system()`, `Platform.localeName`...).
   - Hệ thống dùng ngôn ngữ sản phẩm CHƯA hỗ trợ ⇒ dùng **tiếng Anh** nếu có, không thì **tiếng Việt**.
   - Mọi sản phẩm `MUST` có tối thiểu **tiếng Việt + tiếng Anh**; chuỗi giao diện nằm trong tệp dịch (ARB, `.resx`,
     `.ts` của Qt, JSON i18n...), `MUST NOT` viết cứng trong mã.
   - Người dùng đổi ngôn ngữ trong Cài đặt ⇒ lưu lại và thắng ngôn ngữ hệ thống từ đó. Có lựa chọn "Theo hệ thống"
     để quay về hành vi mặc định.
   - Website: chỉ tự chọn theo `Accept-Language` ở lần vào đầu; KHÔNG chuyển hướng ép buộc theo IP.
2. **Giao diện (màu):** lần chạy đầu `MUST` là **Hệ thống** - đi theo chế độ sáng/tối của hệ điều hành và đổi ngay
   khi hệ điều hành đổi. Thay mặc định "Tối" của v3.4.0 (`DESIGN_SYSTEM.md` mục 1, `ECOSYSTEM_IDENTITY.md` mục 4.1).
   Người dùng chọn Sáng/Tối ⇒ lưu lại.
3. Định dạng ngày giờ, số, tiền tệ theo ngôn ngữ đang hiển thị (tiếng Việt vẫn theo `DESIGN_SYSTEM.md` mục 4).
4. Test bắt buộc: một test khởi động với ngôn ngữ hệ thống `vi`, `en` và một ngôn ngữ chưa hỗ trợ (ví dụ `ja`) ⇒
   giao diện đúng thứ tự ở khoản 1; một test chế độ hệ thống sáng/tối ⇒ đúng bảng màu.

## 2. Nền tảng: Website → Windows → Android (v5.0.0, ADR-0009)

Mục tiêu cuối vẫn là cài được trên mọi hệ điều hành mà không bị cảnh báo, cách ly hay tự xoá tệp (`DISTRIBUTION_TRUST.md`), nhưng
**thứ tự là tuyệt đối** (chủ dự án 02/12/2026): website giới thiệu riêng → Windows hoàn thiện (`.exe` cài theo người dùng + lệnh
`winget`/`scoop`) → Android. **Linux, macOS, iOS dừng ngay** - chỉ làm khi chủ dự án ấn định thời gian; riêng **Lotus Share** làm
Linux song song. Bảng theo loại sản phẩm, cổng Windows → Android và cách hỏi lịch: [`LANGUAGE_SELECTION.md`](LANGUAGE_SELECTION.md)
mục 5.3 + ADR-0009.

| Nền tảng | Trạng thái 02/12/2026 | Việc |
| --- | --- | --- |
| Website sản phẩm | Cloudflare Pages/Workers 0 đồng | Luôn có, mục 5.1 |
| Windows | Microsoft Store cá nhân 0 đồng; winget/Scoop | Ưu tiên 1: `.exe` + winget/Scoop + (tuỳ chọn) MSIX Store. **Một target `x64`** - ARM64 chỉ khi ngoại lệ (driver, thành phần nạp vào tiến trình ARM64 gốc, tải nặng có số đo) + ADR repo + chủ dự án duyệt (ADR-0009 2.2.1) |
| Android | Có **Google Play Console** | Ưu tiên 2, sau cổng Windows. Tài khoản cá nhân mới phải **thử nghiệm kín** trước bản chính thức (`STORE_SUBMISSION.md` 4.1) |
| Linux | Có kho APT/RPM ký GPG | **Dừng** (trừ Lotus Share). Gói đã phát hành giữ, bản kê `paused: true` |
| macOS, iOS | Chưa có Mac, chưa có Apple Developer Program | **Dừng ngay**: không dựng, không CI `macos-*`, không phát hành. Bản đã phát hành giữ, `paused: true` |

### 2.1. iOS/macOS khi chủ dự án ấn định thời gian

Quy trình kỹ thuật cũ (dựng `.ipa` không ký trên CI macOS, thử iPhone qua Apple ID miễn phí, TestFlight, notarize) giữ ở
[`APPLE_CICD.md`](APPLE_CICD.md), `STORE_SUBMISSION.md` 4.3, `DISTRIBUTION_TRUST.md` 1.2 - **chỉ dùng sau khi** chủ dự án ấn định ngày
cho sản phẩm đó (ADR-0009 mục 4). Trước đó chỉ giữ khả năng chuyển: lõi không phụ thuộc nền tảng, bundle id chốt sẵn, không API riêng
của Apple ở lõi. `MUST NOT` chứng chỉ doanh nghiệp, dịch vụ "ký IPA" bên thứ ba, phân phối `.ipa` cho người khác cài.

### 2.2. Tinh gọn nhưng không đổi lấy độ chính xác (v5.4.0, phiếu `KN5`)

Ưu tiên thời gian xây dựng/phát triển, **trừ** độ chính xác của sản phẩm: sản phẩm có chuyển đổi/xuất định dạng `MUST` giữ đúng chữ,
đường kẻ, hình, bố cục như tệp gốc; mọi tối ưu build/gói chạy bộ so sánh trước/sau trên tệp mẫu thật, kết quả đổi ⇒ không gộp
(`TESTING_QUALITY.md` mục 10). Mỗi cặp định dạng một đường chuyển chính; bỏ tính năng ngoài đối tượng mục tiêu; bỏ tính năng người dùng
đang thấy ⇒ di trú cài đặt + CHANGELOG + website (`TESTING_QUALITY.md` mục 11).

## 3. Không quảng cáo - chỉ gói Pro và Ủng hộ

1. Sản phẩm TsuMIND `MUST NOT` gắn quảng cáo dưới mọi hình thức: SDK quảng cáo (AdMob, Meta Audience Network, Unity Ads,
   AppLovin...), quảng cáo xen kẽ / thưởng / biểu ngữ, liên kết tiếp thị liên kết, theo dõi quảng cáo (IDFA/AAID,
   `com.google.android.gms.permission.AD_ID`). Repo đang có SDK quảng cáo `MUST` gỡ ở bản phát hành kế tiếp.
   - Lý do: không quảng cáo thì không cần quyền theo dõi, tờ khai An toàn dữ liệu và nhãn quyền riêng tư gọn hơn, ít lý
     do bị cửa hàng/antivirus từ chối hơn, và sản phẩm không phát sinh chi phí vận hành quảng cáo.
   - Tờ khai cửa hàng: Play Console "Ứng dụng có chứa quảng cáo không?" = **Không**; App Store nhãn quyền riêng tư không
     có mục "Quảng cáo của bên thứ ba".
2. **Nguồn thu duy nhất** là:
   - **Gói Pro** theo **kỳ 1 năm**, **không tự gia hạn** - người dùng chủ động gia hạn, gia hạn sớm được cộng dồn thời
     hạn (quyết định chủ dự án 20/11/2026, mục 7.2). Tính năng cốt lõi `MUST` dùng được miễn phí; Pro chỉ mở tính năng
     nâng cao. Không có "mua một lần" trừ khi chủ dự án quyết riêng.
   - **Nút Ủng hộ (Donate)**: tự nguyện, không bắt buộc, không làm phiền (không popup nhắc, không đếm ngược).
   - Gói, giá, mã sản phẩm cửa hàng và quyền lợi Pro: mục 3.7.1 và 7. Ngoại lệ duy nhất được nhắc bằng hộp thoại là
     nhắc gia hạn / hết kỳ Pro ở mục 7.6.
3. **Thanh toán đúng kênh của từng nền tảng** (vi phạm là lý do bị gỡ app hay gặp nhất):

   | Nơi người dùng mua | Pro (kỳ 1 năm, không tự gia hạn) | Ủng hộ |
   | --- | --- | --- |
   | App tải từ **Google Play** | **Google Play Billing** (thuê bao `tsudev_pro`, gói cơ sở **trả trước** `nam` P1Y - không tự gia hạn, gia hạn bằng nạp thêm) | **Google Play Billing** (sản phẩm tiêu hao "Ủng hộ") - đã chốt 19/11/2026, mục 4.3 |
   | App từ **App Store** (2027) | **In-App Purchase** Non-Renewing Subscription | IAP (tip) hoặc ẩn hẳn - theo phiếu `20261112-02` |
   | Website, app desktop tải trực tiếp, winget/Scoop/APT/Homebrew, APK ngoài Play | Thanh toán trên **tsudev.com** (VietQR có xác nhận tự động/thủ công), không nhúng cổng thanh toán vào app | Trang `tsudev.com/ung-ho` (VietQR) |
   | Microsoft Store | App desktop được dùng thanh toán ngoài: mở trang tsudev.com | Như website |

4. **Quyền lợi kiểm trên thiết bị, không tài khoản** (v5.0.0, ADR-0008 2.4). Kênh cửa hàng: app hỏi thư viện cửa hàng trên
   thiết bị (Play Billing `queryPurchasesAsync`, Microsoft Store `StoreContext`); kênh ngoài cửa hàng: giấy phép `.tsulic` ký Ed25519
   kiểm ngoại tuyến (mục 7.4). Không gửi biên nhận về máy chủ TsuMIND. Hết hạn ⇒ về miễn phí, KHÔNG xoá dữ liệu người dùng. Mỗi thiết
   bị nhập giấy phép riêng (không đồng bộ quyền lợi qua mạng).
5. Hiển thị giá: theo giá cửa hàng trả về (Play/App Store tự quy đổi tiền tệ); trên web hiển thị VNĐ đã gồm thuế.
   Điều khoản (giá, thời hạn 1 năm, không tự gia hạn, điều gì xảy ra khi hết hạn) `MUST` hiện TRƯỚC nút mua - yêu cầu
   của cả Google và Apple; nội dung nguyên văn ở mục 7.5.
6. Hoàn tiền, huỷ: theo chính sách của kênh mua; ghi rõ ở trang Điều khoản của tsudev.com.

### 3.7. Pro là gói tự nguyện ủng hộ tác giả (v1.3.0 - chủ dự án 25/11/2026, phiếu `20261125-PRO3`)

**Định hướng:** mọi phần mềm/tool/app/trò chơi TsuMIND **miễn phí, mã nguồn mở, không quảng cáo**, để cộng đồng dùng và
đóng góp trên GitHub. Không ai phải mua gì để dùng đủ tính năng cốt lõi. **TsuMIND Pro** (490.000 ₫ / 1 năm, mục 7.2) là
cách người dùng **tự chọn** ủng hộ tác giả và dự án; đổi lại tài khoản nhận vài quyền lợi **thêm**, không lấy đi gì của
bản miễn phí.

#### 3.7.1. Quyền lợi Pro - danh sách đóng

| Mã | Quyền lợi | Nơi kiểm | Ghi chú |
| --- | --- | --- | --- |
| **Q1** | **Huy hiệu Pro** trên thiết bị (Giới thiệu, Cài đặt - mục 4) | Trong app: thư viện cửa hàng hoặc `.tsulic` (ADR-0008 2.4) | Ẩn/hiện được; không có hồ sơ công khai |
| **Q2** | **Giao diện Pro**: bộ chủ đề màu bổ sung, biểu tượng app thay thế (nơi nền tảng hỗ trợ), khung ảnh đại diện | Trong app, theo quyền lợi kiểm trên thiết bị | 5 chủ đề trong `tokens/pro-themes.json` (`DESIGN_SYSTEM.md` mục 1.3) qua `tsumind_ui` / `@tsumind/ui`; repo không tự chế |

- Thêm quyền lợi riêng của một sản phẩm ⇒ ADR của repo + chủ dự án duyệt, và nó `MUST` là **tiện nghi thêm**, không
  phải tính năng cốt lõi đang/sắp có ở bản miễn phí.
- `MUST` miễn phí mãi, KHÔNG bao giờ là Pro: chế độ Sáng/Tối/Hệ thống, cỡ chữ, tương phản cao, giảm chuyển động, mọi hỗ
  trợ tiếp cận (`ACCESSIBILITY.md`), ngôn ngữ, xuất/nhập/sao lưu **ra tệp**, bảo mật (khoá app, mã hoá cục bộ), cập
  nhật bảo mật.
- Giao diện Pro chỉ **thêm** lựa chọn. `MUST NOT` làm giao diện miễn phí kém đi (không làm mờ, không chèn khung khoá,
  không watermark, không gắn chữ "nâng cấp" lên mọi nút). Chủ đề Pro vẫn đạt tương phản WCAG như bảng chính.
- Huy hiệu Pro `MUST NOT` dùng dấu tích/khiên hay chữ "Đã xác minh" - Pro không phải xác minh danh tính.

#### 3.7.2. Mời mua - không thao túng

- Lối vào Pro chỉ ở: **Tài khoản / Cài đặt**, màn **Giới thiệu**, trang `tsudev.com/pro`, và hộp thoại nhắc gia hạn/hết kỳ
  đã duyệt (mục 7.6). `MUST NOT` chèn lời mời Pro giữa luồng làm việc chính, màn khởi động, thông báo đẩy, email tiếp thị.
- `MUST NOT`: đếm ngược, "giảm giá chỉ hôm nay", giá gạch giả, nút "Không, tôi không muốn ủng hộ" kiểu bêu riếu
  (confirmshaming), chọn sẵn Pro, ẩn nút đóng.
- Giá hiển thị đủ và một lần: **490.000 ₫ / 1 năm, đã gồm thuế** (web) hoặc giá cửa hàng trả về (Play/App Store).

#### 3.7.3. Màn mua - nội dung bắt buộc (mọi kênh)

Theo thứ tự, TRƯỚC nút thanh toán:

1. **Câu định vị** (nguyên văn):
   - vi: "Ứng dụng TsuMIND miễn phí; dự án gắn nhãn OPEN công khai mã nguồn trên GitHub. TsuMIND Pro không bắt buộc:
     bạn chọn Pro để ủng hộ tác giả duy trì và phát triển dự án, đổi lại tài khoản nhận thêm các quyền lợi dưới đây."
   - en: "TsuMIND apps are free; projects labelled OPEN publish their source code on GitHub. TsuMIND Pro is optional:
     choose Pro to support the author in maintaining and developing the project, and your account gets the extra
     benefits below."
   - (v1.4.1, chủ dự án duyệt 25/11/2026) thay câu (tên cũ) "Mọi ứng dụng TsuDEV miễn phí và mã nguồn mở" vì có dự án PRIVATE
     (mục 3.7.7). Mọi nơi hiển thị câu này `MUST` dùng nguyên văn mới.
2. Danh sách quyền lợi **đang hoạt động thật** (Q1-Q2; quyền lợi chưa làm xong `MUST NOT` hiện).
3. Điều khoản kỳ hạn nguyên văn mục 7.5 + liên kết **Chính sách thanh toán, hoàn tiền và khiếu nại**
   (`tsudev.com/chinh-sach-thanh-toan`) và Điều khoản.
4. **Ô xác nhận** (web/desktop/APK ngoài cửa hàng - nút thanh toán bị vô hiệu tới khi đánh dấu; Play/App Store - đánh
   dấu trước khi mở luồng mua của cửa hàng), không chọn sẵn:
   - vi: "Tôi hiểu TsuMIND Pro là gói dịch vụ trả phí không bắt buộc, có thời hạn 1 năm và không tự gia hạn."
   - en: "I understand TsuMIND Pro is an optional paid plan that lasts 1 year and does not renew automatically."

#### 3.7.4. Gọi đúng tên - không khai sai về pháp lý

- Người mua Pro **nhận quyền lợi**, nên về pháp luật đó là **mua dịch vụ số**, không phải quyên góp. Văn bản pháp lý,
  hoá đơn, biên nhận, tờ khai cửa hàng gọi Pro là **"gói dịch vụ"**. Lời "ủng hộ tác giả" chỉ là lý do/tinh thần, đặt
  cạnh, không thay tên gọi.
- **Ủng hộ** (20.000-200.000 ₫) mới là đóng góp tự nguyện: chỉ có huy hiệu Ủng hộ, không mở khoá gì (mục 4.3).
- `MUST NOT` dùng trong nội dung công khai (website, app, cửa hàng, README) khi TsuMIND chưa có pháp nhân tương ứng:
  "tổ chức phi lợi nhuận", "non-profit organization", "quỹ từ thiện", "quyên góp được khấu trừ thuế", "tax-deductible".
  Được dùng: "miễn phí", "mã nguồn mở", "không quảng cáo", "không vì quảng cáo hay bán dữ liệu".

#### 3.7.5. Nghĩa vụ pháp lý (Việt Nam)

- **Chỉ `tsudev.com` nhận thanh toán web** cho Pro/Ủng hộ của cả hệ (mục 3.3). Website sản phẩm khác `MUST NOT` tự
  nhận tiền (QR, chuyển khoản, cổng thanh toán) - chỉ liên kết tới `tsudev.com/pro?app=<client_id>` /
  `tsudev.com/ung-ho?app=<client_id>`.
- `tsudev.com` `MUST` thông báo website TMĐT với Bộ Công Thương (online.gov.vn; phiếu `20261124-DK2`) và giữ trang
  `/chinh-sach-thanh-toan`, `/terms`, `/privacy`, thông tin chủ sở hữu ở chân trang khớp với hồ sơ đã nộp. Đổi giá,
  quyền lợi, kênh thanh toán ⇒ cập nhật trang + khai sửa đổi hồ sơ BCT.
- **Logo "Đã thông báo Bộ Công Thương"** chỉ hiện trên **đúng tên miền đã được duyệt**, bằng mã nhúng/liên kết do cổng
  cấp (trang xác minh trên online.gov.vn). Website khác của hệ `MUST NOT` hiện logo này (kể cả "cho đồng bộ"). Nhãn tin
  cậy cho mọi website: Tín nhiệm mạng (NCA) và bằng chứng kiểm chứng được ở trang `/security` (phiếu SEC2).
- Website/dự án **tự bán** hàng hoá/dịch vụ trong tương lai (vd. dịch vụ thiệp cưới, sản phẩm OCOP) `MUST` có hồ sơ BCT
  riêng **trước khi mở bán**; cho nhiều người bán cùng đăng bán (sàn) là loại **đăng ký** khác, có thể đòi hộ kinh
  doanh/doanh nghiệp ⇒ dừng, chủ dự án quyết.
- Doanh thu Pro/Ủng hộ do chủ dự án kê khai thuế; agent không tự khai, không tự hứa hẹn về thuế với người dùng.

#### 3.7.6. Mã nguồn mở và quyền lợi

- Mã kiểm Pro trong app là mã mở, `MUST NOT` làm rối/che giấu. Q1-Q2 chạy trên máy nên bản fork có thể tự bật - chấp nhận,
  đúng tinh thần mã nguồn mở (v5.0.0: không còn máy chủ quyền lợi).
- Bản fork không được dùng tên "TsuMIND Pro" và không được dùng khoá ký `.tsulic` hay bản kê phiên bản của TsuMIND cho người dùng
  của họ (Điều khoản sử dụng).

#### 3.7.7. Nhãn OPEN / PRIVATE (v1.4.0 - chủ dự án 25/11/2026, phiếu `20261125-ECO2`)

Mọi nơi giới thiệu dự án (tsudev.com `/apps`, trang chủ, website sản phẩm, trang "Giới thiệu" trong app) gắn đúng một
nhãn theo **trạng thái hiển thị thật của repo GitHub** chứa mã nguồn:

| Repo GitHub | Nhãn | Được hiện | `MUST NOT` |
| --- | --- | --- | --- |
| **Public** | **OPEN** | Nút/liên kết tới repo, Releases, giấy phép, "mã nguồn mở", số người đóng góp | - |
| **Private** | **PRIVATE** | Chỉ phần **giới thiệu**: tên, mô tả, ảnh, nền tảng, website sản phẩm, lệnh cài/tải từ kênh công khai (repo `*-releases` công khai, `PACKAGING.md`) | Nút/liên kết tới repo nguồn hay tổ chức chứa repo private, chữ "mã nguồn mở"/"open source", tệp mã nguồn đính kèm, liên kết studio/nội bộ |

- Nguồn sự thật là GitHub, **không khai tay**: build đọc `visibility` của từng repo (`gh api repos/<owner>/<repo>
  --jq .visibility`, chạy trong CI hoặc script chụp như `contributors.json`, không gọi GitHub lúc người dùng tải
  trang) và test chặn: khai `OPEN` mà repo private, hoặc `PRIVATE` mà còn liên kết repo. Repo đổi trạng thái ⇒ build
  kế tiếp tự đổi nhãn.
- Chuyển repo private → public là quyết định của chủ dự án (rà bí mật/lịch sử trước - `SECURITY_BASELINE`).
- Nhãn là thông tin, không phải nút: chữ hiển thị tiếng Anh `OPEN` / `PRIVATE`, nhãn đọc màn hình tiếng Việt ("mã nguồn
  mở" / "mã nguồn riêng tư"). Chữ trên nhãn `MUST` đạt **≥ 4.5:1 trên MỌI điểm** của nền (kể cả nền chuyển sắc và lớp
  kính), ở cả Sáng/Tối; hiệu ứng kính/bóng/chuyển động tắt khi `prefers-reduced-transparency`, `prefers-reduced-motion`,
  `prefers-contrast: more` (`ACCESSIBILITY.md`).
- Câu định vị mục 3.7.3 và mọi câu "miễn phí, mã nguồn mở" chỉ được nói về dự án mang nhãn **OPEN**.

### 3.8. Không thông báo làm phiền (v3.0.0 - chủ dự án 26/11/2026, phiếu `20261126-LG4`)

**Định hướng:** mọi sản phẩm TsuMIND không quảng cáo (mục 3) **và không làm phiền**: người dùng mở app là để làm việc của
họ, sản phẩm không tự chen vào để xin gì.

1. `MUST NOT` tự hiển thị (modal, toast, biểu ngữ, thông báo hệ điều hành, email, chấm đỏ) để: mời đăng nhập/liên kết
   tài khoản ([`AUTH_AND_ACCOUNT.md`](AUTH_AND_ACCOUNT.md) 14.4), mời mua/nâng cấp Pro, xin Ủng hộ, xin đánh giá app
   (kể cả In-App Review API của Play/App Store), giới thiệu tính năng mới bằng hộp thoại tự bật, mời theo dõi mạng xã
   hội/bản tin, khảo sát.
2. Lối vào cho các việc trên chỉ ở **chỗ cố định, thụ động** (Cài đặt, trang Giới thiệu, menu) hoặc **phản hồi cú bấm**
   của người dùng. "Có gì mới" chỉ ở ghi chú phát hành và mục Giới thiệu.
3. Thông báo hệ điều hành chỉ cho việc **người dùng đã tự bật** và gắn với dữ liệu của chính họ (vd. nhắc lịch họ tự đặt,
   tiến độ truyền tệp họ vừa bấm gửi); `MUST NOT` xin quyền thông báo ngay lần mở đầu - chỉ xin khi người dùng bật tính
   năng cần nó.
4. **Ngoại lệ có chủ đích** (giữ vì an toàn/pháp lý, không phải tiếp thị): modal khoá cập nhật bắt buộc và cảnh báo bản
   không chính thức ([`APP_INTEGRITY.md`](APP_INTEGRITY.md)); thông báo tài khoản `suspended` khi người dùng mở mục Tài
   khoản; nhắc gia hạn/hết kỳ Pro mục 7.6 (chỉ với người đã mua Pro, chủ dự án duyệt 20/11/2026).
5. Kiểm thử: dùng app ≥ 5 phiên (đồng hồ giả lập qua 30 ngày) ở trạng thái chưa đăng nhập, chưa Pro ⇒ 0 bề mặt ở điểm 1.

## 4. Huy hiệu Pro / Ủng hộ

> **v5.0.0 (ADR-0008)**: huy hiệu chỉ hiện **trên thiết bị** của người đã có quyền lợi (Giới thiệu, Cài đặt); không còn tài khoản, hồ
> sơ công khai hay "tên tài khoản". Nơi dưới đây nói "tài khoản"/"bình luận"/"trang hồ sơ" ⇒ đọc là "thiết bị có quyền lợi hợp lệ".

### 4.1. Ai có huy hiệu gì

| Trạng thái tài khoản | Huy hiệu mặc định | Người dùng chọn được |
| --- | --- | --- |
| Chỉ Pro (còn hạn) | **Pro** | Hiện / ẩn |
| Chỉ đã Ủng hộ | **Ủng hộ** | Hiện / ẩn |
| Pro + Ủng hộ | **Cả hai** (Pro trước, Ủng hộ sau) | `Pro` · `Ủng hộ` · `Cả hai` · `Ẩn` |
| Không | - | - |

- Lựa chọn lưu ở máy chủ quyền lợi (`badge_display`), đồng bộ mọi app và website. Cài đặt nằm ở **Tài khoản → Huy
  hiệu**, có xem trước trực tiếp.
- Huy hiệu hiện **ngay sau tên tài khoản** ở mọi chỗ tên xuất hiện: đầu trang/menu tài khoản, trang hồ sơ, bình luận,
  danh sách thành viên. KHÔNG hiện cho người khác những gì người dùng đã chọn ẩn.
- Pro hết hạn ⇒ huy hiệu Pro tắt; huy hiệu Ủng hộ là **vĩnh viễn** sau lần ủng hộ đã xác nhận đầu tiên.

### 4.2. Thiết kế (dùng chung - một component cho web, một cho Flutter/desktop)

- **Kích thước:** cao bằng **0,75 × chiều cao dòng** của tên đi kèm, tối thiểu 16 px, tối đa 20 px; bo tròn hoàn toàn
  (pill); khoảng cách tới tên 4-6 px; không đẩy tên xuống dòng (ẩn bớt chữ của tên trước, giữ nguyên huy hiệu).
- **Pro:** nền chuyển sắc **xanh lơ → xanh dương của logo** (`#30C8F0` → `#1E90FF`), chữ `PRO` đậm chữ hoa, mực tương
  phản ≥ 4.5:1 ở cả Sáng và Tối; hiệu ứng **ánh sáng lướt qua** (shimmer) chậm, một lần mỗi 6-8 giây.
- **Ủng hộ:** biểu tượng trái tim + chữ `Ủng hộ` (bản tiếng Anh `Supporter`), nền xanh ngọc nhạt / viền xanh ngọc
  (mã màu Sáng/Tối ở `assets/badges/README.md`), trái tim **đập nhẹ** khi rê chuột/chạm.
- **Chuyển động:** tôn trọng `prefers-reduced-motion` / "Giảm chuyển động" của hệ điều hành ⇒ tắt shimmer và nhịp đập;
  không nhấp nháy quá 3 lần/giây (WCAG 2.3.1).
- **Truy cập:** huy hiệu có nhãn đọc màn hình (`aria-label="Tài khoản Pro"`, `"Đã ủng hộ TsuMIND"`); không dùng màu
  làm tín hiệu duy nhất (có chữ/biểu tượng).
- Tài sản: SVG gốc trong `assets/badges/` của bộ quy ước (từ v3.9.0, kèm bảng màu + số đo tương phản) - repo con
  KHÔNG tự vẽ bản riêng.

### 4.3. Ràng buộc cửa hàng (đọc kỹ - đổi so với phiếu 20261112-02)

Phiếu `20261112-02` dựa trên điều kiện ủng hộ **không mở khoá gì** để được đặt liên kết ủng hộ ngoài Play. Huy hiệu
Ủng hộ là một quyền lợi số (dù chỉ hiển thị), nên:

- **Website, desktop tải trực tiếp, APK ngoài Play, Microsoft Store:** ủng hộ qua `tsudev.com/ung-ho` (VietQR có mã nội
  dung chuyển khoản gắn với tài khoản, ví dụ `TSU <mã-ngắn>`); chủ dự án xác nhận trong trang quản trị (0 đồng) hoặc
  webhook ngân hàng khi có giải pháp 0 đồng cố định ⇒ cấp huy hiệu.
- **App từ Google Play - ĐÃ CHỐT (chủ dự án 19/11/2026): Google Play Billing.** Nút Ủng hộ trong bản Play `MUST` dùng
  sản phẩm tiêu hao "Ủng hộ" (vài mức) của Play Billing; biên nhận xác minh phía máy chủ rồi mới cấp huy hiệu. Bản Play
  `MUST NOT` có liên kết/QR ủng hộ ra web (thay quy tắc "nút mở trang web" của phiếu `20261112-02` cho riêng bản Play).
  Lý do chọn: phương án "giữ liên kết web, không nhắc huy hiệu" vẫn để tài khoản nhận huy hiệu từ khoản tiền ngoài Play
  rồi hiện trong app Play - Google có thể coi là lách billing; Play Billing không có rủi ro đó, đổi lại Google thu phí
  dịch vụ trên khoản ủng hộ.
- **App Store (2027):** chỉ IAP; không có liên kết ủng hộ ra ngoài.
- Huy hiệu có được từ bất kỳ kênh nào vẫn **hiển thị** ở mọi app (đó là dữ liệu tài khoản, không phải mua trong app).
- Phiên phát hành bản di động `MUST` đọc lại chính sách thanh toán của Google/Apple và ghi ngày đối chiếu (như phiếu
  `20261112-02` mục 4). Đây không phải tư vấn pháp lý.

## 5. Website của từng sản phẩm: hình ảnh và video

Mọi website sản phẩm (`<ten>.tsudev.com`) `MUST` giới thiệu bằng hình, không chỉ bằng chữ:

| Khối | Tối thiểu | Ghi chú |
| --- | --- | --- |
| Hero | Ảnh chụp màn hình thật hoặc video/GIF ngắn của app đang chạy, cạnh tên + câu mô tả | Ảnh Sáng/Tối theo giao diện đang chọn (`<picture>` + `data-theme`) |
| Tính năng | Mỗi tính năng chính 1 ảnh/clip (3-6 tính năng) | Bố cục so le chữ - ảnh để cuộn không nhàm |
| Video giới thiệu | 1 video 30-90 giây | Tự lưu trữ (R2/GitHub Release) dạng MP4 H.264 + WebM, có `poster`, phụ đề `.vtt` tiếng Việt; nhúng YouTube chỉ khi dùng `youtube-nocookie.com` và CSP cho phép |
| Nền tảng | Ảnh trên từng nền tảng hỗ trợ (desktop, điện thoại) | Khung thiết bị đơn giản, không dùng ảnh nhãn hiệu thiết bị khi không được phép |
| Tải về | Biểu tượng nền tảng + nút tải / nút cửa hàng chính thức (huy hiệu Google Play, Microsoft Store đúng hướng dẫn thương hiệu của họ) | |

Kỹ thuật bắt buộc:

- Ảnh AVIF/WebP + PNG dự phòng, có `width`/`height` (không nhảy bố cục), `loading="lazy"` trừ ảnh hero, `alt` mô tả
  đúng nội dung. Video `preload="none"` hoặc `metadata`, `muted playsinline` nếu tự phát, KHÔNG tự phát có tiếng.
- Chuyển động khi cuộn (hiện dần) nhẹ, tắt khi `prefers-reduced-motion`.
- Ảnh chụp màn hình KHÔNG chứa dữ liệu thật của người dùng, khoá, token, email cá nhân.
- Cùng bộ ảnh dùng lại cho hồ sơ cửa hàng (Play: ảnh điện thoại ≥ 2 tấm, ảnh nổi bật 1024×500; Microsoft Store; App
  Store 2027) - lưu nguồn ở `docs/store/` hoặc `assets/store/` của repo.
- Trang `tsumind.com/apps` lấy ảnh đại diện sản phẩm từ website sản phẩm (đường dẫn cố định `/og-image.png`, `BRAND_ASSETS.md` 12).

### 5.1. Mỗi sản phẩm một website riêng, bố cục không trùng lặp (v4.0.0)

Chủ dự án chốt 02/12/2026 (phiếu `NN1`). Áp mọi phần mềm / công cụ / app / trò chơi phát hành cho người dùng; thư viện
nội bộ và repo hạ tầng không bắt buộc (giới thiệu trên trang danh bạ của trang chủ hệ sinh thái).

1. `MUST` có website riêng `<ten>.tsumind.com` **làm đầu tiên** (ADR-0009), trước bản phát hành công khai đầu tiên (tên miền
   `<ten>.tsudev.com` cũ giữ chuyển hướng theo `TSUMIND_MIGRATION.md`).
2. **Dùng chung lớp nền, riêng phần bản sắc.** Chung: token nền + lớp bản sắc `tokens/products/<ten>`, khối "Thuộc hệ sinh thái TsuMIND" (4.4), chân trang pháp lý, header bảo mật. Riêng:
   bố cục trang chủ - kiểu hero (ảnh lớn / thiết bị đặt nghiêng / bản chạy thử tương tác / video nền...), thứ tự và hình
   thức các khối, ảnh minh hoạ, chuyển động đặc trưng.
3. `MUST NOT` sao chép trang chủ của sản phẩm khác rồi đổi chữ/ảnh. Hai website `MUST` khác nhau ít nhất ở kiểu hero
   **và** bố cục khối tính năng. Mỗi repo khai bố cục trong `docs/ARCHITECTURE.md` mục "Website sản phẩm" (kiểu hero,
   thứ tự khối, điểm nhấn); phiên điều phối đối chiếu toàn hệ ở `logs/NN1_TRACKER.md` của bộ quy ước.
4. Khối bắt buộc: hero có hình (mục 5) · tính năng · nền tảng + tải về (ghi đúng trạng thái: "Có trên Windows" / "Android: sắp có" /
   "Linux, macOS, iOS: tạm dừng phát triển"; tệp `.exe` + lệnh `winget`/`scoop` có nút sao chép; không thu email chờ) · bảo mật và
   quyền riêng tư (dữ liệu tuyệt đối ở thiết bị, ADR-0008) · câu hỏi
   thường gặp · nhật ký phiên bản · `/privacy`, `/terms` (`LEGAL_COMPLIANCE.md`) · khối hệ sinh thái.
5. Kỹ thuật: tĩnh trước (Astro hoặc tương đương) trên Cloudflare Pages/Workers 0 đồng; ngân sách tốc độ
   `LANGUAGE_SELECTION.md` 5.1 (LCP ≤ 2,5 giây, JS ≤ 170 KB); CSP không `unsafe-inline` cho script, HSTS, `nosniff`,
   `frame-ancestors 'none'`, `Permissions-Policy` tối thiểu; SEO: `canonical`, Open Graph `/og-image.png` (1200×630, `BRAND_ASSETS.md` mục 12), `sitemap.xml`
   + `robots.txt` trỏ sitemap, `hreflang` vi/en, JSON-LD `SoftwareApplication` (đủ trường theo `CERTIFICATION.md` mục 2.2 - sản phẩm hiện ra khi
   tìm kiếm; xác minh Search Console/Bing do phiên điều phối làm một lần cho `tsumind.com`, repo sản phẩm không tự xác minh); tiếp cận theo `ACCESSIBILITY.md`; không SDK theo dõi bên thứ ba.
6. **Gọn gàng, tối giản** (v5.0.0, chủ dự án 02/12/2026): ít khối, nhiều khoảng trắng, một hành động chính mỗi màn; giao diện chuyên
   nghiệp, hiện đại, không trùng giao diện/khối tính năng với website khác. Website tĩnh, **không biểu mẫu gửi dữ liệu** (liên hệ bằng
   `mailto:`), không phân tích lưu lượng có cookie hay script bên thứ ba, phông chữ tự lưu trữ (ADR-0008).
7. **Đưa lên trang chủ hệ sinh thái** (v5.1.0, phiếu `PH3`): mỗi lần website sản phẩm dựng mới, ra mắt, đổi tên/URL/tagline/ảnh
   đại diện/trạng thái nền tảng hoặc phát hành phiên bản người dùng thấy được, phiên sản phẩm `MUST` gửi phiếu `WEB`
   (`AGENT_PROTOCOL.md` mục 7.2, mẫu `templates/PHIEU_WEBSITE_CHINH.md`) cho website chính `tsumind-org/tsumind`; phiên website chính
   cập nhật `tsumind.com/apps` sau khi đối chiếu. Phiên sản phẩm không tự sửa repo website chính.

## 6. Kiến trúc và bảo mật - mức tối thiểu cho mọi sản phẩm

Không thay thế [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) và `DISTRIBUTION_TRUST.md` mục 4; nhắc lại các điểm mọi
sản phẩm `MUST` có từ phiên bản đầu, không để "làm sau":

- Kiến trúc tách lớp: giao diện ↔ lõi nghiệp vụ (thuần, có test) ↔ hạ tầng (mạng, lưu trữ, nền tảng). Lõi không phụ
  thuộc nền tảng để dùng lại cho Android/iOS/desktop/web.
- Ngôn ngữ mạnh theo định hướng sản phẩm + kiến trúc bảo mật từ bản đầu (`THREAT_MODEL.md` trước mã, an toàn bộ nhớ cho
  mã đọc dữ liệu không tin cậy, cảnh báo = lỗi, crypto-agility): [`LANGUAGE_SELECTION.md`](LANGUAGE_SELECTION.md) mục 5.2.
- Dữ liệu nhạy cảm mã hoá khi lưu (Keystore/Keychain/DPAPI); đồng bộ chỉ trực tiếp giữa thiết bị (`LOCAL_SYNC.md`);
  chỉ TLS; ghim khoá ký cập nhật; chống can thiệp và bắt buộc cập nhật theo [`APP_INTEGRITY.md`](APP_INTEGRITY.md).
- **Không tài khoản/đăng nhập trong sản phẩm** (ADR-0008); Pro/Ủng hộ qua cửa hàng hoặc `.tsulic` kiểm ngoại tuyến (mục 7.4).
- Chuỗi cung ứng: phụ thuộc ghim phiên bản + lockfile, Dependabot, cổng audit trong CI, gitleaks, CodeQL, SBOM,
  Sigstore, chứng thực nguồn gốc dựng.
- Không thu thập dữ liệu; không SDK theo dõi/phân tích/crash; **không báo lỗi qua mạng** - "Xuất báo lỗi ra tệp" người dùng tự gửi
  (ADR-0008). Đường mạng chỉ E1-E5, khai ở `network-egress.json`, cổng `check-network-egress.sh` đạt.
- **App dùng WebView2 (Tauri, WinUI/WPF WebView2...)** (v5.2.0, ADR-0008 mục 2.7): `SHOULD` không giữ WebView chạy nền (tạo khi người
  dùng mở cửa sổ, đóng ⇒ huỷ) vì WebView2 Runtime giữ kết nối thẳng tới Microsoft mà app không tắt được; `MUST` bật cờ làm cứng, khai
  `os_components` trong `network-egress.json` và công bố ở `/privacy`.

## 7. Dữ liệu chỉ ở thiết bị - đồng bộ trực tiếp giữa thiết bị (v2.0.0)

Quyết định của chủ dự án ngày **25/11/2026** (thay quyết định 19/11/2026 "đồng bộ/sao lưu đám mây là Pro", phiếu
`20261125-SYN1`): dữ liệu người dùng **không bao giờ** lên internet, máy chủ TsuMIND hay tài khoản nền tảng thứ ba. Đồng
bộ giữa các thiết bị qua cùng Wi-Fi/Bluetooth/mã QR theo [`LOCAL_SYNC.md`](LOCAL_SYNC.md), **miễn phí cho mọi người**.
Quyền lợi Pro Q3 "đồng bộ + sao lưu đám mây" và dịch vụ TsuDEV Sync bị **bỏ**. Mọi sản phẩm chưa có người dùng thật trên
đường đồng bộ đám mây (TsuDEV Sync chưa deploy) ⇒ không cần ân hạn chuyển tiếp: gỡ ở bản phát hành kế tiếp, xoá dữ liệu
thử nghiệm trên máy chủ sản phẩm (nếu có).

### 7.1. Nguyên tắc kiến trúc

| # | Nguyên tắc | Cụ thể |
| --- | --- | --- |
| N1 | **Cục bộ trước** | Dữ liệu chính ở thiết bị: SQLite/SQLCipher (app), IndexedDB/OPFS (web), tệp cục bộ (desktop). Mọi thao tác ghi cục bộ rồi cập nhật giao diện ngay. Mục tiêu: phản hồi thao tác < 100 ms, cuộn/hoạt ảnh 60 khung/giây; việc nặng (mật mã, nhập tệp, báo cáo, đồng bộ) chạy ở isolate/worker/luồng nền |
| N2 | **Dữ liệu tuyệt đối ở thiết bị** (v5.0.0) | Áp cho MỌI người dùng. Mạng chỉ dùng cho danh sách đóng E1-E5 của [ADR-0008](adr/0008-du-lieu-tuyet-doi-o-thiet-bi.md): kiểm bản kê phiên bản, tải gói đã ký, cơ chế cửa hàng, mạng nội bộ, ngoại lệ chức năng chính có ADR. `MUST NOT` tài khoản, telemetry, báo lỗi qua mạng, tải dữ liệu/tệp/ảnh/danh bạ/vị trí lên máy chủ TsuMIND hay dịch vụ bên thứ ba (Drive, iCloud, OneDrive, Dropbox, GitHub...). Dữ liệu nhập từ ngoài (gói cấu hình kể cả đã ký, tệp, QR) `MUST NOT` tự bật tính năng có mạng - chỉ gợi ý, người dùng tự chọn (ADR-0008 mục 2.3 điểm 3) |
| N3 | **Đồng bộ = TsuLink** | Giữa hai thiết bị của người dùng, hai app đang mở, cùng mạng nội bộ; ghép đôi bằng QR/so mã số/BLE; TLS 1.3 hai chiều ghim vân tay (`LOCAL_SYNC.md`). Không máy chủ, không relay |
| N4 | **Quyền lợi kiểm trên thiết bị** (v5.0.0) | Không còn máy chủ quyền lợi. Pro/Ủng hộ: thư viện cửa hàng (Play Billing, Microsoft Store) hoặc chữ ký Ed25519 của `.tsulic` kiểm ngoại tuyến (ADR-0008 2.4). Quyền lợi chỉ là tiện nghi giao diện (Q1-Q2), không có gì trên máy chủ để bảo vệ |
| N5 | **Mang dữ liệu đi tự do** | Xuất/nhập **ra tệp** `.tsubak` (định dạng mở, mã hoá tuỳ chọn - `LOCAL_SYNC.md` mục 9) miễn phí mãi; không khoá dữ liệu của người dùng |
| N6 | **Bảo mật** | Theo `SECURITY_BASELINE.md` + mục 6 + `APP_INTEGRITY.md`: không mã cài đặt, `MUST NOT` IMEI/MAC/vân tay thiết bị. Mật mã chỉ dùng thư viện chuẩn (libsodium, RustCrypto, rustls, .NET BCL). Log cục bộ không chứa dữ liệu người dùng. Không SDK theo dõi/phân tích/crash |
| N7 | **0 đồng** | Không máy chủ nhận dữ liệu ⇒ không chi phí theo số người dùng; máy chủ của hệ chỉ phục vụ tệp tĩnh (bản kê có chữ ký, trang tải, website) trên hạn mức miễn phí (`FREE_TIER_STACK.md`) |
| N8 | Không quảng cáo | Giữ nguyên mục 3.1 |

### 7.2. Gói, giá và khi Pro hết hạn

- **Một gói "TsuMIND Pro" chung cho mọi sản phẩm** (quyền lợi theo cửa hàng hoặc `.tsulic`, không tài khoản - ADR-0008), **kỳ 1 năm: 490.000 ₫**
  (quyết định chủ dự án 20/11/2026). Ủng hộ 4 mức: **20.000 / 50.000 / 100.000 / 200.000 ₫**. Giá web đã gồm thuế;
  Play/App Store tự quy đổi tiền tệ theo mức tương đương. Không dùng thử miễn phí khi chủ dự án chưa duyệt. Không có gói
  mua một lần.
- Quyền lợi: **Q1 huy hiệu Pro, Q2 giao diện Pro** (mục 3.7.1) - danh sách đóng.
- **Thời hạn**: mỗi lần mua/gia hạn cộng **1 năm** (12 tháng theo lịch, giờ UTC) vào `pro_until`:
  `pro_until_mới = max(pro_until, bây giờ) + 1 năm`. **Không tự gia hạn ở mọi kênh** (Play: gói trả trước; App Store:
  Non-Renewing Subscription; web: VietQR). `pro_until` lấy từ hạn gói của cửa hàng hoặc trường `pro_until` trong `.tsulic` do chủ dự án ký (cộng 1 năm theo công thức trên).
- **Hết kỳ mà không gia hạn** ⇒ app trở về miễn phí: tắt huy hiệu Pro và giao diện Pro (app giữ lựa chọn chủ đề để
  dùng lại khi gia hạn); huy hiệu Ủng hộ giữ nguyên; mọi tính năng và dữ liệu trên thiết bị **không đổi**.
- Nhắc gia hạn trong app: mục 7.6. Không gửi thư nhắc (không giữ email người dùng trong hệ thống sản phẩm).

### 7.3. (Bỏ từ v2.0.0) Thông báo "nhiều thiết bị chưa có Pro"

Thông báo này mời mua Pro để đồng bộ đám mây - không còn ý nghĩa khi đồng bộ trực tiếp là miễn phí. `MUST` gỡ khỏi mọi
app (Flutter `ProNotice*`/`maybeShowProNotice` trong `tsumind_ui` ngừng dùng). Khoá cục bộ `tsu.pro_notice.last_shown`
`MAY` xoá ở lần chạy đầu của bản mới. (v5.0.0: không còn JWS/`devices_30d`.)

### 7.4. Hợp đồng chung (mọi repo `MUST` dùng đúng các định danh này, không tự đặt khác)

**Mã sản phẩm cửa hàng:**

| Nơi | Pro | Ủng hộ |
| --- | --- | --- |
| Google Play (từng app tạo cùng mã) | Thuê bao `tsudev_pro`, MỘT gói cơ sở **trả trước** `nam` (P1Y, không tự gia hạn, cho phép nạp thêm) | Tiêu hao `ung_ho_20k`, `ung_ho_50k`, `ung_ho_100k`, `ung_ho_200k` |
| App Store (2027) | Non-Renewing Subscription `com.tsudev.pro.nam` | Tiêu hao `com.tsudev.ung_ho.20k` … `com.tsudev.ung_ho.200k` |
| Web/desktop/APK ngoài Play/Microsoft Store | `https://tsudev.com/pro?app=<client_id>` (VietQR 1 năm, mã nội dung `TSU <mã 8 ký tự>`) | `https://tsudev.com/ung-ho?app=<client_id>` |

**Giấy phép ngoại tuyến `.tsulic`** (v5.0.0, kênh ngoài cửa hàng; ADR-0008 2.4): JSON chuẩn hoá (khoá sắp xếp, UTF-8, không khoảng
trắng) `{"v":1,"product":"<mã>|*","kind":"pro|donor","pro_until":0,"issued_at":0,"lic_id":"<128 bit base64url>"}` + chữ ký Ed25519
tách (`kid` = `tsu-lic-<năm>`), đóng gói `base64url(payload).base64url(sig).kid`. App kiểm chữ ký bằng khoá công khai ghim lúc dựng, so
`product`, `pro_until` và danh sách `revoked_lic` trong bản kê phiên bản. Nhập bằng chọn tệp, dán chuỗi hoặc quét QR. Không email/tên/
định danh thiết bị trong giấy phép. Trang mua web `tsumind.com/pro` (VietQR) - chủ dự án đối soát rồi gửi `.tsulic`; app chỉ mở trang
này bằng trình duyệt, không kèm tham số định danh.

#### 7.4.1. (LỊCH SỬ - không áp dụng từ v5.0.0, ADR-0008) Hợp đồng máy chủ quyền lợi

Giữ để đọc mã cũ và gỡ đúng chỗ. `MUST NOT` dùng cho mã mới: `obfuscatedAccountId`, JWS quyền lợi, DPoP, `X-Tsu-Installation`,
`/api/me/entitlements`, `/api/rp/*`, HTTP `402 pro_required`.

Luồng mua Play: `obfuscatedAccountId` = base64url(SHA-256(`tsudev-pro|` + `sub`)), 43 ký tự (giới hạn 64). Biên nhận
**chỉ** được xác minh ở máy chủ quyền lợi tsudev.com - không ở app, không ở máy chủ sản phẩm.

**JWS quyền lợi** (ES256, header `typ` = `tsu-ent+jwt`, ký bằng khoá OIDC của tsudev.com; kiểm bằng JWKS
`https://tsudev.com/oidc/jwks` - lấy từ discovery `https://tsudev.com/oidc/.well-known/openid-configuration`, chọn khoá
theo `kid`):

```json
{ "iss": "https://tsudev.com/oidc", "sub": "<id tài khoản>", "aud": "<client_id>", "iat": 0, "exp": 0,
  "pro_until": 0, "pro_source": "play|appstore|web|null", "donor": false,
  "badge": "pro|donor|both|none", "devices_30d": 1, "cnf": { "jkt": "<thumbprint khoá thiết bị>" } }
```

- `exp` ≤ `iat` + 7 ngày. App đệm JWS, quá `exp` ⇒ coi là miễn phí. Bên kiểm `MUST` kiểm `iss`, `aud` = `client_id`
  của mình, `exp`, và chỉ nhận `alg` = `ES256`.
- `badge` là kết quả SAU khi áp `badge_display`. `pro_until` = 0 nghĩa là chưa từng có Pro; Pro còn hạn khi
  `pro_until` > giờ hiện tại.
- Lấy JWS (thân trả về `{"jws": "<compact>"}`, `Cache-Control: no-store`): app có access token TsuMIND ⇒
  `GET https://tsudev.com/api/me/entitlements` (scope `tsudev.entitlements`, thiếu ⇒ `403 insufficient_scope`). App
  đăng nhập qua máy chủ sản phẩm (RP) ⇒ máy chủ đó gọi `GET https://tsudev.com/api/rp/entitlements/{sub}` với
  `Authorization: Bearer <client assertion>` - JWT ES256 kiểu `private_key_jwt` (RFC 7523): `iss` = `sub` = `client_id`,
  `aud` = `https://tsudev.com/api/rp/entitlements`, `exp` ≤ 300 giây, `jti` dùng một lần. Gửi biên nhận Play qua
  `POST https://tsudev.com/api/rp/entitlements/play` (cùng xác thực).
- Mã cài đặt gửi trong header `X-Tsu-Installation` (`AUTH_AND_ACCOUNT.md` mục 14.3); phiên bản app trong `X-Tsu-App`
  (`APP_INTEGRITY.md` mục 2.1).
- **Gắn khoá thiết bị (DPoP, RFC 9449) - `MUST` từ v2.0.0**: app tạo khoá P-256 riêng mỗi cài đặt trong kho khoá an
  toàn của nền tảng (Android: khoá có Key Attestation - `APP_INTEGRITY.md` mục 3), gửi header `DPoP` khi gọi
  `GET /api/me/entitlements`; tsudev.com chỉ cấp JWS cho `jkt` đã đăng ký (và đã chứng thực ở nền tảng có chứng thực),
  thêm `cnf.jkt`. Máy chủ nhận JWS có `cnf.jkt` `MUST` đòi `Authorization: DPoP <jws>` + bằng chứng `DPoP` hợp lệ
  (`htm`, `htu`, `iat` ±60 giây, `jti` một lần, `ath`).
- Không có Pro ở tính năng đòi Pro trên máy chủ ⇒ HTTP **402** `{"error":"pro_required"}`; app gặp mã này ⇒ hiện màn
  Pro, không thử lại.
- Các phần của v1.x chỉ phục vụ đồng bộ đám mây - JWS gửi thẳng lên máy chủ đồng bộ (`iat` ≤ 24 giờ), kênh trạng thái
  `POST /api/rp/entitlements/status`, xoá dữ liệu đám mây sau 90 ngày, thư viện `tsusync`/`TsuSync`/`@tsudev/sync`,
  repo `tsudev-org/tsusync` - **bị bỏ**. tsudev.com `MAY` giữ kênh trạng thái cho RP khác tới khi không còn ai gọi.

### 7.5. Giao diện huy hiệu và điều khoản trên màn mua

- Huy hiệu: Flutter `TsuBadge` trong gói `tsumind_ui` (`tsumind-org/tsumind-ui-flutter`), web `<TsuBadge>` trong
  `@tsumind/ui`; desktop .NET/Rust/C++ vẽ lại từ SVG ở `assets/badges/` của bộ quy ước (không tự thiết kế).
- Màn **Pro / Ủng hộ**: điều khoản đứng TRƯỚC nút mua, nguyên văn (vi): "TsuMIND Pro {giá} cho 1 năm, KHÔNG tự gia hạn.
  Gia hạn sớm được cộng thêm 1 năm vào thời hạn còn lại. Hết hạn mà chưa gia hạn, tài khoản trở về bản miễn phí: huy
  hiệu và giao diện Pro tắt; mọi tính năng và dữ liệu trên thiết bị vẫn giữ nguyên."
  - (en): "TsuMIND Pro {price} for 1 year, does NOT renew automatically. Renewing early adds 1 year to your remaining
  time. If it expires without renewal, your account returns to the free version: the Pro badge and Pro themes are
  turned off; all features and data on your devices stay intact."

### 7.6. Nhắc gia hạn và khi hết kỳ Pro

Quyết định chủ dự án 20/11/2026 (nội dung đổi 25/11/2026 vì bỏ Q3). Nguồn thời hạn (v5.0.0): hạn gói cửa hàng (thư viện cửa hàng
trên thiết bị) hoặc `pro_until` của `.tsulic` hợp lệ (mục 7.4); không có quyền lợi hợp lệ ⇒ không hiện gì ở mục này (coi như miễn phí).

- **Nhắc gia hạn** - điều kiện: 0 < `pro_until` - bây giờ ≤ **7 ngày**. Hiện **mỗi lần mở app** (khởi động mới, hoặc
  quay lại app sau ≥ 30 phút ở nền), tối đa một lần cho mỗi lần mở; đóng được, không chặn dùng app, không hiện giữa lúc
  đang nhập liệu. `{n}` = số ngày còn lại làm tròn lên (≥ 1), `{ngày}`/`{date}` = ngày hết hạn theo giờ máy, dạng
  DD/MM/YYYY (vi) / theo ngôn ngữ (en). Nội dung nguyên văn:

  | | vi | en |
  | --- | --- | --- |
  | Tiêu đề | Gia hạn TsuMIND Pro | Renew TsuMIND Pro |
  | Thân | Gói TsuMIND Pro của bạn hết hạn sau {n} ngày (ngày {ngày}). Gia hạn để giữ huy hiệu và giao diện Pro. Nếu không gia hạn, tài khoản sẽ trở về bản miễn phí; mọi tính năng và dữ liệu trên thiết bị vẫn giữ nguyên. | Your TsuMIND Pro expires in {n} days (on {date}). Renew to keep the Pro badge and Pro themes. If you don't renew, your account returns to the free version; all features and data on your devices stay intact. |
  | Nút chính | Gia hạn | Renew |
  | Nút phụ | Để sau | Later |

- **Khi hết kỳ** - điều kiện: `pro_until` ≤ bây giờ và quyền lợi trước đó trên thiết bị từng có Pro. Hiện **một lần** cho mỗi
  giá trị `pro_until` (khoá cục bộ `tsu.pro_expired.notified_until` = `pro_until` đã báo, giây Unix):

  | | vi | en |
  | --- | --- | --- |
  | Tiêu đề | TsuMIND Pro đã hết hạn | TsuMIND Pro has expired |
  | Thân | Tài khoản đã trở về bản miễn phí: huy hiệu và giao diện Pro đã tắt. Mọi tính năng và dữ liệu trên thiết bị vẫn giữ nguyên. | Your account is back on the free version: the Pro badge and Pro themes are off. All features and data on your devices stay intact. |
  | Nút chính | Gia hạn | Renew |
  | Nút phụ | Đóng | Close |

- **Kênh nút "Gia hạn"**: Play/App Store ⇒ luồng IAP gói `nam`; ngoài cửa hàng ⇒ mở `tsumind.com/pro` trong trình duyệt (không tham số định danh); bản
  Play `MUST NOT` dẫn ra thanh toán web (mục 4.3).
- Đây là ngoại lệ có chủ đích của mục 3.2 (nhắc **Pro**, chủ dự án duyệt 20/11/2026), chỉ trong đúng điều kiện trên.
- **Test bắt buộc** (6 ca): còn 8 ngày ⇒ không nhắc; còn 7 ngày ⇒ nhắc; mở app 2 lần trong 7 ngày cuối ⇒ nhắc 2 lần, quay
  lại sau < 30 phút ⇒ không nhắc lại; hết hạn ⇒ báo hết kỳ đúng một lần, mở lại ⇒ không báo nữa; gia hạn (quyền lợi mới có
  `pro_until` xa hơn) ⇒ thôi nhắc, lần hết kỳ sau báo lại; quyền lợi hết hạn khi ngoại tuyến ⇒ không nhắc, không lỗi.
- Thành phần dùng chung: Flutter `ProRenewalNotice` trong `tsumind_ui`, web trong `@tsumind/ui`; desktop .NET/Rust/C++
  dùng đúng nội dung và điều kiện trên.

### 7.7. (LỊCH SỬ từ v5.0.0) Đăng nhập tài khoản

Bỏ theo ADR-0008 (chủ dự án 02/12/2026, D-NB1): sản phẩm **không có** tài khoản/đăng nhập. Sản phẩm đã phát hành có đăng nhập ⇒ bản kế
tiếp gỡ; dữ liệu tài khoản trên máy chủ xoá theo Luật Bảo vệ dữ liệu cá nhân 91/2025/QH15 (thông báo trước, cho xuất nếu người dùng yêu
cầu, ghi nhật ký xoá - ADR-0008 mục 3). Trang `/privacy` của sản phẩm nêu: không thu thập, không gửi dữ liệu người dùng; mạng chỉ dùng để
kiểm phiên bản/tải bản cập nhật; mua qua cửa hàng chịu chính sách của cửa hàng. Bảng dữ liệu tài khoản v2.0.0 xem lịch sử git.

## 8. Checklist nghiệm thu

- [ ] Lần chạy đầu: ngôn ngữ = ngôn ngữ hệ thống (dự phòng EN rồi VI), giao diện = Hệ thống; có test (mục 1.4).
- [ ] Có tiếng Việt + tiếng Anh, không chuỗi viết cứng.
- [ ] Không SDK quảng cáo, không quyền `AD_ID`; tờ khai cửa hàng "không quảng cáo".
- [ ] Không thông báo làm phiền (mục 3.8): 0 lời mời đăng nhập/Pro/Ủng hộ/đánh giá tự hiện; không xin quyền thông báo lúc mở đầu.
- [ ] Pro kỳ 1 năm, không tự gia hạn, qua đúng kênh (mục 3.3, 7.4); không còn mã `thang`; quyền lợi xác minh trên thiết bị
  (cửa hàng hoặc `.tsulic`, ADR-0008); hết hạn ⇒ về bản miễn phí, không mất dữ liệu.
- [ ] Huy hiệu Pro/Ủng hộ đúng bảng 4.1, có lựa chọn hiển thị, tôn trọng giảm chuyển động.
- [ ] Bản Play: ủng hộ cấp huy hiệu đi qua Play Billing (mục 4.3).
- [ ] Pro đúng mục 3.7: chỉ quyền lợi Q1-Q2 đang chạy thật; tiếp cận/Sáng-Tối/xuất tệp vẫn miễn phí; lối vào Pro chỉ ở
  chỗ cho phép, không thao túng; màn mua có câu định vị + điều khoản + ô xác nhận (vi/en); website sản phẩm không tự
  nhận tiền; không hiện logo BCT trên tên miền chưa được duyệt; không chữ "phi lợi nhuận/non-profit".
- [ ] Thứ tự nền tảng (mục 2, ADR-0009): Website → Windows (`.exe` + winget/Scoop) → Android; không job CI macOS/iOS (cổng 5g); Linux/macOS/iOS chỉ khi có `Lịch nền tảng (ADR-0009)` do chủ dự án ấn định.
- [ ] Website sản phẩm có hero có hình, ảnh từng tính năng, video giới thiệu, ảnh theo nền tảng (mục 5).
- [ ] Website sản phẩm riêng `<ten>.tsumind.com` làm đầu tiên (ADR-0009), tối giản, đủ khối bắt buộc, bố cục đã khai và không trùng sản phẩm khác (mục 5.1).
- [ ] Ngắt mạng (chế độ máy bay) vẫn đủ mọi tính năng trừ kiểm cập nhật; **0 byte dữ liệu người dùng rời máy** (đo bằng proxy: chỉ
  E1-E5 của ADR-0008); `network-egress.json` + `check-network-egress.sh` đạt.
- [ ] Không còn mã đồng bộ/sao lưu đám mây, không thư viện `tsusync`, không thông báo "nhiều thiết bị" (mục 7.3).
- [ ] Đồng bộ giữa thiết bị qua TsuLink đạt `LOCAL_SYNC.md` mục 10 (nếu sản phẩm có dữ liệu người dùng); xuất/nhập
  `.tsubak` có test.
- [ ] Cổng phiên bản + modal khoá + cập nhật một chạm đạt `APP_INTEGRITY.md` mục 8.
- [ ] Pro hết hạn ⇒ tắt Q1/Q2, không mất dữ liệu, không mất tính năng (mục 7.2).
- [ ] Nhắc gia hạn 7 ngày cuối mỗi lần mở app + báo hết kỳ một lần, đúng nội dung v2.0.0, đủ 6 test (mục 7.6).
- [ ] Định danh cửa hàng đúng mục 7.4, `.tsulic` kiểm ngoại tuyến + `revoked_lic`; điều khoản đứng trước nút mua (mục 7.5).
- [ ] Không tài khoản/đăng nhập, không báo lỗi qua mạng; `/privacy` nêu đúng mục 7.7 (v5.0.0).
- [ ] Số đo phản hồi thao tác chính < 100 ms ghi trong PR (N1).
- [ ] Phiếu rà soát bảo mật + THREAT_MODEL cập nhật (giả mạo `.tsulic`/biên nhận cửa hàng, app bị sửa, ghép đôi giả, liệt kê thiết bị, đường mạng ngoài E1-E5).
