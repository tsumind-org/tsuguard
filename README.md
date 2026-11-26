# Tsu Guard

Phần mềm chạy ngầm trên Windows, Linux, macOS (kể cả WSL): báo ngay khi secret sắp rời máy (commit, push, publish,
prompt gửi agent AI, tệp không bị gitignore). Mọi xử lý diễn ra trên máy, không gửi dữ liệu đi đâu.

> Trạng thái: đang phát triển, chưa có bản phát hành.

```bash
cargo run -q -p tsuguard -- posture          # quét dấu hiệu mã độc đã biết (Windows/WSL, chỉ đọc), ghi lịch sử
cargo run -q -p tsuguard -- history          # xem lịch sử phát hiện
cargo run -q -p tsuguard -- history --verify # kiểm lịch sử có bị sửa trộm không
```

- Kế hoạch: [`docs/PLAN.md`](docs/PLAN.md)
- Kiến trúc: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- Mô hình mối đe doạ: [`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md)
- Quyết định: [`docs/adr/`](docs/adr/)

Một sản phẩm của hệ sinh thái [TsuDEV](https://tsudev.com).
