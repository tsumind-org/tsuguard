# ARCHITECTURE - Tsu Guard

> Quyết định kiến trúc **riêng** của repo. Quy ước chung ở `.standards/`. Kế hoạch: `docs/PLAN.md`.
> Mối đe doạ: `docs/THREAT_MODEL.md`. ADR: `docs/adr/`.

## 1. Tổng quan

Tsu Guard là phần mềm chạy ở quyền người dùng trên Windows (kể cả WSL của máy Windows; Linux/macOS tạm dừng - mục 6). Nó phát hiện secret sắp rời máy
(commit, push, publish, prompt agent AI, tệp không bị gitignore) và báo bằng thông báo hệ điều hành. **Hạng C - Ngoại
tuyến** (`AUTH_AND_ACCOUNT.md` mục 1): không tài khoản, không gửi dữ liệu đi; kết nối duy nhất là kiểm bản mới có chữ ký.

Hình trạng B (`PROJECT_STRUCTURE.md` mục 2), Cargo workspace như `tsucwico`. Sơ đồ luồng: `docs/PLAN.md` mục 3.

## 2. Tech Stack

| Tầng | Lựa chọn | Lý do / phương án đã bỏ |
| --- | --- | --- |
| Lõi, daemon, CLI | **Rust** (stable, edition 2024) | `LANGUAGE_SELECTION.md`: ⭐ cho công cụ hệ thống cần an toàn bộ nhớ; cùng stack `tsucwico`, `tsuscan`. Bỏ C# (chạy ngầm đa nền tảng kém), Go (lệch stack hệ sinh thái) |
| Engine phát hiện | Quyết định ở spike P0-2: A = `kingfisher-scanner` (Apache-2.0, Vectorscan); B = `regex` + `aho-corasick` + quy tắc TOML tương thích gitleaks/Betterleaks (MIT) | Không nhúng TruffleHog (AGPL-3.0) |
| Vân tay / che | `hmac` + `sha2`, `zeroize`, khoá HMAC trong `keyring` | THREAT_MODEL T-I1, T-I2 |
| Lưu trữ | SQLite qua `rusqlite` (bundled), chỉ dữ liệu đã che | |
| Theo dõi tệp | `notify` | |
| Thông báo | Windows toast (AUMID), Linux D-Bus `org.freedesktop.Notifications`, macOS `UNUserNotificationCenter`; WSL → `tsuguard.exe notify` qua interop (stdin) | Spike P0-1 |
| Ứng dụng khay | Tauri 2 + TypeScript/React, token `DESIGN_SYSTEM.md` | Không build mặc định |
| Chạy ngầm | HKCU Run / `systemd --user` (dự phòng XDG autostart) / `SMAppService` | Không cần quyền admin |

## 3. Cấu trúc workspace (dự kiến, tạo dần theo Phase)

| Đường dẫn | Vai trò | Phase |
| --- | --- | --- |
| `crates/tsuguard-core` | Mô hình phát hiện, kiểu `Secret` không in được, che + vân tay, chính sách. Không I/O mạng, không unsafe | P1 |
| `crates/tsuguard-cli` | `tsuguard scan / hook / doctor / install / uninstall / audit / allow / export` (`export` = `.tsubak` qua crate `tsubak` của tsulink, ADR-0015); `update` = đường mạng duy nhất (E1/E2, ADR-0013; lõi thuần ở `tsuguard-core::update`) | P1-P2, PE |
| `crates/tsuguard-sensors` | S1-S9, mỗi cảm biến một module + feature | P2-P6 |
| `crates/tsuguard-agent` | Daemon + phần dùng chung với CLI: `paths`, `probe`/`sensor8` (S8: IOC, mốc task/autorun, Defender, GAC), `audit` (S7), `hygiene` (S9), `watch` (S4), `keystore` (ADR-0008), `powershell`/`notifier` (ADR-0003), `store` (SQLite), `queue`, `ipc`, `daemon` | P3 (gộp cả phần "notify" dự kiến) |
| `tsubak` (phụ thuộc, không phải crate của repo) | Khuôn sao lưu `.tsubak` bản 1 (xuất dữ liệu, ADR-0015) - crate `tsubak` của tsulink (Apache-2.0, Public), ghim `rev` commit thẻ `v0.11.0` ở `crates/tsuguard-cli/Cargo.toml` (phiếu KN-0005; thay bản chép `crates/tsuguard-tsubak` của PK1). Không mạng (CI tsulink kiểm bằng `cargo tree`). Vector chạy lại phía Tsu Guard: `crates/tsuguard-cli/tests/tsubak_vector.rs` + `testdata/tsubak/`; đối chiếu với tsulink đang phát triển: `scripts/doi-chieu-tsubak.sh` | PK1 → KN-0005 |
| `crates/tsuguard-winacl` | Chỉ Windows: đọc DACL cho S7 - crate DUY NHẤT có `unsafe` (FFI `windows-sys`, ADR-0012) | P4b |
| `app/src-tauri`, `ui/` | Ứng dụng khay | P4 |
| `rules/` | Quy tắc riêng của Tsu Guard (TOML) | P1 |
| `testdata/regression/` | R1-R7 với secret **giả** cùng hình dạng | P1 |
| `testdata/hostile/` | Repo thù địch: symlink ra ngoài, tên tệp điều khiển, tệp khổng lồ, cấu hình tắt quy tắc | P1 |

## 4. Quy tắc bảo mật của mã (bắt buộc, kiểm bằng review + test)

1. `#![forbid(unsafe_code)]` ở `tsuguard-core`; crate khác cần unsafe (FFI Windows) thì cô lập trong một module có ADR.
   Hiện chỉ có `crates/tsuguard-winacl/src/ffi.rs` (ADR-0012); mọi crate còn lại `forbid`.
2. Giá trị secret chỉ sống trong `secret::Secret` (không `Clone`/`Display`/`Serialize`, `Debug` chỉ in độ dài,
   `zeroize` khi drop); thoát ra ngoài chỉ qua `Masked::of()` (tiền tố công khai + độ dài) và
   `FingerprintKey::fingerprint()` (HMAC-SHA256, 128 bit).
3. Không `unwrap()`/`expect()` trên dữ liệu từ repo được quét; lỗi nội bộ trong hook ⇒ fail-open + ghi sự kiện.
4. Không bao giờ thực thi lệnh, đường dẫn hay regex có backtracking lấy từ repo được quét. `git` chỉ chạy lệnh đọc với
   `core.fsmonitor=false`, không diff/textconv ngoài, không pager (`scan/git.rs`); regex từ `.tsuguard.toml` dùng crate
   `regex` (thời gian tuyến tính) có giới hạn kích thước.
5. Cổng cục bộ (và CI khi có repo): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
   `cargo machete`, `cargo deny check`, `cargo audit`.

## 5. Trạng thái

26/11/2026: chỉ phát triển cục bộ theo ADR-0002 (máy dev còn nhiễm mã độc). Chưa có remote, CI, khoá ký.

Đã có (Phase P1a): `tsuguard-core` (`ioc`, `snapshot`, `posture`, `history`, `hash`) và `tsuguard-cli` (`probe`,
`report`). Lịch sử: `$TSUGUARD_HOME/history.jsonl` (mặc định `~/.local/share/tsumind/tsuguard`, Windows
`%LOCALAPPDATA%\TsuMIND\TsuGuard\Data` - mục 8). Bộ IOC đóng gói vào tệp nhị phân bằng `include_str!`, không tải từ mạng.

Phase P1 (đang làm): lõi phát hiện theo ADR-0004 - `secret` (che, vân tay), `rules` (bộ luật gitleaks v8.30.1 ghim
sha256 + `rules/tsuguard.toml`, lọc aho-corasick, regex biên dịch lười), `validate` (kiểm hình thức), `finding` (mức
nghiêm trọng theo ngữ cảnh), `config` (`.tsuguard.toml`, `.gitleaksignore`), `scan` (thư mục, `--staged`, `--history`).
CLI: `tsuguard scan`. Khoá vân tay tạm ở `$TSUGUARD_HOME/fingerprint.key` (600) tới khi chuyển sang kho khoá hệ điều
hành ở P3. Bộ chấm điểm: `tests/bench/`.

Phase P2 (xong 27/11/2026): cổng S1 + S2 theo ADR-0005, ADR-0007.
- Lõi: `policy` (bảng cổng × mức → `block/warn/off`, ba lớp mặc định/người dùng/repo - repo chỉ siết, phân loại
  remote theo `[[policy.destination]]`, không rõ ⇒ như public), `config` ghi nguồn từng thiết lập + chế độ nghiêm
  (`Report.repo_suppressed`), `scan::Scanner::scan_revs` (dải commit của pre-push), `scan/signals.rs` (R2 + chỉ báo chuỗi
  cung ứng từ `git --raw --numstat -z`, không chạy gì trong repo).
- CLI: `hook.rs` (`tsuguard hook git`; Git không truyền tên sự kiện cho hook khai báo ⇒ pre-push nhận diện bằng tham
  số `<remote> <url>`), `claude.rs` (`tsuguard hook claude`, JSON stdin; chặn mã 2; thông điệp không có bản che),
  `agent_feed.rs` (PT1, ADR-0018: đưa cảnh báo S4 của daemon tới agent đang sửa đúng repo đó),
  `gate.rs` (quyết định + `TSUGUARD_ALLOW` + `bypass.jsonl` + chạy có hạn giờ, fail-open), `install.rs`
  (`install|uninstall`: sao lưu + sha256 + `install-log.jsonl`, gỡ đúng từng byte; ghi nguyên tử; `--dry-run` chỉ in phần
  thêm vào, không in lại `settings.json`), `policy_cmd.rs` (`policy explain`), `gate_status.rs` (posture: cổng đã cài,
  Git ≥ 2.54, repo đặt `hook.tsuguard.enabled=false` - chỉ đọc `.git/config`).
- Test: `crates/tsuguard-cli/tests/gate.rs` (Git ≥ 2.54 thật từ `TSUGUARD_TEST_GIT`, mặc định
  `~/.local/opt/git-2.56.1/bin`; thiếu thì fail); nghiệm thu husky thật: `scripts/p2-acceptance.sh`.
- Dữ liệu mới trong `$TSUGUARD_HOME`: `install-log.jsonl`, `backups/` (700/600), `bypass.jsonl`.

Phase P3 (27/11/2026): daemon người dùng `tsuguard daemon` (ADR-0003, ADR-0008).
- Lịch sử: mỗi mục có HMAC; khoá bọc DPAPI `CurrentUser` (`history.key.dpapi`); mốc neo ở thư mục dữ liệu, thư mục cấu
  hình và `%LOCALAPPDATA%\TsuGuard` ⇒ bắt viết lại cả chuỗi và cắt đuôi.
- Luồng: S4 (inotify trên `[posture] project_roots`, R4: chỉ tệp trong repo, không gitignore, mức ≥ trung bình), S8 (mặc
  định 30 phút, + DLL PowerShell trong GAC + task đổi trạng thái), IPC Unix socket 600 (`$XDG_RUNTIME_DIR/tsuguard/`).
- Vòng chính: SQLite `agent.sqlite` (chỉ dữ liệu đã che, khử trùng lặp theo vân tay + nơi) ⇒ khử trùng lặp 10 phút ⇒
  giới hạn 5 thông báo/phút **mỗi cảm biến** (phần dư gộp thành tóm tắt) ⇒ toast PowerShell thường trực (tự dựng lại) /
  `notify-send` (câu chung chung) ⇒ lịch sử `Event::Alert` kèm kênh (không tới được màn hình ⇒ `history`).
- Systemd `--user`: `tsuguard daemon --print-unit > ~/.config/systemd/user/tsuguard.service`. Chưa cài trên máy dev
  (giống P2). Windows (Task Scheduler + named pipe): P4b/P7.

Phase P4a (02/12/2026): ứng dụng khay `apps/tray` (Tauri 2 + React 19/TS + Vite), workspace Cargo riêng
(`exclude` ở workspace gốc - cây GUI webkit2gtk không vào `cargo test --workspace` của lõi).
- Khay chỉ là giao diện: đọc qua IPC socket của daemon, không đọc SQLite/lịch sử, không cầm khoá. Lệnh ghi
  (`add_gitignore`, `mark_false_positive`) chỉ gửi `id`; daemon tự tra đường dẫn, kiểm trong repo, ghi nguyên tử và ghi
  `Event::Action` vào lịch sử HMAC.
- Dữ liệu lên webview qua `revoke::for_ui`: bỏ vân tay (`key`) và đường dẫn thô (`path`), gắn `guide` theo mã luật
  (cột `rule` mới trong SQLite, tự nâng cấp). Hướng dẫn thu hồi = bảng URL cố định trong `revoke.rs`; webview chỉ gửi mã nhà
  cung cấp, không mở được URL tuỳ ý (WSLg thiếu `xdg-open` ⇒ `explorer.exe` với URL cố định, không qua shell).
- ACL Tauri: capability `default` chỉ cho 5 lệnh riêng + `core:default`; không fs/shell/http; CSP `'self'`.
- ADR-0014 (03/12/2026): khay khởi động KHÔNG có WebView - cửa sổ `main` khai `"create": false`, tạo khi người dùng bấm
  "Mở" (hoặc `--open`), đóng ⇒ huỷ (WebView2 thoát), khay vẫn chạy; không có khay hệ thống ⇒ mở ngay, đóng = thoát.
- Windows chỉ chạy một khay mỗi phiên đăng nhập (`tauri-plugin-single-instance`): lần mở thứ hai (bộ cài, lối tắt) làm
  bản đang chạy mở cửa sổ chính rồi thoát. Sau cập nhật, khay cũ đã thoát trước nên `--resume`/`--update-failed` vẫn là bản đầu.
- Kiểm: Vitest (jsdom) + Playwright/axe WCAG 2.1 AA (sáng/tối, hộp thoại, bàn phím, khổ 360 px) với API giả
  (`VITE_TSUGUARD_MOCK=1`); đầu-cuối Rust ở `crates/tsuguard-cli/tests/daemon.rs`. `.npmrc` (save-exact, ignore-scripts)
  bị chuẩn gitignore loại ⇒ cài phụ thuộc bằng `npm ci --ignore-scripts`.

Phase P5 (02/12/2026): S3 shell, S5 phát hành, S6 clipboard (ADR-0009, `PRIVACY.md`).
- Lõi: cổng mới `shell` (mặc định cảnh báo) và `publish` (cao/nghiêm trọng ⇒ chặn, chế độ nghiêm);
  `Scanner::scan_detached` quét nội dung tách khỏi ngữ cảnh git.
- CLI: `shell.rs` (`tsuguard shell init`, `hook shell`; mẫu `src/shell/tsuguard.{bash,zsh,ps1}`) và `publish.rs`
  (nhận diện lệnh phát hành trong argv/dòng lệnh, dựng lại nội dung bằng chính công cụ phát hành, giải nén vào
  `<bộ đệm>/tmp/publish-*` 700, xoá khi xong). `hook claude` gọi S5 cho lệnh Bash. `install --shell` thêm khối có
  đánh dấu vào tệp rc (không cài mặc định).
- Daemon: `consent.rs` (`consent.json` 600, gắn `PRIVACY_VERSION`), `clipboard.rs` (vòng 2 giây, chỉ chạy khi có đồng ý,
  nguồn `wl-paste`/`xclip`/`TSUGUARD_CLIPBOARD_CMD`). IPC `consent`/`set_consent`: bật cần `privacy_version` khớp; mọi
  thay đổi ghi `Event::Action` vào lịch sử HMAC. CLI chỉ xem/rút đồng ý.
- Khay: mục "Quyền riêng tư" + hộp đồng ý (bắt buộc tick), lệnh Tauri `consent`, `set_consent`; ACL tăng lên 7 lệnh.

Phase P6 (02/12/2026): S7 kiểm định kỳ, S8 đầy đủ, S9 vệ sinh dev (`PRIVACY.md` v2).
- S8: task đọc bằng `schtasks /query /xml ONE` (~1 s, thay `/fo csv /v` ~11-13 s; dự phòng CSV khi XML rỗng). Các lệnh
  interop chạy **nối tiếp**: mở song song làm interop WSL hỏng (`UtilAcceptVsock 110`). Posture ~5 s (trước ~13 s).
  Thêm: mốc task/autorun `posture-baseline.json` (v1, sha256 của `tên|lệnh`; mục mới báo tới khi `--accept-baseline`;
  lần đầu tự tạo), Defender (`sc query WinDefend` + khoá chính sách), bộ IOC `proxyware-pup` đóng gói + IOC bổ sung chưa
  ký ở `<cấu hình>/ioc/*.toml` (chữ ký P7).
- S7 `tsuguard audit` + daemon mỗi 7 ngày (`--no-audit`): duyệt `~` (bỏ bộ nhớ đệm/phụ thuộc) tìm khoá ký ngoài kho an
  toàn (`~/.ssh`, `~/.gnupg`, `[audit] safe_dirs`) - R3, dump CSDL - R5, quyền tệp/thư mục bí mật; mỗi repo dưới
  `project_roots` (mặc định `~/projects`): `.gitignore` thiếu mẫu, `insteadOf` viết lại remote mạng (T-T4), lịch sử git
  `--all`. Báo cáo Markdown `<dữ liệu>/reports/audit-NGÀY.md` (600). Phần `gh` public/private bỏ ở chặng 1.
- S9 `tsuguard hygiene` (+ trong báo cáo S7): thư mục build > `[audit] build_dir_gb` (mặc định 5; đếm dừng ở 4× ngưỡng),
  VHDX WSL chưa sparse (`reg query ...\Lxss` + `fsutil sparse queryflag`). Chỉ báo + gợi ý lệnh; dọn do tsudisk/tsucwico.
## 6. Nền tảng (ADR-0009 bộ quy ước v12.0.0, phiếu UT1 - thay thứ tự GĐ1/GĐ2/GĐ3 cũ)

Loại: **phần mềm máy tính chạy ngầm + công cụ dòng lệnh** (khay Tauri + daemon + CLI). Thứ tự TUYỆT ĐỐI:
**Website → Windows → (Android: không áp dụng - sản phẩm máy tính)**.

| Thứ tự | Nền tảng | Gồm | Trạng thái |
| --- | --- | --- | --- |
| 1 | Website `guard.tsumind.com` | mục 7 | đang chạy từ 24/12/2026 |
| 2 | **Windows** | `tsuguard.exe` cài theo người dùng (`.exe`), `winget install --id tsumind.TsuGuard -e`, `scoop install tsumind/tsuguard`, khay Windows (AUMID); kèm CLI + hook Git/Claude Code chạy TRONG WSL của chính máy Windows đó (dự án của người dùng Windows nằm trong WSL) | bản đầu 26.12.2401 (24/12/2026), bộ cài `.exe` + Scoop; winget chưa có |
| - | Linux (khay, APT/RPM, `systemd --user` cho máy Linux thuần) | Khay Linux có bản debug từ P4a - giữ mã, KHÔNG đóng gói/phát hành | **tạm dừng - chờ chủ dự án ấn định** |
| - | macOS (Homebrew, `SMAppService`) | - | **tạm dừng - chờ chủ dự án ấn định** |

- **Target phát hành Windows: chỉ `x64`** (ADR-0009 mục 2.2.1 bộ quy ước v13.10.0, phiếu KN5R). Ngoại lệ ARM64: không có. Đánh
  đổi (bản WSL trên máy Windows 11 ARM) + vòng Debug x64: `docs/vi/PHAT-TRIEN.md`.
- **Đang ở**: Windows, đã phát hành bản đầu 26.12.2401 (không có bản kê nền tảng nào phải đặt `paused: true`).
- **Ngày đạt cổng Windows** (ADR-0009 2.3): chưa đạt. Cổng: bản `.exe` + winget/Scoop phát hành ổn định, 0 lỗi mức cao đang
  mở, đạt ngân sách tốc độ mục 5.1 và cổng `APP_INTEGRITY.md`.
- **Linux/macOS**: KHÔNG tự chọn ngày. Khi Windows đạt cổng (hoặc có lý do người dùng thật) ⇒ hỏi chủ dự án; có ngày thì thêm
  dòng `Lịch nền tảng (ADR-0009): <nền tảng> từ DD/MM/YYYY` vào đây + Phase `⏰` vào PLAN.
- **Phần chạy trong WSL không phải "nền tảng Linux"**: CLI/daemon/hook trong WSL là một phần của bản Windows (bảo vệ dự án
  của người dùng Windows), mọi gói/tệp Linux đưa ra ngoài (`.deb`/`.rpm`, asset `linux-*`, AppImage, APT) vẫn DỪNG tới khi chủ dự án chốt kênh phân phối bản
  WSL; CI Linux (test/clippy/fuzz) giữ nguyên (ADR-0009: runner Linux mặc định
  không phải nền tảng). Kênh phân phối bản WSL: ADR-0011 (ELF musl đi kèm gói Windows, `tsuguard.exe wsl install`).
- Khay Linux/WSLg (P4a) chỉ là **phát triển** cục bộ do ADR-0002; không phát hành.
- **Khả năng chuyển** (điểm 1): `tsuguard-core` không gọi API riêng hệ điều hành; phần riêng nền tảng nằm ở
  `tsuguard-agent` (`powershell`, `notifier`, `ipc`) sau trait/`cfg`. Định danh chốt sẵn: `com.tsumind.tsuguard`
  (Tauri), AUMID Windows (P4b) chốt trước bản đầu, không đổi sau.
- **Trước khi mở lại nền tảng dừng**: `docs/THREAT_MODEL.md` rà cho nền tảng đó (Linux: D-Bus, `systemd --user`, socket;
  macOS: `SMAppService`, TCC).
- **CI**: job Linux (test, clippy; fuzz ngắn hằng tuần ở `fuzz-git.yml`) + Windows (build/test, P4b); KHÔNG job `macos-*` (cổng 5g), không job đóng gói Linux.

## 7. Website sản phẩm (`PRODUCT_POLICY.md` v4.0.0 mục 5.1, phiếu NN1)

- **Host**: `guard.tsumind.com` (một nguồn `ten-mien.json`). Mã ở `website/` (dựng 03/12/2026,
  Phase PW); CHƯA deploy - workflow `website-deploy.yml` chờ secret Cloudflare tầng 0 của chủ dự án (phiếu XD-0091).
- **Kiểu hero**: **bản chạy thử tương tác** - một terminal mô phỏng (dữ liệu giả, chạy hoàn toàn trong trình duyệt,
  không gửi gì đi) cho người xem gõ `git push` và thấy Tsu Guard chặn kèm thông báo; có ảnh tĩnh thay thế khi tắt JS /
  `prefers-reduced-motion`. Không dùng kiểu "ảnh lớn" hay "thiết bị đặt nghiêng".
- **Bố cục khối tính năng**: **dòng thời gian theo vòng đời một secret** (gõ lệnh → lưu tệp → commit → push → publish →
  prompt agent AI), mỗi nút một cảm biến S1-S9 và lúc nó can thiệp - không dùng lưới thẻ tính năng.
- **Thứ tự khối**: hero chạy thử → dòng thời gian vòng đời secret → "Không gửi gì ra khỏi máy" (bảo mật và quyền riêng
  tư: chỉ lưu bản che, không tài khoản, Hạng C) → nền tảng + tải về ("Có trên Windows" + nút sao chép lệnh winget/Scoop; "Linux, macOS: tạm dừng phát
  triển" theo mục 6, không thu email chờ) → câu hỏi thường gặp (khác antivirus thế nào - PLAN mục 7) → nhật ký phiên bản → khối "Thuộc
  hệ sinh thái TsuMIND" → chân trang pháp lý (`/privacy`, `/terms`).
- **Điểm nhấn riêng**: bảng màu tối kiểu terminal làm mặc định của hero, chuyển động "chặn" ngắn ở dòng thời gian.
- **Nhận diện**: favicon, PWA, apple-touch, logo `<picture>` lấy nguyên từ `assets/brand/web/` (sinh bởi
  `tools/brand/build-brand.mjs`, `assets/brand/README.md`); chỉ còn thiếu `og-image.png` - làm cùng website.
- **Kỹ thuật** (điểm 5): Astro tĩnh trên Cloudflare Pages; LCP ≤ 2,5 s, JS ≤ 170 KB (terminal mô phỏng là đảo Astro
  duy nhất); CSP không `unsafe-inline` cho script, HSTS, `nosniff`, `frame-ancestors 'none'`, `Permissions-Policy` tối
  thiểu; `canonical`, `/og.png`, `sitemap.xml`, JSON-LD `SoftwareApplication`; WCAG theo
  `ACCESSIBILITY.md`; không SDK theo dõi.

## 8. Vị trí cài đặt và dữ liệu (`INSTALL_LOCATIONS.md` v1.0.0, phiếu DP-0003, 04/12/2026)

Đối chiếu 04/12/2026 (chưa phát hành bản nào ⇒ chưa có người dùng ngoài; chỉ bản dev trên máy chủ dự án). `<Sp>` = `TsuGuard`, chữ
thường `tsuguard`. Mọi đường dẫn lấy từ biến của hệ điều hành trong `crates/tsuguard-agent/src/paths.rs`; `TSUGUARD_HOME` ghi đè (test,
bản di động).

| Loại | Trước DP-0003 (bản dev) | Hiện tại (Phase DP-0003, 04/12/2026) | Ghi chú |
| --- | --- | --- | --- |
| Chương trình Windows | chưa đóng gói (`bundle.active: false`) | thư mục theo người dùng của Tauri NSIS (`installMode: "currentUser"`, P7) | không vá công cụ (`INSTALL_LOCATIONS.md` mục 3); `tsuguard.exe` + `wsl\tsuguard` cùng thư mục chương trình |
| Cấu hình Windows | `%APPDATA%\TsuGuard` | `%APPDATA%\TsuMIND\TsuGuard` | `config.toml`, `ioc/` - theo người dùng sang máy khác được |
| Dữ liệu Windows | `%LOCALAPPDATA%\TsuGuard` | `%LOCALAPPDATA%\TsuMIND\TsuGuard\Data` | **gắn với máy** (MAY, mục 2): khoá HMAC/vân tay bọc DPAPI, mốc neo lịch sử (cả `anchors\` của các bản WSL), SQLite cảnh báo, `wsl.json`, bản kê cập nhật đã ký `update\versions.json` (giữ khoá dính ADR-0013 2.4 - không phải bộ đệm) - đi theo hồ sơ roaming sang máy khác sẽ báo động giả "lịch sử bị sửa" (ADR-0008 mục 8) |
| Bộ đệm Windows | `%LOCALAPPDATA%\TsuGuard\update\<bản>`, `tmp` | `%LOCALAPPDATA%\TsuMIND\TsuGuard\Cache` (`update\<bản>`); `tmp` của S5 ở `Cache\tmp` | bộ cài tải về + tệp tạm S5 |
| Cấu hình Linux/WSL | `~/.config/tsuguard` | `$XDG_CONFIG_HOME/tsumind/tsuguard` | bản WSL chạy theo ADR-0011 |
| Dữ liệu Linux/WSL | `~/.local/share/tsuguard` | `$XDG_DATA_HOME/tsumind/tsuguard` | |
| Bộ đệm Linux/WSL | trong thư mục dữ liệu | `$XDG_CACHE_HOME/tsumind/tsuguard` | |
| Lối tắt | chưa có | Start Menu theo người dùng do NSIS tạo (P7) | |

Mã: `crates/tsuguard-agent/src/paths.rs` (`resolve`, `cache_dir`), chép một lần `crates/tsuguard-agent/src/migrate.rs` (gọi đầu `main`
của CLI): chỗ mới trống + chỗ cũ có dữ liệu ⇒ chép vào thư mục tạm cạnh chỗ mới, kiểm sha256 từng tệp, ghi `migrated-from.json`, đổi tên
nguyên tử; chỗ cũ giữ nguyên (tới TM11); lỗi ⇒ tiến trình đó dùng chỗ cũ, lần sau thử lại. Mốc neo phía Windows của bản WSL
(`Data\anchors\wsl-<id>.json`, `id` theo thư mục dữ liệu mới) nhận lại mốc neo cũ khi MAC đúng khoá (`keystore::windows_anchor_for`).
Khoá DPAPI không gắn đường dẫn (entropy cố định) ⇒ blob chép sang mở được.

- Không thư mục nào ở Documents/Desktop/OneDrive; không `HKLM`; tệp xuất `.tsubak` do người dùng chọn qua hộp chọn tệp (luật 5).
- Đổi chỗ: bản dev đang chạy thật trên máy này (daemon, lịch sử HMAC, `config.toml`) ⇒ chép một lần như trên (mục 6, làm dù chưa phát
  hành để không mất lịch sử pháp y).
- Cập nhật một chạm (`APP_INTEGRITY.md` 2.7, xong ở Phase DP-0003): "Cập nhật ngay" trong modal khoá ⇒ khay chạy
  `tsuguard update install --progress-json --tray <khay>` (CLI vẫn là client mạng duy nhất) ⇒ lõi `tsuguard_core::update::apply`:
  mô tả gói `tsuguard_<V>_update-windows-x64.json` ký bằng khoá phát hành ghim + phiên bản = `latest` và > bản đang chạy ⇒ tải vào `Cache\update\<bản>` với tiến trình
  (sự kiện JSON mỗi dòng, mẫu `testdata/hop-dong/update-install-events.jsonl`) + Huỷ (`cancel` qua stdin, xoá tệp tạm) ⇒ cỡ + SHA-256 ⇒
  CLI chép chính nó thành `tsuguard-update-helper.exe` trong thư mục tải và chạy `update finish` (tệp đang chạy trong thư mục chương
  trình không ghi đè được), báo `handoff`; khay thoát ⇒ ống stdin đóng ⇒ helper kiểm lại SHA-256, chạy bộ cài NSIS `/S` (theo người
  dùng: không UAC, không cửa sổ), rồi mở lại khay `--resume` (cửa sổ chính; bộ lọc cảnh báo giữ ở localStorage) hoặc `--update-failed`
  (modal báo một câu + Thử lại + Tải thủ công). Lỗi ở mọi bước: một câu theo loại + Thử lại + Tải thủ công, KHÔNG tự mở trình duyệt.
  Kênh Scoop: helper gọi ngầm `scoop update tsuguard` (không ghi đè tệp Scoop quản lý); CLI chạy tay in lệnh Scoop. **winget**: cùng bộ
  cài NSIS của GitHub Release, không phân biệt được từ đường dẫn ⇒ đi luồng GitHub (bộ cài tự cập nhật mục "Programs" mà winget đọc, không
  ghi đè tệp do winget quản lý). Daemon chạy trong WSL không bị bộ cài Windows chạm tới; khay khoá nút Xuất dữ liệu khi đang cập nhật.
  P7: bật `bundle` NSIS `installMode: "currentUser"`, tên tệp khay `tsuguard-tray.exe`, kiểm tay trên Windows thật (không UAC, không cửa
  sổ bộ cài, khay mở lại, gỡ không xoá dữ liệu).
