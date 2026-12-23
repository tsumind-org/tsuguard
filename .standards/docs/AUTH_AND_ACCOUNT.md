# XÁC THỰC VÀ KIẾN TRÚC TÀI KHOẢN - mọi project/tool/phần mềm TsuMIND (v5.1.0)

> **⚠️ LỊCH SỬ với người dùng sản phẩm từ 02/12/2026 (bộ quy ước v12.0.0, [ADR-0008](adr/0008-du-lieu-tuyet-doi-o-thiet-bi.md))**: sản
> phẩm TsuMIND **không có** tài khoản/đăng nhập cho người dùng. KHÔNG áp tài liệu này cho mã mới của sản phẩm; chỉ dùng để gỡ đúng chỗ ở
> sản phẩm đã phát hành (phiếu con NB1R) và cho cổng quản trị của chủ dự án (`CONTROL_PLANE.md`). Mọi chỗ nhắc Pro, quyền lợi, huy hiệu
> bên dưới cũng đã bỏ theo [ADR-0030](adr/0030-go-pro-chi-ung-ho-mo-ngoai-app-qua-modal.md) (10/12/2026).

> Đăng nhập, đăng ký, liên kết nhà cung cấp, trạng thái tài khoản, và cơ chế
> **Xác minh tài khoản**. Đây là chuẩn bắt buộc, không phải gợi ý.
>
> Phần mật mã học và ngưỡng bảo mật nền nằm ở
> [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 6; tài liệu này **không lặp
> lại** mà chỉ tham chiếu. Giao diện lấy token từ
> [`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md). Nhận diện và trang hồ sơ ở
> [`ECOSYSTEM_IDENTITY.md`](ECOSYSTEM_IDENTITY.md).
>
> **v5.1.0** (01/12/2026, bộ quy ước v10.10.0, phiếu `20261201-TM7X`): đổi chữ thương hiệu TsuDEV → TsuMIND trong chuỗi hợp đồng hiển thị, gói `tsudev_ui`/`@tsudev/ui` → `tsumind_ui`/`@tsumind/ui` (D-16); tên miền giữ `tsudev.com` tới khi đích mới trả `200` (D-15).
>
> **v5.0.0 (27/11/2026)**: mục 2.1 - **một cổng đăng nhập duy nhất**. Website sản phẩm không có trang đăng nhập; app
> cài đặt không có ô nhập tài khoản, không nút/SDK nhà cung cấp. Bỏ quyền tạm dùng xác thực cục bộ.
> **v4.0.0 (26/11/2026, phiếu `20261126-LG4`)**: mục 14.4 viết lại - **bỏ hẳn nhắc đăng nhập tự động** (modal, thông
> báo, biểu ngữ, chấm đỏ, dòng gợi ý CLI); đăng nhập chỉ mở khi người dùng chủ động bấm. Thay thế v3.5.0.
> **v3.5.0 (26/11/2026, phiếu `20261126-LG3`, ĐÃ THAY bởi v4.0.0)**: mục 14.4 - nhắc đăng nhập bằng modal nổi khi thiết bị có internet mà
> chưa đăng nhập (không chặn chức năng lõi, không gọi mạng ngầm, nhịp chống làm phiền, thư viện chung).

## Mục lục

1. [Phạm vi và ba hạng sản phẩm](#1-phạm-vi-và-ba-hạng-sản-phẩm)
2. [Kiến trúc danh tính của hệ sinh thái](#2-kiến-trúc-danh-tính-của-hệ-sinh-thái)
3. [Ba lối vào bắt buộc](#3-ba-lối-vào-bắt-buộc) (+ Apple có điều kiện, mục 3.2)
4. [Luồng OIDC và OAuth](#4-luồng-oidc-và-oauth)
5. [Gộp và liên kết tài khoản](#5-gộp-và-liên-kết-tài-khoản)
6. [Đăng ký](#6-đăng-ký)
7. [Phiên đăng nhập](#7-phiên-đăng-nhập)
8. [Cơ chế Xác minh tài khoản](#8-cơ-chế-xác-minh-tài-khoản)
9. [Vòng đời và trạng thái tài khoản](#9-vòng-đời-và-trạng-thái-tài-khoản)
10. [Ma trận quyền theo trạng thái](#10-ma-trận-quyền-theo-trạng-thái)
11. [Xác thực hai lớp và khôi phục](#11-xác-thực-hai-lớp-và-khôi-phục)
12. [Đổi mật khẩu, đổi email, xóa tài khoản](#12-đổi-mật-khẩu-đổi-email-xóa-tài-khoản)
13. [Giao diện bắt buộc](#13-giao-diện-bắt-buộc)
14. [Sản phẩm chạy ngoại tuyến](#14-sản-phẩm-chạy-ngoại-tuyến) (+ lối đăng nhập chủ động, mục 14.4)
15. [Chuẩn API](#15-chuẩn-api)
16. [Kiểm thử bắt buộc](#16-kiểm-thử-bắt-buộc)
17. [Checklist nghiệm thu](#17-checklist-nghiệm-thu)

---

## 1. Phạm vi và ba hạng sản phẩm

Không phải sản phẩm nào cũng gánh cùng một khối lượng. Xác định hạng **trước
khi** viết dòng mã xác thực đầu tiên, rồi ghi hạng đó vào `README.md` của repo.

| Hạng | Mô tả | Xác thực |
| --- | --- | --- |
| **A - Web có tài khoản** | Website, ứng dụng web, bảng quản trị. Ví dụ: `tsumind` | `MUST` đủ mục 3 tới 13 |
| **B - Desktop/app có kết nối** | App cài đặt nhưng có tính năng cần máy chủ (tài khoản, quyền lợi, giấy phép) - KHÔNG gửi dữ liệu người dùng (`PRODUCT_POLICY` 7.1 N2) | `MUST` đủ mục 3 tới 13, thêm mục 14.1 |
| **C - Ngoại tuyến** | Chạy trọn vẹn không cần internet. Ví dụ: `tsuswico` rà quét máy tính, `tsucontact` chuyển CSV sang vCard | Đăng nhập là **tùy chọn**, theo mục 14 |

**Quy tắc cứng:** hạng C `MUST NOT` chặn bất kỳ chức năng lõi nào sau một màn
hình đăng nhập. Người dùng mở phần mềm ra là dùng được ngay. Đăng nhập ở hạng C
chỉ mở thêm phần cộng thêm (vd. hồ sơ - KHÔNG
đưa dữ liệu người dùng lên máy chủ, `PRODUCT_POLICY` mục 7), và `MUST` nêu rõ mở thêm cái gì ngay tại nút đăng nhập.

Sản phẩm hạng A và B `MUST NOT` tự dựng kho người dùng riêng. Danh tính của hệ
sinh thái là **một**, ở `tsumind.com` (mục 2).

---

## 2. Kiến trúc danh tính của hệ sinh thái

```
                    Google            GitHub
                       |                 |
                       +--------+--------+
                                |   (nhà cung cấp liên kết)
                                v
                     +----------------------+
                     |   tsumind.com (IdP)  |  <- nguồn chân lý về danh tính
                     |  OpenID Connect      |     mật khẩu, hồ sơ, xác minh, 2FA
                     +----------+-----------+
                                |   (OIDC Authorization Code + PKCE)
        +------------+----------+----------+-------------+
        v            v                     v             v
     tsumind     tsucontact             tsucwico      tsuswico
    (hạng A)      (hạng A)             (hạng B)        (hạng C)
```

- `tsumind.com` là **Nhà cung cấp danh tính** (IdP) duy nhất của hệ sinh thái.
  Mọi project khác là **bên tin cậy** (Relying Party, RP).
- Google, GitHub (và Apple, mục 3.2) là **nhà cung cấp liên kết**: chúng nối vào IdP, **không** nối
  thẳng vào từng project. Nhờ vậy một người dùng đăng nhập bằng Google ở
  `tsumind.com` và ở `tsucwico` là **cùng một tài khoản**, cùng một trạng thái
  xác minh, cùng một hồ sơ.
- `MUST NOT` khai báo OAuth app của Google/Apple/GitHub riêng cho từng project. Mỗi
  `client_id` thừa là một bề mặt tấn công thừa và một danh tính bị tách đôi.
- Điểm cuối chuẩn `MUST` công bố tại
  `https://tsumind.com/oidc/.well-known/openid-configuration`. RP `MUST` đọc cấu hình
  từ đó thay vì ghi cứng đường dẫn.
- Khóa ký `MUST` xoay vòng được qua JWKS (`/.well-known/jwks.json`); RP `MUST`
  cache theo `kid` và tự tải lại khi gặp `kid` lạ, `MUST NOT` cache vĩnh viễn.

### 2.1. Một cổng đăng nhập duy nhất (MUST, từ v5.0.0)

> Chủ dự án 27/11/2026. Phạm vi: **mọi sản phẩm TsuMIND** - mọi website `*.tsumind.com` và mọi phần mềm, tool, app, game,
> tiện ích mang thương hiệu TsuMIND/Tsu (kể cả tên cũ TsuDEV), kể cả repo tạo sau này. Hệ thống của cơ quan/tổ chức khác trên tên miền riêng
> (vd. `ubnd`, `quansu-xanuicam`) giữ danh tính riêng và `MUST NOT` gửi tài khoản sang `tsumind.com`.
> Ngoại lệ thứ nhất (v13.101.0, chủ dự án 16/12/2026): trang quản trị có tên ở mục 4
> [ADR-0037](adr/0037-danh-ba-ky-so-va-may-chu-quan-tri-rieng.md) có đăng nhập riêng cho quản trị viên, sau Cloudflare Access.
> Ngoại lệ thứ hai (v13.123.0): app có tên ở mục 4 [ADR-0044](adr/0044-he-thong-lam-viec-nhom-cua-to-chuc.md) dùng tài khoản do tổ chức cấp, theo điều kiện của ADR đó.
> Mục này thắng mọi câu chữ cũ hơn trong bộ quy ước.

**Cổng** là nơi DUY NHẤT có: đăng nhập, đăng ký, mật khẩu, 2FA, passkey, QR (nhập mã khớp), khôi phục, đổi mật khẩu/
email, nút Google/Apple/GitHub/SSO, ô đồng ý Điều khoản. Cổng thuộc `tsumind.com`: đích là `id.tsumind.com`
([`CONTROL_PLANE.md`](CONTROL_PLANE.md) mục 2); tới khi cổng đó chạy thật, trang của `tsumind.com` (`/login`...) là cổng.
Issuer OIDC cho client mới: `https://tsumind.com/oidc` (issuer cũ `https://tsudev.com/oidc` phục vụ app đã cài tới TM11). RP `MUST` đi qua discovery và `/authorize`, `MUST NOT` ghi cứng URL trang
đăng nhập - nhờ vậy cổng đổi chỗ, nâng cấp, sửa lỗi một lần cho cả hệ.

| Bề mặt | `MUST` | `MUST NOT` |
| --- | --- | --- |
| **Website sản phẩm** | Một nút **Đăng nhập** (đăng ký đi cùng đường) chuyển cả trang sang cổng bằng Authorization Code + PKCE (mục 4), quay về `redirect_uri` đã đăng ký; phiên của website là cookie riêng của nó sau khi đổi mã ở máy chủ (hoặc BFF/Worker) | Trang hay hộp thoại đăng nhập/đăng ký/quên mật khẩu; ô email/mật khẩu/OTP của tài khoản; nút, SDK hay OAuth client Google/Apple/GitHub riêng; nhúng cổng trong iframe; lưu mật khẩu hay bảng người dùng có băm mật khẩu |
| **App cài đặt** (desktop, di động, tiện ích trình duyệt, game) | Mục Tài khoản có đúng hai loại nút: **Đăng nhập trên trình duyệt** (mở `/authorize` bằng trình duyệt hệ thống; mã quay về qua `127.0.0.1`, deep link đã xác minh, hoặc Custom Tabs/`ASWebAuthenticationSession`) và **Mở trang tài khoản** (trang sản phẩm hoặc `tsumind.com`) | Ô nhập tài khoản/mật khẩu/OTP/mã khớp; nút "Tiếp tục với Google/Apple/GitHub"; SDK đăng nhập của nhà cung cấp (Google Sign-In, Credential Manager cho tài khoản TsuMIND, `ASAuthorizationAppleIDProvider`...); WebView nhúng; password grant; nhận token do người dùng dán tay |
| **CLI** | `login` mở trình duyệt (loopback); máy không có trình duyệt dùng Device Authorization Grant (RFC 8628): in URL của cổng + mã thiết bị để gõ **trên cổng** | Hỏi email/mật khẩu trong terminal; cờ `--password`, biến môi trường chứa mật khẩu tài khoản |
| **API máy chủ của sản phẩm** | Chỉ nhận token do IdP cấp (hoặc phiên của chính website sau OIDC) | Điểm cuối nhận mật khẩu tài khoản TsuMIND |

- Token về app chỉ để lấy định danh và quyền lợi; cất trong kho bí mật hệ điều hành (mục 14.2), ràng buộc DPoP khi sản
  phẩm đã bật. Mật khẩu không bao giờ đi qua tiến trình của app.
- **Dữ liệu người dùng không gửi lên internet** ([`PRODUCT_POLICY.md`](PRODUCT_POLICY.md) mục 7). Luồng tài khoản vẫn
  gửi token và mã cài đặt (mục 14.3) sau khi người dùng tự đăng nhập - `/privacy` và hồ sơ cửa hàng phải khai đúng vậy.
- **Xoá tài khoản**: app có tạo/đăng nhập tài khoản `MUST` có nút "Xoá tài khoản" trong app dẫn thẳng tới yêu cầu xoá
  (gọi API mục 15 bằng phiên đang có sau một bước xác nhận, hoặc mở đúng trang xoá của cổng); xác thực lại nằm ở cổng.
  Bản App Store `MUST` khởi tạo yêu cầu ngay trong app (chỉ liên kết trần có thể không đạt Guideline 5.1.1(v)); iOS
  `MUST` dùng `ASWebAuthenticationSession`, không đẩy sang Safari ngoài. Kiểm lại Guideline 4.8/5.1.1(v) trước khi nộp.
- **Không thuộc phạm vi**: khoá cục bộ (PIN, vân tay, mật khẩu mở kho mã hoá trên máy); thông tin đăng nhập của người
  dùng tới thiết bị/máy chủ của chính họ (LAN, SFTP, ổ mạng) không rời máy; công cụ quản trị nội bộ của nhà cung cấp hạ
  tầng. Mỗi trường hợp quét ra phải khai kèm lý do trong `.central-login-allow`.
- Chưa tích hợp được OIDC ⇒ sản phẩm chạy ở chế độ không tài khoản. `MUST NOT` tự dựng xác thực cục bộ thay thế.

**Agent và lập trình viên tự kiểm, tự sửa (`MUST`).** Phiên đầu tiên làm việc trong một repo sản phẩm sau khi repo đó
đồng bộ bộ quy ước ≥ `v9.0.0`:

1. Chạy `.standards/scripts/check-central-login.sh` và rà tay giao diện đăng nhập/tài khoản (script không thấy hết).
2. Lập phiếu từ [`templates/RA_SOAT_DANG_NHAP.md`](templates/RA_SOAT_DANG_NHAP.md) vào `logs/handover/`, kể cả khi
   kết quả là "không vi phạm"; đã có phiếu ĐÓNG cho bản MAJOR hiện hành thì bỏ qua.
3. Có vi phạm ⇒ sửa trong một phase/PR riêng (được làm ngay sau task đang giao, không trộn vào PR khác); bản phát hành
   kế tiếp của sản phẩm `MUST NOT` còn ô nhập tài khoản. Sản phẩm đã có kho người dùng riêng ⇒ lập kế hoạch di trú
   (mục 5, 9) trước khi gỡ, không làm mất tài khoản người thật; vướng thì dừng và hỏi chủ dự án.
4. Repo đang có phiên khác: gửi phiếu vào `logs/handover/` của repo đó, không sửa hộ.

---

## 3. Ba lối vào bắt buộc

Màn đăng nhập của **cổng** (nơi duy nhất có, mục 2.1) `MUST` có đủ và **đúng thứ tự** này:

| Thứ tự | Lối vào | Ghi chú |
| --- | --- | --- |
| 1 | **Tiếp tục với Google** | Nút có logo Google chính chủ, nền trắng, viền `border-strong` |
| (2) | **Tiếp tục với Apple** | Lối vào có điều kiện, mục 3.2. Nút theo Apple Human Interface Guidelines: logo Apple chính chủ, nền đen ở chế độ Sáng, nền trắng ở chế độ Tối, cùng cỡ với nút Google |
| 2 | **Tiếp tục với GitHub** | Nút có logo GitHub chính chủ, nền đen ở chế độ Sáng, nền `bg-surface` viền sáng ở chế độ Tối |
| 3 | **Tài khoản TsuMIND** | Email + mật khẩu; tài khoản đã đăng ký tại `tsumind.com` |

- Ba lối vào `MUST` cùng dẫn tới **một** không gian tài khoản. Cùng một email đã
  xác minh thì là cùng một người (mục 5).
- `MUST` ghi nhớ lối vào lần trước và đánh dấu "Lần trước bạn dùng cách này" -
  đây là biện pháp chống việc người dùng vô tình tạo tài khoản thứ hai, hiệu quả
  hơn mọi lời cảnh báo.
- `MUST NOT` bắt buộc liên kết Google/Apple/GitHub. Tài khoản TsuMIND thuần email luôn
  `MUST` là lối vào đủ dùng.
- `MUST NOT` thêm nhà cung cấp khác (Facebook, X, Zalo, ...) ngoài Google, Apple
  (mục 3.2), GitHub mà không có đề xuất được duyệt theo [`SYNC.md`](SYNC.md) và cập
  nhật chính tài liệu này.

### 3.0. Lối vào bổ sung (từ v3.3.0)

Ngoài ba lối vào bắt buộc, màn đăng nhập của cổng có thêm, dưới dải "Thêm tuỳ chọn đăng nhập":

| Lối vào | Mức | Điều kiện hiện nút |
| --- | --- | --- |
| **Tiếp tục với khoá truy cập** (passkey, WebAuthn) | `MUST` khi IdP bật passkey | IdP công bố `passkey` trong danh sách phương thức. Passkey là cách đăng nhập của **tài khoản TsuMIND**, không phải nhà cung cấp mới; chống lừa đảo tốt nhất, 0 đồng |
| **Tiếp tục bằng SSO** (tổ chức) | `MAY` | IdP có **ít nhất một** tổ chức đã cấu hình OIDC + xác minh tên miền bằng DNS TXT. Bấm ⇒ hỏi email công việc ⇒ IdP chuyển sang IdP của tổ chức. Chỉ OIDC (không SAML). Chưa có tổ chức ⇒ `MUST NOT` hiện nút |
| **Quét để đăng nhập** (QR) | `MUST` khi IdP bật API chéo thiết bị | Chuẩn riêng [`CROSS_DEVICE_LOGIN.md`](CROSS_DEVICE_LOGIN.md) |

Danh sách lối vào `MUST` lấy từ IdP (như nút Apple, mục 3.2); RP `MUST NOT` gõ cứng. Mục này chính là đề xuất được
duyệt (chủ dự án, 24/11/2026) cho câu "`MUST NOT` thêm nhà cung cấp khác" ở trên; Facebook, X, Zalo vẫn bị cấm.

### 3.1. Phạm vi quyền xin của nhà cung cấp liên kết

Xin **ít nhất có thể**. Mỗi quyền thừa là một lần người dùng do dự và một nghĩa
vụ bảo mật thừa.

| Nhà cung cấp | Phạm vi được phép | Cấm |
| --- | --- | --- |
| Google | `openid`, `email`, `profile` | `MUST NOT` xin Drive, Calendar, Contacts |
| Apple | `name`, `email` | Không có phạm vi rộng hơn; `MUST NOT` yêu cầu người dùng bỏ ẩn email |
| GitHub | `read:user`, `user:email` | `MUST NOT` xin `repo`, `admin:*`, `write:*` |

Cần quyền rộng hơn cho một tính năng cụ thể thì `MUST` xin **tăng dần** ngay tại
lúc dùng tính năng đó, không gộp vào lúc đăng nhập.

### 3.2. Đăng nhập với Apple - lối vào có điều kiện (từ v3.2.0)

Lý do: App Store Review Guideline 4.8 - app iOS có đăng nhập bên thứ ba (Google)
phải kèm "Sign in with Apple" hoặc một lối đăng nhập tương đương về quyền riêng
tư; người dùng iPhone/Mac quen Apple ID và được ẩn email thật.

| Sản phẩm | Mức |
| --- | --- |
| Có bản phát hành qua **App Store** (iOS, iPadOS, macOS) | `MUST` - trên mọi nền tảng của sản phẩm đó, kể cả web, để tài khoản tạo trên iPhone đăng nhập được ở nơi khác |
| Còn lại (web, Android, Windows, Linux) | `MAY` - bật khi IdP `tsumind.com` đã có Apple |

- Apple cần **Apple Developer Program (99 USD/năm)** cho Services ID và khóa `.p8`.
  Theo [`FREE_TIER_STACK.md`](FREE_TIER_STACK.md), chỉ trả khi chủ dự án quyết phát
  hành App Store (lúc đó phí này đã bắt buộc); `MUST NOT` mua riêng chỉ để có nút
  Apple trên web.
- IdP chưa cấu hình Apple thì `MUST NOT` hiện nút Apple (nút chết tệ hơn không có nút).
  Danh sách nhà cung cấp `MUST` lấy từ IdP, không gõ cứng ở RP.
- Một IdP duy nhất: Apple cấu hình **chỉ ở `tsumind.com`** (mục 2), RP gọi qua
  `idp_hint=apple`. `MUST NOT` mỗi sản phẩm tự đăng ký Services ID riêng.
- Bẫy kỹ thuật `MUST` xử lý:
  - Xin `name email` thì Apple trả về bằng `response_mode=form_post` - callback là
    **POST liên trang**. Cookie `SameSite=Lax` không đi kèm, nên `state`/`nonce`/PKCE
    `MUST` lưu phía máy chủ theo khóa `state`, hoặc cookie riêng `SameSite=None; Secure;
    HttpOnly` sống tối đa 10 phút.
  - Apple chỉ gửi **tên** ở lần ủy quyền đầu tiên (trong thân POST, không trong
    `id_token`) ⇒ `MUST` lưu ngay lần đó; thiếu tên thì hỏi người dùng, không chặn.
  - `client_secret` là JWT ký ES256 bằng khóa `.p8`, hạn tối đa 6 tháng ⇒ `MUST` tự
    sinh lại theo lịch (vd. mỗi 30 ngày); khóa `.p8` là secret theo
    [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md).
  - `email_verified` / `is_private_email` có thể là chuỗi `"true"` hoặc boolean ⇒
    chuẩn hoá trước khi so.
  - Xoá tài khoản (mục 12) `MUST` gọi `https://appleid.apple.com/auth/revoke` thu
    hồi token Apple (Guideline 5.1.1(v)); `MUST` nhận thông báo máy chủ tới máy chủ
    của Apple (`consent-revoked`, `account-delete`, `email-disabled`/`email-enabled`)
    và gỡ liên kết / cập nhật email tương ứng.
  - Email ẩn `@privaterelay.appleid.com` chỉ nhận thư từ tên miền gửi **đã đăng ký**
    ở mục "Sign in with Apple for Email Communication" của Apple Developer, kèm SPF
    và DKIM. Chưa đăng ký thì thư xác minh, thư thông báo (mục 5, 8) bị trả lại im lặng.

---

## 4. Luồng OIDC và OAuth

- `MUST` dùng **Authorization Code Flow kèm PKCE** (`S256`) cho mọi loại client,
  kể cả web có máy chủ. `MUST NOT` dùng Implicit Flow hay Password Grant.
- `MUST` sinh `state` ngẫu nhiên tối thiểu 128 bit, gắn với phiên, và **đối chiếu
  khi quay về**. Đây là lớp chống CSRF của luồng đăng nhập.
- `MUST` sinh `nonce` và đối chiếu nó trong `id_token`. Bỏ `nonce` là mở cửa cho
  tấn công phát lại token.
- `MUST` đối chiếu `iss`, `aud`, `exp`, `iat` của `id_token` và kiểm chữ ký bằng
  JWKS. `MUST NOT` tin `id_token` chỉ vì nó đến từ đường dẫn quay về.
- `redirect_uri` `MUST` nằm trong danh sách cho phép **so khớp chuỗi tuyệt đối**.
  `MUST NOT` so khớp theo tiền tố, theo ký tự đại diện, hay theo tên miền phụ mở.
- Sau `redirect_uri`, đích đến nội bộ (`?next=`) `MUST` được kiểm là đường dẫn
  tương đối cùng gốc. Đây là lỗ hổng **open redirect** kinh điển, và nó biến trang
  đăng nhập thật thành bàn đạp cho trang lừa đảo.
- Mã ủy quyền `MUST` dùng một lần, sống tối đa **60 giây**.
- App cài đặt chỉ khởi tạo luồng, không hiện màn đăng nhập (mục 2.1).
- App desktop (hạng B, C) `MUST` mở trình duyệt hệ thống với vòng lặp quay về
  `http://127.0.0.1:<cổng ngẫu nhiên>/callback`. `MUST NOT` nhúng WebView để hứng
  mật khẩu - đó là chống chỉ định của chính OAuth, và người dùng không thể kiểm
  chứng thanh địa chỉ.

---

## 5. Gộp và liên kết tài khoản

Đây là chỗ dễ mắc lỗi bảo mật nghiêm trọng nhất của cả tài liệu này. Đọc kỹ.

**Quy tắc cứng:** chỉ được tự động gộp hai danh tính theo email khi nhà cung cấp
**khẳng định email đã được xác minh** (`email_verified: true` với Google; email
đã xác minh và ở trạng thái chính với GitHub).

- Nhà cung cấp trả email **chưa xác minh**: `MUST` coi như một danh tính mới,
  `MUST` bắt xác minh email trước khi được nối vào tài khoản đang có.
  Bỏ bước này là lỗ hổng **chiếm tài khoản trước khi nạn nhân đăng ký**: kẻ tấn
  công tạo tài khoản ở nhà cung cấp bên thứ ba bằng email của nạn nhân, đăng nhập
  vào hệ thống trước, rồi ngồi đợi.
- Apple: email thật trả về với `email_verified` đúng thì gộp như Google. Email ẩn
  `@privaterelay.appleid.com` coi là **đã xác minh** (Apple chuyển tiếp được thư)
  nhưng không bao giờ trùng email thật, nên `MUST NOT` đoán gộp theo tên hay thiết
  bị; người dùng muốn nối thì tự liên kết ở `/tai-khoan/bao-mat` khi đang đăng nhập.
- Tài khoản TsuMIND thuần email muốn nối thêm Google/Apple/GitHub: `MUST` yêu cầu người
  dùng **đang đăng nhập** rồi mới nối, ở trang Bảo mật của hồ sơ.
- `MUST` cho phép **gỡ liên kết**, nhưng `MUST NOT` cho gỡ lối vào cuối cùng. Còn
  đúng một cách vào tài khoản thì nút gỡ `MUST` bị vô hiệu kèm giải thích: "Đặt
  mật khẩu hoặc nối một nhà cung cấp khác trước đã".
- Mọi lần nối hoặc gỡ liên kết `MUST` gửi email thông báo tới địa chỉ chính và
  ghi vào nhật ký kiểm toán (mục 9.2).
- Đổi email chính `MUST` không kéo theo việc gộp ngầm với một tài khoản đang tồn
  tại. Trùng email thì `MUST` báo lỗi và dừng, để con người xử lý.

---

## 6. Đăng ký

- Trường bắt buộc lúc đăng ký: **email** và **mật khẩu**. Hết. Tên hiển thị, ảnh
  đại diện, ngày sinh `MUST` để lại cho trang hồ sơ, điền sau.
- Mật khẩu theo [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 6.1: tối thiểu
  12 ký tự, đối chiếu danh sách đã lộ, `MUST NOT` ép quy tắc ký tự đặc biệt kèm
  giới hạn độ dài tối đa thấp.
- `MUST` có thanh đo độ mạnh mật khẩu theo `zxcvbn` hoặc tương đương, và `MUST` có
  nút hiện/ẩn mật khẩu.
- `MUST NOT` để lộ tài khoản có tồn tại hay không (**user enumeration**): thông
  báo ở đăng ký, đăng nhập và quên mật khẩu `MUST` giống nhau về nội dung và
  **gần nhau về thời gian trả lời**. Ví dụ đúng: "Nếu email này có tài khoản,
  chúng tôi đã gửi hướng dẫn tới đó".
- `MUST` có `Turnstile` (Cloudflare, miễn phí) hoặc tương đương ở đăng ký và quên
  mật khẩu. `MUST NOT` dùng reCAPTCHA v2 dạng chọn ảnh - nó là rào cản khả năng
  truy cập.
- `MUST` giới hạn tần suất theo IP **và** theo email đích, có độ trễ tăng dần.
- Người dùng `MUST` chủ động đồng ý Điều khoản và Chính sách riêng tư bằng một ô
  đánh dấu **không tick sẵn**, có liên kết mở được ra tab mới.

---

## 7. Phiên đăng nhập

Nền tảng ở [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 6.2. Phần riêng của
hệ sinh thái:

- Access token sống tối đa **15 phút**; refresh token sống tối đa **30 ngày**,
  **xoay vòng mỗi lần dùng**, và `MUST` có phát hiện tái sử dụng: một refresh
  token đã dùng lại lần hai nghĩa là nó đã bị đánh cắp, `MUST` thu hồi **cả cây
  phiên** của tài khoản đó và gửi email cảnh báo.
- Cookie phiên `MUST` đặt trên `tsumind.com` với `Domain=.tsumind.com` để dùng chung
  giữa các tên miền phụ, kèm đủ `HttpOnly`, `Secure`, `SameSite=Lax`.
- `MUST` có trang **"Thiết bị và phiên đang đăng nhập"** trong hồ sơ, liệt kê:
  thiết bị, trình duyệt, vị trí gần đúng theo IP, lần hoạt động cuối
  (`HH:mm DD/MM/YYYY`), và nút **Đăng xuất khỏi thiết bị này** cùng **Đăng xuất
  khỏi mọi thiết bị khác**.
- "Ghi nhớ đăng nhập" `MUST` là lựa chọn của người dùng, mặc định **tắt** trên
  thiết bị dùng chung không nhận biết được, nghĩa là mặc định tắt.
- Đăng xuất `MUST` vô hiệu phiên ở phía máy chủ, không chỉ xóa cookie.

---

## 8. Cơ chế Xác minh tài khoản

Mục tiêu: người dùng luôn biết **tài khoản mình đang ở trạng thái nào** và
**cần làm gì tiếp theo**, không phải đoán.

### 8.1. Định nghĩa

**Xác minh tài khoản** = đã chứng minh quyền kiểm soát địa chỉ email chính.

| Trạng thái | Điều kiện đạt |
| --- | --- |
| **Chưa xác minh** | Mới đăng ký, hoặc vừa đổi email chính và chưa xác nhận địa chỉ mới |
| **Đã xác minh** | Đã bấm liên kết xác minh còn hạn, hoặc đăng nhập bằng Google/Apple/GitHub trả về `email_verified: true` |

Đăng nhập bằng Google, Apple hoặc GitHub với email đã xác minh phía nhà cung cấp thì
`MUST` đánh dấu **Đã xác minh** ngay, `MUST NOT` bắt xác minh lại. Bắt người dùng
làm lại việc đã làm là cách nhanh nhất khiến họ bỏ đi.

### 8.2. Liên kết xác minh

- Token xác minh `MUST` ngẫu nhiên tối thiểu **256 bit**, sinh bằng nguồn ngẫu
  nhiên mật mã, **lưu dạng băm** trong cơ sở dữ liệu - lộ bản sao lưu cơ sở dữ
  liệu thì token vẫn không dùng được.
- Hạn **24 giờ**, **dùng một lần**, gắn cứng với đúng một email đích.
- `MUST` có nút **Gửi lại** với đếm ngược, sớm nhất **60 giây** một lần, tối đa
  **5 lần trong 24 giờ**.
- Trang xác minh `MUST` xử lý được cả ba ca và nói rõ bước tiếp theo: token hợp
  lệ, token hết hạn, token đã dùng rồi.
- `MUST NOT` để việc bấm liên kết xác minh **tự đăng nhập** người dùng vào phiên.
  Hộp thư có thể đã bị xem trộm, và trình quét liên kết của máy chủ email hay tự
  bấm trước cả người thật.

### 8.3. Thời hạn 7 ngày và các mức hạn chế

Đồng hồ chạy từ **thời điểm tạo tài khoản**.

| Giai đoạn | Trạng thái | Người dùng làm được gì |
| --- | --- | --- |
| **Ngày 0 tới hết ngày 7** - ân hạn | Chưa xác minh | Đăng nhập, đọc, sửa hồ sơ của mình, xác minh. **Không** bình luận, **không** đăng nội dung, **không** tải tệp lên, **không** gọi API ghi công khai |
| **Từ ngày 8** - hạn chế | Chưa xác minh, quá hạn | Chỉ còn: xem hồ sơ của mình, đổi email chính, gửi lại thư xác minh, xuất dữ liệu, xóa tài khoản. Mọi trang khác dành cho tài khoản đăng nhập đều `MUST` chuyển hướng về trang Xác minh |
| Bất kỳ lúc nào sau khi xác minh | Đã xác minh | Đầy đủ quyền theo vai trò (mục 10) |

- Mốc 7 ngày `MUST` là một hằng số cấu hình được (`ACCOUNT_VERIFY_GRACE_DAYS`),
  `MUST NOT` rải số 7 khắp mã nguồn.
- `MUST` nhắc bằng email vào **ngày 3** và **ngày 6**, và **một lần nữa** khi hết
  hạn kèm hướng dẫn khôi phục quyền.
- Tài khoản chưa xác minh quá **90 ngày** và chưa từng có hoạt động nào `SHOULD`
  bị xóa tự động, sau một email báo trước 7 ngày. Đây là cách dọn tài khoản rác
  và giảm bề mặt dữ liệu cá nhân phải giữ.
- Việc chặn `MUST` được thi hành **ở tầng máy chủ, trên từng thao tác ghi**. Ẩn
  nút "Bình luận" trên giao diện không phải là hạn chế, đúng theo
  [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 6.3.

### 8.4. Hiển thị trạng thái

Trang hồ sơ và trang quản lý tài khoản `MUST` hiển thị huy hiệu trạng thái ngay
cạnh email chính, dùng component **Badge status** của
[`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md) mục 5:

| Trạng thái | Nền | Chữ | Icon 16px | Nhãn |
| --- | --- | --- | --- | --- |
| Đã xác minh | `success` nhạt 12% | `success` đậm | dấu kiểm trong vòng tròn | `Đã xác minh` |
| Chưa xác minh, còn ân hạn | `warning` nhạt 12% | `warning` đậm | dấu chấm than trong tam giác | `Chưa xác minh` |
| Chưa xác minh, quá hạn | `danger` nhạt 12% | `danger` đậm | dấu chấm than trong vòng tròn | `Chưa xác minh` |

- Huy hiệu `MUST NOT` chỉ dùng màu để phân biệt: luôn kèm **chữ và icon**, theo
  [`ACCESSIBILITY.md`](ACCESSIBILITY.md).
- Trạng thái "Chưa xác minh" `MUST` đi kèm **một dòng nói rõ hậu quả và một nút
  hành động duy nhất**. Đúng: `Chưa xác minh - còn 4 ngày trước khi tài khoản bị
  hạn chế.` kèm nút `Gửi lại thư xác minh`. Sai: một dấu chấm than không giải
  thích gì.
- `MUST` có dải thông báo (banner) cố định trên đầu mọi trang khi tài khoản chưa
  xác minh, đóng tạm được nhưng `MUST` hiện lại ở phiên sau.
- Số ngày còn lại `MUST` đếm theo ngày tròn và nói bằng tiếng Việt tự nhiên:
  `còn 4 ngày`, `còn 1 ngày`, `hết hạn hôm nay`.

### 8.5. Xác minh nâng cao (tùy sản phẩm)

Email là mức nền. Sản phẩm có thao tác rủi ro cao `MAY` yêu cầu thêm, và khi đó
`MUST` ghi rõ trong tài liệu của chính sản phẩm đó:

| Mức | Chứng minh cái gì | Dùng khi |
| --- | --- | --- |
| Mức 1 - Email | Kiểm soát hộp thư | Mặc định toàn hệ sinh thái |
| Mức 2 - 2FA (TOTP) | Giữ một thiết bị | Tài khoản quản trị (`MUST`), tài khoản thường (`SHOULD`) |
| Mức 3 - Xác thực lại | Còn đang ngồi trước máy | Đổi mật khẩu, đổi email, xóa tài khoản, xem mã dự phòng |

Mức 3 `MUST` áp cho mọi thao tác trong mục 12, kể cả khi phiên còn hạn.

---

## 9. Vòng đời và trạng thái tài khoản

### 9.1. Lược đồ tối thiểu

Mọi sản phẩm `MUST` giữ đủ các trường sau, đúng tên, để di trú và đồng bộ được:

| Trường | Kiểu | Ghi chú |
| --- | --- | --- |
| `id` | UUID v7 | `MUST NOT` dùng số tự tăng làm định danh công khai |
| `email` | text, duy nhất, thường hóa | Lưu bản thường hóa để so khớp; giữ bản gốc để hiển thị |
| `email_verified_at` | timestamp, cho phép rỗng | Rỗng nghĩa là chưa xác minh. `MUST NOT` dùng cờ boolean - mất mốc thời gian là mất khả năng tính hạn |
| `status` | enum | Theo bảng 9.2 |
| `display_name` | text | Điền sau, có thể rỗng |
| `avatar_url` | text | Theo [`ECOSYSTEM_IDENTITY.md`](ECOSYSTEM_IDENTITY.md) |
| `created_at` | timestamp | Mốc bắt đầu đếm 7 ngày |
| `last_seen_at` | timestamp | Phục vụ dọn tài khoản rác |
| `deletion_requested_at` | timestamp, cho phép rỗng | Mốc bắt đầu ân hạn 30 ngày |

Danh tính liên kết nằm ở bảng riêng `account_identities`
(`user_id`, `provider`, `provider_user_id`, `email`, `email_verified`,
`linked_at`), khóa duy nhất trên cặp (`provider`, `provider_user_id`).

### 9.2. Các trạng thái

| `status` | Nghĩa | Vào bằng cách nào | Ra bằng cách nào |
| --- | --- | --- | --- |
| `active` | Bình thường | Mặc định khi tạo | - |
| `restricted` | Quá hạn xác minh 7 ngày | Tự động | Xác minh xong thì tự về `active` |
| `suspended` | Tạm khóa do vi phạm hoặc dấu hiệu bất thường | Quản trị viên, hoặc tự động khi phát hiện tái dùng refresh token | Quản trị viên gỡ |
| `locked` | Khóa do đăng nhập sai quá nhiều | Tự động | Tự mở sau thời gian chờ, hoặc qua đặt lại mật khẩu |
| `pending_deletion` | Người dùng đã yêu cầu xóa | Người dùng | Hủy yêu cầu trong 30 ngày |
| `deleted` | Đã ẩn danh hóa | Hết 30 ngày | Không |

Mọi lần đổi `status` `MUST` ghi **nhật ký kiểm toán** không sửa được: ai đổi, từ
gì sang gì, lý do, thời điểm, IP. Nhật ký này `MUST` giữ tối thiểu **12 tháng**.

---

## 10. Ma trận quyền theo trạng thái

`MUST` cài đặt đúng bảng này ở tầng máy chủ. Cột trái là điều kiện, không phải
gợi ý giao diện.

| Thao tác | Khách | Chưa xác minh (ân hạn) | Chưa xác minh (quá hạn) | Đã xác minh | Quản trị |
| --- | --- | --- | --- | --- | --- |
| Xem nội dung công khai | có | có | có | có | có |
| Đăng nhập | có | có | có | có | có |
| Xem hồ sơ của mình | không | có | có | có | có |
| Sửa hồ sơ, đổi ảnh đại diện | không | có | không | có | có |
| Gửi lại thư xác minh, đổi email chính | không | có | có | có | có |
| Bình luận, đánh giá | không | **không** | không | có | có |
| Đăng nội dung, tải tệp lên | không | **không** | không | có | có |
| Truy cập trang chỉ dành cho tài khoản | không | có | **không** | có | có |
| Gọi API ghi công khai | không | **không** | không | có | có |
| Xuất dữ liệu, xóa tài khoản | không | có | có | có | có |
| Trang quản trị | không | không | không | không | có, kèm 2FA |

- Bị chặn `MUST` trả `HTTP 403` kèm thân phản hồi nêu **mã lý do máy đọc được**
  (`account_unverified`, `account_restricted`, `account_suspended`) để giao diện
  hiện đúng thông điệp. `MUST NOT` trả `404` hay lỗi chung chung.
- Giao diện `MUST NOT` chỉ ẩn nút. Nút vẫn hiện, ở trạng thái `Disabled` theo
  [`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md) mục 5, kèm tooltip nói vì sao và cách gỡ.
  Ẩn đi thì người dùng tưởng tính năng không tồn tại.

---

## 11. Xác thực hai lớp và khôi phục

- 2FA `MUST` dùng **TOTP** (RFC 6238, 30 giây, 6 chữ số), chấp nhận lệch một cửa
  sổ trước và sau. `MUST NOT` dùng SMS làm lớp thứ hai mặc định - SIM swap là rủi
  ro thật và SMS quốc tế còn tốn tiền.
- Bật 2FA `MUST` sinh **10 mã dự phòng** dùng một lần, hiển thị đúng một lần, có
  nút tải về và nút sao chép. Mã `MUST` lưu dạng băm.
- `MUST` bắt buộc 2FA cho mọi tài khoản có quyền quản trị.
- `SHOULD` hỗ trợ **Passkey** (WebAuthn) như lối vào không mật khẩu. Khi có
  passkey, nó `MUST` đủ tư cách thay cho cả mật khẩu lẫn TOTP.
- Tắt 2FA `MUST` yêu cầu xác thực lại (mức 3) và `MUST` gửi email thông báo.
- Khôi phục khi mất cả thiết bị lẫn mã dự phòng `MUST` là quy trình có con người
  duyệt, `MUST NOT` tự động hóa. Đây chính là cửa hậu mà kẻ tấn công nhắm vào.

---

## 12. Đổi mật khẩu, đổi email, xóa tài khoản

Cả ba `MUST` yêu cầu xác thực lại (mục 8.5 mức 3) và `MUST` gửi email thông báo
tới **địa chỉ cũ** kèm câu "Không phải bạn? Bấm vào đây" dẫn tới luồng khóa khẩn.

**Đổi mật khẩu**
- `MUST` hỏi mật khẩu hiện tại (trừ luồng đặt lại qua email).
- `MUST` thu hồi mọi phiên khác sau khi đổi, giữ lại phiên đang thao tác.

**Đặt lại mật khẩu (quên mật khẩu)**
- Token `MUST` ngẫu nhiên tối thiểu 256 bit, lưu dạng băm, hạn **60 phút**, dùng
  một lần, và `MUST` mất hiệu lực khi mật khẩu đổi bằng đường khác.
- Phản hồi `MUST` như nhau dù email có tồn tại hay không (mục 6).

**Đổi email chính**
- Địa chỉ mới `MUST` được xác minh **trước khi** thay thế địa chỉ cũ. Trong lúc
  chờ, địa chỉ cũ vẫn là địa chỉ chính.
- Sau khi đổi, `email_verified_at` `MUST` được đặt lại theo mốc xác minh của địa
  chỉ mới, `MUST NOT` giữ mốc cũ.

**Xóa tài khoản**
- `MUST` có ân hạn **30 ngày** ở trạng thái `pending_deletion`, hủy được bằng một
  lần đăng nhập kèm xác nhận.
- Hết hạn thì `MUST` **ẩn danh hóa**, không xóa cứng dòng dữ liệu nếu nó còn được
  tham chiếu: email và tên thay bằng giá trị vô danh, ảnh đại diện xóa hẳn khỏi
  kho lưu trữ, nội dung công khai xử lý theo chính sách của sản phẩm và `MUST`
  nói rõ trong hộp thoại xác nhận.
- `MUST` cho **xuất dữ liệu** (JSON) trước khi xóa, tải về ngay hoặc gửi liên kết
  có hạn qua email.

---

## 13. Giao diện bắt buộc

### 13.1. Đường dẫn chuẩn

Bộ đường dẫn này là của **cổng** (mục 2.1); website sản phẩm `MUST NOT` có các trang đó, chỉ có đường chuyển hướng
sang cổng và đường nhận `redirect_uri`. Cổng `MUST` dùng đúng bộ đường dẫn này. Đồng nhất đường dẫn là điều
kiện để chia sẻ liên kết giữa các sản phẩm mà không hỏng.

```
/dang-nhap                     đăng nhập
/dang-ky                       đăng ký
/quen-mat-khau                 yêu cầu đặt lại mật khẩu
/dat-lai-mat-khau              đặt mật khẩu mới (có token)
/xac-minh                      trang trạng thái xác minh, gửi lại thư
/xac-minh/xac-nhan             đích của liên kết trong email
/tai-khoan                     tổng quan tài khoản
/tai-khoan/ho-so               hồ sơ cá nhân, ảnh đại diện
/tai-khoan/bao-mat             mật khẩu, 2FA, liên kết Google/Apple/GitHub
/tai-khoan/phien               thiết bị và phiên đang đăng nhập
/tai-khoan/du-lieu             xuất dữ liệu, xóa tài khoản
```

- Đường dẫn `MUST` không dấu, chữ thường, nối bằng gạch ngang ngắn `-`.
- Sản phẩm tiếng Anh `MAY` dùng bản dịch tương ứng nhưng `MUST` giữ nguyên cấu
  trúc cây và `MUST` chuyển hướng `301` từ bản tiếng Việt.

### 13.2. Bố cục màn hình đăng nhập và đăng ký (v3.3.0, mẫu Quly Thu Chi + Lark)

```
+---------------------------------------------------+
|                                  (🌐 Tiếng Việt ▾)|  chọn ngôn ngữ, mặc định theo hệ thống
|  [ logo sản phẩm ]                                |  logo 48px (BRAND_ASSETS mục 2)
|  Chào mừng tới <Tên sản phẩm>                     |  24-28px / 700
|  Một câu giá trị (vd. "Dữ liệu được mã hoá ngay   |  14px, text-muted
|  trên thiết bị của bạn.")                         |
|                                                   |
|  [ (G)  Tiếp tục với Google              ]        |  cao 44px (app) / 40px (web)
|  [ (A)  Tiếp tục với Apple               ]        |  chỉ khi mục 3.2 áp dụng
|  [ (GH) Tiếp tục với GitHub              ]        |
|  [ (@)  Tài khoản TsuMIND (email)         ]        |  web IdP: ô email + "Tiếp" (định danh trước)
|           "Lần trước bạn dùng cách này"           |  nhãn trên đúng nút đã dùng
|                                                   |
|  ( ) Tôi đã đọc và chấp nhận Điều khoản dịch vụ   |  ô đồng ý, KHÔNG tích sẵn (mục 13.4)
|      và Chính sách quyền riêng tư.                |
|                                                   |
|  ---------- Thêm tuỳ chọn đăng nhập ----------    |  12px, text-muted
|  [ (🔑) Tiếp tục với khoá truy cập       ]        |  mục 3.0
|  [ (🏢) Tiếp tục bằng SSO                ]        |  mục 3.0, có điều kiện
|                                                   |
|              Quét để đăng nhập                    |  liên kết (app) / khung QR cột phải (web ≥ 960px)
|  ------------------ hoặc ------------------       |  chỉ hạng C / app có chế độ khách
|  [      Dùng ngay, không cần tài khoản     ]      |  mục 14; nói rõ dữ liệu chỉ lưu trên máy
+---------------------------------------------------+
```

- Khung này **chỉ cổng vẽ** (mục 2.1). App cài đặt và website sản phẩm không dựng lại nó: chỉ có mục Tài khoản với nút
  "Đăng nhập trên trình duyệt" / "Đăng nhập" và "Mở trang tài khoản". Hạng C thêm "Dùng ngay, không cần tài khoản"
  ở nơi sản phẩm có màn chào. `MUST NOT` dùng `TsuSignInScreen` hay thành phần `SignIn` ngoài cổng.

- Khung `MUST` rộng tối đa **400px**, căn giữa, nền `bg-surface`, `radius-lg`,
  `shadow-md`, đệm trong 32px (24px ở màn hình dưới 480px).
- Nút nhà cung cấp `MUST` nằm **trên** biểu mẫu email. Đa số người dùng chọn
  đường đó; bắt họ cuộn qua biểu mẫu là ma sát vô ích.
- Lỗi `MUST` hiện ngay dưới ô sai, chữ 13px màu `danger`, kèm `aria-describedby`.
  Lỗi toàn biểu mẫu hiện ở một dải phía trên nút gửi, `role="alert"`.
- `MUST` có trạng thái đang xử lý cho nút gửi: vô hiệu nút, đổi nhãn thành
  `Đang đăng nhập...`, `MUST NOT` để bấm hai lần.
- Ô email `MUST` có `autocomplete="username"`, ô mật khẩu `autocomplete="current-password"`
  (đăng ký: `new-password`), `inputmode="email"`. Trình quản lý mật khẩu là đồng
  minh, không phải kẻ địch.
- Toàn bộ luồng `MUST` dùng được **chỉ bằng bàn phím**, thứ tự `Tab` đúng theo thứ
  tự nhìn thấy, vòng focus theo `DESIGN_SYSTEM.md` mục 5.
- `MUST` giữ hoạt động ở cả hai chế độ nền Sáng/Tối, logo theo
  [`BRAND_ASSETS.md`](BRAND_ASSETS.md) mục 4.

### 13.4. Ô đồng ý Điều khoản (từ v3.3.0)

- Màn đăng nhập/đăng ký của cổng `MUST` có ô *"Tôi đã đọc và chấp nhận Điều khoản dịch vụ và Chính sách quyền riêng tư."*,
  hai cụm là liên kết tới `/terms/` và `/privacy/` (mục 13.1). `MUST NOT` tích sẵn - Luật 91/2025/QH15 Điều 9, NĐ 356/2025/NĐ-CP Điều 6
  đòi sự đồng ý rõ ràng, chủ động.
- Bấm một lối vào khi chưa tích ⇒ mở bảng dưới (bottom sheet) tóm tắt hai văn bản + nút **"Đồng ý và tiếp tục"** +
  "Huỷ". `MUST NOT` chỉ rung/đổi màu mà không nói lý do.
- IdP lưu `terms_version` + `privacy_version` + thời điểm đồng ý; văn bản đổi bản ⇒ hỏi lại ở lần đăng nhập kế tiếp.
- Chế độ khách (hạng C, mục 14) không bắt tích ô; dòng 12px dưới nút ghi "Dùng ngay nghĩa là bạn đồng ý Điều khoản".

### 13.3. Thông điệp

- `MUST` viết bằng tiếng Việt tự nhiên, nói người dùng **làm gì tiếp theo**.
- `MUST NOT` in mã lỗi kỹ thuật hay dấu vết ngăn xếp ra giao diện.
- Bảng thông điệp chuẩn, dùng nguyên văn:

| Tình huống | Nội dung |
| --- | --- |
| Sai email hoặc mật khẩu | `Email hoặc mật khẩu không đúng.` |
| Tài khoản bị khóa tạm | `Tài khoản tạm khóa do đăng nhập sai nhiều lần. Thử lại sau {n} phút.` |
| Chưa xác minh, còn hạn | `Tài khoản chưa xác minh. Còn {n} ngày trước khi bị hạn chế.` |
| Chưa xác minh, quá hạn | `Tài khoản đã bị hạn chế do chưa xác minh email. Xác minh để dùng lại đầy đủ.` |
| Gửi lại thư xác minh | `Đã gửi. Kiểm tra hộp thư của {email}, cả mục Spam.` |
| Quên mật khẩu | `Nếu email này có tài khoản, chúng tôi đã gửi hướng dẫn tới đó.` |

---

## 14. Sản phẩm chạy ngoại tuyến

Áp cho hạng C, và cho hạng B khi mất mạng.

### 14.1. Nguyên tắc

- Chức năng lõi `MUST` chạy đủ ở **chế độ khách**, không tài khoản, không mạng.
  Với `tsuswico`, rà quét và xuất báo cáo là chức năng lõi.
- Nút đăng nhập `MUST` nói rõ nó mở thêm gì. Ví dụ đúng: `Đăng nhập tài khoản
  TsuMIND để nhận huy hiệu và quyền lợi Pro`. Ví dụ sai: một nút `Đăng nhập`
  trống nghĩa.
- `MUST NOT` gọi mạng ngầm khi người dùng chưa đăng nhập. Phần mềm rà quét máy
  tính mà tự gọi ra ngoài là điều đầu tiên bị công cụ bảo mật gắn cờ, và đúng ra
  phải như vậy.
- `MUST` có công tắc **Chế độ ngoại tuyến hoàn toàn** trong Cài đặt, khi bật thì
  chặn mọi kết nối ra, kể cả kiểm tra bản cập nhật; khi đó mọi tính năng cần máy
  chủ tắt và bật lại chỉ sau khi qua cổng phiên bản ([`APP_INTEGRITY.md`](APP_INTEGRITY.md) mục 2.2).

### 14.2. Token khi ngoại tuyến

- Refresh token `MUST` lưu trong kho bí mật của hệ điều hành: Windows Credential
  Manager, macOS Keychain, Secret Service trên Linux. `MUST NOT` lưu vào tệp
  cấu hình, kể cả có mã hóa bằng khóa nằm cạnh nó.
- Ngoại tuyến, phiên `MAY` được coi là còn hiệu lực tối đa **7 ngày** kể từ lần
  xác thực trực tuyến gần nhất. Quá hạn thì `MUST` quay về chế độ khách, `MUST
  NOT` chặn chức năng lõi.
- Tài nguyên đã tải về `MUST` xóa được bằng một nút **Đăng xuất và xóa dữ liệu
  cục bộ**.

### 14.3. Mã cài đặt (từ v3.9.0)

Dùng để ghi nhận sản phẩm/thiết bị đã dùng và chống lạm dụng
([`PRODUCT_POLICY.md`](PRODUCT_POLICY.md) mục 7.7), không để định danh máy.

- `MUST` là chuỗi **ngẫu nhiên 128 bit** từ bộ sinh số ngẫu nhiên mật mã của nền
  tảng, mã hoá base64url không đệm, sinh ở **lần chạy đầu** và lưu cục bộ cùng
  chỗ với cài đặt của app. Gỡ cài đặt hoặc **Đăng xuất và xóa dữ liệu cục bộ**
  thì mất mã - lần sau sinh mã mới.
- `MUST NOT` suy ra từ IMEI, MAC, số sê-ri, Android ID, IDFV, mã quảng cáo, vân
  tay trình duyệt/phần cứng, hay bất kỳ giá trị nào sống lâu hơn bản cài.
- Chỉ gửi khi người dùng **đã đăng nhập**, trong header `X-Tsu-Installation` của
  các lượt gọi lấy quyền lợi (`/api/me/entitlements`, `/api/rp/entitlements/*`)
  và API của sản phẩm. Chưa đăng nhập ⇒ không gửi đi đâu (mục 14.1).
- Máy chủ chỉ lưu **HMAC-SHA-256** của mã với khoá bí mật phía máy chủ, trong
  bảng `AppInstallation {userId, clientId, installationIdHash, platform,
  lastSeenAt}`; JWS quyền lợi chỉ trả số đếm `devices_30d`, KHÔNG trả danh sách.
  Bản ghi không hoạt động quá 90 ngày `MUST` bị xóa.
- Header sai định dạng (không phải 22 ký tự base64url) ⇒ bỏ qua, không đếm,
  không làm hỏng lượt gọi.

### 14.4. Lối đăng nhập chủ động - không nhắc tự động (v4.0.0)

> Chủ dự án 26/11/2026, phiếu `20261126-LG4` (thay `20261126-LG3`): định hướng của **mọi** sản phẩm TsuMIND là không
> quảng cáo, không thông báo làm phiền ([`PRODUCT_POLICY.md`](PRODUCT_POLICY.md) mục 3.8). Đăng nhập - bằng tài khoản
> TsuMIND hay Google, GitHub, Apple, nhà cung cấp khác ở mục 3.0 - là việc **người dùng tự chọn**, không bao giờ được
> sản phẩm tự đẩy ra. Áp cho mọi sản phẩm có giao diện người dùng: web, app di động, desktop, trò chơi, CLI.

**Vì sao vẫn nên có tài khoản** (khớp `PRODUCT_POLICY` 7.7): khôi phục tài khoản và quyền lợi khi đổi máy, gửi báo cáo
sự cố gắn tài khoản, để máy chủ đánh giá trạng thái tài khoản (mục 9). Các lý do này được **giải thích tại chỗ người dùng
tự tìm tới** (Cài đặt › Tài khoản, `https://tsumind.com/privacy#dang-nhap`), không bằng lời nhắc tự hiện.

#### 14.4.1. Cấm (`MUST NOT`)

Sản phẩm `MUST NOT` tự hiển thị, vào bất kỳ thời điểm nào (lần mở đầu, khi có mạng trở lại, sau tác vụ lõi, theo hẹn
giờ, khi hết phiên ngoại tuyến 7 ngày), bất kỳ bề mặt nào mời/nhắc đăng nhập hay liên kết tài khoản nhà cung cấp:

| # | Bề mặt bị cấm khi người dùng chưa bấm gì |
| :-: | --- |
| N1 | Modal, hộp thoại, bottom sheet, trang chen ngang (interstitial), màn chào "Đăng nhập để tiếp tục" có nút bỏ qua |
| N2 | Toast, snackbar, biểu ngữ (banner) trong app, thẻ nổi trên màn chính |
| N3 | Thông báo hệ điều hành (push/local notification), email, huy hiệu số trên biểu tượng app |
| N4 | Chấm đỏ, nhấp nháy, viền nhấn, mũi tên chỉ vào mục Tài khoản để thu hút đăng nhập |
| N5 | Dòng gợi ý tự in ở CLI (stderr/stdout) - CLI chỉ liệt kê lệnh `login` trong `--help` |
| N6 | Google One Tap, "Sign in with Apple" tự bật, gợi ý tài khoản Credential Manager tự hiện, `prompt=none` dò ngầm |

Không có hằng số nhịp, bộ đếm lần hiện, trạng thái "Để sau"/"Không nhắc 30 ngày": cơ chế đó bị **bỏ hẳn**.

#### 14.4.2. Phải có (`MUST`)

1. **Lối vào cố định, thụ động**: Cài đặt › Tài khoản (hoặc ảnh đại diện/biểu tượng người dùng ở góc trên). Khi chưa đăng
   nhập, mục này chỉ ghi trạng thái trung tính ("Chưa đăng nhập") + nút **Đăng nhập**, cùng kiểu chữ/màu với các mục cài
   đặt khác, kèm một đoạn ngắn "Vì sao nên đăng nhập?" mở `https://tsumind.com/privacy#dang-nhap`.
2. **Theo ngữ cảnh, chỉ khi người dùng bấm**: chức năng tự bản chất cần tài khoản (xem hồ sơ,
   gửi báo cáo gắn tài khoản, "Quét để đăng nhập" ở [`CROSS_DEVICE_LOGIN.md`](CROSS_DEVICE_LOGIN.md))
   được mở trang/hộp chọn đăng nhập **như phản hồi trực tiếp của cú bấm đó**; đóng lại thì quay về chỗ cũ, không hỏi lại
   trong cùng thao tác. Hạng A/B: chức năng cần tài khoản vẫn đi qua trang đăng nhập như mục 13.
3. **Báo cáo sự cố** gửi được ẩn danh; ô "Gắn tài khoản" (không tích sẵn) chỉ mở đăng nhập khi người dùng tích.
4. **Hạng C** không bao giờ chặn chức năng lõi (mục 1); chế độ khách là trải nghiệm đầy đủ, không phải bản "chờ đăng nhập".
5. Phiên ngoại tuyến quá 7 ngày (mục 14.2): app lặng lẽ về trạng thái chưa đăng nhập ở mục Tài khoản (kèm dòng trạng
   thái "Phiên đã hết hạn - Đăng nhập lại"), `MUST NOT` bật hộp thoại.
6. Dữ liệu cục bộ của cơ chế cũ (`tsu.signin_reminder.next_at`, `tsu.signin_reminder.dismiss_count`, khoá tương đương ở
   web/desktop) `MUST` bị xoá ở lần chạy đầu sau khi nâng cấp (Flutter: `removeLegacyLocalKeys` của `tsumind_ui`).

#### 14.4.3. Bảo mật của luồng đăng nhập

- Sản phẩm `MUST NOT` có màn chọn lối vào hay ô nhập email/mật khẩu/mã (mục 2.1). Bấm **Đăng nhập trên trình duyệt** ⇒
  luồng mục 4: Authorization Code + PKCE `S256`, `state` + `nonce`, qua **trình duyệt hệ thống** (Android Custom Tabs,
  iOS/macOS `ASWebAuthenticationSession`, desktop trình duyệt mặc định + vòng lặp `127.0.0.1`, RFC 8252).
  `MUST NOT` WebView nhúng. Người dùng chọn lối vào và gõ mật khẩu chỉ trên trang của cổng (hoặc của nhà cung cấp mà
  cổng chuyển tới) - chống trang giả mạo và đánh cắp mật khẩu.
- Phạm vi xin đúng mục 3.1 / `PRODUCT_POLICY` 7.7 (`openid email profile`; GitHub `read:user user:email`).
- Token cất trong kho bí mật hệ điều hành (mục 14.2), gắn khoá DPoP khi sản phẩm đã bật
  ([`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 6); mã cài đặt chỉ gửi sau khi đăng nhập (mục 14.3).
- **Trạng thái tài khoản do máy chủ quyết.** Sau đăng nhập và ở mỗi lần làm mới token, app đọc `status` (mục 9.2) từ
  IdP. `suspended`/`restricted` ⇒ hiện huy hiệu + lý do + đường khiếu nại (mục 8.4) **trong mục Tài khoản**, áp hạn chế
  theo `403` + mã lý do của máy chủ (mục 10); app `MUST NOT` tự suy luận vi phạm ở máy khách. Hạng C bị `suspended` mất
  phần cộng thêm nhưng vẫn dùng chức năng lõi và **Xuất dữ liệu**.
- Trước khi người dùng bấm một lối vào, app `MUST NOT` gửi bất kỳ gói nào (mục 14.1) - kể cả để biết có mạng hay không.

#### 14.4.4. Thư viện chung

| Nền tảng | Thành phần |
| --- | --- |
| Flutter | `tsumind_ui` `TsuAccountTile` (mục Tài khoản thụ động) với hai nút mục 2.1; `TsuSignInSheet`/`TsuSignInScreen` **ngừng dùng**; `TsuSignInReminder`/`SignInReminderPolicy` **ngừng dùng** - gỡ ở MAJOR kế tiếp của `tsumind_ui` |
| Web | `@tsumind/ui` `<tsu-account-entry>`; `<tsu-signin-reminder>` ngừng dùng, không gắn vào trang nào |
| .NET (WinUI/WPF), Tauri, C++ (MFC) | Mục Tài khoản trong Cài đặt theo token [`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md); không hộp thoại nhắc |

#### 14.4.5. Kiểm thử bắt buộc

Ca 17 ở mục 16: chưa đăng nhập, có mạng, mở app ≥ 5 phiên và dùng hết tác vụ lõi (đồng hồ giả lập qua 30 ngày) ⇒ **0**
bề mặt N1-N6 xuất hiện; phiên ngoại tuyến hết hạn ⇒ không hộp thoại, mục Tài khoản ghi "Phiên đã hết hạn"; bấm chức năng
cần tài khoản ⇒ mở đúng một màn đăng nhập, đóng ⇒ quay về chỗ cũ; khoá cũ `tsu.signin_reminder.*` bị xoá sau nâng cấp;
không lưu lượng mạng trước khi bấm lối vào (proxy hoặc mock HTTP); luồng trình duyệt hệ thống có PKCE + `state`; CLI
không in dòng gợi ý đăng nhập.

**Tuân thủ cửa hàng:** đăng nhập hoàn toàn tuỳ chọn và chỉ do người dùng mở, khớp App Store Review Guidelines 5.1.1(v)
và chính sách Dữ liệu người dùng của Google Play; `STORE_SUBMISSION.md` không cần khai thêm.

---

## 15. Chuẩn API

Mọi endpoint gắn phiên bản theo [`VERSIONING.md`](VERSIONING.md) mục 4.

```
POST   /api/v1/auth/register            đăng ký bằng email
POST   /api/v1/auth/login               đăng nhập bằng email
POST   /api/v1/auth/logout              thu hồi phiên hiện tại
POST   /api/v1/auth/refresh             xoay vòng token
GET    /api/v1/auth/providers           nhà cung cấp IdP đang bật (RP dựng nút từ đây)
GET    /api/v1/auth/providers/{p}       bắt đầu luồng OIDC (p = google|apple|github)
GET    /api/v1/auth/providers/{p}/callback
POST   /api/v1/auth/providers/apple/callback   Apple form_post (mục 3.2)
POST   /api/v1/auth/providers/apple/notifications   thông báo máy chủ tới máy chủ của Apple
POST   /api/v1/auth/verify/resend       gửi lại thư xác minh
POST   /api/v1/auth/verify/confirm      xác nhận token xác minh
POST   /api/v1/auth/password/forgot     yêu cầu đặt lại
POST   /api/v1/auth/password/reset      đặt mật khẩu mới
GET    /api/v1/me                       hồ sơ + trạng thái xác minh
PATCH  /api/v1/me                       sửa hồ sơ
GET    /api/v1/me/sessions              danh sách phiên
DELETE /api/v1/me/sessions/{id}         thu hồi một phiên
GET    /api/v1/me/identities            danh sách liên kết
DELETE /api/v1/me/identities/{id}       gỡ liên kết
POST   /api/v1/me/deletion              yêu cầu xóa tài khoản
DELETE /api/v1/me/deletion              hủy yêu cầu xóa
```

`GET /api/v1/me` `MUST` trả đủ khối trạng thái sau - giao diện dựa hoàn toàn vào
nó, `MUST NOT` để giao diện tự tính hạn:

```json
{
  "id": "018f...",
  "email": "nguoi.dung@vi.du",
  "display_name": "Người dùng",
  "avatar_url": "https://cdn.tsumind.com/avatars/018f....webp",
  "status": "active",
  "verification": {
    "state": "unverified",
    "verified_at": null,
    "grace_ends_at": "<ISO8601 UTC>",
    "days_remaining": 4,
    "restricted": false
  },
  "identities": ["google"],
  "two_factor_enabled": false
}
```

- `days_remaining` `MUST` do máy chủ tính. Đồng hồ máy khách sai là chuyện thường
  và nó sẽ sinh ra hai con số khác nhau ở hai chỗ.
- Mã lỗi `MUST` là chuỗi máy đọc được trong trường `code`, kèm `message` tiếng
  Việt để hiện thẳng ra giao diện.

---

## 16. Kiểm thử bắt buộc

Ngoài ngưỡng chung ở [`TESTING_QUALITY.md`](TESTING_QUALITY.md), luồng xác thực
`MUST` có test tự động cho đủ các ca sau. Đây là danh sách tối thiểu, không phải
danh sách đầy đủ.

1. Đăng ký, xác minh, đăng nhập - luồng thuận.
2. Token xác minh hết hạn, và token dùng lại lần hai.
3. Tài khoản chưa xác minh **trong** ân hạn: bị chặn đúng các thao tác ghi ở
   bảng mục 10.
4. Tài khoản chưa xác minh **quá** ân hạn: bị đẩy về trang xác minh.
5. Xác minh xong thì quyền khôi phục ngay, không cần đăng nhập lại.
6. Đăng nhập Google với `email_verified: false` **không** được gộp tự động.
7. Gỡ liên kết cuối cùng bị từ chối.
8. `state` sai hoặc thiếu ở đường quay về OIDC thì bị từ chối.
9. `?next=` trỏ ra ngoài tên miền bị từ chối.
10. Refresh token dùng lại lần hai thì cả cây phiên bị thu hồi.
11. Đăng nhập sai `n` lần thì bị khóa tạm và có độ trễ tăng dần.
12. Ít nhất một ca IDOR: người dùng A gọi `/api/v1/me/sessions/{id}` của B.
13. Thời gian phản hồi của `quên mật khẩu` không phân biệt email tồn tại hay
    không (chống dò tài khoản).
14. Toàn bộ luồng đăng nhập đi hết được chỉ bằng bàn phím.
15. Mã cài đặt (mục 14.3): sinh một lần, đủ 128 bit, không gửi khi chưa đăng
    nhập; máy chủ chỉ lưu HMAC; người dùng A không đọc được số thiết bị của B.
16. Apple (khi mục 3.2 áp dụng): callback `form_post` khớp `state` dù không có
    cookie `SameSite=Lax`; email `@privaterelay.appleid.com` không gộp tự động vào
    tài khoản có sẵn; thông báo `account-delete` gỡ liên kết; xoá tài khoản gọi
    `auth/revoke`.
17. Không nhắc đăng nhập tự động (mục 14.4.5): đủ các ca liệt kê ở đó, kể cả
    "0 bề mặt mời đăng nhập khi người dùng chưa bấm" và "không lưu lượng mạng
    trước khi người dùng bấm lối vào".
18. Một cổng (mục 2.1): `check-central-login.sh --strict` đạt; E2E sản phẩm: bấm Đăng nhập ⇒ trình duyệt hệ thống/cả
    trang tới đúng `authorization_endpoint` từ discovery, có PKCE `S256` + `state`; không màn nào của sản phẩm có ô mật
    khẩu tài khoản; các ca 1-14, 16 chạy ở repo cổng.

---

## 17. Checklist nghiệm thu

- [ ] Đã ghi hạng sản phẩm (A/B/C) vào `README.md`.
- [ ] Mục 2.1: sản phẩm không có trang/ô đăng nhập, không nút/SDK nhà cung cấp, không WebView; chỉ chuyển sang cổng;
  phiếu rà soát `RA_SOAT_DANG_NHAP` đã đóng. Các mục dưới về màn đăng nhập, đăng ký, hồ sơ áp cho repo cổng.
- [ ] Ba lối vào đủ và đúng thứ tự (hạng A, B); có Apple nếu phát hành App Store (mục 3.2).
- [ ] Authorization Code + PKCE, có `state` và `nonce`, `redirect_uri` khớp tuyệt đối.
- [ ] Gộp tài khoản chỉ khi `email_verified` đúng.
- [ ] Không lộ tài khoản có tồn tại hay không, ở cả ba luồng.
- [ ] Huy hiệu trạng thái có đủ màu, chữ và icon; có dải thông báo khi chưa xác minh.
- [ ] Hạn 7 ngày là hằng số cấu hình được; có nhắc ngày 3, ngày 6 và khi hết hạn.
- [ ] Hạn chế được thi hành ở tầng máy chủ, trả `403` kèm mã lý do.
- [ ] Có trang phiên đăng nhập và nút đăng xuất khỏi mọi thiết bị khác.
- [ ] Đổi mật khẩu, đổi email, xóa tài khoản đều yêu cầu xác thực lại và gửi email.
- [ ] Có xuất dữ liệu và ân hạn xóa 30 ngày.
- [ ] Hạng C chạy đủ chức năng lõi ở chế độ khách, không gọi mạng ngầm.
- [ ] Token ngoại tuyến nằm trong kho bí mật của hệ điều hành.
- [ ] Mã cài đặt ngẫu nhiên 128 bit, không dùng định danh phần cứng (mục 14.3).
- [ ] Mục 14.4: không bề mặt nào tự mời đăng nhập (N1-N6); có lối vào cố định thụ động trong Cài đặt › Tài khoản;
  đăng nhập theo ngữ cảnh chỉ mở từ cú bấm; khoá `tsu.signin_reminder.*` cũ đã xoá; không gọi mạng trước khi bấm.
- [ ] Đủ các ca kiểm thử ở mục 16 (ca 16 khi bật Apple).
- [ ] Đường dẫn đúng mục 13.1.
- [ ] Bố cục mục 13.2 (v3.3.0), ô đồng ý mục 13.4 không tích sẵn, lối vào bổ sung mục 3.0 lấy từ IdP.
- [ ] Hạng A, B: "Quét để đăng nhập" đạt checklist [`CROSS_DEVICE_LOGIN.md`](CROSS_DEVICE_LOGIN.md) mục 9.
- [ ] `./scripts/check-standards.sh` đạt.

---

## 18. Tài liệu liên quan

- [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 6 - mật khẩu, phiên, phân quyền
- [`ECOSYSTEM_IDENTITY.md`](ECOSYSTEM_IDENTITY.md) - trang hồ sơ, ảnh đại diện, tsumind.com
- [`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md) - token, component, trạng thái
- [`ACCESSIBILITY.md`](ACCESSIBILITY.md) - WCAG 2.1 AA
- [`DATA_TABLE.md`](DATA_TABLE.md) - bảng phiên đăng nhập, nhật ký kiểm toán
