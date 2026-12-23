# ADR-0039: Sparse VHD cho WSL - vẫn cấm, chỉ xét lại khi có bản sao đầy đủ đã kiểm chứng

- **Trạng thái**: ĐỀ XUẤT (chờ chủ dự án duyệt) - 18/12/2026
- **Nguồn**: phiếu HD-0237 mục 2 (tsudisk), XD-0080
- **Liên quan**: `docs/DISK_AND_WSL_SAFETY.md` mục 2, 6.6; ADR-0025 (thu nhỏ VHDX tại chỗ)

## 1. Bối cảnh

`ext4.vhdx` của WSL2 chỉ phình, không tự co khi xoá tệp bên trong. Ngày 18/12/2026 VHDX chiếm 260,8 GB trong khi Linux chỉ dùng khoảng 118 GB, ổ C trống 20 GB
trên 389 GB. Sparse VHD (`wsl --manage <distro> --set-sparse true`) tự trả khối trống về ổ C nhưng đang bị cấm từ sự cố 27-28/11/2026 (VHDX hỏng sau script thu
nhỏ chạy dở trên ổ C còn 7% trống).

## 2. Phương án

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| A. Giữ cấm; nén định kỳ bằng khung bảo trì (ADR-0025) | An toàn đã kiểm chứng (07/12: 291,7 ⇒ 120,1 GB) | Phải đóng mọi phiên, mất 2,5-3,5 giờ mỗi lần, cần laptop LM |
| B. Bật sparse | Tự trả dung lượng, không cần khung | Tiền sử hỏng dữ liệu; chưa kiểm chứng trên máy này; khó hoàn tác |
| C. Chuyển VHDX sang ổ rộng hơn | Giải quyết lâu dài | Chưa có ổ phù hợp (E: trống 9,4 GB, G: trống 27 GB) |

## 3. Quyết định đề xuất

1. Giữ A. Sparse VHD `MUST NOT` bật cho tới khi đủ MỌI điều kiện: (a) có bản `wsl --export` đầy đủ đã kiểm chứng trong 24 giờ và `.sha256` khớp, (b) ổ
   chứa VHDX còn trống tối thiểu bằng kích thước VHDX cộng 10%, (c) đã thử trên một distro thử nhỏ nhân bản và `fsck` sạch, (d) chủ dự án duyệt bằng văn bản cho lần đó.
2. Tăng tần suất nén thay vì bật sparse: chu kỳ ở `DISK_AND_WSL_SAFETY.md` mục 6.6 (ổ C trống dưới 15% hoặc mỗi quý).
3. Xét C (ổ rộng hơn) khi chủ dự án có ổ phù hợp; khi đó ghi lại ở sổ `logs/SO_NEN_VHDX.md`.

## 4. Hệ quả

- Không đổi hành vi hiện tại; tránh tái diễn sự cố 27-28/11.
- Chi phí: mỗi lần nén cần chủ dự án chủ động.
