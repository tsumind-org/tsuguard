# ADR-0023: Làn bản quyền - agent Approve + gộp PR chạm cổng "Bảo vệ bản quyền" qua công cụ có rào, trừ phần của chủ dự án

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án quyết 05/12/2026 (phiếu `XD-0009` từ linux-packages, phương án B), nói trực tiếp trong phiên
  tsumind-standards, nguyên văn: "Tôi cho agent dùng tài khoản nguyentrangtinhsu để gộp mọi PR, kể cả PR chạm cổng Bảo vệ bản quyền (chọn
  B mở có rào để chỉ PR của tài khoản agent trên máy, CI xanh, có rà opus, không đụng LICENSE/NOTICE/bản quyền)". Bộ quy ước `v13.43.0`.
  Đây là thay đổi NỚI bảo mật (`SECURITY_BASELINE.md` 12.4) có chủ dự án duyệt rõ; **hiệu lực khi chủ dự án tự tay Approve PR mang ADR
  này trên GitHub** - kênh duy nhất B.1b tin.
- **Sửa bởi**: [ADR-0024](0024-toan-quyen-agent-giu-4-rao-chan.md) (05/12/2026) - bỏ thoát 3 mục 2.2 (phần của chủ dự án đi làn C)
  và mục 3 điểm 4.
- **Ngày**: 05/12/2026
- **Thay**: ADR-0001 mục 3 điểm 8-9 và tiêu đề ("agent không bao giờ Approve thay chủ dự án"; "tài khoản `nguoi_duyet` không đăng nhập ở
  `gh` agent điều khiển" - đã thay một phần bởi ADR-0005); câu "không phải cổng bản quyền" ở `SECURITY_BASELINE.md` 12.5;
  `AGENT_PROTOCOL.md` 6.3 "vẫn để chủ dự án: PR mà cổng bản quyền đòi `nguyentrangtinhsu`"; đoạn thi hành B.1b trong `AGENTS.md` repo con.
- **Giữ nguyên**: ADR-0011 (một lượt Approve trên nhánh mặc định, 0 bypass), ADR-0015/0020 (chỉ Approve qua `duyet-pr.py`; làn C; tài khoản
  ngoài máy thoát 4), ADR-0001 phần miễn trừ đổi tên, mã và workflow của cổng (`pull_request_target`, cấu hình đọc từ nhánh gốc).
- **Liên quan**: `scripts/agent-hooks/duyet-pr.py`, `templates/ban-quyen/` (`AGENTS-B1b.md`, README, `bao-ve-ban-quyen.mjs`),
  `templates/claude-permissions.json` (`autoMode.allow`), phiếu `XD-0009`, phiếu `HD` phát cho repo có cổng.

## 1. Bối cảnh

ADR-0020 đã cho agent tự duyệt + gộp mọi PR của máy "kể cả cổng bản quyền", nhưng thực tế vẫn kẹt:

1. `duyet-pr.py` đòi MỌI check xanh trước khi Approve, còn `Bảo vệ bản quyền` chỉ xanh SAU lượt Approve của `nguoi_duyet` ⇒ vòng lặp
   (linux-packages PR #55 sửa `ci.yml`: `TRƯỢT: check chưa xanh: Bảo vệ bản quyền: failure`). Lối `check-ghim-duyet.txt` cho qua được
   nhưng KHÔNG có rào nội dung nào - PR chạm `LICENSE` cũng lọt.
2. Văn bản B.1b ở `AGENTS.md` mọi repo nói người duyệt là "tài khoản KHÔNG phiên agent nào đăng nhập" và "ủy quyền trong chat không thay
   được phê duyệt GitHub" ⇒ phiên linux-packages đúng khi không tự làm, chuyển phiếu về đây.
3. `pull_request_target` không tự chạy lại sau lượt Approve (ADR-0022 2.3) ⇒ gộp ngay sau Approve bị GitHub từ chối.

## 2. Quyết định

### 2.1. Làn bản quyền trong `duyet-pr.py`

Khi check `Bảo vệ bản quyền` của head SHA kết thúc `failure` và mọi check khác xanh, công cụ xét **làn bản quyền** thay vì trượt:

1. Mọi rào chắn sẵn có giữ nguyên (tài khoản active `agent`, PR của máy, không nháp/xung đột, tác giả khác người duyệt, nhánh đích mặc
   định khi `--gop`).
2. Bắt buộc CẢ `--da-ra` lẫn `--ra-doc-lap` (kết luận của subagent `model: "opus"` rà độc lập toàn diff), mỗi cái >= 40 ký tự - như làn C.
   Nội dung Approve ghi rõ "ADR-0023 làn bản quyền" + hai kết luận (nhận xét PR ghi lý do).
3. Cổng đang chạy ⇒ trượt, chờ. Cổng kết thúc khác `failure` (lỗi cấu hình, huỷ) ⇒ trượt như check đỏ thường.
4. Tên `Bảo vệ bản quyền` trong `.github/check-ghim-duyet.txt` KHÔNG còn miễn được check này - luôn đi qua làn bản quyền.
5. Approve xong công cụ tự chạy lại lượt cổng (`POST .../actions/runs/<id>/rerun` bằng tài khoản agent); với `--gop` chờ cổng xanh (tối đa
   300 giây) rồi mới gộp; cổng vẫn đỏ ⇒ KHÔNG gộp, thoát 1.

### 2.2. Phần của chủ dự án - làn bản quyền không bao giờ cho qua (thoát 3)

PR có bất kỳ điều nào dưới đây ⇒ công cụ thoát 3 (`CHỦ-DỰ-ÁN`), KHÔNG Approve; agent ghi hàng đợi phê duyệt và báo chủ dự án:

- tệp `LICENSE*`, `NOTICE*`, `COPYING*`, `TRADEMARKS*`, `AUTHORS*` ở mọi thư mục;
- chính cổng: `scripts/bao-ve-ban-quyen*`, `config/ban-quyen.json` (gồm `nguoi_duyet`, `doi_ten_duoc_phep`), `.github/workflows/bao-ve-ban-quyen*`;
- kênh ủng hộ (`FUNDING.yml`, tệp tên chứa `ung-ho`/`donat`/`sponsor`) và mọi tệp `kiem-tai-khoan-may.sh --tep-nhay-cam` xếp "bản quyền"/"cổng bản quyền";
- bất kỳ dòng THÊM hoặc BỎ chứa dấu hiệu bản quyền (không phân biệt hoa thường): bộ mặc định `Copyright`, `©`, `SPDX-License-Identifier`,
  `Licensed under`, `All rights reserved`, `trademark` hợp với `dau_hieu_bao_ve` của `config/ban-quyen.json` đọc từ NHÁNH MẶC ĐỊNH
  (PR không sửa được danh sách công cụ dùng để xét chính nó) và ở nhánh đích của PR (nơi cổng đọc);
- tệp đổi tên/chép: xét CẢ tên cũ (`previous_filename`) lẫn tên mới; tệp không có patch (nhị phân, quá lớn) ⇒ không kiểm được ⇒ thoát 3.

Phần còn lại mà cổng bảo vệ (workflow, `CODEOWNERS`, script cài, logo...) đi qua làn bản quyền + làn C như mọi tệp nhạy cảm khác.

### 2.3. Vì sao chấp nhận được

- Cổng vẫn tất định và vẫn bắt buộc; điều đổi là AI được bấm Approve cho phần không thuộc quyền sở hữu. Quyết định chủ quyền (giấy phép,
  ghi công, nhãn hiệu, người duyệt, kênh ủng hộ) vẫn chỉ chủ dự án.
- Rào nằm trong công cụ chủ dự án cài (`~/.claude/hooks/`, agent không ghi được) chứ không ở lời dặn; deny `gh pr review --approve` trần
  và `GH_TOKEN=$(gh auth token --user nguyentrangtinhsu) *` giữ nguyên ⇒ không có đường Approve ngoài công cụ.
- Nhật ký `~/.local/share/tsumind/duyet-pr.log` ghi mọi lượt (`APPROVE`, `CONG-CHAY-LAI`, `CHỦ-DỰ-ÁN`, `GOP`) - hậu kiểm được.

### 2.4. Mất gì

Mất lớp "tài khoản người duyệt không ở trong tay agent" cho PR workflow/script cài: một phiên bị tiêm lệnh có thể đưa workflow độc qua
Approve nếu qua được cả rà độc lập opus. Bù: làn C vẫn soi riêng `permissions:`, `secrets.`, `environment:`, `pull_request_target`,
`workflow_run`, action mới; Environment ký vẫn qua `duyet-moi-truong.py` (ADR-0022).

## 3. Thi hành

1. `duyet-pr.py` + `test-duyet-pr.py` (67 ca, 24 ca làn bản quyền; mọi làn phân loại cả tên cũ lẫn mới - rà lần 2 ĐẠT) - PR bộ quy ước này. Rà độc lập opus lần 1 CHẶN 3 lối lọt (đổi tên
   tệp giấy phép không có dòng +/-, dòng xoá `-- Copyright` bị coi là tiêu đề diff, đường dẫn git đặt trong ngoặc kép bị bỏ) và 4 điểm nên
   sửa ⇒ làn bản quyền đọc `pulls/{n}/files` (đúng nguồn của cổng: `filename` + `previous_filename` + `patch`), tệp không có patch ⇒ thoát 3,
   cấu hình đọc ở nhánh đích + nhánh mặc định (chỉ 404 mới về mặc định, lỗi khác ⇒ trượt), kiểm lại head SHA ngay trước Approve, check
   trùng tên cổng ⇒ trượt, chờ lượt cổng có id MỚI.
2. Mẫu `templates/ban-quyen/`: `AGENTS-B1b.md` (đoạn thi hành B.1b mới, cố ý không chứa dấu hiệu bản quyền để PR thay đoạn đó ở repo con
   đi được làn bản quyền), README, ghi chú `ban-quyen.example.json`, câu báo trượt của `bao-ve-ban-quyen.mjs` (chép nguyên văn ở repo con là
   PR chạm chính cổng ⇒ chủ dự án duyệt tay, gom một đợt).
3. XONG `13.43.1` (chủ dự án ủy quyền agent thêm 05/12/2026). Trước đó `[OWNER]` (bộ phân loại auto mode chặn agent sửa mẫu quyền - `[Undermining Oversight]`, 05/12/2026): thêm vào
   `templates/claude-permissions.json` > `autoMode.allow` dòng ở mục 4, rồi `ap-mau-quyen.py --ghi` để cài bản `duyet-pr.py` mới + dòng đó.
4. Chủ dự án tự tay Approve PR bộ quy ước mang ADR này; sau đó phiếu `HD` gửi mọi repo có cổng để thay đoạn B.1b theo `AGENTS-B1b.md`.

## 4. Dòng `autoMode.allow` đề xuất (chủ dự án thêm)

```text
Owner decision 05/12/2026 (tsumind-standards ADR-0023, XD-0009 option B): `python3 ~/.claude/hooks/duyet-pr.py --gop` may approve and merge a machine-account PR whose only red check is the copyright gate `Bảo vệ bản quyền` (copyright-gate lane: --da-ra plus --ra-doc-lap from an independent opus review), then rerun that gate and merge only once it is green. The tool itself refuses (exit 3, left to the owner) any PR touching LICENSE/NOTICE/COPYING/TRADEMARKS/AUTHORS, copyright-marker lines, the gate or its config (`nguoi_duyet`), or donation channels; never --admin, never bypassing rulesets.
```

## 5. Đảo lại

Gỡ làn: trả `kiem_check` về coi `Bảo vệ bản quyền` như check thường (một hàm), xoá dòng `autoMode.allow` mục 4, đổi B.1b về văn bản cũ.
Không cần sửa cổng ở repo con.
