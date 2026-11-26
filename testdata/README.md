# testdata - dữ liệu kiểm thử

Không có secret nào (kể cả giả) được lưu thành tệp trong repo: hook noleak và chính Tsu Guard sẽ (đúng ra phải) bắt
chúng, và một chuỗi giả trông quá thật vẫn có thể bị người khác hiểu nhầm là lộ thật.

- **Hồi quy R1, R2, R4, R5** (PLAN mục 1) và **đầu vào thù địch** (tệp khổng lồ, nhị phân, UTF-16, dòng 1 MB, symlink
  vòng/trỏ ra ngoài, FIFO, tên tệp có mã điều khiển terminal): `crates/tsuguard-core/tests/regression.rs`. Secret giả
  sinh lúc chạy bằng PRNG cố định (token GitHub có checksum CRC32 hợp lệ để đi đúng nhánh kiểm hình thức), ghi vào thư
  mục tạm, xoá khi xong. Mỗi test kiểm cả việc báo cáo JSON không chứa giá trị hay 12 ký tự cuối của secret.
- **Bộ chấm điểm độ phủ/báo nhầm/tốc độ**: `tests/bench/` (sinh bộ giả ngoài repo bằng `gen_corpus.py`).
