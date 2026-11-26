# ADR-0006: Engine B đạt ngưỡng F1 trên CredData - giữ phương án của ADR-0004

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 27/11/2026
- **Người quyết định**: ngưỡng do ADR-0004 mục 6 đặt trước; chủ dự án chọn cách tải tối thiểu (27/11/2026)
- **Liên quan**: ADR-0004; `docs/PLAN.md` Phase P1; `tests/bench/creddata_fetch.py`, `tests/bench/creddata_eval.py`

## 1. Bối cảnh

ADR-0004 yêu cầu F1 của Tsu Guard trên CredData không thấp hơn gitleaks 8.30.1 trên cùng bộ, cùng máy. Bộ dữ liệu
giả của P0-2 không đủ độc lập vì luật riêng được viết khi đã biết hình dạng mẫu.

## 2. Cách đo

- Dữ liệu: Samsung/CredData commit `9301fa6ea3efd7f2e6cab4ba679e6d580f3fd408` (metadata Apache-2.0; mỗi tệp dữ liệu giữ
  giấy phép của repo gốc nên KHÔNG đưa vào repo này). 337 repo, 11 030 tệp, 67 896 dòng nhãn (15 748 T, 52 148 F/X).
- Tải tối thiểu bằng `creddata_fetch.py` (chỉ các tệp có trong metadata, lấy đủ 337/337 repo), lưu ngoài repo ở
  `~/.cache/tsuguard-creddata` (~1 GB); làm mờ giá trị thật bằng `obfuscate_creds` của CredData (`noise = 0`,
  `pybase62==1.0.0` trong venv riêng).
- Công cụ: `tsuguard scan <data> --json` (release, cấu hình mặc định) và `gitleaks dir . --redact` 8.30.1, cùng máy.
- Chấm theo dòng metadata (`creddata_eval.py`). "Có nhãn": chỉ tính dòng có trong metadata. "Nghiêm": phát hiện ngoài
  metadata cũng là báo nhầm. Đây là bộ chấm riêng, không phải `benchmark` của CredData, nên số không so được với bảng
  họ công bố.

## 3. Kết quả

| Công cụ | TP | FN | FP (dòng F/X) | FP ngoài nhãn | P / R / F1 có nhãn | P / R / F1 nghiêm |
| --- | --- | --- | --- | --- | --- | --- |
| Tsu Guard (P1) | 7 791 | 7 957 | 1 768 | 258 | 81,5 / 49,5 / **61,6** | 79,4 / 49,5 / **61,0** |
| gitleaks 8.30.1 | 7 073 | 8 675 | 1 191 | 244 | 85,6 / 44,9 / **58,9** | 83,1 / 44,9 / **58,3** |

Tsu Guard đạt ngưỡng ở cả hai cách chấm (+2,7 điểm F1; thêm 718 secret thật, đổi lại thêm 577 dòng báo nhầm).

## 4. Giới hạn đã biết

- Tsu Guard bị thiệt nhẹ: thư mục mặc định bỏ qua (`build`, `target`, `node_modules`, `.venv`, `__pycache__`) chứa 151
  tệp có nhãn nên không được quét; 11 tệp vượt trần 10 MB.
- Recall dưới 50 % ở cả hai công cụ. Nhóm bỏ sót lớn của Tsu Guard: UUID 2 307, Password 1 761, Basic Authorization 596,
  Key 449. UUID đứng một mình không đáng bắt (nhiều báo nhầm); Basic Authorization và Password là hướng cải thiện sau.
- Precision thấp hơn gitleaks do luật mật khẩu chung; các phát hiện này ở mức tin cậy thấp/trung bình nên chính sách P2
  mặc định không được chặn chỉ dựa vào chúng.

## 5. Quyết định

Giữ engine B (ADR-0004). Không xét lại kingfisher. Đo lại bằng hai script trên khi đổi bộ luật lớn; F1 không được tụt
dưới 58,9 (mức gitleaks 8.30.1).
