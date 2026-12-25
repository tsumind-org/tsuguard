# ADR-0055: Mỗi repo một lúc chỉ một máy có phiên ghi, kiểm bản cũ trước khi sửa

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án yêu cầu ngày 25/12/2026 (phiếu HD-0263)
- **Ngày**: 25/12/2026
- **Thay**: ADR-0048 mục 2.1 điểm 4 (chỉ cấm trùng phạm vi việc) và bổ sung điểm 5
- **Liên quan**: ADR-0017 (mã phiếu), ADR-0048, ADR-0052, `AGENT_PROTOCOL.md` mục 2 và 7.6

## 1. Bối cảnh

Ngày 24/12/2026, `tsumind-standards` chạy trên `TSUMIND-DEV` trong khi bản trên laptop DELL chậm 8 commit và có 11 phiếu chưa commit. Hai máy không ghi đè tệp của nhau, nhưng đụng ở
phần dùng chung: số phiên bản, số ADR, `STATE.md`, và ba mã phiếu bị cấp trùng (`HD-0251`, `LO-0064`, `LO-0066`). `git status` khi chưa `fetch` vẫn báo khớp.

## 2. Quyết định

### 2.1. Một repo, một máy ghi

1. Mỗi repo, tại một thời điểm, chỉ **một máy** có phiên ghi. Nhiều phiên trên cùng máy vẫn theo `AGENT_PROTOCOL.md` mục 3 và 7.
2. Máy khác chỉ được đọc, hoặc gửi phiếu bằng nhánh riêng chỉ thêm tệp trong `logs/handover/`. `MUST NOT` sửa mã, tài liệu chuẩn, `STATE.md`, số phiên bản hay ADR của repo đó.
3. **Dấu giữ repo**: khoá tệp trong `logs/LOCKS.md` là commit đầu tiên; đẩy nhánh `<máy>/<loại>/<mô-tả>` và mở PR nháp ngay. Không dùng commit rỗng. Chưa đẩy thì máy khác không thấy.
4. **Mở phiên**: chạy `python3 ~/.claude/hooks/kiem-mot-may.py` trước khi sửa tệp đầu tiên (hook `SessionStart` tự chạy và in một dòng). Báo `DỪNG` thì xử lý hết lý do rồi mới sửa.
   Thấy máy khác đang làm thì hỏi chủ dự án, không tự đoán phiên kia đã nghỉ.
5. **Chuyển máy**: máy cũ ghi `STATE.md`, commit với dòng cuối `Giao-may: <dell|lm|vp>`, đẩy nhánh, đóng phiên. Máy mới `fetch`, kiểm rồi mới mở. Việc chưa đẩy ở máy cũ là chưa chuyển.
   Mọi commit mang dòng `Machine: <nhãn>`: nhánh có tiền tố máy là của máy đó, tới khi có commit `Giao-may:` và máy nhận đã commit tiếp.
6. PR đồng bộ bộ quy ước không phải ngoại lệ: máy đang giữ repo tự chạy `sync-standards.sh`; máy khác gửi phiếu.

### 2.2. Kiểm bản cũ

| Tình trạng sau `git fetch --prune` | Cách làm |
| --- | --- |
| `main` chậm, không có commit riêng | `git merge --ff-only origin/main` |
| Có tệp chưa commit | Không `reset`, không `stash` hộ, không xoá. Trùng đường dẫn với commit mới: dừng, đối chiếu từng tệp. Không trùng: `--ff-only` giữ nguyên chúng |
| `main` có commit riêng | Dừng, đưa commit đó sang nhánh riêng, không ép đẩy |
| Nhánh đang làm chậm so với `origin/main` | Chưa đẩy: rebase. Đã đẩy: merge `origin/main` vào (ADR-0048 điểm 5) |
| Không `fetch` được | Coi là chưa kiểm: chỉ đọc cho tới khi có mạng |

### 2.3. Mã phiếu

1. `tsu-phieu` `fetch` mọi repo có trên máy ngay trước khi cấp mã, rồi lấy số lớn nhất trên mọi nhánh. Repo nhận không `fetch` được thì cấp mã tạm, có mạng mới đổi sang số chính.
2. Phiếu vừa tạo `MUST` đẩy lên GitHub ngay. Hai máy cấp mã trong cùng khoảng chưa đẩy vẫn có thể trùng; khi đó phiếu lên GitHub sau đổi mã bằng `tsu-phieu bi-danh`.

## 3. Hệ quả

- (+) Số phiên bản, ADR và `STATE.md` chỉ có một người ghi tại một thời điểm.
- (+) Chủ dự án kiểm được bằng mắt: mỗi repo chỉ mở ở một máy.
- (-) Muốn đổi máy phải đóng phiên và đẩy việc dở trước.
- (-) Công cụ dựa vào thứ đã đẩy: nhánh của máy khác có commit trong 24 giờ. Phiên chưa đẩy gì, hoặc nhánh nghỉ quá 24 giờ, thì không thấy.
- (-) Cấp mã phiếu chậm hơn, khoảng 6 giây với 45 repo.

## 4. Phương án đã loại

- **Chia phạm vi việc giữa hai máy trong cùng repo**: vẫn đụng số phiên bản, ADR và `STATE.md`.
- **Đồng bộ thư mục giữa các máy**: ADR-0048 điểm 1 đã cấm.
- **Tệp khoá trung tâm trên GitHub**: thêm một nơi phải ghi và dọn khi phiên chết; nhánh cùng PR nháp đã cho cùng thông tin.
