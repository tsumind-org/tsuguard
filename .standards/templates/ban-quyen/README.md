# Cổng "Bảo vệ bản quyền" - bản chuẩn

Bản chuẩn dùng chung cho mọi repo có cổng bản quyền (ADR-0001 `docs/adr/0001-cong-ban-quyen-mien-tru-doi-ten.md`).

| Tệp ở đây | Chép vào repo con | Ghi chú |
|---|---|---|
| `bao-ve-ban-quyen.mjs` | `scripts/bao-ve-ban-quyen.mjs` | Nguyên văn - `check-standards.sh` mục 5d cảnh báo khi lệch |
| `bao-ve-ban-quyen.test.mjs` | `scripts/bao-ve-ban-quyen.test.mjs` | Nguyên văn, cấu hình mẫu nằm trong test |
| `bao-ve-ban-quyen.yml` | `.github/workflows/bao-ve-ban-quyen.yml` | `pull_request_target`, check BẮT BUỘC của ruleset `main` |
| `bao-ve-ban-quyen-tu-kiem.yml` | `.github/workflows/bao-ve-ban-quyen-tu-kiem.yml` | `node --test` khi PR sửa cổng |
| `ban-quyen.example.json` | `config/ban-quyen.json` | Riêng từng repo: `duong_dan_bao_ve` thêm logo, script cài, kênh ủng hộ... |

Cài/nâng (PR riêng, chủ dự án duyệt MỘT lần - đúng thiết kế, cổng tự bảo vệ):

```bash
cp .standards/templates/ban-quyen/bao-ve-ban-quyen.mjs .standards/templates/ban-quyen/bao-ve-ban-quyen.test.mjs scripts/
cp .standards/templates/ban-quyen/bao-ve-ban-quyen{,-tu-kiem}.yml .github/workflows/
# config/ban-quyen.json: thêm khoá "doi_ten_duoc_phep" theo ban-quyen.example.json (giữ nguyên các khoá riêng của repo)
node --test scripts/bao-ve-ban-quyen.test.mjs
```

Miễn trừ chỉ áp khi mỗi dòng bị xoá được thay bằng dòng thêm **bằng đúng từng ký tự** sau khi áp bảng
`doi_ten_duoc_phep`. Không bao giờ miễn trừ: `LICENSE*`, `NOTICE*`, `COPYING*`, `TRADEMARKS*`, chính cổng, cấu hình cổng,
workflow cổng, tệp thêm/xoá/đổi tên, tệp không có patch.

**Ai Approve** (ADR-0023 + ADR-0024, thay câu "agent không bao giờ Approve" của ADR-0001): agent Approve thay chủ dự án CHỈ qua
`duyet-pr.py` làn bản quyền (PR của máy hoặc Dependabot chỉ gồm commit của bot, check khác xanh, `--da-ra` + `--ra-doc-lap` opus; công
cụ tự chạy lại cổng, gộp khi cổng xanh). Từ ADR-0024 PR chạm giấy phép/NOTICE/nhãn hiệu, dòng có dấu hiệu bản quyền, chính cổng/cấu
hình cổng/workflow cổng hoặc kênh ủng hộ cũng đi làn này (không còn thoát 3); công cụ liệt kê phần chủ quyền trong nhận xét Approve. Văn bản đoạn thi hành B.1b cho `AGENTS.md` repo
con: [`AGENTS-B1b.md`](AGENTS-B1b.md).
