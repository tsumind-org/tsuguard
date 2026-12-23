# ADR-0030: Gỡ hẳn TsuMIND Pro, chỉ còn Ủng hộ tự nguyện; mọi lối ra ngoài app qua modal xác nhận

- **Trạng thái**: MỘT PHẦN ĐÃ BÃI BỎ 23/12/2026 bởi [ADR-0047](0047-khong-nhan-tien-ung-ho.md) (phần "Ủng hộ"; phần gỡ Pro và modal ra ngoài app còn hiệu lực). Trước đó: ĐÃ CHẤP NHẬN - **sửa một phần bởi ADR-0036** (16/12/2026): bỏ `github.com/tsumind-org/...` khỏi danh sách trắng mở ngoài
  app ở mục 4; **sửa một phần bởi ADR-0038** (16/12/2026): nút "Ủng hộ" đổi thành "Đồng hành", modal "Mời tác giả ly cà phê"
- **Ngày**: 10/12/2026
- **Người quyết định**: chủ dự án ("Hiện tại tất cả dự án không có người dùng thực tế nên gỡ hẳn Pro", 10/12/2026; yêu cầu modal trước khi
  mở trình duyệt 25/11/2026, nhắc lại 10/12/2026). Phiên điều phối nhận qua phiếu `HD-0090`, `HD-0091` từ repo website chính; chủ dự án
  giao làm tiếp ngay trong phiên điều phối 10/12/2026.
- **Thay**: quyết định `20261125-PRO3` (Pro 490.000 ₫/năm là gói tự nguyện), `PRODUCT_POLICY.md` v6.0.0 mục 3, 3.7.1-3.7.3, 3.7.6, 4,
  7.2-7.6; ADR-0008 mục 2.4 (quyền lợi kiểm trên thiết bị, `.tsulic`); quyết định 19/11/2026 "Ủng hộ trong bản Play qua Play Billing".
- **Liên quan**: `PRODUCT_POLICY.md` v7.0.0, `docs/templates/UNG_HO_VA_MO_NGOAI_APP.md`, ADR-0008 (dữ liệu ở thiết bị), ADR-0021 (chỉ
  tiếng Việt), `DESIGN_SYSTEM.md` mục 1.3, `STORE_SUBMISSION.md`, `LEGAL_COMPLIANCE.md`.

## 1. Bối cảnh

- Bộ quy ước v6.0.0 của `PRODUCT_POLICY` giữ **TsuMIND Pro** (kỳ 1 năm, 490.000 ₫) với hai quyền lợi Q1 huy hiệu, Q2 chủ đề màu; mua qua
  Play Billing, App Store IAP hoặc `tsumind.com/pro` rồi nhận giấy phép ký `.tsulic`. Ủng hộ cấp **huy hiệu Ủng hộ**, nên bản Play phải
  bán Ủng hộ qua Play Billing.
- Toàn hệ chưa có người dùng thật; chủ dự án xác nhận chưa ai mua Pro hay ủng hộ qua kênh có quyền lợi. Phần Pro kéo theo nhiều việc mà
  chưa đem lại gì: màn mua, nhắc gia hạn, mã sản phẩm cửa hàng, khoá ký `.tsulic`, chủ đề Pro, huy hiệu, hồ sơ thông báo TMĐT vì "bán
  gói dịch vụ", nghĩa vụ hoá đơn/thuế cho dịch vụ số.
- Trong app, bấm "Trang chủ", "Xem phiên bản", "Ủng hộ" ở Cài đặt thì app mở trình duyệt ngay: bấm nhầm là bị đưa ra ngoài. Yêu cầu modal
  xác nhận ghi ở phiếu `20261125-ECO1` mục 1.8 của repo website chính, 15 ngày chưa thành quy tắc toàn hệ.

## 2. Các phương án đã cân nhắc

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| A. Giữ Pro như v6.0.0 | Có sẵn đường thu tiền | Tốn công ở mọi repo cho tính năng không ai dùng; nghĩa vụ pháp lý của việc bán dịch vụ |
| B. Ẩn Pro, giữ mã để bật lại sau | Bật lại nhanh | Mã chết vẫn phải bảo trì, rà bảo mật, khai cửa hàng; dễ lộ ra giao diện |
| C. Gỡ hẳn Pro + mọi quyền lợi; chỉ còn nút Ủng hộ mở trang `tsumind.com/ung-ho` qua modal | Gọn nhất; app không xử lý tiền, không gửi gì ra mạng; không còn "đổi tiền lấy quyền lợi" | Muốn bán gì sau này phải làm lại từ đầu, qua ADR mới |
| D. Như C nhưng giữ huy hiệu Ủng hộ | Ghi nhận người ủng hộ | Huy hiệu là quyền lợi số đổi lấy tiền ⇒ bản Play buộc Play Billing; cần kênh xác minh trên thiết bị (lại `.tsulic`) |

## 3. Quyết định

Chọn **C**.

1. **Không còn Pro.** Bỏ gói, giá, quyền lợi Q1/Q2, màn mua, nhắc gia hạn, mã sản phẩm cửa hàng (`tsudev_pro`, `com.tsumind.pro.nam`,
   `ung_ho_*`), giấy phép `.tsulic` và `revoked_lic`, chủ đề Pro (`tokens/pro-themes.*`), huy hiệu Pro **và** huy hiệu Ủng hộ
   (`assets/badges/`). Mọi tính năng là miễn phí cho mọi người.
2. **Ủng hộ không đổi lấy gì.** App chỉ có nút **"Ủng hộ"** ở chỗ cố định (Cài đặt, Giới thiệu) mở modal **"Ủng hộ tính năng mới"**; nút
   trong modal mở `https://tsumind.com/ung-ho?app=<slug>` bằng trình duyệt. App `MUST NOT` nhúng kênh thanh toán, mã QR, số tài khoản, xử
   lý tiền, hay nhận biết ai đã ủng hộ. Kênh ủng hộ chỉ công bố ở `tsumind.com/ung-ho`.
3. **Bản phân phối qua Google Play và App Store không hiện nút Ủng hộ** (cũng không chữ, không QR dẫn ra trang ủng hộ). Lý do: chính sách
   thanh toán của Google Play cấm dẫn người dùng tới phương thức thanh toán ngoài Play Billing trừ các trường hợp liệt kê; tra cứu ngày
   10/12/2026 không thấy điều khoản miễn trừ rõ cho ủng hộ nhà phát triển. Không đáng đổi rủi ro bị gỡ app lấy một nút chưa ai dùng. Bản
   Play/App Store muốn hiện nút ⇒ phiên phát hành đọc lại chính sách hiện hành, ghi ngày đối chiếu + trích điều khoản vào ADR của repo,
   rồi mới bật. Microsoft Store (app không phải trò chơi được dùng liên kết thanh toán ngoài), website, `.exe`/winget/Scoop, APK ngoài
   Play ⇒ hiện nút (trừ app trong danh sách ngoại lệ ở `PRODUCT_POLICY.md` mục 3).
4. **Mọi lối ra ngoài app qua modal xác nhận** (`PRODUCT_POLICY.md` mục 3.9): tiêu đề nói đích, một câu mô tả việc sẽ xảy ra, tên miền đích,
   nút chính "Mở <đích>" + nút "Huỷ"; focus mặc định ở "Huỷ"; Esc/nút quay lại = Huỷ; không "Đừng hỏi lại" cho liên kết ủng hộ. Chỉ mở URL
   khớp danh sách trắng ghim trong mã (`https` tới `tsumind.com`, `*.tsumind.com`, `github.com/tsumind-org/...`, trang cửa hàng của chính
   app; scheme cửa hàng trong danh sách đóng); URL ngoài danh sách ⇒ không mở.
5. **Giữ nguyên**: cấm chữ "phi lợi nhuận/non-profit/quỹ từ thiện/khấu trừ thuế" (mục 3.7.4); nhãn OPEN/PRIVATE (3.7.7); chỉ `tsumind.com`
   nhận tiền, website sản phẩm khác chỉ liên kết (3.7.5); không quảng cáo; không thông báo làm phiền (3.8).
6. **Khoá ký `.tsulic`**: không còn dùng. Agent không đụng khoá; chủ dự án tự quyết huỷ hay cất (khoá ký ngoài phạm vi agent).
7. **Không di trú quyền lợi**: chưa ai mua. Sản phẩm đã phát hành có mã Pro ⇒ gỡ ở lần phát hành kế; dữ liệu cục bộ liên quan (lựa chọn
   chủ đề Pro, `tsu.pro_*`, giấy phép đã nhập) `MAY` xoá ở lần chạy đầu của bản mới, không hỏi người dùng.

## 4. Hệ quả

- (+) Mỗi repo bớt cả một mô-đun (màn mua, kiểm giấy phép, nhắc gia hạn, chủ đề, huy hiệu) và phần test, khai báo cửa hàng, rà bảo mật
  đi kèm. Mô hình mối đe doạ bớt mục "giả mạo `.tsulic`/biên nhận cửa hàng".
- (+) Sản phẩm không còn mua bán gì: tờ khai cửa hàng "Không có mua hàng trong ứng dụng"; app không cần E3 Play Billing.
- (+) Bấm nhầm không còn bị đưa ra trình duyệt; trong giới hạn danh sách trắng, app không bị lợi dụng làm đường chuyển hướng tới URL lạ (với điều kiện host `*.tsumind.com` không có chuyển hướng mở - mẫu mục 3 điểm 8).
- (-) Không có nguồn thu nào ngoài ủng hộ tự nguyện trên web. Muốn bán lại thì ADR mới + chủ dự án duyệt, làm từ đầu.
- (-) Người dùng bản Play/App Store không thấy lối ủng hộ trong app (vẫn tự vào được `tsumind.com`).
- Bổ sung 16/12/2026 (`XD-0072`): chủ dự án quyết `tsutmylink` không có nút Ủng hộ ở mọi nơi phân phối; danh sách ngoại lệ ở
  `PRODUCT_POLICY.md` mục 3.
- Pháp lý (`LEGAL_COMPLIANCE.md`): website chính không còn bán gói dịch vụ; nhu cầu giữ/khai sửa hồ sơ thông báo TMĐT với Bộ Công Thương
  và cách ghi nhận khoản ủng hộ là việc chủ dự án quyết (`[OWNER]`), agent không tự kết luận.
- Phiếu con `HD` cho từng repo sản phẩm có mã Pro/Ủng hộ/mở URL; repo website chính chạy Phase ECO-e.

## 5. Điều kiện xem lại

Có người dùng thực tế ổn định (ngưỡng như ADR-0021 mục 3.3) và chủ dự án muốn có nguồn thu ⇒ ADR mới; không khôi phục nguyên trạng v6.0.0
mà thiết kế lại theo chính sách cửa hàng và luật tại thời điểm đó.
