# PHIẾU YÊU CẦU AV1 - Antivirus / báo nhầm (tsuguard)

- **Mã phiếu**: 20261122-AV1
- **Thời điểm**: 22/11/2026
- **Người gửi**: agent-tsuswico (phiên tsuswico-6e) theo uỷ quyền của chủ dự án
- **Phiếu điều phối**: `~/projects/logs/handover/20261122-AV1_bao-nham-antivirus-toan-he.md` (bảng kết quả cả hệ + thư soạn sẵn từng hãng)
- **Chuẩn**: `.standards/docs/DISTRIBUTION_TRUST.md` mục 3, 3.1
- **Trạng thái**: HOÀN THÀNH (14/12/2026 - phần còn lại chuyển vào checklist P7)

## 1. Hiện trạng 22/11/2026

Repo chưa phát hành tệp nhị phân trên GitHub Release (không có tệp để quét). Tên miền chung tsudev.com + swico./files./sound. sạch trên VirusTotal.

## 2. Việc cần làm (phòng ngừa)

1. Khi bắt đầu phát hành tệp chạy được (exe/msi/apk/dmg/AppImage/zip): Release NHÁP + job VirusTotal dùng chung (`tsudev-org/.github/.github/workflows/virustotal.yml`); sạch mới công bố; cờ ⇒ ghi `docs/store/antivirus.md` + nộp ≤ 48 giờ theo phiếu điều phối.
2. Repo có website riêng: kiểm tên miền trên VirusTotal (`/api/v3/domains/<tên miền>`) và Google Safe Browsing; bị gắn cờ ⇒ báo theo `DISTRIBUTION_TRUST.md` mục 3.
3. Không có việc khác ⇒ ghi kết quả kiểm vào phiếu rồi ĐÓNG.

## Kết quả xử lý

- 26/11/2026 - tsuguard-a6: vẫn chưa có tệp nhị phân/website. Mục 2.1 đưa vào checklist P7 (phát hành nháp + job
  VirusTotal chung). Giữ MỞ đến bản phát hành đầu. Lưu ý riêng: Tsu Guard móc vào git/shell/agent nên dễ bị heuristic
  gắn cờ ⇒ ký SignPath ngay bản đầu, không tự ẩn, gỡ cài đặt sạch (PLAN mục 5).
- 14/12/2026 - tsuguard (rà phiếu cũ): Chưa có tệp phát hành ⇒ phần còn lại (Release nháp + VirusTotal dùng chung, kiểm tên miền website khi lên mạng) đã thành mục trong checklist Phase P7 `docs/PLAN.md` - theo dõi ở đó. ĐÓNG.
