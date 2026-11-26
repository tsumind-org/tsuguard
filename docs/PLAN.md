# Tsu Guard - Kế hoạch xây dựng (bản 1, 19/11/2026)

> Tên hiển thị **Tsu Guard**, định danh máy `tsuguard`, repo dự kiến `tsudev-org/tsuguard` (đã kiểm 19/11/2026: tên
> còn trống). Đặt theo tiền lệ đổi tên 13-16/11/2026 (TsuFiles, Tsu Contact, Tsu Swico, Tsu Cwico). Không dùng
> "System Security Scan" hay `tsuscan`, vì `tsuscan` đã là sản phẩm quét tài liệu. Đổi tên thì ghi ADR-0001.
>
> **Một câu:** phần mềm chạy ngầm trên Windows/Linux/macOS (kể cả WSL). Mỗi khi lập trình viên, agent AI, terminal
> hay công cụ chuẩn bị đưa secret ra ngoài (commit, push, publish, dán vào prompt, ghi vào file không bị gitignore),
> nó hiện thông báo nổi và chỉ cách xử lý. Mọi thứ chạy trên máy, không gửi dữ liệu đi đâu.

## 0. ĐIỀU KIỆN TIÊN QUYẾT - chưa xong thì KHÔNG bắt đầu code

Máy Windows hiện tại đã nhiễm mã độc từ 25/06/2026 (xem `INCIDENT-RUNBOOK.md`). Một phần mềm bảo mật được xây và
**ký** trên máy bị chiếm quyền là rủi ro chuỗi cung ứng: kẻ tấn công có thể lấy khóa ký, hoặc sửa mã trước khi
build. Bắt buộc theo thứ tự:

1. Hoàn tất Giai đoạn A và B của `INCIDENT-RUNBOOK.md`: cách ly, xoay vòng khóa, cài lại Windows sạch.
2. Khóa ký phát hành của Tsu Guard (minisign/Tauri updater, GPG cho APT/RPM) **sinh mới trên máy sạch**, lưu ở
   GitHub Actions secrets hoặc trên token phần cứng. Không bao giờ để các khóa này ở `~` của WSL.
3. Repo `tsudev-org/tsuguard` chỉ tạo sau bước 1, sau đó bật ngay secret scanning, push protection và ruleset
   (lưu ý các bẫy trong `~/.claude/CLAUDE.md`: gitleaks-action đòi license, CodeQL default setup).

## 1. Bài toán, rút ra từ lần rà soát 19/11/2026

Những gì thật sự đã xảy ra trên máy này, và mỗi cái là một ca kiểm thử hồi quy bắt buộc:

| # | Sự kiện thật | Cảm biến lẽ ra phải bắt |
| --- | --- | --- |
| R1 | PAT GitHub thật nằm trong `docs/PHASE_4_GITHUB_SECURITY_IMPLEMENTATION.md` của `ubnd`, bị push lên rồi phải thu hồi (18/11) | Cổng git pre-commit/pre-push |
| R2 | ~4000 file profile Chromium (Lighthouse) bị commit vào repo **công khai** `ubnd-ttpvhcc-qr` (#27) | Cổng git: số file bất thường, đường dẫn tuyệt đối kiểu `C:\Users\...`, profile trình duyệt |
| R3 | Khóa ký (`updater.key`, `.jks`, GPG đóng gói, `id_ed25519`) nằm rải rác trong `~` | Kiểm định kỳ: quyền file, vị trí, cảnh báo "khóa ký nằm ngoài kho an toàn" |
| R4 | Hàng chục `.env` trong các dự án; cần biết cái nào chưa bị gitignore | Theo dõi file: secret trong file không bị ignore |
| R5 | Dump CSDL (`*.dump`, `tsudev-truoc-drop.sql`) nằm trong `~` và `backup/` | Kiểm định kỳ: dump/backup chứa dữ liệu thật |
| R6 | Proxyware Infatica + loader KMSPico giả chạy suốt nhiều tháng không ai biết | Tư thế máy (chỉ đọc): chỉ báo PUP/proxyware, autorun mới xuất hiện |
| R7 | Ổ C đầy vì `target/` 48 GB, VHDX không tự co | Mô-đun vệ sinh: cảnh báo thư mục build vượt ngưỡng, nhắc chế độ sparse của WSL |

## 2. Nguyên tắc thiết kế (bất khả xâm phạm)

1. **Không gây hư hỏng, không xung đột** (yêu cầu số 3 của chủ dự án):
   - Chỉ chạy ở quyền người dùng. Không driver, không dịch vụ SYSTEM/root, không tiêm DLL, không chặn mạng, **không
     proxy HTTPS kiểu MITM** (phá ứng dụng, phạm quyền riêng tư, xung đột với antivirus).
   - Mọi thay đổi cấu hình của bên thứ ba (gitconfig, `settings.json` của Claude Code, profile shell) đều ghi vào
     **nhật ký thay đổi**. `tsuguard uninstall` khôi phục lại đúng từng byte (theo cách TsuDisk làm nhật ký + hoàn tác).
   - **Không ghi đè `core.hooksPath`**, vì sẽ làm tắt hook của husky/lefthook trong repo. Dùng hook khai báo qua
     config của Git ≥ 2.54 (`hook.tsuguard.*`), chạy song song với hook có sẵn.
   - Mặc định là *cảnh báo* (fail-open). Chỉ *chặn* khi độ tin cậy cao **và** đích đến là công khai (push lên repo
     public, publish gói). Mọi hook có timeout; lỗi nội bộ của Tsu Guard không bao giờ chặn công việc của người dùng.
   - Ngân sách hiệu năng: hook < 300 ms ở trường hợp thường gặp; daemon lúc rảnh < 1% CPU, < 60 MB RAM; bỏ qua
     `target/`, `node_modules/`, `.git/objects`, `build/`.
2. **Bản thân Tsu Guard là mục tiêu giá trị cao** (vì nó nhìn thấy secret):
   - Không bao giờ lưu secret gốc. Chỉ lưu dấu vân tay HMAC-SHA256 (khóa cục bộ trong kho khóa của hệ điều hành) và
     bản che (4 ký tự đầu + độ dài). Xóa vùng nhớ chứa secret bằng `zeroize`.
   - Không có mạng theo mặc định (**Hạng C - Ngoại tuyến**, theo `AUTH_AND_ACCOUNT.md` mục 1). Kết nối duy nhất là
     kiểm tra bản mới có chữ ký. Tính năng xác minh secret còn sống (gọi API của nhà cung cấp) **tắt mặc định**,
     người dùng phải bật tay từng lần.
   - IPC: Unix socket 0600 trong `$XDG_RUNTIME_DIR`; trên Windows dùng named pipe với DACL chỉ cho chủ sở hữu và
     kiểm tra SID của tiến trình đầu bên kia.
   - Thông báo nổi **không bao giờ hiện secret**, chỉ hiện loại, file:dòng và bản che.
3. **Phát hiện là tầng chung, cảm biến là tầng cắm thêm.** Một lõi phát hiện, nhiều cảm biến độc lập, cảm biến nào
   cũng tắt riêng được.

## 3. Kiến trúc

```
                 ┌───────────────────────── tsuguard-core (Rust, thư viện) ─────────────────────────┐
 Cảm biến ──────▶│ quy tắc (Betterleaks TOML + quy tắc TsuDEV) → bộ lọc từ khóa (Aho-Corasick)       │
  S1 git hook    │ → regex/entropy → ngữ cảnh (đã gitignore? đã tracked? repo public? khóa ký?)       │
  S2 agent hook  │ → chấm điểm rủi ro → che + vân tay HMAC → danh sách bỏ qua (.gitleaksignore        │
  S3 shell       │   tương thích + .tsuguard.toml)                                                    │
  S4 theo dõi file └────────────────────────────────────┬──────────────────────────────────────────┘
  S5 publish                                            │ sự kiện (đã che)
  S6 clipboard (opt-in)                                  ▼
  S7 kiểm định kỳ        tsuguard-agent (daemon người dùng): hàng đợi, khử trùng lặp, giới hạn tần suất,
  S8 tư thế máy           SQLite (chỉ dữ liệu đã che), nhật ký thay đổi
                                                        │
                       ┌────────────────────────────────┼─────────────────────────────┐
                       ▼                                ▼                             ▼
             Windows: toast (AUMID)        Linux: D-Bus Notifications      macOS: UNUserNotificationCenter
                       ▲
         WSL ──────────┘ cầu nối: agent trong WSL gọi `tsuguard.exe notify` qua interop (JSON đã che, qua stdin),
                         không mở cổng mạng
                       ▼
             Ứng dụng khay (Tauri 2 + React/TS): danh sách sự kiện, thao tác xử lý
```

### 3.1. Các thành phần (Cargo workspace, theo mẫu `tsucwico`)

| Crate / thư mục | Vai trò |
| --- | --- |
| `crates/tsuguard-core` | Lõi phát hiện, mô hình sự kiện, che/vân tay, chính sách. Không I/O mạng. |
| `crates/tsuguard-sensors` | S1-S8; mỗi cảm biến một module, bật/tắt bằng feature + cấu hình |
| `crates/tsuguard-agent` | Daemon: lịch quét, theo dõi file (`notify`), IPC, SQLite, nhật ký thay đổi |
| `crates/tsuguard-notify` | Trừu tượng thông báo + 3 backend + cầu nối WSL |
| `crates/tsuguard-cli` | `tsuguard scan / hook / doctor / install / uninstall / audit / allow` |
| `app/src-tauri` + `ui/` | Ứng dụng khay. Không mặc định build, giống `tsucwico` |
| `rules/` | Quy tắc TsuDEV riêng (khóa updater Tauri/minisign, khối GPG, `.jks`, chuỗi kết nối Neon/Supabase, token Zalo...) |
| `testdata/regression/` | Tái hiện R1-R7 bằng secret **giả** có cùng hình dạng |

### 3.2. Các cảm biến

| Mã | Cảm biến | Cơ chế | Hành vi mặc định |
| --- | --- | --- | --- |
| S1 | Cổng Git | `hook.tsuguard.event = pre-commit, pre-push` + `hook.tsuguard.command = tsuguard hook git` trong gitconfig toàn cục (Git ≥ 2.54). Git cũ hơn: chỉ hướng dẫn, không ghi đè. | pre-commit: cảnh báo. pre-push sang repo public kèm phát hiện độ tin cậy cao: chặn, có lối vượt rõ ràng `TSUGUARD_ALLOW=<vân tay>` |
| S2 | Cổng agent AI | Hook của Claude Code: `PreToolUse` (Bash, Write, Edit) và `UserPromptSubmit`. Hook đồng bộ, chặn bằng mã thoát 2. Sau này thêm Codex CLI, Copilot CLI nếu có cơ chế hook. | Chặn lệnh đẩy secret ra ngoài (`gh gist create`, `curl -d` có secret...); cảnh báo khi prompt chứa secret |
| S3 | Shell | bash/zsh: preexec; PowerShell: `PSReadLine AddToHistoryHandler` | Cảnh báo + giữ dòng lệnh đó khỏi file history |
| S4 | Theo dõi file | `notify` trên các thư mục gốc dự án đã khai báo | Cảnh báo khi secret xuất hiện trong file **không** bị gitignore |
| S5 | Publish | Bắt `npm publish`, `cargo publish`, `docker push`, `gh release upload` qua S2/S3; quét đúng nội dung sắp phát hành (`npm pack --dry-run`...) | Chặn khi độ tin cậy cao |
| S6 | Clipboard | Theo dõi clipboard của hệ điều hành | **Tắt mặc định**; bật phải qua màn hình đồng ý riêng |
| S7 | Kiểm định kỳ | Quét lịch sử mọi repo (như phiên 19/11), quyền file, vị trí khóa ký, dump CSDL, độ phủ của `.gitignore`, trạng thái public/private qua `gh` nếu có | Báo cáo tuần |
| S8 | Tư thế máy (Windows, chỉ đọc) | Autorun/scheduled task mới so với lần trước, chỉ báo PUP/proxyware đã biết, Defender có bật không | Chỉ báo, **không phải antivirus**, không tự xóa gì |
| S9 | Vệ sinh dev | Thư mục build vượt ngưỡng, VHDX của WSL chưa bật sparse | Gợi ý lệnh dọn; chỉ dọn khi người dùng bấm |

## 4. Lựa chọn công nghệ (ghi vào `docs/ARCHITECTURE.md` mục Tech Stack khi khởi tạo)

- **Rust** cho lõi, daemon và CLI. Theo `LANGUAGE_SELECTION.md` thì Rust là ⭐ ở hạng mục "công cụ hệ thống, khi an
  toàn bộ nhớ quan trọng". Đây là phần mềm xử lý secret và chạy ngầm liên tục, đúng trường hợp đó. Cùng stack với
  `tsucwico`, `tsuscan`, `lotus-share`. Phương án đã cân nhắc: C# (⭐ cho ứng dụng Windows, nhưng đa nền tảng chạy
  ngầm kém hơn và nặng hơn); Go (dùng thẳng được SDK Betterleaks, nhưng lệch khỏi stack của hệ sinh thái).
- **Tauri 2 + TypeScript/React** cho ứng dụng khay (✅, "khi Electron quá nặng").
- **Lõi phát hiện**, quyết định sau spike P0-2:
  - Phương án A: nhúng crate `kingfisher-scanner` (Apache-2.0, Rust, khoảng 500 quy tắc, engine Vectorscan). Rủi
    ro: Vectorscan có build được trên Windows MSVC/ARM64 không, và kích thước file nhị phân.
  - Phương án B: engine tự viết bằng `regex` + `aho-corasick`, đọc bộ quy tắc TOML của **Betterleaks** (MIT, do tác
    giả gốc của gitleaks duy trì, tương thích `.gitleaks.toml`). Đơn giản, đa nền tảng chắc chắn.
  - **Không nhúng TruffleHog** (AGPL-3.0, không hợp với giấy phép MIT của sản phẩm).
  - Xác minh secret còn sống (gọi API nhà cung cấp) là phần cộng thêm có điều kiện, tắt mặc định.
- **Lưu trữ**: SQLite (`rusqlite`, đóng gói kèm). Kho khóa: `keyring` (Windows Credential Manager, macOS Keychain,
  Secret Service).
- **Chạy ngầm**: Windows dùng mục Run trong HKCU (không cần admin); Linux dùng `systemd --user`, dự phòng XDG
  autostart; macOS dùng `SMAppService` (login item).

## 5. Tuân thủ pháp luật và chính sách nền tảng

- **Luật An ninh mạng số 116/2025/QH15** (hiệu lực 01/7/2026) và **Luật Bảo vệ dữ liệu cá nhân số 91/2025/QH15**
  (hiệu lực 01/01/2026). Cách đáp ứng bằng thiết kế: xử lý hoàn toàn trên máy, không thu thập hay truyền dữ liệu cá
  nhân đi đâu, tối thiểu hóa dữ liệu (chỉ lưu bản che), cảm biến xâm phạm riêng tư (clipboard, shell) phải có đồng ý
  rõ ràng và tắt được. Có `PRIVACY.md` mô tả chính xác máy lưu gì. Nghị định hướng dẫn và xử phạt (một nguồn nhắc
  NĐ 330/2026/NĐ-CP, chưa đối chiếu nguyên văn): **cần chuyên gia pháp lý xác nhận trước khi phát hành**, đây không
  phải tư vấn pháp lý.
- **Microsoft**: ký Authenticode miễn phí qua SignPath Foundation (cần giấy phép OSI, nên dùng MIT); winget theo
  `PACKAGING.md`; không hành vi giống mã độc (không tự ẩn, không tắt antivirus, có gỡ cài đặt sạch).
- **Apple**: thông báo và login item trên macOS cần app bundle đã ký và notarize, mà điều đó đòi Apple Developer
  Program (trả phí hằng năm). **Mâu thuẫn với ràng buộc 0 đồng** nên phải đi quy trình ngoại lệ tại
  `LANGUAGE_SELECTION.md` mục 7, hoặc tạm phát hành macOS qua Homebrew dạng CLI không ký và nói rõ hạn chế. Chủ dự án
  quyết định.
- **Chuỗi cung ứng** (`SECURITY_BASELINE.md` mục 5): `cargo-deny`, `cargo-audit`, `cargo-vet`; SBOM CycloneDX;
  GitHub Artifact Attestations (SLSA provenance); `SHA256SUMS`; updater xác minh chữ ký; OpenSSF Scorecard; fuzz lõi
  phát hiện bằng `cargo-fuzz`.

## 6. Lộ trình

| Giai đoạn | Nội dung | Tiêu chí xong |
| --- | --- | --- |
| **P-1** | Ứng phó sự cố (`INCIDENT-RUNBOOK.md`), máy sạch, khóa mới | Runbook giai đoạn A-C đã tick hết |
| **P0** | Khởi tạo repo theo `ONBOARDING.md`, đồng bộ bộ quy ước, ADR-0001 tên, `ARCHITECTURE.md`, mô hình mối đe dọa (STRIDE). Spike: **P0-1** cầu nối thông báo WSL → toast Windows; **P0-2** Kingfisher trên Windows so với engine B (độ phủ, tốc độ, kích thước); **P0-3** hook config của Git 2.54 sống chung husky/lefthook (WSL đang ở Git 2.53, cần nâng) | 3 spike có kết luận ghi ADR |
| **P1** | `tsuguard-core` + `tsuguard scan` (thư mục, lịch sử git, staged) | R1, R2, R4, R5 bị bắt; benchmark trên bộ dữ liệu công khai (CredData) đạt ngưỡng chốt ở P0; fuzz 1 giờ không crash |
| **P2** | S1 cổng Git + S2 hook Claude Code + `install/uninstall` có nhật ký | Gỡ cài đặt khôi phục đúng từng byte gitconfig và `settings.json`; husky trong `tsudev` vẫn chạy |
| **P3** | Daemon + thông báo Windows/Linux/WSL + S4 theo dõi file | Thông báo hiện trong < 2 giây; không lộ secret trong thông báo, log, SQLite (kiểm bằng test grep) |
| **P4** | Ứng dụng khay Tauri: danh sách sự kiện, thêm vào `.gitignore`, đánh dấu dương tính giả, hướng dẫn thu hồi theo từng nhà cung cấp | WCAG 2.1 AA, token giao diện theo `DESIGN_SYSTEM.md` |
| **P5** | S3 shell, S5 publish, S6 clipboard (opt-in) | Màn hình đồng ý + `PRIVACY.md` |
| **P6** | S7 kiểm định kỳ, S8 tư thế máy, S9 vệ sinh dev | R3, R6, R7 bị bắt |
| **P7** | macOS, đóng gói (winget, Scoop, APT/RPM, Homebrew), ký số, website `guard.tsudev.com` | Checklist `PACKAGING.md` mục 9 |

## 7. Những việc KHÔNG làm (để không phình phạm vi)

- Không làm antivirus/EDR. S8 chỉ báo, việc diệt để Defender hoặc công cụ chuyên dụng.
- Không chặn mạng, không giải mã HTTPS.
- Không gửi secret hay mã nguồn lên dịch vụ đám mây nào (kể cả để "xác minh"), trừ khi người dùng bật xác minh trực
  tiếp với chính nhà cung cấp của secret đó.
- Không tự viết lại lịch sử git hay tự force-push. Chỉ hướng dẫn.

## 8. Câu hỏi còn mở cho chủ dự án

1. macOS: xin ngoại lệ trả phí Apple Developer, hay tạm phát hành dạng CLI không notarize?
2. Có chấp nhận chặn (không chỉ cảnh báo) ở pre-push sang repo public không? Đề xuất: có, kèm lối vượt rõ ràng.
3. Phạm vi agent AI ngoài Claude Code: Codex CLI, GitHub Copilot CLI, Cursor?

## Nguồn tham khảo (tra 19/11/2026)

- Kingfisher: https://github.com/mongodb/kingfisher
- Betterleaks: https://github.com/betterleaks/betterleaks
- So sánh các trình quét: https://appsecsanta.com/secret-scanning-tools, https://www.cybedefend.com/en/blog/open-source-secret-scanning-tools
- Hook khai báo qua config của Git 2.54: https://git-scm.com/docs/git-hook, https://www.collabora.com/news-and-blog/news-and-events/git-hooks-upgraded-whats-new-git-254-and-coming-255.html
- Hook của Claude Code: https://code.claude.com/docs/en/hooks
- Luật 116/2025/QH15: https://thuvienphapluat.vn/van-ban/Cong-nghe-thong-tin/Law-116-2025-QH15-Cybersecurity-688491.aspx
- Luật 91/2025/QH15: https://thuvienphapluat.vn/van-ban/Bo-may-hanh-chinh/Law-91-2025-QH15-Personal-Data-Protection-665440.aspx

---

# Checklist theo Phase (nguồn sự thật tiến độ, thêm 26/11/2026)

> Mỗi ngữ cảnh làm MỘT Phase. Xong ⇒ tick, cập nhật `logs/STATE.md`, commit cục bộ (ADR-0002), dừng.

## Phase P-1 - Ứng phó sự cố (👤 chủ dự án, từ thiết bị sạch)

- [x] Thu bằng chứng + dừng tiến trình `infatica_agent.exe` (agent, 26/11; `docs/INCIDENT-RUNBOOK.md` mục 0)
- [x] Tắt task `\infatica` bằng quyền admin (agent qua UAC do chủ dự án bấm, 26/11 23:05; trạng thái Disabled, tệp mã độc còn)
- [ ] 👤 Runbook giai đoạn A (cách ly), B (xoay vòng bí mật 1-6), C (cài lại Windows sạch, WSL sparse)
- [ ] Khoá ký Tsu Guard sinh mới trên máy sạch, chỉ ở GitHub Actions secret / token phần cứng

Nghiệm thu: runbook A-C tick hết; `tasklist` không có `infatica`; `systeminfo` cho ngày cài Windows sau 26/11/2026.

## Phase P0a - Tài liệu nền (cục bộ, ADR-0002)

- [x] `git init` cục bộ, đồng bộ `.standards` v8.3.0, `.gitignore` base+rust+node, `logs/STATE.md`, `logs/LOCKS.md`
- [x] `AGENTS.md` (phần B có chặn đầu ADR-0002)
- [x] ADR-0001 tên Tsu Guard; ADR-0002 phát triển cục bộ khi máy bị nhiễm
- [x] `docs/ARCHITECTURE.md` (Tech Stack), `docs/THREAT_MODEL.md` (STRIDE)
- [x] Ghi kết quả các phiếu SEC1/AV1/QR1/UI2/01

Nghiệm thu: `./scripts/check-standards.sh` không báo lỗi ở mục áp dụng được khi chưa có mã; commit cục bộ.

## Phase P1a - Cảm biến S8 tối thiểu + lịch sử phát hiện chống sửa trộm (kéo lên trước vì sự cố đang diễn ra)

> Chủ dự án yêu cầu 26/11/2026: "mọi mã độc/vấn đề/lỗ hổng đều được nhận diện và ghi vào lịch sử phần mềm để người
> dùng biết". Lấy một phần S8 (P6) + lịch sử sự kiện (P3) làm trước, không đổi phạm vi các Phase khác.

- [x] Workspace Cargo (`crates/tsuguard-core`, `crates/tsuguard-cli`), `unsafe_code = forbid`, `unwrap/expect = deny`
- [x] Bộ IOC TOML đóng gói sẵn `rules/ioc/infatica-kmspico-2026.toml` (mã băm, đường dẫn, tiến trình, task, Run, mạng)
- [x] Thu ảnh chụp Windows chỉ đọc (WSL interop hoặc chạy thẳng): `tasklist`, `schtasks /query`, `netstat`, `reg query`, băm tệp
- [x] Lịch sử JSONL chỉ ghi thêm, chuỗi băm SHA-256, khoá tệp, quyền 600/700; sự kiện mở/đóng/quét
- [x] `tsuguard posture [--json] [--no-record]`, `tsuguard history [--all] [--verify]`
- [x] Test: tái hiện sự cố thật (đủ 5 loại tín hiệu), máy sạch không báo nhầm, id ổn định khi PID đổi, phát hiện sửa/xoá mục,
      đầu vào rác không panic

Nghiệm thu (26/11/2026): chạy thật trên máy này bắt 10 dấu hiệu (5 tệp khớp băm, 4 thư mục, task `\infatica`); quét lại
không ghi trùng; `history --verify` = 0; sửa một mục trên bản sao ⇒ báo dòng 3, mã 2. clippy `-D warnings`, 14 test,
`cargo machete`, `cargo audit`, gitleaks, `check-standards.sh` đạt.

Còn lại cho P3/P6 (không phải nợ của P1a): HMAC chuỗi với khoá trong kho khoá hệ điều hành + mốc neo ngoài (chống cắt
đuôi/viết lại toàn bộ), thông báo nổi, chạy định kỳ, cập nhật bộ IOC có chữ ký, giảm thời gian quét (~15 giây, chủ yếu
`schtasks /v`), ghi sự kiện khi trạng thái task đổi (Running ⇒ Ready).

## Phase P0b - Ba spike (cục bộ)

- [x] P0-1 cầu nối WSL → toast Windows (stdin JSON đã che, không argv) ⇒ ADR-0003
- [x] P0-2 engine phát hiện A (kingfisher) vs B (regex + aho-corasick + TOML gitleaks): độ phủ, tốc độ, kích thước, build
      Linux (Windows MSVC kiểm lại trên máy sạch) ⇒ ADR-0004
- [x] P0-3 hook khai báo qua config Git ≥ 2.54 sống chung husky/lefthook (thử bằng Git for Windows 2.55, WSL đang 2.53)
      ⇒ ADR-0005
- [x] Chốt ngưỡng benchmark cho P1 (độ phủ/độ chính xác trên bộ dữ liệu công khai, thời gian hook)

Nghiệm thu: 3 ADR có số đo; mã spike nằm trong `spikes/` (không vào workspace chính).

Nghiệm thu (26/11/2026): ADR-0003 (toast: một-lần p50 897 ms, thường trực p50 9 ms, argv 0 lộ, chuỗi độc 4/4), ADR-0004 (chọn engine B: độ phủ 92,1 % = gitleaks, 125 MB/s, 2,15 MB; ngưỡng P1 ở mục 6), ADR-0005 (`[hook]` Git 2.56.1: 9/9 với husky trên Windows + Linux, 9/9 với lefthook; Git 2.53 bỏ qua im lặng). Ngưỡng benchmark P1: ADR-0004 mục 6. clippy `-D warnings` đạt cho cả hai crate spike.


## Phase P1 - Lõi phát hiện + `tsuguard scan`

- [ ] Workspace Cargo, `crates/tsuguard-core` (`#![forbid(unsafe_code)]`, kiểu `Secret` không in được, che + HMAC)
- [ ] `crates/tsuguard-cli`: `scan <thư mục>`, `scan --staged`, `scan --history`
- [ ] `testdata/regression/` R1, R2, R4, R5 (secret giả) + `testdata/hostile/`
- [ ] Fuzz 1 giờ không crash; clippy `-D warnings`, `cargo machete`, `cargo deny`

Nghiệm thu: theo bảng mục 6 (P1).

Các Phase P2-P7: theo bảng mục 6; chi tiết hoá checklist khi bắt đầu Phase đó.
