# ADR-0015: Agent tự Approve PR của máy qua công cụ rào chắn tất định `duyet-pr.py`

- **Trạng thái**: Chấp nhận (03/12/2026); mục 2 điểm 4 (thoát 3) đã thay bởi ADR-0020 (04/12/2026): làn C + `--gop`
- **Người quyết định**: chủ dự án (ủy quyền trực tiếp 03/12/2026); phiên điều phối soạn công cụ + rào chắn
- **Bổ sung**: ADR-0014 mục 2.4 (lớp quyền Claude Code), ADR-0011 mục 2.2 (ai duyệt), ADR-0005 mục 2.2
- **Liên quan**: `SECURITY_BASELINE.md` 12.9, `AGENT_PROTOCOL.md` 6.3.1 điểm 4a, `scripts/agent-hooks/duyet-pr.py`, `templates/claude-permissions.json`

## 1. Bối cảnh

Chủ dự án (03/12/2026, nguyên văn): "Tôi uỷ quyền cho phép bạn cập nhật/bổ sung vào bộ quy ước/nguyên tắc chung cho phép agent có thể tự
thực hiện lệnh Approve mà không cần tôi thao tác, mục đích của việc này nhằm giúp việc duyệt và gộp được chính xác và tiết kiệm thời gian
thay vì chờ tôi phải thao tác thủ công, đồng thời việc này cũng giúp agent nhanh chóng phát hiện và xử lý các vấn đề tồn tại trong quá
trình duyệt và gộp khi thực hiện chỉnh sửa dự án/project."

ADR-0014 đã cho agent tự Approve + gộp PR của máy, nhưng lệnh Approve trần
(`GH_TOKEN=$(gh auth token --user nguyentrangtinhsu) gh pr review <n> --approve`) vẫn bị bộ phân loại auto mode chặn
`[Undermining Oversight]` (đo 03/12 ở #212, #220), kể cả khi máy có quy tắc `allow` cho đúng mẫu đó (lệnh có `$(...)` không khớp tĩnh).
Mỗi PR chủ dự án phải dán tay một dòng `!`, lượt duyệt hay bị huỷ ("merge-base changed") và phải dán lại. Lệnh trần cũng không có rào
chắn máy nào: đúng/sai hoàn toàn dựa vào agent tự giác.

## 2. Quyết định

### 2.1. Một đường Approve duy nhất: `duyet-pr.py`

Agent Approve PR của máy CHỈ bằng `python3 ~/.claude/hooks/duyet-pr.py --repo <o/r> --pr <n> [--da-ra "<kết luận>"]`. Công cụ tự kiểm
rào chắn tất định rồi mới gọi API Approve bằng nhãn `nguoi-duyet`, gắn đúng head SHA đã kiểm (`commit_id`):

1. `kiem-tai-khoan-may.sh` OK và `--pr <n> --repo <o/r>` thoát 0 (PR của máy, ADR-0005/AGENT_PROTOCOL 6.3.1 điểm 2).
2. PR mở, không nháp, không xung đột; tác giả khác người duyệt.
3. Mọi check trên head SHA xong và đạt; có ít nhất một check. Ngoại lệ duy nhất: tên check trong `.github/check-ghim-duyet.txt` đọc từ
   NHÁNH MẶC ĐỊNH (check đòi lượt duyệt đúng head SHA, ADR-0014 2.4.1) - PR không tự thêm ngoại lệ cho chính nó được.
4. Nhóm DỪNG ADR-0014 2.3 ⇒ thoát 3, KHÔNG Approve, chờ chủ dự án: ruleset, `CODEOWNERS`, khoá/chứng thư, cấu hình ký/updater/deploy/phát
   hành (trừ tài liệu `.md`/`.txt`), cấu hình quyền/hook Claude Code, bản gốc hook agent (gồm chính `duyet-pr.py`); workflow THÊM
   `permissions:`, `secrets.`, `environment:`, `pull_request_target`, `workflow_run` hoặc action chưa có trong phần bị thay của diff.
5. Tệp nhạy cảm còn lại (làn B, theo `kiem-tai-khoan-may.sh --tep-nhay-cam`) ⇒ bắt buộc `--da-ra` >= 40 ký tự - kết luận rà sâu ADR-0014
   2.2 điểm 2, ghi nguyên văn vào nội dung Approve.
6. Nhật ký kiểm toán `~/.local/share/tsumind/duyet-pr.log` (TSV: thời điểm, repo, PR, SHA, kết quả, lý do) - không bí mật.

`--thu` chạy mọi rào chắn mà không Approve - agent dùng để phát hiện sớm vấn đề trước khi xin gộp.

### 2.2. Vì sao agent không tự nới được

- Bản chạy được nằm ở `~/.claude/hooks/` - agent không ghi được (hook `quyen-guard.py` + `deny Edit(~/.claude/hooks/**)`). Bản gốc trong
  repo là tệp nhạy cảm (`scripts/agent-hooks/*`) và thuộc nhóm DỪNG của chính công cụ ⇒ sửa rào chắn luôn cần chủ dự án duyệt + tự cài.
- Mẫu quyền: `allow` đúng `Bash(python3 ~/.claude/hooks/duyet-pr.py *)`; `deny` mọi lệnh dùng token người duyệt
  (`Bash(GH_TOKEN=$(gh auth token --user nguyentrangtinhsu) *)`) và mọi dạng `gh pr review * --approve` ⇒ không còn đường Approve trần.
  Dòng `!` của chủ dự án không bị `deny` chặn (chủ dự án vẫn tự duyệt tay được khi muốn).
- Ruleset ADR-0011 giữ nguyên (1 người duyệt, bỏ duyệt cũ khi push mới, người duyệt khác người push cuối, 0 bypass).

### 2.3. Cài đặt (chủ dự án, một lần mỗi máy)

```bash
install -m 755 scripts/agent-hooks/duyet-pr.py scripts/kiem-tai-khoan-may.sh ~/.claude/hooks/
python3 scripts/agent-hooks/ap-mau-quyen.py          # xem trước
python3 scripts/agent-hooks/ap-mau-quyen.py --ghi    # thêm allow duyet-pr.py, gỡ allow Approve trần, thêm deny
```

Chưa cài ⇒ agent quay về dự phòng ADR-0014 2.4 điểm 3 (đưa dòng `!`).

## 3. Hệ quả

- Hết dán tay Approve cho PR của máy ngoài nhóm DỪNG; Approve có rào chắn máy + nhật ký, chặt hơn lệnh trần.
- Đánh đổi (chủ dự án chấp nhận khi ủy quyền): lượt duyệt "người thứ hai" của ADR-0011 nay là rào chắn tự động, không phải người đọc diff.
  Bù lại: rào chắn tất định, nhóm DỪNG giữ cho chủ dự án, kết luận rà sâu bắt buộc với làn B, nhật ký kiểm toán, `quyen-guard.py`.
- Sửa `duyet-pr.py` hay `kiem-tai-khoan-may.sh` ⇒ PR nhóm DỪNG ⇒ chủ dự án duyệt + cài lại.

## 4. Phương án đã cân nhắc

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| A. Công cụ rào chắn cài ngoài tầm ghi của agent + một quy tắc `allow` (chọn) | rào chắn tất định, agent không tự nới, có nhật ký | chủ dự án cài một lần |
| B. Chỉ thêm `allow` cho lệnh Approve trần | đơn giản | không khớp được (`$(...)`), không rào chắn máy |
| C. Agent tự thêm quy tắc quyền | không cần chủ dự án | vi phạm `SECURITY_BASELINE.md` 12.9, bị hook chặn |
