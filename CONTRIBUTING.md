# Đóng góp cho Tsu Guard

## Báo lỗi, đề xuất

- Lỗi: mở Issue theo mẫu **Báo lỗi**, ghi phiên bản, hệ điều hành, bước tái hiện, mong đợi và thực tế. Tiếng Việt hoặc tiếng Anh.
- Tính năng: mẫu **Đề xuất**.
- Lỗ hổng bảo mật: KHÔNG mở Issue, làm theo [`SECURITY.md`](SECURITY.md).
- Không gửi bí mật thật. Hãy che bớt trước khi dán log.

## Gửi mã

**Hỏi trước khi viết mã.** Mã của người ngoài TsuMIND chỉ được gộp khi đã có thoả thuận bằng văn bản cho TsuMIND cấp lại giấy phép phần mã
đó. Hãy mở Issue **Đề xuất** trước để thống nhất.

1. Tách nhánh từ `main`, commit dạng `type(scope): mô tả`.
2. Mở PR vào `main`. Các check CI bắt buộc phải xanh và có một người duyệt trước khi gộp (squash). Không ai đẩy thẳng lên `main`.
3. Thay đổi người dùng thấy được thì ghi vào `CHANGELOG.md`.

## Yêu cầu để PR được nhận

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings   # 0 cảnh báo
cargo test --workspace --locked
(cd apps/tray && npm ci --ignore-scripts && npm run typecheck && npm test)   # khay
```

- Test cổng Git cần Git >= 2.54. Máy có bản cũ hơn: chạy `scripts/build-test-git.sh`, rồi đặt `TSUGUARD_TEST_GIT=~/.local/opt/git-2.56.1/bin`.
- **Chính sách kiểm thử (bắt buộc)**: tính năng hoặc thay đổi hành vi phải kèm test tự động trong cùng PR. Sửa lỗi phải kèm test hồi quy.
- Mã đọc dữ liệu không tin cậy (tệp trong repo được quét, cấu hình, IPC, tệp nén, `.tsubak`) phải thêm hoặc cập nhật đích fuzz ở `fuzz/`.
- Rust cấm `unsafe`; ngoại lệ duy nhất là lớp gọi API Windows ở `crates/tsuguard-winacl`. Không tự cài đặt mật mã.
- Không thêm đường gọi mạng ngoài `network-egress.json`.
- Test chỉ dùng bí mật giả.

## English

Tsu Guard is a Windows background app (including WSL) that warns you before a secret leaves your machine: on commit, push, publish, in prompts
sent to an AI agent, or in files missing from `.gitignore`. All processing is local. The product itself is in Vietnamese.

- **Bugs**: open an issue with the *Bug report* form: version, operating system, steps to reproduce, expected vs actual. Vietnamese or English.
- **Features**: use the *Feature request* form.
- **Security vulnerabilities**: never in a public issue. Email <security@tsumind.com> with the subject `[SECURITY] Tsu Guard`. We acknowledge
  reports within 72 hours and fix critical and high severity issues within 14 days, medium and low within 60 days.
- **Code**: ask first by opening a *Feature request*. Code from outside TsuMIND is merged only after a written agreement that lets TsuMIND
  relicense it.
- **Pull requests**: branch from `main`; the required CI checks must pass and a reviewer must approve before the squash merge.
- **Acceptance requirements**: the commands above (rustfmt, clippy with zero warnings, all tests). The Git gate tests
  need Git 2.54 or later; with an older Git, run `scripts/build-test-git.sh` and set `TSUGUARD_TEST_GIT=~/.local/opt/git-2.56.1/bin`.
- **Test policy (mandatory)**: every new feature or behaviour change MUST add automated tests in the same pull request, and every bug fix MUST
  add a regression test. Code that parses untrusted input must add or update a fuzz target in `fuzz/`.
- `unsafe` Rust is forbidden except for the Windows API layer in `crates/tsuguard-winacl`. No home-made cryptography. No network access outside
  `network-egress.json`. Tests use fake secrets only.
