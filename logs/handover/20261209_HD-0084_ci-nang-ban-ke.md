# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - CI tự nâng bản kê phiên bản (bộ quy ước 13.71.0)

- **Mã phiếu**: HD-0084
- **Từ**: `tsumind-org/tsumind-standards` (phiên điều phối, KN-0050) - **Đến**: `tsumind-org/tsuguard`
- **Thời điểm**: 22:43 09/12/2026
- **Trạng thái**: ĐANG XỬ LÝ (14/12/2026 - Phase PB: PB1-PB5 xong; PB6 job `nang-latest` ⇒ P7; PB7 còn ảnh Windows)
- **Ưu tiên / hạn**: cao - trước bản phát hành kế tiếp; `check-standards.sh` 5e TRƯỢT từ 01/01/2027 khi thiếu `version_raise`
- **Phiếu liên quan**: KN-0050 (tsufiles), HD-0065 (tsumind - token nâng riêng từng sản phẩm), đợt HD-0066..HD-0077 (cổng cài đặt)

## 1. Bối cảnh

`APP_INTEGRITY.md` v2.7.0 mục 2.1.3: quên nâng `latest` bản kê `versions.json` ⇒ bản cũ không bao giờ bị khoá (I2 vô hiệu, không cổng nào báo).
Bộ quy ước 13.71.0 bắt buộc CI tự nâng: Environment riêng `versions` chỉ giữ `TSU_VERSIONS_TOKEN`, script dùng chung
`.standards/scripts/nang-ban-ke.py`, mẫu `.standards/templates/versions-raise/`. URL gửi máy chủ phải chứa số bản (`releases/tag/v<V>`),
`releases/latest` bị máy chủ từ chối.

**Riêng repo này**: Chưa có bước nâng bản kê tự động: làm đủ các mục dưới.

## 2. Việc cụ thể

- [ ] Đồng bộ bộ quy ước lên `13.71.0` (`./scripts/sync-standards.sh`).
- [ ] `app-integrity.json` khai `version_raise` (`environment`, `workflow`, `winget`/`scoop` theo `channels`) - hoặc `{"na": "<lý do>"}` nếu
      không nâng qua CI (vd. chỉ cửa hàng tự quản phiên bản). Mẫu: `.standards/templates/versions-raise/README.md`.
- [ ] Chép `kenh-phat-hanh.yml`; dán job `nang-latest` vào `release.yml` SAU job xuất bản Release (không sau job tạo nháp).
- [ ] Thử: `python3 -I .standards/scripts/nang-ban-ke.py --channel tu-dong --version tu-release --dry-run`.
- [ ] Repo có ruleset thẻ đang bật bảo vệ `v*` (điều kiện cô lập Environment, mục 2.1.3 điểm 1); thiếu ⇒ phiếu `XD` về bộ quy ước.
- [ ] Environment + secret: phiên điều phối đặt bằng `scripts/dat-versions-env.sh` (KHÔNG tự gõ lệnh secret); repo gửi phiếu `XD` về
      bộ quy ước khi sẵn sàng để được đặt, rồi xác nhận `--kiem` ĐẠT.
- [ ] Sau bản phát hành kế: `versions.json` công khai thấy `latest` kênh `github` = bản vừa xuất bản.

## 3. Bằng chứng

- Phiếu gốc: `tsumind-standards` `logs/handover/20261209_KN-0050_tu-nang-ban-ke-phien-ban.md`; PR #366, Release `v13.71.0`.

## 4. Bài học rút ra

- Chuẩn nói "nâng sau khi tải được" mà không nói "ai/bằng gì" ⇒ mỗi repo tự phát minh hoặc quên; thao tác lặp mỗi bản phát hành cần mẫu + cổng.
- Release xuất bản bằng `GITHUB_TOKEN` không kích hoạt `on: release` ⇒ cần job trong chính `release.yml`.

## 6. Tiêu chí xong

- `check-standards.sh` 5e ĐẠT dòng `version_raise`; `dat-versions-env.sh --kiem` ĐẠT; bản phát hành kế tự nâng được `latest`.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**:
- **Ngày**:
- **Ghi chú cho phiên gửi**:
- 14/12/2026 - tsuguard (rà phiếu cũ): Phase PB trong `docs/PLAN.md`: PB1-PB5 xong (PR #55, #57, #60, #61), PB7 mục Website xong (PR #69). Còn ảnh Windows PB7 (👤 màn hình, đổi DPI cần đăng xuất) ⇒ đóng cùng lúc khi PB7 xong.
