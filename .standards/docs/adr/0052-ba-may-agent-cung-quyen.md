# ADR-0052: Ba máy của chủ dự án có quyền như nhau cho agent

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án quyết định trực tiếp 24/12/2026
- **Bổ sung**: ADR-0007 (kho bí mật), ADR-0031 (token gốc). Mọi rào chắn ở ADR-0031 mục 2.3 giữ nguyên
- **Liên quan**: ADR-0040 (sao lưu sang laptop LM), ADR-0048 (nhiều máy)

## 1. Bối cảnh

Máy chưa nối kho thì mọi việc Cloudflare, DNS, tên miền phải chờ chủ dự án làm tay. Chủ dự án muốn agent trên máy nào cũng tự làm được như nhau.
Phiên điều phối đã đề xuất không cấp quyền ghi cho laptop LM vì máy này giữ bản sao lưu; chủ dự án chọn cả ba máy như nhau.

## 2. Quyết định

1. TSUMIND-DEV, laptop DELL và laptop LM được nối kho với cùng ba machine account: `may-agent-doc`, `may-agent-ghi`, `may-dieu-phoi`.
2. **Mỗi máy một access token riêng** (`MUST`), tên `<machine account>-<tên máy>-<YYYYMMDD>`, hạn 90 ngày. `MUST NOT` chép access token từ máy này sang máy khác.
   Mất một máy thì thu hồi đúng ba token của máy đó, máy khác không bị ảnh hưởng.
3. Quyền như nhau là ở **máy**. Việc theo **phiên** không đổi: chỉ phiên điều phối tạo token và ghi nhóm hạ tầng nhạy (DNS, tên miền, WAF, Access), đang chạy ở máy nào cũng được.
4. Laptop LM giữ kho sao lưu của máy khác, nên agent ở đó `MUST NOT` xoá, sửa hay hạ chính sách giữ của kho sao lưu; kho vẫn chỉ nhận ghi thêm từ máy khác (ADR-0040).
5. Không đổi: khoá ký và khoá updater, duyệt Environment ký, việc tốn tiền và xoá dữ liệu đang chạy vẫn do chủ dự án.

## 3. Nối một máy

1. Agent: `bash scripts/kv/cai-kv.sh`.
2. Chủ dự án: tạo ba access token theo mục 2 điểm 2 rồi `tsu-kv dat-khoa <machine account>` từng cái, trong cửa sổ terminal riêng (`scripts/kv/README.md` mục 1.3).
3. Agent: `tsu-kv --tai-khoan <machine account> kiem`, phải đọc được lần lượt 1, 2, 3 project; ghi sổ hạn.

## 4. Hệ quả

- Tốt: mọi máy làm thay nhau được, không chờ thao tác tay.
- Rủi ro nhận thêm: chiếm được LM là chạm được cả tài nguyên đang chạy lẫn máy giữ bản sao lưu. Giảm bằng token riêng từng máy, token con hẹp có hạn, và bản cất ngoài máy của
  những khoá không thay được.
