# Văn bản chuẩn đoạn "Cơ chế thi hành" của mục B.1b trong `AGENTS.md` repo con (ADR-0023 + ADR-0024, bộ quy ước 13.46.0)

Repo con có mục B.1b (bản quyền, giấy phép, nhãn hiệu) THAY đoạn bắt đầu bằng "Cơ chế thi hành KHÔNG dựa vào việc agent tự giác" bằng
khối dưới. Chỉ thay đoạn đó: KHÔNG sửa các dòng liệt kê phía trên (chúng chứa dấu hiệu bản quyền nên cổng đòi chủ dự án duyệt, và nội
dung được bảo vệ không đổi). Giữ nguyên tên team riêng của repo nếu khác.

```markdown
Cơ chế thi hành KHÔNG dựa vào việc agent tự giác: check bắt buộc `Bảo vệ bản quyền` chặn merge mọi PR chạm các thứ trên
cho tới khi tài khoản trong `nguoi_duyet` (`nguyentrangtinhsu`, team `tsumind-org/maintainers`) PHÊ DUYỆT trên đúng commit đầu PR.
Từ ADR-0023 + ADR-0024 của bộ quy ước (chủ dự án chốt 05/12/2026, phiếu XD-0009, XD-0013) agent được Approve lượt đó CHỈ qua
`python3 ~/.claude/hooks/duyet-pr.py --da-ra ... --ra-doc-lap ...` (làn bản quyền + làn C): PR của tài khoản agent trên máy (hoặc PR
Dependabot chỉ gồm commit của bot), mọi check khác xanh, rà độc lập bằng subagent opus, nhận xét PR ghi lý do và liệt kê phần chủ quyền
bị chạm; công cụ tự chạy lại cổng và chỉ gộp khi cổng xanh. Áp cho cả tệp giấy phép, ghi công, nhãn hiệu, dòng có dấu hiệu bảo vệ,
chính cổng (`scripts/bao-ve-ban-quyen.mjs`, `config/ban-quyen.json`, workflow cổng) và kênh ủng hộ. Đổi LOẠI giấy phép, chủ sở hữu
hay `nguoi_duyet` là lựa chọn của chủ dự án: hỏi trước khi mở PR.
`MUST NOT` Approve bằng lệnh `gh` trần, thêm tài khoản agent vào `nguoi_duyet`/team người duyệt, tắt check, `--admin` hay vượt ruleset.
```

Lưu ý: từ ADR-0024 PR thay đoạn này đi làn C như mọi PR chạm phần chủ quyền (không còn thoát 3); vẫn cần `--da-ra` + `--ra-doc-lap`.
