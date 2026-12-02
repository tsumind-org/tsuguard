# AN TOÀN Ổ ĐĨA, VHDX VÀ WSL - mọi sản phẩm và agent TsuMIND (v1.0.0)

> Bài học từ sự cố 27-28/11/2026 (phiếu `logs/handover/20261128-WR1_*`): `ext4.vhdx` của WSL bị hỏng sau một script thu nhỏ
> VHDX chạy dở trên ổ `C:` còn 7% trống; 346 tệp giữ nguyên kích thước nhưng toàn byte 0, kể cả object git cũ hàng tháng.
> Tệp này áp cho (1) **sản phẩm** chạm ổ đĩa, phân vùng, WSL, Windows (tsudisk, tsucwico, tsuguard, tsutramon...) và
> (2) **agent** làm việc trên máy của chủ dự án.

| Mục | Nội dung |
| --- | --- |
| **Phiên bản** | 1.0.0 (02/12/2026, bộ quy ước v11.5.0, phiếu `20261128-WR1`) |
| **Áp dụng** | Mã mới và bản phát hành kế tiếp của sản phẩm có thao tác ghi lên ổ đĩa/phân vùng/VHDX; mọi phiên agent |
| **Liên quan** | `SECURITY_BASELINE.md` mục 12.2 (bí mật lúc lưu trữ), `AGENT_PROTOCOL.md` mục 6, `TESTING_QUALITY.md` |

## 1. Nguyên tắc chung cho sản phẩm (MUST)

### D1. Tiền kiểm trước thao tác có rủi ro mất dữ liệu

Thao tác rủi ro = đổi kích thước/di chuyển phân vùng, thu nhỏ/chống phân mảnh VHDX, ghi boot (BCD), xoá hàng loạt, gỡ tính năng hệ thống.
Trước mỗi thao tác `MUST` kiểm và ghi kết quả vào nhật ký:

1. **Dung lượng trống** ổ đích và ổ hệ thống. Dưới **15%** ⇒ **chặn**, chỉ cho chạy tiếp khi người dùng xác nhận rõ ràng (gõ lại tên
   ổ, không phải bấm "OK" mặc định).
2. **Sức khoẻ SSD/HDD**: CIM `root/Microsoft/Windows/Storage` lớp `MSFT_PhysicalDisk`, `HealthStatus` (0 khoẻ, 1 cảnh báo, 2 hỏng).
   Khác 0 ⇒ chặn.
3. **NTFS dirty bit**: `fsutil dirty query <ổ>:`. Bật ⇒ chặn, gợi ý `chkdsk <ổ>: /scan`.
4. **Điểm hoàn tác**: bản sao lưu đã kiểm chứng (có `.sha256`, đã thử đọc lại) hoặc điểm khôi phục hệ thống; thao tác boot ⇒ sao lưu
   BCD (`bcdedit /export`) trước.

### D2. VHDX của WSL

1. **Không bao giờ** đụng `ext4.vhdx` (thu nhỏ, gắn, sao chép, đổi kích thước phân vùng chứa nó) khi distro còn chạy.
2. Sau `wsl --shutdown`: **chờ theo điều kiện** - `wsl -l --running` rỗng VÀ không còn tiến trình `vmmem`/`vmmemWSL` - có giới hạn thời
   gian và báo lỗi khi hết hạn. `MUST NOT` chờ cố định N giây (`sleep 8` là nguyên nhân khả dĩ của sự cố WR1).
3. Không thu nhỏ/chống phân mảnh VHDX khi ổ chứa nó còn trống dưới **(kích thước VHDX + 10%)**.
4. Trước thu nhỏ: `wsl --export <distro> <tệp>.tar` (hoặc bản sao lưu tương đương đã kiểm chứng).
5. Liệt kê VHDX đang dùng: `%LOCALAPPDATA%\wsl\*\ext4.vhdx`, `%LOCALAPPDATA%\Packages\*\LocalState\ext4.vhdx` và đường dẫn trong
   `HKCU\Software\Microsoft\Windows\CurrentVersion\Lxss\*\BasePath`.

### D3. Không phụ thuộc module PowerShell dễ hỏng

Script PowerShell `MUST` tự kiểm môi trường trước khi chạy (`Import-Module Microsoft.PowerShell.Utility` thành công) và `SHOULD` dùng
.NET (`[Console]`, `[IO.DriveInfo]`, `[Threading.Thread]::Sleep`) + CIM thay cho cmdlet của `Microsoft.PowerShell.Utility`
(`Write-Host`, `Sort-Object`, `Format-Table`, `New-Object`). `wmic` đã bị gỡ khỏi Windows mới ⇒ dùng CIM.

### D4. Nhật ký TRƯỚC/SAU, idempotent, có hoàn tác

1. Mỗi bước ghi dòng **TRƯỚC** (ý định + tham số) và **SAU** (mã thoát + kết quả đo). Có TRƯỚC mà thiếu SAU = bước bị ngắt.
2. Lần chạy kế tiếp `MUST` đọc nhật ký, phát hiện bước bị ngắt và hoàn tác/hoàn thành trước khi làm việc mới.
3. Bước ghi idempotent (chạy lại không gây hại) và có lệnh hoàn tác được ghi sẵn.

### D5. Phát hiện hỏng âm thầm

Hỏng ánh xạ khối/trim cho tệp **kích thước > 0 nhưng toàn byte 0** mà hệ tệp không báo lỗi. Công cụ sao lưu/đồng bộ/bảo vệ `SHOULD` quét
dấu hiệu này (đọc theo khối 1 MiB) trước khi sao lưu hoặc commit, và loại trừ ca hợp lệ (vd. corpus fuzz đặt tên theo SHA-1 nội dung).

### D6. Kiểm chứng

Mỗi nguyên tắc D1-D4 sản phẩm đã cài `MUST` có test tích hợp trong Windows Sandbox/VM: bị chặn khi WSL chạy hoặc ổ dưới 15%; nhật ký có
đủ TRƯỚC/SAU; giả lập ngắt giữa chừng thì lần chạy sau phát hiện được. Kết luận về nguyên nhân sự cố chỉ ghi "đã chứng minh" khi tái hiện
được trong VM.

## 2. Quy tắc cho agent trên máy chủ dự án (MUST)

1. Agent `MUST NOT` chạy `wsl --shutdown` hoặc `wsl --terminate <distro đang chạy chính agent>` (tự giết phiên, có thể cắt ngang ghi).
   Cần tắt WSL ⇒ việc 👤.
2. Agent `MUST NOT` tự thu nhỏ/gắn/sửa VHDX, chạy `e2fsck -fy`, `debugfs -w`, `tune2fs -O ^...`, `dd of=` lên thiết bị khối. Chẩn đoán chỉ
   đọc (`mount -o ro,noload`, `e2fsck -fn`, `dumpe2fs -h`) được phép khi chủ dự án giao việc khắc phục.
3. Máy **nghi nhiễm mã độc**: mọi `git fetch/clone` tắt credential helper (`git -c credential.helper= ...`, `GIT_TERMINAL_PROMPT=0`);
   không nhập token mới trên máy đó; coi mọi bí mật trên máy là đã lộ (`SECURITY_BASELINE.md` mục 12.3).
4. Dọn object git: KHÔNG dùng `git fsck --unreachable --no-reflogs` để xoá (xoá cả object reflog còn cần).
5. Sao lưu: tar + zstd (hoặc 7z) kèm tệp `.sha256`; **thiếu `.sha256` = bản sao lưu chưa hoàn tất**; khi cần giữ trạng thái git dùng
   `KEEP_GIT=1 KEEP_LOCKS=1` của script sao lưu. Bản chứa bí mật ra ổ rời/đám mây `MUST` mã hoá (`age -p`, mục 12.2).
6. Sau sự cố hỏng tệp: cài lại phụ thuộc sạch (`npm ci`, `cargo fetch`) và build lại; không chép `node_modules`/`dist`/`target` cũ.

## 3. Danh mục kỹ thuật đã kiểm chứng (tham khảo khi khắc phục)

| Nhóm | Công cụ / kỹ thuật | Bẫy |
| --- | --- | --- |
| Cô lập ổ hỏng | `wsl --mount --vhd <ext4.vhdx> --bare` (Admin) vào một distro khoẻ, `wsl --unmount` | `/dev/sdX` đổi mỗi lần gắn: xác định bằng `lsblk`/`blkid` + UUID |
| Đọc an toàn | `mount -o ro,noload` | Bắt buộc trước `e2fsck` |
| Chẩn đoán FS | `dumpe2fs -h`, `e2fsck -fn` (chỉ đọc), `e2fsck -fy` (chỉ khi đã sao lưu) | Mã thoát 0 sạch, 1-2 đã sửa, >= 4 còn lỗi |
| Cứu tệp | `lost+found` + `git hash-object` so với blob trong git | Nhận diện đúng từng byte không cần tên tệp |
| Sửa git | `git fsck --full --no-dangling`; chép pack từ `git clone --mirror`; `git hash-object -w`; `git bundle create ... --branches --not --remotes` cho commit chưa đẩy | Xem mục 2.3-2.4 |
| Mã độc | CIM `root/Microsoft/Windows/Defender` (`MSFT_MpThreatDetection`), `MpCmdRun.exe -Scan -ScanType 3 -File <đường dẫn> -DisableRemediation` | Tệp bị Defender chặn đọc ⇒ WSL báo "Invalid argument" |
| Phần cứng | CIM `MSFT_PhysicalDisk`, `chkdsk C: /scan`, `[IO.DriveInfo]` | `Get-PhysicalDisk \| Format-Table` hỏng khi module Utility hỏng |
| Interop | `wsl.exe` từ distro khác: output UTF-16 ⇒ `tr -d '\0'`; truyền script qua tệp trong `%TEMP%` | stdin heredoc có lúc không tới |

## 4. Phân công sản phẩm (phiếu con WR1)

| Repo | Mã | Việc chính |
| --- | --- | --- |
| tsudisk | WR1-DISK | Chặn thao tác phân vùng khi VHDX WSL đang dùng; tiền kiểm D1; thay quy trình thu nhỏ WSL bằng D2; sao lưu BCD |
| tsucwico | WR1-CWICO | Danh sách không bao giờ gỡ/tắt (WSL, VirtualMachinePlatform, Hyper-V, Sandbox, Defender, module lõi PowerShell); tự kiểm sau debloat; báo cáo dấu vết sâu USB |
| tsuguard | WR1-GUARD | Cảnh báo bí mật chép không mã hoá ra ổ rời/bản nén; phát hiện tệp toàn byte 0 trước commit/sao lưu (D5) |
| tsutramon | WR1-TRAMON | Cảnh báo ổ hệ thống dưới 15% trống, `ext4.vhdx` tăng nhanh; hiển thị `HealthStatus` (không cần Admin) |

## Lịch sử

| Phiên bản | Ngày | Thay đổi |
| --- | --- | --- |
| 1.0.0 | 02/12/2026 | Tạo mới từ phiếu WR1 (sự cố VHDX 27-28/11/2026) |
