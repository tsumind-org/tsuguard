# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - HH1: lập "Kế hoạch huy hiệu" cho repo `tsumind-org/tsuguard`

- **Mã phiếu**: 20261203-HH1-tsuguard (`HD` + yêu cầu chủ dự án; Phase HH1 ở bộ quy ước)
- **Từ**: `tsumind-org/tsumind-standards` (phiên `tsudev-standards`) - **Đến**: `tsumind-org/tsuguard` (`~/projects/tsuguard`)
- **Thời điểm**: 03/12/2026
- **Trạng thái**: XONG (03/12/2026; mục 4 chờ bộ quy ước 13.2.0 phát hành)
- **Ưu tiên / hạn**: trung bình - lập kế hoạch trong 7 ngày (10/12/2026); hồ sơ theo hạn trong kế hoạch
- **Chuẩn**: bộ quy ước `13.2.0` - ADR-0012, `docs/CERTIFICATION.md` (PR tsumind-standards #204; trước khi gộp đọc trên nhánh `hh1-chuong-trinh-huy-hieu`)

## 1. Bối cảnh

Chủ dự án (03/12/2026): mọi lập trình viên/agent khi xây dựng dự án/sản phẩm phải có KẾ HOẠCH và QUY TRÌNH đăng ký huy hiệu/nhãn/thương
hiệu/bản quyền (OpenSSF Best Practices, Microsoft, Google, nền tảng khác); agent được tự mở trình duyệt điền đầy đủ, chính xác để hồ sơ được chấp nhận.

## 2. Việc cần làm (chỉ repo này)

- [ ] 1. Thêm `## Kế hoạch huy hiệu` vào `docs/PLAN.md` theo `CERTIFICATION.md` mục 3: chọn các mã C1-C11 áp cho loại sản phẩm (mục 2),
      mỗi dòng có trạng thái, đường dẫn hồ sơ, hạn, người làm. Nền tảng đang DỪNG (Linux/macOS/iOS, ADR-0009) ⇒ không lập hồ sơ mới.
- [ ] 2. Repo chưa có hồ sơ OpenSSF Best Practices: nếu repo **Public** ⇒ soạn `docs/certification/openssf-best-practices.{json,md}` (mẫu: bộ quy ước `docs/certification/`), làm cho đạt mọi tiêu chí MUST trước, chạy thử `bp-wsl.cjs new` + `fill` (chưa `--submit`), ghi id vào kế hoạch; NỘP chỉ khi chủ dự án ủy quyền cho đúng repo này (ADR-0012 mục 2.5). Repo **Private** ⇒ C1 `không áp dụng: Private`.
- [ ] 3. Hồ sơ cửa hàng/nền tảng đang có (Microsoft Store, Google Play, winget...): chuyển câu trả lời vào `docs/certification/<kenh>.md`
      (hoặc trỏ tới `docs/store/<kenh>.md` đang có) để lần sau tái dùng.
- [ ] 4. Sync bộ quy ước `13.2.0` khi đã phát hành.


## 3. Rào chắn (ADR-0012 mục 2.3-2.5, `CERTIFICATION.md` mục 4)

- Trả lời ĐÚNG SỰ THẬT kèm bằng chứng trên nhánh mặc định; chưa đạt ⇒ làm cho đạt trước rồi mới khai; không câu chữ "do AI thực hiện".
- 👤 tự đăng nhập/2FA; agent KHÔNG nhập mật khẩu, mã 2FA, thanh toán, giấy tờ tuỳ thân; không dùng tài khoản `nguoi-duyet`/`cam` trong trình duyệt.
- Công cụ OpenSSF: `~/projects/logs/tools/bestpractices/bp-wsl.cjs` (hồ sơ trình duyệt `~/.config/tsumind/bp-profile`, một tiến trình một
  lúc - lỗi profile bận ⇒ chờ). Chủ mọi hồ sơ BP: bestpractices.dev user 61041 = GitHub `tsumind-tsudev`.

## 4. Bài học rút ra

- Hồ sơ BP tra theo `repo_url`, không theo chuyển hướng GitHub (AKB `tsudev-ui-flutter#LES-20261201-0818-c974`).
- Repo bộ quy ước phải làm cho đạt 4 tiêu chí trước khi khai: phần English README/CONTRIBUTING/SECURITY, mẫu Issue báo lỗi, chính sách test
  viết ra, 0 cảnh báo phân tích tĩnh (shellcheck) - repo khác nhiều khả năng thiếu cùng các mục này.

## 6. Tiêu chí xong

`docs/PLAN.md` có mục Kế hoạch huy hiệu; hồ sơ đã có được rà lại; mục 7 điền; nhắn phiên `tsudev-standards`.

## 7. Kết quả (phiên nhận điền)

- 1 ✅ `docs/PLAN.md` mục "Kế hoạch huy hiệu": C1-C7, C9 áp dụng; C1/C2 `không áp dụng: Private` (ADR-0010 cấm Public tới khi XK3
  đóng) kèm việc làm ngay khi chuyển Public; C8 không áp dụng (không Android); C10/C11 chờ chủ dự án quyết sản phẩm chủ lực.
- 2 ✅ Repo Private ⇒ không soạn hồ sơ BP lúc này.
- 3 ✅ Không có hồ sơ cửa hàng/nền tảng nào (chưa phát hành).
- 4 ⏳ Sync `13.2.0` khi bộ quy ước phát hành (PR tsumind-standards #204 chưa gộp).
- Bài học: repo Private + chặn đầu bảo mật (ADR-0010) làm C1/C2/C6 phụ thuộc cùng một mốc (chuyển Public / XK3) - nên gom thành một
  bước "ngày chuyển Public" trong kế hoạch để không quên Scorecard. 
