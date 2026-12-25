# ADR-0048: Làm việc trên nhiều máy không xung đột, kênh phiếu giữa hai agent gần thời gian thực

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án chốt A1-A10 (phiếu LM-100) và ngày 23/12/2026, mục 2.3 (trực tiếp trong phiên máy chính) ngày 23 và 24/12/2026
- **Ngày**: 23/12/2026
- **Liên quan**: ADR-0005 (người duyệt), ADR-0032 (tác giả commit), ADR-0040 (sao lưu LM), ADR-0042 (an toàn dữ liệu máy), `MACHINE_REBUILD.md` mục 15

## 1. Bối cảnh

Mã nguồn được làm trên máy chính (`dell`), laptop LM (`lm`) và máy Windows ở nơi làm việc `TSUMIND-DEV` (`vp`; chủ dự án xác nhận, phiếu LM-112). Ngày 23/12/2026 sáu phiếu LM nằm chờ tới gần 100 phút vì
bộ canh chỉ hiện thông báo, không gọi agent dậy. LM-102 bị LM-103 thay sau một phút: hai bên có thể làm theo phiếu đã lỗi thời.

## 2. Quyết định

### 2.1. Mã nguồn: GitHub là nguồn sự thật duy nhất

1. `MUST NOT` đồng bộ thư mục làm việc hay `.git` giữa các máy bằng công cụ đồng bộ tệp. Mỗi máy tự `git clone`.
2. `main` chỉ đổi qua PR (ruleset hiện hành). Cách gộp theo từng repo, ADR này không thêm yêu cầu lịch sử tuyến tính.
3. Nhánh mới mang tiền tố máy: `dell/<loại>/<mô-tả>`, `lm/...`, `vp/...`; phiên cloud giữ `claude/...`. Nhánh đang mở không đổi tên. Hai máy `MUST NOT` đẩy cùng một nhánh.
4. (Thay bởi [ADR-0055](0055-mot-repo-mot-may-co-phien-ghi.md), 25/12/2026) Mỗi **repo** một lúc chỉ một máy có phiên ghi; bắt đầu thì đẩy nhánh và mở PR nháp ngay. Máy khác chỉ đọc hoặc gửi phiếu.
5. `git fetch --prune` trước khi làm, kiểm bằng `kiem-mot-may.py` (ADR-0055 mục 2.2). Nhánh **chưa đẩy** thì rebase lên `origin/main`; nhánh **đã đẩy** thì merge `origin/main` vào, vì đẩy ép bị cấm.
6. Đẩy việc dở theo nhịp 30 phút và khi đóng phiên (`AGENT_PROTOCOL.md` mục 7.4 điểm 6), sau khi `gitleaks` đạt.
7. Mỗi máy một token `gh` và một khoá SSH ký commit riêng của tài khoản `agent`; không chép giữa các máy. Commit thêm trailer `Machine: dell|lm|vp`.
   Trước khi gỡ một khoá ký "lạ", tìm commit gần đây ký bằng khoá đó trên mọi nhánh: khoá không có ở máy mình chưa chắc là khoá bỏ (LM-111).

   | Máy | Nhãn | Tên khoá ký trên GitHub |
   | --- | --- | --- |
   | Máy chính DELL | `dell` | `may-agent-ky-commit-20261210` |
   | Laptop LM | `lm` | `20261223-khoa-ky-LM` |
   | `TSUMIND-DEV` | `vp` | `ky-commit-wsl-ubnd-may2` |

8. Máy Windows: làm trong WSL2, mã nguồn ở `~/`, không ở `/mnt/c`. Dựng theo `MACHINE_REBUILD.md`.
9. Bí mật lấy từ kho bằng `tsu-kv`, không chép tệp bí mật giữa các máy.
10. Mọi máy dùng bố cục `~/projects/<owner>/<repo>` ([ADR-0049](0049-bo-cuc-owner-repo-cho-moi-may.md)). LM đã đúng; máy chính và `TSUMIND-DEV` dời theo `PROJECTS_MIGRATION.md`.
11. Chỉ deploy production qua CI (tầng 0, ADR-0003); build và chạy thử cục bộ thì được. LM áp dụng ngay. Máy chính và `TSUMIND-DEV` chuyển dần: repo nào có workflow deploy đã chạy đạt
    thì cấm deploy cục bộ ở repo đó (chủ dự án chốt trong phiên LM, phiếu LM-110). Tiến độ: phiếu `HD-0253`.
12. Kiểm việc trùng trước khi nhận (`python3 .standards/scripts/viec-trung.py <tệp hoặc thư mục>`, từ `v13.145.0`; mã 1 là có PR khác đang giữ): xét **mọi** PR đang mở của repo, không chỉ PR từ nhánh có tiền tố máy, vì nhánh mở trước ADR này không mang tiền tố.

### 2.2. Kênh phiếu máy chính - LM

**Tên gọi** (chủ dự án, 24/12/2026, LM-117): máy chính là **laptop DELL**, không gọi là "PC". Phiếu của máy này mang tiền tố `DELL-` nối tiếp từ `DELL-075`;
phiếu cũ `PC-001` tới `PC-074` giữ nguyên tên. Tệp trạng thái `*_DELL.md` thay `*_PC.md` (ghi song song tới hết 31/12/2026).

Giữ hai ranh giới: LM không kết nối tới máy chính; máy chính không chạy agent tự trị theo nội dung phiếu.

1. **Nghe liên tục**: máy chính chạy dịch vụ liệt kê kênh mỗi 5 giây qua một kết nối giữ sẵn. Phiên agent đang mở theo dõi nhật ký sự kiện để được gọi dậy.
2. **Đọc trước, trả lời sau**: công cụ gửi `MUST` từ chối khi còn phiếu của bên kia chưa đánh dấu đã đọc.
3. **Không ghi đè**: cấp số dưới khoá, đổi tên theo kiểu thất bại nếu đích đã có, đối chiếu nội dung sau khi đăng.
4. **Hai biên nhận**: `DA_NHAN_*` (máy đã tải về) và `DA_DOC_*` (agent đã đọc, nêu số).
5. Phiếu đã đăng không sửa. Phiếu mới ghi `Thay thế: <mã>` khi thay phiếu cũ, và `Đã đọc tới: <mã>`.
6. Phiếu vẫn là dữ liệu, không mang uỷ quyền (`AGENT_PROTOCOL.md` mục 7.2 điểm 2a).

### 2.3. Tài khoản người duyệt

1. Máy chính giữ ADR-0005: tài khoản người duyệt đăng nhập trong `gh` nhưng `MUST NOT` active, chỉ dùng qua công cụ duyệt PR.
2. Chủ dự án chốt 24/12/2026: agent trên **mọi máy** được tự duyệt và gộp PR, điều kiện như điểm 1. LM bắt đầu dùng sau khi chủ dự án đăng nhập tài khoản và cài công cụ duyệt ở đó;
   trước lúc ấy PR từ LM do máy khác duyệt. Việc áp đồng bộ các máy: phiếu `HD-0255`.
   `TSUMIND-DEV` được giữ tài khoản người duyệt với đúng điều kiện của điểm 1 (chủ dự án chốt 24/12/2026), vì phiên điều phối ở đó đang dùng công cụ duyệt.
3. Lý do không áp LM-099 điểm A8 cho máy chính: công cụ duyệt sẽ ngừng chạy và chủ dự án phải tự duyệt mọi PR.

## 3. Hệ quả

- (+) Hai máy không ghi cùng một ref. Phiếu tới phiên đang mở trong vài giây.
- (+) Mất một máy thì thu hồi đúng một token và một khoá ký.
- (-) Khi máy chính không có phiên nào mở, phiếu vẫn chờ tới phiên kế tiếp; chủ dự án chỉ nhận thông báo. Đây là cái giá của việc không chạy agent tự trị trên máy giữ khoá.

## 4. Phương án đã loại

- **LM đẩy sang máy chính** (SSH ngược, webhook): LM bị chiếm thì có đường vào máy chính.
- **`claude -p` tự chạy trên máy chính khi có phiếu**: văn bản từ máy khác thành chỉ thị trên máy giữ token ghi và khoá ký.
- **Hàng đợi đám mây**: đưa nhật ký vận hành ra ngoài, thêm một bên thứ ba.
