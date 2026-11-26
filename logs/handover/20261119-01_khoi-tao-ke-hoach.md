# PHIẾU BÀN GIAO - Khởi tạo kế hoạch Tsu Guard

- **Mã phiếu**: 20261119-01
- **Từ**: phiên Claude rà soát và dọn ổ đĩa (19/11/2026) - **Đến**: phiên sau khởi tạo Tsu Guard
- **Thời điểm**: 23:59 19/11/2026
- **Trạng thái**: ĐÓNG (26/11/2026)
- **Nhánh git**: chưa có repo (chưa `git init`, chưa tạo `tsudev-org/tsuguard`)

## 1. Việc đã làm xong

- Rà soát máy, dọn 83 GB thư mục build + cache, phát hiện mã độc trên Windows (chi tiết trong `docs/INCIDENT-RUNBOOK.md`).
- Kế hoạch sản phẩm: `docs/PLAN.md`. Quy trình sự cố đã đính chính: `docs/INCIDENT-RUNBOOK.md`.
- Đã kiểm 19/11: các tên repo `tsuguard`, `tsushield`, `tsusentry`, `tsusecret` trong `tsudev-org` đều còn trống.

## 2. Việc dang dở + bước tiếp theo CỤ THỂ

- [ ] **Chặn đầu:** hỏi chủ dự án các giai đoạn A-C của `docs/INCIDENT-RUNBOOK.md` đã xong chưa. Chưa xong thì không
      tạo repo, không sinh khóa ký, chỉ được viết tài liệu.
- [ ] Đọc `~/projects/tsudev-standards/tsudev-standards/AGENTS.md`, `docs/ONBOARDING.md`, rồi khởi tạo repo theo
      `docs/PROJECT_STRUCTURE.md` (hình trạng B, Cargo workspace giống `~/projects/tsucwico/Cargo.toml`).
- [ ] Viết ADR-0001 (tên Tsu Guard / `tsuguard`) và `docs/ARCHITECTURE.md` (Tech Stack theo `PLAN.md` mục 4).
- [ ] Chạy 3 spike P0-1, P0-2, P0-3 trong `PLAN.md` mục 6, ghi kết luận thành ADR.
- [ ] Hỏi chủ dự án 3 câu ở `PLAN.md` mục 8.

## 3. File liên quan / đang khóa

| Đường dẫn | Lý do | Còn khóa? |
| --- | --- | --- |
| `docs/PLAN.md` | Kế hoạch gốc | Không |
| `docs/INCIDENT-RUNBOOK.md` | Điều kiện tiên quyết | Không |

## 4. Yêu cầu gửi agent đang giữ khóa (nếu có)

- Không có.

## 5. Cảnh báo và quyết định quan trọng

- Máy Windows (và do đó cả WSL) bị coi là đã bị chiếm quyền từ 25/06/2026. Không lưu khóa ký của Tsu Guard trên máy này.
- Git trong WSL là 2.53, chưa có hook khai báo qua config (cần ≥ 2.54); Git trên Windows là 2.55.
- Không ghi đè `core.hooksPath` toàn cục, vì sẽ làm tắt husky/lefthook của các repo.
- Không nhúng TruffleHog (AGPL).
- Quy ước tên thực tế: hiển thị "Tsu X", định danh máy `tsux`. `ECOSYSTEM_IDENTITY.md` mục 3 vẫn ghi `tsudev-<san-pham>`,
  tức là bộ quy ước chưa cập nhật theo các ADR đổi tên 13-16/11. Nên đề xuất PR sửa `tsudev-standards`.

## 6. Trạng thái cổng kiểm

- [ ] `./scripts/check-standards.sh` đạt (chưa có repo)
- [ ] Lint và test đạt (chưa có mã)
- [x] Không có thay đổi ngoài thư mục `~/projects/tsuguard`

## 7. Kết quả xử lý (agent nhận điền sau khi thực hiện)

- 26/11/2026 - tsuguard-a6: chặn đầu đã kiểm, **P-1 CHƯA xong**: mã độc vẫn chạy (runbook mục 0). Agent thu bằng
  chứng + dừng tiến trình; task cần admin để tắt (việc 👤). Chủ dự án uỷ quyền tự chọn phương án ⇒ ADR-0002: phát
  triển cục bộ, không remote/token/khoá ký. Đã làm: git cục bộ + `.standards` v8.3.0, `AGENTS.md`, ADR-0001 (tên),
  ADR-0002, `ARCHITECTURE.md`, `THREAT_MODEL.md` (STRIDE), checklist Phase trong PLAN. Còn: spike P0-1..3 (Phase
  P0b), 3 câu hỏi PLAN mục 8 (chờ chủ dự án), tạo repo sau P-1. Phiếu ĐÓNG; tiến độ chuyển sang `logs/STATE.md`.
