# spikes/ - mã thử nghiệm Phase P0b (KHÔNG phải mã sản phẩm)

Mỗi thư mục là một crate/script độc lập (`[workspace]` riêng), không thuộc workspace chính, không phát hành.
Kết luận + số đo nằm trong ADR tương ứng. Dữ liệu thử là **giả**, sinh tại chỗ; không commit bộ dữ liệu.

| Spike | ADR | Chạy lại |
| --- | --- | --- |
| `p0-1-toast/` WSL → toast Windows, stdin JSON đã che | `docs/adr/0003-cau-noi-wsl-toast-windows.md` | `cd p0-1-toast && cargo run --release -- 5` (hiện toast thật) |
| `p0-2-engine/` engine B vs kingfisher vs gitleaks | `docs/adr/0004-engine-phat-hien.md` | xem `p0-2-engine/README.md` |
| `p0-3-git-hooks/` hook `[hook]` của Git ≥ 2.54 + husky/lefthook | `docs/adr/0005-hook-git-khai-bao-qua-config.md` | `p0-3-git-hooks/run.sh <git> <thư-mục-tạm> husky\|lefthook [lệnh-hook]` |
