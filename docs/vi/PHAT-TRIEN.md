# Hướng dẫn phát triển - Tsu Guard

> Theo mẫu bộ quy ước `docs/templates/PHAT-TRIEN.md` (`TESTING_QUALITY.md` v2.1.0 mục 9, ADR-0009 mục 2.2.1, phiếu
> `20261203-KN5R`). Chặn đầu ADR-0010 vẫn áp dụng: mọi lệnh dưới đây chỉ dựng bản **debug** để kiểm thử, không ký, không phân phối.

## 1. Target phát hành

- Windows: **`x64`** (một target, `x86_64-pc-windows-msvc`). Máy Windows 11 ARM chạy bản x64 qua lớp giả lập Prism.
- Ngoại lệ ARM64: **không có**. Tsu Guard không có driver (a), không nạp DLL vào tiến trình khác (b: hook Git/Claude Code và khay
  đều gọi `tsuguard.exe` thành tiến trình riêng), không có tải nặng liên tục (c: quét theo sự kiện; ngưỡng hook p95 ≤ 300 ms ở ADR-0004 mục 6).
- Đánh đổi đã chấp nhận khi chọn x64: **phần chạy trong WSL** (ADR-0011) là ELF `x86_64-unknown-linux-musl`. Trên máy Windows 11 ARM,
  bản WSL là distro `aarch64` và Prism không giả lập bên trong WSL ⇒ `tsuguard.exe wsl install` không dùng được ở đó (cổng Git, hook
  Claude Code trong WSL không có). Phần Windows gốc (khay, CLI, S7) vẫn chạy. `wsl install|sync` kiểm `uname -m` của từng bản WSL
  với kiến trúc đọc từ header ELF trong gói, lệch ⇒ bỏ qua bản đó, báo rõ "chưa hỗ trợ aarch64" thay vì lỗi `Exec format error` (03/12/2026). Thêm ELF `aarch64` chỉ khi có người dùng
  thật cần, qua ADR repo + chủ dự án duyệt.

## 2. Vòng lặp nhanh (Debug, tiến trình x64)

Mã nằm trong WSL (`~/projects/tsumind-org/tsuguard`); bản Windows dựng chéo từ WSL bằng `cargo-xwin` (ghim `0.24.2`), không dựng trên ổ NTFS.

| Việc | Lệnh |
| --- | --- |
| Test + lint (Linux/WSL, nhanh nhất) | `cargo test --workspace` · `cargo clippy --all-targets -- -D warnings` |
| Test trên Windows gốc (x64) | `scripts/test-windows.sh` (mọi bộ) · `scripts/test-windows.sh gate shell` (chỉ vài bộ) |
| Khay Tauri bản dev cho Windows (x64) | `scripts/tray-windows-dev.sh build` · `install [--startup]` · `uninstall` |
| CLI Windows chạy thử | `cargo xwin build -p tsuguard --target x86_64-pc-windows-msvc` rồi chạy `target/x86_64-pc-windows-msvc/debug/tsuguard.exe` qua interop |
| Chạy thật (chỉ đọc) | `cargo run -q -p tsuguard -- posture` |

Cần: target rustup `x86_64-pc-windows-msvc`, `cargo install cargo-xwin --version 0.24.2 --locked`, LLVM (`clang-cl`, `llvm-lib`),
Git for Windows ≥ 2.54 (bộ test `gate`), WebView2 (có sẵn trên Windows 11). Máy Windows x64 thuần (không WSL) có thể dùng
`cargo tauri dev` trong `apps/tray` (bỏ `--target`).

Cổng quy ước: `./scripts/check-standards.sh`. Kiểm tạp chất phụ thuộc: `cargo machete && cargo audit`.

## 3. Chạy tay kiến trúc phụ

**Không áp dụng**: không có job ARM64 (không target ARM64). CI (`.github/workflows/ci.yml`) có job Linux và job Windows `windows-2025`
x64; job Windows chỉ chạy khi PR chạm mã Rust/khay/CI, khi push `main`, hoặc chạy tay `gh workflow run ci.yml`. Không có workflow
macOS/iOS/Linux đóng gói nào để xoá (cổng 5g).

## 4. Độ chính xác (sản phẩm có chuyển đổi/xuất định dạng)

**Không áp dụng** (`TESTING_QUALITY.md` mục 10): Tsu Guard chỉ quét và phát hiện, không chuyển đổi hay xuất định dạng tệp. Độ chính
xác phát hiện được giữ bằng bộ hồi quy `crates/tsuguard-core/tests/regression.rs`, `crates/tsuguard-agent/tests/regression_*.rs` + ngưỡng ADR-0004 mục 6 (chạy trong `cargo test --workspace`).
