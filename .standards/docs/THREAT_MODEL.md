# Mô hình đe doạ - bộ quy ước `tsumind-standards`

- **Phạm vi**: tài liệu quy ước, script cổng/tiện ích đồng bộ xuống `.standards/` của mọi repo (`scripts/sync-scripts.list`), design token,
  workflow CI của repo này. Không có dịch vụ chạy, không dữ liệu người dùng.
- **Cập nhật**: 03/12/2026 (Phase RQ1, bộ quy ước v13.0.0).

## 1. Tài sản và ranh giới tin cậy

| Tài sản | Vì sao quan trọng |
| --- | --- |
| Script đồng bộ (`check-standards.sh`, `sync-standards.sh`, `ci-cho.sh`, `gh-ra-quet.sh`, `kiem-tai-khoan-may.sh`...) | Chạy trên máy agent và CI của MỌI repo hệ TsuMIND - một script độc là chuỗi cung ứng cho cả hệ |
| `MANIFEST.sha256` + tag `v<X>` | Repo con và rào chắn ADR-0005 (ngoại lệ `.standards/**`) dựa vào nó để biết bản đồng bộ không bị sửa |
| Quy tắc bảo mật (`SECURITY_BASELINE.md`, ADR) | Agent mọi repo làm theo nguyên văn - quy tắc bị nới là lỗ hổng toàn hệ |

Ranh giới: nội dung tệp chỉ vào `main` qua PR (ruleset ADR-0011), CI kiểm (gitleaks ghim sha256, CodeQL, cổng quy ước, test script).

## 2. Đe doạ và biện pháp

| Đe doạ | Biện pháp |
| --- | --- |
| Tài khoản agent bị chiếm đẩy script độc vào `main` | Ruleset: PR + 1 người duyệt khác người push cuối + check bắt buộc, 0 bypass (ADR-0011); tệp `scripts/check-*`/`kiem-*` và workflow là tệp nhạy cảm - chủ dự án tự duyệt (ADR-0005 2.3) |
| Bản đồng bộ ở repo con bị sửa lén | `MANIFEST.sha256` + `check-standards.sh` mục 7 trong CI repo con; ngoại lệ duyệt `.standards/**` chỉ khi MANIFEST trùng byte với tag |
| Script lộ bí mật khi chạy | Script chỉ đếm cảnh báo bí mật (`gh-ra-quet.sh`), không in token; test khẳng định giá trị không xuất hiện trong output |
| Công cụ bên ngoài bị thay (gitleaks) | Binary ghim sha256 (CI: tarball; `gh-ra-quet.sh`: binary) - lệch thì không chạy |
| Tải rồi chạy mã mạng | Không ống `curl | sh/python/node`; phản hồi giữ trong biến rồi phân tích (`ci-cho.sh`) |

## 3. Rủi ro còn lại (chấp nhận, ghi rõ)

1. Tài khoản agent và tài khoản người duyệt cùng ở một máy (ADR-0011 mục 3): máy bị chiếm vẫn đủ hai chữ ký cho tệp thường; tệp nhạy cảm
   (script cổng, workflow) vẫn cần chủ dự án.
2. **Cảnh báo OpenSSF Scorecard về quy trình** (đóng "won't fix" có lý do, xem lại mỗi lần đổi quy ước):
   - *Fuzzing*: repo chỉ có tài liệu, bash và Node xử lý tệp cấu hình của chính repo (không bộ phân tích dữ liệu nhị phân/không tin cậy);
     Scorecard chỉ nhận OSS-Fuzz/ClusterFuzzLite. Test hành vi script nằm trong CI (`scripts/test-*.sh`).
   - *CII-Best-Practices*: hồ sơ OpenSSF Best Practices 17429 (ADR-0012, `docs/certification/openssf-best-practices.md`); cảnh báo
     tự hết khi hồ sơ đạt passing và Scorecard chạy lại.
   - *SAST*: repo CÓ CodeQL dạng workflow (`javascript-typescript`, `actions`) là check bắt buộc; Scorecard tính trên 30 commit gần nhất
     nên commit cũ gộp lúc Actions sự cố (02-03/12/2026) kéo điểm - tự hết khi commit mới đều qua CodeQL. Không dismiss nếu cảnh báo còn
     sau 30 ngày (khi đó là lỗi thật cần sửa).
   - *Code-Review*, *Branch-Protection*: KHÔNG dismiss - sửa bằng ruleset ADR-0011 (thí điểm trên repo này). Rà sâu 08/12/2026 (HD-0061):
     Branch-Protection còn điểm 8 vì (a) 1 người duyệt - tối đa khả thi với một chủ dự án + một tài khoản duyệt (ADR-0005/0011), giữ;
     (b) chưa bật `require_code_owner_review` - việc của phiên điều phối: bật khi tài khoản duyệt thuộc `@tsumind-org/maintainers`
     (nếu không, mọi PR kẹt). Cảnh báo để MỞ tới khi (b) xong; phần (a) là rủi ro chấp nhận.
3. **Pillow GHSA-rr9w-vmjp-9cg9** (mức vừa, công bố 22/12/2026, mọi bản `<= 13.0.0`, chưa có bản vá; rà 23/12/2026): chia/lấy dư trong
   `ImageMath` làm sập tiến trình khi gặp ảnh dựng sẵn. Repo ghim `pillow==13.0.0` ở `assets/brand/tsumind/tools/requirements.txt`, chỉ dùng cho
   `make_masters.py` chạy tay trên ảnh logo của chính mình và không gọi `ImageMath`. Không dismiss: cảnh báo Dependabot và Scorecard
   *Vulnerabilities* để MỞ, nâng ngay khi có bản > 13.0.0.
