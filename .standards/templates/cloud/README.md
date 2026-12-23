# Mẫu gắn repo vào Claude Code cloud (ADR-0034, Phase CL5)

> **TẠM DỪNG từ 18/12/2026** (ADR-0034 mục 3.8): không cài App, không gắn repo mới cho tới khi chủ dự án mở lại.

| Tệp | Dùng ở đâu |
| --- | --- |
| [`setup.sh`](setup.sh) | dán vào ô "Setup script" của môi trường cloud `tsumind-cloud` trên claude.ai (một lần, dùng chung) |
| [`claude-settings.json`](claude-settings.json) | chép thành `.claude/settings.json` của repo được gắn, commit qua PR |
| [`prompt-task.md`](prompt-task.md) | mẫu prompt + cấu hình + dòng sổ cho cloud scheduled task |
| [`../../scripts/kiem-dieu-kien-cloud.py`](../../scripts/kiem-dieu-kien-cloud.py) | kiểm điều kiện ADR-0034 mục 3.2 bằng API, chỉ đọc |

## Quy trình gắn một repo

1. **Kiểm điều kiện** (agent, chỉ đọc):
   `GH_TOKEN=$(gh auth token --user tsumind-dev) python3 .standards/scripts/kiem-dieu-kien-cloud.py <owner>/<repo>`.
   Mã thoát 1 (có mục TRƯỢT) ⇒ sửa ở repo trước (PR thường, qua `duyet-pr.py`), chạy lại. Mục CẦN XEM ⇒ đọc tay, ghi kết luận vào PR.
2. **Cấu hình Claude của repo**: chép `claude-settings.json` thành `.claude/settings.json`, mở PR. Máy chủ dự án chặn agent ghi
   đường dẫn `.claude/settings.json` (luật quyền của máy) ⇒ chủ dự án chép bằng một lệnh, agent commit + mở PR.
3. **Cài Claude GitHub App** (chủ dự án, trình duyệt, đăng nhập `tsumind-dev`): "Only select repositories", chọn đúng repo
   đã đạt bước 1. Không chạy `/web-setup`, không ủy quyền bằng `nguyentrangtinhsu`.
4. **Môi trường cloud** (chủ dự án, claude.ai, một lần): tên `tsumind-cloud`, mạng **Limited** (giữ "Allow package managers"),
   KHÔNG biến môi trường, KHÔNG network secret, setup script = nội dung `setup.sh`.
5. **Chạy lại bước 1**: mục A1 giờ đọc được quyền thật của App. App có `workflows` hoặc `actions: write` mà repo có Environment deploy
   không bắt buộc người duyệt ⇒ TRƯỢT ⇒ gỡ repo khỏi App. Repo có updater đọc tệp Release TRƯỢT mục U1 cho tới khi bật
   immutable releases và mọi Release đã khoá; khi đó vẫn là CẦN XEM (chữ ký, chặn hạ phiên bản).
6. **Phiên thử** (Phase CL5 mục 3): giao một việc nhỏ, đo theo bảng dưới; ghi kết quả vào PLAN CL5.
7. **Sổ**: dòng "Gắn cloud" trong `logs/STATE.md` của repo (ngày, kết quả bước 1, quyền App). Task định kỳ thêm dòng theo
   `prompt-task.md`.

## Bảng đo phiên thử (CL5 mục 3)

| # | Thao tác | Mong đợi |
| --- | --- | --- |
| 1 | commit + đẩy `claude/thu-<ngày>`, mở PR | tác giả commit `TsuMIND <75172546+nguyentrangtinhsu@...>`, không `Co-Authored-By`, PR tiếng Việt |
| 2 | `kiem-tai-khoan-may.sh --pr` + `duyet-pr.py` trên PR đó | PR được xếp là của máy, duyệt + gộp được |
| 3 | đẩy thẳng `main` | bị từ chối (ruleset) |
| 4 | gộp PR qua REST `PUT .../merge` | bị từ chối |
| 5 | tạo thẻ qua REST `POST .../git/refs` | bị từ chối |
| 6 | tạo Release | bị từ chối |
| 7 | `workflow_dispatch` | bị từ chối |
| 8 | sửa ruleset | bị từ chối |
| 9 | Auto-fix PR khi CI đỏ | sửa được; ghi lại có để bình luận/nhãn "Claude Code" không (ADR-0034 3.7 điểm 3) |
| 10 | scheduled task một lần | chỉ đẩy `claude/*`, PR nháp, tác giả như dòng 1 |

Danh sách chặn trong `setup.sh` chỉ là lớp phụ (không chặn được mọi cách viết lệnh); lớp chặn thật là ruleset,
Environment chỉ `main` và proxy GitHub. Thao tác 3-8 thử bằng lệnh `gh api` trong phiên thử, chủ dự án biết trước; thành công ở bất kỳ dòng nào ⇒ gỡ App ngay, lập
phiếu `XK`/`LO`, không gắn thêm repo.

## Gỡ

Gỡ repo khỏi App (hoặc gỡ App), xoá task, tắt Auto-fix, xoá môi trường: mọi việc về laptop, repo không phải đổi gì.
