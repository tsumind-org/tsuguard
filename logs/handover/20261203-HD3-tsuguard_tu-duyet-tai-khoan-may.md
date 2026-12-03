# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - HD3: tự làm trọn PR của tài khoản trên máy; tài khoản ngoài máy ⇒ báo chủ dự án NGAY (repo `tsuguard`)

- **Mã phiếu**: 20261203-HD3-tsuguard (`HD` - quy tắc dùng chung mọi repo)
- **Từ**: `tsumind-org/tsumind-standards` (phiên `tsudev-standards`) - **Đến**: repo `tsuguard` (`tsuguard`)
- **Thời điểm**: 03/12/2026
- **Trạng thái**: MỞ
- **Ưu tiên / hạn**: cao - áp ngay từ phiên kế; sync bộ quy ước trong 7 ngày (10/12/2026)
- **Chuẩn**: bộ quy ước `13.3.0` - `AGENT_PROTOCOL.md` v2.16.0 mục 6.3.1, ADR-0011 mục 2.2 điểm 5, `GIT_WORKFLOW.md` v2.3.0 mục 4.5
  (trước khi phát hành đọc trên nhánh `hd3-tu-duyet-tai-khoan-may` của tsumind-standards)

## 1. Bối cảnh

Chủ dự án (03/12/2026) ủy quyền MỌI lập trình viên/agent tự deploy/merge/PR/Approve các yêu cầu do chính tài khoản đăng nhập trên máy gửi
lên GitHub, chỉ phê duyệt những yêu cầu đó; yêu cầu từ tài khoản không đăng nhập trên máy ⇒ báo chủ dự án ngay kèm gợi ý xử lý.

## 2. Việc cần làm (chỉ repo này)

- [ ] 1. Áp ngay: PR của máy (`kiem-tai-khoan-may.sh` OK + `kiem-tai-khoan-may.sh --pr <n> --repo <o/r>` thoát 0) ⇒ tự làm trọn đẩy
      nhánh → PR → CI → Approve bằng `nguoi-duyet` (rào chắn ADR-0005 2.2) → gộp → tag/release/deploy theo quy trình repo, không hỏi lại.
      Tệp nhạy cảm (`--tep-nhay-cam` thoát 1) vẫn chờ chủ dự án.
- [ ] 2. PR/deploy/push từ tài khoản ngoài máy (`--pr` thoát 1): không Approve/gộp/deploy; báo NGAY (dòng `⚠️ Ngoài máy:`) + phiếu
      `logs/handover/YYYYMMDD-NM<n>_<repo>-<so>.md` theo mẫu 6.3.1 điểm 5. Rà các PR đang mở của repo một lần theo cách này.
- [ ] 3. `git config user.email` của repo trên máy phải gắn với tài khoản trên máy (commit email lạ ⇒ `--pr` báo ngoài máy).
- [ ] 4. Sync bộ quy ước `13.3.0` khi đã phát hành; `AGENTS.md` repo (mục quy trình gộp, nếu có) trỏ tới 6.3.1.

## 3. Rào chắn

- Không hạ ruleset, không `--admin`/bypass; không dùng tài khoản `cam`/`ngoai-pham-vi`; agent không tự sửa `tai-khoan-may.tsv`.
- Repo khách/ngoài phạm vi TsuMIND (vd. `ubnd*`): chỉ áp khi tài khoản máy có vai trò đúng phạm vi trong danh sách; không ⇒ ghi 👤 STATE.

## 4. Bài học rút ra

- "Tài khoản trên máy" phải đo bằng script, không suy từ tên: nhãn `b4djl1h` là login `tsudev-tsudev` (vai trò `cam`).
- Kiểm cả commit, không chỉ tác giả PR: tài khoản ngoài máy đẩy thêm commit vào PR của agent thì lượt Approve cũ vô nghĩa.

## 6. Tiêu chí xong

- Mục 2 xong, ghi một dòng `logs/STATE.md`; điền mục 7.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**:
- **Ngày**:
