# ADR-0001: Cổng "Bảo vệ bản quyền" miễn trừ thay chuỗi theo bảng đổi tên cố định; agent không bao giờ Approve thay chủ dự án

- **Trạng thái**: CHẤP NHẬN; câu "Bác bỏ A" được thay một phần bởi [ADR-0002](0002-agent-tu-merge-pr-cua-may.md) (01/12/2026);
  "agent không bao giờ Approve thay chủ dự án" (tiêu đề, mục 3 điểm 8-9) được thay bởi [ADR-0023](0023-lan-ban-quyen-agent-duyet-co-rao.md)
  (05/12/2026): agent Approve qua `duyet-pr.py` làn bản quyền, trừ giấy phép, dòng bản quyền, chính cổng, kênh ủng hộ
- **Ngày**: 01/12/2026
- **Người quyết định**: chủ dự án (ủy quyền chọn phương án 30/11/2026 ~23:10, phiếu DUY1); phiên điều phối đề xuất
- **Liên quan**: phiếu `logs/handover/20261130-DUY1_*`, ACC1/D-19, D-18, `SECURITY_BASELINE.md` mục 12.4-12.5, `templates/ban-quyen/`

## 1. Bối cảnh

Cổng "Bảo vệ bản quyền" (4 repo: `tsumind`, `homebrew-tap`, `scoop-bucket`, `linux-packages`) đòi tài khoản duyệt
`nguyentrangtinhsu` - tài khoản mà KHÔNG phiên agent nào dùng - Approve mọi PR chạm tệp bảo vệ (giấy phép, NOTICE, workflow,
`CODEOWNERS`, script cài...) hoặc xoá dòng bản quyền. Đợt đổi tên `tsudev` → `tsumind` (D-18, B11) và D-19 sinh hàng chục PR chỉ
thay URL/handle, mỗi PR một lượt duyệt tay. Chủ dự án hỏi: cho agent tự Approve bằng tài khoản duyệt khi PR "của máy này".

- Ràng buộc kỹ thuật: cổng chạy `pull_request_target`, mã + cấu hình lấy từ nhánh gốc, chỉ đọc PR qua API (PR không tự sửa cổng).
- Ràng buộc 0 đồng: chỉ GitHub Actions + API miễn phí.
- Dữ liệu: không có dữ liệu cá nhân; tài sản cần bảo vệ là quyền sở hữu/giấy phép và chuỗi cung ứng (workflow, script cài).

## 2. Các phương án đã cân nhắc

| Phương án | Ưu | Nhược | Chi phí |
| --- | --- | --- | --- |
| A. Agent Approve bằng tài khoản duyệt sau khi "đối chiếu PR là của agent/máy này" | Hết duyệt tay | Tác giả = người duyệt; bước đối chiếu do chính agent chạy; agent bị chèn lệnh / phiên bị chiếm vẫn sinh PR "của máy này" ⇒ cổng thành hình thức. Token tài khoản duyệt nằm trên máy agent | 0 |
| B. Miễn trừ TẤT ĐỊNH trong CI: dòng thêm = dòng xoá sau khi áp bảng cặp chuỗi cố định (bảng ở nhánh gốc) + hàng đợi phê duyệt + tách tài khoản duyệt khỏi máy | Giảm gần hết lượt duyệt của đợt đổi tên; quyết định do máy chủ CI, không do agent; mọi khác biệt khác vẫn đòi duyệt | Cổng phức tạp hơn (thêm test); bảng sai thì miễn trừ sai (bảng tự được bảo vệ) | 0 |
| C. Bypass ruleset cho tài khoản agent | Đơn giản | Mất hẳn cổng cho mọi thay đổi | 0 |
| D. Không làm gì | Không rủi ro mới | Chủ dự án duyệt tay hàng chục PR máy móc ⇒ dễ duyệt "mù" | 0 |

## 3. Quyết định

Chọn phương án **B**. Bác bỏ A và C (làm yếu lớp bảo vệ - `SECURITY_BASELINE.md` mục 12.4).

1. `config/ban-quyen.json` thêm `doi_ten_duoc_phep`: mảng cặp `[cũ, mới]` chuỗi nguyên văn (>= 4 ký tự), một chiều (chuỗi "mới"
   không là chuỗi "cũ" của cặp khác), không regexp/ký tự đại diện. Sai khuôn ⇒ cổng lỗi (thoát 2), không âm thầm cho qua.
2. Áp bảng một lượt trái → phải, khớp dài nhất, không áp lại lên phần vừa thay (không dây chuyền).
3. Dòng bản quyền bị xoá ở tệp thường: được miễn khi CÙNG hunk có một dòng thêm bằng đúng từng ký tự với dòng xoá đã áp bảng và
   khác dòng xoá; mỗi dòng thêm dùng một lần.
4. Tệp bảo vệ: miễn khi `status = modified`, có patch, và MỌI khối đổi có số dòng xoá = số dòng thêm, dòng thêm thứ k = dòng xoá
   thứ k đã áp bảng (đúng thứ tự - đảo dòng `CODEOWNERS` đổi nghĩa), mỗi dòng đổi thật, không đổi ký tự cuối tệp.
5. Không bao giờ miễn: `LICENSE*`, `NOTICE*`, `COPYING*`, `TRADEMARKS*`, `scripts/bao-ve-ban-quyen*`, `config/ban-quyen.json`,
   `.github/workflows/bao-ve-ban-quyen*`, tệp thêm/xoá/đổi tên, tệp không có patch. Trang API quá 3000 tệp ⇒ lỗi, không kết luận.
6. Vá lỗ cũ: dòng xoá bắt đầu bằng `--` (chú thích SQL/Lua `-- Copyright`) trước đây bị bỏ qua như tiêu đề diff.
7. Bản chuẩn ở `templates/ban-quyen/` (đồng bộ qua `sync-standards.sh`); `check-standards.sh` mục 5d cảnh báo repo lệch bản chuẩn.
   Nâng cổng ở mỗi repo là PR riêng chủ dự án duyệt MỘT lần.
8. Hàng đợi: `scripts/hang-doi-phe-duyet.mjs` (chỉ đọc) gom PR cần duyệt; agent chỉ báo, không Approve (`AGENT_PROTOCOL.md` mục 6.2).
9. Tài khoản trong `nguoi_duyet` không đăng nhập ở `gh`/git/trình duyệt agent điều khiển (`SECURITY_BASELINE.md` mục 12.5).

## 4. Hệ quả

**Tích cực:** đo lại trên PR thật với bảng mẫu: `tsumind#431` và `tsumind-standards#112` (đổi `CODEOWNERS`) tự đạt; PR B11 đã tách
NOTICE vẫn đạt; mọi trường hợp âm trong phiếu DUY1 đều vẫn đòi duyệt (25 test). Chủ dự án chỉ duyệt thay đổi có ý nghĩa.

**Tiêu cực và chi phí phải trả:** thêm ~150 dòng logic trong cổng (phải giữ test); `uses: tsudev-org/` trong bảng mẫu cho phép đổi
owner action dùng chung - chỉ an toàn vì `tsumind-org` là CHÍNH org đổi tên (D-18) và `@sha` không đổi.

**Việc phát sinh cần làm:**
- [ ] [OWNER] duyệt PR `v10.9.0`, rồi PR nâng cổng ở `tsumind`, `homebrew-tap`, `scoop-bucket`, `linux-packages` (phiếu DUY1R)
- [ ] [OWNER] github.com (đăng nhập `nguyentrangtinhsu`) → Settings → Applications → Authorized OAuth Apps → GitHub CLI → Revoke
- [ ] `tsumind`: thêm `tsumind-tsudev` vào `OWNER_LOGINS`/`NOI_BO` (phiếu DUY1R)

## 5. Đường lùi

Dấu hiệu sai: log cổng mục "Miễn trừ đổi tên theo bảng" liệt kê dòng không phải đổi tên thuần; hàng đợi bỏ sót PR. Quay lại: xoá
khoá `doi_ten_duoc_phep` khỏi `config/ban-quyen.json` (PR, chủ dự án duyệt) - cổng trở về hành vi cũ ngay, không cần đổi mã.
