# ADR-0047: Không nhận tiền ủng hộ, gỡ mọi hình thức donate khỏi sản phẩm

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án yêu cầu trực tiếp 23/12/2026 ở phiên tsumind (phiếu `HD-0251`). Bộ quy ước `v13.128.0`
- **Ngày**: 23/12/2026
- **Bãi bỏ**: [ADR-0038](0038-dong-hanh-thay-ung-ho-va-trang-moi-ca-phe.md) toàn bộ; [ADR-0030](0030-go-pro-chi-ung-ho-mo-ngoai-app-qua-modal.md) phần "Ủng hộ"
  (giữ phần gỡ Pro, không bán gì, modal xác nhận trước khi ra ngoài app)
- **Bổ sung**: [ADR-0046](0046-han-che-tiep-can-ma-nguon-va-giay-phep-agpl.md) mục 2.1 (thêm chữ giới thiệu, mô tả về GitHub)

## 1. Bối cảnh

Chủ dự án yêu cầu gỡ tất cả cấu hình, liên kết, mô tả, nội dung, giới thiệu về donate, ủng hộ, đồng hành khỏi website, phần mềm, tool, app.
Trước đó mỗi app có nút "Đồng hành" dẫn tới `tsumind.com/ung-ho`.

## 2. Quyết định

1. Hệ TsuMIND không bán gì và **không nhận tiền ủng hộ dưới bất kỳ hình thức nào**. Website, app, cửa hàng, README, ghi chú phát hành, `FUNDING.yml` `MUST NOT` có nút,
   liên kết, mã QR, số tài khoản, lời mời hay lời cảm ơn về donate, ủng hộ, đồng hành, tài trợ.
2. Repo còn các phần đó `MUST` gỡ ở bản phát hành kế: nút, modal, chuỗi, hằng URL, component, ca test, ảnh chụp, tệp `FUNDING.yml`.
3. `https://tsumind.com/ung-ho` chuyển về trang chủ, **giữ vô thời hạn** vì app đã cài còn mở địa chỉ này. Trang `/ung-ho/` của website sản phẩm cũng chuyển về trang chủ của chính nó.
4. Cần lối liên hệ thì dẫn `https://tsumind.com/hop-tac/<id>`, `<id>` như ở `/apps/<id>`.
5. Modal xác nhận mở ra ngoài app vẫn bắt buộc cho mọi lối ra khác. Mẫu đổi tên thành [`templates/MO_NGOAI_APP.md`](../templates/MO_NGOAI_APP.md), số mục giữ nguyên.
6. Bề mặt người dùng thấy cũng `MUST NOT` có **chữ** giới thiệu GitHub: "mã nguồn trên GitHub", tên hay biểu tượng GitHub trong danh sách công nghệ (`PRODUCT_POLICY.md` mục 3.10).

## 3. Ngoại lệ - giữ nguyên

| Chỗ | Vì sao |
| --- | --- |
| Lịch sử: `logs/`, phiếu đã đóng, ADR cũ, migration, tuyên bố khoá đã ký | Bất biến |
| Chuyển hướng `/ung-ho` và ca test của nó | App đã cài còn gọi |
| Lớp máy: updater, `/git/<kho>`, URL tệp trong manifest winget/Scoop, `.github/workflows` | Gỡ là app đã cài ngừng cập nhật (ADR-0036) |
| Thông báo bản quyền, giấy phép, chỉ nguồn của dự án gốc | Giấy phép bắt buộc. Repo fork chỉ gỡ lời kêu gọi ủng hộ ở giao diện |
| Mô tả ở trang quyền riêng tư về kết nối đang có thật | Phải khai đúng chừng nào kết nối còn |
| Nội dung không phải lời kêu gọi: danh mục chi tiêu "ủng hộ, từ thiện", "ứng dụng đồng hành" (companion app), quét mã VietQR của người nhận | Là chức năng hay thuật ngữ. Cổng vẫn bắt chữ "ủng hộ", "tài trợ" nên phải khai miễn trừ theo tệp |
| Danh sách tài khoản của hệ (`ECO_GITHUB_OWNERS`, `DS_CHU`) | Giữ cả `tsumind-tsudev` lẫn `tsumind-dev` để nhận ra liên kết cũ |

Tổ chức giữ chỗ `tsumind-tsudev`, `tsudev-org`: `MUST NOT` xoá, `MUST NOT` tạo repo trong đó.

## 4. Kiểm

1. Cổng 5s trong `check-standards.sh` (`check-ung-ho.py`): LƯU Ý tới hết 31/01/2027, TRƯỢT từ **01/02/2027**, cùng hạn với cổng liên kết GitHub để repo con sửa một lượt.
2. Miễn theo dòng bằng `UNGHO-MAY: <lý do>`; miễn theo tệp bằng `.standards-ung-ho-bo-qua` ở gốc repo. Cả hai bắt buộc có lý do.
3. Công cụ duyệt vẫn xếp thay đổi ở `FUNDING.yml` và tệp mang tên ủng hộ vào làn C, và cổng bản quyền vẫn bảo vệ đường dẫn đó: chặn người khác gắn kênh nhận tiền vào sản phẩm.

## 5. Hệ quả

- Người muốn góp tiền không còn kênh nào. Chủ dự án chọn như vậy.
- Bản app đã phát hành còn nút cũ cho tới khi cập nhật; nút dẫn về trang chủ.
- `[OWNER]` Nếu đã từng nhận khoản nào trước 23/12/2026: chính sách quyền riêng tư và hồ sơ DPIA `MUST` giữ dòng khai dữ liệu chuyển khoản đó tới hết hạn lưu, và nghĩa vụ kê khai thuế
  của khoản đã nhận không đổi. Agent không tự kết luận.
- Hồ sơ thông báo website với Bộ Công Thương: giữ, sửa hay thôi vẫn do `[OWNER]` quyết (`LEGAL_COMPLIANCE.md`).
