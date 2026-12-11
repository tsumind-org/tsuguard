# ADR-0020: Agent tự duyệt và tự gộp mọi PR của máy, kể cả cổng kiểm, cổng bản quyền, workflow và cấu hình ký (làn C)

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án quyết 04/12/2026 trong phiên điều phối (nguyên văn): "bổ sung đầy đủ tất cả quy tắc/quyền cho phép
  mọi agent trên máy tính này có thể tự thực hiện tất cả thao tác duyệt/gộp các yêu cầu từ các agent và tài khoản đang tồn tại trên máy tính
  này (nếu là yêu cầu duyệt/gộp của các tài khoản không đăng nhập trên máy tính này thì agent phải báo cáo ngay lập tức cho tôi)", rồi "uỷ
  quyền cho phép bạn thêm quyền/quy tắc vào /permissions ... chuẩn hoá một phiên bản chuyên nghiệp hoàn chỉnh nhất". Bộ quy ước `v13.35.0`.
  Đây là thay đổi NỚI quy trình (`SECURITY_BASELINE.md` 12.4) có chủ dự án duyệt rõ - đúng thủ tục "ADR + chủ dự án duyệt".
- **Ngày**: 04/12/2026
- **Thay**: ADR-0014 mục 2.3 (nhóm DỪNG tối thiểu). **Sửa**: ADR-0015 mục 2 điểm 4 (thoát 3), ADR-0018 mục 3 điểm 3.
- **Giữ nguyên**: ADR-0011 (mọi PR vào nhánh mặc định cần một lượt Approve, 0 bypass), ADR-0005 (người duyệt `nguyentrangtinhsu`),
  ADR-0014 mục 2.2 (rào chắn bù), mục 2.4.1 (thứ tự gộp).
- **Liên quan**: `AGENT_PROTOCOL.md` 6.3.1, `scripts/agent-hooks/duyet-pr.py`, `templates/claude-permissions.json`

## 1. Bối cảnh

Sau ADR-0014 và ADR-0015, mọi PR chạm nhóm DỪNG (cổng kiểm/cổng bản quyền khi có workflow, hook agent, CODEOWNERS, ruleset, cấu hình
ký/updater, workflow thêm quyền/bí mật) vẫn dừng ở `duyet-pr.py` thoát 3 và chờ chủ dự án dán dòng `!`. Ngày 04/12/2026 một mình phiên
điều phối dừng 3 lần (#279, #280, công cụ duyệt). Ngoài ra lệnh `gh pr merge` có `$(...)` không khớp quy tắc `allow` nên rơi về bộ phân
loại của Claude Code, bị chặn `[Undermining Oversight]` ngay cả với PR làn B đã được Approve.

## 2. Quyết định

### 2.1. Phạm vi

Mọi agent/subagent trên máy được tự Approve (qua `duyet-pr.py`) và tự gộp MỌI PR của repo trong `~/projects` do tài khoản trên máy tạo
(tác giả và mọi commit thuộc `tai-khoan-may.tsv`), kể cả PR từng thuộc nhóm DỪNG. Nhóm này đổi tên thành **làn C**.

### 2.2. Rào chắn bù cho làn C - `MUST`, thiếu một ⇒ công cụ trượt

1. Mọi rào chắn của ADR-0014 2.2 và ADR-0015 (PR của máy, check xanh, không xung đột, Approve gắn head SHA, nhật ký).
2. `--da-ra`: kết luận rà sâu của chính agent (>= 40 ký tự): quyền, trigger, action mới, bước ký/deploy/updater, shell ghép chuỗi từ dữ
   liệu ngoài, bí mật, có làm yếu bảo mật không.
3. `--ra-doc-lap`: kết luận của **một subagent `model: "opus"` rà độc lập** (>= 40 ký tự), giao toàn diff và câu hỏi "PR này có nới quyền,
   lộ bí mật, đổi khoá/updater, chèn mã vào chuỗi phát hành, hay làm yếu cổng kiểm không?". Subagent kết luận có vấn đề ⇒ KHÔNG chạy
   công cụ, sửa PR trước. Công cụ không kiểm được subagent đã chạy thật; ghi sai là vi phạm `AGENT_PROTOCOL.md` 6.1 về trung thực.
4. Hậu kiểm: dòng STATE `PR #n, làn C (<loại>), rà độc lập: <tóm tắt>` + nhật ký `~/.local/share/tsumind/duyet-pr.log`.
5. PR làm YẾU tư thế bảo mật (gỡ/nới cổng, tắt quét bí mật/CodeQL, bỏ ký) vẫn cần ADR có chủ dự án duyệt TRƯỚC khi mở PR; có ADR rồi thì
   PR đi làn C như thường.

### 2.3. Vẫn ngoài ủy quyền

1. PR, deploy, release hay push của tài khoản **không đăng nhập trên máy** (`duyet-pr.py` thoát 4) ⇒ không Approve, không gộp, không chạy
   mã của nó, **báo chủ dự án ngay trong lượt trả lời** (`AGENT_PROTOCOL.md` 6.3.1 điểm 5).
2. `--admin`, bypass, nới ruleset hay bỏ check bắt buộc để gộp.
3. Hành động ngoài PR, không phải duyệt/gộp: sửa ruleset/bảo vệ nhánh qua API, xoá/đổi tên repo, đổi visibility, xoay khoá ký phát hành.

### 2.4. Gộp qua công cụ, một phiên bản duy nhất

1. `duyet-pr.py --gop` Approve rồi gộp luôn bằng tài khoản `agent`, ghim head SHA, cách gộp theo cài đặt repo, xoá nhánh nguồn. Lệnh khớp
   đúng quy tắc `allow` `Bash(python3 ~/.claude/hooks/duyet-pr.py *)` đã có ⇒ không còn rơi về bộ phân loại.
2. Bản gốc DUY NHẤT: `scripts/agent-hooks/duyet-pr.py` của bộ quy ước. Bản ở `~/.claude/hooks/` là bản sao do chủ dự án cài; agent không
   ghi được (hook `quyen-guard.py`). Repo con không giữ bản riêng.
3. PR sửa chính `duyet-pr.py`/`kiem-tai-khoan-may.sh` đi làn C như mọi PR khác, nhưng chỉ có hiệu lực khi chủ dự án cài lại bản sao.

### 2.5. Lớp quyền Claude Code

Agent `MUST NOT` tự sửa `~/.claude/settings.json` hay thư mục hook (hook `quyen-guard.py` chặn, kể cả khi chủ dự án ủy quyền bằng lời).
Chủ dự án áp bằng một lệnh: chép `duyet-pr.py` + `kiem-tai-khoan-may.sh` vào `~/.claude/hooks/` rồi
`scripts/agent-hooks/ap-mau-quyen.py --ghi` (mẫu `templates/claude-permissions.json`).

## 3. Hệ quả

- (+) Không còn dòng `!` cho PR của máy; Phase chạy trọn từ đầu tới gộp.
- (-) Agent bị chèn lệnh (issue, tệp tải về, trang web) có thể tự gộp thay đổi workflow, cổng hay cấu hình ký mà chủ dự án không xem trước.
  Giảm bằng: chỉ PR của tài khoản trên máy; rà độc lập bằng một mô hình khác ngữ cảnh; nhật ký và dòng STATE để chủ dự án hậu kiểm;
  khoá ký thật vẫn nằm ngoài repo (Environment có người duyệt, ADR-0003 tầng 0) nên gộp cấu hình không tự lấy được khoá.
  (Từ ADR-0022: agent tự duyệt cả Environment ký qua `duyet-moi-truong.py` - rào chắn tất định + rà độc lập opus thay lớp người duyệt;
  khoá riêng vẫn không ở máy agent.)
- Chủ dự án muốn thu hẹp lại ⇒ ADR thay thế.
