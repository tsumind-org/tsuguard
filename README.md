# Tsu Guard

[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/18734/badge)](https://www.bestpractices.dev/projects/18734)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/tsumind-org/tsuguard/badge)](https://scorecard.dev/viewer/?uri=github.com/tsumind-org/tsuguard)

Phần mềm chạy ngầm trên Windows (kể cả WSL): báo ngay khi secret sắp rời máy (commit, push, publish,
prompt gửi agent AI, tệp không bị gitignore). Mọi xử lý diễn ra trên máy, không gửi dữ liệu đi đâu.

> Bản mới nhất cho Windows (kèm phần chạy trong WSL): tải tại <https://guard.tsumind.com/#tai-ve>.
> Kiểm nguồn gốc tệp: `gh attestation verify <tệp> -R tsumind-org/tsuguard`.

```bash
cargo run -q -p tsuguard -- posture          # quét dấu hiệu mã độc đã biết (Windows/WSL, chỉ đọc), ghi lịch sử
cargo run -q -p tsuguard -- history          # xem lịch sử phát hiện
cargo run -q -p tsuguard -- history --verify # kiểm lịch sử có bị sửa trộm không (chuỗi băm + HMAC + mốc neo)
cargo run -q -p tsuguard -- daemon           # daemon: theo dõi tệp (S4) + tư thế máy định kỳ (S8) + thông báo
cargo run -q -p tsuguard -- agent status     # hỏi daemon đang chạy; `agent alerts`, `agent test-notify`
```

- Kế hoạch: [`docs/PLAN.md`](docs/PLAN.md)
- Kiến trúc: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- Mô hình mối đe doạ: [`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md)
- Quyết định: [`docs/adr/`](docs/adr/)

Một sản phẩm của hệ sinh thái [TsuMIND](https://tsumind.com).

## Giấy phép

Copyright (c) 2026 TsuMIND. Phát hành theo `AGPL-3.0-only`: xem [`LICENSE`](LICENSE) và [`NOTICE`](NOTICE). Tên và logo TsuMIND, Tsu Guard
không nằm trong giấy phép này.
