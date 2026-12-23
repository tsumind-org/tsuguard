# ADR-0012: Chương trình huy hiệu/chứng nhận bắt buộc cho mọi sản phẩm; agent điền hồ sơ trên trình duyệt

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án yêu cầu 03/12/2026 (Phase HH1): mọi lập trình viên/agent khi xây dựng dự án/sản phẩm phải có KẾ
  HOẠCH và QUY TRÌNH đăng ký huy hiệu/nhãn/thương hiệu/bản quyền (OpenSSF Best Practices, Microsoft, Google và nền tảng khác); agent được
  tự mở trình duyệt điền đầy đủ, chính xác để hồ sơ được chấp nhận; ủy quyền agent đăng ký OpenSSF Best Practices cho `tsumind-standards`
- **Ngày**: 03/12/2026; sửa mục 2.5 ngày 23/12/2026 (HD-0014, `v13.124.0`)
- **Người quyết định**: chủ dự án; phiên `tsudev-standards` soạn
- **Liên quan**: `CERTIFICATION.md` (quy trình chi tiết), `STORE_SUBMISSION.md` (phiên trình duyệt), `DISTRIBUTION_TRUST.md` mục 5-6 (kênh
  tin cậy), `BRAND_GUIDELINES.md` mục 9 (nhãn hiệu), `LEGAL_COMPLIANCE.md`, ADR-0005 (tài khoản), ADR-0009 (thứ tự nền tảng)

## 1. Bối cảnh

- Hồ sơ huy hiệu/chứng nhận đang làm rời rạc: 11 repo có hồ sơ OpenSSF Best Practices (bestpractices.dev) passing nhưng repo bộ quy ước
  chưa có (Scorecard `CII-Best-Practices` mở); bảng kênh ở `DISTRIBUTION_TRUST.md` mục 5 không nói repo nào phải lập kế hoạch, lưu câu trả
  lời ở đâu, ai bấm nộp.
- Hồ sơ tự chứng nhận (OpenSSF) khai sai ⇒ mất uy tín vĩnh viễn và bị thu hồi; hồ sơ cửa hàng khai sai ⇒ gỡ app. Câu trả lời phải có bằng
  chứng kiểm được và nằm trong repo để lần sau tái dùng, đối chiếu.
- Đổi tên org/repo làm hồ sơ cũ trỏ URL sai (AKB `tsudev-ui-flutter#LES-20261201-0818-c974`) ⇒ cần sổ hồ sơ để rà lại khi đổi tên.

## 2. Quyết định

1. **Kế hoạch huy hiệu (MUST, mọi repo)**: `docs/PLAN.md` có mục `## Kế hoạch huy hiệu` liệt kê từng huy hiệu/chứng nhận áp dụng cho
   loại sản phẩm (`CERTIFICATION.md` mục 2), trạng thái, hạn, người làm (agent/👤). Repo mới lập ngay khi dựng; repo đang chạy lập trong
   phiếu con `HH1`.
2. **Hồ sơ nằm trong repo (MUST)**: mỗi hồ sơ một tệp `docs/certification/<kenh>.md` (người đọc) + `<kenh>.json` khi có công cụ điền tự
   động; mỗi câu trả lời kèm bằng chứng (URL tệp/commit/workflow). Repo đã có `docs/best-practices.{json,md}` giữ nguyên đường dẫn.
3. **Trung thực (MUST)**: không khai `Met`/"có" cho tiêu chí chưa đạt; thiếu ⇒ làm cho đạt trước (sửa mã, thêm tài liệu, bật công cụ) rồi
   mới khai; không làm được ⇒ khai `Unmet`/`N/A` kèm lý do thật. Điền với tư cách chủ dự án, không câu chữ "do AI thực hiện"; câu hỏi về tính
   năng AI thật của app trả lời đúng mã (`STORE_SUBMISSION.md` mục 0.1).
4. **Rào chắn trình duyệt (MUST)**: theo `STORE_SUBMISSION.md` mục 2 + 5 và `CERTIFICATION.md` mục 4: 👤 tự đăng nhập + 2FA; agent KHÔNG
   nhập mật khẩu, mã 2FA, khoá khôi phục, thông tin thanh toán, giấy tờ tuỳ thân; không dùng tài khoản vai trò `nguoi-duyet`/`cam` trong trình
   duyệt; chỉ dùng tài khoản đang sở hữu hồ sơ (`CERTIFICATION.md` mục 6), do 👤 đăng nhập.
5. **Ai bấm nộp**: agent được bấm nộp khi (a) hồ sơ tự chứng nhận miễn phí, sửa lại được (OpenSSF Best Practices): **ủy quyền chung cho mọi repo Public** của hệ
   TsuMIND từ `v13.124.0` (chủ dự án yêu cầu 04/12/2026, phiếu `HD-0014`; ủy quyền xử lý 23/12/2026), không gồm repo của UBND; kênh khác vẫn cần ủy quyền cho đúng repo/kênh; hoặc (b) chủ dự án đã xem bản nháp trong phiên. Mọi tuyên bố pháp lý, nộp có phí, xác minh danh tính, nộp đơn nhãn
   hiệu/bản quyền ⇒ 👤 bấm. **Chi phí 0 tuyệt đối** (chủ dự án 03/12/2026): chỉ hồ sơ đăng ký/duyệt hoàn toàn miễn phí; mục có phí
   mặc định `không áp dụng: có phí` (`CERTIFICATION.md` mục 1 điểm 5).
6. **Sổ hồ sơ toàn hệ**: bảng ID hồ sơ ↔ repo ở `CERTIFICATION.md` mục 6; đổi tên org/repo/tên miền ⇒ sửa `repo_url`/`homepage_url` các
   hồ sơ trong cùng đợt đổi tên.
7. **Phạm vi nền tảng**: chỉ hồ sơ của nền tảng đang làm theo ADR-0009 (website, Windows, Android); Apple/Linux đã DỪNG ⇒ không lập hồ sơ mới.
8. **Bổ sung 03/12/2026 - chi phí 0 là mục tiêu tuyệt đối** (chủ dự án trả lời phiên `tsufiles` khi làm HH1, phiếu `20261203-HD4`): "Mục tiêu
   của mọi dự án là xây dựng và phát triển với chi phí 0 đồng."
   - Chương trình có phí ⇒ `không áp dụng: có phí (nguyên tắc chi phí 0)`; agent không đề xuất/hỏi lại ở từng repo, chỉ mở lại khi chủ dự án
     tự nêu (`CERTIFICATION.md` mục 1 điểm 5).
   - **C4 Microsoft Store**: đưa lên Store chỉ khi không tốn phí - một tài khoản Partner Center cho cả hệ, đối chiếu chính sách phí lúc đăng ký
     và ghi ngày vào hồ sơ; phải trả ⇒ `không áp dụng` (`CERTIFICATION.md` mục 2.1).
   - **C9 Search Console + Bing**: xác minh một lần thuộc tính Domain `tsumind.com` (phiên điều phối/website chính), ưu tiên sản phẩm hiện ra khi
     tìm kiếm; website sản phẩm MUST có sitemap, `robots.txt`, thẻ meta/OG, JSON-LD `SoftwareApplication` (`CERTIFICATION.md` mục 2.2).
   - **C10 nhãn hiệu, C11 quyền tác giả**: không áp dụng (có phí). Vẫn dùng ™ (`BRAND_GUIDELINES.md` mục 9); bảo vệ bằng giấy phép + thông
     báo bản quyền + lịch sử git. **C6**: chỉ SignPath Foundation, bỏ nhánh chứng thư có phí.

## 3. Hệ quả

- Tốt: hồ sơ đồng bộ, tái dùng được giữa các repo; Scorecard `CII-Best-Practices` đóng; câu trả lời đối chiếu được khi đổi tên.
- Chi phí: mỗi repo một lần lập kế hoạch + hồ sơ passing (~1 phiên); đổi tên phải rà sổ hồ sơ.
- Rủi ro: tự chứng nhận lỗi thời khi repo đổi (bỏ CI, bỏ test) ⇒ rà lại hồ sơ mỗi lần phát hành MAJOR (`CERTIFICATION.md` mục 5).

## 4. Phương án đã loại

- Chỉ ghi kênh ở `DISTRIBUTION_TRUST.md` (hiện trạng): không có kế hoạch theo repo, không có hồ sơ lưu ⇒ lặp việc, khai lệch.
- Agent tự đăng nhập bằng mật khẩu lưu sẵn: vi phạm Zero Secret Exposure + ADR-0005; bỏ.
- Để 👤 tự điền toàn bộ: chậm, dễ khai thiếu bằng chứng; agent soạn + điền, 👤 chỉ đăng nhập/duyệt là cân bằng tốt nhất.
- (mục 2.8) Giữ "có phí ⇒ chủ dự án duyệt từng lần": agent hỏi lại cùng một câu ở mỗi repo, trái mục tiêu 0 đồng; bỏ.
- (mục 2.8) Mỗi repo tự xác minh tên miền con trên Search Console: nhiều bản ghi DNS, mỗi repo cần token DNS; thuộc tính Domain gốc phủ hết.
