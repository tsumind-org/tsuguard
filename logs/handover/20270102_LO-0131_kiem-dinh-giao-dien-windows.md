# PHIẾU LỖI KIỂM ĐỊNH - tsuguard 26.12.2701: bộ cài 5 màn, bấm "Chạy Tsu Guard" xong không thấy gì hiện ra

- **Mã phiếu**: LO-0131
- **Từ**: tsumind-org/tsumind-kiem-dinh - **Đến**: tsumind-org/tsuguard
- **Thời điểm**: 13:11 02/01/2027
- **Trạng thái**: MỞ
- **Mức**: vừa
- **Tiêu chí**: I1, I5, I9, U1
- **AKB**: không

## 1. Người dùng gặp gì

1. Màn cuối có ô "Chạy Tsu Guard" đánh dấu sẵn. Bấm "Hoàn thành" xong, không cửa sổ nào hiện ra; 20 giây sau vẫn chỉ có 2 tiến trình
   `tsuguard-tray` ở khay. Chạy ngầm là đúng ADR-0014, nhưng người vừa cài dễ tưởng phần mềm hỏng.
2. Phải bấm 5-6 lần: chào, chọn thư mục, chọn nhóm Start, màn "Cài đặt hoàn tất", màn cuối. Màn chọn nhóm Start liệt kê nhóm của phần mềm
   khác trên máy và không cần cho người dùng, vì nhóm `TsuMIND` đã cố định.
3. Chữ tiếng Việt trong bộ cài vẽ bằng phông cũ của NSIS: chữ đậm dính nhau ("Chọn thư mục Trình đơn Start"), dấu lệch.

Lỗi tên nút của bản này đã được sửa ở PR #137, phiếu này không báo lại.

## 2. Tái hiện

- Tệp thử: `tsuguard_26.12.2701_windows-x64-setup.exe` - SHA-256 `E5ACDCAC05AD642551725841BD83DA54C0ACD4064DA20F835C81A04542B4969E` (khớp `SHA256SUMS.txt`)
- Máy: Windows Server 2025 sạch trên GitHub Actions, 1920x1080, tỉ lệ 100%, tiếng Anh
- Các bước: mở tệp, bấm nút mặc định ở từng màn, chụp màn đầu sau khi phần mềm mở 20 giây

## 3. Bằng chứng

- Ảnh từng bước và `bao-cao.json`: repo `tsumind-org/tsumind-kiem-dinh`, workflow "Giao diện Windows", lượt 53257983746 và 53257980007, artifact `giao-dien-tsuguard`.

## 4. Gợi ý hướng sửa

Chủ dự án yêu cầu ngày 02/01/2027: bộ cài và phần mềm sau khi cài phải gọn, sạch, tối giản, ưu tiên bố cục kiểu phần mềm diệt virus
Kaspersky, không mang dáng mẫu do AI sinh. Chỉ học nguyên tắc bố cục, không chép logo, màu nhận diện, hình hay câu chữ của hãng khác.

- Màn cuối mở phần mềm bằng `--open` để cửa sổ chính hiện ngay lần đầu; các lần khởi động cùng Windows vẫn chạy ngầm.
- Dùng mẫu NSIS riêng (`bundle.windows.nsis.template`): bỏ màn chọn nhóm Start và màn "Cài đặt hoàn tất" (`AutoCloseWindow`), đưa chọn
  thư mục vào "Tuỳ chọn". Đặt phông `Segoe UI` 9 cho bộ cài.
- Cửa sổ chính: cột trái 4-6 mục; màn đầu là một câu trạng thái lớn ("Máy đang được bảo vệ" hoặc "Cần xử lý 2 việc") và một nút "Quét ngay".

Gợi ý, không bắt buộc. Chuẩn nút và nền hiện hành (`DESIGN_SYSTEM.md` 5.1) chưa đổi; kiểm định đã gửi đề xuất cho `tsumind-standards`,
nên phần đổi kiểu dáng chờ chuẩn mới, phần lỗi chức năng và câu chữ làm được ngay.

## 5. Tiêu chí xong

- [ ] Từ mở tệp tới khi thấy cửa sổ phần mềm: tối đa 3 lần bấm.
- [ ] Sau "Chạy Tsu Guard", cửa sổ chính hiện trong 2 giây.
- [ ] Chữ tiếng Việt đủ dấu, nét, không dính ở tỉ lệ 100% và 150%.
- [ ] Kiểm định chụp lại trên bản đã phát hành và xác nhận.

## 6. Bài học rút ra

- Thử bộ cài từ tệp người dùng tải về, tới khi thấy cửa sổ phần mềm, không dừng ở "cài xong".

## 7. Kết quả (phiên nhận điền)

- **Đã làm**: #139 ô cuối mở cửa sổ chính, phông Segoe UI, tự sang màn cuối; #140 bỏ màn thư mục, còn 3 lần bấm.
- **Còn lại**: chưa nhìn trên Windows thật; khi khay đang chạy, `--open` mở thêm bản thứ hai; màn chính chưa theo kiểu phẳng.
- **Ngày**: 02/01/2027
- **Kiểm định đo lại**: chờ bản phát hành kế.
