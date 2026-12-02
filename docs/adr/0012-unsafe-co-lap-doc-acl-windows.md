# ADR-0012: Đọc DACL Windows cho S7 - `unsafe` cô lập trong crate `tsuguard-winacl`

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 03/12/2026
- **Người quyết định**: phiên `tsuguard` theo ủy quyền toàn phần của chủ dự án; thực hiện đúng quy tắc đã chốt trước ở
  `docs/ARCHITECTURE.md` mục 4.1 ("crate khác cần unsafe (FFI Windows) thì cô lập trong một module có ADR") và
  `LANGUAGE_SELECTION.md` bộ quy ước (unsafe chỉ ở mô-đun FFI riêng, mỗi khối có `// SAFETY:`)
- **Liên quan**: Phase P4b (`docs/PLAN.md`), S7 (`crates/tsuguard-agent/src/audit.rs`), ADR-0010 (không ký/không phát hành)

## 1. Bối cảnh

S7 cảnh báo tệp bí mật (`.env`, khoá SSH, `~/.aws/credentials`, dump CSDL...) mà người khác đọc được. Trên Unix kiểm
`mode & 0o077`. Trên Windows `mode` không có nghĩa: quyền nằm ở DACL của NTFS. Tệp trong hồ sơ người dùng mặc định chỉ chủ
sở hữu + SYSTEM + Administrators, nhưng tệp ở `D:\`, `C:\dev`, ổ ngoài kế thừa ACL cho `Authenticated Users`/`Users` - đúng
chỗ nhà phát triển hay để repo. Trước ADR này nhánh Windows của S7 im lặng (test P6 ghi rõ).

## 2. Các phương án

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| A. Gọi `icacls` rồi phân tích chữ | Không `unsafe` | Chữ theo ngôn ngữ Windows (tên nhóm dịch); một tiến trình mỗi tệp; phân tích chuỗi dễ sai |
| B. PowerShell `Get-Acl` gom lô, xuất SDDL | Không `unsafe`; SDDL không phụ thuộc ngôn ngữ | ~300 ms khởi động PowerShell; phụ thuộc chính sách thực thi; tự viết bộ phân tích SDDL |
| C. Crate ACL bọc an toàn (`windows-acl`, `windows-permissions`) | Không tự viết `unsafe` | Bỏ bảo trì từ 2020-2021, kéo `winapi` cũ - rủi ro chuỗi cung ứng lớn hơn ~80 dòng FFI tự rà |
| **D. FFI `windows-sys` (`GetNamedSecurityInfoW`, `GetAce`, `ConvertSidToStringSidW`) trong crate riêng** | Nhanh, chính xác theo SID (không phụ thuộc ngôn ngữ); `windows-sys` của Microsoft, đã có trong cây phụ thuộc | Có `unsafe` - phải cô lập + rà |

## 3. Quyết định: phương án D, cô lập ở mức crate

- Crate mới `crates/tsuguard-winacl`, chỉ là phụ thuộc `cfg(windows)` của `tsuguard-agent`. Các crate khác giữ
  `[workspace.lints] unsafe_code = "forbid"` nguyên vẹn (`forbid` không gỡ được ở mức module, nên cô lập bằng crate).
- Trong crate: `unsafe_code = "deny"`; chỉ `src/ffi.rs` có `#![allow(unsafe_code)]`. Clippy `undocumented_unsafe_blocks`
  + `multiple_unsafe_ops_per_block` = deny: mỗi khối đúng một thao tác, có `// SAFETY:`.
- Chỉ ĐỌC ACL, không bao giờ sửa (gợi ý `icacls ... /inheritance:r /grant:r` cho người dùng tự chạy). Bộ nhớ hệ thống cấp
  giải phóng qua `LocalBox` (Drop gọi `LocalFree`, kể cả nhánh lỗi). Đọc ACE bằng `read_unaligned`, kiểm `AceSize` trước
  khi đọc `ACCESS_ALLOWED_ACE`, `IsValidSid` trước khi đổi SID ra chuỗi, chặn trên độ dài chuỗi SID.
- Đánh giá DACL là hàm thuần `broad_readers` (không `unsafe`, test trên mọi nền tảng): duyệt ACE theo thứ tự như Windows,
  bỏ ACE chỉ-kế-thừa và loại khác; nhóm rộng = Everyone, Authenticated Users, Users, Guests, ANONYMOUS LOGON, INTERACTIVE,
  NETWORK, Domain Users (`S-1-5-21-…-513`); DACL NULL = mọi người.
- Giới hạn chấp nhận: không mở rộng thành viên nhóm lồng nhau (trừ ACE từ chối Everyone áp cho mọi nhóm), bỏ qua ACE đối
  tượng/callback/điều kiện. Đủ cho cảnh báo; không thay `AccessCheck`.

## 4. Hệ quả

- Tích cực: S7 trên Windows báo được tệp bí mật mở cho nhóm rộng; cùng khẳng định test P6 chạy trên cả Unix lẫn Windows
  (`Tmp::write` mô phỏng `mode` rộng bằng `icacls /grant *S-1-1-0:R`).
- Tiêu cực: workspace có ~80 dòng `unsafe`. Lớp bù: rà mỗi khi `ffi.rs` đổi (tệp nhạy cảm khi review), test thật trên NTFS
  (`crates/tsuguard-winacl/tests/acl_windows.rs` qua `scripts/test-windows.sh`), clippy target Windows `-D warnings`.
- Kiểm chứng 03/12/2026: test thuần 8/8 (Linux + Windows), `acl_windows` 2/2 trên NTFS thật, toàn bộ 11 bộ test Windows xanh.
