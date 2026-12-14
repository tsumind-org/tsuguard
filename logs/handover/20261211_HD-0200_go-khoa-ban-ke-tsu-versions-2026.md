# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - Gỡ khoá bản kê `tsu-versions-2026` khỏi mã ghim (HD-0200)

- **Mã phiếu**: HD-0200 (HD, tiếp HD-0029 và HD-0197)
- **Từ**: tsumind (website chính) - **Đến**: tsuguard
- **Thời điểm**: 11/12/2026
- **Trạng thái**: ĐÃ XONG
- **Ưu tiên / hạn**: vừa - làm ở bản phát hành kế

## 1. Bối cảnh

Ngày 11/12/2026 máy chủ tsumind.com ĐÃ chuyển ký bản kê phiên bản sang `tsu-versions-2026b` và GỠ `tsu-versions-2026` khỏi JWKS `/.well-known/tsudev/versions-jwks.json` (khoá cũ nghi lộ, XK-0001; chủ dự án xác nhận chưa có người dùng thật). Bản kê nay chỉ ký bằng khoá mới. App ghim cả hai khoá vẫn chạy, nhưng khoá cũ không còn tác dụng hợp lệ và phải bị gỡ khỏi mã.

## 2. Việc / đề xuất cụ thể

- [ ] Gỡ `tsu-versions-2026` khỏi mã ghim (bảng khoá + `data/versions/jwks.json` hoặc fixture), chỉ giữ `tsu-versions-2026b`
- [ ] Test: bản kê ký bằng kid cũ bị TỪ CHỐI, kid mới được nhận; kid lạ bị từ chối
- [ ] Đưa vào bản phát hành kế (không cần phát hành riêng); đo JWKS production tải về khớp `x` đã ghim: `6WL-wocmhJK_ULIwy9UUcedAKT5jJZ3tEIliytVk4q0`

## 3. Bằng chứng

- `curl -s https://tsumind.com/.well-known/tsudev/versions-jwks.json | jq -r '.keys[].kid'` ra đúng `tsu-versions-2026b`; `versions.json.sig` mang kid mới. Deploy Render `dep-dce12qafngtc73bb3lp0`, tuyên bố liên tục khoá ký lại (run 48812646281), PR #592, #593 ở tsumind-org/tsumind.

## 4. Bài học rút ra

- Gỡ khoá nghi lộ khỏi mã ghim ngay sau khi máy chủ chuyển ký; để lại là để lại đường giả mạo bản kê nếu kẻ giữ khoá cũ chen được vào đường mạng.

## 5. Phương án và lý do

Không áp dụng (không xung đột).

## 6. Tiêu chí xong

- Mã ghim chỉ còn `tsu-versions-2026b`, test kid cũ bị từ chối đạt, ghi vào mục 7.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**: gỡ `tsu-versions-2026` khỏi `keys::VERSIONS` + `data/versions/jwks.json`; test mới: kid cũ và kid lạ bị `UnknownKey`, kid mới chỉ nhận chữ ký đúng; JWKS production đo 11/12/2026 chỉ còn `2026b`, `x` khớp ghim; `cargo test --workspace` + clippy xanh. Đi cùng bản phát hành kế (PR nhánh `feat/pb1-dong-bo-chuan`).
- **Ngày**: 11/12/2026
