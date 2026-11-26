# STATE.md - Trạng thái project tsuguard (Tsu Guard)

> Agent đọc file này ở đầu mỗi phiên và cập nhật ở cuối mỗi phiên. Quy trình: `.standards/docs/AGENT_PROTOCOL.md`.
> Checklist chi tiết: `docs/PLAN.md` phần "Checklist theo Phase".

## ⛔ Chặn đầu

Máy dev **còn nhiễm mã độc** (`docs/INCIDENT-RUNBOOK.md` mục 0) ⇒ ADR-0002: chỉ phát triển cục bộ, không remote/push/
token/khoá ký. Đầu phiên chạy kiểm Infatica theo `AGENTS.md` B.0.

## Hàng đợi task (làm từ trên xuống)

- [ ] 👤 Chủ dự án: tắt task `\infatica` (PowerShell admin, lệnh ở runbook mục 0), rồi runbook A-C (Phase P-1)
- [ ] 👤 Chủ dự án: trả lời 3 câu PLAN mục 8 (macOS, chặn pre-push, phạm vi agent AI)
- [ ] **Phase P0b** - ba spike P0-1, P0-2, P0-3 ⇒ ADR-0003..0005 (bước tiếp theo của agent)
- [ ] Định kỳ (mỗi phiên): `cargo run -q -p tsuguard -- posture` để lịch sử ghi trạng thái mã độc
- [ ] Phase P1 - lõi phát hiện + `tsuguard scan`

## Đang thực hiện

| Task | Agent | Bắt đầu |
| --- | --- | --- |

## Đã hoàn thành (mới nhất trên cùng)

- 26/11/2026 - Phase P1a (tsuguard-a6): `tsuguard posture` + `tsuguard history` (S8 tối thiểu + lịch sử chuỗi băm).
  Quét thật: 10 dấu hiệu Infatica/KMSPico đang mở trong `~/.local/share/tsuguard/history.jsonl`.

- 26/11/2026 - Phase P0a (tsuguard-a6): git cục bộ, `.standards` v8.3.0, AGENTS.md, ADR-0001/0002, ARCHITECTURE,
  THREAT_MODEL (STRIDE), checklist Phase; đóng phiếu 01 + SEC1; ghi kết quả AV1/QR1/UI2 (giữ mở tới P4/P7).
- 26/11/2026 - P-1 một phần (tsuguard-a6): thu bằng chứng, dừng `infatica_agent.exe` (10 kết nối proxy cổng 8886).

## Quyết định quan trọng

- 26/11/2026 - Tên Tsu Guard / `tsuguard`: `docs/adr/0001-ten-tsu-guard.md`
- 26/11/2026 - Phát triển cục bộ khi máy bị nhiễm: `docs/adr/0002-phat-trien-cuc-bo-khi-may-bi-nhiem.md`

## Sự cố bảo mật

- 19/11/2026 - mã độc proxyware Infatica + loader KMSPico giả, nhiễm từ 25/06/2026: `docs/INCIDENT-RUNBOOK.md`.
  26/11: vẫn hoạt động, agent đã dừng tiến trình; task còn bật lại khi đăng nhập (cần admin). Bằng chứng:
  `~/.local/share/tsuguard-forensics/20261126/`.
