# AN TOÀN Ổ ĐĨA, VHDX VÀ WSL - mọi sản phẩm và agent TsuMIND (v1.13.0)

> Bài học từ sự cố 27-28/11/2026 (phiếu `logs/handover/20261128-WR1_*`): `ext4.vhdx` của WSL bị hỏng sau một script thu nhỏ
> VHDX chạy dở trên ổ `C:` còn 7% trống; 346 tệp giữ nguyên kích thước nhưng toàn byte 0, kể cả object git cũ hàng tháng.
> Tệp này áp cho (1) **sản phẩm** chạm ổ đĩa, phân vùng, WSL, Windows (tsudisk, tsucwico, tsuguard, tsutramon...) và
> (2) **agent** làm việc trên máy của chủ dự án.

| Mục | Nội dung |
| --- | --- |
| **Phiên bản** | 1.13.0 (25/12/2026, bộ quy ước v13.150.0, KN-0075: mục 8 gỡ phần mềm Windows). 1.12.0 (24/12/2026, bộ quy ước v13.137.0, KN-0073 từ ubnd: mục 6.4 thêm dọn scratchpad và dịch vụ thử, mục 6.5 đo thay vì đoán, công cụ `thu-muc-tam.py`). 1.9.1 (23/12/2026, bộ quy ước v13.118.0, LO-0064: mục 6.6 rào chắn mới của `don-ban-build.sh`). 1.9.0 (22/12/2026, bộ quy ước v13.115.0, ADR-0042: mục 7 điểm 9-11 sức khoẻ ổ, ngân sách ghi, ảnh hệ thống) |
| **Áp dụng** | Mã mới và bản phát hành kế tiếp của sản phẩm có thao tác ghi lên ổ đĩa/phân vùng/VHDX; mọi phiên agent; mục 5, 6 cho mọi lập trình viên, agent và máy WSL |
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
3. Không thu nhỏ/chống phân mảnh VHDX khi ổ chứa nó còn trống dưới **(kích thước VHDX + 10%)**. Ngoại lệ duy nhất: thu nhỏ tại chỗ
   (`attach vdisk readonly` ⇒ `compact vdisk` ⇒ `detach vdisk`) khi đủ 5 điều kiện của
   [ADR-0025](adr/0025-thu-nho-vhdx-tai-cho-khi-co-ban-xuat-ngoai-may.md) - cốt lõi là bản xuất đầy đủ ở MÁY KHÁC đã đối chiếu SHA-256 và
   `restic check --read-data` ĐẠT trong cùng khung bảo trì, và người dùng gõ lại tên ổ.
4. Trước thu nhỏ: `wsl --export <distro> <tệp>.tar` (hoặc bản sao lưu tương đương đã kiểm chứng).
5. Liệt kê VHDX đang dùng: `%LOCALAPPDATA%\wsl\*\ext4.vhdx`, `%LOCALAPPDATA%\Packages\*\LocalState\ext4.vhdx` và đường dẫn trong
   `HKCU\Software\Microsoft\Windows\CurrentVersion\Lxss\*\BasePath`.

### D3. Không phụ thuộc module PowerShell dễ hỏng

Script PowerShell `MUST` tự kiểm môi trường trước khi chạy (`Import-Module Microsoft.PowerShell.Utility` thành công) và `SHOULD` dùng
.NET (`[Console]`, `[IO.DriveInfo]`, `[Threading.Thread]::Sleep`) + CIM thay cho cmdlet của `Microsoft.PowerShell.Utility`
(`Write-Host`, `Sort-Object`, `Format-Table`, `New-Object`). `wmic` đã bị gỡ khỏi Windows mới ⇒ dùng CIM.

Script chạm WSL `MUST NOT` tự `RunAs` cả script (KN-0030): distro gắn theo người dùng Windows, nên chạy dưới tài khoản quản trị khác thì không thấy distro nào. Chạy bằng
tài khoản có WSL, chỉ nâng quyền đúng bước cần Admin qua script riêng nhận đường dẫn tuyệt đối đã kiểm khuôn, và thử một bước Admin vô hại ở đầu.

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
| Thu hồi trước khi nén | `wsl.exe -u root --exec /usr/sbin/fstrim -av` | `--exec` không có `/usr/sbin` trong PATH: gọi `fstrim` trần báo `execvpe failed`. Trim trượt là điều kiện DỪNG, vì nén sẽ gần như không thu hồi (KN-0030) |
| Xuất distro | `wsl --export <distro> -` từ distro PHỤ hoặc Windows, khi distro chính đã dừng (ADR-0025 mục 3) | Lệnh **dừng distro đang chạy** ngay khi bắt đầu: xuất từ bên trong chính nó là tự giết tiến trình nhận dữ liệu + mọi phiên agent |

## 4. Phân công sản phẩm (phiếu con WR1)

| Repo | Mã | Việc chính |
| --- | --- | --- |
| tsudisk | WR1-DISK | Chặn thao tác phân vùng khi VHDX WSL đang dùng; tiền kiểm D1; thay quy trình thu nhỏ WSL bằng D2; sao lưu BCD |
| tsucwico | WR1-CWICO | Danh sách không bao giờ gỡ/tắt (WSL, VirtualMachinePlatform, Hyper-V, Sandbox, Defender, module lõi PowerShell); tự kiểm sau debloat; báo cáo dấu vết sâu USB |
| tsuguard | WR1-GUARD | Cảnh báo bí mật chép không mã hoá ra ổ rời/bản nén; phát hiện tệp toàn byte 0 trước commit/sao lưu (D5) |
| tsutramon | WR1-TRAMON | Cảnh báo ổ hệ thống dưới 15% trống, `ext4.vhdx` tăng nhanh; hiển thị `HealthStatus` (không cần Admin) |

## 5. Terminal và tải máy (từ v1.1.0)

> Nguồn: phiếu `KN-0012` (phương án, phản biện) và `BG-0001` (chạy thử 04/12/2026: giữ phiên khi đóng mọi cửa sổ ĐẠT; hai `cargo check`
> gọi cùng lúc chạy nối tiếp, không lúc nào chồng, load tối đa 4,10 trên 4 luồng, áp lực CPU avg10 tối đa 9%). Tải máy đến từ build chạy
> chồng nhau và số tiến trình `claude`, không phải số cửa sổ terminal. Công cụ, cài đặt, hoàn tác: [`scripts/terminal/`](../scripts/terminal/README.md).

### 5.1. Hàng đợi build/test nặng `nang` (MUST - agent và lập trình viên)

1. Build/test nặng `MUST` chạy qua `nang <lệnh>`: `flutter build|test`, `dotnet build|test|publish`, `cargo build|check|test|clippy`,
   `./gradlew`, `scripts/check-standards.sh`, và lệnh tương đương (bundler lớn, liên kết Rust, build Tauri). Mỗi lúc chỉ một lệnh qua
   `nang` chạy trên cả máy; lệnh sau in `nang: đang chờ lượt` rồi tự chạy khi tới lượt.
2. `MUST NOT` dùng `nang` cho lệnh chỉ chờ mạng: `ci-cho.sh`, `gh`, `git push|fetch`, `akb sync` - chúng giữ lượt hàng chục phút và chặn
   mọi build. `MUST NOT` gắn `nang` vào git hook (commit treo khi build khác đang chạy).
3. Agent `MUST` chạy `nang` ở **chế độ nền** (tiến trình nền tự báo khi xong): thời gian chờ lượt cộng thời gian build dễ vượt thời hạn
   lệnh của agent. Không vòng `sleep` để chờ (`AGENT_PROTOCOL.md` mục 4.3.1).
4. Đọc mã thoát:

   | Mã | Nghĩa | Làm gì |
   | --- | --- | --- |
   | mã của lệnh | Lệnh đã chạy, mã giữ nguyên | Xử lý như chạy trực tiếp |
   | `75` | Hết hạn chờ lượt (mặc định 1800 giây, `-c <giây>`) - lệnh **CHƯA chạy** | KHÔNG coi là build lỗi; xem ai giữ lượt (`cat "$XDG_RUNTIME_DIR/nang.lock"`), chạy lại |
   | `137` | Bị giết, thường do vượt trần RAM (mặc định 7G) | Chạy lại với `-r` lớn hơn, vd. `nang -r 10G ./gradlew assembleRelease` |

5. Gọi lồng (script đã chạy qua `nang` lại gọi `nang`) tự chạy thẳng nhờ biến `NANG_GIU`; tiến trình nền của build (Gradle daemon,
   `dotnet build-server`) không giữ lượt. Huỷ (Ctrl+C, agent bị dừng) nhả lượt và dừng cả cây tiến trình.
6. `MUST NOT` tắt tiến trình theo tên (`pkill`, `killall`) để giải phóng lượt: máy có nhiều phiên khác. Chỉ dừng đơn vị của chính mình
   (`systemctl --user stop nang-<pid>.scope`).

### 5.2. Terminal cho lập trình viên (SHOULD)

1. Dùng **một** cửa sổ Windows Terminal + tmux thay vì nhiều cửa sổ: mở dự án bằng `da` (trong tmux: **F9** chọn, **F8** quay lại dự án
   trước), mỗi dự án một phiên tmux. Đóng cửa sổ không tắt phiên; gõ `da` để vào lại.
2. Đóng phiên Claude Code đang rảnh (mỗi tiến trình `claude` khoảng 350 MB); việc dở đã chốt vào `PLAN.md`/`STATE.md` thì mở lại bằng
   `claude --continue`.
3. Tiền tố tmux là `Ctrl+Space`; `Ctrl+B` để dành cho Claude Code.
4. **Thanh trạng thái tối giản** (chủ dự án chốt 04/12/2026): không màu nền (dùng nền terminal), chữ xám mờ, chỉ phiên và cửa sổ đang
   chọn có màu nhấn; đặt ở dưới cùng. Không báo "có chữ mới" (`monitor-activity off`) vì agent in liên tục là bình thường; chỉ báo **cần
   người xem**: dấu ● vàng trên tab và số "● N cần xem" tính trên MỌI phiên, bật bởi chuông terminal hoặc `can-xem` (gọi từ sự kiện
   `Notification`/`Stop` của Claude Code), tự gỡ khi chọn tới cửa sổ đó.
5. **Bảo mật cấu hình tmux** (`MUST` cho bản gốc ở `scripts/terminal/tmux.conf`): chữ in ra trong khung là dữ liệu không tin cậy, nên
   `set-clipboard external` (chương trình không tự ghi clipboard qua OSC 52), `allow-rename off` (không tự đặt tên cửa sổ giả dự án);
   `MUST NOT` dùng trình quản lý plugin (TPM, oh-my-tmux) hay `run-shell` tải mã từ mạng. `allow-passthrough on` giữ cho thông báo của
   Claude Code, chỉ khung đang hiện được chuyển mã ra terminal ngoài.
6. Hai agent không chạy chung một repo: `da` hỏi lại khi đã có `claude` chạy trong repo đó ngoài tmux; việc chống giẫm chân vẫn là
   worktree + `logs/LOCKS.md` (`AGENT_PROTOCOL.md`), tmux chỉ giúp nhìn thấy.

### 5.3. Cấu hình máy WSL (việc 👤 của chủ dự án, một lần mỗi máy)

1. `sudo loginctl enable-linger "$USER"`: không có linger, systemd tắt phiên tmux khi đóng cửa sổ cuối cùng.
2. `%UserProfile%\.wslconfig` (`instanceIdleTimeout` thuộc mục `[general]`, KHÔNG phải `[wsl2]` - đặt sai mục thì WSL bỏ qua):

   ```ini
   [wsl2]
   memory=9GB            ; máy 16 GB: khoảng 55-60% RAM Windows, chừa Windows >= 6 GB
   processors=3          ; số luồng logic - 1 (tối thiểu 2), chừa 1 luồng cho giao diện Windows
   vmIdleTimeout=-1

   [general]
   instanceIdleTimeout=-1
   ```

   Công thức: `memory` = RAM Windows x 0,55-0,6 làm tròn xuống, nhưng chừa Windows ít nhất 6 GB; `processors` = số luồng logic - 1.
   Giá trị lớn hơn số luồng thật bị WSL cắt bớt, không có tác dụng. Hai mốc `-1` giữ VM và distro chạy khi không còn cửa sổ nào.
3. `.wslconfig` chỉ có hiệu lực sau `wsl --shutdown`, lệnh tắt MỌI phiên: chủ dự án tự chạy khi mọi phiên đã bàn giao (agent `MUST NOT`,
   mục 2). Sao lưu tệp cũ (`.wslconfig.bak-<YYYYMMDD>`) trước khi sửa; đổi `memory`/`processors` riêng với hai mốc idle để đo được tác dụng.
4. **Giới hạn**: Windows khởi động lại (cập nhật, mất điện) thì mất mọi phiên tmux. Vào lại bằng `da`, rồi `claude --continue` ở thư mục
   dự án (thư mục không còn hội thoại ⇒ `claude` mở phiên mới). Phiên có thể mất bất cứ lúc nào nên chốt tiến độ vào tệp ngay mỗi mốc.

## 6. Dọn bản build và tệp lỗi thời (MUST, từ v1.2.0)

> Chủ dự án 04/12/2026: mọi lập trình viên và agent xoá bản build, tệp, thư mục đã lỗi thời hoặc không còn phục vụ dự án đang làm, để ổ đĩa
> máy không đầy. Số đo cùng ngày (phiếu `KN-0016`): 188 GB trong `~/projects` là bản build và thư viện tạo lại được.

### 6.1. Xoá gì, khi nào

| Thứ cần dọn | Khi nào | Cách làm |
| --- | --- | --- |
| Worktree của nhánh đã gộp hoặc đã bỏ | Ngay sau khi gộp | `git worktree remove <đường dẫn>` (không `--force`), `git worktree prune` |
| Build chéo, build phát hành (`target/<triple>`, bộ cài, gói nén, APK) | Sau khi Release đã có đủ tệp và đã đối chiếu SHA-256 | `cargo clean --target <triple>`, xoá tệp trong thư mục đầu ra |
| Build fuzz trên 3 GB | Xong đợt fuzz | `cargo clean --manifest-path fuzz/Cargo.toml`; giữ `corpus/` và ca gây lỗi |
| Tệp tạm, log, ảnh chụp, bản tải về, bản sao thử nghiệm do phiên tạo | Cuối mỗi Phase | Xoá đúng tệp mình tạo |
| Mã, tài nguyên, script không còn nơi nào dùng (git đang theo dõi) | Trong task chạm tới phần đó | Tìm nơi dùng, xoá bằng commit, build và test lại |
| Toàn bộ bản build của repo không ai làm quá 14 ngày | Khi phát hiện | `cargo clean`, `flutter clean`, `dotnet clean`, xoá `node_modules`; ghi một dòng STATE |

Giữ bản build đang dùng cho nhánh hiện tại: xoá đi chỉ tốn thời gian dựng lại.

### 6.2. Không được xoá

1. Chỉ dọn trong repo mình đang làm. Repo hoặc worktree của phiên khác ⇒ gửi phiếu.
2. `MUST NOT` chạy `git clean` với `-x` hoặc `-X` kèm `-f`: lệnh này xoá cả `.env`, keystore và dữ liệu cục bộ bị gitignore. Muốn xem có gì
   thì dùng `git clean -ndX`, rồi xoá từng đường dẫn build cụ thể.
3. Không xoá: bí mật, khoá ký, cơ sở dữ liệu, dữ liệu người dùng, bản sao lưu, source map và tệp ký hiệu của bản đã phát hành, `logs/`, ADR,
   migration, tệp chưa commit không rõ của ai.
4. Không dọn khi repo đó đang có build chạy. Không đụng `%TEMP%` của Windows hay VHDX, không bật sparse VHD (mục 2).

### 6.3. Chặn phình từ nguồn

1. Workspace Rust đặt `[profile.dev] debug = "line-tables-only"` và `[profile.dev.package."*"] debug = false`. Cần gỡ lỗi sâu hơn thì ghi lý
   do trong `AGENTS.md` của repo.
2. Chỉ build chéo khi phát hành. Không tạo thêm bản sao repo khi một nhánh là đủ.

### 6.4. Kiểm lúc đóng phiên

1. Chạy `git worktree list`, `git status --short` và `./scripts/don-ban-build.sh --kiem` (và `--do-o` để đo ổ); dọn phần của mình theo 6.1. Đây là
   điều kiện đóng Phase (`AGENT_PROTOCOL.md` mục 4.2 điểm 2b): STATE phải có dòng `Dọn build: ~<X> GB`.
   Phiên cũng `MUST` xoá phần lớn trong scratchpad **của mình** (venv, bản sao repo để rà, `node_modules`, bản build, cụm cơ sở dữ liệu thử) và tắt dịch vụ thử
   đã mở; cộng dung lượng vào dòng STATE đó. `--kiem` in luôn cấu hình và dung lượng thư mục tạm. Thư mục của phiên khác: xem nội dung và hỏi trước khi xoá.
2. Ổ nào còn trống dưới 15% ⇒ báo chủ dự án kèm số đo và các thư mục nặng nhất, không bắt đầu build lớn mới.
3. Dọn trong WSL giúp VHDX không phình thêm nhưng **không trả dung lượng về ổ C**. Thu nhỏ VHDX là việc 👤 theo D1-D2.

### 6.5. Thư mục tạm của phiên (MUST, từ v1.6.0)

1. `/tmp` có thể là ổ RAM (mặc định của Ubuntu 26.04, nửa RAM của WSL) hoặc nằm trên ổ đĩa, tuỳ máy: đo bằng `findmnt -T /tmp`. Ổ RAM đầy thì mọi phiên mất output và lệnh hỏng (18/12/2026). Máy đặt
   `CLAUDE_CODE_TMPDIR=~/.cache/claude-tmp` và `TMPDIR=~/.cache/tmp-phien` trong `~/.bashrc`; thư mục `0700`, tự xoá tệp không dùng quá 10 ngày
   bằng `~/.config/user-tmpfiles.d/tam-phien.conf` và `systemd-tmpfiles-clean.timer` của người dùng. Chỉ có tác dụng với terminal/phiên mở SAU khi
   đặt; dịch vụ systemd và cron không đọc `~/.bashrc` nên tự đặt `TMPDIR` nếu ghi nhiều.
   Máy mới: chạy một lần `python3 -I scripts/thu-muc-tam.py --cai` (chạy lại không nhân đôi). `--kiem` báo thứ còn thiếu, `--liet-ke` in dung lượng từng
   phiên; công cụ không xoá gì.
2. `MUST NOT` viết cứng `/tmp` cho venv, `target`, bản phát hành hay tệp trên 100 MB; dùng `$TMPDIR` và xoá ngay khi xong.
3. `%TEMP%\<GUID>\swap.vhdx` trên Windows là tệp swap của WSL, có thể đang dùng. Tệp mồ côi (ngày ghi trước lần WSL khởi động gần nhất) là
   việc 👤.

### 6.6. Công cụ và chu kỳ nén VHDX (MUST, từ v1.7.0)

1. `./scripts/don-ban-build.sh` (bản sao ở `.standards/scripts/` của repo con): `--kiem` chỉ đọc, liệt kê thư mục build tạo lại được kèm dung lượng,
   tuổi và lệnh xoá từng đường dẫn; `--do-o` đo ổ WSL, ổ C, `ext4.vhdx` (chỉ `stat`); `--ap-dung --yes` xoá đúng các dòng `--kiem` in, CHỈ trong repo
   hiện tại, chỉ khi git coi là tệp sinh ra (`check-ignore`, không có tệp theo dõi bên trong), từ chối khi có tiến trình build chạy trong repo hoặc
   thư mục vừa ghi trong 120 phút (mọi độ sâu). Không chạm worktree/repo lồng nhau; thư mục build có `.env`, khoá hay keystore thì in `GIỮ` để người
   xem. Không bao giờ `git clean`.
2. Xoá trong WSL chỉ giữ cho `ext4.vhdx` khỏi phình thêm. **Ổ C chỉ lấy lại dung lượng khi nén VHDX** - việc 👤 của chủ dự án, theo D1-D2 và ADR-0025,
   bằng khung bảo trì (`~/tsumind-lien-may/SO_TAY_VAN_HANH.md` mục 7). Chu kỳ: **khi ổ C trống dưới 15% hoặc mỗi quý**, tuỳ cái nào tới trước. Agent
   báo chủ dự án khi `--do-o` cảnh báo hoặc khi sổ nén (6.7) quá 90 ngày; agent không tự nén, không `wsl --shutdown`.
3. Sparse VHD (`wsl --manage <distro> --set-sparse true`) vẫn CẤM (mục 2, sự cố 27-28/11) cho tới khi có ADR được chủ dự án duyệt (xem
   `docs/adr/0039-sparse-vhd-chi-xet-lai-khi-co-ban-sao-day-du.md`).

### 6.7. Sổ nén VHDX (MUST, từ v1.7.0)

Sổ ở [`logs/SO_NEN_VHDX.md`](../logs/SO_NEN_VHDX.md): mỗi lần nén thêm một dòng (ngày, kích thước `ext4.vhdx` trước/sau, ổ C trống trước/sau, cách làm, ai làm).
Phiên điều phối điền sau khi chủ dự án báo xong và agent đã đo lại bằng `don-ban-build.sh --do-o`.

## 7. Sao lưu máy agent (MUST, từ v1.5.0)

1. Chuẩn: `SECURITY_BASELINE.md` mục 12.12, ADR-0034 mục 3.5 (3-2-1).
2. Ổ ảo WSL và mọi phân vùng cùng một ổ vật lý mất cùng nhau: bản sao ở phân vùng khác chỉ chống hỏng đĩa ảo, xoá nhầm, ghi đè.
3. Trước thao tác đĩa/VHDX vẫn phải có bản xuất đã kiểm chứng ở máy khác (D2.3 ở mục 1, ADR-0025); mirror GitHub không thay được.
4. **Một chiều, bất biến** (ADR-0040): chỉ dùng sao lưu có lịch sử (restic, kho append-only trên LM). `MUST NOT` đồng bộ hai chiều mã nguồn, bí mật hay dữ liệu sang LM.
5. **Hai tầng** (ADR-0040 mục 2.6): ấm (một lần mỗi ngày lúc 21:00, thử lại tới 21:45; thư mục chủ và tài liệu Windows, trừ bản build), lạnh (`wsl --export` khi nén VHDX
   hoặc mỗi quý, giữ 2 bản).
6. **Độ bền**: trước mỗi lượt `restic unlock` (không `--remove-all`); `check` xoay vòng mỗi ngày, đọc toàn bộ mỗi tháng; diễn tập khôi phục mỗi quý; phiên LM đặt hạn mức kho
   (`--max-size`) và chính sách giữ tại chỗ.
7. **Nhắc khi LM vắng**: `scripts/trang-thai-sao-luu.sh` (quá 26 giờ CẦN XEM, quá 72 giờ KHẨN); chỉ phiên điều phối nhắc, một lần mỗi ngày từ 21 giờ, theo `AGENT_PROTOCOL.md` mục 7.4.
8. Bảo mật: kho mã hoá, khoá trong `tsu-kv`; công cụ trạng thái không đọc, không in bí mật; đường tới LM chỉ cáp LAN riêng hoặc Tailscale (khoá host ghim).
9. **Sức khoẻ ổ** (ADR-0042 mục 2.1, `SECURITY_BASELINE.md` 12.13): SMART hằng ngày vào tệp trạng thái (máy chính: dòng `SMART` của `SAOLUU_DELL.md`); ngưỡng 70% / 90% / lỗi tăng.
10. **Ngân sách ghi** (ADR-0042 mục 2.3): mỗi tháng tính (TBW hãng công bố - đã ghi) / tốc độ ghi đo được; dưới 6 tháng ⇒ phiếu cho chủ dự án. Bản build, `node_modules`,
    cache toolchain nằm trong `loai-tru.txt` và dọn theo mục 6. Máy có swap: build qua `nang` (trần RAM, không swap - LM-079).
11. **Khôi phục nguyên máy** (ADR-0042 mục 2.5): máy một khe ổ dùng ổ USB ngoài cho ảnh hệ thống hằng tuần; diễn tập hằng tháng khôi phục thử một thư mục ngoài git.

## 8. Rà và gỡ phần mềm Windows (MUST, từ v1.13.0, KN-0075)

Chỉ làm khi chủ dự án yêu cầu ở chính phiên đó. Lệnh và bẫy PowerShell: AKB `LES-20261224-2017-6172`.

1. **Kiểm kê, chỉ đọc**: mục gỡ cài đặt (HKLM, WOW6432Node, HKCU), app Store, khởi động cùng Windows, tác vụ, dịch vụ, shortcut hỏng, thư mục dữ liệu mồ côi, quy tắc tường lửa trỏ
   tới tệp đã mất. App chạy trực tiếp không có trong danh sách phần mềm đã cài.
2. **Trình danh sách tên cụ thể** kèm nội dung bên trong và đề xuất; chủ dự án duyệt rồi mới gỡ. Phần mềm điều khiển từ xa phải hỏi riêng.
3. **Gỡ đúng tên, đúng đường dẫn đã duyệt**, sau khi kiểm tiến trình và dịch vụ đang chạy. `MUST NOT` gỡ theo mẫu tên, dọn registry hàng loạt, đụng `%TEMP%`, driver, VHDX hay phần mềm sao lưu.
4. **Truy vấn lại** đúng các mục ở bước 1; xong khi kết quả rỗng.

Script chạy bằng `powershell.exe -File` có chữ tiếng Việt `MUST` lưu UTF-8 có BOM (script tải về rồi chạy thẳng kiểu `irm | iex` thì không thêm BOM). `WScript.Shell` không lưu được shortcut vào thư mục có tên tiếng Việt: đặt tên không dấu.

## Lịch sử

| Phiên bản | Ngày | Thay đổi |
| --- | --- | --- |
| 1.13.0 | 25/12/2026 | Mục 8 rà và gỡ phần mềm Windows (KN-0075) |
| 1.11.0 | 23/12/2026 | Mục 7 điểm 5, 7: một lượt mỗi ngày khung 21 giờ, bỏ tầng nóng, chỉ phiên điều phối nhắc (ADR-0040 mục 2.6) |
| 1.9.1 | 23/12/2026 | Mục 6.6: `don-ban-build.sh` không chạm repo lồng nhau, giữ thư mục có bí mật (LO-0064) |
| 1.9.0 | 22/12/2026 | Mục 7 điểm 9-11: SMART hằng ngày, ngân sách ghi TBW, ảnh hệ thống hằng tuần (ADR-0042, LM-078) |
| 1.8.0 | 18/12/2026 | Mục 7 điểm 4-8: sao lưu một chiều bất biến, ba tầng nóng/ấm/lạnh, tự gỡ khoá cũ, kiểm xoay vòng, diễn tập khôi phục, nhắc khi LM vắng (ADR-0040, HD-0238) |
| 1.7.0 | 18/12/2026 | Mục 6.6 chu kỳ nén VHDX, 6.7 sổ nén; `don-ban-build.sh` (`--kiem`, `--do-o`, `--ap-dung --yes`); dọn build thành điều kiện đóng Phase (HD-0237, XD-0080) |
| 1.6.0 | 18/12/2026 | Mục 6.5 thư mục tạm của phiên đặt trên ổ đĩa, không dùng `/tmp` RAM |
| 1.5.0 | 10/12/2026 | Mục 7 sao lưu máy agent 3-2-1 (ADR-0034, HD-0172) |
| 1.4.0 | 06/12/2026 | D2.3 thêm ngoại lệ ADR-0025 (thu nhỏ tại chỗ khi có bản xuất đã kiểm chứng ở máy khác); mục 3 bẫy `wsl --export` dừng distro đang chạy |
| 1.3.0 | 04/12/2026 | Mục 5.2 điểm 4-6: thanh tmux tối giản, báo "cần xem" (`can-xem`), bảo mật cấu hình tmux, `da` chống trùng repo |
| 1.2.0 | 04/12/2026 | Mục 6 "Dọn bản build và tệp lỗi thời" (chủ dự án, phiếu KN-0016) |
| 1.1.1 | 04/12/2026 | Mục 5.3: `instanceIdleTimeout` nằm ở `[general]` (theo `.wslconfig` đã chạy đạt ở BG-0001) |
| 1.1.0 | 04/12/2026 | Mục 5 "Terminal và tải máy": hàng đợi `nang`, tmux + `da`, cấu hình `.wslconfig`/linger (phiếu KN-0012, BG-0001) |
| 1.0.0 | 02/12/2026 | Tạo mới từ phiếu WR1 (sự cố VHDX 27-28/11/2026) |
