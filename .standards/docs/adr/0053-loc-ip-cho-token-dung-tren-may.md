# ADR-0053: Lọc IP nguồn cho token dùng trên máy

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án đồng ý 24/12/2026
- **Bổ sung**: ADR-0003 (phạm vi token), ADR-0031 mục 2.1 (token gốc), ADR-0052 (ba máy cùng quyền)

## 1. Bối cảnh

Quy ước cũ ghi "lọc IP khi được" nhưng không nói áp cho token nào, IP lấy ở đâu, IP đổi thì làm gì. Repo này công khai nên không thể chứa IP nhà hay cơ quan.
Lọc IP chặn được người lấy trộm token rồi dùng ở nơi khác; không chặn được mã độc chạy ngay trên máy hay trong cùng mạng.

## 2. Quyết định

1. **Nhắc điền IP.** Lập trình viên và agent khi tạo, hoặc hướng dẫn chủ dự án tạo, token dùng trên máy `MUST` nhắc điền IP hợp lệ nếu nền tảng hỗ trợ.
2. **Ngoại lệ phải có lý do.** Token không lọc IP `MUST` ghi lý do vào cột ghi chú của sổ hạn: `CI doi IP`, `nen tang khong ho tro`, `cho theo doi`.
3. **Không ghi IP thật** của chủ dự án vào repo, commit, PR, phiếu, tin nhắn, AKB, nhật ký hay câu trả lời. Danh sách chỉ nằm trong kho: bó `ip-tsumind-hop-le`, project
   `tsumind-dieu-phoi`, biến `IP_NHA` và `IP_CO_QUAN`. `MUST NOT` thêm IP mạng di động: nhiều thuê bao dùng chung và đổi liên tục.
4. **IP đổi.** Chủ dự án sửa danh sách trong kho, agent cập nhật token con bằng token gốc. Token gốc cũng bị chặn thì chủ dự án sửa nó trên trang nền tảng.
   `MUST NOT` gỡ lọc hay mở `0.0.0.0/0` để chạy tạm.
5. **Đang dùng mạng ngoài danh sách** (kể cả điện thoại phát): agent vẫn viết mã, đẩy GitHub; tạm dừng việc cần token có lọc IP và nói rõ lý do.

| Token | Lọc IP |
| --- | --- |
| Cloudflare dùng trên máy: token gốc, DNS, các token ghi khác | `MUST` sau khi theo dõi xong (mục 3) |
| Cloudflare trong CI | Không: máy chạy của GitHub đổi IP. Bù bằng quyền hẹp, hạn ngắn, Environment |
| GitHub | Không: danh sách IP chỉ có ở gói Enterprise Cloud |
| Bitwarden Secrets Manager | Không: chưa thấy tài liệu chính thức nào về lọc IP cho machine account |

## 3. Bật lọc

1. Mỗi máy chạy `python3 -I scripts/theo-doi-ip.py cai`, ghi IP mỗi giờ vào tệp `600` trên máy, trong 7 ngày. Công cụ chỉ cho agent thấy
   `mạng 1`, `mạng 2`, số lần đổi và số giờ không đo. Agent `MUST NOT` mở sổ `ip-nguon.tsv` hay tự in IP đang dùng.
2. Chủ dự án nhập danh sách vào kho (`scripts/kv/README.md` mục 1.5). Agent chạy `theo-doi-ip.py kiem` qua `tsu-kv`, phải đạt.
3. Sau 7 ngày: IP ổn định thì bật cho token DNS trước, thử từ mạng nhà và cơ quan, đạt rồi mới bật cho token gốc. Bật token gốc trước là có thể tự khoá mình.
   Trong thời gian theo dõi, mục này thay yêu cầu lọc IP ngay khi tạo ở ADR-0031 mục 2.1 điểm 3 và `API_ACCESS.md` mục 0 điểm 2.
   IP đổi trong 7 ngày: báo số lần đổi cho chủ dự án quyết (IP tĩnh hay bỏ mạng đó khỏi danh sách), không nới dải để bao.
4. Bật xong: chạy `theo-doi-ip.py go` rồi xoá sổ IP trên máy.

IPv6: nhập theo `/64` vì phần sau của địa chỉ tự đổi. Rộng nhất cho phép là `/24` với IPv4 và `/48` với IPv6.

## 4. Hệ quả

- Tốt: lộ token trên máy không đồng nghĩa mất quyền Cloudflare ngay.
- Đánh đổi: IP nhà đổi thì việc Cloudflare dừng tới khi danh sách được sửa. Người cùng mạng cơ quan có chung IP nên vẫn cần quyền hẹp và hạn ngắn.
