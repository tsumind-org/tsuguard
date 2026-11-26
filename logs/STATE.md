# STATE.md - Trạng thái project tsuguard (Tsu Guard)

> Agent đọc file này ở đầu mỗi phiên và cập nhật ở cuối mỗi phiên. Quy trình: `.standards/docs/AGENT_PROTOCOL.md`.
> Checklist chi tiết: `docs/PLAN.md` phần "Checklist theo Phase".

## ⛔ Chặn đầu

Máy dev **còn nhiễm mã độc** (`docs/INCIDENT-RUNBOOK.md` mục 0) ⇒ ADR-0002: chỉ phát triển cục bộ, không remote/push/
token/khoá ký. Đầu phiên chạy kiểm Infatica theo `AGENTS.md` B.0.

## Hàng đợi task (làm từ trên xuống)

- [ ] 👤 Chủ dự án: runbook A-C (Phase P-1): ngắt mạng, xoay bí mật từ thiết bị sạch, cài lại Windows. Task `\infatica` đã Disabled 26/11
- [ ] 👤 Chủ dự án: xác nhận bằng mắt toast spike P0-1 đã hiện (ADR-0003 mục 5)
- [ ] 👤 Chủ dự án: trả lời 3 câu PLAN mục 8 (macOS, chặn pre-push, phạm vi agent AI)
- [ ] Định kỳ (mỗi phiên): `cargo run -q -p tsuguard -- posture` để lịch sử ghi trạng thái mã độc
- [ ] **Phase P1** - lõi phát hiện + `tsuguard scan` theo ADR-0004 (engine B) và ngưỡng ADR-0004 mục 6 (bước tiếp theo của agent)
- [ ] Trước P2: nâng Git trong WSL lên ≥ 2.54 (đang 2.53, ADR-0005)

## Đang thực hiện

| Task | Agent | Bắt đầu |
| --- | --- | --- |

## Đã hoàn thành (mới nhất trên cùng)

- 26/11/2026 - Phase P0b (tsuguard-p0b): 3 spike trong `spikes/` + ADR-0003 (toast WSL qua powershell thường trực, stdin JSON), ADR-0004 (engine B, ngưỡng P1), ADR-0005 (`[hook]` Git ≥ 2.54, 9/9 với husky/lefthook). Tắt task `\infatica` (Disabled, qua UAC). Phát hiện DLL `Microsoft.PowerShell.Commands.Utility` trong GAC bị hỏng (runbook mục 0). Posture: vẫn 10 dấu hiệu mở.

- 26/11/2026 - Phase P1a (tsuguard-a6): `tsuguard posture` + `tsuguard history` (S8 tối thiểu + lịch sử chuỗi băm).
  Quét thật: 10 dấu hiệu Infatica/KMSPico đang mở trong `~/.local/share/tsuguard/history.jsonl`.

- 26/11/2026 - Phase P0a (tsuguard-a6): git cục bộ, `.standards` v8.3.0, AGENTS.md, ADR-0001/0002, ARCHITECTURE,
  THREAT_MODEL (STRIDE), checklist Phase; đóng phiếu 01 + SEC1; ghi kết quả AV1/QR1/UI2 (giữ mở tới P4/P7).
- 26/11/2026 - P-1 một phần (tsuguard-a6): thu bằng chứng, dừng `infatica_agent.exe` (10 kết nối proxy cổng 8886).

## Quyết định quan trọng

- 26/11/2026 - Tên Tsu Guard / `tsuguard`: `docs/adr/0001-ten-tsu-guard.md`
- 26/11/2026 - Phát triển cục bộ khi máy bị nhiễm: `docs/adr/0002-phat-trien-cuc-bo-khi-may-bi-nhiem.md`
- 26/11/2026 - Toast WSL → Windows: `docs/adr/0003-cau-noi-wsl-toast-windows.md`
- 26/11/2026 - Engine phát hiện B (không nhúng kingfisher): `docs/adr/0004-engine-phat-hien.md`
- 26/11/2026 - Cổng Git bằng `[hook "tsuguard"]`: `docs/adr/0005-hook-git-khai-bao-qua-config.md`

## Sự cố bảo mật

- 19/11/2026 - mã độc proxyware Infatica + loader KMSPico giả, nhiễm từ 25/06/2026: `docs/INCIDENT-RUNBOOK.md`.
  26/11: agent đã dừng tiến trình; 23:05 task `\infatica` đã Disabled (còn tồn tại); tệp mã độc còn; DLL PowerShell GAC hỏng. Bằng chứng:
  `~/.local/share/tsuguard-forensics/20261126/`.
