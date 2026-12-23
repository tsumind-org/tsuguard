# Mẫu CI nâng bản kê phiên bản (`versions-raise`)

Chuẩn: [`docs/APP_INTEGRITY.md`](../../docs/APP_INTEGRITY.md) mục 2.1.2-2.1.3, 8.1 (phiếu KN-0050, HD-0211). Gốc đã chạy thật: tsudisk
`release.yml` (job `nang-latest`) + `kenh-phat-hanh.yml` + `raise-latest.mjs`.

| Tệp | Dùng thế nào |
| --- | --- |
| `kenh-phat-hanh.yml` | Chép nguyên vào `.github/workflows/kenh-phat-hanh.yml` (không cần sửa: cấu hình đọc từ `app-integrity.json`) |
| `nang-latest.job.yml` | Dán job vào cuối `release.yml`; đổi `needs` thành job XUẤT BẢN Release và nguồn `VERSION`/`prerelease` |
| `.standards/scripts/nang-ban-ke.py` | Script dùng chung (đồng bộ từ bộ quy ước) - KHÔNG chép vào repo |
| `scripts/dat-versions-env.sh` của bộ quy ước | Phiên điều phối tạo Environment `versions` (`--chi-moi-truong`) và kiểm (`--kiem`); secret do tsumind cấp |

## Các bước cho một repo

1. `app-integrity.json` thêm khối (bỏ `winget`/`scoop` khi `channels` không có kênh đó; `repo` chỉ khi khác repo chạy workflow):

   ```json
   "version_raise": {
     "environment": "versions",
     "workflow": ".github/workflows/kenh-phat-hanh.yml",
     "winget": "tsumind.TsuDisk",
     "scoop": { "manifest": "tsudisk", "asset": "tsudisk_{version}_windows-x64-portable.exe" }
   }
   ```

2. Chép `kenh-phat-hanh.yml`, dán job `nang-latest` vào `release.yml` (job đã gồm bước `--kiem-sau`). Release tạo ở dạng nháp ⇒ `needs`
   là job xuất bản. Thêm bước **cổng đã nối** `nang-ban-ke.py --kiem-da-noi --version "$VERSION"` (env `GH_TOKEN`) TRƯỚC bước ký/xuất bản (`APP_INTEGRITY.md` 8.1, HD-0211) - kể cả workflow chỉ phát hành bản thử nghiệm.
3. Phiên điều phối: `<bộ quy ước>/scripts/dat-versions-env.sh --chi-moi-truong tsumind-org/<repo>` (mã 1 "chưa có secret" là bình thường); rồi gửi phiếu cho website chính
   `tsumind-org/tsumind` (mã sản phẩm, repo, danh sách kênh) để phiên đó cấp bí mật RIÊNG bằng `scripts/bi-mat-nang-ban-ke.sh --dat <sp>
   <repo> <kênh,...>` (HD-0210); cuối cùng `... --kiem tsumind-org/<repo>` ĐẠT. Repo sản phẩm KHÔNG tự nạp bí mật chung.
4. Thử không ghi: `python3 -I .standards/scripts/nang-ban-ke.py --channel tu-dong --version tu-release --dry-run` (cần `GITHUB_REPOSITORY`
   hoặc `version_raise.repo`).
5. `./scripts/check-standards.sh` mục 5e ĐẠT dòng `version_raise` và không còn LƯU Ý luật F/G của cổng cài đặt.

## Ghi nhớ

- `url` gửi máy chủ `MUST` chứa số bản (`releases/tag/v<V>`); `releases/latest` bị từ chối.
- Release xuất bản bằng `GITHUB_TOKEN` không kích hoạt `on: release` ⇒ cần job `nang-latest` trong `release.yml`; `kenh-phat-hanh.yml` lo
  phần bù và kênh đến sau (Scoop, winget).
- Kênh cửa hàng (`play`, `msstore`): script bỏ qua; pipeline của kênh tự xác nhận đã duyệt rồi gọi API nâng.
- Bản thử (HD-0212, máy chủ hỗ trợ từ 15/12/2026): Release pre-release thẻ `vYY.M.DDNN-beta.N` ⇒ script nâng `latest_pre` CHỈ kênh `github`
  (thân `{"latest_pre", "url"}`, không kèm `latest`); kênh khác bị từ chối trước khi gọi máy chủ; `-rc.N` và `-beta.0`/`-beta.01`/`-beta.1000` (đúng VERSIONING.md nhưng
  máy chủ không nhận) bỏ qua mã 0; hậu tố khác là lỗi khuôn. `tu-release` không nâng pre-release có gốc <= bản chính thức mới nhất. Repo chỉ có pre-release: `--version tu-release` chọn pre-release `-beta.N` mới nhất đã xuất bản (thay cho
  "bỏ qua" của LO-0037); `--pre` ép chọn bản thử khi repo đã có bản chính thức. `--kiem-sau` với bản thử kiểm `latest_pre`.
