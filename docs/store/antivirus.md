# Hồ sơ báo nhầm antivirus - Tsu Guard

Theo `.standards/docs/DISTRIBUTION_TRUST.md` mục 3. Đây là sổ duy nhất (phiếu HD-0322).

## Sổ theo dõi

| Tệp | SHA-256 | Engine và nhãn | Ngày phát hiện | Ngày nộp | Mã hồ sơ | Ngày gỡ |
| --- | --- | --- | --- | --- | --- | --- |
| `tsuguard_26.12.2401_windows-x64-setup.exe` | `30fe82bb…38f05f860` | Trapmine `Suspicious.low.ml.score` | 24/12/2026 | 24/12/2026 (chủ dự án gửi thư) | chưa có | |
| `tsuguard_26.12.2701_windows-x64-setup.exe` | `e5acdcac…42b4969e` | Trapmine `Suspicious.low.ml.score` (chủ dự án chấp nhận, công bố 29/12/2026) | 27/12/2026 | 30/12/2026 (chung thư với 26.12.2901) | chưa có (thư) | |
| `tsuguard_26.12.2701_windows-x64-setup.exe` | `e5acdcac…42b4969e` | Rising `Trojan.Agent/Linux!8.13268 (CLOUD)` | 30/12/2026 (phiếu HD-0322) | gửi 30/12/2026, **bị từ chối** (`550 5.7.1 User in black list`), hãng chưa nhận | | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | BitDefender `Gen:Variant.Fugrafa.378594` | 29/12/2026 | 30/12/2026 | chưa có (thư) | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | ALYac `Gen:Variant.Fugrafa.378594` | 29/12/2026 | 30/12/2026 | chưa có (thư) | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | Arcabit `Trojan.Fugrafa.D5C6E2` | 29/12/2026 | 30/12/2026 | chưa có (thư) | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | Emsisoft `Gen:Variant.Fugrafa.378594 (B)` | 29/12/2026 | 30/12/2026 | chưa có (thư) | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | eScan `Gen:Variant.Fugrafa.378594` | 29/12/2026 | 30/12/2026 | `LKU-612-85537` (mới tự động xác nhận) | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | CTX `Exe.unknown.fugrafa` | 29/12/2026 | 30/12/2026 | chưa có (thư) | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | Trapmine `Suspicious.low.ml.score` | 29/12/2026 | 30/12/2026 | chưa có (thư) | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | AliCloud `Trojan:Win/Wacatac.B9nj` | 30/12/2026 | 30/12/2026 | chưa có (thư) | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | DeepInstinct `MALICIOUS` | 30/12/2026 | 30/12/2026 | chưa có (thư) | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | Palo Alto Networks `Generic.ml` | 30/12/2026 | 30/12/2026 | chưa có (thư) | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | VIPRE `Gen:Variant.Fugrafa.378594` | 29/12/2026 | đã gửi 30/12/2026, trang xác minh báo `Email confirmed. Your request was sent`, chờ trả lời | | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | GData `Gen:Variant.Fugrafa.378594` | 29/12/2026 | đã gửi 30/12/2026, trang báo `Thank you for your submission`, chờ trả lời | | |
| `tsuguard_26.12.2901_windows-x64-setup.exe` | `12712690…722f6990` | Microsoft `Trojan:Win32/Wacatac.B!ml` | 29/12/2026 | đã gửi 30/12/2026, mã `1c38b21c-46f9-436b-a440-73a81ac90caf`, trạng thái Submitted, chờ trả lời | | |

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
  <https://www.virustotal.com/gui/file/e5acdcac05ad642551725841bd83da54c0acd4064da20f835c81a04542b4969e>. Hãng đó là Trapmine, nhãn `Suspicious.low.ml.score` (đọc trên trang báo cáo 30/12/2026).
- Đã kiểm: `sha256sum -c` khớp, `gh attestation verify` đạt cả 4 tệp, chữ ký mô tả gói đúng khoá `tsuguard-updater-2026`; Microsoft Defender
  (dữ liệu 1.467.184.0) không phát hiện mối đe doạ. Tệp tải công khai sau khi công bố trùng SHA-256.
- Chủ dự án chấp nhận cờ và cho công bố 29/12/2026.
- Thư gửi Trapmine 30/12/2026 nêu cả bản này. Rising (đo lại 30/12/2026): phiên điều phối đã gửi thư tới `fp@rising.com.cn` cùng ngày (HD-0318) nhưng máy chủ của hãng từ chối vì địa chỉ gửi nằm trong danh sách chặn. Không gửi lại từ hộp đó; phiên điều phối hỏi chủ dự án về kênh khác.

## 4. Bản 26.12.2901 (Release nháp, CHƯA công bố)

- Bộ cài: `tsuguard_26.12.2901_windows-x64-setup.exe` (NSIS, 9.806.399 byte), commit `9dac65d`, dựng bằng GitHub Actions (lượt 52549511115).
- SHA-256: `127126900284a74644b873ae26a90f2b7e9f96002e8d8ed23b5fb662722f6990`
- VirusTotal: 10 engine gắn cờ lúc phát hành 29/12/2026, 13/70 sau khi phân tích lại sáng 30/12/2026: <https://www.virustotal.com/gui/file/127126900284a74644b873ae26a90f2b7e9f96002e8d8ed23b5fb662722f6990>

| Engine | Nhãn | Nơi nộp (danh bạ VirusTotal, đối chiếu 30/12/2026) |
| --- | --- | --- |
| BitDefender | `Gen:Variant.Fugrafa.378594` | `virus_submission@bitdefender.com` |
| ALYac | `Gen:Variant.Fugrafa.378594` | `esrc@estsecurity.com` |
| Arcabit | `Trojan.Fugrafa.D5C6E2` | `vt.fp@arcabit.pl` |
| Emsisoft | `Gen:Variant.Fugrafa.378594 (B)` | `fp@emsisoft.com` |
| eScan (MicroWorld) | `Gen:Variant.Fugrafa.378594` | `samples@escanav.com` |
| GData | `Gen:Variant.Fugrafa.378594` | biểu mẫu <https://www.gdata.de/help/en/general/GeneralInformation/submitFileAppURL/> |
| VIPRE | `Gen:Variant.Fugrafa.378594` | biểu mẫu <https://helpdesk.vipre.com/hc/en-us/requests/new> |
| CTX | `Exe.unknown.fugrafa` | `root@malwares.com` |
| Microsoft | `Trojan:Win32/Wacatac.B!ml` | biểu mẫu <https://www.microsoft.com/en-us/wdsi/filesubmission> (Software developer) |
| AliCloud | `Trojan:Win/Wacatac.B9nj` | `antivirus@alibabacloud.com` |
| DeepInstinct | `MALICIOUS` | `vt-fps-requests@deepinstinct.com` |
| Palo Alto Networks | `Generic.ml` | `vt-pan-false-positive@paloaltonetworks.com` |
| Trapmine | `Suspicious.low.ml.score` | `fp@trapmine.com` |

Đã kiểm:

- `sha256sum -c` khớp; `gh attestation verify` đạt (thẻ `v26.12.2901`, commit `9dac65d`, `release.yml`).
- Microsoft Defender trên máy (dữ liệu 1.469.17.0) không phát hiện, dù engine Microsoft trên VirusTotal có gắn cờ.
- Nội dung bộ cài cùng danh sách tệp với 26.12.2701, plugin NSIS trùng hash, hai tệp `.exe` nhập đúng các hàm Windows như bản trước. Mã đổi giữa
  hai bản chỉ ở hook Claude, cách tìm gốc repo và phiên bản; không thêm đường mạng, tiến trình con hay khởi động cùng Windows.
- Sandbox của VirusTotal: không phát hiện, không có liên lạc mạng.
- Plugin `nsis_tauri_utils.dll` (của Tauri, trùng hash bản trước) bị 2/65: Gridinsoft `Trojan.Win32.Agent.cl`, SecureAge `Malicious`.
- Tệp `.exe` bên trong bản 26.12.2701: `tsuguard.exe` 1/70 (SecureAge), `tsuguard-tray.exe` 2/70 (Skyhigh, Trapmine). Hai tệp của 26.12.2901 đã gửi
  nhưng VirusTotal báo phân tích hỏng, **chưa có kết quả**, nên chưa biết thành phần nào làm phát sinh nhãn.

Nhận định: nhiều khả năng báo nhầm. `Gen:Variant` là nhãn phỏng đoán chung của Bitdefender; 7 dòng `Fugrafa` khác nhiều khả năng dùng lại dữ liệu của hãng
này nên Bitdefender gỡ thì phần lớn cũng hết. `!ml`, `Generic.ml`, `ml.score` là điểm học máy. Đây là suy luận, chưa hãng nào xác nhận.
Số cờ TĂNG sau khi phân tích lại, nên giữ Release ở nháp tới khi Bitdefender và Microsoft trả lời.

Khi đo lại và công bố:

- Bấm "Reanalyze" trên VirusTotal trước: `virustotal.yml` dùng lại kết quả cũ khi tệp đang có cờ, nên có thể vẫn hiện cờ hãng đã gỡ.
- Đọc bảng kết quả, không chỉ nhìn màu job: thiếu `VT_API_KEY` thì job vẫn xanh.
- Từ lần phát hành kế, job có thể đỏ vì tệp `.json` có dưới 30 engine kết luận dù bộ cài sạch: đọc log trước khi kết luận.

Mười thư gửi sáng 30/12/2026 (hộp thư của chủ dự án) dùng câu cũ "Its only network client is the updater": đúng với mã Tsu Guard nhưng thiếu việc bộ cài tải
WebView2 từ Microsoft khi máy chưa có (mặc định `downloadBootstrapper` của Tauri, `NSISdl.dll` trong bộ cài) và kết nối riêng của WebView2 (ADR-0014). Đã gửi thư bổ sung hai ý này tới đủ 10 hãng, cùng luồng thư cũ, cùng ngày 30/12/2026.
Mẫu dưới đây và biểu mẫu VIPRE đã dùng câu đúng; hãng nào trả lời thì nói rõ thêm.

Thư chung (thay `<VENDOR>` và `<LABEL>` theo bảng). Tiêu đề: `False positive report: Tsu Guard 26.12.2901 installer (<LABEL>)`

```text
Hello <VENDOR> team,

I am the developer of Tsu Guard. Your engine on VirusTotal flags our installer, and we believe this is a false positive. Could you please review it?

File: tsuguard_26.12.2901_windows-x64-setup.exe (NSIS installer, 9,806,399 bytes)
SHA-256: 127126900284a74644b873ae26a90f2b7e9f96002e8d8ed23b5fb662722f6990
Detection: <LABEL>
Report: https://www.virustotal.com/gui/file/127126900284a74644b873ae26a90f2b7e9f96002e8d8ed23b5fb662722f6990

Tsu Guard is an open-source (AGPL-3.0) desktop tool that helps developers avoid leaking secrets such as API keys. It scans local files and Git changes on the user's own computer. The only network client in our own code is the updater, which checks for and downloads new versions. The installer may also download Microsoft's WebView2 runtime if it is missing, and WebView2 may open its own connection to Microsoft while the app window is open. The installer is built by GitHub Actions from public source code and is not Authenticode-signed.

Source code: https://github.com/tsumind-org/tsuguard
Website: https://guard.tsumind.com
Security contact: security@tsumind.com

The release is still a draft, so the installer is not publicly downloadable yet. I can send you the file if you need it.

Thank you,
TsuMIND
```
