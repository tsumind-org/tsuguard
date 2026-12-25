# ADR-0044: Khuôn ngoại lệ "hệ thống làm việc nhóm của tổ chức" - TsuTmyLINK

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án duyệt hướng này ở phiên tsutmylink 21/12/2026 (theo phiếu `XD-0088`), ủy quyền bộ quy ước xử lý phiếu ngày 23/12/2026
- **Ngày**: 23/12/2026
- **Sửa**: [ADR-0008](0008-du-lieu-tuyet-doi-o-thiet-bi.md) mục 2.2 (thêm ngoại lệ đích danh), [ADR-0037](0037-danh-ba-ky-so-va-may-chu-quan-tri-rieng.md) mục 2 điểm 2
- **Liên quan**: tsutmylink `docs/adr/ADR-0022-*`, `docs/THREAT_MODEL.md` T52-T61 của repo đó, [`LEGAL_COMPLIANCE.md`](../LEGAL_COMPLIANCE.md)

## 1. Bối cảnh

Chủ dự án cần TsuTmyLINK cho cả một đơn vị dùng chung: lãnh đạo theo dõi tiến độ, trễ hạn và đôn đốc; công chức chỉ thấy văn bản của mình; dữ liệu cập nhật theo
thời gian thực. Việc này cần danh tính từng người và một nơi quyết định ai được thấy gì. Đồng bộ giữa thiết bị (TsuLink) không làm được, vì máy nhận dữ liệu không thể tự quyết
quyền của người khác. ADR-0008 cấm tài khoản và máy chủ giữ dữ liệu người dùng, nên cần một ngoại lệ có điều kiện chặt, dùng lại được cho sản phẩm cùng loại sau này.

## 2. Quyết định

1. **Loại ngoại lệ mới**: sản phẩm phục vụ một tổ chức có phân cấp, giao việc giữa nhiều người. Chỉ sản phẩm có dòng ở mục 4; mỗi dòng `MUST` do chủ dự án duyệt.
2. ADR-0008 vẫn áp nguyên cho phần còn lại. Mọi sản phẩm khác vẫn không có tài khoản hay máy chủ dữ liệu.

### 2.1. Điều kiện (`MUST`, đủ cả)

| # | Điều kiện |
| --- | --- |
| W1 | Tài khoản do tổ chức cấp, không tự đăng ký. Chỉ thu: họ tên, chức vụ, bộ phận, vai trò. Không số điện thoại, CCCD, vị trí, danh bạ, mã quảng cáo |
| W2 | Đăng nhập chống lừa đảo: khoá thiết bị không xuất được trong kho khoá phần cứng (Android Keystore, TPM trên Windows) + khoá app. Máy Windows không có TPM được dùng DPAPI: mức này YẾU hơn, mã độc chạy cùng tài khoản Windows đọc được khoá; máy chủ ghi mức bảo vệ của từng thiết bị để quản trị viên thấy. Không mật khẩu, không OTP. Phiên tối đa 10 phút, gắn với thiết bị; thu hồi có hiệu lực ngay |
| W3 | Quyền tính ở **máy chủ** cho từng bản ghi và từng trường, mặc định từ chối, lọc trước khi gửi. Test sinh cho mọi tổ hợp vai trò, hành động, phạm vi |
| W4 | Dữ liệu các tổ chức cách ly nhau ở tầng lưu trữ (mỗi tổ chức một Durable Object hoặc tương đương). Tệp mã hoá ở lớp ứng dụng, khoá riêng từng tổ chức |
| W5 | Nhật ký kiểm toán chỉ thêm. Sao lưu mã hoá bằng khoá công khai, khoá riêng không nằm trên máy chủ, đã diễn tập khôi phục |
| W6 | Không telemetry, Analytics, Crashlytics, cấu hình từ xa. Người ngoài tổ chức vẫn dùng đủ chức năng trên máy, không cần tài khoản |
| W7 | Không nhận văn bản mật, tối mật, tuyệt mật: chặn ở app **và** ở máy chủ (Luật Bảo vệ bí mật nhà nước). Không ai mở được bằng cấu hình |
| W8 | App ghi rõ đang ở chế độ nào; dữ liệu trên máy chỉ lên máy chủ khi người dùng chọn từng mục |

### 2.2. Đẩy đánh thức qua FCM

Chỉ sản phẩm có `fcm` ở cột "Đẩy" mục 4, chỉ trên Android, chỉ ở chế độ có tài khoản tổ chức:

- Tin nhắn chỉ mang **mã đánh thức**: `MUST NOT` có tiêu đề, trích yếu, số hiệu, tên người, tên đơn vị. App tự xác thực rồi kéo nội dung qua kênh của mình.
- Chỉ thư viện nhắn tin và phần lõi nó cần. Mọi gói Firebase khác vẫn cấm; tắt thu thập Analytics và tự khởi tạo FCM cho tới khi có tài khoản.
- Máy không có dịch vụ Google vẫn nhận được bằng kéo định kỳ. Xoá mã đẩy khi đăng xuất hoặc bị thu hồi.

### 2.3. Cổng trước dữ liệu thật và trước phát hành

Chấp nhận ADR này mở phần **mã và cấu hình**. Phát hành bản app có đăng nhập, hay đưa dữ liệu thật của đơn vị lên máy chủ, `MUST` chờ đủ:

1. 👤 Xác minh quy định về nơi lưu dữ liệu áp cho đơn vị sử dụng (dữ liệu nằm trên hạ tầng nước ngoài). Bắt buộc lưu trong nước ⇒ dời máy chủ trước.
2. 👤 Hợp đồng xử lý dữ liệu với đơn vị; hồ sơ đánh giá tác động và hồ sơ chuyển dữ liệu ra nước ngoài theo Luật 91/2025 và NĐ 356/2025
   (`LEGAL_COMPLIANCE.md`; NĐ 13/2023 nêu trong phiếu đã được thay).
3. `/privacy`, `PRIVACY.md`, khai An toàn dữ liệu trên cửa hàng đã cập nhật.
4. Rà độc lập W1-W8 theo mô hình đe doạ của repo, không còn phát hiện mức cao.

Trước đó chỉ dùng máy chủ thử với dữ liệu giả.

## 3. Thi hành

`network-egress.json` giữ `"kind": "app"`, thêm khối:

```json
"org_workspace": {
  "adr": "docs/adr/<ADR của repo nhắc ADR-0044>.md",
  "hosts": ["<máy chủ API ở mục 4>"],
  "purpose": "<mục đích>",
  "push_wake": { "provider": "fcm", "purpose": "<mục đích>" }
}
```

`push_wake` là tuỳ chọn. Cổng `check-network-egress.sh` đọc bảng mục 4 từ bộ quy ước, không từ repo:

- **Thoát 2**: `product` hay máy chủ không có ở mục 4; thiếu mục đích; trường lạ; `push_wake` khi cột "Đẩy" không cho; `adr` không phải tài liệu riêng của repo có nhắc ADR-0044;
  máy chủ API hay máy chủ FCM (kể cả miền cha `googleapis.com`) khai ở danh sách khác.
- **Thoát 1**: nhắc máy chủ API mà chưa khai `org_workspace`, kể cả khi đã khai miền cha `tsumind.com`; miền con của nó; `http://`, `ws://` hay `Uri.http` tới nó; CSP của website
  trỏ tới nó, kể cả `*.tsumind.com`; gói Firebase ngoài nhắn tin và lõi; nhắc `fcm.googleapis.com` ngoài `server/` của sản phẩm có `push_wake` (repo có
  khối này thì cả `oauth2.googleapis.com`).

Cổng là kiểm tĩnh: không chứng minh được W1-W8 hay nội dung tin đẩy. Cổng cũng không bắt website gọi API bằng mã, tên máy chủ ghép chuỗi, hay SDK lấy từ kho
git lạ. Những điểm đó do test của repo và bản rà độc lập bảo đảm. Bản dựng phát hành `MUST NOT` gọi máy chủ thử; repo `MUST` có test cho điều này.

## 4. Sản phẩm được duyệt

| Repo | `product` | Máy chủ API | Máy chủ thử | Đẩy | Chủ dự án duyệt |
| --- | --- | --- | --- | --- | --- |
| `TsuTmyLINK/tsutmylink` | `tsutmylink` | `api-tmylink.tsumind.com` | `api-thu-tmylink.tsumind.com` | `fcm` | 21/12/2026 (theo phiếu `XD-0088`); 23/12/2026 ủy quyền phiên bộ quy ước xử lý mọi phiếu đang chờ; 24/12/2026 ủy quyền phiên tự quyết, phiên chọn giữ |

Mục này chỉ có đúng một bảng. Cột "Đẩy" là `fcm` hoặc `khong`.

## 5. Phương án đã loại

- **Chỉ sửa riêng ADR-0037 cho tsutmylink**: ít chữ hơn nhưng không có khuôn điều kiện và cổng kiểm cho sản phẩm sau.
- **Giữ nguyên ADR-0008**: không đáp ứng yêu cầu phân quyền và theo dõi trễ hạn.
- **Dịch vụ dữ liệu bên thứ ba (Firestore, Supabase)**: thêm một bên giữ toàn bộ dữ liệu của đơn vị.
- **Đẩy kèm nội dung**: Google đọc được trích yếu văn bản.

## 6. Hệ quả

- (+) Phiếu XD-0088 hết chặn; ngoại lệ có điều kiện đo được. Cổng nay bắt được app gọi máy chủ API ẩn dưới miền cha.
- (-) TsuMIND vận hành một máy chủ giữ dữ liệu công việc của người khác: phải giám sát, sao lưu, ứng phó sự cố, và chịu trách nhiệm pháp lý của bên xử lý dữ liệu.
- (-) Google thấy thời điểm một máy được đánh thức.
- Phát hành dạng MINOR: ngoại lệ đích danh, không đổi E1-E5 cho repo nào khác (cùng cách với ADR-0035, ADR-0037).
- Không tạo tiền lệ cho sản phẩm khác.
