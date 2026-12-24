# CHÍNH SÁCH SẢN PHẨM TOÀN HỆ TSUMIND (v8.1.0)

> Áp dụng cho MỌI phần mềm / tool / app / trò chơi / website sản phẩm của hệ sinh thái TsuMIND, ở mọi giai đoạn xây
> dựng và phát triển. Quyết định của chủ dự án ngày **19/11/2026**. Tài liệu này nói **sản phẩm phải như thế nào**;
> **v8.1.0** (24/12/2026, bộ quy ước v13.143.0, chủ dự án, [ADR-0051](adr/0051-giao-dien-website-dung-chung.md)): mục 5.1 - website các sản phẩm được dùng chung một giao diện.
> **v8.0.0** (23/12/2026, bộ quy ước v13.128.0, chủ dự án yêu cầu trực tiếp, phiếu `HD-0251`, [ADR-0047](adr/0047-khong-nhan-tien-ung-ho.md)): **gỡ mọi hình thức donate, ủng hộ,
> đồng hành** khỏi sản phẩm (mục 3, 3.7), bãi bỏ ADR-0038; cổng `check-ung-ho.py`. Mục 3.10 thêm chữ giới thiệu, mô tả về GitHub.
>
> **v7.8.0** (23/12/2026, bộ quy ước v13.126.0, chủ dự án yêu cầu trực tiếp, phiếu `HD-0248`, [ADR-0046](adr/0046-han-che-tiep-can-ma-nguon-va-giay-phep-agpl.md)): gỡ GitHub
> Sponsors, lệnh cài không ghi địa chỉ GitHub, kiểm cả trang đang chạy, giấy phép AGPL-3.0 (mục 3.10).
>
> **v7.7.0** (23/12/2026, bộ quy ước v13.123.0, phiếu `XD-0088` từ tsutmylink, [ADR-0044](adr/0044-he-thong-lam-viec-nhom-cua-to-chuc.md)): app có tên ở mục 4 ADR-0044 được có tài khoản do tổ chức
> cấp và máy chủ giữ dữ liệu công việc của tổ chức đó (N2).
>
> **v7.6.0** (16/12/2026, bộ quy ước v13.102.0, phiếu `HD-0227` + `HD-0225`, chủ dự án yêu cầu trực tiếp, [ADR-0038](adr/0038-dong-hanh-thay-ung-ho-va-trang-moi-ca-phe.md)): chữ
> **"Đồng hành"** thay "Ủng hộ" trên bề mặt người dùng thấy (đường dẫn `/ung-ho` giữ nguyên); trang `tsumind.com/ung-ho` thành "Mời tác giả ly
> cà phê" (mục 3.7.8); ngoại lệ ADR-0036 cho đúng một liên kết GitHub Sponsors trên trang đó (mục 3.10 điểm 6a).
>
> **v7.5.0** (16/12/2026, bộ quy ước v13.101.0, phiếu `XD-0075` từ tsutmylink, chủ dự án duyệt, ADR-0037): `tsutmylink` tách khỏi UBND -
> không còn sản phẩm nào được đăng nhập; app đó được tải danh bạ công khai có chữ ký, sửa từ trang quản trị riêng. Mục 3.9 điểm 5, 7, N2.
>
> **v7.4.0** (16/12/2026, bộ quy ước v13.99.0, phiếu `HD-0220` từ tsumind, chủ dự án yêu cầu 16/12/2026, ADR-0036): mục 3.10 MỚI - bề mặt người
> dùng thấy `MUST NOT` dẫn tới repo/Org GitHub của hệ; giữ URL lớp máy (updater, winget, Scoop) và lệnh cài sao chép được; 3.7.7 nhãn OPEN không
> còn liên kết repo; 3.9 bỏ `github.com` khỏi danh sách trắng mở ngoài app.
>
> **v7.3.0** (15/12/2026, bộ quy ước v13.96.0, phiếu `XD-0068` từ tsutmylink, chủ dự án xác nhận): ngoại lệ đăng nhập duy nhất - app công vụ
> dùng định danh đơn vị chủ quản (ADR-0035) (v7.5.0: không còn sản phẩm nào dùng).
>
> **v7.2.0** (11/12/2026, bộ quy ước v13.85.0, phiếu `XD-0047` từ tsutmylink): mục 3.9 điểm 5 MỚI - ngoại lệ có điều kiện cho liên kết là
> DỮ LIỆU của người dùng/đơn vị mà mở liên kết là chức năng chính của sản phẩm (danh bạ liên kết, dấu trang, trình đọc RSS): miễn danh sách
> trắng tên miền + modal, giữ kiểm cú pháp, bắt buộc ADR; mẫu `UNG_HO_VA_MO_NGOAI_APP.md` mục 3.1.
>
> **v7.1.0** (10/12/2026, bộ quy ước v13.79.0, phiếu `HD-0151` từ tsutmylink, chủ dự án yêu cầu trực tiếp 10/12/2026): mục 5.1 điểm 4a
> MỚI - website, app, README, hồ sơ cửa hàng chỉ hiện nền tảng đang phát triển; không thẻ/modal/ghi chú "Tạm dừng phát triển" của
> Linux/macOS/iOS đã dừng; cổng `scripts/check-nen-tang-dung.py`. ADR-0009 mục 2.4 điểm 2a.
>
> **v7.0.0** (10/12/2026, bộ quy ước v13.73.0, [ADR-0030](adr/0030-go-pro-chi-ung-ho-mo-ngoai-app-qua-modal.md), phiếu `HD-0090` +
> `HD-0091`): **gỡ hẳn TsuMIND Pro** - không bán gì, không quyền lợi đổi lấy tiền, không huy hiệu; chỉ còn nút "Ủng hộ" mở modal "Ủng hộ
> tính năng mới" dẫn tới `tsumind.com/ung-ho` (bản Play/App Store không có nút); mục 3.9 MỚI - mọi lối ra ngoài app qua modal xác nhận +
> danh sách trắng URL. Mục 3, 3.7, 4, 6, 7.1, 7.2-7.6, 8 theo đó.
>
> **v6.0.0** (04/12/2026, bộ quy ước v13.37.0, ADR-0021): mục 1 - sản phẩm chỉ tiếng Việt (bỏ "tối thiểu vi + en"), bản đã phát hành
> gỡ EN ở lần phát hành kế; mục 4.1, 5.1, 8 theo đó.
>
> **v5.5.0** (04/12/2026, bộ quy ước v13.32.0, phiếu `HD-0008`): mục 7.4 - chốt byte được ký, lược đồ và vector kiểm chéo của `.tsulic`.
>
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
3. Không quảng cáo, không bán gì, không nhận ủng hộ (3.7: không donate; 3.8: không thông báo làm phiền; 3.9: modal trước khi ra ngoài app)
4. (Bỏ từ v7.0.0) Huy hiệu
5. Website của từng sản phẩm: hình ảnh và video
6. Kiến trúc và bảo mật - mức tối thiểu cho mọi sản phẩm
7. Dữ liệu chỉ ở thiết bị - đồng bộ trực tiếp giữa thiết bị
8. Checklist nghiệm thu

---

## 1. Mặc định khi cài lần đầu: ngôn ngữ và giao diện theo hệ thống

1. **Ngôn ngữ: chỉ tiếng Việt** (v6.0.0, ADR-0021, chủ dự án 04/12/2026 - thay quy tắc "tối thiểu vi + en"):
   - Sản phẩm `MUST` chỉ có **tiếng Việt** cho tới khi chủ dự án duyệt Phase "thêm ngôn ngữ" (ADR-0021 mục 3.3: phát hành thương mại,
     3 tháng liên tiếp >= 1.000 lượt tải mới/tháng, >= 20 % lượt tải ngoài Việt Nam hoặc có yêu cầu ngôn ngữ - agent gợi ý kèm số liệu).
   - Lần chạy đầu luôn tiếng Việt, không dò ngôn ngữ hệ thống, không mục "Ngôn ngữ" trong Cài đặt. Website: `lang="vi"`, không
     `hreflang`, không trang `/en`. Hồ sơ cửa hàng, winget, Scoop: ngôn ngữ mặc định `vi-VN`.
   - Chuỗi giao diện nằm trong **một tệp chuỗi `vi`** (ARB, `.resx`, `.ts` của Qt, JSON i18n...), `MUST NOT` viết cứng trong mã -
     thêm ngôn ngữ sau này chỉ là thêm một tệp.
   - Sản phẩm đã phát hành có vi/en: gỡ EN ở **lần phát hành kế** (PR riêng `refactor(i18n)`); chuỗi mới không dịch EN; lựa chọn đã lưu
     `en` ⇒ coi như tiếng Việt. Repo fork giữ bản dịch kế thừa nguyên văn từ upstream, chỉ đổi mặc định sang tiếng Việt (ADR-0021 3.2).
2. **Giao diện (màu):** lần chạy đầu `MUST` là **Hệ thống** - đi theo chế độ sáng/tối của hệ điều hành và đổi ngay
   khi hệ điều hành đổi. Thay mặc định "Tối" của v3.4.0 (`DESIGN_SYSTEM.md` mục 1, `ECOSYSTEM_IDENTITY.md` mục 4.1).
   Người dùng chọn Sáng/Tối ⇒ lưu lại.
3. Định dạng ngày giờ, số, tiền tệ theo tiếng Việt (`DESIGN_SYSTEM.md` mục 4).
4. Test bắt buộc: một test khởi động với ngôn ngữ hệ thống `en` ⇒ giao diện vẫn tiếng Việt; một test chế độ hệ thống sáng/tối ⇒ đúng
   bảng màu.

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

## 3. Không quảng cáo, không bán gì, không nhận ủng hộ (v8.0.0, ADR-0030, ADR-0047)

1. Sản phẩm TsuMIND `MUST NOT` gắn quảng cáo dưới mọi hình thức: SDK quảng cáo (AdMob, Meta Audience Network, Unity Ads,
   AppLovin...), quảng cáo xen kẽ / thưởng / biểu ngữ, liên kết tiếp thị liên kết, theo dõi quảng cáo (IDFA/AAID,
   `com.google.android.gms.permission.AD_ID`). Repo đang có SDK quảng cáo `MUST` gỡ ở bản phát hành kế tiếp.
   - Lý do: không quảng cáo thì không cần quyền theo dõi, tờ khai An toàn dữ liệu và nhãn quyền riêng tư gọn hơn, ít lý
     do bị cửa hàng/antivirus từ chối hơn, và sản phẩm không phát sinh chi phí vận hành quảng cáo.
   - Tờ khai cửa hàng: Play Console "Ứng dụng có chứa quảng cáo không?" = **Không**; App Store nhãn quyền riêng tư không
     có mục "Quảng cáo của bên thứ ba".
2. **Không bán gì** (v7.0.0, chủ dự án 10/12/2026): mọi tính năng miễn phí cho mọi người. Không gói trả phí, không mua trong ứng dụng,
   không quyền lợi nào đổi lấy tiền (kể cả huy hiệu, chủ đề màu, biểu tượng). TsuMIND Pro (v1.3.0-v6.0.0) **đã gỡ**: repo còn mã Pro
   (màn mua, kiểm giấy phép `.tsulic`, Play Billing/IAP, mã sản phẩm cửa hàng, chủ đề/huy hiệu Pro, nhắc gia hạn, chuỗi "Pro") `MUST`
   gỡ ở lần phát hành kế; không di trú quyền lợi vì chưa ai mua. Tờ khai cửa hàng: "Không có mua hàng trong ứng dụng".
3. **Không nhận tiền ủng hộ** (v8.0.0, ADR-0047): xem mục 3.7.

### 3.7. Không donate, ủng hộ, đồng hành (v8.0.0 - chủ dự án 23/12/2026, [ADR-0047](adr/0047-khong-nhan-tien-ung-ho.md), phiếu `HD-0251`)

1. Website, app, cửa hàng, README, ghi chú phát hành `MUST NOT` có nút, liên kết, mã QR, số tài khoản, lời mời hay lời cảm ơn về donate, ủng hộ, đồng hành, tài trợ.
   Repo `MUST NOT` có `FUNDING.yml`. Phần còn sót `MUST` gỡ ở bản phát hành kế.
2. `https://tsumind.com/ung-ho` chuyển về trang chủ, giữ vô thời hạn vì app đã cài còn mở. Cần lối liên hệ thì dẫn `https://tsumind.com/hop-tac/<id>`.
3. Giữ nguyên: lịch sử, lớp máy, thông báo bản quyền của dự án gốc và nội dung không phải lời kêu gọi (danh mục chi tiêu, quét VietQR, "ứng dụng đồng hành"). Bảng đủ: ADR-0047 mục 3.
4. Cổng: `.standards/scripts/check-ung-ho.py` (mục 5s `check-standards.sh`) - LƯU Ý tới hết 31/01/2027, TRƯỢT từ 01/02/2027. Miễn theo dòng `UNGHO-MAY: <lý do>`, theo tệp
   `.standards-ung-ho-bo-qua`; bắt buộc có lý do.

#### 3.7.4. Không khai sai về pháp lý

- `MUST NOT` dùng trong nội dung công khai (website, app, cửa hàng, README) khi TsuMIND chưa có pháp nhân tương ứng: "tổ chức phi lợi nhuận", "non-profit organization",
  "quỹ từ thiện". Được dùng: "miễn phí", "mã nguồn mở" (chỉ dự án OPEN), "không quảng cáo", "không thu thập dữ liệu".

#### 3.7.5. Nghĩa vụ pháp lý (Việt Nam)

- Hồ sơ thông báo website TMĐT với Bộ Công Thương (phiếu `20261124-DK2`) được lập vì `tsumind.com` từng bán Pro. Nay không bán, không nhận tiền: giữ, khai sửa đổi
  hay thôi hồ sơ là việc chủ dự án quyết `[OWNER]` (`LEGAL_COMPLIANCE.md`); agent không tự kết luận. Trong lúc chờ, `tsumind.com` giữ các
  trang `/terms`, `/privacy`, thông tin chủ sở hữu ở chân trang khớp hồ sơ đã nộp.
- **Logo "Đã thông báo Bộ Công Thương"** chỉ hiện trên **đúng tên miền đã được duyệt**, bằng mã nhúng/liên kết do cổng
  cấp (trang xác minh trên online.gov.vn). Website khác của hệ `MUST NOT` hiện logo này (kể cả "cho đồng bộ"). Nhãn tin
  cậy cho mọi website: Tín nhiệm mạng (NCA) và bằng chứng kiểm chứng được ở trang `/security` (phiếu SEC2).
- Website/dự án **tự bán** hàng hoá/dịch vụ trong tương lai (vd. dịch vụ thiệp cưới, sản phẩm OCOP) `MUST` có ADR + hồ sơ BCT riêng
  **trước khi mở bán**; cho nhiều người bán cùng đăng bán (sàn) là loại **đăng ký** khác, có thể đòi hộ kinh doanh/doanh nghiệp ⇒ dừng,
  chủ dự án quyết.

#### 3.7.6. Bản fork

- Bản fork `MUST NOT` dùng tên/biểu tượng TsuMIND, bản kê phiên bản hay khoá ký của TsuMIND (Điều khoản sử dụng).

#### 3.7.7. Nhãn OPEN / PRIVATE (v1.4.0 - chủ dự án 25/11/2026, phiếu `20261125-ECO2`)

Mọi nơi giới thiệu dự án (tsumind.com `/apps`, trang chủ, website sản phẩm, trang "Giới thiệu" trong app) gắn đúng một
nhãn theo **trạng thái hiển thị thật của repo GitHub** chứa mã nguồn:

| Repo GitHub | Nhãn | Được hiện | `MUST NOT` |
| --- | --- | --- | --- |
| **Public** | **OPEN** | Tên giấy phép, chữ "mã nguồn mở", số người đóng góp (không liên kết), lệnh cài sao chép được (mục 3.10 điểm 3) | Nút/liên kết/biểu tượng tới repo, Org, Releases, hồ sơ GitHub (mục 3.10, từ v7.4.0) |
| **Private** | **PRIVATE** | Chỉ phần **giới thiệu**: tên, mô tả, ảnh, nền tảng, website sản phẩm, lệnh cài/tải từ kênh công khai (repo `*-releases` công khai, `PACKAGING.md`) | Nút/liên kết tới repo nguồn hay tổ chức chứa repo private (và mọi liên kết GitHub của hệ, mục 3.10), chữ "mã nguồn mở"/"open source", tệp mã nguồn đính kèm, liên kết studio/nội bộ |

- Nguồn sự thật là GitHub, **không khai tay**: build đọc `visibility` của từng repo (`gh api repos/<owner>/<repo>
  --jq .visibility`, chạy trong CI hoặc script chụp như `contributors.json`, không gọi GitHub lúc người dùng tải
  trang) và test chặn: khai `OPEN` mà repo private, hoặc có liên kết tới GitHub của hệ ở BẤT KỲ nhãn nào (đổi chiều từ v7.4.0 - trước đó
  OPEN được liên kết repo). Repo đổi trạng thái ⇒ build kế tiếp tự đổi nhãn.
- Chuyển repo private → public là quyết định của chủ dự án (rà bí mật/lịch sử trước - `SECURITY_BASELINE`).
- Nhãn là thông tin, không phải nút: chữ hiển thị tiếng Anh `OPEN` / `PRIVATE`, nhãn đọc màn hình tiếng Việt ("mã nguồn
  mở" / "mã nguồn riêng tư"). Chữ trên nhãn `MUST` đạt **≥ 4.5:1 trên MỌI điểm** của nền (kể cả nền chuyển sắc và lớp
  kính), ở cả Sáng/Tối; hiệu ứng kính/bóng/chuyển động tắt khi `prefers-reduced-transparency`, `prefers-reduced-motion`,
  `prefers-contrast: more` (`ACCESSIBILITY.md`).
- Mọi câu "mã nguồn mở" chỉ được nói về dự án mang nhãn **OPEN**.
### 3.8. Không thông báo làm phiền (v3.0.0 - chủ dự án 26/11/2026, phiếu `20261126-LG4`)

**Định hướng:** mọi sản phẩm TsuMIND không quảng cáo (mục 3) **và không làm phiền**: người dùng mở app là để làm việc của
họ, sản phẩm không tự chen vào để xin gì.

1. `MUST NOT` tự hiển thị (modal, toast, biểu ngữ, thông báo hệ điều hành, email, chấm đỏ) để: mời đăng nhập/liên kết
   tài khoản ([`AUTH_AND_ACCOUNT.md`](AUTH_AND_ACCOUNT.md) 14.4), mời mua bất cứ thứ gì, xin đánh giá app
   (kể cả In-App Review API của Play/App Store), giới thiệu tính năng mới bằng hộp thoại tự bật, mời theo dõi mạng xã
   hội/bản tin, khảo sát.
2. Lối vào cho các việc trên chỉ ở **chỗ cố định, thụ động** (Cài đặt, trang Giới thiệu, menu) hoặc **phản hồi cú bấm**
   của người dùng. "Có gì mới" chỉ ở ghi chú phát hành và mục Giới thiệu.
3. Thông báo hệ điều hành chỉ cho việc **người dùng đã tự bật** và gắn với dữ liệu của chính họ (vd. nhắc lịch họ tự đặt,
   tiến độ truyền tệp họ vừa bấm gửi); `MUST NOT` xin quyền thông báo ngay lần mở đầu - chỉ xin khi người dùng bật tính
   năng cần nó. Trên Android 13+, bấm "Cập nhật" cũng là lúc được xin (`APP_INTEGRITY.md` mục 2.7.2).
4. **Ngoại lệ có chủ đích** (giữ vì an toàn/pháp lý, không phải tiếp thị): modal khoá cập nhật bắt buộc và cảnh báo bản
   không chính thức ([`APP_INTEGRITY.md`](APP_INTEGRITY.md)); thông báo tài khoản `suspended` khi người dùng mở mục Tài
   khoản. (Nhắc gia hạn Pro bỏ từ v7.0.0.)
5. Kiểm thử: dùng app ≥ 5 phiên (đồng hồ giả lập qua 30 ngày) ⇒ 0 bề mặt ở điểm 1.


### 3.9. Mọi lối ra ngoài app qua modal xác nhận (v7.0.0 - chủ dự án 25/11 + 10/12/2026, ADR-0030, phiếu `HD-0091`)

Bấm nhầm không được đưa người dùng ra khỏi app. Áp cho app điện thoại, máy tính và web dạng app (PWA); không áp cho liên kết thường
trong website.

1. Mọi hành động dẫn ra ngoài app (trình duyệt, cửa hàng, ứng dụng khác) - "Trang chủ tsumind.com", "Trang sản phẩm", "Ghi chú phát
   hành", "Mã nguồn tương ứng" (trang trên miền TsuMIND, mục 3.10 điểm 5), "Đánh giá trên cửa hàng"... - `MUST` qua **modal xác nhận**: tiêu đề nói đích, một câu mô tả việc sẽ xảy
   ra, địa chỉ đầy đủ (tên miền in đậm), nút chính "Mở <đích>" + nút "Huỷ". Focus mặc định ở "Huỷ"; Esc/nút quay lại/chạm ngoài = Huỷ.
   Không có "Đừng hỏi lại".
2. Chỉ mở URL khớp **danh sách trắng ghim trong mã**: `https` tới `tsumind.com`, `*.tsumind.com` (so theo nhãn tên miền), trang cửa hàng của chính app; hoặc scheme cửa hàng trong danh sách đóng (`market://details`,
   `ms-windows-store://pdp`). Từ v7.4.0 `github.com` KHÔNG còn trong danh sách trắng (mục 3.10; app gỡ ở bản phát hành kế). Mở đúng chuỗi tuần tự hoá lại từ URL đã phân tích. URL ngoài danh sách (kể cả tới từ bản kê có chữ ký, tệp
   nhập, QR) ⇒ không mở. Mục đích: app không bị lợi dụng làm đường chuyển hướng; vì vậy mọi host `*.tsumind.com` `MUST NOT` có chuyển hướng
   mở và bản ghi DNS trỏ dịch vụ bên ngoài `MUST` gỡ khi bỏ dịch vụ.
3. Nút "Cập nhật" của modal khoá cập nhật bắt buộc (`APP_INTEGRITY.md`) nằm trong luồng cập nhật một chạm, không phải lối ra ngoài app ⇒
   không thêm modal; nếu nó mở trình duyệt tới trang tải thì vẫn phải qua danh sách trắng ở điểm 2.
4. Nội dung nguyên văn, hành vi, bảng ca test và thành phần dùng chung (Flutter `tsumind_ui`, Tauri, C#):
   [`templates/MO_NGOAI_APP.md`](templates/MO_NGOAI_APP.md) mục 3-4 (ca test ở mục 3 điểm 9). Test là `MUST`.
5. **Ngoại lệ: liên kết là dữ liệu của người dùng/đơn vị** (v7.2.0, phiếu `XD-0047`). Điểm 1-2 áp cho lối ra do CHÍNH app quyết định (đích
   cố định). Khi mở liên kết do người dùng/đơn vị nhập là chức năng chính của sản phẩm (danh bạ liên kết, dấu trang, trình đọc RSS) và URL
   không thể ghim tên miền, sản phẩm được miễn danh sách trắng tên miền và modal cho đúng các liên kết đó, với đủ ba điều kiện `MUST`:
   (a) hành động mở là thao tác chủ động của người dùng trên chính liên kết đó (bấm "Mở" trên thẻ), không bao giờ tự mở; (b) vẫn qua đủ kiểm
   cú pháp ở mẫu mục 3 điểm 5 (chuỗi gốc ASCII, không `\`, authority không `%`, chỉ `https`, không `userinfo` kể cả `@` rỗng, không dấu chấm
   cuối, không `xn--`, mở chuỗi tuần tự hoá lại) và có ca test; (c) repo `MUST` có ADR ghi phạm vi ngoại lệ. Lối ra của chính app (cập nhật,
   tải bản chính thức, trang sản phẩm) vẫn đúng điểm 1-2; liên kết nhập từ nguồn ngoài chưa được người dùng xác nhận (tệp nhập, QR,
   bản kê) vẫn qua danh sách trắng hoặc phải được người dùng chấp nhận trước khi lưu. Riêng danh bạ có chữ ký của sản phẩm có tên trong
   [ADR-0037](adr/0037-danh-ba-ky-so-va-may-chu-quan-tri-rieng.md) (v7.5.0): chữ ký đạt thì không cần người dùng chấp nhận từng mục, nhưng
   vẫn đủ (a), (b), (c) và thẻ hiện tên miền đích.

### 3.10. Không dẫn tới GitHub của hệ trên bề mặt người dùng thấy (v7.4.0 - chủ dự án 16/12/2026, ADR-0036, phiếu `HD-0220`)

Mục đích: hạn chế người ngoài tìm tới, xem, sao chép, tấn công repo/Org, trong khi repo vẫn Public để dùng tính năng bảo mật miễn phí của
GitHub. Đây KHÔNG là biện pháp bảo mật (ADR-0036 mục 3): mọi rào hiện có giữ nguyên.

1. Bề mặt người dùng thấy (website mọi `*.tsumind.com`, giao diện app, trang cửa hàng, email, ghi chú phát hành hiển thị trong app/web, ảnh
   chụp, mã QR, `sameAs` JSON-LD, `security.txt`) `MUST NOT` có liên kết, nút, biểu tượng hay địa chỉ dạng chữ tới repo/Org/tài khoản GitHub
   của hệ: `github.com/<chủ>`, `raw.githubusercontent.com/<chủ>`, `codeload.github.com/<chủ>`, `<chủ>.github.io`, chuỗi `<chủ>/<repo>`
   (`<chủ>`: `tsumind-org`, `tsudev-org`, `tsudev-tsudev`, `tsumind-tsudev`, `tsumind-dev`, `nguyentrangtinhsu`, `TsuGameLabs`, `TsuTmyLINK`, org mới).
   Gồm cả huy hiệu, nút "Mã nguồn"/"Releases"/"Báo lỗi trên GitHub", hồ sơ đội ngũ/người đóng góp dẫn GitHub.
1a. **Cả chữ, không chỉ liên kết** (v8.0.0, ADR-0047 mục 2 điểm 6): `MUST NOT` giới thiệu hay mô tả GitHub, vd. "mã nguồn trên GitHub", tên hoặc biểu tượng GitHub trong danh sách
   công nghệ. Trang quyền riêng tư vẫn khai đúng kết nối đang có thật; ghi công dự án gốc giữ nguyên.
2. **Lớp máy giữ nguyên**: endpoint updater, trường `url` bản kê phiên bản, URL tệp cài trong manifest winget/Scoop/Homebrew, `catalog.json`
   của bucket/tap, `install.ps1`/`install.sh`, `network-egress.json`. App `MUST NOT` hiện/mở các URL đó cho người dùng: "Ghi chú phát hành",
   "Tải thủ công" mở trang trên `tsumind.com`/website sản phẩm. Trường hiển thị của manifest (`homepage` Scoop, `PackageUrl`, `PublisherUrl`,
   `ReleaseNotesUrl`, `LicenseUrl` winget) `MUST` trỏ website TsuMIND từ bản phát hành kế.
3. **Lệnh cài không ghi địa chỉ GitHub** (v7.8.0, ADR-0046 mục 2.1 điểm 2): dùng đúng bảng lệnh ở `PACKAGING.md` mục 8, chữ trong khối mã có nút
   chép, `MUST NOT` là liên kết bấm được.
4. Đường thay thế: Tải về/Ghi chú phát hành ⇒ trang trên miền TsuMIND; báo lỗ hổng ⇒ email bảo mật (`security.txt`: `Contact: mailto:` +
   `Policy:` trên `tsumind.com`); kiểm tệp ⇒ SHA-256 + chữ ký công bố trên website (`DISTRIBUTION_TRUST.md` mục 2).
5. Giấy phép copyleft buộc chỉ nơi lấy mã nguồn tương ứng (AGPL-3.0 mục 13, GPL, MPL, bản fork) ⇒ trang "Mã nguồn tương ứng" trên miền TsuMIND
   phát gói mã nguồn đúng phiên bản (tệp trên `tsumind.com` hoặc chuyển hướng cố định tới tệp đính kèm Release, không tới trang repo). Chưa có
   trang ⇒ giữ dòng chỉ nguồn mà giấy phép bắt buộc, miễn trừ CÓ HẠN ở cổng. Ghi công/NOTICE của bên thứ ba giữ nguyên văn.
6. Ngoài phạm vi: liên kết tới repo bên thứ ba; tệp nằm trong repo (README, CONTRIBUTING, SECURITY.md, `docs/`, workflow); hồ sơ nộp duyệt;
   đăng nhập GitHub OAuth; liên kết là dữ liệu người dùng (3.9 điểm 5).
6a. (Bỏ từ v7.8.0, ADR-0046) Ngoại lệ GitHub Sponsors.
7. `MUST NOT` viết câu chữ khiến người dùng hiểu sai (vd. "mã nguồn riêng tư" khi repo Public).
7a. **Nội dung động** (v7.4.1, kinh nghiệm website chính HD-0220): URL đến từ cơ sở dữ liệu, CMS, API, bản chụp dữ liệu lúc build (vd. `repoUrl`,
   `externalUrl`) cổng tĩnh KHÔNG thấy ⇒ lớp hiển thị `MUST` lọc trước khi dựng liên kết (hàm kiểm URL GitHub của hệ, mẫu `isEcosystemGithubUrl`
   ở tsumind PR #688) và có test; dữ liệu cũ trong DB dọn bằng migration/seed mới.
8. Cổng: `.standards/scripts/check-lien-ket-github.py` (mục 5n `check-standards.sh`) - LƯU Ý tới hết 31/01/2027, TRƯỢT từ 01/02/2027. Miễn trừ
   theo dòng: `GHLINK-MAY: <URL dùng vào việc gì>` (lớp máy, vĩnh viễn), `GHLINK-EXCEPTION: <lý do> hạn DD/MM/YYYY` (BẮT BUỘC hạn, <= 180 ngày); theo tệp:
   `.standards-lien-ket-github-bo-qua` ở gốc repo (`<tệp cụ thể>[ :: <chuỗi>]  # máy: <lý do>` hoặc `<glob>  # <lý do> hạn DD/MM/YYYY`).
   Dòng có liên kết bấm được không nhận `GHLINK-MAY`. Áp ở bản phát hành kế
   của từng repo (phiếu con `HD-0220.<repo>`).
9. **Kiểm trang đang chạy** (v7.8.0): sau mỗi lần deploy và mỗi bản phát hành, `python3 -I .standards/scripts/quet-lien-ket-web.py <tên miền>` `MUST` ĐẠT.
   Dòng chỉ nguồn theo điểm 5 và khai báo kết nối mạng ở trang quyền riêng tư: khai bằng `--bo-qua '<địa chỉ>=<lý do>'`.
10. **Giấy phép** (v7.8.0): mã do TsuMIND viết ở repo Public dùng `AGPL-3.0-only`; phạm vi và ngoại lệ ở ADR-0046 mục 2.3.

## 4. (Bỏ từ v7.0.0) Huy hiệu

Không còn quyền lợi nào đổi lấy tiền (ADR-0030), nên không còn huy hiệu nào. Tài sản `assets/badges/`, component
`TsuBadge` và mục 4.1-4.3 cũ đã gỡ - xem lịch sử git (v6.0.0). Repo còn huy hiệu
`MUST` gỡ ở lần phát hành kế. Huy hiệu **cập nhật** vàng/đỏ (`APP_INTEGRITY.md` mục 2.6, `templates/update-badge/`) là thứ khác, giữ nguyên.
## 5. Website của từng sản phẩm: hình ảnh và video

Mọi website sản phẩm (`<ten>.tsumind.com`) `MUST` giới thiệu bằng hình, không chỉ bằng chữ:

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

### 5.1. Mỗi sản phẩm một website riêng, được dùng chung giao diện (v4.0.0, sửa v8.1.0)

Chủ dự án chốt 02/12/2026 (phiếu `NN1`). Áp mọi phần mềm / công cụ / app / trò chơi phát hành cho người dùng; thư viện
nội bộ và repo hạ tầng không bắt buộc (giới thiệu trên trang danh bạ của trang chủ hệ sinh thái).

1. `MUST` có website riêng `<ten>.tsumind.com` **làm đầu tiên** (ADR-0009), trước bản phát hành công khai đầu tiên (tên miền
   `<ten>.tsudev.com` cũ giữ chuyển hướng theo `TSUMIND_MIGRATION.md`).
2. **Dùng chung giao diện, riêng nội dung.** Chung: token nền + lớp bản sắc `tokens/products/<ten>`, khối "Thuộc hệ sinh thái TsuMIND" (4.4), chân trang pháp lý, header bảo mật,
   và giao diện website chung (`DESIGN_SYSTEM.md` mục 1.2). Màu, phông, bo góc, bố cục, kiểu hero và khối tính năng đều được trùng sản phẩm
   khác ([ADR-0051](adr/0051-giao-dien-website-dung-chung.md)); sản phẩm muốn khác thì khai riêng trong `tokens/products/<id>.json`. Riêng của mỗi sản phẩm: logo, tên, chữ, ảnh chụp
   và video của chính sản phẩm.
3. Được dùng lại mã giao diện của website khác trong hệ, nhưng `MUST NOT` để sót tên, logo, ảnh, liên kết, siêu dữ liệu (`title`, Open Graph,
   JSON-LD) hay lời giới thiệu của sản phẩm kia. Website đang chạy không phải làm lại. Mỗi repo khai bố cục trong `docs/ARCHITECTURE.md` mục "Website sản phẩm" (kiểu hero,
   thứ tự khối, điểm nhấn); dùng giao diện chung thì ghi một dòng "giao diện chung".
4. Khối bắt buộc: hero có hình (mục 5) · tính năng · nền tảng + tải về (chỉ nền tảng đang phát triển, ghi đúng trạng thái: "Có trên
   Windows" / "Android: sắp có" - điểm 4a; tệp `.exe` + lệnh `winget`/`scoop` có nút sao chép; không thu email chờ) · bảo mật và
   quyền riêng tư (dữ liệu tuyệt đối ở thiết bị, ADR-0008) · câu hỏi
   thường gặp · nhật ký phiên bản · `/privacy`, `/terms` (`LEGAL_COMPLIANCE.md`) · khối hệ sinh thái.
4a. **Không hiện nền tảng đã dừng** (`MUST`, từ v7.1.0, chủ dự án yêu cầu trực tiếp 10/12/2026, phiếu `HD-0151`, ADR-0009 mục 2.4
   điểm 2a). Áp cho website chính và website sản phẩm, giao diện app (Giới thiệu, Cài đặt, modal cập nhật/tải về), README, hồ sơ cửa hàng,
   ảnh chụp màn hình, ghi chú phát hành mới:
   - chỉ liệt kê nền tảng đang phát triển hoặc đã có bản đang bảo trì (ADR-0009: Windows, Android; Linux riêng Lotus Share);
   - `MUST NOT` có thẻ, bảng, biểu tượng, modal, ghi chú, câu hỏi thường gặp, nút tải hay lệnh cài (`brew`, `apt`, `dnf`...) của
     Linux/macOS/iOS đã dừng - kể cả dòng "Tạm dừng phát triển", "Sắp có", "Coming soon" cho các nền tảng đó;
   - danh sách nền tảng là **một mảng trong mã** (một nguồn), chỉ thêm phần tử khi nền tảng bắt đầu được làm (ADR-0009 mục 2.4 điểm 4) -
     không khai sẵn rồi đánh dấu "tạm dừng";
   - giữ: bản kê phiên bản `paused: true` (dữ liệu máy đọc - `APP_INTEGRITY.md` 2.1.1), Release/gói đã phát hành (người dùng cũ tìm ở trang
     Releases GitHub, giao diện không dẫn tới), nhật ký phiên bản đã viết (lịch sử, không sửa);
   - **cổng**: repo có website/app `MUST` chạy trong CI `python3 -I .standards/scripts/check-nen-tang-dung.py <mã website> <tệp chuỗi app>
     README.md` (Lotus Share thêm `--cho-phep linux`); ngoại lệ ⇒ `--bo-qua <glob>` kèm một dòng lý do trong README/ARCHITECTURE. Cổng dò
     cụm "tạm dừng/ngừng phát triển" và tên Linux/macOS/iOS cùng dòng với "tạm dừng", "sắp có", "coming soon", "paused"; bỏ qua bản kê
     phiên bản, CHANGELOG, test, bộ đệm build. Chỉ truyền mã nguồn giao diện, tệp chuỗi, README (không `docs/`, ADR, `dist/` minified);
     ghi chú phát hành mới trong CHANGELOG rà bằng mắt.
5. Kỹ thuật: tĩnh trước (Astro hoặc tương đương) trên Cloudflare Pages/Workers 0 đồng; ngân sách tốc độ
   `LANGUAGE_SELECTION.md` 5.1 (LCP ≤ 2,5 giây, JS ≤ 170 KB); CSP không `unsafe-inline` cho script, HSTS, `nosniff`,
   `frame-ancestors 'none'`, `Permissions-Policy` tối thiểu; SEO: `canonical`, Open Graph `/og-image.png` (1200×630, `BRAND_ASSETS.md` mục 12), `sitemap.xml`
   + `robots.txt` trỏ sitemap, `lang="vi"` (không `hreflang` - ADR-0021), JSON-LD `SoftwareApplication` (đủ trường theo `CERTIFICATION.md` mục 2.2 - sản phẩm hiện ra khi
   tìm kiếm; xác minh Search Console/Bing do phiên điều phối làm một lần cho `tsumind.com`, repo sản phẩm không tự xác minh); tiếp cận theo `ACCESSIBILITY.md`; không SDK theo dõi bên thứ ba.
6. **Gọn gàng, tối giản** (v5.0.0, chủ dự án 02/12/2026): ít khối, nhiều khoảng trắng, một hành động chính mỗi màn; giao diện chuyên
   nghiệp, hiện đại. Website tĩnh, **không biểu mẫu gửi dữ liệu** (liên hệ bằng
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
- **Không tài khoản/đăng nhập trong sản phẩm** (ADR-0008; ngoại lệ duy nhất: app có tên ở mục 4 ADR-0035, hiện không có); không mua bán, không kiểm quyền lợi (ADR-0030); lối ra ngoài app qua danh sách
  trắng URL ghim trong mã (mục 3.9).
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
| N2 | **Dữ liệu tuyệt đối ở thiết bị** (v5.0.0) | Áp cho MỌI người dùng. Mạng chỉ dùng cho danh sách đóng E1-E5 của [ADR-0008](adr/0008-du-lieu-tuyet-doi-o-thiet-bi.md): kiểm bản kê phiên bản, tải gói đã ký, cơ chế cửa hàng, mạng nội bộ, ngoại lệ chức năng chính có ADR. Riêng app có tên ở mục 4 [ADR-0037](adr/0037-danh-ba-ky-so-va-may-chu-quan-tri-rieng.md) (hiện chỉ `tsutmylink`) được tải bộ dữ liệu dùng chung, công khai, có chữ ký, không gửi gì đi; app có tên ở mục 4 [ADR-0035](adr/0035-app-cong-vu-dung-dinh-danh-don-vi.md) (hiện không có) được đăng nhập với máy chủ của đơn vị chủ quản; app có tên ở mục 4 [ADR-0044](adr/0044-he-thong-lam-viec-nhom-cua-to-chuc.md) (hiện chỉ `tsutmylink`) được đồng bộ dữ liệu công việc của tổ chức qua tài khoản tổ chức cấp. Ngoài đúng các phần vừa nêu, **mọi app kể cả các app đó** `MUST NOT` tài khoản, telemetry, báo lỗi qua mạng, tải dữ liệu/tệp/ảnh/danh bạ/vị trí lên máy chủ TsuMIND hay dịch vụ bên thứ ba (Drive, iCloud, OneDrive, Dropbox, GitHub...). Dữ liệu nhập từ ngoài (gói cấu hình kể cả đã ký, tệp, QR) `MUST NOT` tự bật tính năng có mạng - chỉ gợi ý, người dùng tự chọn (ADR-0008 mục 2.3 điểm 3) |
| N3 | **Đồng bộ = TsuLink** | Giữa hai thiết bị của người dùng, hai app đang mở, cùng mạng nội bộ; ghép đôi bằng QR/so mã số/BLE; TLS 1.3 hai chiều ghim vân tay (`LOCAL_SYNC.md`). Không máy chủ, không relay |
| N4 | **Không quyền lợi để kiểm** (v7.0.0, ADR-0030) | Không bán gì nên không còn kiểm quyền lợi (bỏ Play Billing, Microsoft Store add-on, `.tsulic`). Không có gì trên máy chủ để bảo vệ |
| N5 | **Mang dữ liệu đi tự do** | Xuất/nhập **ra tệp** `.tsubak` (định dạng mở, mã hoá tuỳ chọn - `LOCAL_SYNC.md` mục 9) miễn phí mãi; không khoá dữ liệu của người dùng |
| N6 | **Bảo mật** | Theo `SECURITY_BASELINE.md` + mục 6 + `APP_INTEGRITY.md`: không mã cài đặt, `MUST NOT` IMEI/MAC/vân tay thiết bị. Mật mã chỉ dùng thư viện chuẩn (libsodium, RustCrypto, rustls, .NET BCL). Log cục bộ không chứa dữ liệu người dùng. Không SDK theo dõi/phân tích/crash |
| N7 | **0 đồng** | Không máy chủ nhận dữ liệu ⇒ không chi phí theo số người dùng; máy chủ của hệ chỉ phục vụ tệp tĩnh (bản kê có chữ ký, trang tải, website) trên hạn mức miễn phí (`FREE_TIER_STACK.md`) |
| N8 | Không quảng cáo | Giữ nguyên mục 3.1 |

### 7.2-7.6. (Bỏ từ v7.0.0) Gói, giá, mã sản phẩm cửa hàng, `.tsulic`, màn mua, nhắc gia hạn

Không còn Pro (ADR-0030). Gỡ khỏi mọi repo: mã sản phẩm cửa hàng (`tsudev_pro`, `com.tsumind.pro.nam`, `ung_ho_*`, `com.tsumind.ung_ho.*`),
giấy phép `.tsulic` và trường `revoked_lic`, vector `templates/tsulic/` (đã xoá), điều khoản trên màn mua, nhắc gia hạn/hết kỳ
(`ProRenewalNotice`, khoá `tsu.pro_expired.*`, `tsu.pro_notice.*`), hợp đồng máy chủ quyền lợi (JWS, DPoP, `402 pro_required` - đã là lịch sử
từ v5.0.0). Nội dung v6.0.0 xem lịch sử git; định danh trên chỉ để tìm và gỡ đúng chỗ, `MUST NOT` dùng cho mã mới.

### 7.7. (LỊCH SỬ từ v5.0.0) Đăng nhập tài khoản

Bỏ theo ADR-0008 (chủ dự án 02/12/2026, D-NB1): sản phẩm **không có** tài khoản/đăng nhập (trừ app có tên ở mục 4 ADR-0044, tài khoản do tổ chức cấp). Sản phẩm đã phát hành có đăng nhập ⇒ bản kế
tiếp gỡ; dữ liệu tài khoản trên máy chủ xoá theo Luật Bảo vệ dữ liệu cá nhân 91/2025/QH15 (thông báo trước, cho xuất nếu người dùng yêu
cầu, ghi nhật ký xoá - ADR-0008 mục 3). Trang `/privacy` của sản phẩm nêu: không thu thập, không gửi dữ liệu người dùng; mạng chỉ dùng để
kiểm phiên bản/tải bản cập nhật; không mua bán trong app (ADR-0030). Bảng dữ liệu tài khoản v2.0.0 xem lịch sử git.

## 8. Checklist nghiệm thu

- [ ] Chỉ tiếng Việt (ADR-0021): lần chạy đầu tiếng Việt kể cả hệ thống `en`, giao diện = Hệ thống; có test (mục 1.4).
- [ ] Chuỗi giao diện trong một tệp chuỗi `vi`, không chuỗi viết cứng; không tệp ngôn ngữ thứ hai (trừ bản dịch kế thừa của fork).
- [ ] Không SDK quảng cáo, không quyền `AD_ID`; tờ khai cửa hàng "không quảng cáo".
- [ ] Không thông báo làm phiền (mục 3.8): 0 lời mời đăng nhập/mua/đánh giá tự hiện; không xin quyền thông báo lúc mở đầu.
- [ ] Không bán gì (mục 3, ADR-0030): 0 mã Pro, Play Billing/IAP, mã sản phẩm cửa hàng, `.tsulic`, chủ đề/huy hiệu Pro,
  nhắc gia hạn, chuỗi "Pro"; tờ khai cửa hàng "không có mua hàng trong ứng dụng".
- [ ] Không donate, ủng hộ, đồng hành (mục 3.7, ADR-0047): `check-ung-ho.py` ĐẠT, không `FUNDING.yml`, không kênh nhận tiền; không logo BCT trên tên miền chưa được
  duyệt; không chữ "phi lợi nhuận/non-profit".
- [ ] Mọi lối ra ngoài app qua modal xác nhận + danh sách trắng ghim trong mã, đủ bảng ca test (mục 3.9).
- [ ] Thứ tự nền tảng (mục 2, ADR-0009): Website → Windows (`.exe` + winget/Scoop) → Android; không job CI macOS/iOS (cổng 5g); Linux/macOS/iOS chỉ khi có `Lịch nền tảng (ADR-0009)` do chủ dự án ấn định.
- [ ] Website sản phẩm có hero có hình, ảnh từng tính năng, video giới thiệu, ảnh theo nền tảng (mục 5).
- [ ] Website sản phẩm riêng `<ten>.tsumind.com` làm đầu tiên (ADR-0009), tối giản, đủ khối bắt buộc, bố cục đã khai, đúng logo và tên của chính sản phẩm (mục 5.1).
- [ ] Ngắt mạng (chế độ máy bay) vẫn đủ mọi tính năng trừ kiểm cập nhật; **0 byte dữ liệu người dùng rời máy** (đo bằng proxy: chỉ
  E1-E5 của ADR-0008); `network-egress.json` + `check-network-egress.sh` đạt.
- [ ] Không còn mã đồng bộ/sao lưu đám mây, không thư viện `tsusync`, không thông báo "nhiều thiết bị" (mục 7.3).
- [ ] Đồng bộ giữa thiết bị qua TsuLink đạt `LOCAL_SYNC.md` mục 10 (nếu sản phẩm có dữ liệu người dùng); xuất/nhập
  `.tsubak` có test.
- [ ] Cổng phiên bản + modal khoá + cập nhật một chạm đạt `APP_INTEGRITY.md` mục 8.
- [ ] Không tài khoản/đăng nhập (trừ sản phẩm có tên ở mục 4 ADR-0035, hiện không có), không báo lỗi qua mạng; `/privacy` nêu đúng mục 7.7 (v5.0.0).
- [ ] Số đo phản hồi thao tác chính < 100 ms ghi trong PR (N1).
- [ ] Phiếu rà soát bảo mật + THREAT_MODEL cập nhật (app bị sửa, URL ngoài danh sách trắng, ghép đôi giả, liệt kê thiết bị, đường mạng ngoài E1-E5).
