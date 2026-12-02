# STATE.md - Trạng thái project tsuguard (Tsu Guard)

> Agent đọc file này ở đầu mỗi phiên và cập nhật ở cuối mỗi phiên. Quy trình: `.standards/docs/AGENT_PROTOCOL.md`.
> Checklist chi tiết: `docs/PLAN.md` phần "Checklist theo Phase".

## ⛔ Chặn đầu

ADR-0002 gỡ MỘT PHẦN bởi ADR-0010 (02/12/2026): repo Private + push qua PR + CI được phép; khoá ký, build phát hành trên
máy, Public vẫn cấm tới khi phiếu XK3 (tsumind-standards) đóng. Đầu phiên kiểm Infatica + posture theo `AGENTS.md` B.0.

## Hàng đợi task (làm từ trên xuống)

Lộ trình chốt 26/11/2026 (chi tiết + checklist: `docs/PLAN.md` "Lộ trình tới khi xong"; phiếu
`logs/handover/20261126-02_lo-trinh-den-02-2027.md`). Một ngữ cảnh = một Phase; xong thì dừng, báo `/clear`.

**Chặng 1 - agent, trên máy hiện tại, cục bộ (ADR-0002), tới 02/2027:**

- [x] **Phase P1** - lõi phát hiện + `tsuguard scan` (ADR-0004 + ngưỡng mục 6) - xong 27/11/2026
- [x] **Phase P2** - S1 cổng Git + S2 hook Claude Code + install/uninstall (ADR-0005, ADR-0007) - xong 27/11/2026
- [x] **Phase P3** - daemon + thông báo (ADR-0003) + S4 theo dõi tệp + S8 định kỳ + HMAC lịch sử (ADR-0008) - xong 27/11/2026
- [x] **Phase P4a** - khay Tauri bản Linux/WSLg (chỉ build debug) - xong 02/12/2026
- [x] **Phase P5** - S3 shell, S5 publish, S6 clipboard opt-in + `PRIVACY.md` (ADR-0009) - xong 02/12/2026
- [x] **Phase P6** - S7 kiểm định kỳ, S8 đầy đủ, S9 chỉ báo - xong 02/12/2026
- [x] **Phiếu TG1** - xong 02/12/2026: rekey thật (20 mục cũ ghim vào #21, bản lưu chỉ-đọc `history.jsonl.pre-rekey-1796199763`
      + nhãn), ADR-0010, rà lịch sử, repo **Private** `tsumind-org/tsuguard`, CI Linux 5 check xanh, Dependabot. Gói Free ⇒
      KHÔNG có ruleset/secret scanning/CodeQL cho Private (ADR-0010 mục 3.1, lớp bù: gitleaks CI + chỉ đổi `main` qua PR xanh)
- [x] **Phase PN** - xong 02/12/2026 (PR #9): crypto-agility (lịch sử v2 + `alg`/`mac_alg`, tiêu đề tệp khoá, IPC `proto`,
      `[[allow]] fingerprint_alg`; ADR-0008 mục 7), 4 target fuzz 1 giờ sạch, THREAT_MODEL T-T8/T-W1/T-W2. SBOM ⏸ P7
- [x] **Phase PD** - xong 02/12/2026 (nhánh `feat/pd-an-toan-o-dia`, PR #10: CI xanh 5/5; chạm tệp nhạy cảm `scripts/check-standards.sh` + `.standards/` ⇒ 👤 chủ dự án duyệt, KHÔNG duyệt thay theo ADR-0005): bộ quy ước lên `v11.9.0`; cổng Git chặn tệp toàn
      byte 0 (D5); cảnh báo bí mật không mã hoá trên ổ ngoài/tệp nén (S4 + S7, mục lục ZIP/tar tự viết, fuzz `archive_list` 1 giờ: 4 194 238 lượt, 0 crash); S7 quét
      worktree phụ; `PRIVACY.md` v3 ⇒ đồng ý S6 cũ hết hiệu lực (chưa ai bật S6). Chạy thật: 3 phát hiện ⇒ phiếu XK ở repo khác (dưới)
- [~] **Phiếu UT1 + NB1R** (02/12/2026, nhánh `docs/ut1-nb1r`): ARCHITECTURE/AGENTS/PLAN theo ADR-0009 (Website → Windows; Linux,
      macOS tạm dừng), `network-egress.json` + Phase PE. CÒN: sync bộ quy ước `v12.0.0` khi có tag (PR tsumind-standards#190) + cổng
      5f/5g; 3 dương tính giả của cổng egress: bộ quy ước đã sửa (71d129b, vào tag v12.0.0) ⇒ hết sau sync
- [ ] Phase kế ⇐ **TIẾP THEO**: chặng 1 đã hết Phase agent; xem PLAN "Lộ trình" (chặng 2 chờ XK3 của tsumind-standards)

**Vì sao Tsu Guard CHƯA bảo vệ được các dự án trên máy Windows này (chẩn đoán 02/12/2026, chỉ đọc):**

1. **Chưa cài gì cả**: không cổng Git (`~/.gitconfig` không có `[hook "tsuguard"]`), không hook Claude Code (`~/.claude/settings.json`
   không có `tsuguard`), không daemon (`~/.config/systemd/user/` không tồn tại), không binary trên PATH. `install` mặc định KHÔNG
   (PLAN P2 ⏸) - chờ 👤 quyết.
2. **Git trong WSL 2.53 < 2.54** ⇒ `tsuguard install` tự TỪ CHỐI cài cổng Git (Git cũ bỏ qua `[hook]` im lặng). Mọi dự án ở
   `~/projects` dùng Git WSL này. Git Windows đã 2.56.1 nhưng chưa có bản `tsuguard.exe` cho nó gọi. ⇒ 👤 `! sudo add-apt-repository
   ppa:git-core/ppa && sudo apt install git` (agent không có sudo).
3. **Chưa có bản Windows**: chưa build MSVC (P4b), máy Windows không có Rust; cấm build phát hành/ký trên máy tới khi XK3 đóng
   (ADR-0010) ⇒ không có `.exe`, khay Windows, winget/Scoop (P7). Bản chạy được duy nhất là `target/debug/tsuguard` trong WSL.
4. **Cài từ bản debug trong repo là chỗ yếu**: hook trỏ `target/debug/tsuguard` ⇒ `cargo clean`/build hỏng là mất bảo vệ, và mọi phiên
   agent sửa repo này sửa luôn mã đang canh mình. Nên cài bản `cargo install --path crates/tsuguard-cli --locked` (bản cục bộ dùng riêng,
   KHÔNG phải bản phát hành) vào `~/.cargo/bin` rồi `tsuguard install --git-bin ...` - 👤 duyệt.
5. **Chưa khai `[posture] project_roots`/`[[policy.destination]]`** ⇒ posture không quét dự án; remote chưa khai bị coi là public (sẽ
   chặn nhầm khi cài cổng Git) - cần khai `tsumind-org/*` private trước khi cài.
6. Còn mở: `audit` 02/12 thấy bí mật dạng rõ trên `E:` (mục 👤 dưới).

Thứ tự đề xuất cho 👤: (a) nâng Git WSL; (b) duyệt `cargo install` bản cục bộ + khai `config.toml`; (c) agent chạy `tsuguard install
--git --claude` (sao lưu + gỡ khôi phục đúng byte); (d) bật daemon `systemd --user`; (e) Windows gốc: chờ P4b/P7 sau XK3.
- [ ] Mỗi phiên: kiểm Infatica + `cargo run -q -p tsuguard -- posture` (mốc 02/12 sau cài lại Windows: **0**; mốc cũ 27/11: 11 = 10 IOC cũ + 1 DLL GAC hỏng mà
      P3 mới phát hiện, task Disabled); tăng ⇒ dừng, báo

**Chặng 2 - sau khi cài lại Windows (dự kiến 02/2027):**

- [ ] 👤 P-1 phần còn lại: runbook A (ngắt mạng), B (xoay bí mật từ thiết bị sạch), C (cài lại), khoá ký mới
- [ ] P-1b chuyển máy: `git format-patch` → rà từng patch → repo `tsudev-org/tsuguard` + CI + secret scanning; ADR thay ADR-0002
- [ ] P4b build Windows MSVC + khay Windows; PW website `guard.tsumind.com`; P7 đóng gói, ký số (macOS = GĐ3)

- [x] Đồng bộ bộ quy ước: lên thẳng v11.1.0 ngày 02/12/2026 (phiếu NN1). `check-standards.sh` đạt (1 lưu ý ở
      `.standards/`), `check-central-login.sh` không nghi vấn - Tsu Guard Hạng C, không đăng nhập ⇒ không cần phiếu
      RA_SOAT_DANG_NHAP.

**Chờ chủ dự án (không chặn chặng 1):**

- [ ] 👤 **Bản WSL phân phối bằng kênh nào?** (phiếu UT1, phiên điều phối 02/12/2026) - bộ cài Windows tự đặt binary Linux vào
      WSL, hay asset `linux-*` riêng trong Release? Phát triển + test phần chạy trong WSL tiếp tục (thuộc bản Windows); mọi gói/tệp
      Linux đưa ra ngoài (`.deb`/`.rpm`, asset `linux-*`, AppImage, kho APT) vẫn DỪNG tới khi chủ dự án chốt

- [ ] 👤 **Bí mật dạng rõ trên ổ `E:` (Tsu Guard `audit` 02/12/2026, ổ của máy từng nhiễm)**: kho khoá ký phát hành `.jks` + tệp mật
      khẩu kho khoá của quansu (phiếu `quansu-xanuicam/logs/handover/20261202-XK1_*`), khoá riêng PEM của app-la-ban (phiếu
      `app-la-ban/logs/handover/20261202-XK3_*`); `~/ubnd-luu-tru/kiosk.zip` có `.env` không mã hoá (chưa rõ repo sở hữu - chưa có phiếu).
      Hai phiếu CHƯA commit ở repo đích. Khoá ký: agent không xoay

- [ ] 👤 (câu (1) và (2) dưới đây đã được phiên điều phối trả lời thay theo ủy quyền của chủ dự án - phiếu TG1: rekey CÓ,
      gỡ một phần ADR-0002. TG1 mục 4: ổ WSL KHÔNG bị xoá khi cài lại ⇒ khoá ký/token trước 29/11 còn nguyên, giai đoạn B CHƯA
      làm - phiếu tsumind-standards XK3; khoá ký/build phát hành/Public giữ cấm tới khi XK3 đóng) **Windows đã cài lại 29/11/2026** (agent kiểm `systeminfo` 02/12; posture 0 IOC, task `\infatica` đã hết). Cần chủ
      dự án: (1) xác nhận rồi cho chạy `tsuguard history rekey --confirm-lost-key` (khoá DPAPI cũ mất; đến lúc đó posture
      KHÔNG ghi lịch sử); (2) cho biết giai đoạn A/B (xoay bí mật từ thiết bị sạch) đã làm chưa và có gỡ chặn ADR-0002 /
      sang chặng 2 sớm hơn 02/2027 không. Mốc posture cũ "11" không còn dùng - mốc mới 0.

- [x] Gói GitHub: chốt 02/12/2026 (agent theo ủy quyền) giữ Free + lớp bù, sau XK3 + P-1b chuyển Public - ADR-0010 mục 3.2
- [x] Git test ≥ 2.54: dựng lại 02/12/2026 (`~/.local/opt/git-2.56.1`, chữ ký + sha256 khớp); `gate.rs` 9/9 xanh cục bộ và trên
      CI. Script thêm máy chủ/khoá dự phòng (PR #7) vì kernel.org trả 502 chập chờn
- [ ] 👤 Cài `zsh`: cần mật khẩu sudo ⇒ chủ dự án gõ `! sudo apt install -y zsh` (agent không có/không nên có sudo); tới lúc đó
      test `zsh_keeps_secret_line_out_of_history` (P5) tự bỏ qua
- [x] Soát giao diện khay 02/12/2026 bằng ảnh chụp Playwright sáng/tối (dữ liệu giả): bố cục, tiếng Việt, DD/MM/YYYY, tương
      phản ổn; sửa mock không nhất quán (PR #7). Còn tuỳ chọn 👤: `cd apps/tray && npm run tauri dev` với daemon thật
- [x] `cargo-machete` 0.10.1 cài 02/12/2026: không có phụ thuộc thừa
- [ ] 👤 Xác nhận bằng mắt toast đã hiện (ADR-0003 mục 5): chạy `cargo run -q -p tsuguard -- agent test-notify`
- [ ] 👤 Có cài daemon thật (`tsuguard daemon --print-unit` ⇒ `~/.config/systemd/user/tsuguard.service`) và khai
      `[posture] project_roots` không (mặc định KHÔNG, như P2)
- [ ] 👤 Nâng Git WSL ≥ 2.54 (`ppa:git-core/ppa`, cần sudo) - chỉ cần khi CÀI THẬT cổng Git (Git hệ thống vẫn 2.53;
      test P2 dùng bản tự build `~/.local/opt/git-2.56.1`)
- [ ] 👤 Có cài thật Tsu Guard lên máy này trước 02/2027 không (`tsuguard install`; mặc định KHÔNG - PLAN P2 ⏸).
      Nếu có: khai báo remote private trong `~/.config/tsuguard/config.toml` (`[[policy.destination]]`), vì remote chưa
      khai báo bị xử như public (ADR-0007)
- [ ] 👤 Khuyến nghị (không bắt buộc) trong lúc chờ 02/2027: từ điện thoại bật passkey/2FA GitHub + email, thu hồi PAT/SSH
      key không dùng; tránh đăng nhập tài khoản mới trên máy này

## Mã băm commit cuối mỗi Phase (đối chiếu khi chuyển máy, ADR-0002 mục 6)

| Phase | Commit | Ngày |
| --- | --- | --- |
| P0a | 772fdeb | 26/11/2026 |
| P1a | d5f90c3 | 26/11/2026 |
| P0b | 304064a | 26/11/2026 |
| P1 | 8e55fce | 27/11/2026 |
| P2 | 6639774 | 27/11/2026 |
| P3 | 26cbedb | 27/11/2026 |
| P4a | 7d45dc1 | 02/12/2026 |
| P5 | aaa8c6e | 02/12/2026 |
| P6 | f5f55e8 | 02/12/2026 |
| TG1 (push đầu lên `origin/main`) | b4e01dd | 02/12/2026 |
| PN (commit mã, PR #9) | 30ac95d | 02/12/2026 |
| PD (commit mã, PR #10) | 2e08a93 | 02/12/2026 |

## Đang thực hiện

| Task | Agent | Bắt đầu |
| --- | --- | --- |

## Đã hoàn thành (mới nhất trên cùng)

- 02/12/2026 - Phase PN (agent-tsuguard, PR #9): mục lịch sử v2 (`v`, `alg=sha256`, `mac_alg=hmac-sha256` nằm trong băm;
  v1 chỉ là tiền tố ⇒ chống hạ cấp), mô-đun `keyfile` (tiêu đề `tsuguard-key v=1 kind alg wrap`; tệp cũ nâng nguyên tử sau
  khi mở được), IPC `proto` hai chiều, `[[allow]] fingerprint_alg`. **Dữ liệu thật**: 39 mục v1 + v2 #40 toàn vẹn; blob DPAPI
  262→331 byte, `fingerprint.key` 32→96 byte; bản lưu trước nâng `*.pre-pn-1796212843` (600, thư mục dữ liệu - xoá được
  sau vài tuần ổn). Fuzz 1 giờ × 4 target sạch. CI 5 check xanh. Posture đầu phiên: lần 1 báo 1 mục mốc (task
  `\Mozilla\Firefox Developer Edition Background Update`, Firefox tự tạo rồi tự gỡ ~40 s sau) - không phải IOC, tự đóng;
  posture về 0. Gợi ý cho PD/S8: Firefox dựng/gỡ task cập nhật nền thường xuyên ⇒ cân nhắc lọc theo nhà phát hành đã ký.

- 02/12/2026 - Phiếu TG1 (tsuguard-fa): `history::rekey` thêm bản lưu chỉ-đọc 0400 + nhãn SHA-256 (test), rekey thật (DPAPI
  `MethodInvocationException`; 21 mục toàn vẹn; blob cũ `.lost-1796199763`); posture 0. ADR-0010 + ADR-0008 6.1 + ADR-0002
  trạng thái; AGENTS B.0; bộ quy ước v11.3.1. Rà trước push: 9/9 mã băm Phase là tổ tiên `HEAD`, 1 tác giả, gitleaks toàn
  lịch sử sạch, rà tay `build.rs`/scripts/package.json. Repo Private tạo + push; CI (gitleaks, Rust lõi có `gate.rs` với Git
  2.56.1 dựng trong CI, audit/deny, khay). **Lỗi lớn CI bắt được**: `crates/tsuguard-core/src/secret.rs` + `apps/tray/.npmrc`
  bị mẫu `.gitignore` `*secret*`/`.npmrc` giấu khỏi git từ P1 (PR #1, AKB `ISS-20261202-1539-38b3`). Gói Free: AKB
  `LES-20261202-1540-0fb8`.

- 02/12/2026 - Phase P6 (tsuguard-p6): S8 đầy đủ (`schtasks /xml` ⇒ posture ~5 s thay ~13 s; mốc task/autorun
  `posture-baseline.json` + `--accept-baseline`; Defender; IOC `proxyware-pup` + IOC bổ sung chưa ký `<cấu hình>/ioc/`), S7
  `tsuguard audit` + daemon 7 ngày (khoá ký R3, dump R5, quyền tệp bí mật, `.gitignore`, `insteadOf` T-T4, lịch sử git), S9
  `tsuguard hygiene` (build > 5 GiB, VHDX chưa sparse - chỉ báo). `PRIVACY.md` v2. Nghiệm thu: clippy sạch, `cargo audit`
  sạch; test lõi 55 + hồi quy 8 (R6), agent 38 + `regression_p6` 3 (R3, R5, R7), daemon 2, shell 9; `gate.rs` 9 đỏ do môi
  trường (Git < 2.54, 👤 đã biết). **Chạy thật**: posture 0 phát hiện, mốc thử 205 mục; hygiene: 4 `target/` vượt ngưỡng
  (≥ 89,8 GiB build), VHDX `Ubuntu` 147,9 GiB + `Ubuntu-24.04` chưa sparse (R7); audit 47 repo, 224 631 mục trong `~`
  (4 phút 51 giây): 17 khoá ký ngoài kho an toàn (R3), 14 tệp bí mật quyền rộng, 17 repo có phát hiện trong lịch sử git
  (9 cao), 36 repo `.gitignore` thiếu mẫu. Báo nhầm đã sửa: khoá mẫu trong test SDK Flutter, migration seed có INSERT.
  Báo cáo: `~/.local/share/tsuguard/reports/audit-2026-12-02.md` (bản trước khi sửa báo nhầm; chạy lại `tsuguard audit`).

- 02/12/2026 - Phase P5 (tsuguard-p5): S3 (`shell init`/`hook shell`/`install --shell`; bash bẫy DEBUG + `history -d`,
  zsh `zshaddhistory`, PowerShell AddToHistoryHandler nối chuỗi), S5 (`hook publish` + S2 tách lệnh Bash; dựng lại nội
  dung bằng `npm pack --ignore-scripts`/`cargo package --list`/`docker save`/tệp gh release; cổng `publish` chặn cao),
  S6 (clipboard tắt mặc định, đồng ý gắn `PRIVACY_VERSION`, chỉ khay bật, kiểm toán HMAC), khay mục "Quyền riêng tư",
  `PRIVACY.md` v1, ADR-0009, ADR-0007 thêm 2 cổng. Nghiệm thu: clippy sạch; test lõi 51, agent 31, daemon 2 (gồm
  `s6_clipboard_needs_consent`), shell 9 (zsh tự bỏ qua - 👤), Vitest 13/13, Playwright + axe 9/9, `npm audit` 0,
  `cargo audit` sạch. `tests/gate.rs` đỏ vì môi trường (Git ≥ 2.54 mất khi cài lại - 👤 cũ).

- 02/12/2026 - Phase P4a (tsuguard-p4a): IPC ghi (`add_gitignore`, `mark_false_positive`, chỉ nhận `id`, nhật ký
  kiểm toán HMAC); khay `apps/tray` Tauri 2 + React/TS (danh sách cảnh báo đã che, thêm `.gitignore`, dương tính giả, hướng
  dẫn thu hồi theo nhà cung cấp bằng URL cố định, giao diện sáng/tối theo token chung, ngày DD/MM/YYYY). Nghiệm thu: Vitest
  9/9, Playwright + axe WCAG 2.1 AA 7/7, `npm audit` 0, clippy sạch, đầu-cuối daemon thật. Posture/Infatica đầu phiên:
  không có tiến trình/task; posture 0 IOC vì Windows đã cài lại 29/11 (xem mục 👤 đầu danh sách chờ).

- 27/11/2026 - Phase P3 (tsuguard-p3): crate `tsuguard-agent` (paths/probe chuyển từ CLI). Lịch sử HMAC + mốc neo 3 nơi,
  khoá bọc DPAPI qua powershell (ADR-0008; chủ dự án chọn DPAPI vì WSL không có Secret Service; Secret Service Linux thuần
  ⇒ P7; `fingerprint.key` vẫn tệp 600 vì hook cần nhanh). Daemon `tsuguard daemon`: S4 inotify (R4), S8 định kỳ + DLL GAC +
  task đổi trạng thái, SQLite đã che, khử trùng lặp, giới hạn 5/phút mỗi cảm biến, IPC Unix socket 600, toast PowerShell
  thường trực tự dựng lại. Lịch sử thật đã chuyển sang MAC (20 mục, toàn vẹn). Đo: toast lạnh 1,0-1,3 s, ấm ~10 ms, hồi
  phục 0,86-1,2 s, S4 đầu-cuối 456-509 ms. Lỗi tự phát hiện + sửa: bộ lọc thư mục S4 xét cả phần trên gốc; socket quá
  108 byte khi `TSUGUARD_HOME` sâu; lượt S8 đầu nuốt hạn mức của cảnh báo secret S4.

- 27/11/2026 - Phase P2 (tsuguard-p2): chính sách cổng ADR-0007 (`policy.rs`, repo chỉ siết, remote không rõ = public,
  chế độ nghiêm chống repo tự giấu phát hiện), tín hiệu R2/chuỗi cung ứng, `tsuguard hook git` (pre-commit cảnh báo,
  pre-push chặn), `tsuguard hook claude` (chặn lệnh gửi ra ngoài + prompt chứa secret mức cao), `install|uninstall`
  (gỡ đúng từng byte), `policy explain`, posture liệt kê repo tắt cổng. Git 2.56.1 tự build (kernel.org, sha256 + GPG)
  ở `~/.local/opt/git-2.56.1` cho test. Nghiệm thu husky thật `scripts/p2-acceptance.sh` 12/12. Sửa lỗi tự phát hiện:
  `install --dry-run` từng in lại cả `settings.json` (không lộ gì lần chạy đó - `env` chỉ có tên mô hình).

- 27/11/2026 - Phase P1 (tsuguard-p1): lõi phát hiện `tsuguard-core` (secret/che/vân tay HMAC, bộ luật gitleaks v8.30.1
  ghim sha256 + luật riêng, kiểm hình thức, mức nghiêm trọng theo ngữ cảnh, `.tsuguard.toml`/`.gitleaksignore`) +
  `tsuguard scan [--staged|--history]`. Đạt ngưỡng ADR-0004: bộ giả 100 %/0 báo nhầm, CredData F1 61,6 vs gitleaks 58,9
  (ADR-0006), 101 MB/s, hook 1 MB p95 236 ms, CLI 3,2 MB, fuzz 1 giờ 0 crash, `cargo deny` ok. Dữ liệu CredData ở
  `~/.cache/tsuguard-creddata` (~1 GB, ngoài repo, xoá được).

- 26/11/2026 - Phase P0b (tsuguard-p0b): 3 spike trong `spikes/` + ADR-0003 (toast WSL qua powershell thường trực, stdin JSON), ADR-0004 (engine B, ngưỡng P1), ADR-0005 (`[hook]` Git ≥ 2.54, 9/9 với husky/lefthook). Tắt task `\infatica` (Disabled, qua UAC). Phát hiện DLL `Microsoft.PowerShell.Commands.Utility` trong GAC bị hỏng (runbook mục 0). Posture: vẫn 10 dấu hiệu mở.

- 26/11/2026 - Phase P1a (tsuguard-a6): `tsuguard posture` + `tsuguard history` (S8 tối thiểu + lịch sử chuỗi băm).
  Quét thật: 10 dấu hiệu Infatica/KMSPico đang mở trong `~/.local/share/tsuguard/history.jsonl`.

- 26/11/2026 - Phase P0a (tsuguard-a6): git cục bộ, `.standards` v8.3.0, AGENTS.md, ADR-0001/0002, ARCHITECTURE,
  THREAT_MODEL (STRIDE), checklist Phase; đóng phiếu 01 + SEC1; ghi kết quả AV1/QR1/UI2 (giữ mở tới P4/P7).
- 26/11/2026 - P-1 một phần (tsuguard-a6): thu bằng chứng, dừng `infatica_agent.exe` (10 kết nối proxy cổng 8886).

## Quyết định quan trọng

- 27/11/2026 - Chủ dự án: remote pre-push chưa khai báo ⇒ xử như public; `UserPromptSubmit` chặn secret mức cao trở lên
  (ADR-0007, PLAN S2 cập nhật).

- 26/11/2026 - PLAN mục 8 đã trả lời: macOS xin ngoại lệ phí Apple (không được ⇒ CLI không notarize); pre-push public
  chặn mức nghiêm trọng, cảnh báo phần còn lại, chính sách cấu hình đầy đủ (thiết kế ở P2); agent AI chỉ Claude Code.

- 26/11/2026 - Tên Tsu Guard / `tsuguard`: `docs/adr/0001-ten-tsu-guard.md`
- 26/11/2026 - Phát triển cục bộ khi máy bị nhiễm: `docs/adr/0002-phat-trien-cuc-bo-khi-may-bi-nhiem.md`
- 26/11/2026 - Toast WSL → Windows: `docs/adr/0003-cau-noi-wsl-toast-windows.md`
- 26/11/2026 - Engine phát hiện B (không nhúng kingfisher): `docs/adr/0004-engine-phat-hien.md`
- 26/11/2026 - Cổng Git bằng `[hook "tsuguard"]`: `docs/adr/0005-hook-git-khai-bao-qua-config.md`

## Sự cố bảo mật

- 19/11/2026 - mã độc proxyware Infatica + loader KMSPico giả, nhiễm từ 25/06/2026: `docs/INCIDENT-RUNBOOK.md`.
  26/11: agent đã dừng tiến trình; 23:05 task `\infatica` đã Disabled (còn tồn tại); tệp mã độc còn; DLL PowerShell GAC hỏng. Bằng chứng:
  `~/.local/share/tsuguard-forensics/20261126/`.
