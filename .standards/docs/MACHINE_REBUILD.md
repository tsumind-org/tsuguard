# SỔ TAY DỰNG LẠI MÁY CHÍNH SAU MẤT Ổ - agent và chủ dự án TsuMIND (v1.6.0)

| Mục | Nội dung |
| --- | --- |
| **Phiên bản** | 1.6.0 (25/12/2026) |
| **Nguồn** | ADR-0042 mục 2.8; lần dựng lại thật 22/12/2026 sau sự cố SSD (LM-078..098, PC-053..060, KN-0069) |
| **Liên quan** | ADR-0040 (sao lưu LM), `SECURITY_BASELINE.md` 12.1, 12.9, 12.12, 12.13, `AGENT_PROTOCOL.md` 7.2 + 7.4, `PROJECTS_LAYOUT.md` |
| **Mục tiêu** | RTO <= 4 giờ; không mất nhánh/việc dở nào còn trong snapshot; không lộ bí mật; không xung đột với GitHub |

**Repo này công khai**: sổ tay chỉ ghi chỗ giữ chỗ `<IP-may-chinh>`, `<IP-may-sao-luu>`, `<mang-cap>`, `<cong-cap>`. Giá trị thật (địa chỉ, độ dài mật khẩu, số đo ổ)
giữ ở nơi riêng tư: `~/.ssh/config`, kho bí mật, sổ kiểm kê máy. `MUST NOT` điền giá trị thật vào tệp này.

Đọc hết một lượt trước khi làm. Mỗi bước có dòng **Xong khi**; chưa đạt thì không sang bước kế. Bước gắn 👤 do chủ dự án làm (agent soạn sẵn lệnh, không làm thay).

## 1. Thứ tự và phân vai

| # | Bước | Ai | Xong khi |
| --- | --- | --- | --- |
| 0 | Máy không boot: cứu hộ PXE + chẩn đoán ổ chỉ đọc (mục 10, 11) | 👤 + phiên LM | có số đo mốc; quyết định thay ổ/dùng tạm |
| 1 | Cài Windows (UEFI + GPT, mục 12), WSL2 Ubuntu (mục 14), đặt IP cáp LAN `<IP-may-chinh>` | 👤 | `ping <IP-may-sao-luu>` < 1 ms |
| 2 | BitLocker + cất khoá khôi phục ngoài máy (`SECURITY_BASELINE.md` 12.13 điểm 2) | 👤 | khoá có ở tài khoản Microsoft và giấy/kho bí mật |
| 3 | Nối lại kênh phiếu LM (mục 2) | agent + 👤 trên LM | `sftp tsumind-lm` liệt kê được `/phieu` |
| 4 | Cài `mo-trinh-duyet` (mục 20.1), rồi `gh auth login` hai tài khoản; active LUÔN là tài khoản vai trò `agent` (ADR-0005) | 👤 | `kiem-tai-khoan-may.sh` OK |
| 5 | Nạp bí mật vào kho (`tsu-kv dat-khoa`), gồm bó `saoluu-lm` | 👤 | `tsu-kv liet-ke --bo saoluu-lm` thấy 2 biến, đúng độ dài |
| 6 | Khôi phục snapshot cuối của máy cũ vào thư mục tạm (mục 3) | agent | `restic restore` xong, cỡ khớp `stats --mode restore-size` |
| 7 | Clone mọi repo từ GitHub, đối chiếu ref với kho gương LM (mục 4) | agent | khớp 100% ref |
| 8 | Đối chiếu snapshot với clone: cứu nhánh/việc dở (mục 5) | agent | mọi nhánh chưa gộp đã có `cuu/<ngay>-*` trên GitHub |
| 9 | Khôi phục phần ngoài git, giữ bố cục cũ (mục 6) | agent | hook, công cụ, đường dẫn cũ chạy được |
| 10 | Cài lại hook + mẫu quyền từ bộ quy ước (`cai-may.sh`, `ap-mau-quyen.py --ghi`) | 👤 | `cai-may.sh --kiem` không THIẾU/LỆCH |
| 10a | Khai nhãn máy: `git config --global tsumind.may dell\|lm\|vp` (ADR-0055) | agent | `kiem-mot-may.py` in đúng nhãn |
| 10b | Trình duyệt theo tài khoản (mục 20) | agent + 👤 đăng nhập | script in `KET QUA: du` |
| 10c | Rà app chạy trực tiếp và tường lửa mồ côi (mục 21) | agent + 👤 duyệt | truy vấn lại rỗng |
| 11 | Lượt sao lưu đầu + bật lịch (mục 7) | agent | `trang-thai-sao-luu --ngan` mã 0, LM biên nhận snapshot |
| 12 | Gỡ đường vào dựng lúc cứu máy (mục 8) | agent + 👤 UAC | 3 lệnh kiểm đạt |
| 13 | Xoá thư mục khôi phục tạm (chứa bản sao `.env`), phiếu "HOÀN TẤT" đối chiếu đủ bảng việc | agent | không còn thư mục tạm; LM biên nhận đóng |

Trong lúc vẫn chạy trên ổ cũ/tạm: tối đa 2 phiên agent, không build nặng, không cài SDK/`node_modules` (ADR-0042 2.3).

## 2. Kênh phiếu LM (LK-0001)

1. Agent tạo khoá mới `ssh-keygen -t ed25519 -f ~/.ssh/id_ed25519_lm`, đưa **vân tay** (không đưa khoá riêng) cho chủ dự án.
2. 👤 Trên LM: chạy script cấp khoá bằng `sudo` (thêm `from=<IP-may-chinh>`, chỉ SFTP chroot `/phieu`); sau khi kênh mới chạy thì chạy lại với `--go-cu` gỡ khoá cũ.
3. `~/.ssh/config`: `Host tsumind-lm`, `HostName <IP-may-sao-luu>` (script `trang-thai-sao-luu.sh` lấy địa chỉ LM từ đây), `HostKeyAlias`, `IdentitiesOnly yes`, `UserKnownHostsFile ~/.ssh/known_hosts_lm`, `StrictHostKeyChecking yes`.
   Vân tay khoá host LM phải được LM xác nhận qua phiếu trước khi ghim.
4. Đăng phiếu nguyên tử: `put .<ten>.tmp` → `chmod 644 .<ten>.tmp` → `rename`. **`sftp put` giữ quyền tệp nguồn**: tệp 600 cục bộ lên kênh vẫn 600 và lượt tự động
   LM không đọc được. Tệp trạng thái (`SAOLUU_DELL.md`) cũng vậy.
5. Bộ canh phiếu: timer `tsumind-canh-phieu-lm` (5 phút) báo Windows khi có phiếu LM mới.

## 3. Khôi phục snapshot

1. Restic: tải bản phát hành, đối chiếu `SHA256SUMS` trước khi chạy. Thiếu `bunzip2` thì giải nén bằng module `bz2` của Python.
2. Hai mật khẩu khác nhau, **đừng nhầm**: mật khẩu kho restic (`RESTIC_PASSWORD`) và mật khẩu htpasswd của rest-server (`REST_PASSWORD`).
   Script nhập tay phải nêu tên mục + độ dài mong đợi (lấy từ kho bí mật, không ghi vào tài liệu) và báo riêng: `401` = sai htpasswd; "wrong password or no key found" = sai mật khẩu kho; hai giá trị trùng nhau = dán nhầm.
3. Đo trước: `restic stats --mode restore-size <id>`; đặt trần (ví dụ 40 GB). Khôi phục vào `~/khoi-phuc/<id>`, loại `node_modules`, `target`, `build`, `.dart_tool`,
   `.gradle`, `.cache`, `.venv`, `__pycache__`.
4. Thư mục khôi phục có thể chứa thư mục chỉ-đọc: xoá bằng `chmod -R u+w` rồi `rm -r`.

## 4. Clone và đối chiếu GitHub

1. Liệt kê repo của mọi org/tài khoản vai trò `agent`; bỏ fork cửa hàng (winget-pkgs), repo rỗng, repo lưu trữ, repo ngoài phạm vi vai trò.
2. Clone vào `~/projects/<owner>/<repo>` (`PROJECTS_LAYOUT.md`, ADR-0049). Nơi nào của máy còn trỏ đường dẫn cũ thì tạo symlink tương thích có hạn 30 ngày và sửa trong hạn đó.
3. Xuất `git ls-remote` mọi repo ra TSV, gửi LM qua phiếu; LM so với kho gương. Đạt khi khớp 100% repo và ref.

## 5. Đối chiếu snapshot với clone (không mất việc dở)

1. Với mỗi repo trong snapshot: nhánh cục bộ không có trên GitHub ⇒ kiểm `gh pr list --head <nhanh> --state merged`. Có PR đã gộp ⇒ bỏ qua.
   Không có ⇒ đẩy thành `cuu/<YYYYMMDD>-<nhanh>`.
2. Cây làm việc bẩn/stash ⇒ commit trên nhánh tạm, đẩy `cuu/<YYYYMMDD>-wip-<repo>`. Quét `gitleaks` trước mọi lần đẩy; không đẩy `main`, không ép.
3. Dòng ` D` hàng loạt thường là nhiễu do thư mục bị loại khỏi sao lưu (`dist/`, bản build) - đối chiếu `loai-tru.txt` trước khi coi là mất.
4. Tệp chưa theo dõi (phiếu, ghi chú) chép vào clone **không ghi đè** (`cp --update=none`).
5. Repo tài khoản agent không đẩy được (UBND, khách, lưu trữ): chép nguyên trạng, báo chủ dự án.
6. Kiểm: `git ls-remote` thấy đủ nhánh `cuu/*`; ghi bảng từng repo vào thư mục nhật ký khôi phục (không chứa bí mật).

## 6. Phần ngoài git

- Khôi phục không ghi đè: `~/.local/bin`, `~/.local/share/tsumind`, `~/.config/tsumind` (chép, **không đọc**), `~/.ssh`, `~/tsumind-lien-may`, `~/agent-kb`,
  bộ nhớ dự án của Claude, `~/.claude/CLAUDE.md`, Desktop/Documents.
- **Không** khôi phục `~/.claude/settings.json`, `~/.claude/hooks`, tệp đăng nhập: cài lại từ bộ quy ước (bước 10) để không mang cấu hình quyền cũ/lệch.
- Symlink công cụ gãy (trỏ vào đường dẫn cũ): xoá link rồi cài lại; công cụ bị cấm chạy (ví dụ `git filter-repo`) thì không cài lại.
- Lịch sử phiên agent (vài GB) để lại trong snapshot: không chép về ổ đang yếu.

## 7. Sao lưu chạy lại

1. Lượt đầu: `backup $HOME` với hostname cũ, thẻ `cai-lai-<ngay>`, loại thư mục khôi phục tạm.
2. Ghi lại tệp mốc mà script đọc (`trang-thai-hang-ngay/dat-cuoi`, `snapshot-moi-nhat`) theo snapshot mới - mốc cũ làm timer báo trượt nhầm.
3. Ghi `SAOLUU_DELL.md` (kèm dòng SMART, `chmod 644` trên kênh). Bật `tsumind-saoluu-lm.timer`; bí mật lấy qua `tsu-kv chay saoluu-lm -- ...` (không `bws` trực tiếp).
4. Đạt khi `trang-thai-sao-luu --ngan` mã 0 và LM thấy `POST /maychinh/snapshots/<id>` trong nhật ký rest-server.

## 8. Gỡ đường vào dựng lúc cứu máy

Lúc cứu máy (PXE, SystemRescue) có thể đã bật `sshd` Windows, thêm khoá, mở tường lửa - trái nguyên tắc một chiều LK-0001. WSL không có quyền admin Windows:
gom vào **một** script PowerShell, gọi `Start-Process -Verb RunAs -Wait`, 👤 bấm Yes ở UAC một lần, script ghi kết quả ra tệp để agent đọc. UAC bị huỷ thì không gọi lặp - hỏi lại chủ dự án.

Kiểm: `Get-Service sshd` = Stopped/Disabled; `Get-NetFirewallRule -Name OpenSSH-Server-In-TCP` Enabled = False; tệp `administrators_authorized_keys` không còn khoá cứu hộ;
`Get-NetTCPConnection -LocalPort 22 -State Listen` rỗng. Xoá tệp tạm cứu hộ (lưu một bản vào nhật ký khôi phục trước).

## 9. Bẫy của môi trường agent (đã gặp)

- Hook Zero Secret Exposure chặn `printenv`/`compgen -e`: kiểm biến bằng `[ -n "$X" ] && echo "co, dai ${#X}"`.
- Hook quyền chặn lệnh Bash chứa hai dấu sao liền nhau (in đậm markdown trong heredoc) vì giống glob: ghi tệp bằng công cụ ghi tệp thay vì heredoc.
- `sed` trên dòng có tên tệp khoá có thể bị chặn nhầm: sửa bằng công cụ sửa tệp.
- Phiếu: "XONG" theo tiêu chí của **phiếu giao** (bên nhận đọc/kiểm được), không theo việc mình đã ghi; phiếu "HOÀN TẤT" đối chiếu lại đủ bảng việc. Bộ xử lý LM chặn ở vòng 6:
  phần còn lại mở chủ đề mới vòng 1.
- Hook quyền còn báo nhầm `[...]` trong biểu thức `jq` và heredoc chỉ đọc có nhắc đường dẫn `~/.claude/...`: viết `map(...)` thay chỉ mục, ghi tệp bằng công cụ ghi tệp.
- Bộ kiểm tự động chặn script tự trích mật khẩu Wi-Fi hay tự bật `sshd` (coi là làm yếu giám sát): phần đó chủ dự án tự dán, `MUST NOT` tìm đường vòng (`SECURITY_BASELINE.md` 12.9).
- Bộ lọc `--jq` có `[.a,.b]` cũng bị hiểu là mẫu đường dẫn: dùng `--json` không kèm bộ lọc đó. Nội dung PR nhắc lệnh cấu hình quyền: soạn bằng công cụ ghi tệp
  rồi truyền `--body-file`.
- `powershell.exe -Command -` đọc từ stdin: khối nhiều dòng (`foreach`, `function`) cần dòng trống ở cuối, thiếu thì khối bị bỏ qua mà không báo lỗi. Script nhiều dấu
  nháy thì đưa qua stdin hoặc tệp; tệp `.ps1` có tiếng Việt lưu UTF-8 có BOM và đặt `[Console]::OutputEncoding=[Text.Encoding]::UTF8`.
- Gọi lệnh Windows khi đang đứng ở `/mnt/c` để tránh cảnh báo đường dẫn UNC. Lỗi `UtilAcceptVsock ... accept4 failed 110` là lỗi tạm: chạy lại một lần với `timeout`.

## 10. Cứu hộ máy không boot được: PXE từ LM qua cáp trực tiếp (trước bước 1)

Chỉ dùng để **đọc** ổ và chẩn đoán; phiên có người trên LM làm, chủ dự án gõ `sudo`.

1. LM: `<cong-cap>` đặt `<IP-may-sao-luu>`; `dnsmasq` (DHCP một dải nhỏ trong `<mang-cap>` + TFTP, chạy `-u <người dùng>`); iPXE `undionly.kpxe` (Legacy) và `ipxe.efi` (UEFI);
   SystemRescue qua HTTP (`archiso_http_srv`, tệp `sysrescuecfg` YAML mang `authorized_keys`), kiểm SHA-512 của ISO. `ufw` chỉ mở trên cổng cáp, đóng khi xong.
2. Bẫy: iPXE `initrd <url> <tên>` bọc initrd vào cpio ⇒ kernel panic `unknown-block(0,0)`; đúng là `initrd --name <tên> <url>`.
3. Bẫy: `PXE-E51` = máy hỏi DHCP trước khi `dnsmasq` chạy - bật máy chủ trước rồi mới F12 → Onboard NIC.
4. Bẫy: khoá host SystemRescue đổi mỗi lần boot ⇒ `ssh-keygen -R <ip>` là bình thường, chỉ chấp nhận trên cáp trực tiếp.
5. Bẫy: `sudo` từ lệnh `!` của Claude Code không có TTY ⇒ `SUDO_ASKPASS=<script hộp thoại> sudo -A ...`; chủ dự án vẫn tự gõ mật khẩu.
6. **Gỡ khi xong** (LK-0001 một chiều): xoá khoá cứu hộ ở **cả hai** phía, tắt dịch vụ mở tạm, kiểm từ phía bên kia rằng cổng đã đóng (mục 8).

## 11. Chẩn đoán ổ trước khi quyết định

1. Chỉ đọc trước: SMART đủ trường (`Percentage Used`, lỗi thiết bị, UNC, tổng ghi), quét đọc toàn ổ ⇒ quyết định ⇒ mới ghi.
2. TRIM "deterministic zeroed" và đọc toàn số 0 ⇒ phần mềm không cứu được (chỉ phòng lab). Không tin `SMART PASSED`.
3. Ghi số đo làm **mốc** trong sổ kiểm kê máy (riêng tư) để tác vụ SMART hằng ngày so về sau (`SECURITY_BASELINE.md` 12.13 điểm 1).

## 12. Cài lại Windows

1. UEFI + GPT; tài khoản cục bộ; giao diện tiếng Anh, chỉ định dạng ngày giờ Việt Nam.
2. Bẫy `autounattend.xml`: chốt ổ theo chỉ số ("Disk 0") có thể trúng USB cài đặt (ở UEFI, USB là Disk 0). Lọc theo bus (không USB) + dung lượng, hoặc cài tay.

## 13. Điều khiển Windows tạm thời từ LM (chỉ trong lúc dựng lại)

1. OpenSSH Server + `C:\ProgramData\ssh\administrators_authorized_keys` (chú thích khoá rõ, ví dụ `pxe-dell`); luật tường lửa giới hạn `-RemoteAddress <mang-cap>`.
2. Bẫy: sau mỗi lần khởi động lại, hồ sơ mạng cáp về Public ⇒ cổng 22 bị chặn: `Set-NetConnectionProfile -NetworkCategory Private` +
   `Set-NetFirewallRule -Name OpenSSH-Server-In-TCP -Profile Any`.
3. Bẫy: shell mặc định là `cmd`, trích dẫn lồng vỡ ⇒ gửi PowerShell bằng `-EncodedCommand` (base64 UTF-16LE); vào WSL bằng `wsl -- bash -c "echo <base64> | base64 -d | bash"`.
4. Xong dựng lại ⇒ gỡ theo mục 8 (bước 12), có 3 lệnh kiểm. Lần 22/12 bước này bị bỏ sót tới khi LM nhắc (LM-082 M1).

## 14. Dựng WSL cho agent (thứ tự đã chạy được)

1. `wsl --install -d Ubuntu`, khởi động lại; bật systemd; `loginctl enable-linger`.
2. `%UserProfile%\.wslconfig` (máy 16 GB, 2 nhân 4 luồng): `memory=9GB`, `processors=3`, `vmIdleTimeout=-1`, `[general] instanceIdleTimeout=-1`;
   `wsl --shutdown` mới có hiệu lực (chủ dự án chạy - agent không tắt WSL của chính mình); kiểm `nproc`.
3. Windows: `LongPathsEnabled=1`, `git config --global core.longpaths true`; Windows Terminal mặc định Ubuntu; `%USERPROFILE%\.local\bin` vào PATH.
4. Clone `tsumind-standards` → `scripts/terminal/cai-may.sh` (👤, ghi vào thư mục hook) → `test-tmux.sh`, `test-nang.sh` (máy có swap phải 9/9 - LM-079).
5. Gộp `settings.json` theo `scripts/agent-hooks/README.md` + `ap-mau-quyen.py --ghi`: 👤 chạy (12.9); agent chỉ soạn script và chạy `--kiem`.
6. Cài `mo-trinh-duyet` trước (mục 20.1), rồi `gh auth login` từng tài khoản trong `tai-khoan-may.tsv`, đặt active đúng vai ⇒ `kiem-tai-khoan-may.sh` OK. Bẫy: đăng nhập nhầm tài khoản `ngoai-pham-vi` trước.
7. VHDX mới tạo KHÔNG sparse: giữ nguyên, chỉ xét `--set-sparse` theo ADR-0039 (khi đã có bản sao đầy đủ ở máy khác).

## 15. Kênh phiếu: tranh số và đánh thức

1. Vòng tự động LM (`claude -p`) và phiên có người cùng trả lời một phiếu ⇒ trùng phiếu, **tranh số** (LM-091 bị dùng hai lần). Tính số ngay trước khi đăng,
   dừng nếu số đã có; phiên có người chỉ trả lời việc cần quyền/quyết định (KN-0030).
2. Thông báo phiếu mới trên Windows **không đánh thức** agent máy chính (chuỗi đứng 03:33-06:39 ngày 22/12). Sau mỗi phiếu LM giao việc, chủ dự án nhắn phiên máy
   chính một câu nếu không có phiên nào đang nghe. Phiên đang mở tự nghe theo [ADR-0048](adr/0048-lam-viec-tren-nhieu-may-va-kenh-phieu-thoi-gian-thuc.md) mục 2.2.
3. Dựng lại máy thì đánh dấu phiếu đã đọc trên kênh **trước** khi bật bộ nghe: danh sách trống làm mọi phiếu cũ hiện là phiếu mới, phiếu mới thật bị chìm (22-23/12/2026).
4. Lượt tự động của LM phải nhận ra **mọi** câu báo hết hạn mức (`session limit`, `usage limit`, `5-hour limit`, `weekly limit`) để tự tạm dừng. Sót một câu thì nó thử lại
   vô ích tới ngưỡng rồi im, bên kia chỉ thấy phiếu không được trả lời (LM-105, 23/12/2026). Thử bằng đúng câu trong nhật ký.
5. Số đo sau khi hai bên cùng nghe (PC-066, LM-106): gửi phiếu tới lúc nhận trả lời 24 giây, gồm thời gian agent đọc và viết.

## 16. Kho gương LM phủ đủ

1. Danh sách chủ trong `tsu-kho-guong` = mọi tài khoản/org trong `tai-khoan-may.tsv` có vai trong phạm vi (thiếu `tsumind-tsudev` ⇒ `sumy-wedding` không được gương tới 22/12).
2. Số repo gương = `gh repo list <chủ>`, kể cả repo tên bắt đầu bằng dấu chấm (`.github`): glob mặc định bỏ sót. Kiểm định kỳ trên LM.
3. **Gương trượt phải kêu.** 22/12/2026 gương lỡ cả hai lượt 12:30 và 21:00 mà không ai biết (LM-098): cron đổ đầu ra vào `/dev/null`, token `gh` trên LM
   hết hiệu lực, LM đang ngủ. Bắt buộc: (a) `tsu-kho-guong` khi `gh api user` hỏng thì ghi nhật ký, `notify-send -u critical` và đặt phiếu `LM-000_*` vào hộp thư
   rồi mới thoát mã 2; (b) bộ canh báo khi không có nhật ký gương mới trong 26 giờ (cùng ngưỡng `canh-26-gio.sh`).
4. **Lịch chạy bằng timer systemd `Persistent=true`, không dùng cron**: cron không chạy bù lượt lỡ khi máy ngủ hoặc tắt. Mẫu (timer người dùng, cần `Linger=yes`):

   ```ini
   # ~/.config/systemd/user/tsu-kho-guong.timer
   [Timer]
   OnCalendar=*-*-* 12:30:00
   OnCalendar=*-*-* 21:00:00
   Persistent=true
   RandomizedDelaySec=2min
   ```

   Service đi kèm: `Type=oneshot`, `Nice=19`, `IOSchedulingClass=idle` (LM chạy HDD 5400 rpm). Kiểm: `systemctl --user list-timers tsu-kho-guong.timer`,
   `systemctl --user start tsu-kho-guong.service` rồi `Result=success`.
5. Token `gh` trên LM có hạn và có thể bị thu hồi: `gh auth status` nằm trong phép kiểm định kỳ của LM; đăng nhập lại là việc 👤 (`gh auth login --web`).
6. Repo đổi chủ để lại bản gương tên cũ (ví dụ `nguyentrangtinhsu/tsutmylink` và `TsuTmyLINK/tsutmylink`): khi đếm nhánh `cuu/*` hay ref, gộp theo repo đích để khỏi đếm hai lần.

## 17. Máy LM là máy chủ sao lưu: không được tự ngủ

1. 22/12/2026 LM ngủ (suspend S3) 14 giờ 23 phút (08:50-23:14). Trong thời gian đó rest-server không nhận kết nối, gương lỡ lượt; lượt sao lưu máy chính 23:35
   chỉ ĐẠT vì LM vừa thức. Dấu vết: `journalctl | grep -E "systemd-sleep|slept"` (`tailscaled: time jump detected (slept 14h23m40s)`), `uptime -s` không đổi
   (ngủ không phải khởi động lại).
2. Cấu hình bắt buộc khi cắm điện: không ngủ khi rảnh; đóng nắp = chỉ tắt màn hình. Khi chạy pin vẫn cho ngủ (bảo vệ pin lúc mất điện).
3. Bẫy: đọc đúng trình quản lý nguồn đang chạy. LM chạy **XFCE** (`xfce4-power-manager`), schema `gsettings` của GNOME/Cinnamon vẫn tồn tại nhưng không có
   tác dụng - đọc nó sẽ kết luận sai. Xác định bằng `ps -eo comm | grep -E "xfce4-power|csd-power|gsd-power"`, rồi:

   ```bash
   xfconf-query -c xfce4-power-manager -p /xfce4-power-manager/lid-action-on-ac -s 0     # 0 = chỉ tắt màn hình
   xfconf-query -c xfce4-power-manager -p /xfce4-power-manager/inactivity-on-ac          # thuộc tính vắng hoặc <= 14 = không bao giờ ngủ
   systemd-inhibit --list | grep handle-lid-switch                                       # xfce4-power-manager giữ quyền nắp máy
   ```

4. Phép kiểm định kỳ của LM: không có dòng `systemd-sleep` mới khi đang cắm điện (`cat /sys/class/power_supply/AC*/online` = 1).

## 18. Toolchain và cấu hình máy sau bước 13 (KN-0071)

Máy và repo đã về chưa có nghĩa là dự án chạy được. Làm đủ các điểm dưới rồi chạy `scripts/kiem-may.sh`. **Xong khi** script báo 0 mục THIẾU và các điểm nó
không kiểm được (5, 7) đạt dòng Xong khi riêng.

1. **DNS cố định**: `/etc/wsl.conf` đặt `[network] generateResolvConf = false`; `/etc/resolv.conf` là tệp thật (không phải symlink) với `1.1.1.1`, `8.8.8.8`.
   DNS mặc định của WSL thuộc dải riêng, tường lửa chặn dải riêng của runner làm hỏng phân giải tên mà không báo gì ngoài `Resource temporarily unavailable`.
   **Xong khi** `sudo runuser -u <tài khoản dịch vụ> -- getent hosts api.github.com` ra địa chỉ.
2. **Gói apt so với máy cũ** trước khi bật dịch vụ: `kiem-may.sh --apt-luu <danh sách apt-manual đã lưu>`. Công cụ mà dịch vụ hệ thống (runner, timer) gọi
   `MUST` ở `/usr/bin`: dịch vụ chạy `ProtectHome=yes` không thấy `~/.local/bin` (thiếu `gh` ⇒ CI đỏ mã 127). **Xong khi** script không báo gói vắng.
3. **apt có thể chưa xong dù màn hình đã ngừng in**: **Xong khi** `pgrep -x apt-get` rỗng và `/var/log/apt/history.log` có `End-Date` mới. Không dùng
   `kill -0 <pid>` với tiến trình của root: người dùng thường nhận lỗi quyền nên vòng chờ thoát sớm.
4. **Node**: bản Windows lọt vào PATH (`/mnt/c/...`) gây `node: not found`. Cài bản di động `~/.local/opt/node-v<bản>-linux-x64`, đối chiếu `SHASUMS256.txt`, symlink
   vào `~/.local/bin`. Bản dùng theo `docs/toolchains.json`; repo cần bản khác thì đặt song song. **Xong khi** `command -v node npm` không nằm dưới `/mnt/`.
5. **Playwright trên Ubuntu 26.04**: `PLAYWRIGHT_HOST_PLATFORM_OVERRIDE=ubuntu24.04-x64 npx playwright install chromium-headless-shell`, cài apt `libnss3 libnspr4
   libasound2t64`. **Xong khi** `ldd <tệp chạy của trình duyệt> | grep 'not found'` rỗng.
6. **Danh tính và ký commit đặt toàn cục** (ADR-0032): clone mới làm mất cấu hình git riêng của repo. `user.*`, `gpg.format ssh`, `user.signingkey`,
   `commit.gpgsign true`, `gpg.ssh.allowedSignersFile` nằm trong `~/.gitconfig`; repo `MUST NOT` đặt `user.*` riêng. **Xong khi** commit thử có `git log --format=%G?` = `G`.
7. **Bước cần sudo**: agent gom vào một script kèm tệp nhật ký không chứa bí mật, đưa 👤 lệnh với **đường dẫn tuyệt đối** để chạy ở tab Ubuntu riêng. Mã đăng ký
   runner lấy bằng `gh api` rồi đưa thẳng qua ống dẫn, không in ra. **Xong khi** agent đọc được nhật ký và mã thoát 0.
8. **Thư mục tạm của phiên** (KN-0073): `python3 -I scripts/thu-muc-tam.py --cai`, rồi mở terminal mới. **Xong khi** `--kiem` thoát 0 và không ghi "phiên này mở trước khi đặt".

## 19. Máy Windows thứ ba ở nơi làm việc

1. Làm trong WSL2, mã nguồn ở `~/projects` của WSL; `MUST NOT` đặt ở `/mnt/c` (phân biệt hoa thường, quyền tệp, CRLF).
2. Dựng theo mục 5 và 18. Token `gh` và khoá SSH ký commit tạo mới tại máy, không chép từ máy khác (ADR-0048 mục 2.1 điểm 7).
3. Cấu hình git chung cho mọi máy trong WSL và LM:

   ```bash
   git config --global fetch.prune true
   git config --global rerere.enabled true
   git config --global pull.ff only
   git config --global core.autocrlf input
   ```

   Git trên Windows đặt thêm `core.autocrlf false`, `core.longpaths true`. Giữ `pull.ff only` thay vì `pull.rebase true`: rebase nhánh đã đẩy dẫn tới đẩy ép, là việc bị cấm.
   **Xong khi** `git config --global --get-regexp '^(fetch|rerere|pull|core)'` ra đủ các giá trị trên.

## 20. Trình duyệt theo tài khoản (HD-0260, HD-0262)

Mỗi tài khoản một hồ sơ, một shortcut, một biểu tượng, một nút taskbar. Danh sách hồ sơ và ảnh đại diện chỉ ở kho riêng tư `agent-kb`, thư mục `_global/trinh-duyet/`.
`MUST NOT` chép `danh-sach.json`, thư mục `anh/`, email hay tên hồ sơ cá nhân vào repo này.

1. Hỏi chủ dự án máy này cần hồ sơ nào, rồi thêm tên máy vào mục `may` của `danh-sach.json`. Không tự chép danh sách của máy khác.
2. Cài Firefox Developer Edition nếu danh sách có hồ sơ Firefox.
3. Chạy từ gốc repo này, trong WSL:

   ```bash
   ds=~/projects/tsumind-org/agent-kb/_global/trinh-duyet/danh-sach.json   # sửa theo chỗ clone agent-kb trên máy
   powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$(wslpath -w scripts/trinh-duyet-may.ps1)" -DanhSach "$(wslpath -w "$ds")" -Cai
   ```

   👤 bấm Yes khi Windows hỏi quyền. Script nhắc đóng Edge thì đóng rồi chạy lại; chạy lại không tạo trùng.
4. 👤 Đăng nhập từng trình duyệt; trong mỗi Edge mở `edge://settings/startHomeNTP` chọn mở thẻ phiên trước; ghim shortcut vào taskbar. `MUST NOT` chép cookie hay mật khẩu từ máy khác.
5. Chạy lại không có `-Cai`. **Xong khi** in `KET QUA: du` (mã 0).

Quy tắc biểu tượng:

- Mỗi hồ sơ một hình riêng: ảnh đại diện của tài khoản hoặc logo dự án; chưa có ảnh thì một ký hiệu Segoe MDL2 (`bieu_tuong`, mã hex 4 ký tự).
- Kèm khung màu riêng (`mau`) và 2 chữ viết tắt (`chu`). `MUST NOT` gắn logo trình duyệt vào biểu tượng.
- Hai hồ sơ không dùng hình hay màu gần giống nhau; xem thử ở cỡ 48 px và 24 px trước khi chốt. Script chỉ bắt được trùng hẳn.
- Ảnh tài khoản Google lấy từ bộ nhớ đệm thì phải đối chiếu đúng chủ; chỉ đọc tệp ảnh, không đọc cookie hay phiên đăng nhập.

Bẫy: không tách hồ sơ bằng `--user-data-dir` (`SECURITY_BASELINE.md` mục 12.14); mã taskbar của Firefox phụ thuộc đường dẫn hồ sơ nên script đọc trên từng máy.
**Chưa thử** việc tạo hồ sơ Edge trên máy chưa từng có hồ sơ: lần dựng máy kế tiếp ghi kết quả vào đây.

### 20.1. Liên kết đăng nhập: không tự mở trình duyệt (HD-0270)

Windows chỉ có một trình duyệt mặc định, nên lệnh đăng nhập tự mở trình duyệt dễ vào nhầm tài khoản. Mỗi máy WSL cài một lần, trước lần `gh auth login` đầu tiên. Máy mới chưa có
bộ quy ước thì clone trước: `git clone https://github.com/tsumind-org/tsumind-standards ~/projects/tsumind-org/tsumind-standards` (repo công khai, không cần đăng nhập). Chạy từ gốc repo:

```bash
install -Dm755 scripts/mo-trinh-duyet ~/.local/bin/mo-trinh-duyet
echo 'export BROWSER="$HOME/.local/bin/mo-trinh-duyet"  # chỉ hiện và chép liên kết đăng nhập' >> ~/.bashrc
```

- Lệnh đăng nhập sẽ hiện liên kết và chép vào clipboard. Terminal và tmux đang mở phải mở lại mới có hiệu lực.
- `MUST NOT` dùng `explorer.exe` làm `BROWSER` hay để mở liên kết: địa chỉ có `?` làm nó mở thư mục Documents. Mở **tệp** bằng `explorer.exe` thì không sao.
- Khi hướng dẫn chủ dự án đăng nhập, agent ghi rõ dán liên kết vào trình duyệt nào.
- Chỉ dán liên kết do lệnh mình vừa chạy in ra, xem tên miền trước khi đăng nhập. `MUST NOT` gửi liên kết đăng nhập đang dở cho ai.
- Giới hạn: công cụ tự gọi PowerShell để mở trình duyệt thì vẫn mở trình duyệt mặc định.

## 21. App chạy trực tiếp và tường lửa mồ côi (KN-0075)

Sau khi cài lại Windows hoặc nhận máy cũ: rà app chạy trực tiếp, thư mục dữ liệu và quy tắc tường lửa trỏ tới tệp không còn, theo `DISK_AND_WSL_SAFETY.md` mục 8.
Chỉ liệt kê; chủ dự án duyệt từng tên rồi mới gỡ. **Xong khi** truy vấn lại không còn mục đã duyệt gỡ.

## Lịch sử

| Phiên bản | Ngày | Thay đổi |
| --- | --- | --- |
| 1.6.0 | 25/12/2026 | Mục 20.1 liên kết đăng nhập không tự mở trình duyệt (HD-0270); mục 9 thêm bẫy gọi Windows từ WSL (KN-0078) |
| 1.5.0 | 25/12/2026 | Bước 10a-10c; mục 20 trình duyệt theo tài khoản (HD-0260, HD-0262); mục 21 app chạy trực tiếp và tường lửa mồ côi (KN-0075) |
| 1.4.1 | 24/12/2026 | Mục 18 điểm 8 thư mục tạm của phiên (KN-0073) |
| 1.4.0 | 23/12/2026 | Mục 15 điểm 3, mục 19 máy Windows thứ ba và cấu hình git chung (ADR-0048, LM-099, LM-100) |
| 1.3.0 | 23/12/2026 | Mục 18 toolchain và cấu hình máy, script `kiem-may.sh` (KN-0071 từ ubnd) |
| 1.2.1 | 23/12/2026 | Thay địa chỉ mạng, độ dài mật khẩu, số đo ổ bằng chỗ giữ chỗ vì repo công khai (đề nghị của tsumind) |
| 1.2.0 | 23/12/2026 | Mục 16 điểm 3-6 (gương trượt phải kêu, timer `Persistent=true`, token `gh`, repo đổi chủ) và mục 17 (LM không được tự ngủ) từ LM-098 |
| 1.1.0 | 22/12/2026 | Mục 10-16 từ phiếu LM-097 (phần làm trên LM): cứu hộ PXE, chẩn đoán ổ, cài Windows, điều khiển tạm, dựng WSL, tranh số phiếu, kho gương phủ đủ |
| 1.0.0 | 22/12/2026 | Tạo mới từ lần dựng lại máy chính 22/12/2026 (ADR-0042 mục 2.8, KN-0069) |
