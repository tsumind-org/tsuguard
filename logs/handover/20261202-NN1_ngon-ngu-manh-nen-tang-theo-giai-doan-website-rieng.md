# PHIẾU - NN1: ngôn ngữ mạnh, nền tảng theo giai đoạn, website sản phẩm riêng (bộ quy ước v11.0.0 + v11.1.0)

- **Mã phiếu**: 20261202-NN1 - **Từ**: phiên điều phối (tsumind-standards) - **Đến**: phiên repo `tsuguard`
- **Trạng thái**: ĐÓNG 02/12/2026 (khai báo xong; phần thiếu thành Phase PN, PW) - **Gốc**: chủ dự án yêu cầu 02/12/2026; bộ quy ước phiếu `20261202-NN1`, `20261202-PH1`
- **Ưu tiên**: thường - làm sau việc đang dở; khai báo (mục 2) là PR nhỏ, phần thiếu thành Phase riêng trong `docs/PLAN.md`

## 1. Đồng bộ

`./scripts/sync-standards.sh --ref v11.1.0` (hai lượt), đọc CHANGELOG mục 11.0.0 + 11.1.0 ("Hướng dẫn nâng cấp").
Áp ngay (đã có trong `~/.claude/CLAUDE.md`): `AGENT_PROTOCOL.md` 4.3.1 ngưỡng ngữ cảnh 60/75/85% ⇒ bàn giao rồi dừng; 7.1 phối hợp giữa phiên.

## 2. Việc

### 2.1. Ngôn ngữ mạnh + kiến trúc bảo mật, nền tảng theo giai đoạn (`LANGUAGE_SELECTION.md` v3.0.0 mục 5.2, 5.3)

- `docs/ARCHITECTURE.md` (tạo nếu chưa có) thêm mục **"Nền tảng theo giai đoạn"**: loại sản phẩm, GĐ1/GĐ2/GĐ3 theo bảng 5.3, GĐ hiện tại,
  nền tảng ĐÃ phát hành (giữ nguyên, không gỡ - điểm 4), cổng sang GĐ kế (điểm 2). Đảo thứ tự ⇒ ghi lý do + AKB `decision` (điểm 6).
- `AGENTS.md` mục B.1: 2 dòng mới (theo `templates/AGENTS.downstream.md`): "Nền tảng theo giai đoạn", "Website sản phẩm".
- Đối chiếu 6 quy tắc mục 5.2 (`strict`, mã đọc dữ liệu không tin cậy an toàn bộ nhớ + fuzz, Rust `forbid(unsafe_code)` ở lõi,
  cảnh báo = lỗi trong CI, `docs/THREAT_MODEL.md`, định dạng/giao thức mới mang phiên bản + tên thuật toán). Khoảng trống ⇒ Phase trong
  `docs/PLAN.md`; bật cảnh báo = lỗi ở **PR riêng** sau khi sửa hết cảnh báo. KHÔNG viết lại stack đang chạy (mục 8 điểm 5).
- CI: không gỡ job/`ios/` đã có; không thêm job cho nền tảng chưa tới giai đoạn (điểm 3).

### 2.2. Website sản phẩm (`PRODUCT_POLICY.md` mục 5.1)

- Khai trong `docs/ARCHITECTURE.md` mục **"Website sản phẩm"**: host (`<ten>.tsumind.com`), kiểu hero (ảnh lớn / thiết bị đặt nghiêng /
  bản chạy thử tương tác / video nền...), thứ tự khối, điểm nhấn riêng. Website `MUST` khác sản phẩm khác ít nhất ở kiểu hero **và** bố cục
  khối tính năng - không sao chép trang của sản phẩm khác rồi đổi chữ.
- Đối chiếu khối bắt buộc (mục 5.1 điểm 4: hero có hình, tính năng, nền tảng + tải về ghi rõ giai đoạn, bảo mật và quyền riêng tư, câu hỏi
  thường gặp, nhật ký phiên bản, `/privacy`, `/terms`, khối hệ sinh thái) và kỹ thuật (điểm 5: ngân sách tốc độ, CSP/HSTS, SEO, JSON-LD).
  Thiếu ⇒ ghi thành Phase trong `docs/PLAN.md` (không làm vội trong PR khai báo).
- Chưa có website ⇒ Phase dựng website ở `docs/PLAN.md` (Astro tĩnh trên Cloudflare Pages, token theo ADR-0003).

## 3. Ranh giới

- Chỉ sửa repo này; giữ khoá ký/updater, định danh app (đổi định danh ⇒ bẫy thư mục dữ liệu `TSUMIND_MIGRATION.md` 0.5.1), tên cũ được bảo vệ.
- Việc chạm repo khác ⇒ phiếu ở repo đó + nhắn phiên giữ nó (`AGENT_PROTOCOL.md` 7.1). Cái hay có tác động toàn hệ ⇒ phiếu cho bộ quy ước.

## 7. Kết quả (phiên repo điền)

- GĐ hiện tại / GĐ1-2-3: trước GĐ1 (chưa phát hành). GĐ1 Windows (+ CLI/daemon Linux/WSL) → GĐ2 Linux (khay) → GĐ3 macOS.
  Không đảo thứ tự: khay Linux/WSLg ở P4a chỉ là dev cục bộ do ADR-0002; bản phát hành đầu là Windows. Cổng sang GĐ kế ghi ở
  `docs/ARCHITECTURE.md` mục 6. Đồng bộ v11.1.0 hai lượt, `check-standards.sh` đạt.
- Website (host, kiểu hero, thứ tự khối): `guard.tsumind.com`; hero = bản chạy thử tương tác (terminal mô phỏng `git push`
  bị chặn); tính năng = dòng thời gian vòng đời một secret (không lưới thẻ); thứ tự: hero → dòng thời gian → không gửi gì ra
  khỏi máy → nền tảng + tải về theo GĐ → FAQ → nhật ký phiên bản → hệ sinh thái → pháp lý. Chưa dựng ⇒ Phase PW (chặng 2).
- Khoảng trống 5.2 → Phase: Phase PN - định dạng lịch sử/khoá/IPC/`[[allow]]` chưa mang phiên bản + tên thuật toán; fuzz
  thiếu cho IPC, dòng lịch sử, cấu hình repo; CI cảnh báo = lỗi dồn vào P-1b (chưa có CI vì ADR-0002); SBOM dồn vào P7.
- PR: không có - repo chưa có remote (ADR-0002); commit cục bộ trên `main` (xem `git log` "chore(nn1)").
