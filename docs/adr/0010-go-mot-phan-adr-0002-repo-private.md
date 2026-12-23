# ADR-0010: Gỡ MỘT PHẦN ADR-0002 - repo Private + push + CI được phép; khoá ký, build phát hành, Public vẫn cấm

- **Trạng thái**: ĐÃ CHẤP NHẬN (thay một phần ADR-0002); điều kiện chặn hết từ 17/12/2026, xem ADR-0017
- **Ngày**: 02/12/2026
- **Người quyết định**: phiên điều phối `tsumind-standards` theo ủy quyền của chủ dự án (phiếu
  `logs/handover/20261202-TG1_rekey-dpapi-va-go-mot-phan-adr-0002.md`)
- **Liên quan**: ADR-0002, ADR-0008 mục 6.1, `docs/INCIDENT-RUNBOOK.md`, phiếu tsumind-standards `20261202-XK3`

## 1. Bối cảnh

ADR-0002 hết hiệu lực khi đạt cả ba: (a) cài lại Windows sạch, (b) xoay bí mật giai đoạn B từ thiết bị sạch, (c) P-1 tick
hết. Ngày 02/12/2026: (a) **ĐẠT** - Windows cài lại 29/11, `tsuguard posture` 0 IOC, task `\infatica` không còn; (b) **CHƯA** -
ổ WSL không bị xoá khi cài lại nên khoá/token tạo trước 29/11 còn nguyên (phiếu XK3); (c) **CHƯA**.

Rủi ro của việc giữ nguyên ADR-0002: mã chỉ có một bản trên một VHDX (đã từng gặp hỏng VHDX - phiếu WR1), không có CI,
không có secret scanning. Máy đã dùng token cho mọi repo khác sau cài lại, nên riêng tsuguard không-remote không giảm thêm
rủi ro đáng kể. Ngược lại, khoá ký + bản phát hành của một **phần mềm bảo mật** là rủi ro chuỗi cung ứng lớn nhất.

## 2. Quyết định

**Được làm từ nay:**

1. Trước lần push đầu: đối chiếu bảng "Mã băm commit cuối mỗi Phase" trong `logs/STATE.md` với `git log` (lệch ⇒ DỪNG theo
   ADR-0002 mục 5); rà tay thay đổi nhạy cảm (hook, `build.rs`, script cài, workflow); quét bí mật toàn lịch sử.
2. Repo **Private** `tsumind-org/tsuguard`, push qua tài khoản `agent` của máy sau khi `kiem-tai-khoan-may.sh` đạt.
3. Bật ngay: secret scanning + push protection, ruleset `main` (PR bắt buộc, check bắt buộc, cấm force-push/xoá), CI Linux
   (clippy `-D warnings`, test, `cargo audit`/`deny`, gitleaks ghim sha256, typecheck + test khay); không job macOS (GĐ3).

**Vẫn cấm (tới khi phiếu XK3 đóng = giai đoạn B xác nhận xong):**

- Sinh/đặt khoá ký (minisign/updater, GPG, Authenticode) trên máy; build bản phát hành trên máy (phát hành sau này CHỈ qua
  CI tầng 0, ADR-0003 bộ quy ước).
- Chuyển repo sang Public.
- Gắn token nền tảng (Cloudflare...) cho repo này ngoài GitHub.

## 3. Kết quả rà lịch sử 02/12/2026 (điểm 1)

- 9/9 mã băm cuối Phase (P0a…P6) là tổ tiên của `HEAD`; lịch sử thẳng 38 commit, một nhánh, một tác giả, không remote.
- `gitleaks git --log-opts=--all`: không phát hiện. Không có `.git/hooks` hoạt động, không `insteadOf`/credential cục bộ.
- Rà tay: `apps/tray/src-tauri/build.rs` (chỉ khai báo lệnh ACL), `scripts/*.sh` (chỉ tải mã nguồn Git từ kernel.org có kiểm
  chữ ký, tải bộ quy ước từ codeload GitHub), `package.json` không có `preinstall`/`postinstall`/`prepare`.

## 3.1. Thực hiện 02/12/2026 - giới hạn gói Free của `tsumind-org`

Repo `tsumind-org/tsuguard` (Private) tạo và push 02/12/2026. Org đang gói **Free** ⇒ với repo Private GitHub từ chối:
secret scanning + push protection (HTTP 422 "not available"), ruleset/bảo vệ nhánh (HTTP 403 "Upgrade to GitHub Pro"),
CodeQL code scanning (cần GitHub Code Security). Không chuyển Public để có các tính năng này (mục 2 cấm).

Lớp bù (không hạ bảo mật so với trước ADR-0010, khi repo chưa có remote nào):
- Job CI `gitleaks` quét toàn lịch sử mỗi PR/push (binary ghim sha256) thay secret scanning.
- Quy trình agent: chỉ đổi `main` qua PR, gộp khi mọi check xanh (giống ruleset nhưng do kỷ luật, chưa do máy ép).
- Dependabot alerts + `dependabot.yml` thay một phần chuỗi cung ứng; `cargo audit`/`deny` trong CI.
- Gỡ: khi có gói Team (hoặc Public sau XK3 + P-1b) ⇒ bật ruleset `main` (PR + 4 check bắt buộc, cấm force-push/xoá), secret
  scanning + push protection, CodeQL; việc 👤 ghi STATE.

### 3.2. Quyết định gói GitHub (02/12/2026, agent theo ủy quyền chủ dự án chọn phương án)

**Giữ gói Free + lớp bù mục 3.1**, không mua Team. Lý do: ràng buộc 0 đồng (ADR-0002 mục 1); lớp bù đã chặn được loại lỗi
thực tế gặp (gitleaks, CI build bản clone sạch); thứ Team thêm (ép PR/check) chỉ chống kẻ đã có token ghi của máy - rủi ro
này giảm bằng việc xoay token giai đoạn B (XK3), không bằng gói trả phí. Đích: sau XK3 + P-1b chuyển **Public** (ADR riêng) ⇒
ruleset, secret scanning + push protection, CodeQL miễn phí; bật ngay lúc chuyển, đối chiếu ảnh chụp trước/sau.

## 4. Hệ quả

**Tích cực:** có bản sao ngoài máy, CI + secret scanning chạy cho mọi PR.

**Tiêu cực:** mã viết trên máy từng nhiễm nay nằm trên GitHub (Private) - giảm nhẹ bằng rà điểm 1 và P-1b vẫn giữ việc đối
chiếu lại trên máy sạch trước khi Public. Token GitHub của máy có thể ghi repo - giảm nhẹ bằng ruleset (PR + check bắt buộc).

## 5. Đường lùi

Phát hiện IOC mới (`posture` > 0) hoặc commit lạ ⇒ chuyển repo về chỉ-đọc (archive), thu hồi token máy, quay lại ADR-0002.
