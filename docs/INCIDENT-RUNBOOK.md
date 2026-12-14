# Quy trình xử lý sự cố máy trạm 19/11/2026 (bản đã đối chiếu)

> Nguồn: báo cáo `Downloads/20261119-bao-cao-tong-hop-hien-trang-va-yeu-cau-xu-ly-su-co-he-thong.md` của chủ dự án,
> **đã đối chiếu lại với dữ liệu gốc của phiên rà soát**. Các chỗ báo cáo gốc sai hoặc lỗi thời ghi ở mục 1.
> Tài liệu này là đầu vào cho giai đoạn P-1 của `PLAN.md`.

## 0. Trạng thái kiểm chứng 26/11/2026 22:20 (phiên tsuguard-a6), cập nhật 23:15 (phiên P0b)

| Hạng mục | Kết quả |
| --- | --- |
| Giai đoạn A-C | **CHƯA LÀM** (26/11 23:15 vẫn vậy). `Original Install Date` của Windows vẫn là 26/06/2026 (máy chưa cài lại) |
| Kiểm chứng 02/12/2026 (agent) | `systeminfo` báo `Original Install Date` **29/11/2026 16:35** ⇒ Windows ĐÃ cài lại (giai đoạn C). Không còn tiến trình/task `infatica`; `tsuguard posture`: 0 dấu hiệu IOC. Khoá DPAPI lịch sử cũ không mở được (đúng hệ quả cài lại). Giai đoạn A, B (xoay bí mật từ thiết bị sạch) và việc gỡ chặn ADR-0002: **chủ dự án xác nhận** |
| `infatica_agent.exe` | Đang chạy (PID 9064, tài khoản `devng`), giữ **10 kết nối ESTABLISHED tới cổng 8886** của các máy chủ proxy ngoài (89.222.107.x, 162.244.34.x, 185.162.130.26, 152.233.46.133, 95.173.204.44). Agent đã `schtasks /end` + `taskkill /F` lúc ~22:25: tiến trình dừng, kết nối đóng |
| Task `\infatica` | **26/11 23:05: đã `Disabled`** (agent chạy `schtasks /change /disable` qua `cmd.exe` quyền admin, chủ dự án bấm UAC). Task **vẫn còn** (chưa xoá, để giữ bằng chứng) ⇒ `tsuguard posture` vẫn báo mở, trạng thái Disabled. Tiến trình không chạy. Lần thử đầu bằng script `.ps1` im lặng thất bại: xem dòng "PowerShell" |
| Điểm bám khác | Không có mục Run (HKCU/HKLM/WOW64) trỏ tới mã độc; không task nào khác trỏ tới `lrpjava`/`Precipitator`/`SilverCluster`; `SilverCluster.exe` không chạy |
| Tệp mã độc | Còn nguyên (agent không xoá, để giữ bằng chứng). Mã băm trùng mục 2: `infatica_agent.exe` `4F966328…`, `SilverCluster.exe` `43DDFF41…` (2 bản: `ProgramData\lrpjava`, `Roaming\Precipitator`), `lib_TSCommunication_sdk.dll` `9E08E9C1…` (2 bản) |
| Bằng chứng đã thu | `~/.local/share/tsuguard-forensics/20261126/` (700/600): XML của task, `tasklist /v`, `netstat -ano`, khoá Run, toàn bộ scheduled task, danh sách + sha256 của 35 tệp. **Lưu ý:** nằm trong WSL nên bản thân nó không đáng tin pháp y bằng bản chép ra USB chỉ đọc |
| PowerShell (mới, 26/11 23:10) | `C:\Windows\Microsoft.NET\assembly\GAC_MSIL\Microsoft.PowerShell.Commands.Utility\…\Microsoft.PowerShell.Commands.Utility.dll` **hỏng**: header MZ bị xoá về 0, ~49 % byte = 0, mtime 11/11/2026 13:29; các DLL GAC khác cùng ngày đều bình thường. Hậu quả: `Out-File`, `Get-Date`, `ConvertFrom-Json`, `Get-FileHash`... không chạy trong Windows PowerShell 5.1. Chưa rõ do hỏng ghi hay bị can thiệp; thêm một lý do phải cài lại (giai đoạn C). Bằng chứng: `gac-utility-dll-hong.txt` |

**Việc 👤 ngay (PowerShell "Run as administrator"):**

```powershell
schtasks /change /tn "\infatica" /disable
Get-Process infatica_agent -ErrorAction SilentlyContinue | Stop-Process -Force
```

Sau đó vẫn phải làm giai đoạn A-C bên dưới: dừng tiến trình không làm máy sạch (loader `lrpjava` có thể cài lại).

## 1. Đính chính so với báo cáo gốc

| Báo cáo gốc ghi | Thực tế đã xác minh | Hệ quả |
| --- | --- | --- |
| "Mã độc tồn tại từ tháng 08/2026" | Bị nhiễm từ **25/06/2026** (MSI "Primogenitureship" cài lúc 20:13; `lrpjava` lúc 20:14; Infatica ngày 26/06). Còn hoạt động **ít nhất đến 22/08** (`XPFix.exe` được thả 26/07) | Phải xoay vòng mọi bí mật đã dùng trên máy **từ 25/06**, không phải từ 08/2026 |
| Mã độc "đã dừng" | Lúc rà soát (19/11, 23:03), `infatica_agent.exe` **vẫn đang chạy**, scheduled task `\infatica` ở trạng thái Running | Máy vẫn đang bị dùng làm proxy, cách ly là việc gấp |
| Phát hiện 1: worktree `ubnd-wt-*` chứa token GitHub/GCP, "thu hồi ngay" | Các worktree dùng chung lịch sử với `ubnd`. Mọi phát hiện đều đã được rà từng mục trong `ubnd/.gitleaksignore` (phiếu AN1, 18/11). Chỉ có **một PAT thật** (4 ký tự đầu `0QVu`), đã gửi API thu hồi của GitHub ngày 18/11 (trả 202); còn lại là dữ liệu mẫu (JWT jwt.io, vector TOTP RFC, khóa GCP trong test) | Chỉ cần xác nhận trong GitHub Settings > Tokens rằng không còn token nào. Không có token mới bị lộ |
| `role.sql` "đang hoàn tất kiểm tra" | Mật khẩu (giá trị dev - đã che 14/12/2026, phiếu XK ở repo dự án UBND) là giá trị dev, trùng với `.env.example`; repo dự án UBND ở chế độ **PRIVATE** | Rủi ro thấp. Chỉ cần xác nhận máy chủ thật không dùng mật khẩu này |
| Dọn dẹp "đang triển khai, ~58.4 GB" | **Đã xong 83 GB** (137 thư mục build) + cache npm/npx/pip + 8 GB swap WSL bỏ lại | Còn một việc: bật sparse và compact VHDX (mục 4) |
| Không nhắc | Máy chạy WSL nên Windows đọc được toàn bộ `~` qua `\\wsl$`. **WSL cũng không sạch.** Mã độc có thể đã sửa `.git/hooks`, script `package.json`, `build.rs`, `~/.bashrc` | Không chép nguyên thư mục dự án sang máy mới (mục 3) |
| Không nhắc | Lịch sử Defender có các file `.exe` đội tên tài liệu "DANH SÁCH… THÔNG TIN CÔNG DÂN… C06" trên ổ `F:` (5/11 và 13/7) | Nếu dữ liệu cá nhân của công dân từng nằm trên máy này: báo đơn vị phụ trách và pháp chế để xác định nghĩa vụ thông báo theo Luật 91/2025/QH15 |

## 2. Giai đoạn A - Ngăn chặn (làm ngay hôm nay)

- [ ] Ngắt mạng máy (rút cáp, tắt Wi-Fi). Từ giờ chỉ thao tác tài khoản trên **thiết bị khác**.
- [ ] (Tùy chọn, nếu cần pháp y) Trước khi xóa máy, chép ra ổ USB riêng (chỉ đọc, không mở trên máy khác): thư mục
      `%APPDATA%\Precipitator`, `%APPDATA%\lrpjava`, `C:\ProgramData\lrpjava`, `C:\Program Files (x86)\Infatica`;
      xuất `schtasks /query /xml`, các khóa Run trong registry, Event Log (Security, System, Microsoft-Windows-Windows
      Defender/Operational). Mã băm đã ghi nhận:
      - `SilverCluster.exe` sha256 `43DDFF4132840A1FABB723B327EAC4D5B194827CE562FC862B361B7A95C60602`
      - `lib_TSCommunication_sdk.dll` sha256 `9E08E9C16BB2B5F02BF7C9122F0460EED720827BAE8E9C826DC6463C98AE4CA9`
      - `infatica_agent.exe` sha256 `4F966328F131988979EB1401E9EF512836B35E79502877E00566A261B58409CB`

## 3. Giai đoạn B - Xoay vòng bí mật (từ thiết bị sạch, ưu tiên từ trên xuống)

1. [ ] **Email chính + GitHub** (`tsumind-tsudev` - tên cũ `tsudev-tsudev`, các org `tsumind-org`, `xanuicam`, `dieuhanhcongviecxanuicam`): đổi
       mật khẩu, bật lại 2FA bằng passkey/khóa phần cứng, thu hồi mọi phiên, PAT, SSH key, ứng dụng OAuth/GitHub App
       lạ. Xem **audit log từ 25/06**: thành viên mới, deploy key, secret của Actions, webhook, ruleset bị sửa.
2. [ ] **Kiểm tính toàn vẹn các bản phát hành từ 25/06** của TsuFiles, Tsu Cwico, Tsu Swico, TsuDisk, Tsu Contact,
       TrafficMonitor: đối chiếu `SHA256SUMS` với artifact attestation do CI tạo; xem có release hay tag nào không do
       CI đẩy lên không.
3. [ ] **Khóa ký** (nguy cơ chuỗi cung ứng): sinh lại trên máy sạch rồi phát hành bản xoay khóa:
       - Khóa updater (`~/.tsudev-cwico/updater.key`). Các bản đã cài sẽ tin khóa cũ, nên cần kế hoạch chuyển khóa
         theo ADR.
       - GPG kho APT/RPM (`~/.tsudev-pkg-gpg`, `pkg.tsudev.com`).
       - Keystore Android `quansu-phat-hanh.jks`. Nếu dùng Play App Signing thì xin đặt lại upload key.
       - `~/.ssh/id_ed25519`, `~/.config/lotus-share-cli/identity.pem`.
4. [ ] **Hạ tầng**: Cloudflare (`~/.cloudflared/cert.pem`, API token, tunnel), Neon/Supabase (mật khẩu CSDL,
       service key), khóa GCP/Gemini, Vercel/Netlify nếu có, mọi giá trị trong các file `.env` đang có.
5. [ ] **Ứng dụng cá nhân và nhắn tin**: Zalo, Lark, Microsoft 365, mật khẩu đã lưu trong Cent Browser/Edge/Chrome,
       ngân hàng. Đăng xuất mọi thiết bị.
6. [ ] **Claude**: đăng xuất mọi phiên trên claude.ai, đăng nhập lại Claude Code trên máy mới.

## 4. Giai đoạn C - Làm lại máy

- [ ] Sao lưu **chỉ dữ liệu**, không sao lưu chương trình: mã nguồn lấy bằng `git clone` mới từ GitHub. Việc chưa
      push thì xuất bằng `git diff`/`git format-patch` rồi **đọc lại bằng mắt** trước khi áp. Không chép `.git/hooks`,
      `node_modules`, `.venv`, file `.exe`, `.ps1`, `.vbs`. Cẩn thận với `Startup\UBND-LocalServer.vbs`: tạo lại từ
      mã nguồn chứ không chép sang.
- [ ] Xóa trắng ổ và cài lại Windows từ ISO tải trực tiếp của Microsoft, kích hoạt bản quyền hợp lệ. **Không bao giờ
      dùng KMSPico hay crack nữa**, đây chính là gốc của sự cố.
- [ ] Cài lại WSL, bật ngay `wsl --manage Ubuntu --set-sparse true` (để VHDX tự co lại khi xóa dữ liệu).
- [ ] Rà lại CorelDRAW X7 và các phần mềm bản quyền khác: chỉ cài từ nguồn chính hãng.

## 5. Giai đoạn D - Phòng ngừa (đầu vào cho Tsu Guard)

- Ca hồi quy R1-R7 trong `PLAN.md` mục 1.
- Đặt lịch dọn build theo ngưỡng (S9) thay cho cron xóa mù.
- Bật secret scanning + push protection cho **mọi** repo, kể cả repo private nếu gói GitHub cho phép.
- Repo `ubnd-ttpvhcc-qr`: thêm vào `.gitignore` các mẫu `lighthouse.*/` và đường dẫn tuyệt đối Windows. Không viết
  lại lịch sử: profile bị commit không có cookie, mật khẩu hay autofill (đã kiểm 34 profile).
