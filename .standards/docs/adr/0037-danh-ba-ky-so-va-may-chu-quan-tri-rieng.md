# ADR-0037: Ngoại lệ "dữ liệu dùng chung phát từ trang quản trị riêng" - TsuTmyLINK tách khỏi UBND, danh bạ ký số

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án duyệt trực tiếp 16/12/2026 ở phiên bộ quy ước (phương án "duyệt, có Cloudflare Access"), phiếu
  `XD-0075`, bộ quy ước `v13.101.0`
- **Ngày**: 16/12/2026
- **Cập nhật**: 17/12/2026 - thêm mục 2.3.1 (phương án thay thế L3-A/L6-A: xác thực chỉ bằng Cloudflare Access), chủ dự án duyệt trực tiếp
  ở phiên bộ quy ước, phiếu `XD-0077`, bộ quy ước `v13.105.0`; cùng ngày chủ dự án chốt `tsutmylink` chỉ giữ một tài khoản quản trị ⇒ thêm
  đoạn "Một quản trị viên duy nhất" ở mục 2.3.1, bộ quy ước `v13.106.0`
- **Thay**: dòng `tsutmylink` ở bảng mục 4 [ADR-0035](0035-app-cong-vu-dung-dinh-danh-don-vi.md) (hết hiệu lực)
- **Liên quan**: [ADR-0008](0008-du-lieu-tuyet-doi-o-thiet-bi.md), [`CONTROL_PLANE.md`](../CONTROL_PLANE.md) mục 1, 2, 3, 5,
  [`PRODUCT_POLICY.md`](../PRODUCT_POLICY.md) mục 3.9, 7; repo `tsutmylink` ADR-0019 của repo đó

## 1. Bối cảnh

Chủ dự án 16/12/2026 (nguyên ý): tách TsuTmyLINK hoàn toàn khỏi dự án UBND; có website quản trị riêng để quản lý, giám sát, tạo/sửa/xoá tài
khoản và dữ liệu hệ thống, bảo mật ngang mức `ubnd`; "Danh bạ hệ thống" do quản trị viên sửa trên website đó và hiện thống nhất trên mọi
máy, không còn nhập gói cấu hình từng máy.

Yêu cầu này vướng hai quyết định đã chốt:

- ADR-0008: sản phẩm không có máy chủ dữ liệu, không tài khoản; mạng chỉ E1-E5. Khuôn E5 không vừa, vì đích do nhà phát triển ghim sẵn và
  chạy mặc định. E2 cũng không vừa, vì danh bạ đổi thường xuyên nên không ghim SHA-256 trong bản app được.
- `CONTROL_PLANE.md`: không mở vùng `quantri.` thứ hai, website sản phẩm không có trang quản trị hay trang đăng nhập riêng.

Ngoại lệ ADR-0035 gắn với định danh UBND và ghi rõ không tạo tiền lệ cho máy chủ riêng, nên không dùng lại được.

## 2. Quyết định

1. **Loại ngoại lệ mới**: sản phẩm mà chức năng chính cần một bộ dữ liệu dùng chung, công khai, do quản trị viên sửa thường xuyên. Chỉ sản
   phẩm có dòng ở mục 4. Agent không tự thêm dòng; mỗi dòng `MUST` có chủ dự án duyệt.
2. ADR-0008 vẫn áp nguyên cho mọi phần khác của app. **Người dùng app không có tài khoản, không đăng nhập**, không gửi dữ liệu lên máy chủ.
   Thêm đăng nhập cho người dùng app, hay đưa dữ liệu riêng của người dùng (sổ văn bản, nhắc việc, tệp, ghim) lên máy chủ, là quyết định
   khác: cần chủ dự án duyệt và sửa ADR này.
   **Sửa 23/12/2026**: sản phẩm có tên ở mục 4 [ADR-0044](0044-he-thong-lam-viec-nhom-cua-to-chuc.md) được làm việc đó trong phạm vi tổ chức, theo điều kiện của ADR-0044. Người dùng ngoài tổ chức vẫn theo điểm này.

### 2.1. Phía app: chỉ tải bản phát đã ký (`MUST`)

- Chỉ `GET` qua HTTPS tới đúng máy chủ phát ở mục 4. Không cookie, token, thân yêu cầu, tham số hay header định danh người dùng/máy;
  `User-Agent` chung `TsuMIND/<sản phẩm>`. Được dùng `ETag`/`If-None-Match` khi `ETag` chỉ suy từ nội dung bản phát, giống nhau cho mọi máy.
- App không biết, không gọi, không liên kết tới trang hay API quản trị.
- Kiểm chữ ký **Ed25519** trên toàn bộ byte nhận được, bằng khoá công khai ghim trong app, TRƯỚC khi phân tích nội dung; giới hạn kích
  thước tải. Trong phần được ký có tên sản phẩm, loại dữ liệu, phiên bản định dạng và số phát hành. Sai bất kỳ điểm nào ⇒ bỏ, giữ bản tốt cuối. Không có mạng ⇒ app vẫn dùng đủ bằng bản đang giữ hoặc bản đi kèm bộ cài.
- **Chống bản cũ và lộ khoá**: số phát hành so theo TỪNG khoá; nhỏ hơn bản đang giữ, hoặc bằng mà khác nội dung ⇒ bỏ. Đã nhận một bản hợp lệ
  ký bằng khoá dự phòng ⇒ từ chối vĩnh viễn khoá cũ, kể cả sau khi mở lại app. Nhờ vậy kẻ giữ khoá cũ không chặn được bản sạch bằng cách phát
  số rất lớn. Khôi phục phiên bản là phát hành lại nội dung cũ với số MỚI.
- **Giám sát (E5)**: mục trong danh bạ đã ký được coi là đích người dùng tự nạp theo ADR-0008 mục 2.3 điểm 2 CHỈ khi chính người dùng bật giám
  sát cho mục đó trên máy. URL của mục đổi ⇒ cờ giám sát tắt lại. Mọi điều kiện khác của E5 giữ nguyên.
- Bản phát **chỉ là dữ liệu hiển thị**. Nó `MUST NOT` đổi cấu hình, bật tính năng, bật giám sát, khai dải IP riêng hay chứa mã/HTML chạy được
  (ADR-0008 mục 2.2 vẫn cấm cấu hình từ xa).
- Mở liên kết trong danh bạ theo `PRODUCT_POLICY.md` mục 3.9 điểm 5: người dùng tự bấm, app tự kiểm đủ cú pháp dù bản phát đã ký, thẻ hiện
  tên miền đích. Liên kết đổi tên miền so với bản trước `SHOULD` có dấu báo.
- `/privacy`, `PRIVACY.md` và khai An toàn dữ liệu nêu đường tải này trước bản phát hành đầu tiên có nó.

### 2.2. Bản phát (`MUST`)

- Tệp tĩnh, công khai, tách khỏi API quản trị về tên miền: API hỏng hay bị chặn thì bản phát vẫn tải được, và máy chủ phát không có đường
  ghi nào. Không bật phân tích lưu lượng, không lưu nhật ký gắn địa chỉ IP với lượt tải.
- Máy chủ từ chối phát hành mục không qua bộ kiểm cú pháp của app (`PRODUCT_POLICY.md` mục 3.9 điểm 5(b): chỉ `https`, không `userinfo`, `\`,
  `xn--`, dấu chấm cuối...), IP riêng/loopback, tên miền nội bộ, hoặc token/mật khẩu trong tham số. Không dữ liệu cá nhân.
- **Khoá ký danh bạ là khoá riêng**, không dùng chung với khoá updater, khoá bản kê hay khoá ký gói. Nó nằm trên máy chủ nên coi là khoá
  trực tuyến: chỉ ký được danh bạ. App ghim hai khoá công khai (đang dùng + dự phòng); khoá riêng dự phòng không nằm trên máy chủ. Có runbook
  xoay và đã diễn tập trước khi ra mắt.

### 2.3. Phía quản trị (`MUST`)

Là ngoại lệ của `CONTROL_PLANE.md` mục 1, mục 2 điểm 6 và mục 5 điểm 1, chỉ cho tên miền quản trị ở mục 4. Bảy lớp khoá của mục 3 tài liệu đó
áp tương đương:

| Lớp | Yêu cầu |
| --- | --- |
| L1 | **Cloudflare Access** phủ cả tên miền, kể cả `/api`; danh sách email cụ thể; phiên ≤ 24 giờ. Tắt hoặc chặn mọi đường vòng qua Access: `workers.dev`, `*.pages.dev`, URL xem trước. Giám sát dùng Service Token riêng, chỉ `GET /healthz` |
| L2 | Worker kiểm JWT của Access (`aud`, `iss`, chữ ký, hạn) ở mọi request, kể cả tệp tĩnh (Worker chạy trước tệp tĩnh); thiếu, sai hoặc không tải được khoá ⇒ từ chối |
| L3 | Tài khoản quản trị riêng của sản phẩm, do cấp trên tạo, không tự đăng ký. MFA bắt buộc (passkey ưu tiên, TOTP dự phòng). Mật khẩu băm theo `SECURITY_BASELINE.md` mục 6.1 (ưu tiên Argon2id), không ai xem lại được; đo không đạt trên hạ tầng miễn phí ⇒ bỏ mật khẩu, chỉ dùng passkey, không hạ tham số băm. Email Access và tài khoản đăng nhập `MUST` là cùng một người |
| L4 | Quyền kiểm ở máy chủ cho từng thao tác, đọc từ CSDL, mặc định từ chối; test `403` cho từng cặp vai trò × hành động |
| L5 | Tách khỏi phần còn lại của hệ: không dùng chung CSDL, khoá, token, phiên với `console.`, `id.`, UBND hay sản phẩm khác |
| L6 | Xác thực lại ≤ 5 phút cho phát hành, đổi vai trò, xoá tài khoản, xoay khoá. Có từ hai quản trị viên trở lên thì `SHOULD` bắt người phát hành khác người soạn |
| L7 | Nhật ký kiểm toán chỉ-thêm có chuỗi băm, không chứa mật khẩu, mã MFA, token |

Thêm: runbook cửa khẩn cấp theo `CONTROL_PLANE.md` mục 3 (chỉ chủ dự án, không tài khoản cửa sau trong mã), `noindex`, CSP không tài nguyên bên thứ ba, giới hạn tần suất, sao lưu CSDL có mã hoá và đã diễn tập khôi phục. Website công khai, app
và tài liệu người dùng `MUST NOT` dẫn tới trang quản trị. Mã trang quản trị và API nằm trong thư mục `admin/` ở gốc repo, dựng và triển khai
riêng, không vào bộ cài hay website. Trang đăng nhập trong `admin/` khai ở `.central-login-allow` kèm lý do `ADR-0037`.

#### 2.3.1. Phương án thay thế L3-A/L6-A: Cloudflare Access là lớp xác thực duy nhất (từ `v13.105.0`, phiếu `XD-0077`)

Chủ dự án duyệt 17/12/2026: đăng nhập riêng của sản phẩm (passkey/TOTP) sau Access làm quản trị chậm mà không đổi được nhiều. Sản phẩm theo
ADR này `MAY` thay L3 và L6 bằng L3-A và L6-A dưới đây. Đây là **hạ cấp có chủ đích**: mất yếu tố thứ hai do chính sản phẩm kiểm và mất ràng buộc
mật mã giữa một lần chạm passkey và một hành động. Repo chọn phương án này `MUST` có ADR riêng nêu rủi ro chấp nhận và cập nhật `THREAT_MODEL.md`
(chiếm phiên Access, chiếm hộp thư IdP, cấu hình Access sai) trước khi đổi mã.

| Lớp | Yêu cầu |
| --- | --- |
| L3-A | Danh tính = email trong JWT Access đã kiểm theo L2; không cookie phiên riêng của sản phẩm. Bảng tài khoản vẫn giữ (email, tên, vai trò, trạng thái) cho L4 và L7; email có trong Access mà chưa có tài khoản ⇒ `403`, không tự cấp vai trò; tài khoản bị khoá ⇒ `403` từ request kế. Policy Allow theo danh sách email cụ thể. **Cấm One-time PIN** cho ứng dụng này; chỉ IdP bật MFA bắt buộc (Google bật xác minh 2 bước, GitHub bật 2FA), chủ dự án kiểm khi thêm email và ghi vào runbook. **MFA độc lập của Cloudflare Access** (khoá bảo mật/TOTP do Access kiểm) `MUST` bật nếu tài khoản Cloudflare có tính năng này; IdP trả `amr` thì thêm luật `Require` MFA. Mặc định chủ dự án giữ ≥ 2 email quản trị độc lập (hai hộp thư, hai thiết bị); chỉ một email thì theo đoạn "Một quản trị viên duy nhất" dưới bảng |
| L6-A | Một ứng dụng Access **thứ hai** phủ mọi đường nhạy (phát hành, đổi vai trò, tài khoản, xoá, khôi phục, đóng băng, xoay khoá), phiên ≤ 15 phút, đòi đăng nhập lại IdP. Worker với đường nhạy đòi JWT có `aud` của ứng dụng thứ hai **và** `iat` trong 15 phút; thiếu hoặc sai ⇒ `403`. Mỗi thao tác nhạy vẫn có lý do bằng chữ ghi kiểm toán và băm hành động (loại + đối tượng + nội dung) đối chiếu lại ở bước thi hành. Luật hai người của L6 giữ nguyên |
| CSRF | Không còn mã CSRF suy từ phiên: mọi API ghi đòi header tuỳ chỉnh riêng của sản phẩm, kiểm `Origin`/`Sec-Fetch-Site` đúng tên miền, Worker không bật CORS; có test chéo origin, thiếu header, form POST |

**Một quản trị viên duy nhất** (từ `v13.106.0`): chỉ chủ dự án được chọn, agent không tự chọn. Rủi ro chấp nhận `MUST` ghi vào ADR của repo: không
có người thứ hai duyệt phát hành, và mất hộp thư hoặc bộ xác thực là mất lối vào thường. Khi đó:

- MFA độc lập của Access `MUST` đang bật; policy Allow của mọi ứng dụng (kể cả App Launcher) chỉ còn đúng email đó, vì email còn trong policy mà chưa
  đăng ký MFA thì ai chiếm hộp thư cũng tự đăng ký được.
- `SHOULD` đăng ký ≥ 2 bộ xác thực trên hai thiết bị. Cửa khẩn cấp `MUST` có trong runbook và không phụ thuộc hộp thư đó.
- Luật hai người để tắt, phát hành ghi kiểm toán là tự duyệt. `MUST NOT` dùng hai email của cùng một người để giả làm hai người. Thêm người quản trị
  thứ hai thì quay về mặc định.

L1, L2, L4, L5, L7, trần tần suất, đóng băng khẩn cấp, cửa khẩn cấp và mục 2.4 giữ nguyên. Nghiệm thu thêm: `curl` không JWT ⇒ chuyển hướng Access;
JWT của ứng dụng thường gọi đường nhạy ⇒ `403`; JWT ứng dụng nhạy có `iat` quá 15 phút ⇒ `403`; bộ kiểm cấu hình (hoặc runbook có ảnh chụp) xác nhận
One-time PIN tắt, danh sách email, hai ứng dụng, `aud` đúng. Đang dùng: `tsutmylink` (ADR-0020 của repo đó).

**Pháp lý**: tài khoản quản trị là dữ liệu cá nhân trên máy chủ ⇒ theo [`LEGAL_COMPLIANCE.md`](../LEGAL_COMPLIANCE.md); chỉ thu tên hiển thị
và email, có thời hạn giữ và cách xoá.

### 2.4. Trước khi bật

`THREAT_MODEL.md` cập nhật (chiếm tài khoản quản trị, lộ khoá ký, bản phát giả/cũ), rà độc lập opus ĐẠT, test các điều kiện trên có ca hỏng.

## 3. Thi hành

`network-egress.json` giữ `"kind": "app"`, thêm khối `"signed_feed"`:

```json
"signed_feed": {
  "adr": "docs/adr/<ADR của repo nhắc ADR-0037>.md",
  "hosts": ["<máy chủ phát ở mục 4>"],
  "purpose": "<mục đích>",
  "admin_egress": [{ "hosts": ["<nhóm>.cloudflareaccess.com"], "purpose": "khoá kiểm JWT của Access" }]
}
```

`admin_egress` (tuỳ chọn) là đích mà **máy chủ quản trị** gọi ra. Nó chỉ có hiệu lực với mã trong `admin/`, không bao giờ mở cho app hay website.
Chỉ khai đích phục vụ xác thực và bảo mật (khoá của Access, đối chiếu mật khẩu lộ); đích khác cần sửa ADR này.

Cổng `check-network-egress.sh` đọc bảng mục 4 từ bộ quy ước, không từ repo:

- **Thoát 2**: `product` không có ở mục 4; `hosts` có tên khác đúng máy chủ phát đã duyệt; thiếu mục đích; trường lạ; `admin_egress` có miền đơn vị hay hai máy chủ ở mục 4; `adr` không phải tài liệu
  riêng của repo có nhắc ADR-0037; `kind` khác `app`; máy chủ phát hay máy chủ quản trị khai ở danh sách khác (mọi sản phẩm).
- **Thoát 1**: mã, tệp cấu hình, tài nguyên, tệp chuyển hướng (trừ `.md`, test, `docs/`) nhắc máy chủ quản trị ngoài `admin/`; mã nhắc máy chủ phát mà chưa khai `signed_feed`; `http://`, `ws://` tới hai máy chủ
  này. Áp cả khi repo đã khai miền cha `tsumind.com`.

Cổng là kiểm tĩnh, không bắt được: tên máy chủ ghép chuỗi hay mã hoá `%`, app nhập hằng từ `admin/`, tệp trong `scan_exclude`, CSP khai
`*.tsumind.com`, phương thức khác `GET`, liên kết trong `.md` (kể cả nội dung website), `admin_egress` khai đích không phục vụ xác thực. Người rà PR `MUST` xem các điểm này. Cổng cũng không chứng minh được chữ ký, chống bản cũ, Access hay quyền ở máy chủ. Những điểm đó do test của repo và bản rà độc lập
(mục 2.4) bảo đảm.

## 4. Sản phẩm được duyệt

| Repo | `product` trong `network-egress.json` | Máy chủ phát | Máy chủ quản trị | Chủ dự án duyệt | Xét lại |
| --- | --- | --- | --- | --- | --- |
| `TsuTmyLINK/tsutmylink` | `tsutmylink` | `danhba-tmylink.tsumind.com` | `quantri-tmylink.tsumind.com` | 16/12/2026 | khi thêm đăng nhập cho người dùng app hoặc đưa dữ liệu khác lên máy chủ |

Mục này chỉ có đúng một bảng. Cổng không biết repo đang chạy là repo nào, nên người rà PR thêm `signed_feed` `MUST` đối chiếu cột 1. Đổi tên
hai máy chủ trước khi ra mắt, vẫn dưới `tsumind.com`, thì sửa bảng bằng bản PATCH, không cần duyệt lại.

## 5. Phương án đã loại

- **Quản lý danh bạ trong `console.tsumind.com`**: ít việc và ít bề mặt hơn, nhưng chủ dự án chọn website quản trị riêng, tách hẳn.
- **Trang quản trị không có Cloudflare Access**: bớt một bước đăng nhập, nhưng trang đăng nhập mở ra internet. Chủ dự án chọn có Access.
- **Giữ ADR-0035**: trái yêu cầu tách khỏi UBND.
- **Nới E2 hay E5**: làm yếu khuôn chung của mọi sản phẩm để phục vụ một sản phẩm.
- **Bản phát không ký, chỉ dựa HTTPS**: ai chiếm được nơi phát đổi được liên kết thành trang lừa đảo trên mọi máy.

## 6. Hệ quả

- (+) Phase QT0 của tsutmylink hết bị bộ quy ước chặn; app vẫn không gửi dữ liệu người dùng đi đâu.
- (-) Có thêm một máy chủ, một CSDL, một khoá trực tuyến phải vận hành. **Chiếm được quyền phát hành là đổi được liên kết trên mọi máy**:
  rủi ro này được giảm bằng L1-L7 và khôi phục phiên bản, không mất hẳn.
- Nhà cung cấp hạ tầng (Cloudflare) vẫn thấy địa chỉ IP của lượt tải, như với E1 và E2.
- Đây là ngoại lệ đích danh, không thêm đường vào danh sách đóng E1-E5, nên bộ quy ước tăng MINOR như ADR-0035.
- Sản phẩm khác vẫn bị ADR-0008 và `CONTROL_PLANE.md` cấm. Ngoại lệ này không tạo tiền lệ.
