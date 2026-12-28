# Hồ sơ báo nhầm antivirus - Tsu Guard

Theo `.standards/docs/DISTRIBUTION_TRUST.md` mục 3. Nhật ký nộp: `logs/store/antivirus.md`.

## 1. Bản 26.12.2401 (Release nháp)

- Bộ cài: `tsuguard_26.12.2401_windows-x64-setup.exe` (NSIS, 9.687.899 byte), commit `857f47b`, dựng bằng GitHub Actions.
- SHA-256: `30fe82bb0fa209aef5e6487e9561980892af1145a175c4dccd5c60b38f05f860`
- VirusTotal 24/12/2026: đúng một engine gắn cờ, Trapmine `Suspicious.low.ml.score`:
  <https://www.virustotal.com/gui/file/30fe82bb0fa209aef5e6487e9561980892af1145a175c4dccd5c60b38f05f860>
- Đã kiểm: `sha256sum -c` khớp, `gh attestation verify` đạt, chữ ký mô tả gói đúng khoá `tsuguard-updater-2026`; Microsoft Defender (dữ liệu
  1.467.144.0) không phát hiện mối đe doạ.
- Nhận định: nhiều khả năng báo nhầm. Nhãn là điểm học máy mức thấp, không nêu họ mã độc; bộ cài mới và chưa ký Authenticode. Trapmine từng
  gắn cùng nhãn cho bộ cài NSIS của một sản phẩm khác trong hệ sinh thái (bản 26.11.1002, repo `tsucwico`).

## 2. Thư gửi Trapmine

Nơi nhận: `fp@trapmine.com` (danh bạ báo nhầm của VirusTotal, tra 24/12/2026). Chủ dự án gửi. Thư viết tiếng Anh vì hãng ở nước ngoài.

Tiêu đề: `False positive report: Tsu Guard 26.12.2401 installer (Suspicious.low.ml.score)`

```text
Hello Trapmine team,

I am the developer of Tsu Guard. Your engine on VirusTotal flags our installer, and we believe this is a false positive. Could you please review it?

File: tsuguard_26.12.2401_windows-x64-setup.exe (NSIS installer, 9,687,899 bytes)
SHA-256: 30fe82bb0fa209aef5e6487e9561980892af1145a175c4dccd5c60b38f05f860
Detection: Suspicious.low.ml.score
Report: https://www.virustotal.com/gui/file/30fe82bb0fa209aef5e6487e9561980892af1145a175c4dccd5c60b38f05f860

Tsu Guard is an open-source (AGPL-3.0) desktop tool that helps developers avoid leaking secrets such as API keys. It scans local files and Git changes on the user's own computer. Its only network client is the updater, which checks for and downloads new versions. The installer is not Authenticode-signed.

Source code: https://github.com/tsumind-org/tsuguard
Website: https://guard.tsumind.com
Security contact: security@tsumind.com

The release is still a draft, so the installer is not publicly downloadable yet. I can send you the file if you need it.

Thank you,
TsuMIND
```

## 3. Bản 26.12.2701 (công bố 29/12/2026)

- Bộ cài: `tsuguard_26.12.2701_windows-x64-setup.exe` (NSIS, 9.784.060 byte), commit `e966287`, dựng bằng GitHub Actions (lượt 52009100100).
- SHA-256: `e5acdcac05ad642551725841bd83da54c0acd4064da20f835c81a04542b4969e`
- VirusTotal 27/12/2026: 1/74 engine gắn cờ độc hại, 0 nghi ngờ:
  <https://www.virustotal.com/gui/file/e5acdcac05ad642551725841bd83da54c0acd4064da20f835c81a04542b4969e>. Job chỉ in số đếm nên **chưa xác nhận tên hãng và nhãn**; không suy ra là Trapmine.
- Đã kiểm: `sha256sum -c` khớp, `gh attestation verify` đạt cả 4 tệp, chữ ký mô tả gói đúng khoá `tsuguard-updater-2026`; Microsoft Defender
  (dữ liệu 1.467.184.0) không phát hiện mối đe doạ. Tệp tải công khai sau khi công bố trùng SHA-256.
- Chủ dự án chấp nhận cờ và cho công bố 29/12/2026.
- Còn lại: mở đường dẫn trên lấy tên hãng và nhãn, rồi gửi thư theo mẫu mục 2 (đổi phiên bản, kích thước, SHA-256, nhãn; bỏ đoạn "The
  release is still a draft", thay bằng đường dẫn tải công khai). Đã quá hạn nội bộ 48 giờ của `DISTRIBUTION_TRUST.md`.
