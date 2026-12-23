# PHIẾU BÀN GIAO 20261201-TMD1 - Gắn tên miền `*.tsumind.com` cho repo `tsuguard`

- **Từ:** phiên `tsuswico` (01/12/2026, theo yêu cầu trực tiếp của chủ dự án)
- **Tới:** phiên agent của repo `tsuguard`
- **Trạng thái:** HOÀN THÀNH (24/12/2026)
- **Phiếu chủ (điều phối):** `~/projects/tsudev-standards/tsudev-standards/logs/handover/20261201-TMD1_hoan-thien-ten-mien-tsumind-com-va-subdomain-toan-he.md` - phiên `tsudev-standards` theo dõi, gắn chuyển hướng 301 và Access.
- **Liên quan:** phiếu `20261130-TM7_doi-ten-tsudev-tsumind.md` của repo này (mục B9), `.standards/docs/TSUMIND_MIGRATION.md`
  mục 3.1 + 4 (Giai đoạn A8: P1-T39, P1-T40) + 5 (Phase 5, 9).

## 0. Vì sao

Chủ dự án yêu cầu (01/12/2026) mỗi dự án **hoàn thiện tên miền `<nhãn>.tsumind.com`** của mình (D-15: cùng nhãn subdomain,
`*.tsudev.com` chỉ còn 301). Zone `tsumind.com` đã active (NS Cloudflare, Email Routing, TLS Full strict, WAF) nhưng **chưa có bản
ghi web nào** - không ai gắn thì mục B9 của phiếu TM7 kẹt mãi ở điều kiện "host mới trả 200".

## 1. Repo này không có subdomain riêng

Sản phẩm không có website riêng trên `tsudev.com` (đo 01/12/2026). Cần trang sản phẩm thì đề xuất nhãn cho phiên điều phối - KHÔNG tự tạo bản ghi DNS.

Host đích bật dần theo phiếu chủ (mục 3). Biết host nào đã bật: bảng theo dõi ở `tsudev-standards/logs/TM7_TRACKER.md`
hoặc tự đo `curl -sI https://<host>.tsumind.com`.

## 2. Việc cần làm

- [x] Gom các URL `*.tsudev.com` của repo về MỘT chỗ cấu hình (nếu chưa làm ở B9 phiếu TM7).
- [x] Mỗi host đích báo `200`: đổi liên kết sang `*.tsumind.com`; host chưa bật thì giữ tên cũ.
- [x] Điền mục 5, nhắn phiên `tsudev-standards` khi xong hoặc khi cần nhãn subdomain mới.

## 3. KHÔNG được làm

- Không tạo bản ghi DNS, không gắn tên miền, không đổi URL tải/updater/kho gói trong phiếu này.
- Không đổi tên repo/org; tên `tsudev*` cũ vẫn bất khả xâm phạm. Không in/ghi giá trị token.

## 4. Tiêu chí nghiệm thu

- [x] Không còn link trỏ host `*.tsudev.com` mà host `*.tsumind.com` tương ứng đã trả 200 (ngoại lệ có `TMNC-EXCEPTION`).
- [x] Cổng kiểm của repo xanh.

## 5. Kết quả xử lý (agent repo `tsuguard` điền)

- 24/12/2026: `git grep` chỉ còn `tsudev.com` ở tài liệu lịch sử (runbook sự cố, ADR-0001, một dòng PLAN) và phiếu cũ trong `logs/handover/`; mã,
  website và app không còn host cũ (gỡ ở PR #86). Website dùng nhãn `guard.tsumind.com`, chưa deploy (phiếu XD-0091).
