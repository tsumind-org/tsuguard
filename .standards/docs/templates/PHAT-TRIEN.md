# Hướng dẫn phát triển - <Tên sản phẩm>

> Mẫu bộ quy ước (`TESTING_QUALITY.md` mục 9, ADR-0009 mục 2.2.1). Chép vào `docs/vi/PHAT-TRIEN.md` của repo có bản Windows, xoá dòng
> stack không dùng, điền chỗ `<...>`.

## 1. Target phát hành

- Windows: **`x64`** (một target). Máy Windows 11 ARM chạy bản x64 qua lớp giả lập Prism.
- Ngoại lệ ARM64: **không có** | `(a|b|c) <mô tả> - docs/adr/NNNN-<tên>.md` (khai cùng dòng trong `docs/ARCHITECTURE.md`).
- Đánh đổi đã chấp nhận khi chọn x64 (nếu có, vd. menu chuột phải Explorer trên máy ARM): `<...>`.

## 2. Vòng lặp nhanh (Debug, tiến trình x64)

| Stack | Lệnh |
| --- | --- |
| .NET | `dotnet build -c Debug` (không `-r`) rồi `& "C:\Program Files\dotnet\x64\dotnet.exe" <đường dẫn>\<app>.dll` |
| Rust / Tauri | `cargo tauri dev --target x86_64-pc-windows-msvc` (máy x64: bỏ `--target`) |
| Flutter | `flutter run -d windows`; trước phát hành chạy thử gói x64 do CI dựng |

Test: `<lệnh test>`. Cổng quy ước: `./scripts/check-standards.sh`.

## 3. Chạy tay kiến trúc phụ

CI chỉ dựng ARM64 khi chạy tay (`workflow_dispatch`, mặc định tắt):

```bash
gh workflow run ci.yml -f arm64=true
```

Workflow của nền tảng đã dừng (macOS/iOS/Linux) đã xoá; khôi phục khi chủ dự án ấn định lịch: `git show <commit>:<đường dẫn>` (ADR `<NNNN>`).

## 4. Độ chính xác (sản phẩm có chuyển đổi/xuất định dạng)

Bộ so sánh trước/sau: `<lệnh>` trên mẫu `<thư mục mẫu>`. Chạy trước khi gộp mọi thay đổi build/gói/thư viện; kết quả đổi ⇒ không gộp
(`TESTING_QUALITY.md` mục 10).
