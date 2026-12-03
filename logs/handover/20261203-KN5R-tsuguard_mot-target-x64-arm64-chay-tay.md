# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - KN5R: một target Windows x64, ARM64 chỉ chạy tay, vòng Debug x64 (repo `tsuguard`)

- **Mã phiếu**: 20261203-KN5R-tsuguard (`HD` - quy tắc dùng chung mọi repo có bản Windows)
- **Từ**: `tsumind-org/tsumind-standards` (phiên điều phối, Phase KN5) - **Đến**: repo `tsuguard`
- **Thời điểm**: 03/12/2026
- **Trạng thái**: HOÀN THÀNH (03/12/2026; sync `v13.10.1` sửa LO5 ⇒ cổng 5j chạy thật trong repo, ĐẠT)
- **Ưu tiên / hạn**: cao - chủ dự án yêu cầu MUST; sync bộ quy ước `13.10.0` và xử lý trong 7 ngày (10/12/2026)
- **Chuẩn**: bộ quy ước `v13.10.0` - ADR-0009 mục 2.2.1, `TESTING_QUALITY.md` v2.1.0 mục 9-11, `PRODUCT_POLICY.md` v5.4.0 mục 2.2,
  cổng `check-standards.sh` 5j (`scripts/check-kien-truc-phu.py`); nguồn: phiếu `20261203-KN5` (tsufiles)

## 1. Bối cảnh

Chủ dự án chốt 03/12/2026: ưu tiên thời gian xây dựng, không hạ độ chính xác. Job ARM64 chạy mỗi lần gộp mà không ra gói là thuần chi phí
(tsufiles đo 33,9 phút/lần); Windows 11 ARM chạy bản x64 qua Prism.

## 2. Việc cần làm (chỉ repo này)

- [x] 1. Target phát hành Windows: chỉ `x64`. Cần ARM64 ⇒ chỉ khi ngoại lệ (a) driver, (b) thành phần nạp vào tiến trình ARM64 gốc,
      (c) tải nặng có số đo - lập ADR repo + chủ dự án duyệt + dòng `Ngoại lệ ARM64: (a|b|c) ... docs/adr/NNNN-....md` trong
      `docs/ARCHITECTURE.md`. Bỏ ARM64 đã phát hành ⇒ bản kê trỏ bản cài ARM64 sang gói x64.
- [x] 2. Job ARM64 trong CI chỉ chạy tay: `workflow_dispatch` + `inputs.arm64` (mặc định `false`) + `if: ${{ inputs.arm64 }}`.
- [x] 3. Workflow của nền tảng đã dừng (macOS/iOS/Linux trừ Lotus Share): xoá tệp, ghi lệnh `git show <commit>:<đường dẫn>` vào ADR repo.
- [x] 4. Thêm `docs/vi/PHAT-TRIEN.md` theo mẫu `.standards/docs/templates/PHAT-TRIEN.md` (vòng Debug x64 theo stack).
- [x] 5. Sản phẩm có chuyển đổi/xuất định dạng: bộ so sánh trước/sau trên tệp mẫu thật (`TESTING_QUALITY.md` mục 10); không có ⇒ ghi "không áp dụng".
- [x] 6. Sync bộ quy ước `13.10.0`, `check-standards.sh` mục 5j đạt.

## 3. Kết quả chạy thử cổng 5j trên bản sao máy (03/12/2026, chỉ đọc)

  - Đạt (không job Windows ARM64 tự chạy).

## 4. Bài học rút ra

- Đo trước khi giữ một target: job chạy mỗi lần gộp mà không ra gói là thuần chi phí.
- `if:` của job chạy tay phải SAI lúc push: `inputs.arch != 'x64'` đúng cả khi push (vì `inputs` rỗng) - dùng `inputs.arm64` dạng dương
  hoặc `github.event_name == 'workflow_dispatch' && ...`.

## 6. Tiêu chí xong

- Mục 2 xong (hoặc ghi lý do không áp dụng), cổng 5j đạt; ghi một dòng `logs/STATE.md`; điền mục 7.

## 7. Kết quả (phiên nhận điền)

- **Đã làm** (03/12/2026, kiểm chỉ đọc):
  1. Không có target ARM64: không job/cấu hình đóng gói `arm64`/`aarch64` (dòng duy nhất nhắc tới là câu hỏi spike cũ PLAN P0b mục
     Vectorscan). Chưa phát hành ⇒ không có bản cài ARM64 cần trỏ lại. Sẽ ghi "Target phát hành Windows: chỉ x64" vào
     `docs/ARCHITECTURE.md` mục 6 cùng lúc sync 13.10.0 (để trích đúng ADR-0009 2.2.1).
  2. Không có job ARM64. Job Windows (PR #23, 03/12) chạy `windows-2025` x64, chỉ khi PR chạm mã Rust/khay/CI, push `main`, chạy tay.
  3. Chỉ có `.github/workflows/ci.yml`; không workflow macOS/iOS/Linux (cổng 5g đạt) ⇒ không có gì để xoá.
  5. Không áp dụng: Tsu Guard chỉ quét/phát hiện, không chuyển đổi hay xuất định dạng tệp.
  4. `docs/vi/PHAT-TRIEN.md` theo mẫu: target `x64`, ngoại lệ ARM64 không có (đối chiếu a/b/c), vòng Debug x64 (dựng chéo `cargo-xwin`
     từ WSL: `scripts/test-windows.sh`, `scripts/tray-windows-dev.sh`), mục 3-4 không áp dụng. Đánh đổi phát hiện được: bản WSL là ELF
     `x86_64-musl` (ADR-0011) ⇒ không chạy trong distro `aarch64` của máy Windows 11 ARM; thêm việc P7 `wsl install` kiểm `uname -m`
     + báo rõ. `docs/ARCHITECTURE.md` mục 6 thêm dòng "Target phát hành Windows: chỉ x64".
  6. Sync `v13.10.0` (nhánh `chore/kn5r-standards-13.10.0`); `check-standards.sh` đạt. 5j: sync bỏ sót `check-kien-truc-phu.py`
     (lọc `\.sh$`) ⇒ cổng trong repo chỉ LƯU Ý; chạy bản trung tâm `--root .` ⇒ rc 0 (đạt). Phiếu `20261203-LO5` ở bộ quy ước;
     sync lại khi có bản sửa để 5j chạy thật.
  7. Sync `v13.10.1` (nhánh `chore/kn5r-sync-13.10.1`): có `.standards/scripts/check-kien-truc-phu.sh`, `--check` khớp, cổng 5j trong repo
     ĐẠT thật (không còn LƯU Ý thiếu tệp); `scripts/sync-standards.sh` cập nhật theo bản trung tâm.
- **Ngày**: 03/12/2026
- **Ghi chú cho phiên gửi**: lỗi sync `.py` (LO5) làm cổng 5j không chạy ở MỌI repo con đã sync 13.10.0 - kết quả "đạt" của các repo khác cần xem lại.
