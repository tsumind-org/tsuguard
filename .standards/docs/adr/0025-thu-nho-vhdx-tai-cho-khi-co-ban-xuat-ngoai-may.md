# ADR-0025: Thu nhỏ VHDX tại chỗ khi ổ chứa không đủ chỗ, nếu có bản xuất đầy đủ đã kiểm chứng ở máy khác

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án duyệt 06/12/2026 (câu hỏi trong phiên tsumind-standards, phương án "Duyệt"). Bộ quy ước `v13.51.0`.
  Đây là thay đổi NỚI một quy tắc an toàn (`SECURITY_BASELINE.md` 12.4) có chủ dự án duyệt rõ.
- **Ngày**: 06/12/2026
- **Thay**: `DISK_AND_WSL_SAFETY.md` D2.3 (bản 1.3.0): "không thu nhỏ khi ổ chứa còn trống dưới (VHDX + 10%)" trở thành quy tắc mặc định có
  một ngoại lệ (mục 2).
- **Giữ nguyên**: D1 (tiền kiểm; ổ dưới 15% ⇒ chặn trừ khi người dùng gõ lại tên ổ), D2.1-D2.2, D2.4-D2.5, D3, D4; mục 2 điểm 1-2 (agent
  không tắt WSL của chính mình, không tự thu nhỏ/gắn VHDX - thu nhỏ vẫn là việc 👤).
- **Liên quan**: phiếu `WR1` (sự cố 27-28/11/2026), tài liệu liên kết `LK-0001` (sao lưu sang laptop LM), `DISK_AND_WSL_SAFETY.md` mục 3.

## 1. Bối cảnh

Máy chính: ổ C 390 GB còn ~5 GB; `ext4.vhdx` của distro `Ubuntu` 313 GB nhưng trong WSL chỉ dùng ~107 GB (đã dọn ~170 GB bản build).
Dọn trong WSL không trả chỗ về ổ C; chỉ thu nhỏ VHDX mới trả. D2.3 đòi ổ C trống >= VHDX + 10% (~345 GB) - **không bao giờ đạt** trên
máy này, nên quy tắc vô tình cấm luôn cách duy nhất cứu ổ C, trong khi ổ C gần đầy lại chính là rủi ro lớn nhất (sự cố WR1 xảy ra lúc C
còn 7%).

D2.3 sinh ra để phòng trường hợp thu nhỏ hỏng giữa chừng mà không còn đường lui. Đường lui đó có thể là một bản xuất đầy đủ ở máy
khác, đã kiểm chứng đọc lại được, thay vì chỗ trống trên cùng ổ.

## 2. Quyết định

Thu nhỏ `ext4.vhdx` tại chỗ (`diskpart`: `attach vdisk readonly` ⇒ `compact vdisk` ⇒ `detach vdisk`) khi ổ chứa không đạt D2.3 **được
phép nếu đủ CẢ 5 điều kiện**:

1. **Bản xuất đầy đủ ở MÁY KHÁC, đã kiểm chứng**: `wsl --export <distro>` lúc distro ĐANG DỪNG, gửi thẳng tới máy khác (không ghi tạm ổ
   đang thiếu chỗ), có SHA-256 lúc gửi KHỚP với SHA-256 đọc lại từ kho (`restic dump` hoặc tương đương), và kiểm toàn vẹn đọc toàn bộ dữ
   liệu kho (`restic check --read-data`) ĐẠT, trong cùng khung bảo trì với bước thu nhỏ. SHA-256 đã đối chiếu thay cho tệp `.sha256` của
   mục 2 điểm 5. Kho ở máy khác mã hoá, khoá kho có bản giữ ngoài máy (chủ dự án xác nhận).
2. **Distro đã dừng** theo D2.1-D2.2: `wsl --shutdown`, chờ theo điều kiện `wsl -l --running` rỗng VÀ không còn `vmmem`/`vmmemWSL`, có hạn.
3. **Gắn chỉ đọc và luôn tháo**: `attach vdisk readonly`; lệnh `detach vdisk` chạy riêng, kể cả khi `compact` lỗi. Có `fstrim -av` trong
   distro (với `-u root`) trước khi dừng để `compact` thu hồi được khối đã xoá.
4. **Tiền kiểm D1 ĐẠT**: mọi ổ vật lý `HealthStatus = 0`; `fsutil dirty query` của ổ chứa không bật.
5. **Người dùng xác nhận rõ** sau khi thấy kết quả 1-4: gõ lại tên ổ (D1.1), không phải bấm "OK" mặc định. Nhật ký TRƯỚC/SAU theo D4.

Thiếu một điều kiện ⇒ không thu nhỏ; bản xuất vẫn giữ trong kho.

## 3. Bài học kèm theo (đã kiểm bằng thử nghiệm 06/12/2026)

- `wsl.exe --export <distro> -` **dừng (terminate) distro đang chạy** ngay khi bắt đầu (một phiên `wsl.exe` giữ gắn liên tục bị cắt sau
  3 giây). Hệ quả: KHÔNG BAO GIỜ xuất distro từ chính bên trong nó (tiến trình nhận dữ liệu chết giữa chừng, mọi phiên agent bị cắt). Xuất
  từ một distro PHỤ (vd. `Ubuntu-24.04`) hoặc từ Windows khi distro chính đã dừng.
- Khung bảo trì nên tính theo thông lượng đo được: Wi-Fi + ổ cơ 5400 rpm + nén restic ≈ 33 MB/s đầu-cuối ⇒ ~107 GB mất 2,5-3,5 giờ cho
  xuất + đọc lại đối chiếu + `check --read-data`.
- Bản xuất đứt giữa chừng để lại gói mồ côi trong kho chỉ-thêm: bình thường, không phải hỏng kho; xuất lại, không tự xoá (`prune` chỉ
  làm ở máy giữ kho, có duyệt).

## 4. Hệ quả

- `DISK_AND_WSL_SAFETY.md` v1.4.0: D2.3 dẫn tới ADR này; mục 3 thêm dòng bẫy `wsl --export`.
- Sản phẩm (tsudisk WR1-DISK) giữ D2.3 mặc định; ngoại lệ này chỉ dùng khi sản phẩm tự kiểm chứng được điều kiện 1 (chưa có) - nên với
  sản phẩm, D2.3 vẫn chặn.
- Vẫn là việc 👤: agent soạn script, chủ dự án chạy bằng Admin sau khi đóng mọi phiên.
