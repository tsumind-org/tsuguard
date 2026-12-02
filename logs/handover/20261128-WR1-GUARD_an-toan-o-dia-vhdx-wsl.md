# PHIẾU CON WR1-GUARD - An toàn ổ đĩa/VHDX/WSL (bài học sự cố 27-28/11/2026)

- **Mã phiếu**: 20261128-WR1-GUARD - **Phiếu gốc**: tsumind-standards `logs/handover/20261128-WR1_khac-phuc-hong-vhdx-wsl-va-bai-hoc-cho-san-pham.md`
- **Từ**: phiên điều phối `tsumind-standards` (tsudev-standards-26), 02/12/2026 - **Đến**: phiên repo `tsuguard` - **Trạng thái**: ĐÃ XỬ LÝ (chờ merge PR Phase PD)
- **Chuẩn**: `.standards/docs/DISK_AND_WSL_SAFETY.md` v1.0.0 (bộ quy ước `v11.5.0` - sync trước khi làm)
- **Mức**: trung bình - áp cho bản phát hành kế tiếp; xếp Phase theo PLAN của repo, không chen ngang Phase đang chạy.

## 1. Bối cảnh

`ext4.vhdx` của WSL hỏng sau một script thu nhỏ VHDX chạy dở (`fstrim → wsl --shutdown → sleep 8 → diskpart compact`) trên ổ `C:` còn 7%
trống; 346 tệp toàn byte 0. Chi tiết + danh mục kỹ thuật: phiếu gốc mục 1 và chuẩn mục 3.

## 2. Việc của repo này

(a) Cảnh báo khi bí mật (`.env*`, `*.jks`, `*.keystore`, khoá SSH/GPG, `updater.key`) bị chép KHÔNG mã hoá ra ổ rời
   (exFAT/FAT32/USB) hoặc vào bản nén (`SECURITY_BASELINE.md` 12.2).
(b) Quét worktree tìm token lộ trong tài liệu và test (sự cố đã gặp ở `ubnd-wt-*`).
(c) Phát hiện tệp toàn byte 0 trong repo trước commit/sao lưu (D5 - dấu hiệu hỏng hệ tệp), loại trừ corpus fuzz đặt tên theo SHA-1.

## 3. Tiêu chí hoàn thành

Ca test: chép `.env` ra USB thì có cảnh báo; commit có tệp toàn 0 thì bị chặn kèm giải thích.

## 4. Lưu ý

- Nguyên nhân sự cố là suy luận chưa tái hiện: viết test tái hiện trong VM trước khi kết luận cứng (chuẩn D6).
- Agent KHÔNG chạy `wsl --shutdown`/`--terminate` distro của chính mình khi thử (chuẩn mục 2.1) - thử trong Sandbox/VM.
- Mã mới đọc dữ liệu không tin cậy: ngôn ngữ an toàn bộ nhớ (`LANGUAGE_SELECTION.md` 5.2).

## 5. Kết quả (phiên repo điền)

- 02/12/2026 - phiên điều phối: đặt phiếu (chưa commit ở repo này - phiên repo tự commit cùng Phase xử lý).
- 02/12/2026 - phiên repo (agent-tsuguard): nhận phiếu, xếp thành **Phase PD** trong `docs/PLAN.md` (sau Phase PN, trước chặng 2); làm ở ngữ cảnh riêng.
- 02/12/2026 - phiên repo (tsuguard-a6): làm xong Phase PD trên nhánh `feat/pd-an-toan-o-dia` - (a) cảnh báo bí mật không mã hoá
  trên ổ ngoài/trong tệp nén (S4 + S7), (b) S7 quét worktree phụ, (c) cổng Git chặn tệp toàn byte 0 kèm giải thích. Tiêu chí mục 3
  có test: `regression_pd::pd_env_copied_to_removable_drive_is_reported`, `gate::pd_commit_with_zero_filled_file_is_blocked_with_explanation`.
  Chuẩn D1-D4/D6 (tiền kiểm thao tác phân vùng/VHDX) không thuộc Tsu Guard (Tsu Guard không ghi ổ đĩa). Không tái hiện sự cố
  VHDX (cần VM - ngoài phạm vi).
