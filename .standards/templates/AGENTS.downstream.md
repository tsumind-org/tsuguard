# AGENTS.md - <tên-repo>

> **ĐỌC FILE NÀY ĐẦU TIÊN trong mọi phiên làm việc mới.**

## Phần A - Quy ước chung của hệ sinh thái (KHÔNG SỬA Ở ĐÂY)

Toàn bộ quy ước chung nằm trong bản sao chỉ-đọc tại
[`.standards/AGENTS.md`](.standards/AGENTS.md). `MUST` đọc file đó trước.

Bản quy ước repo này đang dùng: xem [`.standards-version`](.standards-version).

| Cần gì | Đọc file nào |
| --- | --- |
| Điểm vào, nguyên tắc chung | `.standards/AGENTS.md` |
| **Tên TsuMIND + tên miền `https://tsumind.com` (ưu tiên, `MUST`)** | `.standards/docs/NAMING_CONVENTION.md` mục 21 |
| Quy trình phiên, khóa file, bàn giao | `.standards/docs/AGENT_PROTOCOL.md` |
| Tiếng Việt khi trao đổi, phiếu trao đổi liên dự án (WEB/KN/XD/HD/LO) | `.standards/docs/AGENT_PROTOCOL.md` mục 6.4, 7.2 |
| Bảo mật bắt buộc | `.standards/docs/SECURITY_BASELINE.md` |
| Token nền tảng, deploy production (tầng 0-3) | `.standards/docs/SECURITY_BASELINE.md` mục 12.6, `.standards/docs/adr/0003-*.md` |
| Quy tắc `.gitignore` | `.standards/docs/GITIGNORE_POLICY.md` |
| Nhánh, commit, PR, phát hành | `.standards/docs/GIT_WORKFLOW.md` |
| Đường mạng của sản phẩm (không tài khoản) | `.standards/docs/adr/0008-du-lieu-tuyet-doi-o-thiet-bi.md` |
| Giao diện và token | `.standards/docs/DESIGN_SYSTEM.md` |
| **Hỏi chủ dự án chọn giao diện**: một tệp HTML chứa mọi mẫu, Downloads + tự mở trình duyệt | `.standards/docs/AGENT_PROTOCOL.md` mục 6.5 điểm 4a, `.standards/scripts/mau-giao-dien.sh` |
| Bảng bản ghi, bộ chọn số bản ghi | `.standards/docs/DATA_TABLE.md` |
| Logo, favicon, icon ứng dụng | `.standards/docs/BRAND_ASSETS.md` |
| tsumind.com, ảnh đại diện, trang hồ sơ | `.standards/docs/ECOSYSTEM_IDENTITY.md` |
| Cấu trúc thư mục | `.standards/docs/PROJECT_STRUCTURE.md` |
| Chọn ngôn ngữ, framework | `.standards/docs/LANGUAGE_SELECTION.md` |
| Hạ tầng 0 đồng | `.standards/docs/FREE_TIER_STACK.md` |
| Trình soạn thảo nội dung | `.standards/docs/RICH_TEXT_EDITOR.md` |
| Tìm kiếm và lọc tiếng Việt | `.standards/docs/SEARCH_AND_FILTER.md` |
| Kiểm thử và chất lượng mã | `.standards/docs/TESTING_QUALITY.md` |
| Khả năng truy cập | `.standards/docs/ACCESSIBILITY.md` |

`MUST` trao đổi với chủ dự án bằng tiếng Việt (mục 6.4) và gửi phiếu trao đổi liên dự án khi có sự kiện ở bảng mục 7.2 -
website sản phẩm thay đổi ⇒ phiếu `WEB` cho website chính `tsumind-org/tsumind`.

`MUST NOT` sửa bất kỳ file nào trong `.standards/`. Cần đổi quy ước thì mở đề
xuất tại repo `tsumind-standards` theo `.standards/docs/SYNC.md` mục 1.

## Phần B - Riêng của repo này

> Phần này KHÔNG thuộc bộ quy ước chung. Điền theo thực tế của repo.

### B.1. Repo này là gì

- **Loại**: <website | app di động | phần mềm desktop | thư viện | dịch vụ>
- **Stack**: <ghi ngắn, chi tiết ở `docs/ARCHITECTURE.md`; ngôn ngữ mạnh theo `LANGUAGE_SELECTION.md` 5.2>
- **Thứ tự nền tảng** (ADR-0009, `LANGUAGE_SELECTION.md` 5.3): Website → Windows (`.exe` + winget/Scoop) → Android; Linux/macOS/iOS
  <dừng - chưa có lịch | Lịch nền tảng (ADR-0009): <nền tảng> từ DD/MM/YYYY>; đang ở <Website | Windows | Android>
- **Đường mạng** (ADR-0008): chỉ E1-E5, khai ở `network-egress.json`; không tài khoản/telemetry/báo lỗi qua mạng
- **Website sản phẩm** (`PRODUCT_POLICY.md` 5.1): <`<ten>.tsumind.com` | không áp dụng (thư viện/hạ tầng)>; bố cục khai ở `docs/ARCHITECTURE.md`
- **Mức phân loại dữ liệu cao nhất**: <D0 | D1 | D2 | D3>
- **Người liên hệ khi có sự cố**: <tên>
- **Token nền tảng** (`SECURITY_BASELINE.md` 12.6): <tầng 0: workflow deploy CI + Environment `production` | tầng 1: `~/.config/tsumind/<nen-tang>-<tai-khoan>-<nhom-quyen>.env` | tầng 2: `<repo>-<nền tảng>.env` + lý do>; `account_id`/`project_ref` ghim ở <tệp cấu hình>

### B.2. Chạy trong 5 phút

```bash
# <lệnh cài đặt>
# <lệnh chạy môi trường phát triển>
# <lệnh chạy test>
```

### B.3. Ranh giới sở hữu file

Ai hoặc agent nào được sửa vùng nào. Giúp chia việc song song mà không giẫm chân.

| Vùng | Chủ sở hữu |
| --- | --- |
| `src/features/<...>` | |
| `src/services/<...>` | |

### B.4. Điểm lệch chuẩn đã biết

> Mỗi dòng `MUST` có lý do và kế hoạch xử lý. Không có kế hoạch thì không phải
> điểm lệch, mà là nợ chưa ghi nhận.

| Lệch ở đâu | Vì sao | Kế hoạch |
| --- | --- | --- |
| | | |

### B.5. Việc riêng của repo cần biết trước khi sửa

-
