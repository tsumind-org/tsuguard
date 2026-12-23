# AGENTS.md - tsuguard (Tsu Guard)

> **ĐỌC FILE NÀY ĐẦU TIÊN trong mọi phiên làm việc mới.**

## Phần A - Quy ước chung của hệ sinh thái (KHÔNG SỬA Ở ĐÂY)

Toàn bộ quy ước chung nằm trong bản sao chỉ-đọc tại [`.standards/AGENTS.md`](.standards/AGENTS.md). `MUST` đọc file đó
trước. Bản quy ước đang dùng: [`.standards-version`](.standards-version) (v13.128.0).

| Cần gì | Đọc file nào |
| --- | --- |
| Quy trình phiên, khoá file, bàn giao | `.standards/docs/AGENT_PROTOCOL.md` |
| Bảo mật bắt buộc | `.standards/docs/SECURITY_BASELINE.md` |
| `.gitignore` | `.standards/docs/GITIGNORE_POLICY.md` |
| Nhánh, commit, PR, phát hành | `.standards/docs/GIT_WORKFLOW.md` |
| Tự PR/duyệt/gộp việc của tài khoản trên máy | `.standards/docs/AGENT_PROTOCOL.md` mục 6.3.1 |
| Cấu trúc thư mục | `.standards/docs/PROJECT_STRUCTURE.md` |
| Chọn ngôn ngữ | `.standards/docs/LANGUAGE_SELECTION.md` |
| Kiểm thử, chất lượng | `.standards/docs/TESTING_QUALITY.md` |
| Đóng gói, phát hành | `.standards/docs/PACKAGING.md`, `.standards/docs/DISTRIBUTION_TRUST.md` |

`MUST NOT` sửa tệp trong `.standards/`.

## Phần B - Riêng của repo này

### B.0. ⛔ Chặn đầu (ADR-0002, gỡ một phần bởi ADR-0010), đọc trước mọi việc

Windows đã cài lại 29/11/2026 (posture 0 IOC) nhưng giai đoạn B (xoay bí mật từ thiết bị sạch) CHƯA xong (phiếu XK3 của
tsumind-standards). ADR-0010 (02/12/2026):

- Được: repo **Public** `tsumind-org/tsuguard` (từ 14/12/2026, chủ dự án quyết - ADR-0016), push qua PR, CI trên GitHub Actions.
  Ruleset `main-protection` (id 29462651): không bypass, PR 1 duyệt (qua `duyet-pr.py`), 7 check CI bắt buộc, chặn xoá/force-push.
- `MUST NOT` (tới khi XK3 đóng): sinh/đặt khoá ký; build bản phát hành trên máy; gắn token nền tảng
  khác GitHub cho repo này.
- Đầu phiên kiểm: `/mnt/c/Windows/System32/tasklist.exe | grep -i infatica`,
  `/mnt/c/Windows/System32/schtasks.exe /query /tn '\infatica'` và `cargo run -q -p tsuguard -- posture` (mốc 0). Có IOC ⇒
  dừng, báo chủ dự án, làm theo ADR-0010 mục 5.

### B.1. Repo này là gì

- **Loại**: phần mềm desktop chạy ngầm + CLI (Windows, kể cả WSL của máy Windows)
- **Stack**: Rust workspace, Tauri 2 + React/TS cho ứng dụng khay; chi tiết `docs/ARCHITECTURE.md`
- **Nền tảng** (ADR-0009 bộ quy ước v12.1.0, WSL theo mục 2.4.1 + ADR-0011): Website → Windows (`.exe` + winget/Scoop; kèm phần chạy trong WSL); Linux, macOS
  **tạm dừng - chờ chủ dự án ấn định ngày**, KHÔNG job `macos-*`/đóng gói Linux. Chưa phát hành (`docs/ARCHITECTURE.md` mục 6)
- **Mạng** (ADR-0008 bộ quy ước): client mạng DUY NHẤT là `tsuguard update` (ADR-0013, chỉ E1/E2, `crates/tsuguard-cli/src/update_cmd.rs`);
  mọi đường mạng mới ⇒ ADR + khai `network-egress.json`
- **Website sản phẩm** (`PRODUCT_POLICY.md` 5.1): `guard.tsumind.com`; bố cục khai ở `docs/ARCHITECTURE.md` mục 7
- **Mức phân loại dữ liệu cao nhất**: D3 (nhìn thấy secret người dùng lúc quét; không bao giờ lưu bản gốc)
- **Người liên hệ khi có sự cố**: chủ dự án (TsuDEV)

### B.2. Chạy trong 5 phút

```bash
cargo test --workspace
cargo clippy --all-targets -- -D warnings
cargo machete && cargo audit
cargo run -q -p tsuguard -- posture     # quét thật (chỉ đọc) + ghi lịch sử
```

### B.3. Ranh giới sở hữu file

| Vùng | Chủ sở hữu |
| --- | --- |
| Toàn repo | phiên agent `tsuguard-*` (một phiên một lúc; phiên song song ⇒ khai `logs/LOCKS.md`) |
| `docs/INCIDENT-RUNBOOK.md` | chủ dự án quyết định; agent chỉ cập nhật trạng thái đã kiểm chứng |

### B.4. Điểm lệch chuẩn đã biết

| Lệch ở đâu | Vì sao | Kế hoạch |
| --- | --- | --- |
| Chưa có `CHANGELOG.md`, `SECURITY.md` liên hệ thật | Chưa phát hành | Thêm ở P0b, trước bản đầu tiên |

### B.5. Việc riêng của repo cần biết trước khi sửa

- Gộp PR: CHỈ qua `python3 ~/.claude/hooks/duyet-pr.py --repo tsumind-org/tsuguard --pr <n> [--da-ra "..."] [--ra-doc-lap "..."] --gop`
  chạy ĐỨNG RIÊNG (KN-0028). Tệp nhạy cảm và Dependabot không còn chờ chủ dự án (ADR-0024 bộ quy ước): làn C = `--da-ra` + `--ra-doc-lap`
  của subagent opus rà độc lập. Giữ 4 rào chắn (bí mật, khoá ký/updater, không `--admin`/đẩy ép `main`, CI xanh). Chuỗi PR xếp chồng gộp kiểu squash ⇒ nhánh
  trên phải `git merge` nhánh gốc (cây trùng) trước khi mở PR tiếp, không đẩy ép.

- Không ghi đè `core.hooksPath` toàn cục (làm tắt husky/lefthook). Dùng hook khai báo qua config của Git ≥ 2.54.
- Không nhúng TruffleHog (AGPL). Không làm antivirus/EDR (PLAN mục 7).
- Test chỉ dùng secret **giả** có hình dạng thật, đánh dấu rõ (`...-NOT-REAL`, `EXAMPLE`); hook noleak sẽ chặn chuỗi giống thật.
- Bằng chứng pháp y sự cố: `~/.local/share/tsuguard-forensics/` (700, ngoài repo). Không commit, không gửi đi đâu.
