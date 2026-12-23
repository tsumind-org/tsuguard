# ADR-0035: Ngoại lệ "app công vụ dùng định danh của đơn vị chủ quản" - TsuTmyLINK liên kết hệ thống UBND

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án xác nhận trực tiếp 15/12/2026 ở phiên điều phối (trước đó chốt ở phiên tsutmylink), phiếu
  `XD-0068`, bộ quy ước `v13.96.0`
- **Cập nhật 16/12/2026** (phiếu `XD-0075`): khuôn ngoại lệ còn giữ, nhưng KHÔNG còn sản phẩm nào dùng - `tsutmylink` tách khỏi UBND, theo
  [ADR-0037](0037-danh-ba-ky-so-va-may-chu-quan-tri-rieng.md). Các câu về TsuTmyLINK bên dưới là lịch sử
- **Ngày**: 15/12/2026
- **Liên quan**: ADR-0008 (dữ liệu ở thiết bị), ADR-0028 (tiền lệ ngoại lệ có bảng duyệt), `SECURITY_BASELINE.md`, `LEGAL_COMPLIANCE.md`;
  repo `tsutmylink` ADR-0015 của repo đó; repo `ubnd` ADR 009 (OIDC + PKCE cho app native), phiếu `HD-0216`

## 1. Bối cảnh

Chủ dự án 15/12/2026 (nguyên ý): TsuTmyLINK là ngoại lệ để liên kết chặt chẽ với hệ thống UBND - đăng nhập qua máy chủ `id.xanuicam.vn`;
cán bộ/người được giao dễ cập nhật, sửa, xoá thông tin; lãnh đạo dễ kiểm soát, theo dõi, đôn đốc tiến độ; phần mềm **tự nhắc hạn trước khi
hết hạn** để kịp can thiệp việc tồn đọng; tài khoản có thẩm quyền kiểm soát, điều phối, can thiệp trực tiếp trên hệ thống UBND tại
`quantri.xanuicam.vn` hoặc `dieuhanh.xanuicam.vn`.

ADR-0008 cấm tài khoản và máy chủ dữ liệu trong sản phẩm. Khuôn E5 (ADR-0008 mục 2.3) không vừa: E5 đòi tắt mặc định, đích do người dùng
nhập, chỉ `HEAD`/`GET`. Đơn vị đã có hệ thống định danh, phân quyền, kiểm toán, nên dùng lại, không dựng máy chủ TsuMIND.

## 2. Quyết định

1. **Loại ngoại lệ mới "app công vụ dùng định danh đơn vị"**: app phục vụ công việc của MỘT đơn vị đã có máy chủ định danh và dữ liệu riêng.
   Chỉ sản phẩm có dòng ở mục 4. Agent không tự thêm dòng; mỗi dòng `MUST` có chủ dự án duyệt.
2. ADR-0008 vẫn áp nguyên cho mọi phần khác của app. Phần liên kết đơn vị `MUST` đủ các điều kiện:
   - **Đăng nhập**: chỉ OIDC Authorization Code + PKCE `S256` qua máy chủ định danh của đơn vị, mở bằng trình duyệt hệ thống (RFC 8252).
     App không có ô nhập mật khẩu, không WebView nhúng trang đăng nhập. Kiểm `state`, `nonce` và `id_token` (chữ ký, `iss`, `aud`, `exp`).
     Đường về: máy tính dùng loopback chỉ `127.0.0.1`, cổng ngẫu nhiên; Android dùng App Link đã xác minh, scheme riêng chỉ là dự phòng.
   - **Token**: refresh token chỉ ở kho bí mật hệ điều hành, access token chỉ ở bộ nhớ, không ghi nhật ký. Refresh token xoay
     vòng, máy chủ phát hiện dùng lại thì huỷ cả họ phiên. Client công khai, không nhúng bí mật.
   - **Quyền**: máy chủ đơn vị là nơi DUY NHẤT quyết định (RBAC/ABAC) cho mọi thao tác xem, tạo, sửa, xoá, giao, gia hạn, đôn đốc. Vai trò
     trong token chỉ dùng để ẩn nút. Bị `403` ⇒ app hoàn tác hiển thị.
   - **Dữ liệu**: máy chủ đơn vị là nguồn sự thật. App chỉ giữ bộ đệm đã mã hoá (khoá nằm trong kho bí mật hệ điều hành), tách khỏi sổ
     cá nhân, không đi qua TsuLink hay `.tsubak`. Đăng xuất, bị khoá tài khoản hoặc mất quyền ⇒ thu hồi token và xoá bộ đệm. Máy mất mạng
     không biết tài khoản đã bị khoá, nên quá **7 ngày** không xác nhận được với máy chủ ⇒ khoá phần dữ liệu đơn vị tới khi kết nối lại.
   - **Sửa/xoá có dấu vết**: mọi thay đổi ghi nhật ký kiểm toán ở máy chủ; xoá là xoá mềm có khôi phục; ghi có kiểm phiên bản
     (`If-Match`), lệch thì máy chủ thắng và báo người dùng. Xoá vĩnh viễn chỉ làm trên hệ thống đơn vị, có xác thực lại.
   - **Mạng**: chỉ tên miền con cụ thể của miền ở mục 4, HTTPS, không tắt kiểm chứng thư. Vẫn cấm telemetry, SDK bên thứ ba có mạng, và
     gửi dữ liệu đơn vị tới máy chủ TsuMIND hay bất kỳ bên nào khác.
   - **Không đăng nhập vẫn dùng được** sổ cá nhân trên máy. Đưa dòng của sổ cá nhân lên hệ thống đơn vị chỉ khi người dùng chọn.
3. **Nhắc hạn hai lớp** (`MUST`): máy chủ đơn vị nhắc (đúng cả khi máy tắt) và app lập thông báo cục bộ từ bộ đệm. Mốc mặc định: trước 3
   ngày, trước 1 ngày, đúng ngày hết hạn, quá hạn nhắc mỗi ngày; chỉnh được, tắt được. Theo `PRODUCT_POLICY.md` mục 3.8 điểm 3: app KHÔNG xin
   quyền thông báo ở lần mở đầu; sau khi đăng nhập, app giới thiệu nhắc hạn và chỉ xin quyền khi người dùng bật. Chưa bật thì việc quá hạn/sắp
   hạn vẫn hiện trong app, và máy chủ vẫn nhắc qua kênh của đơn vị. Thông báo hệ điều hành (kể cả trên màn hình khoá) chỉ chứa số đếm, không
   nội dung văn bản hay họ tên. Việc chưa có hạn hiện thành nhóm riêng để lãnh đạo ấn định.
4. **Can thiệp từ hệ thống đơn vị** (`MUST`): mọi việc app làm được thì tài khoản có thẩm quyền cũng làm được trên trang quản trị/điều hành
   của đơn vị, cùng một dữ liệu. Thay đổi ở đó tới app ở lần đồng bộ kế. App không giữ đường quản trị riêng và không vượt quyền máy chủ.
5. **Bật tính năng**: mã nằm sau hằng dựng TẮT mặc định. Chỉ bật khi đủ: client OIDC và API của đơn vị chạy thật, test quyền (`403` đúng vai
   trò), `THREAT_MODEL.md` cập nhật, rà độc lập opus ĐẠT. Kênh cửa hàng khai lại An toàn dữ liệu trước khi bật.
6. **Pháp lý**: đơn vị chủ quản là bên kiểm soát dữ liệu cá nhân (họ tên cán bộ, việc được giao). Theo `LEGAL_COMPLIANCE.md` (Luật 91/2025,
   NĐ 356/2025); chính sách quyền riêng tư của app nêu rõ phần dữ liệu này do đơn vị giữ.

## 3. Thi hành

`network-egress.json` giữ `"kind": "app"`, thêm khối `"org_identity"`:

```json
"org_identity": {
  "adr": "docs/adr/<ADR của repo nhắc ADR-0035>.md",
  "issuer": "id.<miền đơn vị>",
  "egress": [{ "hosts": ["id.<miền đơn vị>", "<API>.<miền đơn vị>"], "purpose": "<mục đích>" }]
}
```

Cổng `check-network-egress.sh` thoát 2 khi: `product` không có ở mục 4; `issuer` hay `hosts` không phải tên miền con của miền đã duyệt (khai
trần cả miền cũng bị từ chối); `issuer` không nằm trong `egress`; thiếu mục đích; `adr` không phải tài liệu riêng của repo có nhắc ADR-0035;
khối này ở `kind` khác `app`. Miền đơn vị khai ở `update_hosts`, `exceptions`, `server_egress`, `neutral_hosts` (mọi sản phẩm), hay ở
`allow_open_in_browser` của sản phẩm chưa duyệt hoặc khai trần cả miền ⇒ cũng thoát 2. `http://`, `ws://` tới máy chủ đơn vị ⇒ thoát 1. Cổng đọc
bảng từ bộ quy ước, không từ repo. Các kiểm khác của ADR-0008 vẫn áp.

Cổng là kiểm tĩnh: không chứng minh được PKCE, nơi cất token hay quyền ở máy chủ. Những điểm đó do test của repo và bản rà độc lập (mục 2
điểm 5) bảo đảm.

## 4. Sản phẩm được duyệt

| Repo | `product` trong `network-egress.json` | Miền đơn vị | Chủ dự án duyệt | Xét lại |
| --- | --- | --- | --- | --- |

Hiện không có sản phẩm nào. Dòng của `tsutmylink` (duyệt 15/12/2026) đã gỡ ngày 16/12/2026 theo
[ADR-0037](0037-danh-ba-ky-so-va-may-chu-quan-tri-rieng.md): chủ dự án tách app khỏi UBND trước khi có dòng mã nào nối với đơn vị.
Miền đã gỡ (`xanuicam.vn`) nằm trong hằng `MIEN_DV_DA_GO` của cổng: vẫn cấm khai ở mọi danh sách, mọi sản phẩm.

Mục này chỉ có đúng một bảng. Cổng không biết repo đang chạy là repo nào, nên người rà PR thêm `org_identity` `MUST` đối chiếu cột 1.

## 5. Phương án đã loại

- **Ép vào E5**: phải nới khuôn E5 (tắt mặc định, đích người dùng nhập, chỉ đọc), làm yếu khuôn chung.
- **Máy chủ TsuMIND riêng cho việc giao**: trùng tài khoản, phân quyền, kiểm toán của đơn vị; dữ liệu công vụ thêm một nơi lưu.
- **Ngang hàng trong mạng nội bộ, không tài khoản**: không dùng được tài khoản đơn vị, quyền thi hành ở máy khách, không thu hồi được.

## 6. Hệ quả

- Phase GV3-GV6 của tsutmylink hết bị bộ quy ước chặn; còn phụ thuộc `HD-0216` ở `ubnd`.
- Sản phẩm khác muốn đăng nhập vẫn bị ADR-0008 cấm. Ngoại lệ này không tạo tiền lệ cho tài khoản TsuMIND.
