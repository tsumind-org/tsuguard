# Phiếu MH1 - Mã hoá dữ liệu bí mật lúc lưu trữ (tsuguard)

- **Từ**: phiên điều phối tsumind-standards, 01/12/2026 (chủ dự án ủy quyền phát phiếu)
- **Phiếu gốc**: `~/projects/tsudev-standards/tsudev-standards/logs/handover/20261201-MH1_ma-hoa-du-lieu-bi-mat-luc-luu-tru-toan-he.md` (nhóm A-D, quy trình 6 bước, điều cấm). Mẫu đã làm: tsufiles PR #165 / XK1.
- **Nhóm áp dụng**: D (kiểm)

## 1. Tài sản phát hiện (khảo sát CHỈ siêu dữ liệu 01/12/2026)

- `~/.config/tsuguard/history.anchor.json` - kiểm loại dữ liệu và quyền.

## 2. Việc cần làm

1. Kiểm kê lại bằng `python3 ~/.claude/hooks/noleak-inspect.py <tệp>` (bản đã sửa #135) - KHÔNG đọc nội dung tệp bí mật.
2. Khoá ký phát hành (nhóm A): mã hoá lại bằng `age` với CÙNG khoá - **KHÔNG BAO GIỜ xoay khoá ký/updater**. Ký thử một tệp mẫu
   và kiểm chữ ký bằng khoá công khai TRƯỚC khi `shred -u` bản rõ. Mật khẩu không nằm cùng thư mục với khoá.
3. Tệp `.env`/token (nhóm B): đúng `KEY=VALUE`, quyền 600, thư mục 700, chỉ trên ổ Linux.
4. Sao lưu (nhóm C): chỉ `.age`; bản rõ đã có `.age` tương ứng (kiểm giải mã được) thì `shred -u`.
5. Dữ liệu người dùng (nhóm D): quyền 600, không bản rõ ngoài máy.
6. Cần `age`/`minisign`: máy chưa cài - chủ dự án chạy `sudo apt install age minisign` (đã ghi STATE điều phối).

## 3. Tiêu chí xong

- Không còn khoá/bí mật bản rõ ngoài chuẩn 12.2; mọi tệp RAW_TOKEN đã KEY=VALUE; ký thử đạt; ghi kết quả + ngày giờ vào mục 4.
- Phát hiện nguy cơ lộ mới: phiếu XK theo `.standards/docs/templates/XOAY_KHOA.md`, báo chủ dự án.

## 4. Kết quả (agent repo điền)

- 02/12/2026 (phiên điều phối, chỉ siêu dữ liệu): `~/.config/tsuguard/history.anchor.json` (600, thư mục 700) chỉ có khoá `hash`, `mac`, `seq` -
  mốc toàn vẹn chuỗi lịch sử, KHÔNG phải bí mật. Thư mục dữ liệu `~/.local/share/tsuguard` 700, mọi tệp 600: khoá lịch sử đã bọc DPAPI
  (`history.key.dpapi`, không còn `history.key` bản rõ); `fingerprint.key` 32 byte 600 trên ổ Linux - đạt 12.2 (khoá cục bộ, không rời máy).
  Không có khoá ký phát hành, không sao lưu bản rõ trên `/mnt/e`.
- **Trạng thái: XONG** - không có việc mã hoá thêm.
