# ADR-0011: Bản chạy trong WSL đi kèm gói Windows - không có gói/tệp Linux riêng

- **Trạng thái**: ĐÃ CHẤP NHẬN - theo ADR-0009 mục 2.4.1 bộ quy ước (v12.1.0, mẫu chung lấy từ ADR này qua phiếu KN1)
- **Ngày**: 02/12/2026
- **Người quyết định**: phiên `tsuguard` theo ủy quyền toàn phần của chủ dự án (02/12/2026: "tự chọn phương án chuyên nghiệp,
  hiện đại, tối ưu và tự thực hiện"); câu hỏi do phiên điều phối `tsumind-standards` nêu (phiếu UT1)
- **Liên quan**: ADR-0009 bộ quy ước (thứ tự Website → Windows; Linux tạm dừng), ADR-0008 bộ quy ước (mạng chỉ E1-E5),
  ADR-0003 (cầu nối WSL → toast Windows), ADR-0010 (cấm khoá ký/build phát hành trên máy), `docs/ARCHITECTURE.md` mục 6

## 1. Bối cảnh

Người dùng Windows làm việc trong WSL (đúng máy của chủ dự án: mọi dự án ở `~/projects` trong WSL, Git WSL). Cổng Git, hook
Claude Code, daemon theo dõi tệp phải chạy **bên trong** WSL thì mới bảo vệ được các dự án đó. ADR-0009 dừng phát hành Linux;
phiên điều phối xác định: phát triển + test phần WSL được tiếp tục, nhưng gói/tệp Linux đưa ra ngoài (`.deb`/`.rpm`, asset
`linux-*`, AppImage, kho APT) vẫn dừng tới khi chốt kênh phân phối bản WSL.

## 2. Các phương án

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| A. Asset `tsuguard-linux-x86_64` riêng trong Release + lệnh cài tay | Đơn giản | Là "phát hành Linux" (trái ADR-0009); hai kênh ký/cập nhật; người dùng tự `curl \| sh` - dạy thói quen xấu cho chính sản phẩm bảo mật |
| B. Gói `.deb`/APT trong WSL | Quen với người dùng Linux | Trái ADR-0009; cần kho APT + khoá ký riêng; không biết máy Windows nào cần |
| **C. Gói Windows mang sẵn binary Linux, `tsuguard.exe wsl install` đặt vào từng bản WSL** | Một kênh, một chữ ký, một bản kê cập nhật; đúng thứ tự ADR-0009 (chỉ phát hành Windows); không tải gì thêm (ADR-0008) | Gói to thêm ~6 MB; phải dựng `musl` tĩnh; phải xử lý nhiều bản WSL |

## 3. Quyết định: phương án C

1. **Dựng**: CI (không phải máy dev - ADR-0010) dựng `x86_64-unknown-linux-musl` tĩnh (không phụ thuộc glibc của bản WSL) cùng
   lúc với `tsuguard.exe` MSVC. Không đăng tệp Linux nào thành asset Release riêng.
2. **Đóng gói**: `.exe` cài theo người dùng, winget, Scoop mang `wsl/tsuguard` (ELF) + `wsl/SHA256` trong cùng gói đã ký
   Authenticode. Bản kê phiên bản (E1) chỉ có MỘT mục: Windows.
3. **Đặt vào WSL**: `tsuguard.exe wsl install [--distro TÊN]` (bộ cài hỏi, mặc định bản WSL mặc định):
   - Liệt kê bản WSL bằng `wsl.exe -l -q`; với mỗi bản được chọn, chép ELF qua `\\wsl.localhost\<bản>\home\<user>\.local\bin\tsuguard`
     (chỉ thư mục người dùng, KHÔNG sudo, KHÔNG `/usr`), kiểm sha256 sau khi chép, `chmod 755` qua `wsl.exe -d <bản> --`.
   - Rồi gọi `tsuguard install --git --claude` + đơn vị `systemd --user` TRONG bản WSL đó (cùng luật sao lưu + gỡ khôi phục
     đúng byte như ADR-0005). Shell S3/clipboard S6 vẫn chỉ bật khi người dùng đồng ý rõ (ADR-0009 repo).
   - Git trong WSL < 2.54 ⇒ không cài cổng Git, báo rõ lệnh nâng Git (như hiện nay), phần còn lại vẫn cài.
4. **Cập nhật**: updater Windows (E1/E2) tải gói mới ⇒ sau khi cài, tự `wsl sync` mọi bản WSL đã đăng ký (ghi danh sách ở
   `%LOCALAPPDATA%\TsuGuard\wsl.json`). Bản Linux không tự cập nhật, không có mạng.
5. **Gỡ**: `tsuguard.exe wsl uninstall` gọi `tsuguard uninstall` trong từng bản rồi xoá ELF; bộ gỡ Windows gọi lệnh này.
6. **Máy Linux thuần** (không WSL): vẫn tạm dừng theo ADR-0009 - không phân phối, chờ chủ dự án ấn định ngày.

## 4. Hệ quả

- P4b thêm: lệnh `wsl install|uninstall|sync` trên Windows, test với ≥ 2 bản WSL; P7 thêm: job CI musl + gói chứa ELF.
- `docs/THREAT_MODEL.md` (P4b): đường `\\wsl.localhost` - kiểm sha256 sau chép, không theo symlink trong thư mục đích, không
  ghi ngoài `~/.local/bin` và `~/.config`.
- Trong lúc chưa có bản Windows (chặng 1), máy chủ dự án dùng bản tự dựng cục bộ `cargo install --path crates/tsuguard-cli --locked`
  (bản dùng riêng, không phân phối, không ký - không phải "bản phát hành" theo ADR-0010).

## 5. Bổ sung khi làm (03/12/2026, P4b)

1. **Chép qua stdin của `wsl.exe`, không qua `\\wsl.localhost`** (thay câu "chép ELF qua `\\wsl.localhost\...`" ở mục 3.3): qua
   9P, Windows đi theo liên kết tượng trưng trong thư mục đích và không làm được thao tác nguyên tử/kiểm chủ sở hữu theo nghĩa Linux.
   Nay `wsl.exe --distribution <bản> --cd ~ --exec sh -c <kịch bản hằng> tsuguard-wsl <sha256>` nhận ELF trên stdin; kịch bản chạy dưới
   quyền người dùng WSL, từ chối `~/.local`/`~/.local/bin`/đích là liên kết hoặc không thuộc người dùng, ghi tệp tạm cùng thư mục, kiểm
   sha256 TRONG WSL rồi mới `chmod 755` + `mv`. Đáp ứng đúng yêu cầu mục 4 (kiểm sha256 sau chép, không theo symlink, chỉ ghi
   `~/.local/bin`) - THREAT_MODEL T-W5.
2. **Daemon**: thêm `tsuguard install --daemon` (unit `systemd --user`, cùng luật sao lưu/gỡ ADR-0005; unit đã có mà không có trong nhật
   ký ⇒ không ghi đè). Bản WSL không chạy systemd ⇒ không cài daemon, báo cách bật.
3. **Chỉ gỡ phần mình cài**: `tsuguard install --status --json` trước/sau ⇒ `wsl.json` ghi `components`; `wsl uninstall` chỉ gỡ các mục
   đó (cổng đã cài sẵn bằng bản khác giữ nguyên) và không xoá ELF khi gỡ trong WSL lỗi.
4. Mã thoát `wsl install`: 2 khi một mục chưa cài được (vd. Git < 2.54) dù phần còn lại đã cài - bộ cài P7 hiển thị dòng báo.
5. Kiểm thật 03/12/2026 bằng ELF glibc bản dev (`--elf`; dựng musl cần `musl-tools` ⇒ làm ở job CI P7 theo mục 3.1): Ubuntu-24.04
   (Git 2.43 ⇒ bỏ cổng Git, hook Claude + daemon cài, `sync` thay bản + khởi động lại daemon, gỡ khôi phục đúng từng byte) và Ubuntu
   (mục đã cài bằng `~/.cargo/bin` giữ nguyên, unit tự viết không bị ghi đè; gỡ chỉ xoá ELF, 3 tệp cấu hình khớp sha256 trước/sau).
