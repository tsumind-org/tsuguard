# Tsu Guard - Kế hoạch xây dựng (bản 1, 19/11/2026)

> Tên hiển thị **Tsu Guard**, định danh máy `tsuguard`, repo dự kiến `tsumind-org/tsuguard` (đã kiểm 19/11/2026: tên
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
3. Repo `tsumind-org/tsuguard` chỉ tạo sau bước 1, sau đó bật ngay secret scanning, push protection và ruleset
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
| S2 | Cổng agent AI | Hook của Claude Code: `PreToolUse` (Bash, Write, Edit) và `UserPromptSubmit`. Hook đồng bộ, chặn bằng mã thoát 2. Chỉ Claude Code (PLAN mục 8.3, 26/11/2026). | Chặn lệnh đẩy secret ra ngoài (`gh gist create`, `curl -d` có secret...); **chặn** prompt chứa secret mức cao trở lên, cảnh báo mức thấp hơn (chủ dự án chốt 27/11/2026, ADR-0007) |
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
  - **Không nhúng TruffleHog** (quyết định cũ theo giấy phép MIT; giữ nguyên sau khi sản phẩm chuyển AGPL-3.0, ADR-0017).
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
- **Microsoft**: ký Authenticode miễn phí qua SignPath Foundation (cần giấy phép OSI; AGPL-3.0 đạt); winget theo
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
| **P7** | macOS, đóng gói (winget, Scoop, APT/RPM, Homebrew), ký số, website: Phase PW | Checklist `PACKAGING.md` mục 9 |

## 7. Những việc KHÔNG làm (để không phình phạm vi)

- Không làm antivirus/EDR. S8 chỉ báo, việc diệt để Defender hoặc công cụ chuyên dụng.
- Không chặn mạng, không giải mã HTTPS.
- Không gửi secret hay mã nguồn lên dịch vụ đám mây nào (kể cả để "xác minh"), trừ khi người dùng bật xác minh trực
  tiếp với chính nhà cung cấp của secret đó.
- Không tự viết lại lịch sử git hay tự force-push. Chỉ hướng dẫn.

## 8. Câu hỏi cho chủ dự án - ĐÃ TRẢ LỜI 26/11/2026

1. **macOS**: xin ngoại lệ trả phí Apple Developer theo `LANGUAGE_SELECTION.md` mục 7 với lý do dự án phi lợi nhuận, mã
   nguồn mở, mục tiêu 0 đồng. Không được duyệt ⇒ phát hành macOS dạng **CLI không notarize** (Homebrew), ghi rõ hạn chế
   (không toast/login item gốc). Lưu ý khi xin (P7): chương trình miễn phí của Apple chỉ áp dụng cho *tổ chức* phi lợi
   nhuận/giáo dục/nhà nước có tư cách pháp nhân, không áp dụng cho cá nhân làm mã nguồn mở ⇒ chuẩn bị sẵn nhánh CLI.
2. **pre-push sang repo public**: **chặn** khi phát hiện thuộc mức *nghiêm trọng* - có nguy cơ xâm nhập/làm hỏng codebase,
   đánh cắp dữ liệu hay luồn sâu vào mã nguồn (secret độ tin cậy cao, khoá riêng/khoá ký, ...). Mức chấp nhận được ⇒ chỉ
   **cảnh báo**. Cơ chế cấu hình phải đầy đủ, chuyên nghiệp: chính sách theo mức (`block`/`warn`/`off`) ghi đè được theo
   luật, theo repo, theo remote/đích; cấu hình toàn cục + `.tsuguard.toml` trong repo (repo chỉ được *siết*, nới phải qua
   cấu hình toàn cục của người dùng); lối vượt từng phát hiện `TSUGUARD_ALLOW=<vân tay>` có ghi nhật ký; `tsuguard policy
   explain` cho biết vì sao chặn. Thiết kế chi tiết ở P2. Phạm vi "virus/mã độc trong mã nguồn" vượt quá cảm biến secret
   hiện có (mục 7: không làm antivirus) ⇒ P2 chỉ thêm *chỉ báo chuỗi cung ứng* rẻ và chắc (tệp thực thi/nhị phân lạ mới
   thêm, hook Git/`.husky` hay workflow CI bị sửa, script cài đặt `postinstall` mới) ở mức cảnh báo; mở rộng hơn phải ADR.
3. **Agent AI**: hiện chỉ **Claude Code**. Codex CLI/Copilot CLI/Cursor không nằm trong lộ trình chặng 1-2.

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
- [⏸] 👤 (hoãn tới 02/2027, xem "Phase P-1r" cuối tệp) Runbook giai đoạn A (cách ly), B (xoay vòng bí mật 1-6), C (cài lại Windows sạch, WSL sparse)
- [⏸] (hoãn tới 02/2027) Khoá ký Tsu Guard sinh mới trên máy sạch, chỉ ở GitHub Actions secret / token phần cứng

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


## Lộ trình tới khi xong (chốt 26/11/2026)

Chủ dự án dự kiến **ngắt mạng + cài lại Windows vào 02/2027**. Vì vậy chia hai chặng:

- **Chặng 1 (từ nay tới 02/2027, trên máy hiện tại, ADR-0002):** P1 → P2 → P3 → P4a → P5 → P6. Chỉ cục bộ: không remote,
  không push, không token, không khoá ký, không build bản phát hành, không đưa dữ liệu máy lên mạng. Được tải phụ thuộc
  công khai có ghim phiên bản. Mỗi Phase: test + clippy `-D warnings` + `cargo machete` + `cargo audit` + gitleaks staged
  + `scripts/check-standards.sh` + commit cục bộ.
- **Chặng 2 (sau khi cài lại, 02/2027 trở đi):** P-1r → P-1b chuyển máy → P4b → P7.

Quy tắc chung cho mọi phiên ở chặng 1:
- Đầu phiên: kiểm Infatica (AGENTS.md B.0) + `cargo run -q -p tsuguard -- posture`; số phát hiện **tăng** (task bật lại,
  tiến trình chạy lại, tệp mới) ⇒ dừng, báo chủ dự án trước khi làm Phase.
- Không cài gì vào config thật của máy (`~/.gitconfig`, `~/.claude/settings.json`, profile shell) nếu chủ dự án chưa
  đồng ý rõ: test dùng `GIT_CONFIG_GLOBAL`/`HOME` tạm.
- Không dọn/xoá dữ liệu đĩa: dung lượng đĩa do tsudisk/tsucwico lo (chủ dự án, 26/11/2026). S9 chỉ báo + gợi ý.
- PLAN mục 8 đã trả lời (26/11/2026): (1) macOS xin ngoại lệ Apple Developer, không được thì CLI không notarize;
  (2) pre-push public: chặn mức nghiêm trọng, cảnh báo phần còn lại, chính sách cấu hình được đầy đủ; (3) chỉ Claude Code.

## Phase P1 - Lõi phát hiện + `tsuguard scan` (chặng 1)

Theo ADR-0004 (engine B). Mã spike `spikes/p0-2-engine/` chỉ để tham khảo: viết lại sạch trong workspace, có test.

- [x] `crates/tsuguard-core/src/secret.rs`: kiểu `Secret` (không `Debug`/`Display` lộ giá trị, `zeroize` khi drop), che
      (`loại + tiền tố công khai + độ dài`), vân tay HMAC-SHA256 (khoá cục bộ tạm trong tệp 600; kho khoá hệ điều hành ở P3)
- [x] `crates/tsuguard-core/src/rules/`: nạp TOML tương thích gitleaks (bản ghim v8.30.1 + sha256, `include_str!`), lớp
      `go_to_rust`, lọc aho-corasick, entropy, allowlist toàn cục/theo luật (`regexTarget`, `condition`, `stopwords`)
- [x] Luật riêng Tsu Guard (lớp kiểm hình thức): checksum CRC32 token GitHub, cặp AWS key id + secret, cấu trúc PEM, URI
      CSDL có mật khẩu, Azure `AccountKey`, mật khẩu chung có ngữ cảnh
- [x] Ngữ cảnh + chấm điểm: tệp đã gitignore? đã tracked? độ tin cậy cao/trung bình/thấp; `.gitleaksignore` +
      `.tsuguard.toml` (bỏ qua theo vân tay)
- [x] `crates/tsuguard-cli`: `tsuguard scan <thư mục>`, `scan --staged`, `scan --history` (đọc git bằng `gix` hoặc gọi `git`
      chỉ đọc), đầu ra người đọc + `--json` (không bao giờ có giá trị), mã thoát 0/1/2
- [x] `testdata/regression/` R1, R2, R4, R5 bằng secret **giả** có hình dạng thật (`...NOT-REAL`/`EXAMPLE` khi định dạng
      cho phép; không thì sinh lúc chạy test như `gen_corpus.py`); `testdata/hostile/` (tệp khổng lồ, nhị phân, UTF-16,
      dòng 1 MB, symlink vòng, tên tệp độc)
- [x] Bộ chấm điểm `cargo xtask bench` (hoặc `tests/bench`): chạy `gen_corpus.py` seed 20261126 + quét mã crate công khai
- [x] CredData: tải bản công khai có ghim commit/sha256 vào thư mục ngoài repo; đo F1 của Tsu Guard và gitleaks 8.30.1;
      ghi số vào `docs/adr/0006-*.md` (nếu giấy phép bộ dữ liệu không cho dùng thì ghi lý do + thay bằng bộ khác)
- [x] Fuzz (`cargo fuzz`, nightly cục bộ) parser luật + scanner 1 giờ không crash; `cargo deny` (giấy phép + nguồn)

Tiến độ 27/11 (mốc 3): 9/9 mục.
- Bộ giả (`tests/bench/run.sh`): độ phủ 100 % (gitleaks 92,1 %), 0 báo nhầm; CLI 3,2 MB; nạp engine 10 ms.
- CredData (ADR-0006): F1 61,6 % vs gitleaks 58,9 % (nghiêm 61,0 vs 58,3) ⇒ đạt.
- Fuzz 1 giờ, 3 target song song (`fuzz/run.sh`): `scan_bytes` 1,09 triệu lượt, `rules_toml` 197 nghìn, `parse_patch`
  4,3 triệu; 0 crash. `cargo deny check`: advisories/bans/licenses/sources ok.
- Tối ưu cuối: lọc từ khoá aho-corasick chuyển sang DFA (đo bằng example `profile_rules`: lọc từ khoá 4,4 s → 1,1 s
  trên 400 MB; CPU quét toàn bộ 30,5 → 19,6 CPU-s), khởi động vẫn 10 ms, RAM +0,5 MB; F1 CredData và độ phủ không đổi.
- Đo cuối (máy vẫn bận, load ~8): tốc độ **101 MB/s** (1 177 MB, 91 566 tệp, 11,7 s; lúc load 7 có lần 116 MB/s);
  hook staged 1 MB **p50 144 ms, p95 236 ms**; 2,9 MB (tham khảo) p95 340 ms; RAM đỉnh 213 MB.

Đã đạt toàn bộ tiêu chí nghiệm thu dưới đây (27/11/2026).

Nghiệm thu: ngưỡng ADR-0004 mục 6 (độ phủ bộ giả ≥ 98 %, 0 báo nhầm âm tính, F1 CredData ≥ gitleaks, ≥ 100 MB/s, hook
staged ≤ 1 MB p95 ≤ 300 ms, CLI ≤ 10 MB) + R1, R2, R4, R5 bị bắt + fuzz 1 giờ + cổng kiểm chung.

## Phase P2 - S1 cổng Git + S2 hook Claude Code + `install/uninstall` (chặng 1)

Theo ADR-0005. Cần Git ≥ 2.54 trong WSL (đang 2.53).

- [x] Git ≥ 2.54 trong WSL: 👤 ưu tiên chủ dự án `sudo add-apt-repository ppa:git-core/ppa && sudo apt install git`; nếu
      chưa, agent build Git từ tarball kernel.org (kiểm `sha256sums.asc`) vào `~/.local/opt/git-<bản>` chỉ để test
      - 27/11: build Git 2.56.1 vào `~/.local/opt/git-2.56.1` (sha256 khớp, chữ ký GPG "Kernel.org checksum autosigner"
        hợp lệ). Git không truyền tên sự kiện cho hook khai báo ⇒ phân biệt qua tham số (pre-push: `<remote> <url>`).
- Tiến độ 27/11: mốc 1 xong - `policy.rs` (ADR-0007), nguồn cấu hình người dùng/repo + chế độ nghiêm, `scan_revs`,
  tín hiệu R2/chuỗi cung ứng (`scan/signals.rs`). Mốc 2 xong - `tsuguard hook git` (fail-open, timeout, bypass ghi nhật ký) + `policy explain` + `tests/gate.rs` (R1 chặn, private chỉ chặn critical, repo không giấu được, sống chung husky/lefthook, `enabled=false`). Mốc 3 xong - `hook claude` (chặn egress/prompt, không bản che), `install|uninstall` (sao lưu + sha256, gỡ đúng từng byte, lệch thì gỡ phần mình), posture liệt kê repo tắt cổng; 9 test tích hợp. Kế: mốc 4 nghiệm thu husky thật (`scripts/p2-acceptance.sh`) + tài liệu.
- [x] `tsuguard hook git <event>`: pre-commit quét staged (cảnh báo), pre-push quét các commit sắp đẩy (chặn khi repo public
      + độ tin cậy cao; lối vượt `TSUGUARD_ALLOW=<vân tay>`); R2: số tệp bất thường, đường dẫn tuyệt đối `C:\Users\...`,
      profile trình duyệt
- [x] Chính sách chặn/cảnh báo (PLAN mục 8.2): mức `critical/high/medium/low` → `block/warn/off`, ghi đè theo luật, repo,
      remote/đích (public/private/không rõ); cấu hình toàn cục + `.tsuguard.toml` (repo chỉ siết, không nới); lối vượt
      `TSUGUARD_ALLOW=<vân tay>` ghi nhật ký; `tsuguard policy explain`; chỉ báo chuỗi cung ứng (nhị phân mới, sửa hook
      Git/`.husky`/workflow CI, `postinstall` mới) mức cảnh báo
- [x] Tin cậy cấu hình trong repo (phát hiện ở P1): `.tsuguard.toml`/`.gitleaksignore` nằm trong repo bị quét nên repo độc
      có thể tự `scan.exclude`, `[[allow]]`, `max_file_bytes = 0` để giấu secret. Ở cổng pre-push public: cấu hình repo
      KHÔNG được bỏ qua phát hiện mức nghiêm trọng (chỉ cấu hình toàn cục của người dùng mới nới được), và luôn báo số
      phát hiện bị cấu hình repo bỏ qua
- [x] `tsuguard hook claude`: hook `PreToolUse` (Bash/Write/Edit) + `UserPromptSubmit` của Claude Code, mã thoát 2 khi chặn,
      thông điệp không chứa giá trị; sống chung hook `noleak-guard.py` sẵn có (không thay thế nó)
- [x] `tsuguard install|uninstall [--git] [--claude] [--dry-run]`: kiểm phiên bản Git, sao lưu tệp + sha256 vào nhật ký cài
      đặt (`~/.local/share/tsuguard/install-log.jsonl`), tự kiểm sau cài (`git hook list pre-commit`), gỡ khôi phục đúng
      từng byte; lệch thì báo, giữ bản sao lưu
- [x] `tsuguard posture` liệt kê repo đặt `hook.tsuguard.enabled=false`
- [x] Test tích hợp với `GIT_CONFIG_GLOBAL`/`HOME` tạm: husky (bản sao cục bộ của `tsudev`, không push), lefthook, repo trơn;
      `settings.json` Claude Code giả
- [⏸] 👤 Chủ dự án quyết định có cài thật lên máy này trước 02/2027 không (mặc định: KHÔNG, chỉ test)

Kết quả 27/11/2026: ĐẠT. `cargo test --workspace` (gồm 9 test tích hợp `tests/gate.rs` với Git 2.56.1),
`scripts/p2-acceptance.sh` 12/12 (husky thật trong bản sao nông của `tsudev`: lint-staged + chặn push main vẫn chạy,
khoá riêng bị chặn ở pre-push sang remote giả lập public, gỡ trả gitconfig đúng từng byte, repo gốc không bị đụng),
clippy/machete/audit/deny sạch (thêm giấy phép Zlib cho foldhash qua `serde_json/preserve_order`), lượt commit có hook
0,29 s. Chưa cài thật lên máy (mục ⏸). Đã kiểm: `install --dry-run` trên máy thật không ghi gì.

Nghiệm thu (PLAN mục 6): gỡ cài đặt khôi phục đúng từng byte gitconfig và `settings.json`; husky trong bản sao `tsudev`
vẫn chạy; R1 bị chặn ở pre-push (repo public giả lập bằng cấu hình test).

## Phase P3 - Daemon + thông báo + S4 theo dõi tệp (chặng 1)

Theo ADR-0003.

- [x] `crates/tsuguard-agent`: daemon người dùng
      (27/11: `daemon.rs`, `queue.rs`, `ipc.rs`; unit `tsuguard daemon --print-unit`, KHÔNG cài thật trên máy này;
      Windows Task Scheduler + named pipe ⇒ P4b/P7) (systemd `--user` trên Linux/WSL; Windows: Task Scheduler khi đăng nhập
      ở P7), hàng đợi, khử trùng lặp theo vân tay, giới hạn tần suất, IPC cục bộ (Unix socket 600 / named pipe có ACL)
- [x] SQLite chỉ chứa dữ liệu đã che; lịch sử chuỗi băm (P1a) chuyển sang HMAC với khoá trong kho khoá hệ điều hành
      (Secret Service/libsecret; DPAPI/Credential Manager trên Windows) + mốc neo
      - [x] Mốc 1 (27/11): HMAC + mốc neo 3 nơi + khoá bọc DPAPI (ADR-0008; Secret Service Linux thuần ⇒ P7)
      - [x] SQLite dữ liệu đã che (mốc 2, 27/11: `store.rs`, tệp 600, khử trùng lặp theo vân tay + nơi)
- [x] Thông báo: WSL → `powershell.exe` thường trực (ADR-0003: `-EncodedCommand`, stdin JSON, chỉ kiểu .NET, thời hạn chờ,
      khởi động lại); Linux thuần → `notify-send`/D-Bus; không tới được ⇒ ghi lịch sử, không im lặng
      (mốc 3 27/11: `notifier.rs`; đo thật lạnh 1,0-1,3 s, ấm ~11 ms, hồi phục sau `kill -9` 1,0-1,2 s; `notify-send` chỉ
      mang câu chung chung vì argv đọc được qua `/proc`; mọi cảnh báo vào lịch sử dạng `Event::Alert` kèm kênh)
- [x] S4: `notify` trên thư mục gốc dự án khai báo trong `~/.config/tsuguard/config.toml`; chỉ báo khi secret nằm trong tệp
      **không** bị gitignore (R4) (mốc 4: `watch.rs`, khoá `[posture] project_roots`; test đầu-cuối ghi tệp ⇒ toast 456-509 ms)
- [x] S8 chạy định kỳ trong daemon + sự kiện khi trạng thái task đổi (Ready ⇒ Disabled ⇒ biến mất) + kiểm header DLL
      PowerShell trong GAC (ISS-20261126-2315-954d) (mốc 4: `sensor8.rs`, mặc định 30 phút; `posture` CLI cũng kiểm GAC)
- [x] Test grep: giá trị secret giả không xuất hiện trong argv, log, SQLite, thông báo (`crates/tsuguard-cli/tests/daemon.rs`:
      argv, stdout/stderr, SQLite, lịch sử, mốc neo, IPC, payload toast; kể cả phần thân sau tiền tố)

Nghiệm thu: thông báo hiện < 2 giây (đo); test grep đạt; R4 bị bắt; daemon tự hồi phục khi powershell chết.

✅ Đạt 27/11/2026: toast lạnh 1,0-1,3 s / ấm 9-13 ms; ghi tệp ⇒ toast (đầu-cuối, giả) 456-509 ms; test grep `tests/daemon.rs`
đạt; R4 bắt (tệp gitignore không báo); daemon thật trên máy dev: giết powershell ⇒ dựng lại, toast kế 862 ms. Còn 👤 xác
nhận bằng mắt toast hiện (ADR-0003 mục 5).

## Phase P4a - Ứng dụng khay Tauri, bản Linux/WSLg (chặng 1)

- [x] `apps/tray` Tauri 2 + React/TS: danh sách sự kiện (đọc qua IPC, chỉ dữ liệu đã che), thêm vào `.gitignore`, đánh dấu
      dương tính giả (ghi vân tay vào `.tsuguard.toml`), hướng dẫn thu hồi theo từng nhà cung cấp (liên kết trang chính thức)
- [x] Token giao diện theo `.standards/docs/DESIGN_SYSTEM.md`; tiếng Việt có dấu; định dạng ngày DD/MM/YYYY
- [x] Kiểm WCAG 2.1 AA (axe/Playwright cục bộ), test React; `npm audit`; khoá phiên bản (`package-lock.json`)
- [x] Chỉ build dev/debug; KHÔNG build bản phát hành Windows (ADR-0002) - để P4b

Tiến độ:
- 02/12/2026 mốc 1 (IPC ghi): `add_gitignore {id}`, `mark_false_positive {id}` - daemon tự lấy đường dẫn do S4 lưu
  (cột `path`, SQLite P3 tự nâng cấp), kiểm tệp trong repo sau khi giải symlink, từ chối `.gitignore`/`.tsuguard.toml`
  là symlink, ghi nguyên tử, mẫu gitignore neo gốc + thoát glob, cảnh báo khi tệp đã được git theo dõi; mỗi lệnh ghi
  `Event::Action` vào lịch sử HMAC (cả khi bị từ chối). CLI `tsuguard agent gitignore|false-positive ID`; test đầu-cuối
  daemon mở rộng. Sửa test daemon chập chờn (chờ S4 sẵn sàng thay vì chỉ chờ socket).
- 02/12/2026 mốc 2-5 (khay): `apps/tray` Tauri 2.13 + React 19 + Vite 8 (phiên bản ghim, `package-lock.json`), cột `rule`
  + `revoke.rs` (hướng dẫn thu hồi theo nhà cung cấp, URL cố định), `revoke::for_ui` (bỏ vân tay/đường dẫn). Sửa lỗi tự
  phát hiện: badge chữ màu trạng thái < 4,5:1 trên nền sáng (đổi chữ `--text-primary`, viền màu trạng thái); hộp xác
  nhận dùng `autoFocus` của React ⇒ focus rơi sai nút và trả focus sai chỗ (đổi sang ref + focus sau `showModal`);
  hai bản `playwright-core` (1.65.0/1.65.2) làm lỗi kiểu ⇒ ghim `@playwright/test` 1.65.2.
- Nghiệm thu 02/12/2026: Vitest 9/9, Playwright + axe WCAG 2.1 AA 7/7 (sáng + tối), `tsc` sạch, `npm audit` 0 lỗ hổng,
  clippy `-D warnings` sạch cả hai workspace, test đầu-cuối daemon thật (phát hiện → toast giả → dữ liệu khay có hướng dẫn
  GitHub, không vân tay/đường dẫn/secret → thêm `.gitignore` + dương tính giả → lịch sử có `THAO TÁC`). Khởi chạy bản
  debug khay thật trên WSLg nối daemon tạm: chạy ổn định, biểu tượng khay tạo được. `tests/gate.rs` (P2) không chạy được
  trong phiên này vì bản Git 2.56.1 tự build ở `~/.local/opt` đã mất - lỗi môi trường, không do P4a.

Nghiệm thu: WCAG 2.1 AA đạt trên bản Linux; luồng "phát hiện → thông báo → mở khay → đánh dấu/thêm gitignore" chạy đầu-cuối.

## Phase P5 - S3 shell, S5 publish, S6 clipboard opt-in (chặng 1)

- [x] S3: bash/zsh `preexec` + PowerShell `PSReadLine AddToHistoryHandler`: cảnh báo, giữ dòng có secret khỏi history
      (test bằng `HOME` tạm, không sửa profile thật) - 02/12: `tsuguard shell init bash|zsh|pwsh`, `hook shell` (dòng lệnh
      qua stdin, cổng `shell`), `install --shell` (chỉ khi chọn rõ; gỡ trả đúng từng byte). bash: bẫy DEBUG lắp ở dấu
      nhắc đầu (bash giấu bẫy DEBUG trong `source`/hàm), nối bẫy sẵn có + bash-preexec, `history -d`; zsh: `zshaddhistory`
      trả 1; PowerShell: nối handler cũ. Test: bash thật, PowerShell 5.1 thật (WSL interop), zsh ⏸ máy chưa có zsh (👤)
- [x] S5: bắt `npm publish`, `cargo publish`, `docker push`, `gh release upload` qua S2/S3; quét đúng nội dung sắp phát
      hành (`npm pack --dry-run`, `cargo package --list`); chặn khi độ tin cậy cao - 02/12: `hook publish`, cổng `publish`
      (cao/nghiêm trọng ⇒ chặn, chế độ nghiêm). npm: đóng thật `npm pack --ignore-scripts` rồi bung; cargo: `package
      --list`; docker: `docker save` (cấu hình + lịch sử + từng lớp, > 2 GB chỉ cấu hình/lịch sử); gh: tệp đính kèm (bung
      kho nén) + tiêu đề/ghi chú. S3 = hàm bọc trong shell; S2 = tách lệnh Bash (`cd`, `&&`, `sudo`...). Quét không xét
      ngữ cảnh git (`Scanner::scan_detached`)
- [x] S6: clipboard **tắt mặc định**, bật qua màn hình đồng ý riêng trong khay; đối chiếu phiếu SEC1 - 02/12: daemon
      `clipboard.rs` (2 giây, chỉ khi nội dung đổi, giữ dấu băm trong bộ nhớ, mức ≥ trung bình, mỗi vân tay một lần;
      `wl-paste`/`xclip`), `consent.rs` (`consent.json` 600 gắn `PRIVACY_VERSION`; IPC bật phải kèm phiên bản khớp; CLI
      chỉ xem/rút; mọi thay đổi vào lịch sử HMAC). SEC1: S6 không sửa clipboard, cảnh báo nhắc xoá Win+V - khớp quy trình
      `tsu-nhan-bi-mat --dua-vao-clipboard` (ADR-0009 mục 2.3)
- [x] `PRIVACY.md` (dữ liệu nào đọc, giữ gì, không gửi gì) + màn hình đồng ý - 02/12: `PRIVACY.md` v1; khay mục "Quyền
      riêng tư" + hộp đồng ý bắt buộc tick, gửi `privacy_version`; ADR-0009; THREAT_MODEL T-I6, T-I7, T-E3
- [-] Agent AI khác (Codex CLI, Copilot CLI): BỎ - chủ dự án chốt chỉ Claude Code (mục 8.3, 26/11/2026)

Nghiệm thu (PLAN mục 6): màn hình đồng ý + `PRIVACY.md`; test cho từng cảm biến; clipboard không chạy khi chưa đồng ý.

## Phase P6 - S7 kiểm định kỳ, S8 tư thế máy đầy đủ, S9 vệ sinh dev (chặng 1)

- [x] S7: quét lịch sử mọi repo trong `~/projects` (chỉ đọc), quyền tệp bí mật, vị trí khoá ký (R3), dump CSDL (R5), độ phủ
      `.gitignore`; trạng thái public/private qua `gh` **chỉ khi** đã có `gh` đăng nhập sẵn - ở chặng 1 bỏ qua phần `gh`
      (ADR-0002); báo cáo tuần (Markdown cục bộ) - `tsuguard audit` + daemon 7 ngày; thêm kiểm `insteadOf` (T-T4)
- [x] S8 đầy đủ: autorun/scheduled task mới so với lần trước (mốc `posture-baseline.json`, `--accept-baseline`), Defender
      bật không, bộ IOC cập nhật được (`<cấu hình>/ioc/*.toml`, chưa ký - chữ ký ở P7) + bộ `proxyware-pup`, giảm thời
      gian quét 13 s ⇒ ~5 s (`schtasks /xml`; song song bị loại vì làm hỏng interop WSL)
- [x] S9: chỉ **báo + gợi ý lệnh** (thư mục build vượt ngưỡng, VHDX chưa sparse - R7); không tự xoá; ghi rõ phần dọn do
      tsudisk/tsucwico lo - `tsuguard hygiene` + trong báo cáo S7
- [x] Test R3, R6, R7 bằng dữ liệu giả (`crates/tsuguard-agent/tests/regression_p6.rs`, `regression.rs` r6)

Nghiệm thu (PLAN mục 6): R3, R6, R7 bị bắt.

## Phase PN - Khoảng trống `LANGUAGE_SELECTION.md` 5.2 (phiếu NN1, chặng 1)

Đối chiếu 02/12/2026. Đã đạt: Rust lõi + `[workspace.lints] unsafe_code = "forbid"` (không có khối `unsafe`), TypeScript
`strict` + `noUncheckedIndexedAccess` + `exactOptionalPropertyTypes` (khay), clippy `-D warnings` cục bộ, `cargo deny`,
`docs/THREAT_MODEL.md` (STRIDE), fuzz 3 target lõi (P1), ACL Tauri + CSP chặt, lockfile + phiên bản ghim. Khoảng trống:

- [x] Quy tắc 6 (crypto-agility): mục lịch sử `history.jsonl` thêm `v` + `alg` (`sha256`, `hmac-sha256`) - đọc được mục
      cũ không trường (coi là v1); blob khoá `history.key.dpapi` + `fingerprint.key` có tiêu đề phiên bản/thuật toán;
      giao thức IPC có `proto` trong `ping`/mỗi trả lời (khay từ chối bản lạ); `.tsuguard.toml` `[[allow]]` ghi thuật
      toán vân tay. Test đọc dữ liệu cũ + mới. Cập nhật ADR-0008 + THREAT_MODEL. - xong 02/12/2026: ADR-0008 mục 7
      (băm v2 phủ `v`/`alg`/`mac_alg`, mục v1 chỉ là tiền tố ⇒ chống hạ cấp; `mac_alg` tách riêng), mô-đun `keyfile`,
      THREAT_MODEL T-T8. Dữ liệu thật: 39 mục v1 + mục v2 #40 toàn vẹn; blob DPAPI + `fingerprint.key` đã nâng tiêu đề
      (bản lưu `*.pre-pn-1796212843`, 600, cùng thư mục dữ liệu)
- [x] Quy tắc 2 (fuzz mã mới đọc dữ liệu không tin cậy): target `ipc_request` (JSON từ socket, P3/P4a), `history_line`
      (dòng JSONL), `repo_config` (`.tsuguard.toml` của repo lạ, `config.toml`); thêm vào `fuzz/run.sh`, 1 giờ không crash. - xong 02/12/2026: 4 target (thêm `key_header`), 1 giờ mỗi target không crash: `ipc_request`
      9,52 tr lần, `history_line` 6,10 tr, `repo_config` 2,90 tr, `key_header` 35,4 tr. `run.sh` nhận `TARGETS`.
- [x] Quy tắc 4 (cảnh báo = lỗi trong CI): job Linux có từ TG1 (`RUSTFLAGS=-D warnings`, clippy `-D warnings` lõi + khay,
      `cargo audit`/`deny`, `npm run typecheck`/`test`/`audit`). Job Windows dồn P4b (GĐ1, cùng build MSVC); không macOS
      trước GĐ3. Job fuzz ngắn: `fuzz-git.yml` (24/12/2026).
- [⏸] Quy tắc 5 (chuỗi cung ứng): SBOM (`cargo cyclonedx` + `npm sbom`) - dồn vào P7 cùng ký + attestation (hoãn có
      chủ đích: SBOM đi cùng bản phát hành, mà build phát hành bị ADR-0010 cấm tới khi XK3 đóng).
- [x] THREAT_MODEL: thêm mục khay Tauri (webview, ACL, mở URL thu hồi) nếu chưa đủ. - xong 02/12/2026: T-W1 (chèn
      script qua dữ liệu cảnh báo ⇒ CSP + ACL 7 lệnh + lệnh ghi chỉ nhận `id` + URL thu hồi cố định), T-W2 (giả daemon).

Nghiệm thu: dữ liệu lịch sử thật đọc được sau nâng cấp (toàn vẹn), test định dạng cũ/mới xanh, 3 target fuzz mới 1 giờ
không crash.

## Phase PD - An toàn ổ đĩa/VHDX/WSL (phiếu `20261128-WR1-GUARD`, chặng 1)

Chuẩn `.standards/docs/DISK_AND_WSL_SAFETY.md` v1.0.0 (cần đồng bộ bộ quy ước lên `v11.5.0` trước). Không chạy
`wsl --shutdown`/`--terminate` distro của chính mình khi thử (chuẩn mục 2.1).

- [x] Đồng bộ bộ quy ước (lên thẳng `v11.9.0`, 02/12/2026); đọc `DISK_AND_WSL_SAFETY.md` + phiếu gốc WR1 (tsumind-standards)
- [x] (a) Cảnh báo bí mật (`.env*`, `*.jks`, `*.keystore`, khoá SSH/GPG, `updater.key`) bị chép KHÔNG mã hoá ra ổ rời
      (exFAT/FAT32/USB, `/mnt/<ổ>` không phải ổ hệ thống) hoặc vào bản nén - mở rộng S4 theo dõi tệp + S7 (`SECURITY_BASELINE` 12.2)
- [x] (b) Quét worktree (`git worktree list`) tìm token lộ trong tài liệu/test - mở rộng S7 `audit`
- [x] (c) Cổng Git S1 chặn commit có tệp toàn byte 0 (D5 - dấu hiệu hỏng hệ tệp) kèm giải thích; loại trừ corpus fuzz tên SHA-1
- [x] THREAT_MODEL (T-I9, T-D3, T-T9) + `PRIVACY.md` v3 (`PRIVACY_VERSION` = 3); target fuzz `archive_list` (1 giờ: 4 194 238 lượt,
      0 crash)

Kết quả 02/12/2026 (nhánh `feat/pd-an-toan-o-dia`): (c) tín hiệu `tsuguard-signal-zero-filled` (đọc blob qua `git cat-file --batch`
theo khối 1 MiB; mặc định CHẶN ở mọi cổng Git, chỉ `[[policy.rule]]` người dùng nới được; bỏ corpus tên 40 hex); (a) `exposure.rs` +
`tsuguard_core::archive` (mục lục ZIP/ZIP64/tar GNU/PAX, không phụ thuộc mới), S7 duyệt ổ ngoài + tệp nén trong `~`, S4 theo dõi
nông ổ ngoài; (b) S7 quét cây làm việc worktree phụ (kể cả ngoài `project_roots`). Chạy thật: 3 phát hiện thật trên `/mnt/e` + `~`
⇒ phiếu XK ở `quansu-xanuicam` (XK1) và `app-la-ban` (XK3), báo chủ dự án.

Nghiệm thu: ca test chép `.env` ra ổ rời có cảnh báo; commit có tệp toàn 0 bị chặn kèm giải thích; clippy/test xanh.

## Phase PE - Dữ liệu tuyệt đối ở thiết bị (phiếu NB1R, ADR-0008 bộ quy ước; trước bản phát hành đầu)

Kiểm kê 02/12/2026: sản phẩm KHÔNG có client HTTP/WebSocket, SDK mạng, tài khoản, telemetry, báo lỗi qua mạng, phông/CDN
lúc chạy, cấu hình từ xa. Đường duy nhất ra ngoài: khay mở trình duyệt tới trang thu hồi khoá (`revoke.rs`, danh sách cố định,
chỉ https, chọn theo id - không URL tuỳ ý) ⇒ khai `allow_open_in_browser`.

- [x] `network-egress.json` ở gốc repo (kiểm kê + khai)
- [x] Cổng `check-network-egress.sh` đạt sau khi sync bộ quy ước v12.1.0 (03/12/2026) (3 dương tính giả `user:pass@` ở `policy.rs` đã được
      bộ quy ước sửa, commit 71d129b)
- [x] Updater (P7) chỉ E1/E2: GET bản kê đã ký + tải gói đã ký từ `update_hosts`; không gửi định danh máy - xong 03/12/2026
      (ADR-0013): `tsuguard-core::update` (thuần) + `tsuguard update status|check|install`; chạy thật Linux + Windows gốc với bản kê
      thật tsumind.com; thêm `release-assets.githubusercontent.com` vào `update_hosts`. `keys::RELEASE` rỗng tới P7 (máy sạch)
- [ ] Test chế độ máy bay + đo proxy trên Windows trước phát hành: 0 yêu cầu ngoài E1-E5 (trừ mở trình duyệt do người dùng bấm)
      - [x] Công cụ `scripts/do-mang.sh linux|windows|khay|tat-ca` (03/12/2026, không cần admin): Linux trong `unshare -rn` mọi
            IP định tuyến về `lo` ⇒ đếm gói là phép đo đầy đủ; Windows qua proxy ghi nhật ký (`chan`/`noi`) + lấy mẫu TCP
      - [x] CLI + daemon Linux/WSL: 18 lệnh + daemon 15 s = **0 gói IP**, mã thoát giống hệt khi có mạng; `update check` chỉ
            hỏi DNS `tsumind.com`, không mạng ⇒ báo lỗi, không khoá
      - [x] `tsuguard.exe` gốc: 14 lệnh 0 yêu cầu, 0 kết nối TCP không qua proxy; `update check` chỉ CONNECT `tsumind.com:443`
            (chặn ⇒ dùng bản đệm, không khoá; nối ⇒ bản kê thật kiểm chữ ký đạt)
      - [x] Khay: WebView2 gọi `edge.microsoft.com` ⇒ thêm `additionalBrowserArgs` làm cứng ở `tauri.conf.json` ⇒ 0 yêu cầu qua
            proxy trong 120 s
      - [x] **Hướng (d) - xong 03/12/2026 (ADR-0014)**: khay khởi động KHÔNG tạo WebView (`"create": false`, tạo khi bấm "Mở"
            hoặc `--open`; đóng ⇒ huỷ, WebView2 thoát, khay vẫn chạy). `do-mang.sh khay` đo 2 pha: **nền 0 yêu cầu/0 TCP/0
            tiến trình WebView2**; pha mở 0 yêu cầu qua proxy, 1 kết nối thẳng của WebView2 (`2603:1046:c01:…:443`, thành phần
            Windows - công bố ở `PRIVACY.md` v5 mục 4, KHÔNG khai E5 vì khuôn E5 không mô tả được; đề xuất bộ quy ước phiếu
            `20261203-KN6`); đóng ⇒ WebView2 thoát < 1 s, 0 kết nối ⇒ ĐẠT. THREAT_MODEL T-N1. Bác (a) sửa chính sách Edge toàn
            máy, (b) chỉ khai báo, (c) viết lại giao diện
      - [ ] Chế độ máy bay THẬT trên Windows (bật Airplane mode) trên máy sạch trước phát hành (P7)
- [x] `/privacy` của website (PW): "không thu thập, không gửi dữ liệu người dùng; mạng chỉ để kiểm phiên bản/tải cập nhật"
      - xong 03/12/2026 cùng Phase PW (PR #18): `website/src/pages/privacy.astro` lấy NGUYÊN VĂN `PRIVACY.md` (v5) lúc build
        + câu tóm tắt đúng nguyên văn trên; lên mạng khi deploy PW (chặn bởi ADR-0010/XK3)

## Kế hoạch huy hiệu

Theo bộ quy ước `CERTIFICATION.md` mục 2-3 + ADR-0012 (phiếu HH1). Loại sản phẩm: app Windows (+ CLI, phần chạy trong WSL) + website sản
phẩm ⇒ C1-C7, C9. Repo Public từ 14/12/2026 (ADR-0016), bản đầu 26.12.2401 ngày 24/12/2026. Không có bản Android ⇒ C8 không áp dụng. Trả lời
hồ sơ đúng sự thật, bằng chứng trên `main`; mọi câu về mạng/dữ liệu lấy từ `network-egress.json` + `PRIVACY.md` + kết quả `scripts/do-mang.sh`.

| Mã | Huy hiệu | Trạng thái | Hồ sơ | Hạn | Người làm |
| --- | --- | --- | --- | --- | --- |
| C1 | OpenSSF Best Practices | passing 100% (26/12/2026, hồ sơ 18734); mức kế: silver | `docs/certification/openssf-best-practices.md` | passing: xong | agent |
| C2 | OpenSSF Scorecard | đạt 8/10 (26/12/2026), ngưỡng 7. Các lệnh `npm` trong script đã khoá bằng lockfile (26/12/2026); cảnh báo còn lại ở `THREAT_MODEL.md` mục 4 | `.github/workflows/scorecard.yml` | xong | agent |
| C3 | Ký + chứng thực bản phát hành (Sigstore/attestation, SBOM) | attestation có từ 26.12.2401; SBOM chưa | `.github/workflows/release.yml` | bản phát hành kế | agent (CI) |
| C4 | Microsoft Partner Center (Store) + IARC | chưa nộp. Tài khoản chung của hệ đã có (KN-0074), MUST NOT mở tài khoản mới; MSIX dùng `Publisher` = `CN=73A4CFD0-5AA5-4866-B790-5964A41C0691`, `PublisherDisplayName` = `TsuMIND`, `Identity Name` do Partner Center cấp; chỉ giữ tên khi sắp nộp (hết hiệu lực sau 3 tháng) | `docs/certification/microsoft-store.md` (chưa có) | sau P7 | agent |
| C5 | winget-pkgs / Scoop | Scoop có `tsumind/tsuguard`; winget đã nộp 24/12/2026 (winget-pkgs#516027), kiểm tự động đạt, chờ người duyệt | `packaging/winget.py` | chờ Microsoft | agent |
| C6 | Ký mã Windows (chỉ SignPath Foundation - miễn phí, `CERTIFICATION.md` mục 2.1) | chưa nộp; hết điều kiện chặn (repo Public, AGPL-3.0, đã có bản phát hành) | `docs/certification/code-signing.md` (chưa có) | làm được từ 26/12/2026 (C1 đã đạt) | agent soạn, 👤 nộp |
| C7 | Báo nhầm với hãng diệt virus | Trapmine gắn cờ 26.12.2401, chủ dự án đã gửi thư 24/12/2026; 26.12.2701 còn 2 cờ (Trapmine đã nộp 30/12/2026, thư gửi Rising bị từ chối, HD-0318); 26.12.2901 còn nháp, 13/70 cờ, đã nộp 10 hãng 30/12/2026 | `docs/store/antivirus.md` | theo dõi | agent |
| C8 | Google Play Console | không áp dụng: không có bản Android | - | - | - |
| C9 | Search Console + Bing (Domain `tsumind.com`) | website đạt mục 2.2 (đo trang thật 26/12/2026); chờ phiên điều phối nộp sitemap (phiếu `XD-0110`) | `website/public/robots.txt` | 07/01/2027 | phiên điều phối |
| C10 | Nhãn hiệu (Cục SHTT) | không áp dụng: có phí (nguyên tắc chi phí 0) | - | - | - |
| C11 | Quyền tác giả phần mềm/logo | không áp dụng: có phí (nguyên tắc chi phí 0) | - | - | - |

Hồ sơ cửa hàng/nền tảng đang có: `docs/store/antivirus.md`.

## Phase P-1r - Ứng phó sự cố phần còn lại (id cũ "P-1 (phần còn lại)", đổi 03/12/2026 theo ADR-0017) - 👤 chủ dự án, dự kiến 02/2027

`[⏸]` = hoãn có chủ đích (hook Phase bỏ qua); chủ dự án làm xong thì đổi thành `[x]`.

- [⏸] Runbook giai đoạn A: ngắt mạng; (tuỳ chọn) chép bằng chứng ra USB chỉ đọc
- [⏸] Runbook giai đoạn B 1-6 từ **thiết bị sạch** (điện thoại/máy khác)
- [⏸] Runbook giai đoạn C: cài lại Windows từ ISO Microsoft, WSL sparse, không KMSPico
- [⏸] Khoá ký Tsu Guard sinh mới trên máy sạch (ở mục P-1 phía trên)

## Phase P-1b - Chuyển mã sang máy sạch + tạo repo (chặng 2, agent + 👤)

- [x] (không còn cần: mã đã chuyển qua GitHub trước khi xoá máy, ADR-0016) Trên máy cũ trước khi xoá: `git format-patch --root -o <USB>/tsuguard-patches` (agent chạy được); không chép `.git/hooks`,
      `target/`, `node_modules/`, `spikes/*/target`
- [x] (24/12/2026, agent rà trên cây `2f36e36`, 24 commit tới 27/11/2026, 114 tệp ngoài `.standards`: không `build.rs`/`.cargo`/workflow;
      bốn Cargo.lock (gốc 88 gói, fuzz 59, spike 12 và 36) đều từ crates.io; mã Rust không có mạng (chỉ `sync-standards.sh` và `creddata_fetch.py`
      tải về); không `unsafe`, không ký tự ẩn, không tệp nhị phân, không chuỗi mã hoá dài; hai script
      quy ước trùng từng byte bộ quy ước; bộ luật trùng gitleaks v8.30.1. Chủ dự án chấp nhận kết quả 24/12/2026) 👤 + agent trên máy sạch: **đọc lại bằng mắt từng patch** (ưu tiên `build.rs`, `Cargo.toml`, `package.json` script,
      `.cargo/config.toml`, tệp `.ps1`/`.sh`), rồi `git am` vào repo mới; so `git log` với nhật ký AKB các phiên
- [x] (24/12/2026: fuzz ngắn + ma trận Git ở `.github/workflows/fuzz-git.yml`, hằng tuần và khi chạm phần liên quan) Tạo `tsumind-org/tsuguard` (PLAN mục 0 bước 3; bẫy trong `~/.claude/CLAUDE.md`), bật secret scanning, push protection,
      ruleset; CI: test/clippy/deny/audit/gitleaks (binary ghim sha256)/fuzz ngắn/ma trận Git (chạy lại `spikes/p0-3-git-hooks/run.sh`)
- [x] (ADR-0010, ADR-0017) ADR mới thay ADR-0002 (ghi ngày hết hiệu lực); bỏ chặn đầu `AGENTS.md` B.0; cập nhật B.4

## Phase P4b-dev - Khay Windows bản DEV chạy cục bộ trên máy chủ dự án (kéo lên trước, chủ dự án hỏi 02/12/2026)

Bản debug, không ký, không phân phối - KHÔNG phải bản phát hành (ADR-0010 chỉ cấm khoá ký/build phát hành). Mục tiêu: biểu
tượng Tsu Guard hiện trong khay Windows, nhận cảnh báo từ daemon WSL.

- [x] Dựng chéo từ WSL `x86_64-pc-windows-msvc` bằng `cargo-xwin` 0.24.2 (ghim; chủ dự án cài 03/12/2026), LLVM 21 của máy
      (`llvm-ar`/`llvm-lib`/`llvm-rc` trong `/usr/lib/llvm-21/bin`, script tự thêm PATH), `rust-lld`; không VS Build Tools/admin.
      `.exe` debug 15 MB; WebView2 có sẵn (Windows 11). Clippy target Windows `-D warnings` sạch (sửa 6 cảnh báo `cfg(unix)`)
- [x] Khay Windows nối daemon WSL: `wsl.exe` + `tsuguard agent ipc-relay` qua stdin/stdout, KHÔNG cổng mạng (ADR-0003 mục 7,
      THREAT_MODEL T-W3); `ipc::relay` + `ipc::StdioClient` + 2 test; luôn `windows_subsystem`. Biểu tượng `icons/icon.ico`.
      AUMID `TsuDEV.TsuGuard` ⇒ chuyển P7: chỉ có hiệu lực qua lối tắt Start menu do bộ cài tạo, và khay không tự bắn toast
      (daemon bắn qua PowerShell, `toast.ps1`)
- [x] `.exe` dev ở `%LOCALAPPDATA%\TsuGuard-dev\` (+ `SHA256SUMS`): `scripts/tray-windows-dev.sh build|install [--startup]|run|uninstall`
- [x] Ảnh chụp 03/12/2026 (ngoài repo - có cửa sổ khác của chủ dự án): biểu tượng trong khay mở rộng + thanh tác vụ, cửa sổ hiện
      dữ liệu thật từ daemon WSL (316 thư mục, posture 01:43, DPAPI, 0 cảnh báo); Vitest 13/13, Playwright + axe 9/9

Nghiệm thu: đạt. 👤 tuỳ chọn: bấm biểu tượng khay sau khi đóng cửa sổ để thấy cửa sổ hiện lại (agent không bấm được khay).

## Phase P4b - Build Windows (MSVC) + khay trên Windows (chặng 2)

- [x] Kiểm lại engine + CLI trên Windows MSVC (03/12/2026, dựng chéo `cargo xwin`, chạy `.exe` test qua interop): workspace dựng +
      clippy `-D warnings` sạch; test lõi 64/64 + 8/8, agent 26/26, CLI 12/12 xanh trên NTFS. **Lỗi thật đã sửa**: lịch sử
      (`history.rs`) mở tệp chỉ ghi-thêm rồi `lock()` ⇒ Windows `LockFileEx` "Access is denied", và đọc lại bằng handle khác khi
      đang khoá (Windows khoá cứng) ⇒ `posture` không ghi được lịch sử trên Windows. Nay mở kèm `read` + đọc qua chính handle đang
      khoá (`read_locked`); kiểm thật: `tsuguard.exe posture` ×2 + `history --verify` = toàn vẹn 2 mục + mốc neo. `tests/daemon.rs`
      chỉ Unix (daemon ở WSL)
- [x] Cổng test tích hợp chạy được trên Windows gốc (03/12/2026): `scripts/test-windows.sh` dựng chéo, chép `.exe` test sang
      `%TEMP%` (NTFS) và chạy qua interop - **9 bộ xanh** (lõi 64 + 8, agent 27 + P6 3 + PD 4, CLI 12 + `gate` 10 với Git for
      Windows 2.56.1 + `shell` 6). Test: thư mục tạm `%TEMP%` trên Windows, `CARGO_BIN_EXE_tsuguard` đọc lúc chạy, `PATH` nối bằng
      `join_paths`, git giả `.bat`, so đường dẫn theo `Path` (không theo chuỗi); test bash/zsh chỉ Unix (`bash` trên Windows là của
      WSL). **Lỗi thật đã sửa**: (1) `install`/`audit`/`posture`/`publish` chỉ đọc `HOME` ⇒ Windows gốc (không đặt `HOME`) ghi vào
      đường dẫn rỗng; nay `paths::home_dir()` dự phòng `USERPROFILE`; (2) lệnh hook Git/Claude ghi `'\\?\C:\...'` (tiền tố verbatim
      của `canonicalize`) mà `sh` của Git for Windows không chạy được; nay `paths::current_exe()` bỏ tiền tố + lệnh hook dùng
      `C:/.../tsuguard.exe`; (3) `audit` worktree phụ nhận `C:/a/b` từ Git ⇒ chuẩn hoá theo thành phần. Còn: job CI
      `windows-latest` (👤 duyệt vì chạm workflow - gợi ý trong STATE)
- [x] S7 quyền tệp bí mật trên Windows (ACL) (03/12/2026, ADR-0012): crate `tsuguard-winacl` (DUY NHẤT có `unsafe`, cô lập
      ở `ffi.rs`, mỗi khối một thao tác + `// SAFETY:`) đọc DACL qua `GetNamedSecurityInfoW`; hàm thuần `broad_readers` báo
      Everyone/Users/Authenticated Users/... đọc được (duyệt ACE theo thứ tự, bỏ chỉ-kế-thừa, DACL NULL). `audit` báo tệp bí
      mật (cao) + `.ssh`/gnupg (trung bình), gợi ý `icacls`. Test thuần 8/8, `acl_windows` 2/2 trên NTFS, test P6 cùng khẳng
      định cho Unix + Windows; 11 bộ test Windows xanh. Ghi nhận: `tsuguard.exe audit` trên hồ sơ Windows thật chạy > 5 phút
      (chưa rõ bước nào - xem STATE)
- [x] `audit` chậm trên Windows (03/12/2026, THREAT_MODEL T-D4): nguyên nhân là tệp chỉ có trên đám mây trong
      `%USERPROFILE%\CrossDevice` (Phone Link; cùng loại OneDrive Files On-Demand) - mở `.zip` để đọc mục lục làm Windows tải
      về từ điện thoại (~1,7 GB). Mới: `tsuguard_core::cloud` (thuộc tính `OFFLINE`/`RECALL_ON_*` từ siêu dữ liệu) ⇒ bộ quét lõi,
      S7, `exposure` không mở/không đi vào, báo `cloud_only`. Đo thật: > 5 phút ⇒ 8,3 s (103 599 mục, 2 878 bỏ qua). Kèm:
      `scripts/test-windows.sh` dọn `%TEMP%\tsuguard-test` trước/sau (test để sót do tệp chỉ-đọc), test `history` gom vào đó
- [x] Khay Tauri trên Windows nhận sự kiện từ daemon WSL qua IPC (ADR-0003 phương án D): làm ở P4b-dev (`wsl.exe` ⇄
      `ipc-relay`); 03/12/2026 dựng lại với mã P4b, cài bản dev, khay chạy. AUMID `TsuDEV.TsuGuard` ⇒ P7 (chỉ hiệu lực qua lối
      tắt Start menu do bộ cài tạo - xem P4b-dev)
- [x] Chạy lại P0-1/P0-3 trên Windows đã cài lại (29/11, posture 0 IOC) - 03/12/2026: P0-1 `agent test-notify` kênh toast từ
      WSL 1 111 ms, từ `tsuguard.exe` gốc 733 ms. P0-3 `spikes/p0-3-git-hooks/run.sh` + Git for Windows 2.56.1 + husky 9.1.7:
      **9/9** (khớp ADR-0005; tham số 4 phải là đường dẫn `C:/...` - thiếu thì hook báo không chạy). Lefthook trên Windows: chưa
      kiểm (ngoài ADR-0005; npm trong WSL không cài được binary Windows - cần Node phía Windows)
- [x] ADR-0011: `tsuguard.exe wsl install|uninstall|sync|status` (03/12/2026, `crates/tsuguard-cli/src/wsl.rs`): ELF qua stdin
      `wsl.exe` vào kịch bản sh hằng (không qua `\\wsl.localhost` - ADR-0011 mục 5), kiểm sha256 trong WSL, từ chối liên kết tượng
      trưng; `install --daemon` (unit systemd) + `install --status`; `wsl.json` ghi mục do mình cài ⇒ gỡ chỉ các mục đó. Test 7 + 3
      tích hợp; chạy thật 2 bản WSL (Ubuntu, Ubuntu-24.04) cài ⇒ sync ⇒ gỡ đúng từng byte; THREAT_MODEL T-W5. ELF musl ⇒ job CI P7

Nghiệm thu: đạt 03/12/2026 - mọi mục `[x]`; clippy `-D warnings` Linux + `x86_64-pc-windows-msvc`, test Windows gốc xanh,
`wsl` chạy thật trên 2 bản WSL. 👤 duyệt PR #14 (chạm `unsafe` ở `crates/tsuguard-winacl/src/ffi.rs` - ADR-0012).

## Phase PW - Website `guard.tsumind.com` (phiếu NN1, chặng 2 - sau P-1b, cần token Cloudflare theo ADR-0003)

Bố cục đã khai ở `docs/ARCHITECTURE.md` mục 7 (hero = bản chạy thử terminal; tính năng = dòng thời gian vòng đời secret).

- [x] Astro tĩnh `website/` (theo khuôn chung các website sản phẩm TsuMIND), token nền `.standards/tokens/tokens.css`, khối hệ
      sinh thái theo `ECOSYSTEM_IDENTITY.md` 4.4 (TM7 đã nhận ⇒ "© TsuMIND"); không header tài khoản (4.3 bỏ theo ADR-0008) -
      03/12/2026. Lớp bản sắc `guard` (`.standards/tokens/products.css`, `data-product="guard"`, phông mã Chivo Mono qua
      `--font-mono`) bật từ bộ quy ước 13.6.0 - 03/12/2026 (phiếu FM1/KN8); `check-dist` chặn trang thiếu lớp này
- [x] Khối bắt buộc 5.1 điểm 4: hero có hình (terminal chạy thử, dữ liệu giả, `public/demo.js` 9 KB tổng JS) · dòng thời gian
      vòng đời secret S1-S6 + định kỳ S7-S9 · "Không gửi gì ra khỏi máy" · nền tảng + tải về ghi đúng "Windows: đang hoàn thiện,
      chưa phát hành" / "Linux, macOS: tạm dừng" · hỏi đáp (khác antivirus) · `/nhat-ky/` · `/privacy/` (nguyên văn `PRIVACY.md`)
      · `/terms/` · `/bao-mat/` (nguyên văn `SECURITY.md`, `security.txt` trỏ về) · khối hệ sinh thái; `og-image.png` sinh tái
      lập bằng `npm run og`
- [x] Kỹ thuật điểm 5: CSP `default-src 'none'` + `script-src 'self'` (không inline), HSTS, `nosniff`, `frame-ancestors 'none'`,
      `Permissions-Policy` (`public/_headers`); `canonical`, `og:*`, `sitemap.xml`, `robots.txt`, JSON-LD `SoftwareApplication`;
      axe WCAG 2.2 AA 6 trang × sáng/tối 0 lỗi; bộ chọn giao diện 0 lỗi; JS 9,4 KB ≤ 170 KB; cổng `check-dist` chặn JS gọi mạng;
      không theo dõi. LCP 1,5 s trên bản thật (Lighthouse 13.9.1 di động, 24/12/2026: hiệu năng 99, a11y 100)
- [x] Deploy (Workers Static Assets): `https://guard.tsumind.com` lên mạng 24/12/2026 qua `.github/workflows/website-deploy.yml` (Environment `production`);
      lần đầu (run 51444153276) trang lên nhưng bước kiểm đỏ vì `/terms` chưa lan kịp, kiểm lại tay: 6 trang 200, CSP/HSTS
      đúng, `quet-lien-ket-web.py` 0 vi phạm; đã thêm thử lại vào bước kiểm; đã gửi phiếu `WEB-0048` cho website chính
- [x] CI: job `website` (npm ci, audit, build + `check-dist`, axe, giao diện)

Nghiệm thu: Lighthouse/axe đạt ngân sách; phiên điều phối đối chiếu không trùng bố cục (`logs/NN1_TRACKER.md` bộ quy ước).

## Phase PK - Khay kiểm phiên bản, huy hiệu bản cũ, modal khoá, xuất `.tsubak` (ADR-0015; tách từ P7, làm được trước XK3)

Một ngữ cảnh một bước lớn; mỗi bước một PR.

- [x] ADR-0015 + phiếu `20261203-HD9` (bộ quy ước: huy hiệu chấm than vàng/đỏ toàn hệ, chủ dự án yêu cầu) - 03/12/2026
- [x] PK1 - crate `crates/tsuguard-tsubak`: chép nguyên `tsubak` của tsulink (`SOURCE.md` ghi commit + sha256 từng tệp), bỏ
      `CancelToken`/`crate::Error` bằng kiểu lỗi riêng, 36 vector chéo + test nhập/xuất/zip bom/đường dẫn thoát chạy xanh;
      `cargo deny`/`audit`/`machete` đạt; phiếu tới tsulink đề xuất tách crate `tsubak` không mạng
- [x] PK2 - `tsuguard export --out <tệp> [--no-encrypt]` (mật khẩu qua stdin, mặc định mã hoá, danh sách tệp theo ADR-0015
      mục 2.4, ghi nguyên tử 600); `export` vào `allowed_when_locked`; THREAT_MODEL + `PRIVACY.md` v6; test xuất rồi nhập lại
      khớp từng byte, sai mật khẩu lỗi rõ, không chứa khoá/mốc neo
      - xong 03/12/2026 (nhánh `feat/pk2-xuat`): thêm `--overwrite`, `--json` (cho khay); stdin là terminal ⇒ từ chối; cảnh báo
        daemon xuất từ `agent.sqlite` thành `data/alerts.json`; THREAT_MODEL T-I10; `[profile.dev.package.dryoc] opt-level = 3`
- [x] PK3 - khay Rust: tìm CLI theo đường dẫn cố định, `update check --json` khi khởi động / mở sau ≥ 30 phút / 6 giờ; trạng
      thái cổng giữ trong Rust; biểu tượng khay + tooltip + mục menu theo vàng/đỏ (huy hiệu bóng kính 3D gradient, sinh tái lập
      bằng script, bản 16-32 px đơn giản hoá); lệnh Tauri `update_gate`, `update_now`, `export_data`
      - xong 03/12/2026 (nhánh `feat/pk3-khay-kiem-phien-ban`, ADR-0015 mục 5): `k` đếm theo `recent` (HD9R) trong lõi, JSON
        thêm `behind`/`badge`; bộ huy hiệu CHUNG qua `scripts/ghep-huy-hieu-khay.sh` (tái lập từng byte); overlay thanh tác vụ,
        `-hc`, vi/en; THREAT_MODEL T-U5. Thử thật Windows bằng CLI giả: đỏ, vàng, `k` = 0 gỡ huy hiệu - đạt. `app-integrity.json`
        (`update_gate.badge` + `test`) làm ở P7 cùng test cổng phát hành
- [x] PK4 - giao diện: modal khoá toàn màn vi/en nguyên văn (test so với `lock_text`), bẫy focus, Esc/bấm nền vô hiệu, axe 0 lỗi
      sáng/tối; Xuất dữ liệu: hộp chọn nơi lưu + mật khẩu hai lần ⇒ CLI qua stdin; Playwright với bản kê giả
      - xong 04/12/2026 (ADR-0015 mục 6): `lock_text_in` vi/en ở lõi, test so từng ô bảng `APP_INTEGRITY` 2.2 của `.standards/`;
        khay gửi `lock` trong `update_gate`; `apps/tray/src/Gate.tsx` (modal `alertdialog` + `closedby="none"` + mở lại khi bị đóng,
        bẫy Tab, hai nút; hộp xuất mặc định mã hoá, mật khẩu hai lần ≥ 10 điểm mã NFKC); hộp chọn nơi lưu mở TỪ RUST
        (`tauri-plugin-dialog`, không quyền `dialog:*` cho WebView, `export_data` không nhận đường dẫn); mục "Dữ liệu" ở cửa sổ chính;
        sửa lỗi PK3 đọc JSON nhiều dòng của `export --json`. Test: Rust khay 10, vitest 23, Playwright 20 (axe 0 lỗi sáng/tối × vi/en
        + tương phản cao + 360 px), clippy Linux + Windows (cargo-xwin). THREAT_MODEL T-U6. Chưa thử hộp chọn nơi lưu thật trên
        Windows bằng tay (⇒ chủ dự án khi tiện, hoặc cùng đo PK5)
- [x] PK5 - `do-mang.sh khay` tiêu chí mới (pha nền chỉ E1 từ CLI), `network-egress.json`, chạy đo thật Windows; STATE + AKB
      - xong 04/12/2026: hai proxy (biến môi trường `noi` cho Rust khay + CLI con, `--proxy-server` `chan` cho WebView2); pha nền
        PHẢI có ≥ 1 CONNECT tới `UPDATE_HOSTS`:443 và chỉ thế; kiểm `cargo tree` khay không có crate client HTTP; `tsuguard.exe`
        đặt cạnh khay (cả `tray-windows-dev.sh install`); `network-egress.json` thêm `update_clients`; chế độ `bao-cao` + thử 6 ca
        vi phạm đều bị bắt. **Sửa lỗi có sẵn**: mã thoát `do-mang.sh` luôn 0 (`{ } | tee` chạy subshell). Đo thật `tat-ca` ĐẠT,
        mã 0: nền 1 × `tsumind.com:443`, 0 WebView2; mở 2 × `tsumind.com:443`, 0 qua proxy WebView2, 1 kết nối thẳng WebView2 (ngoại
        lệ ADR-0014), đóng ⇒ 0. Hộp chọn nơi lưu thật vẫn chờ chủ dự án thử bằng tay

Nghiệm thu: test cổng "bản cũ thấy yêu cầu cập nhật" phía khay (bản kê test có `latest` cao hơn ⇒ huy hiệu + modal, hai nút
nguyên văn); `.tsubak` xuất từ Tsu Guard mở được bằng `tsulink` (đối chiếu chéo); đo mạng khay đạt tiêu chí mới.

- [x] Nghiệm thu - 04/12/2026 (nhánh `feat/pk-nghiem-thu`):
      - [x] Đối chiếu chéo `.tsubak`: `scripts/doi-chieu-tsubak.sh` (crate kiểm tạm phụ thuộc `tsulink` THẬT ở `~/projects/tsulink`
            `75b244a` - module `tsubak` không đổi tới `origin/main` - và `tsuguard-tsubak`). Cả có mã hoá lẫn `--no-encrypt`:
            `tsuguard export` (CLI thật) ⇒ tsulink mở được, đọc giống hệt `tsuguard-tsubak`, mọi tệp nguồn khớp mã băm, không
            chứa khoá, vỏ ngoài đúng chế độ, sai mật khẩu ⇒ `WrongPassword`, app khác ⇒ `WrongApp`; chiều ngược tsulink xuất
            (app `tsuguard`) ⇒ `tsuguard-tsubak` mở khớp từng byte ⇒ **ĐẠT**. Thử âm (tệp nguồn không được xuất) ⇒ báo lệch, mã 1.
            Chỉ chạy cục bộ (tsulink Private, repo khác) - không vào CI; bản chép đã ghim từng byte bằng `tests/nguon_ghim.rs` (từ KN-0005 04/12/2026: bỏ bản chép, dùng crate `tsubak` của tsulink ghim commit - ADR-0015 mục 7)
      - [x] Cổng "bản cũ thấy yêu cầu cập nhật": mẫu hợp đồng CHUNG `testdata/hop-dong/update-check-*.json` (vàng k=1, đỏ k=3,
            khoá dính, mới nhất, không rõ). CLI `hop_dong_json_khop_mau_chung` (`check_json` tách khỏi `report`) ra đúng từng mẫu;
            khay `hop_dong_mau_chung_ra_huy_hieu_va_modal` đọc cùng mẫu ⇒ huy hiệu đúng, modal vi/en nguyên văn `lock_text_in`,
            đúng hai nút; giao diện (modal, bẫy focus, hai nút) đã có Playwright `e2e/gate.spec.ts` (PK4). Chuỗi có chữ ký thật
            (bản kê ký bằng khoá phát hành ⇒ CLI ⇒ khay) ⏸ P7: `keys::RELEASE` rỗng tới khi có khoá trên máy sạch (XK3)
      - [x] Đo mạng khay đạt tiêu chí mới - PK5 (04/12/2026)

## Phase DP-0003 - Vị trí cài đặt chuẩn + cập nhật một chạm (phiếu DP-0003.tsuguard, bộ quy ước 13.22.0; trước bản phát hành đầu)

Đối chiếu 04/12/2026: `docs/ARCHITECTURE.md` mục 8. Làm được trước XK3 (không khoá ký, không build phát hành); phần cần gói NSIS đã ký
thật ⇒ kiểm ở P7.

- [x] Sync bộ quy ước `13.22.0`; bảng vị trí ở ARCHITECTURE mục 8; `app-integrity.json` (`install_scope: "per-user"`)
- [x] `paths.rs`: Windows cấu hình `%APPDATA%\TsuMIND\TsuGuard`, dữ liệu `%LOCALAPPDATA%\TsuMIND\TsuGuard\Data`, bộ đệm `...\Cache`;
      Linux/WSL `$XDG_*_HOME/tsumind/tsuguard`; thêm `cache_dir()`; chuyển `update/`, `tmp` sang bộ đệm - xong 04/12/2026: bộ cài tải
      về ⇒ `Cache`; `tmp` của S5 (`publish.rs`, nhóm DỪNG 2.3) chờ chủ dự án - PR riêng; bản kê đã ký `update/versions.json` Ở LẠI `Data` (giữ khoá dính ADR-0013 2.4, không phải bộ đệm)
- [x] Chép một lần chỗ cũ ⇒ chỗ mới (chỗ mới trống, chỗ cũ có dữ liệu): kiểm đủ từng tệp + toàn vẹn lịch sử (mốc neo, HMAC), ghi dấu
      đã chuyển, giữ chỗ cũ; khoá DPAPI không gắn đường dẫn (kiểm); mốc neo Windows `anchors\` đi theo - xong 04/12/2026:
      `migrate.rs` (thư mục tạm + sha256 từng tệp + `migrated-from.json` + đổi tên nguyên tử; lỗi ⇒ tiến trình dùng chỗ cũ),
      `keystore::windows_anchor_for` nhận mốc neo WSL cũ khi MAC đúng; THREAT_MODEL T-T10, ADR-0008 mục 9, PRIVACY mục 3 (giữ v6)
- [x] Test đường dẫn dựng từ biến HĐH ra đúng `TsuMIND\TsuGuard`/`tsumind/tsuguard`, không dưới thư mục chương trình; test bước chép
      (có/không dữ liệu cũ, chép dở thì chạy lại, lịch sử kiểm toàn vẹn đạt sau chép) - xong 04/12/2026: `paths::tests` (Windows +
      XDG), `migrate::tests` (6), `keystore::tests::chep_sang_cho_moi_lich_su_van_toan_ven`, `blob_dpapi_chep_sang_cho_moi_mo_duoc`.
      PR riêng (`INSTALL_LOCATIONS.md` 6.3) nhánh `feat/dp-0003-vi-tri-du-lieu`; phần 2.7 dưới đây ở PR sau
- [x] Cập nhật một chạm (`APP_INTEGRITY.md` 2.7): `update install` chạy bộ cài NSIS im lặng (`/S`, currentUser) thay vì mở giao diện;
      Scoop/winget ⇒ khay gọi ngầm `scoop update tsuguard` / `winget upgrade --id ... --silent`, CLI in lệnh; khay: tiến trình % + dung
      lượng + Huỷ trong modal, lỗi ⇒ một câu + Thử lại + Tải thủ công (KHÔNG tự mở trình duyệt), tự khởi động lại khay, daemon/hook chờ
      xong việc dài; dọn tệp tạm khi huỷ/lỗi - xong 04/12/2026: lõi `tsuguard_core::update::apply` (kiểm chữ ký + phiên bản trước khi
      tải, tiến trình, huỷ, cỡ + SHA-256, xoá tệp tạm); CLI `install --progress-json --tray` + `update finish` (bản chép của CLI trong
      `Cache\update\<bản>` chờ khay thoát, kiểm lại SHA-256, NSIS `/S`, mở lại khay `--resume`/`--update-failed`); Scoop ⇒ helper gọi ngầm
      `scoop update tsuguard`, CLI tay in lệnh; winget = cùng bộ cài GitHub (ARCHITECTURE mục 8). Khay: modal % + MB + Huỷ, lỗi một câu +
      Thử lại + Tải thủ công (không tự mở trình duyệt), bộ lọc giữ qua lần mở lại, khoá Xuất dữ liệu khi đang cập nhật. Daemon chạy trong
      WSL không bị bộ cài Windows chạm
- [x] Test năm ca (a)-(e) (gói hợp lệ cài + mở lại; SHA-256 sai; chữ ký sai; phiên bản ≤ bản chạy; huỷ giữa chừng không sót tệp) với
      khoá ký THỬ (không phải khoá phát hành) ⇒ `app-integrity.json` `silent_update: true` - xong 04/12/2026: `update::apply::tests`
      `a_`..`e_` (Linux + Windows gốc NTFS), phần cài + mở lại `update_cmd::tests::a_cai_ngam_roi_mo_lai_khay`; hợp đồng CLI ⇄ khay
      `testdata/hop-dong/update-install-events.jsonl` (test hai phía); Vitest + Playwright/axe modal
- [x] `network-egress.json`, `THREAT_MODEL.md` (cài ngầm, đường dẫn mới), `PRIVACY.md` nếu nói tới đường dẫn dữ liệu
- [x] Sau gộp: cài lại CLI + khởi động lại daemon, kiểm chép thật trên máy này (posture 0 IOC, lịch sử toàn vẹn) - xong 04/12/2026
      (PR #39): WSL chép `~/.local/share/tsuguard` + `~/.config/tsuguard`, 147 mục toàn vẹn, DPAPI mở được, mốc neo Windows nhận lại
      (`wsl-f429...`), 0 IOC, daemon `active`. Lỗi lộ ra: bản WSL ghi `Data\anchors` TRƯỚC khi `tsuguard.exe` gốc chạy ⇒ chỗ mới Windows
      "không trống" ⇒ bỏ qua chép. Sửa: `migrate::SHARED` (`anchors` không tính trống, gộp vào bản chép); chạy thật lại: đủ tệp

Nghiệm thu: `cargo test --workspace` + clippy Linux/Windows xanh; năm ca (a)-(e) xanh; dữ liệu thật trên máy này sang chỗ mới, toàn vẹn
lịch sử đạt; cổng 5e không còn LƯU Ý `silent_update`. Kiểm tay trên Windows thật (không UAC, không cửa sổ bộ cài, gỡ không xoá dữ liệu) ⇒ P7.

## Phase PB - Nhận diện + giao diện chuyên nghiệp: website, bộ cài và phần mềm chạy trên Windows (bổ sung 11/12/2026; trước bản phát hành đầu)

Mục tiêu (chủ dự án 11/12/2026): website, bộ cài `.exe` và phần mềm chạy trên Windows (khay, CLI, thông báo) đều có biểu tượng + giao
diện đồng bộ, sắc nét, đúng chuẩn một công cụ chuyên nghiệp. Gom phiếu HD-0126 (logo không nền/chữ), HD-0162 (icon trọn vẹn, sắc nét),
HD-0141 (chuẩn giao diện app), HD-0184 (không hiện nền tảng đã dừng), HD-0105 (gỡ Pro, nút Ủng hộ, modal ra ngoài app), HD-0072 (cài
đặt + cập nhật một chạm), HD-0084 (nâng bản kê). Làm được trước XK3: không khoá ký, không phát hành; bản thử để chụp ảnh là bản
KHÔNG ký, KHÔNG phát hành, dựng theo tiền lệ P4b-dev (ADR-0010 vẫn cấm build bản phát hành trên máy).
PB1-PB7 làm tuần tự, xong mục nào đánh `[x]` ngay rồi làm tiếp; ngữ cảnh nặng thì chốt vào STATE trước.

### PB1 - Đồng bộ chuẩn (bộ quy ước hiện `13.26.0`, các phiếu đòi tới `13.79.0` trở lên)

- [x] `./scripts/sync-standards.sh` lên bản mới nhất; sinh lại mọi tệp phụ thuộc token (thêm vai trò `primary-from`, `primary-to`,
      `primary-shadow`, `highlight`); gỡ chỗ nạp `tokens/pro-themes.*`, `assets/badges/`, `templates/tsulic/` nếu có - xong 11/12/2026:
      v13.87.0 (cả `scripts/sync-standards.sh` được chép theo cảnh báo); token nạp thẳng từ `.standards/` nên không có tệp sinh;
      không còn chỗ nạp `pro-themes`/`badges`/`tsulic`; website build + `check-dist` 0 lỗi, Vitest khay 26/26
- [x] `scripts/check-standards.sh` chạy được trên bộ mới; cổng mới đỏ thì ghi vào PB2-PB6 bên dưới, không tắt cổng - đạt (10 lưu ý). Hạn
      chặn merge: cổng cài đặt (silent_test, msi, startMenuFolder) 23/12/2026 ⇒ PB3; `version_raise` 01/01/2027 ⇒ PB6

### PB2 - Bộ biểu tượng (một nguồn, mọi tệp sinh ra; `assets/brand/`, BRAND_ASSETS 15.1-15.2)

- [x] Logo giao diện (header website, Giới thiệu, khay, README): SVG nền trong suốt, KHÔNG ô nền, KHÔNG chữ trong ảnh; có `-light`/
      `-adaptive` khi thiếu tương phản (≥ 3:1) trên nền Sáng/Tối; tên sản phẩm đặt bằng chữ giao diện cạnh logo
- [x] Icon hệ điều hành (nền đặc, sinh TỪ logo trong suốt): `.ico` đủ lớp 16/24/32/48/64/128/256, favicon 16/32/96, apple-touch 180,
      PWA 192/512 + maskable (vùng an toàn bán kính 40%), khay 16-64 (cỡ nhỏ tối ưu theo điểm ảnh, không thu nhỏ thô), 1x/2x/3x
- [x] Không cắt vào hình ở cỡ nào (ô cắt `emblem` chứa trọn đường bao + lề); đo hộp bao bằng máy, nhân alpha trước khi thu nhỏ
- [x] `apps/tray/src-tauri/icons/` SINH từ dây chuyền `tools/brand` (không chép tay); thêm vào dây chuyền: ảnh bộ cài NSIS (header
      150x57, sidebar 164x314, BMP), biểu tượng bộ gỡ, biểu tượng toast
- [x] CSS giao diện: bỏ `border-radius`, `clip-path`, `mask`, `object-fit: cover` trên logo nền trong suốt
- [x] CI: `python3 -I .standards/scripts/check-logo-nen.py assets/brand website/public apps/tray/public --css website/src apps/tray/src`
      (Pillow ghim bản); ngoại lệ ⇒ `--bo-qua` kèm lý do ở `assets/brand/README.md`
      Xong 11/12/2026: `tools/brand` thêm khay `tray-{16,20,24,28,32,48,64}`, `toast-icon.png`, `uninstall.ico`, `nsis-header.bmp`,
      `nsis-sidebar.bmp`; `check-logo-nen.py` 0 vi phạm, chạy ở job `brand` của CI (ngoại lệ ghi ở `assets/brand/README.md`)

### PB3 - Bộ cài Windows chuyên nghiệp (NSIS, HD-0072; gói ký thật ⇒ P7)

- [x] `tauri.conf.json`: `bundle.active`, `targets: ["nsis"]` (không msi), `windows.nsis.installMode: "currentUser"`,
      `startMenuFolder: "TsuMIND"`, `installerIcon`, `headerImage`, `sidebarImage`, `languages: ["Vietnamese"]`; tệp khay
      `tsuguard-tray.exe`; cài không UAC, gỡ không xoá dữ liệu người dùng
      Xong 11/12/2026: cấu hình ở `tauri.conf.json`; `resources` (chép `tsuguard.exe` cạnh khay) ở `tauri.bundle.conf.json`, chỉ nạp khi đóng gói
- [x] Tài nguyên phiên bản + biểu tượng nhúng vào MỌI `.exe` (khay, `tsuguard.exe` CLI/daemon, bộ cài, bộ gỡ): `ProductName` "Tsu Guard",
      `CompanyName`/`Publisher` "TsuMIND", `FileDescription` tiếng Việt, `LegalCopyright` "© TsuMIND", `FileVersion` = bản phát hành,
      icon (Explorer, Task Manager, thanh tác vụ, Alt+Tab, "Cài đặt ⇒ Ứng dụng" hiện đúng biểu tượng + nhà phát hành + dung lượng)
      Xong 11/12/2026: CLI qua `crates/tsuguard-cli/build.rs` (`winresource`, chỉ Windows); khay + bộ cài qua `bundle.publisher/copyright/shortDescription`. Còn xác minh bằng mắt ở bản thử (PB7)
- [x] Lối tắt Start menu có AUMID `TsuMIND.TsuGuard` (toast mang biểu tượng + tên đúng), mục khởi động cùng Windows tên + biểu tượng
      rõ ràng, tooltip khay "Tsu Guard - đang bảo vệ" + trạng thái
      Tooltip khay mặc định "Tsu Guard - đang bảo vệ", có huy hiệu ⇒ "Tsu Guard - <nhãn>" (xong 11/12/2026). Mục khởi động cùng Windows: ứng dụng
      CHƯA tạo mục nào (không plugin autostart) ⇒ khi thêm tuỳ chọn "Khởi động cùng Windows" (mặc định tắt, chủ dự án chốt) phải đặt tên + biểu tượng rõ ràng.
      Làm 11/12/2026 (phần toast): `toast.ps1` đăng ký AUMID `com.tsumind.tsuguard` (= identifier Tauri, khớp lối tắt NSIS) ở HKCU (DisplayName "Tsu Guard" + IconUri =
      `%LOCALAPPDATA%\Tsu Guard\toast-icon.png`, bộ cài đặt cạnh khay qua `tauri.bundle.conf.json`), lùi về AUMID PowerShell nếu lỗi; đã
      kiểm đăng ký trên Windows PowerShell thật.
      Kiểm thật 14/12/2026 (artifact CI run 49240171752, Windows 11 máy này): lối tắt `Start Menu\Programs\TsuMIND\Tsu Guard.lnk` có
      `System.AppUserModel.ID` = `com.tsumind.tsuguard` (khớp toast). Quyết định mục khởi động (chủ dự án ủy quyền agent chọn 14/12/2026):
      KHÔNG thêm mục `Run` ở bản đầu - lớp bảo vệ là cổng Git/hook/daemon (WSL), khay chỉ là giao diện xem; `posture` coi mục `Run` mới là
      tín hiệu đáng ngờ nên tự thêm sẽ gây nhiễu. Thêm sau nếu người dùng cần, mặc định tắt, tên + biểu tượng "Tsu Guard"
- [x] Bản thử không ký (CI artifact hoặc dựng chéo) cài/gỡ trên Windows thật: không UAC, trang bộ cài đúng nhận diện, khay + cửa sổ
      mở lại sau cài, gỡ sạch (chỉ phần chương trình), `--update-failed` khi bộ cài lỗi (gộp kiểm tay của DP-0003, phần ký ⇒ P7)
      Xong 14/12/2026 (artifact `tsuguard-nsis-thu-khong-ky`, SHA-256 `37fe30b6...`): `/S` cài KHÔNG UAC vào `%LOCALAPPDATA%\Tsu Guard`
      (`tsuguard-tray.exe`, `tsuguard.exe`, `toast-icon.png`, `uninstall.exe`); mục gỡ ở HKCU (HKLM trống), Publisher "TsuMIND", bản 0.1.0,
      icon = khay; tài nguyên phiên bản khay + CLI đủ ProductName/CompanyName/FileDescription/FileVersion/LegalCopyright; khay chạy, cửa
      sổ tiêu đề "Tsu Guard", 1 WebView2; `uninstall.exe /S` xoá thư mục chương trình + lối tắt Start menu/Desktop + mục gỡ, GIỮ dữ liệu
      `%LOCALAPPDATA%\TsuGuard`. Sai lệch đã biết: `setup.exe`/`uninstall.exe` thiếu `CompanyName` (mẫu NSIS của Tauri CLI 2.13 không có
      dòng này, hook không thêm được; Publisher trong "Ứng dụng" vẫn đúng). Ảnh từng trang bộ cài ⇒ PB7; `--update-failed` ⇒ P7 (cần gói ký)
- [x] `check-install-update.sh` thoát 0; `app-integrity.json` khai `update_gate.silent_test` trỏ test 6 ca (`a_`..`e_` + cài và mở lại)
      Xong 11/12/2026: `silent_test` trỏ `crates/tsuguard-cli/src/update_cmd.rs` (test `a_`..`e_` có sẵn); cổng thoát 0
      CI (job `windows`) dựng bộ cài NSIS thử KHÔNG ký, artifact `tsuguard-nsis-thu-khong-ky` (7 ngày). Còn lại của PB3: AUMID lối tắt
      Start menu + kiểm tay cài/gỡ trên Windows thật bằng artifact đó (cần chủ dự án/máy Windows)

### PB4 - Giao diện phần mềm (khay Tauri, DESIGN_SYSTEM 5.1, ADR-0033)

- [x] `data-platform="desktop"`; nút chính gradient cùng tông (`primary-from/to`, bóng mềm), kính mờ CHỈ ở thanh đầu/menu/hộp thoại,
      nền đặc khi tương phản cao hoặc tắt trong suốt (`forced-colors`); bố cục tối giản; chạy lại ảnh vàng Playwright
      Xong 11/12/2026: nút chính `--button-gradient` + bóng, kính mờ ở `.topbar`/`.modal`, nền đặc khi `forced-colors`/`prefers-contrast`/
      `prefers-reduced-transparency`; e2e axe 22/22 (khay chưa có ảnh vàng so điểm ảnh - ảnh nghiệm thu thật ở PB7)
- [x] Biểu tượng + tiêu đề cửa sổ, Sáng/Tối theo Windows; trạng thái rỗng, đang tải, lỗi đều có thiết kế; DPI 100-200% không vỡ
      chữ/icon; axe WCAG 2.2 AA 0 lỗi
      Xong 14/12/2026: tiêu đề "Tsu Guard" + icon cửa sổ = `default_window_icon` (icon.ico, đã thấy ở PB3); "Hệ thống" theo
      `prefers-color-scheme` của WebView2 (= Windows), chọn Sáng/Tối đổi cả thanh tiêu đề gốc (`setTheme`, quyền
      `core:window:allow-set-theme`, THREAT_MODEL T-W1); danh sách có khung chờ `aria-busy`, khối lỗi (tiêu đề + giải thích + "Thử lại",
      không còn hiện kèm "không có cảnh báo"), khối rỗng riêng cho từng bộ lọc; e2e `trang-thai-dpi.spec.ts`: DPI 100/150/200% ở
      640x480 + 960x680 không cuộn ngang/chồng/tràn, logo SVG 28x28; axe nâng lên `wcag22aa` ở mọi spec: e2e 36/36, Vitest 32/32.
      Ảnh thật trên Windows (thanh tiêu đề Sáng/Tối, DPI) ⇒ PB7
- [x] Danh sách nền tảng là MỘT mảng trong mã (chỉ `windows`); gỡ chuỗi/thẻ/modal/nút của Linux, macOS, iOS ở Giới thiệu, Cài đặt,
      modal cập nhật; GIỮ `paused: true` trong bản kê và Release đã phát hành (HD-0184)
- [x] Gỡ Pro nếu còn dấu vết (`git grep -iE "tsulic|pro_until|TsuBadge|ProPurchase|billing|tsumind\.com/pro"` trống); nút Ủng hộ chỉ ở Cài
      đặt + Giới thiệu, modal nguyên văn `UNG_HO_VA_MO_NGOAI_APP.md` mục 2 (HD-0105 B)
- [x] Mọi lối ra ngoài app (trang thu hồi khoá `revoke.rs`, Ủng hộ, Tải thủ công) qua modal xác nhận (focus "Huỷ", Esc = Huỷ) + danh sách
      trắng ghim trong mã; lệnh Rust riêng, gỡ quyền `opener` rộng khỏi capability; đủ bảng ca test mục 3 điểm 9; cập nhật THREAT_MODEL
      Xong 11/12/2026: `external.rs` (danh sách trắng + bảng ca mục 3 điểm 9, đối chiếu `revoke::all()`), lệnh `guide_url`/`external_check`/`open_external`
      thay `open_guide`/`open_update_page`, modal `alertdialog`, màn "Giới thiệu" + "Ủng hộ" nguyên văn (khay chưa có màn Cài đặt riêng); THREAT_MODEL T-W6;
      Vitest 29/29. Không có bản dựng `play`/`appstore` (ca (e) không áp dụng). Tooltip/thanh tác vụ Windows ⇒ PB7

### PB5 - Website `guard.tsumind.com` (giữ bố cục riêng; chỉ đổi màu/nhận diện theo chuẩn)

- [x] Logo đầu trang trọn vẹn, nền trong suốt, không bo/cắt, Sáng + Tối, 390 và 1280 px; favicon đủ cỡ + manifest + `og-image` sinh từ nguồn mới
      Xong 14/12/2026: đầu trang đổi từ icon có ô nền sang `tsuguard-mark{,-light}.svg` (CSS chọn theo `data-theme`), gỡ
      `tsuguard-app-icon-128.*` không còn dùng; `tools/brand` ghi luôn bản sao favicon/apple-touch/android/maskable/manifest + logo của
      website ⇒ job `brand` (`--check`) bắt lệch; `npm run og` chạy lại ra đúng từng byte. Ảnh `docs/anh-nghiem-thu/website/dau-trang-{390,1280}-{sang,toi}.png`
      (`npm run chup-nghiem-thu`)
- [~] Hero + trang tải về: thêm ảnh chụp THẬT khay + bộ cài (dữ liệu giả, sinh tái lập bằng script như `npm run og`) bên cạnh bản
      chạy thử terminal; mô tả đúng "Windows" (không "Linux, macOS: tạm dừng", không `brew`/`apt`/`dnf`)
      Làm 14/12/2026: ảnh khay thật (giao diện khay + API giả, `npm run chup-khay`, Sáng/Tối, 1x/2x) ở mục "Nền tảng và tải về";
      hero giữ terminal chạy thử làm hình duy nhất (bố cục riêng, ARCHITECTURE mục 7). Mô tả chỉ "Windows (kèm WSL)". Còn: ảnh
      các trang bộ cài NSIS - chỉ chụp được trên Windows ⇒ làm cùng PB7 rồi thêm vào cùng mục
- [x] Nút chính dùng `var(--button-gradient)`; không trang/khối Pro; nút Ủng hộ chỉ liên kết `tsumind.com/ung-ho?app=tsuguard`
      Xong 11/12/2026: `.nut--chinh` dùng `--button-gradient` + `--primary-shadow`; không có trang/khối Pro; website chưa có nút Ủng hộ (chỉ khay) - thêm khi chủ dự án muốn; check:a11y/theme 0 lỗi
- [x] Mục tải về: nút `.exe` + `winget install tsumind.TsuGuard` + `scoop install tsuguard` (hiện "đang hoàn thiện" tới khi có bản ký)
      Xong 11/12/2026: nêu `winget install tsumind.TsuGuard` + `scoop install tsuguard` kèm "chỉ chạy được khi bản đầu ra mắt"; nút `.exe` thêm khi có bản ký (P7)
- [x] CI thêm `python3 -I .standards/scripts/check-nen-tang-dung.py website/src apps/tray/src README.md`; axe + Lighthouse đạt ngân sách
      Xong 11/12/2026: bước ở job `website`; gỡ mục Linux/macOS khỏi trang chủ, README chỉ nêu Windows; 0 vi phạm
- [x] Phiếu `WEB` cho `tsumind-org/tsumind` (logo trong suốt mới + danh sách nền tảng đổi) để `tsumind.com/apps` đồng bộ - xong 11/12/2026: WEB-0030 (đặt ở repo `tsudev`)

### PB6 - Phát hành tự động (HD-0084)

- [~] `app-integrity.json` khai `version_raise` (hoặc `na` kèm lý do); chép `kenh-phat-hanh.yml`; job `nang-latest` sau job xuất bản
      Release trong `release.yml`; thử `nang-ban-ke.py --dry-run`; phiếu `XD` xin đặt Environment + secret khi sẵn sàng
      Xong 11/12/2026: `version_raise` khai + `kenh-phat-hanh.yml` chép (chạy khi biến repo `PHAT_HANH_SAN_SANG=true`), cổng 5e ĐẠT, `--dry-run` 404 (chưa
      có Release, đúng dự kiến), phiếu XD-0055 (đặt ở `tsudev`). Còn: job `nang-latest` trong `release.yml` ⇒ làm cùng P7 (chưa có `release.yml`)

### PB7 - Nghiệm thu bằng ảnh chụp thật (BRAND_ASSETS 15.2 điểm 5), lưu ở `docs/anh-nghiem-thu/`, không chứa dữ liệu thật

- [x] Website: đầu trang 390 + 1280 px, Sáng/Tối; favicon trên tab
      Xong 14/12/2026: đầu trang `docs/anh-nghiem-thu/website/dau-trang-{390,1280}-{sang,toi}.png` (`npm run chup-nghiem-thu`); favicon trên
      tab Edge thật `favicon-tab-{sang,toi}.png` (`npm run chup-favicon-tab`, chạy trong WSL: hồ sơ Edge TẠM, chỉ chụp cửa sổ đó bằng
      `PrintWindow`, giao diện trình duyệt đặt theo chế độ chụp, xoá hồ sơ tạm sau khi chụp). Lệnh chụp tự động CHƯA ỔN ĐỊNH: khi máy tải cao
      (~20 trên 3 nhân) Edge không vẽ xong vùng nội dung trong 60 s ⇒ script báo lỗi, thử lại 3 lần, không ghi ảnh hỏng. Ảnh đang lưu
      là lượt chụp đạt lúc 20:49 14/12/2026 trên Edge thật
- [~] Windows, phần làm được không cần chụp màn hình: 24/12/2026 trên Windows 11 thật, 100% DPI, bộ cài thử không ký từ CI của PR #92,
      `scripts/chup-nghiem-thu-windows.ps1` ⇒ `docs/anh-nghiem-thu/windows/`: 5 trang bộ cài, 2 trang gỡ, cửa sổ khay Tối; lối tắt Start menu
      (thư mục TsuMIND, AppID `com.tsumind.tsuguard`) và Desktop; mục gỡ đúng tên, nhà phát hành; thông tin tệp `.exe`; gỡ xong không
      còn thư mục cài, mục gỡ, lối tắt; dữ liệu ứng dụng và khoá `HKCU\Software\TsuMIND\Tsu Guard` được giữ vì không chọn "Xóa dữ liệu
      ứng dụng" (đúng thiết kế Tauri). Bắt được và đã sửa: trình gỡ dùng biểu tượng mặc định của NSIS, thông báo lỗi khay lọt lỗi phân tích JSON
- [ ] Windows, phần cần chủ dự án thao tác trên màn hình: thanh tác vụ + Alt+Tab, biểu tượng khay Sáng/Tối ở 100/150/200% DPI, toast, "Cài
      đặt ⇒ Ứng dụng", Explorer (thuộc tính ⇒ Chi tiết), cửa sổ khay chế độ Sáng
- [ ] Đóng các phiếu HD-0072/0084/0105/0126/0141/0162/0184 (điền mục 7 "Kết quả" từng phiếu)

Nghiệm thu: `check-logo-nen.py`, `check-nen-tang-dung.py`, `check-install-update.sh`, `check-standards.sh`, `cargo test --workspace`,
clippy, axe + Vitest/Playwright xanh; ảnh chụp PB7 cho thấy biểu tượng/giao diện đồng nhất, sắc nét, đủ cỡ. Phần cần gói ký thật ⇒ P7.

## Phase TM - Đổi hết tên TsuDEV → TsuMIND + chỉ tiếng Việt (phiếu HD-0007 = TM7, HD-0018; lập 14/12/2026)

Rà phiếu 14/12/2026: `NAMING_LEGACY=full NAMING_STRICT=1 .standards/scripts/check-naming.sh` báo **221 dòng** (chế độ mặc định đạt);
khay còn modal khoá vi/en, website còn `hreflang`. Một ngữ cảnh riêng; PR riêng cho từng nhóm (đổi tên / i18n).

- [x] Phân loại 221 dòng: (a) đổi - README, SECURITY.md, AGENTS.md, ARCHITECTURE/PLAN (chữ hiển thị), `.gitignore` đầu tệp, khoá
      `localStorage` `tsudev-theme` của website (theo lớp nền chung - hỏi website chính trước khi đổi); (b) GIỮ + `TMNC-EXCEPTION`/
      `allowlist-legacy.txt` - entropy DPAPI `TsuDEV.TsuGuard.history-key.v1` (`keystore.rs`, đổi = mất khoá lịch sử), đường dẫn máy chủ
      `/.well-known/tsudev/` (E1, ADR-0013), phát hiện thư mục cũ `.config/tsudev` (`audit.rs`), tên tệp mẫu trong test, URL chuyển hướng
      cũ `guard.tsudev.com`; (c) lịch sử - INCIDENT-RUNBOOK, ADR, `logs/` (ngoài phạm vi cổng)
- [x] `SECURITY.md` + README: chủ thể TsuMIND, liên hệ `tsumind.com`; 5 dòng `tsudev-org/` còn lại ⇒ `tsumind-org/`
- [x] Cổng `NAMING_LEGACY=full NAMING_STRICT=1 check-naming.sh` thoát 0 rồi bật trong CI (job `rust` hoặc bước cổng chuẩn)
- [x] HD-0018: khay chỉ một bộ chuỗi `vi` - modal khoá bỏ nhánh `en` (`Gate.tsx`, `mockApi.ts`, `types.ts`, lõi `lock_text_in`; test so
      bảng nguyên văn chỉ giữ `vi`), `?lang=en` của bản thử bỏ; website gỡ `hreflang`; README/ghi chú phát hành chỉ tiếng Việt
- [x] Test (cargo test, Vitest, Playwright, check-standards) xanh trong CI của PR #86; đóng phiếu HD-0007, TM7, HD-0018 (điền "Kết quả")

Xong 23/12/2026 cùng HD-0248/0251 (ADR-0017): AGPL-3.0-only, gỡ GitHub của hệ và lời ủng hộ khỏi bề mặt người dùng, trang website đổi sang
`/security/`, `/changelog/`. Khoá giao diện của website là `tsumind-theme` (trang chưa từng chạy nên không cần đọc khoá cũ).

Nghiệm thu: cổng naming chặt đạt trong CI; giao diện khay/website không còn chuỗi EN; khoá ký/updater/entropy DPAPI không đổi
(`git diff` các tệp khoá rỗng).

## Phase P7 - Đóng gói Windows, ký số (chặng 2)

- [~] (24/12/2026: `.exe` đã phát hành 26.12.2401, Scoop có `tsumind/tsuguard`; winget đã soạn `packaging/winget.py`, đã nộp winget-pkgs#516027, chờ duyệt) Đóng gói Windows: `.exe` cài theo người dùng, winget (`tsumind.TsuGuard`), Scoop theo `.standards/docs/PACKAGING.md` + `DISTRIBUTION_TRUST.md`
- [x] (24/12/2026: chạy thật ở lượt phát hành 51511184655, có trong bộ cài 26.12.2401) CI dựng `x86_64-unknown-linux-musl` tĩnh, đưa vào gói Windows (ADR-0011) - KHÔNG asset Linux riêng. Lưu ý (P4b 03/12/2026): `libsqlite3-sys`
      (bundled) cần trình biên dịch C cho musl (`musl-tools` hoặc `cargo-zigbuild` ghim phiên bản); `wsl install` đã kiểm bằng ELF glibc
- [x] `wsl install|sync` kiểm `uname -m` từng bản WSL: khác `x86_64` (máy Windows 11 ARM, distro `aarch64`) ⇒ bỏ qua bản đó, báo rõ "chưa hỗ trợ
      aarch64" thay vì `Exec format error` (đánh đổi một target x64, ADR-0009 2.2.1 bộ quy ước - `docs/vi/PHAT-TRIEN.md` mục 1)
      - xong 03/12/2026: probe thêm `arch=$(uname -m)`; kiến trúc gói đọc từ header ELF (`e_machine`, chỉ ELF64 LE x86_64/aarch64,
      khác ⇒ từ chối khi nạp); lệch ⇒ `install`/`sync` không đặt gì, không ghi `wsl.json`, giữ bản đang chạy; `--all` vẫn làm các bản khác
- [ ] Cập nhật một chạm với gói thật (Phase DP-0003 ⇒ P7): `bundle` NSIS `installMode: "currentUser"`, tệp khay `tsuguard-tray.exe`
      (`update_cmd::TRAY_STEM`), bộ cài `/S` chờ/thoát khay đang chạy; kiểm tay trên Windows thật: không UAC, không cửa sổ bộ cài, khay
      mở lại đúng cửa sổ, `--update-failed` khi bộ cài lỗi, gỡ không xoá dữ liệu; kênh Scoop `scoop update` ngầm
- [x] (24/12/2026: `update/release.rs`, `packaging/mo_ta_goi.py`, ADR-0013) Khớp khuôn **mô tả gói có chữ ký** `APP_INTEGRITY.md` 2.7.1 (v2.3.0, bộ quy ước 13.24.0) trước bản đầu: `release.json` (ADR-0013)
      đã đủ thực chất (khoá riêng sản phẩm, `version == latest`, cỡ + SHA-256, khoá rỗng ⇒ fail closed, test (f) =
      `ha_cap_lech_phien_ban_...`) nhưng lệch khuôn: tên `<repo>_<V>_update-windows-x64.json(.sig)`, trường `arch` + `asset` (một gói
      thay mảng `files`), URL dựng từ hằng số + `latest`. Đổi cả `update/release.rs` + pipeline phát hành + ADR-0013 cùng lúc
- [x] (26/12/2026) Fuzz bộ đọc của phần cập nhật và JSON của hook Claude (rà độc lập PR #104): 4 đích `update_jws`, `update_manifest`,
      `update_release` (ký đầu vào bằng khoá chỉ cho fuzz để tới được phần đọc sau chữ ký), `claude_hook` (kèm bộ tách lệnh phát hành S5);
      9 phút mỗi đích: jws 1 905 459, manifest 641 652, release 641 623, hook 748 622 lượt. Tìm ra và đã sửa: header chữ ký có byte không
      phải UTF-8 trong trường lạ vẫn được nhận (vẫn cần đúng khoá ghim). Đọc mã tìm thêm: chuỗi `cd` lặp làm bộ nhớ tăng theo bình phương (nay quá 4096 byte thì báo không rõ thư mục),
      dữ liệu hook quá 8 MiB bị cắt giữa ký tự thì im lặng cho qua (nay cảnh báo). Hạt giống ở `fuzz/seeds/`, chạy trong `fuzz-git.yml`
- [ ] Cập nhật xong trên Windows thì tự chạy `wsl sync` như ADR-0011 mục 3.4 đã hứa (rà độc lập PR #111: mã chưa có chỗ nào gọi, bản trong WSL ở lại
      phiên bản cũ tới khi người dùng gõ tay); kèm nhắc cài lại hook khi thiếu sự kiện mới
- [ ] `wsl sync` thay tệp xong mà khởi động lại daemon lỗi thì lần chạy sau báo "đã đúng bản" và không thử lại (gặp thật 29/12/2026, WSL quá tải trả
      `WSAETIMEDOUT`): daemon bản cũ chạy tiếp vô hạn. Sửa: chỉ ghi sổ sau khi khởi động lại được, hoặc so phiên bản daemon đang chạy; mã thoát khác 0
- [ ] Ký số bằng khoá sinh trên máy sạch (GitHub Actions secret/token phần cứng), artifact attestation, `SHA256SUMS`
- [x] (24/12/2026: đã chạy; Trapmine gắn cờ, chủ dự án chấp nhận) Phiếu AV1 (DISTRIBUTION_TRUST 3, 3.1): Release NHÁP + job VirusTotal dùng chung; sạch mới công bố; bị gắn cờ ⇒ `docs/store/antivirus.md`
      + nộp báo nhầm <= 48 giờ (C7). Website lên mạng ⇒ kiểm `guard.tsumind.com` trên VirusTotal + Google Safe Browsing
- [~] (24/12/2026: `packaging/giay_phep_ben_thu_ba.py` + `tauri.release.conf.json`, kiểm ở lần dựng đầu) Gói phát hành kèm giấy phép + NOTICE của phụ thuộc (có `tsubak` của tsulink, Apache-2.0 - liên kết vào `tsuguard`)
- [ ] Tuyên bố liên tục khoá (`DISTRIBUTION_TRUST.md` 2.1, phiếu DP-0005 - không áp dụng lúc chưa có khoá): khi có khoá ký đầu tiên, nếu bộ
      quy ước yêu cầu cho sản phẩm mới ⇒ `docs/key-continuity/tsuguard.json` theo `templates/lien-tuc-khoa/`, ký trong CI
- [~] (24/12/2026: đã ghim `tsuguard-updater-2026`; bản kê có `tsuguard`; 29/12/2026: lên 26.12.2701 từ bản N-1 bằng lệnh đạt, còn bấm nút thật ở lần lên bản kế) Updater (ADR-0013 mục 5-7): khoá phát hành, ghim `keys::RELEASE`,
      pipeline ký mô tả gói; thêm mục `tsuguard` vào bản kê chung SAU KHI bộ cài tải được; `app-integrity.json` + test cổng
      "bản cũ thấy yêu cầu cập nhật" (dựng với `TSUGUARD_GATE_TEST_VERSION`)
- [x] (xong ở Phase PK) (⇒ Phase PK, ADR-0015) Khay: kiểm bản kê khi mở + 6 giờ/lần (gọi `tsuguard update check --json`), modal khoá vi/en nguyên văn `APP_INTEGRITY` 2.2
      (khay khoá toàn màn; CLI đã từ chối lệnh tương tác + khoá dính - ADR-0013 mục 2.4)
- [⏸] macOS, APT/RPM, Homebrew: **tạm dừng theo ADR-0009** (phiếu UT1) - chờ chủ dự án ấn định ngày, không tự chọn (PLAN mục 8.1 giữ làm tư liệu)
- [x] `CHANGELOG.md`, `SECURITY.md` liên hệ thật (24/12/2026); website: Phase PW

Nghiệm thu (PLAN mục 6): checklist `PACKAGING.md` mục 9.

## Phase PT1 - Cảnh báo thời gian thực tới chính agent (ADR-0018; chủ dự án yêu cầu 26/12/2026)

- [x] (27/12/2026) Cảnh báo hook Claude kèm `additionalContext` cho agent, ngoài `systemMessage` cho người dùng
- [x] (27/12/2026) Cổng `claude_output`: quét đầu ra lệnh, `Read`, `Grep`, `WebFetch`, MCP; nhận công cụ `PowerShell`
- [x] (27/12/2026) Cảnh báo S4 của daemon tới agent đang sửa đúng repo; quét lại trước khi báo; một lần mỗi phiên
- [x] (27/12/2026) `project_roots` dạng `~/...` được mở rộng ở mọi nơi đọc (trước đó daemon theo dõi 0 thư mục)
- [x] (27/12/2026) `SessionStart` báo khi daemon đã cài mà không chạy hoặc theo dõi 0 thư mục
- [x] (27/12/2026) `install --claude` nâng cấp hook bản cũ, gỡ vẫn đúng từng byte
- [x] (29/12/2026) Phát hành 26.12.2701, cập nhật máy này (Windows và WSL); gọi thẳng hook đã cài bằng token giả đạt 3 tình huống; độ trễ hook
      34-96 ms khi máy rảnh ở WSL, đạt ngưỡng 150 ms (Windows chưa đạt, mục dưới)
- [x] (29/12/2026) Phiên Claude Code thật ở WSL: đầu ra lệnh, script khác ghi tệp, agent ghi tệp đều có cảnh báo tới agent
- [x] (29/12/2026) Phiên Claude Code thật ở Windows, bản 26.12.2701: đầu ra lệnh, script ghi tệp, agent ghi tệp đều có cảnh báo tới agent. Cảnh báo của
      script ghi sai nguồn (`claude_output` thay vì tệp); phát lại đúng dữ liệu phiên đó qua bản của PR #116 thì báo đúng tệp và dòng
- [x] (29/12/2026, chờ phát hành) Độ trễ hook trên Windows (161-191 ms, trong đó một lần gọi git 122 ms): tự dò `.git`; chỉ gọi git khi đang ở
      thư mục con và gốc repo có `.tsuguard.toml` hoặc `.gitleaksignore`. Git vẫn là nơi xác nhận chủ repo (`safe.directory`), có test giả lập chủ khác
- [x] (29/12/2026, chờ phát hành) `claude_output` bỏ trường agent không thấy: `bashEditDiff` của Bash (thủ phạm) và `base64` của `Read`. Dòng thêm trong
      `bashEditDiff` dẫn tới kiểm ngay tệp đó như S4, không cần daemon. Cùng giá trị lặp trong một đầu ra chỉ còn một dòng. Không chặn lặp giữa các
      lần gọi: subagent dùng chung mã phiên nhưng ngữ cảnh riêng, chặn thì có agent không được báo
- [x] (29/12/2026) Đo lại độ trễ hook trên Windows bằng bộ cài thử của CI (PR #116), 15 lần mỗi tình huống, xen kẽ hai bản, máy đang tải nặng:
      trung vị 60-106 ms (bản 26.12.2701 cùng lúc: 204-340 ms), đạt ngưỡng 150 ms
- [ ] Phát hành 26.12.2901 có hai sửa đổi trên, cập nhật máy này (Windows và WSL), gọi thử hook đã cài

Nghiệm thu: trên bản đã cài, agent nhận được cảnh báo (không có giá trị) khi ghi secret vào tệp chưa gitignore, khi đầu ra lệnh có secret, và khi
một script khác ghi secret vào repo đang sửa; hook thêm dưới 150 ms trung vị mỗi lần gọi.

## Phase PT2 - Daemon chạy gốc trên Windows

Hiện daemon (S4, S7, S8, S9) chỉ chạy trong WSL; repo nằm trên ổ Windows và Claude Code gốc Windows chỉ có hook và cổng Git.

- [ ] ADR: IPC named pipe có ACL chỉ cho đúng SID người dùng, từ chối client từ xa; cập nhật `THREAT_MODEL.md` trước khi viết mã
- [ ] `ipc::serve`/`request` cho Windows cùng giao thức `PROTO`; `agent_feed` dùng lại nguyên
- [ ] S4 trên thư mục Windows (`ReadDirectoryChangesW` qua `notify`); tràn bộ đệm ⇒ quét bù, không mất sự kiện im lặng
- [ ] Một daemon một người dùng, tự chạy cùng khay, theo người dùng, không UAC, không tác vụ quyền cao
- [ ] Khay gộp cảnh báo của daemon Windows và daemon từng bản WSL, ghi rõ nguồn, không báo trùng
- [ ] Trình cài hỏi bật hook Claude Code phía Windows ở lần chạy đầu; gỡ đúng từng byte
- [ ] Đo: RAM dưới 60 MB, CPU nghỉ gần 0, ghi tệp ⇒ cảnh báo dưới 2 giây; job CI Windows chạy test S4 thật

Nghiệm thu: máy Windows không có WSL vẫn có đủ S1, S2, S4, S8 và agent nhận cảnh báo như PT1.

## Phase PT3 - Phát hiện lỗ hổng trong mã, phụ thuộc và cấu hình ngay khi sửa

Chỉ chạy trên máy (ADR-0008 bộ quy ước): không gửi mã hay danh sách phụ thuộc đi đâu.

- [ ] ADR phạm vi: chỉ các mẫu có độ chính xác đo được; không thay trình phân tích chuyên dụng. Nêu rõ giới hạn trong tài liệu
- [ ] Luật mã nguồn theo ngôn ngữ (TypeScript, Python, Rust, PowerShell, shell): ghép chuỗi vào SQL/lệnh hệ thống, tắt kiểm TLS, giải tuần tự
      dữ liệu không tin cậy, mật mã yếu, `eval` dữ liệu ngoài; chỉ báo trên dòng agent vừa thêm
- [ ] Cấu hình: workflow GitHub Actions quyền rộng, action không ghim SHA, `pull_request_target` checkout mã ngoài; Dockerfile chạy root/chép
      `.env`; cấu hình bucket hay CORS mở
- [ ] Phụ thuộc: cảnh báo khi agent thêm gói mới có dấu hiệu lạ (tên gần giống gói phổ biến, script cài đặt, URL ngoài registry, thiếu lockfile)
- [ ] Lỗ hổng đã biết: gói dữ liệu OSV rút gọn, ký bằng CI, đi kèm bản cập nhật (E2), tra ngoại tuyến. Tải dữ liệu riêng theo lịch thì cần ADR
      và chủ dự án duyệt trước
- [ ] Nối vào hook Claude (`PreToolUse` ghi tệp, `PostToolUse`), cổng Git và S4 qua cùng `Policy`; mặc định chỉ cảnh báo
- [ ] Bộ mẫu đúng/sai cho từng luật trong `tests/`; luật nào báo nhầm trên 5% thì tắt mặc định

Nghiệm thu: báo cáo độ chính xác và độ phủ từng luật; agent thêm mã lỗi mẫu nhận cảnh báo trong cùng lượt; quét một tệp dưới 200 ms.

## Phase PT4 - Thống kê, phủ agent khác và đo chất lượng

- [ ] `tsuguard stats` và trang thống kê ở khay: số lần chặn/cảnh báo theo ngày, cổng, luật, repo; số đã xử lý, thời gian xử lý; chỉ lưu trên máy
- [ ] Tên tệp chứa secret cũng phải bị ẩn ở cổng Git, toast và lịch sử (PT1 mới xử lý ở hook Claude và `bypass.jsonl`); daemon tự đóng cảnh báo đã gỡ
- [ ] `bypass.jsonl`: ẩn cả `repo`/`remote` khi chính tên thư mục hoặc đích đẩy chứa secret
- [ ] Hook Claude quét lại: xoay vòng giữa các tệp chưa kiểm được để không bỏ đói lẫn nhau (cần nhiều tệp mất quyền đọc cùng lúc git lỗi); giảm thời gian tốn cho tệp mất quyền đọc lâu dài
- [ ] Hook Claude: nêu tên cả tệp vừa ghi mà không quét được vì trên 10 MB hoặc nhị phân (hiện im lặng: `agent_feed.rs` coi là đã kiểm)
- [ ] Hook Claude, danh sách "chưa kiểm kịp": bỏ tệp đã gitignore hoặc `[[allow]]`; không để giới hạn 9000 ký tự cắt mất danh sách; chỉ dựng đường dẫn cho 20 tệp được nêu
- [ ] Tar có một mục hỏng: vẫn xét các tên đã đọc được trước mục đó rồi mới ghi lỗi (hiện bỏ cả danh sách); test ".env rồi tới mục hỏng"
- [ ] Theo dõi vòng đời: cảnh báo còn mở, đã gỡ, tái xuất hiện, đã xoay khoá; nhắc lại khi còn mở quá hạn
- [ ] Agent khác Claude Code: khảo sát cơ chế hook của Codex CLI, Cursor, Gemini CLI, Copilot; công cụ nào không có hook thì dùng cổng Git, S4 và toast
- [ ] Xét che secret trong đầu ra trước khi agent thấy (`updatedToolOutput`) khi hình dạng đầu ra từng công cụ đã được kiểm chứng
- [ ] Bộ thử đầu-cuối bằng secret giả cho mọi đường (prompt, ghi, lệnh, đầu ra, script, commit, push, phát hành) chạy trước mỗi bản phát hành
- [ ] Đo báo nhầm trên các repo thật của máy; ngưỡng chấp nhận ghi trong `docs/`

Nghiệm thu: bộ thử đầu-cuối đạt trên Windows gốc và WSL; số liệu thống kê khớp nhật ký; 0 giá trị secret trong mọi đầu ra.
