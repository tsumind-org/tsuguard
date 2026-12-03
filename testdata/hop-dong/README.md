# Mẫu hợp đồng CLI ⇄ khay

Đầu ra `tsuguard update check --json` mà khay (`apps/tray/src-tauri/src/update_gate.rs`) đọc. Test hai phía đọc CÙNG tệp:

- `crates/tsuguard-cli/src/update_cmd.rs` (`hop_dong_json_khop_mau_chung`): `check_json` của CLI phải ra đúng từng tệp.
- `apps/tray/src-tauri/src/update_gate.rs` (`hop_dong_mau_chung_ra_huy_hieu_va_modal`): khay đọc tệp ⇒ đúng huy hiệu, modal khoá
  nguyên văn `APP_INTEGRITY` 2.2 với đúng hai nút.

Đổi trường ở một bên ⇒ sửa mẫu ⇒ test bên kia đỏ cho tới khi theo kịp. Chuỗi có chữ ký thật (bản kê ký bằng khoá phát hành
⇒ CLI ⇒ khay) làm ở P7 khi `keys::RELEASE` có khoá (`app-integrity.json` `update_gate.test`).
