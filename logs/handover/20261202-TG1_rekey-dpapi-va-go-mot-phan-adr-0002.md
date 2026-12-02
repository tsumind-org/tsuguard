# PHIẾU - TG1: rekey lịch sử DPAPI + gỡ MỘT PHẦN ADR-0002 (repo Private, push được; khoá ký/phát hành vẫn cấm)

- **Mã phiếu**: 20261202-TG1 - **Từ**: phiên điều phối `tsumind-standards` - **Đến**: phiên `tsuguard`
- **Trạng thái**: MỞ - **Mức**: cao
- **Căn cứ**: chủ dự án 02/12/2026 ủy quyền phiên điều phối "chọn phương án/giải pháp tối ưu nhất cho tsuguard về việc quyết có
  rekey lịch sử DPAPI không và gỡ ADR-0002 của repo đó". Mục "Chờ chủ dự án" trong `logs/STATE.md` (Windows cài lại 29/11).

## 1. Quyết định (thay câu trả lời 👤 (1) và (2) trong STATE)

### 1.1. Rekey lịch sử DPAPI: CÓ, làm ngay

- Windows cài lại 29/11 ⇒ khoá DPAPI cũ **mất vĩnh viễn**, lịch sử HMAC cũ không xác minh lại được dù có chờ. Không rekey ⇒
  posture tiếp tục KHÔNG ghi lịch sử = công cụ bảo mật mất một lớp bảo vệ, không đổi lại được gì.
- Chạy `tsuguard history rekey --confirm-lost-key`. Trước đó **giữ lại** tệp lịch sử cũ dưới dạng lưu trữ chỉ-đọc, ghi nhãn
  "không xác minh được - khoá DPAPI mất do cài lại Windows 29/11/2026" (không xoá: là bằng chứng sự cố). Nếu lệnh tự làm việc
  này thì ghi rõ trong STATE; nếu không, thêm vào mã (có test) rồi mới chạy.
- Mốc posture mới = 0 (như STATE đã ghi). Ghi ADR-0008 mục cập nhật: ngày rekey, lý do, nơi lưu lịch sử cũ.

### 1.2. ADR-0002: gỡ MỘT PHẦN bằng ADR mới (đề xuất số `0010`), không gỡ toàn bộ

Ba điều kiện hết hiệu lực của ADR-0002: (a) cài lại Windows sạch - **ĐẠT** 29/11 (posture 0 IOC, task `\infatica` hết);
(b) xoay bí mật giai đoạn B từ thiết bị sạch - **CHƯA xác nhận**; (c) P-1 tick hết - **CHƯA**. Vì vậy:

**Được làm từ nay (sau khi ADR-0010 commit):**
1. Rà toàn bộ lịch sử trước khi push: đối chiếu bảng "Mã băm commit cuối mỗi Phase" trong STATE với `git log` (lệch ⇒ DỪNG,
   ADR-0002 mục 5); `git log -p` rà bằng mắt các thay đổi ngoài phạm vi Phase (hook, `build.rs`, script cài, workflow).
2. Tạo repo **Private** `tsumind-org/tsuguard` (tên không thuộc danh sách tên cũ bất khả xâm phạm), push bằng tài khoản `agent`
   của máy (`kiem-tai-khoan-may.sh` phải OK - bộ quy ước v11.2.0). Thiếu quyền tạo repo ⇒ phiếu + tin nhắn cho phiên điều phối.
3. Bật ngay: secret scanning + push protection, ruleset `main` (PR bắt buộc, check bắt buộc), CI theo P-1b (clippy `-D warnings`,
   `cargo audit/deny`, test, gitleaks ghim sha256), CodeQL. Đối chiếu ảnh chụp cấu hình bảo mật trước/sau (CLAUDE.md "bẫy khi vào org").
   Không thêm job CI macOS (GĐ3).

**Vẫn cấm cho tới khi chủ dự án xác nhận giai đoạn B (xoay bí mật từ thiết bị sạch):**
- Sinh/đặt khoá ký (minisign/updater, GPG, Authenticode) trên máy; build bản phát hành trên máy (phát hành sau này CHỈ qua CI tầng 0).
- Chuyển repo sang Public.

Lý do chọn: mã hiện chỉ có một bản trên một máy (mất VHDX = mất dự án; phiếu WR1 từng gặp hỏng VHDX); máy đã dùng token cho mọi
repo khác sau cài lại nên giữ riêng tsuguard không-remote không giảm thêm rủi ro đáng kể; còn khoá ký + bản phát hành của **phần
mềm bảo mật** là rủi ro chuỗi cung ứng lớn nhất nên vẫn khoá tới khi giai đoạn B được xác nhận.

## 2. Việc của phiên tsuguard

- [ ] Rekey (1.1) + cập nhật ADR-0008, STATE
- [ ] ADR-0010 (thay một phần ADR-0002), sửa "⛔ Chặn đầu" trong STATE và AGENTS.md cho khớp
- [ ] Rà lịch sử (1.2 điểm 1) → tạo repo Private → push → bật bảo mật repo → CI
- [ ] 👤 còn lại ghi STATE: xác nhận giai đoạn B (để gỡ phần cấm còn lại); Git test ≥ 2.54; `zsh`
- [ ] Điền mục 3, nhắn phiên điều phối

## 3. Kết quả (phiên tsuguard điền)

-

## 4. Bổ sung 02/12/2026 12:40 (phiên điều phối)

Đo được: ổ WSL không bị xoá khi cài lại Windows ⇒ khoá ký/token tạo trước 29/11 vẫn còn nguyên, giai đoạn B **CHƯA** làm
(phiếu `tsumind-standards/logs/handover/20261202-XK3_*`). Phần cấm còn lại ở mục 1.2 GIỮ cho tới khi XK3 đóng - không cần chờ chủ
dự án trả lời câu (2) cũ nữa. Phần được làm (rekey, repo Private, push sau rà lịch sử, CI) KHÔNG đổi.
