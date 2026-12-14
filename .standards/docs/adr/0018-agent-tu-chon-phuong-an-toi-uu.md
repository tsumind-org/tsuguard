# ADR-0018: Agent tự chọn phương án tối ưu, chỉ hỏi chủ dự án về giao diện/bố cục và lựa chọn quan trọng

- **Trạng thái**: Chấp nhận (03/12/2026)
- **Người quyết định**: chủ dự án (ủy quyền trực tiếp 03/12/2026); phiên điều phối soạn
- **Bổ sung**: `AGENT_PROTOCOL.md` mục 6.5 (mới), 7.1 điểm 2/4; UQ-1 (`docs/PLAN.md`, ủy quyền toàn phần cho phiên điều phối)
- **Không thay**: giới hạn cứng ở mục 3 bên dưới (Zero Secret Exposure, khoá ký, hook/quyền máy, nhóm DỪNG của `duyet-pr.py`, tên cũ bất khả xâm phạm)

## 1. Bối cảnh

Chủ dự án (03/12/2026, nguyên văn): "Tôi uỷ quyền cho phép bạn tự chọn các phương án/giải pháp chuyên nghiệp/hiện đại/mạnh mẽ/tối ưu và
hiệu quả nhất (bao gồm quyết 8 dòng tsudev trong 4 tệp nhạy cảm), đồng thời bổ sung vào bộ quy ước/nguyên tắc của hệ sinh thái TsuMIND
để cho phép mọi agent tự chọn các phương án/giải pháp chuyên nghiệp/hiện đại/mạnh mẽ/tối ưu và hiệu quả nhất mà không cần hỏi lại tôi
nhằm tiết kiệm thời gian xây dựng/phát triển sản phẩm/dự án/project (chỉ riêng các lựa chọn về giao diện/bố cục website/phần mềm/tool/app
hoặc các lựa chọn quan trọng thì agent mới xin ý kiến của tôi)."

Trước ADR này, quyền tự quyết nằm rải rác (UQ-1 chỉ cho phiên điều phối; `AGENT_PROTOCOL` 7.1 chỉ cho việc phối hợp giữa phiên) và
agent nhiều lần dừng hỏi những lựa chọn kỹ thuật có đáp án rõ, làm chậm cả Phase.

## 2. Quyết định

### 2.1. Mặc định: agent tự chọn, không hỏi

Mọi agent ở mọi repo của hệ sinh thái **tự chọn và thực hiện** phương án chuyên nghiệp, hiện đại, mạnh mẽ, tối ưu nhất cho việc đang làm,
không hỏi lại chủ dự án, khi lựa chọn KHÔNG thuộc mục 2.2. Ví dụ: kiến trúc và cấu trúc mã, thư viện/công cụ (trong khuôn
`LANGUAGE_SELECTION.md`, chi phí 0), cách sửa lỗi, thiết kế API/định dạng nội bộ, cấu hình CI, đặt tên kỹ thuật, thứ tự Phase/task,
cách viết tài liệu, chọn giữa các phương án kỹ thuật tương đương, nội dung chữ không mang tính pháp lý.

Thứ tự tiêu chí khi cân nhắc: **bảo mật > đúng đắn > bền vững/dễ bảo trì > hiệu năng > chi phí 0 > đơn giản**; ưu tiên chuẩn hiện đại
đã ổn định (không bản beta/thử nghiệm cho đường chính), bám bộ quy ước hiện hành, giữ được đường lùi.

### 2.2. Chỉ hỏi chủ dự án khi

- **G - Giao diện/bố cục** người dùng nhìn thấy: bố cục trang chủ/màn hình chính/điều hướng của website, phần mềm, tool, app; bản sắc thị
  giác mới (màu nhấn, logo, phông của sản phẩm mới hoặc đổi bản sắc); thay đổi lớn luồng trải nghiệm chính.
  Không cần hỏi: sửa lỗi hiển thị, áp token/`DESIGN_SYSTEM`/khả năng tiếp cận, làm theo bố cục đã duyệt, chi tiết nhỏ trong khuôn đã có.
- **Q - Lựa chọn quan trọng**:
  1. Tốn tiền: gói trả phí, thanh toán, mua tên miền/chứng chỉ.
  2. Pháp lý: chủ thể bản quyền mới, đổi giấy phép mã nguồn, điều khoản/chính sách gửi người dùng, khai báo cơ quan nhà nước.
  3. Hạ tư thế bảo mật/quyền riêng tư (`SECURITY_BASELINE` 12.4), ngoại lệ mạng E5 (ADR-0008).
  4. Không đảo ngược được hoặc chạm người dùng thật: xoá/di trú phá huỷ dữ liệu production, đổi định danh đã công bố, đổi tên
     repo/org/tên miền ngoài kế hoạch đã duyệt.
  5. Phạm vi sản phẩm: thêm/bỏ sản phẩm hay tính năng chính, mô hình Pro/giá, ngày mở nền tảng (ADR-0009 mục 4).
  6. Công khai lần đầu: chuyển repo sang public, phát hành lên cửa hàng lần đầu, thông báo công khai.
  7. Đảo ngược quyết định chủ dự án đã chốt (ADR, `D-xx`, ghi trong PLAN/STATE).

Không chắc một lựa chọn có thuộc G/Q không: thuộc nếu người dùng cuối nhìn thấy khác đi hoặc không đảo ngược được; còn lại tự quyết.

### 2.3. Cách tự quyết và cách hỏi

- Tự quyết: ghi **một dòng** quyết định + lý do vào nơi phù hợp (STATE, mô tả PR, ADR nếu là quy ước, AKB `decision` nếu dùng lại được);
  không liệt kê dài các phương án bị loại. Báo kết quả ở cuối Phase, không xin xác nhận giữa chừng.
- Phải hỏi (G/Q): một câu hỏi gọn (`AskUserQuestion` khi có), phương án đề xuất đứng đầu kèm "(Đề xuất)", mockup/xem trước với lựa chọn
  giao diện; trong lúc chờ ghi `[OWNER]` vào STATE và **làm tiếp việc khác không phụ thuộc** (`AGENT_PROTOCOL` 7.1 điểm 4).
- Chủ dự án đã ủy quyền rõ cho một lựa chọn G/Q cụ thể (như 8 dòng `tsudev` ở mục 4) ⇒ agent tự quyết lựa chọn đó.

## 3. Giới hạn không đổi

Ủy quyền này là quyền **quyết định**, không phải quyền vượt rào chắn máy:

1. Zero Secret Exposure; agent không tạo/xoay token nền tảng (ADR-0003); KHÔNG BAO GIỜ xoay khoá ký phát hành (D-06).
2. Không tự sửa cấu hình quyền/hook/`CLAUDE.md` máy (`SECURITY_BASELINE` 12.9); hook hay bộ phân loại chặn ⇒ không lách.
3. (Đã thay bởi ADR-0020, 04/12/2026: làn C tự gộp sau rà độc lập.) PR rơi nhóm DỪNG của `duyet-pr.py` (ADR-0014 2.3, ADR-0015) vẫn cần dòng `!` Approve của chủ dự án - đó là chữ ký kỹ thuật, không
   phải xin ý kiến: agent đã quyết xong nội dung, chỉ đưa dòng lệnh.
4. Tên repo/org cũ bất khả xâm phạm; thao tác cần người (đăng nhập trình duyệt, 2FA, thanh toán).

## 4. Áp dụng ngay: 8 dòng `tsudev` trong 4 tệp nhạy cảm (nhóm `cho-chu` của TM12)

Phiên điều phối quyết theo ủy quyền: `LICENSE` ghi `Copyright (c) 2026 TsuMIND` (khớp `ECOSYSTEM_IDENTITY.md` mục 2, liên kết vẫn
`tsudev.com` tới TM10); chú thích `scorecard.yml` trỏ repo `tsumind`; script/mẫu ký Apple đổi tên hiển thị chứng chỉ/khoá tạm sang
`TsuMIND` (chỉ ảnh hưởng khoá tạo MỚI, Apple đang dừng theo ADR-0009) và giữ nguyên biến môi trường `TSUDEV_APPLE_*`, biểu thức kiểm
bundle id cũ, tên tệp sao lưu khoá đã có.

## 5. Hệ quả

- Ít lượt dừng chờ; chủ dự án chỉ nhận câu hỏi G/Q và dòng `!` của nhóm DỪNG.
- Rủi ro agent chọn sai được giảm bằng: tiêu chí mục 2.1, ghi quyết định một dòng (dễ rà), PR + CI + `duyet-pr.py`, đường lùi.
- Repo con nhận quy tắc qua đồng bộ bộ quy ước (`AGENT_PROTOCOL.md` 6.5).
