# Quyền riêng tư của Tsu Guard

**Phiên bản văn bản: 7** (27/12/2026; v1 02/12, v2 thêm S7, S9, mốc tư thế máy S8, báo cáo kiểm định kỳ; v3 thêm S4/S7 ổ ngoài +
mục lục tệp nén, S7 worktree phụ, S1 tệp toàn byte 0 - Phase PD; v4 thêm đường mạng kiểm phiên bản/tải cập nhật - ADR-0013; v5 công bố kết nối của WebView2 khi mở cửa sổ khay - ADR-0014; v6 thêm xuất dữ liệu ra tệp `.tsubak` - ADR-0015; 04/12/2026 chỉ đổi đường dẫn ở mục 3 theo chuẩn vị trí cài đặt, 10/12/2026 chuyển thư mục tạm S5 sang bộ đệm, 23/12/2026 đổi đích "Tải thủ công" sang guard.tsumind.com; không đọc/giữ thêm dữ liệu ⇒ giữ số 6 theo `consent.rs`; v7 hook Claude Code đọc thêm đầu ra công cụ, thêm thư mục `agent-feed/` - ADR-0018). Số này phải khớp `PRIVACY_VERSION` trong
`crates/tsuguard-agent/src/consent.rs`. Đổi nội dung mục 2-4 thì tăng số này: mọi đồng ý cũ tự hết hiệu lực, người dùng
phải đọc lại và đồng ý lại.

## 1. Tóm tắt

- Tsu Guard chạy **hoàn toàn trên máy bạn**. Không gửi dữ liệu, số liệu sử dụng hay báo lỗi tự động đi đâu. Không có máy
  chủ của Tsu Guard. Mạng chỉ dùng để kiểm phiên bản và tải cập nhật đã ký (mục 4).
- Tsu Guard **nhìn thấy** secret của bạn lúc quét nhưng **không bao giờ lưu bản gốc**. Thứ được lưu chỉ là bản che
  (vd. `ghp_…[40]`) và vân tay HMAC (một chiều, khoá nằm trên máy bạn).
- Cảm biến xâm phạm riêng tư nhất, **S6 clipboard, tắt mặc định**. Nó chỉ chạy khi bạn tự bật trong màn hình đồng ý của
  ứng dụng khay.

## 2. Mỗi cảm biến đọc gì

| Cảm biến | Đọc gì | Khi nào | Bật/tắt |
| --- | --- | --- | --- |
| S1 cổng Git | Dòng được thêm trong commit/push; nội dung tệp thêm/sửa được đọc theo khối 1 MiB **chỉ để biết có toàn byte 0 không** (dấu hiệu hỏng ổ đĩa), không giữ lại | Mỗi lần `git commit`/`git push` | `tsuguard install --git` / `uninstall --git` |
| S2 hook Claude Code | Lệnh, nội dung tệp sắp ghi, prompt và **đầu ra công cụ** (lệnh, tệp đọc, trang web, MCP) mà Claude Code gửi cho hook; quét trong bộ nhớ, không lưu | Mỗi lần Claude Code gọi hook | `tsuguard install --claude` / `uninstall --claude` |
| S3 shell | **Mọi dòng lệnh bạn gõ** trong bash/zsh/PowerShell (qua stdin, không qua tệp) | Ngay trước khi lệnh chạy hoặc được ghi vào lịch sử | Chỉ khi cài rõ `tsuguard install --shell bash,zsh,pwsh`; tạm tắt: `TSUGUARD_SHELL=off` |
| S4 theo dõi tệp | Tệp trong các thư mục dự án bạn khai trong `project_roots`; **ổ ngoài/ổ rời** đang gắn lúc daemon chạy (USB exFAT/FAT32/NTFS, ổ Windows `/mnt/<ổ>` không phải ổ hệ thống; theo dõi nông 3 cấp): chỉ **tên tệp**, ≤ 4 KiB đầu của tệp tên nghi khoá/tệp nén, và **mục lục** (tên mục) tệp ZIP/tar | Khi tệp đổi | Cấu hình `~/.config/tsumind/tsuguard/config.toml` |
| S5 phát hành | **Đúng nội dung sắp phát hành**: gói `npm pack`, danh sách tệp `cargo package`, image `docker save`, tệp đính kèm và ghi chú `gh release` | Khi bạn chạy `npm/pnpm/yarn publish`, `cargo publish`, `docker push`, `gh release upload/create` qua shell đã tích hợp hoặc Claude Code | Đi cùng S2/S3 |
| S6 clipboard | **Nội dung chữ của clipboard** (tối đa 1 MiB; không đọc ảnh/tệp) | Mỗi 2 giây; chỉ quét khi nội dung đổi | **Tắt mặc định.** Chỉ bật qua màn hình đồng ý của khay |
| S7 kiểm định kỳ | **Duyệt cây thư mục `~`** (tên tệp, quyền, kích thước; bỏ qua bộ nhớ đệm/phụ thuộc như `node_modules`, `target`, `.cache`); đọc **tối đa 64 KB đầu** của tệp có đuôi nghi là khoá/dump (`.key`, `.pem`, `.asc`, `.sql`...) để phân loại; **lịch sử git** mọi repo trong thư mục dự án (`project_roots`, mặc định `~/projects`); **cây làm việc của worktree phụ** (`git worktree list`, kể cả nằm ngoài thư mục dự án); **ổ ngoài/ổ rời** đang gắn (tên tệp, ≤ 4 KiB đầu của tệp tên nghi khoá/tệp nén) và **mục lục** tệp ZIP/tar trong `~` và trên ổ ngoài (không giải nén nội dung). Tệp bí mật đã biết (`.env`, `~/.aws/credentials`, `~/.netrc`...) **chỉ đọc quyền, không đọc nội dung** | Mỗi 7 ngày trong daemon, và khi chạy `tsuguard audit` | `tsuguard daemon --no-audit` |
| S8 tư thế máy | Danh sách tiến trình, tác vụ hẹn giờ (tên + lệnh), mục tự khởi động, kết nối mạng, trạng thái Defender (Windows, chỉ đọc) | Định kỳ và khi chạy `tsuguard posture` | `tsuguard daemon --no-posture` |
| S9 vệ sinh dev | Kích thước thư mục build (`target`, `node_modules`...) trong thư mục dự án; danh sách bản WSL + cờ sparse của tệp VHDX (Windows, chỉ đọc) | Cùng S7, và khi chạy `tsuguard hygiene` | Cùng S7 |

Chi tiết riêng:

- **S3**: dòng lệnh được truyền qua ống (stdin) cho `tsuguard hook shell`, được quét trong bộ nhớ rồi bỏ đi. Có secret thì
  Tsu Guard cảnh báo và **giữ dòng đó khỏi tệp lịch sử shell**. Lệnh của bạn vẫn chạy, Tsu Guard không chặn.
- **S5**: nội dung được giải nén vào một thư mục riêng quyền 700
  (`tmp/publish-*` trong thư mục bộ đệm: `~/.cache/tsumind/tsuguard` trên Linux/WSL,
  `%LOCALAPPDATA%\TsuMIND\TsuGuard\Cache` trên Windows). Thư mục này bị xoá ngay sau khi quét; thư mục sót lại quá 1 ngày bị dọn ở lần
  chạy sau.
- **S7/S9**: chỉ báo và gợi ý lệnh, **không tự xoá, sửa quyền hay di chuyển** gì. Báo cáo chỉ chứa đường dẫn + mô tả
  (vd. "khoá ký nằm ngoài kho an toàn"); nội dung tệp và giá trị secret không bao giờ vào báo cáo. Phần kiểm repo
  public/private qua `gh` chưa bật.
- **S4/S7 ổ ngoài + tệp nén** (Phase PD): mục đích duy nhất là báo bí mật (`.env`, khoá SSH/GPG, `.jks`/`.keystore`, `updater.key`, tệp
  tên như mật khẩu) bị chép **không mã hoá** ra ổ ngoài hoặc vào bản nén. Báo cáo chỉ có đường dẫn + tên mục, không có nội dung.
  Ổ ngoài được nhận diện từ `/proc/self/mounts`, không cần quyền quản trị.
- **S8**: mốc task/autorun chỉ lưu dấu băm SHA-256 của `tên|lệnh`, không lưu lệnh gốc.
- **S6**: nội dung clipboard không được ghi ra đĩa hay nhật ký. Trong bộ nhớ chỉ giữ dấu băm SHA-256 của nội dung gần
  nhất (để biết khi nào nội dung đổi) và vân tay của secret đã báo (để không báo lặp lại). Tsu Guard **không sửa, không
  xoá** clipboard.

## 3. Lưu gì, ở đâu

Thư mục dữ liệu: `~/.local/share/tsumind/tsuguard/` (Linux/WSL), `%LOCALAPPDATA%\TsuMIND\TsuGuard\Data\` (Windows), hoặc
`$TSUGUARD_HOME`. Cấu hình: `~/.config/tsumind/tsuguard/`, `%APPDATA%\TsuMIND\TsuGuard\`. Bộ đệm xoá được (gói cập nhật tải về):
`~/.cache/tsumind/tsuguard/`, `%LOCALAPPDATA%\TsuMIND\TsuGuard\Cache\`. Bản trước 04/12/2026 dùng `~/.local/share/tsuguard/`,
`%LOCALAPPDATA%\TsuGuard\`: lần chạy đầu của bản mới CHÉP sang chỗ mới trên chính máy này (không gửi đi đâu) và giữ chỗ cũ - xoá tay
được khi đã thấy dữ liệu ở chỗ mới.
Các tệp có quyền 600 và nằm trong thư mục 700.

| Tệp | Nội dung | Chứa secret gốc? |
| --- | --- | --- |
| `history.jsonl` | Lịch sử phát hiện + thao tác (kể cả bật/tắt đồng ý), chuỗi băm HMAC chống sửa | Không, chỉ bản che + vân tay |
| `agent.sqlite` | Cảnh báo của daemon (tiêu đề, bản che, vị trí tệp, trạng thái xử lý) | Không |
| `consent.json` | Bạn đã đồng ý S6 chưa, lúc nào, theo văn bản phiên bản mấy | Không |
| `agent-feed/` | Mã băm đánh dấu cảnh báo đã báo và tệp đã kiểm trong từng phiên agent (không có đường dẫn hay giá trị); tên tệp là băm mã phiên, tự xoá sau 7 ngày | Không |
| `bypass.jsonl` | Các lần bạn cho qua bằng `TSUGUARD_ALLOW=<vân tay>` | Không |
| `install-log.jsonl` + bản sao lưu | Tệp cấu hình Tsu Guard đã sửa khi cài (gitconfig, `settings.json`, tệp rc của shell) + sha256 | Không |
| `reports/audit-NGÀY.md` | Báo cáo kiểm định kỳ S7 + S9: đường dẫn tệp/repo, loại vấn đề, lệnh gợi ý | Không |
| `posture-baseline.json` | Mốc S8: dấu băm SHA-256 của các task/autorun bạn đã chấp nhận | Không |
| `fingerprint.key`, khoá lịch sử | Khoá HMAC sinh ngẫu nhiên trên máy (Windows bọc DPAPI) | Không (là khoá của Tsu Guard) |

**Xuất dữ liệu** (`tsuguard export`, hoặc nút "Xuất dữ liệu" của ứng dụng khay - ADR-0015): chỉ khi bạn chạy/bấm, Tsu Guard
ghi MỘT tệp `.tsubak` vào đúng nơi bạn chọn, quyền 600, mặc định mã hoá bằng mật khẩu bạn đặt (Argon2id +
XChaCha20-Poly1305; mật khẩu chỉ đọc qua stdin, không lưu ở đâu). Tệp gồm: `history.jsonl` và các bản lưu
`history.jsonl.pre-*`, cảnh báo của daemon (từ `agent.sqlite`, dạng JSON), `consent.json`, `bypass.jsonl`, `reports/*.md`,
`config.toml`, `ioc/*.toml`. KHÔNG gồm khoá HMAC/khoá lịch sử, mốc neo, bộ đệm cập nhật, bản sao lưu cấu hình công cụ khác.
Tệp không được gửi đi đâu; bạn tự giữ. Chọn `--no-encrypt` thì ai có tệp cũng đọc được (vẫn chỉ là bản che + vân tay).

Thông báo hệ điều hành (toast) chỉ hiện bản che. Tsu Guard không ghi log gỡ lỗi chứa nội dung bạn gõ hay chép.

## 4. Không làm gì

- Không thu thập, không gửi dữ liệu người dùng. Mạng chỉ để kiểm phiên bản và tải cập nhật (ADR-0013): `tsuguard update
  check` gửi MỘT yêu cầu GET bản kê phiên bản có chữ ký tới `tsumind.com`, kèm đúng một header
  `X-Tsu-App: tsuguard/<phiên bản>/<kênh>/windows` - không mã cài đặt, cookie, định danh máy/người dùng, ngôn ngữ, múi giờ;
  `tsuguard update install` ("Cập nhật ngay") tải gói đã ký từ GitHub Releases, không gửi gì ngoài yêu cầu GET tệp, rồi cài
  ngầm trên máy; bản cài bằng Scoop thì Scoop tự cập nhật (`scoop update tsuguard`). Không có kết quả quét, đường dẫn, tên repo
  hay lịch sử nào rời máy. Chỉ hai nút mở trình duyệt, và chỉ khi bạn bấm: "hướng dẫn thu hồi" (trang của nhà cung cấp như
  GitHub, AWS...) và "Tải thủ công" khi cập nhật không thành (trang tải trên guard.tsumind.com).
- Khay chạy nền **không có trình duyệt nhúng** (ADR-0014). Cửa sổ Tsu Guard chỉ được tạo khi bạn bấm "Mở Tsu Guard" và bị
  huỷ khi bạn đóng. Trong lúc cửa sổ mở, thành phần WebView2 của Windows (không phải mã Tsu Guard) có thể tự giữ một kết
  nối tới Microsoft; trang của Tsu Guard bị CSP chặn mọi kết nối mạng nên kết nối đó không mang dữ liệu Tsu Guard nào. Muốn
  không có cả kết nối này: dùng thông báo, menu khay hoặc CLI `tsuguard`.
- Khi máy chưa có WebView2, bộ cài tải thành phần này từ Microsoft. Windows 11 đã có sẵn nên thường không cần tải.
- Không lưu, không sao lưu, không đồng bộ giá trị secret.
- Không đọc clipboard khi chưa có đồng ý. Không đọc lịch sử clipboard (Win+V).
- Không tự xoá tệp, không tự sửa mã của bạn. Thêm `.gitignore` hay đánh dấu dương tính giả chỉ xảy ra khi bạn bấm.

## 5. Đồng ý cho S6 clipboard

- Bật: trong ứng dụng khay, vào mục **Quyền riêng tư**, bấm **Bật theo dõi clipboard…**, đọc nội dung, tick ô đồng ý, rồi
  bấm **Đồng ý và bật**. Khay gửi kèm số phiên bản văn bản vừa hiển thị. Daemon từ chối nếu số đó không khớp văn bản hiện
  hành.
- CLI chỉ xem hoặc rút đồng ý, không bật được: `tsuguard agent consent`,
  `tsuguard agent consent revoke clipboard`.
- Tắt: bấm **Tắt theo dõi clipboard** trong khay hoặc dùng lệnh trên. Daemon ngừng đọc ngay.
- Mọi lần bật/tắt, kể cả lần bị từ chối, được ghi vào `history.jsonl` để bạn kiểm tra lại.
- Cảnh báo S6 chỉ là thông báo. Nếu bạn **cố ý** chép secret để dán vào trang quản trị (ví dụ quy trình
  `tsu-nhan-bi-mat --dua-vao-clipboard`), cứ dán xong rồi xoá clipboard và mục trong lịch sử Win+V.

## 6. Gỡ bỏ

- `tsuguard uninstall` gỡ cổng Git, hook Claude Code và đoạn tích hợp shell. Các tệp cấu hình được khôi phục đúng từng
  byte theo bản sao lưu.
- Muốn giữ lại lịch sử trước khi xoá: `tsuguard export --out du-lieu.tsubak` (mục 3).
- Muốn xoá dữ liệu: dừng daemon rồi xoá thư mục dữ liệu ở mục 3.
