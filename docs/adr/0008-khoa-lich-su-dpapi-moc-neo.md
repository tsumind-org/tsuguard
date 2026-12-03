# ADR-0008: Khoá HMAC của lịch sử bọc bằng DPAPI (WSL/Windows) + mốc neo ở ba nơi

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 27/11/2026
- **Người quyết định**: chủ dự án (chọn DPAPI cho WSL, 27/11/2026)
- **Liên quan**: `docs/PLAN.md` Phase P3; `docs/THREAT_MODEL.md` T-T3b; ADR-0002, ADR-0003

## 1. Bối cảnh

Lịch sử P1a là chuỗi băm SHA-256 thuần: sửa giữa bị bắt, nhưng **viết lại cả chuỗi** hoặc **cắt đuôi** thì không.
PLAN P3 yêu cầu HMAC với khoá trong kho khoá hệ điều hành + mốc neo. Trên WSL của máy dev **không có Secret Service**
(không gnome-keyring, không `secret-tool`); cài thêm cần sudo và mở khoá keyring khi đăng nhập (dễ kẹt hộp thoại khi
daemon chạy ngầm).

## 2. Các phương án

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| A. DPAPI `CurrentUser` qua `powershell.exe` (ADR-0003), blob 600 trong WSL | Có sẵn, không sudo, không cài gì; chép VHDX/bản sao lưu đi nơi khác không mở được khoá | Mỗi lần mở khoá tốn ~0,7-3 s; phụ thuộc interop |
| B. gnome-keyring + Secret Service | Đúng chuẩn Linux | Cần sudo, mở khoá keyring headless khó |
| C. Giữ tệp 600 như P1 | Nhanh | Không đạt yêu cầu PLAN |

## 3. Quyết định

Chọn **A** (chủ dự án chốt 27/11/2026):

1. Khoá 32 byte ngẫu nhiên, bọc bằng `ProtectedData.Protect(..., entropy "TsuDEV.TsuGuard.history-key.v1", CurrentUser)`;
   trên đĩa chỉ có `history.key.dpapi` (600). Khoá đi qua stdin/stdout của powershell, **không** qua argv; script chỉ dùng
   kiểu .NET; lỗi chỉ báo tên kiểu ngoại lệ.
2. Trước khi ghi blob: bọc → mở lại → so khớp. Blob đã có mà không mở được ⇒ **lỗi, không bao giờ tự sinh khoá mới**;
   `posture` không ghi lịch sử lần đó và trả mã 2.
3. Mỗi mục lịch sử mới có `mac = HMAC-SHA256(khoá, "tsuguard-history-v2\n" + hash)`. Mục cũ không `mac` (P1a) chỉ hợp lệ
   là tiền tố trước mục có `mac` đầu tiên.
4. Mốc neo `{seq, hash, mac}` ghi sau mỗi lần ghi lịch sử, ở: (a) cạnh lịch sử, (b) thư mục cấu hình, (c)
   `%LOCALAPPDATA%\TsuGuard` phía Windows (bỏ qua khi đặt `TSUGUARD_HOME`). Số mục < `seq` của mốc neo ⇒ "cắt đuôi";
   mục tại `seq` khác `hash` ⇒ "viết lại"; chuỗi đã có MAC mà không còn mốc neo nào ⇒ hỏng.
5. Không có PowerShell (Linux thuần): tệp 600 `history.key`, `posture`/`history` hiện rõ "CHƯA ở kho khoá hệ điều hành".
   Lần sau có PowerShell thì tự chuyển sang DPAPI và xoá tệp thô.

## 4. Ngoài phạm vi (ghi rõ để không mất)

- **Secret Service trên Linux thuần**: chưa làm ở P3 (máy dev không có để kiểm chứng; mã không test được thì không đưa
  vào phần mềm bảo mật). Chuyển sang P7 (đóng gói Linux/macOS) cùng Keychain macOS.
- **Khoá vân tay `fingerprint.key`** vẫn là tệp 600: hook pre-commit/Claude cần < 300 ms, gọi DPAPI mỗi lần (~0,7 s+) là
  quá chậm. Xét lại khi daemon giữ khoá trong bộ nhớ và hook hỏi qua IPC (P4a/P4b).

## 5. Hệ quả

- **Tích cực**: viết lại chuỗi cần khoá DPAPI; cắt đuôi bị bắt nếu kẻ tấn công không xoá/sửa đủ cả ba mốc neo (mốc neo
  có MAC nên không giả được, chỉ xoá được - xoá hết cũng bị bắt).
- **Giới hạn (THREAT_MODEL)**: mã độc chạy dưới **cùng người dùng Windows** gọi được DPAPI như ta ⇒ HMAC không chống được
  kẻ đã chiếm phiên người dùng; chỉ nâng chi phí và chống sửa offline. Chống đầy đủ cần mốc neo ngoài máy (P7: tuỳ chọn
  gửi băm đầu chuỗi lên dịch vụ của chủ dự án) - chưa làm.
- Đo trên máy dev (27/11/2026): `history` lần đầu (sinh + bọc + kiểm) 3,0 s; blob 262 byte.

## 6. Bổ sung 02/12/2026 - thay khoá khi khoá cũ mất hẳn (cài lại Windows)

**Bối cảnh**: Windows máy dev được cài lại 29/11/2026 (`InstallDate`), tài khoản Windows mới ⇒ DPAPI `CurrentUser`
không mở được `history.key.dpapi` (`MethodInvocationException`). Theo mục 3.2, `posture` từ chối ghi lịch sử - đúng,
nhưng không có đường ra nên lịch sử dừng vĩnh viễn.

**Quyết định** (agent, theo ủy quyền 02/12/2026; không hạ bảo mật so với mục 3 vì không có đường tự động):

1. Lệnh tường minh `tsuguard history rekey --confirm-lost-key [--reason ...]`. Không có cờ ⇒ từ chối và nhắc: khoá
   không mở được mà KHÔNG có cài lại/đổi tài khoản ⇒ coi là bị can thiệp, đừng thay khoá. `posture`/`history` chỉ gợi ý
   lệnh này khi lỗi đúng là lỗi DPAPI.
2. Chỉ thay khi chứng minh được mất khoá: có PowerShell, blob tồn tại, và chính DPAPI trả lỗi (`ERR <kiểu>`). Lỗi
   interop/PowerShell không trả gì ⇒ từ chối. Khoá còn mở được ⇒ từ chối.
3. Blob cũ đổi tên `history.key.dpapi.lost-<giây>` - không xoá (nếu sau này khôi phục được hồ sơ Windows cũ, vẫn kiểm
   lại được đoạn cũ).
4. Trước khi ghi: chuỗi băm phải nguyên vẹn; mọi mốc neo đọc được phải khớp `seq`+`hash` với một mục có thật và không
   vượt độ dài (MAC mốc neo không kiểm được vì khoá cũ mất). Sai ⇒ từ chối, trả blob cũ về chỗ cũ.
5. Ghi mục `Rekey {reason, prior_entries, anchors_matched}` có MAC khoá mới, rồi cập nhật mốc neo. Kiểm sau đó:
   MAC bắt đầu từ mục `Rekey` cuối cùng hợp lệ với khoá hiện tại; đoạn trước chỉ kiểm bằng chuỗi băm nhưng bị **ghim**
   (sửa một mục cũ ⇒ `prev` của mục `Rekey` lệch ⇒ phải giả MAC khoá mới). `history` luôn in dòng "đã thay khoá ở mục #N".

**Giới hạn**: kẻ chạy dưới cùng người dùng có thể xoá/hỏng blob rồi tự chạy `rekey` - như giới hạn mục 5, nhưng để lại
mục `Rekey` vĩnh viễn trong lịch sử và blob `.lost-*`. Mốc neo ngoài máy (P7) mới chống được hẳn.

### 6.1. Đã thực hiện 02/12/2026 15:22 (phiếu TG1)

- Lý do: khoá DPAPI cũ mất do cài lại Windows 29/11/2026 (DPAPI trả `MethodInvocationException`). Lệnh:
  `tsuguard history rekey --confirm-lost-key --reason "khoá DPAPI cũ mất do cài lại Windows 29/11/2026 (phiếu TG1)"`.
- Kết quả: 20 mục cũ ghim vào mục `Rekey` #21; 2/2 mốc neo khớp; `history --verify` toàn vẹn 21 mục.
- Bổ sung mã trước khi chạy (yêu cầu TG1 1.1): `rekey` giờ chép nguyên văn lịch sử cũ (đang giữ khoá độc quyền, sau khi
  mọi kiểm tra đạt) sang `history.jsonl.pre-rekey-<giây>` chế độ 0400 + `….label.txt` 0400 ghi "KHÔNG XÁC MINH ĐƯỢC
  BẰNG MAC", lý do, số mục, SHA-256 bản lưu. Không ghi đè bản có sẵn. Test `rekey_after_lost_key_pins_old_prefix`.
- Nơi lưu (dữ liệu tsuguard, thư mục 700): `history.jsonl.pre-rekey-1796199763` (+ `.label.txt`),
  blob cũ `history.key.dpapi.lost-1796199763`. Giữ làm bằng chứng sự cố - không xoá.

## 7. Bổ sung 02/12/2026 - phiên bản + tên thuật toán trong mọi định dạng (Phase PN, `LANGUAGE_SELECTION.md` 5.2 quy tắc 6)

Mục tiêu: sau này đổi được thuật toán (vd. SHA-3, HMAC khác, khoá dài hơn) mà không đoán dữ liệu cũ, và không ai "hạ cấp"
được dữ liệu mới thành định dạng cũ để né kiểm tra.

| Định dạng | Phiên bản + thuật toán | Dữ liệu cũ (trước PN) | Gặp bản/thuật toán lạ |
| --- | --- | --- | --- |
| Mục `history.jsonl` | `v: 2`, `alg: "sha256"`, `mac_alg: "hmac-sha256"`; băm v2 phủ cả `(v, alg, mac_alg, seq, ts, event, prev)` | Không có `v` ⇒ v1 (SHA-256 + HMAC-SHA256 ngầm định), chỉ được là **tiền tố** trước mục v2 đầu tiên | Báo hỏng ở đúng dòng, nêu phiên bản/thuật toán; không đoán |
| `history.key.dpapi`, `history.key`, `fingerprint.key` | Dòng đầu `tsuguard-key v=1 kind=<history\|fingerprint> alg=<hmac-sha256\|hmac-sha256-128> wrap=<dpapi-currentuser\|none>` rồi tới phần tải (blob DPAPI / khoá thô) | Không tiêu đề ⇒ đọc như cũ; sau khi **mở thành công** thì nâng định dạng tại chỗ (cùng khoá, cùng blob; ghi nguyên tử tệp tạm 600 + đổi tên) | Lỗi rõ; KHÔNG tự sinh khoá mới; `rekey` từ chối (không coi là "khoá mất") |
| IPC daemon ↔ CLI/khay | `proto: 1` trong mỗi yêu cầu (client gắn) và mỗi trả lời (daemon gắn) | Yêu cầu thiếu `proto` được nhận như v1; **trả lời** thiếu `proto` (daemon cũ) bị client từ chối | Daemon trả lỗi "giao thức IPC n" và không chạy lệnh; client từ chối trả lời |
| `[[allow]]` trong `.tsuguard.toml`/`config.toml` | `fingerprint_alg = "hmac-sha256-128"` (khay ghi khi đánh dấu dương tính giả) | Thiếu ⇒ `hmac-sha256-128` | Lỗi cấu hình có nhãn nguồn (cấu hình bị bỏ, người dùng phải biết) |

Chống hạ cấp: bỏ `v` khỏi mục v2 ⇒ hoặc vi phạm quy tắc tiền tố (mục v1 sau v2), hoặc băm v1 không khớp; đổi
`alg`/`mac_alg` ⇒ băm v2 lệch (và cần khoá để giả MAC). Test: `history::tests::pre_pn_history_stays_readable_and_new_entries_are_versioned`,
`keystore::tests::legacy_blob_and_plain_key_are_upgraded_with_header`, `secret::tests::key_file_created_private_and_reloaded`,
`keyfile::tests`, `ipc::proto_tests`, `config::tests::allow_by_fingerprint_rule_path_and_gitleaksignore`. Fuzz: `history_line`,
`key_header`, `ipc_request`, `repo_config`.

Ngoài phạm vi: blob DPAPI tự mang định danh thuật toán của Windows (không đổi); entropy DPAPI giữ
`TsuDEV.TsuGuard.history-key.v1` (đổi = mất khoá). CSDL SQLite cảnh báo (`store.rs`) không chứa dữ liệu mật mã,
hiện nâng lược đồ bằng dò cột (test `upgrades_p3_schema_in_place`); thêm `PRAGMA user_version` khi đổi lược đồ lần tới.

## 8. Bổ sung 03/12/2026 - mốc neo phía Windows riêng cho từng bản cài (sửa báo động giả)

**Sự cố** (phát hiện khi đo mạng Phase PE, `scripts/do-mang.sh`): mốc neo phía Windows là MỘT tệp chung
`%LOCALAPPDATA%\TsuGuard\history.anchor.json` cho mọi bản cài có PowerShell: mọi distro WSL (`tsuguard.exe wsl install` hỗ
trợ nhiều distro), mọi thư mục dữ liệu (`XDG_DATA_HOME`), và trùng luôn mốc neo cạnh lịch sử của `tsuguard.exe` gốc
(`data_dir` = `%LOCALAPPDATA%\TsuGuard`). Bản cài thứ hai ghi mục ⇒ ghi đè mốc neo bằng MAC khoá của nó ⇒ bản cài thứ nhất
báo **"LỊCH SỬ BỊ SỬA - mốc neo bị sửa (MAC sai)"** tới khi chính nó ghi mục mới. Đã xảy ra thật 03/12/2026 (daemon thử
trong thư mục dữ liệu tạm); không mất dữ liệu, chỉ báo động giả - nhưng báo động giả làm người dùng mất tin vào cảnh báo thật.

**Quyết định**:

1. Mốc neo phía Windows nằm ở `%LOCALAPPDATA%\TsuGuard\anchors\<wsl|win>-<id>.json`, `id` = 16 hex đầu của
   sha256(`/etc/machine-id` của distro + NUL + `data_dir` đã chuẩn hoá). Windows gốc với `data_dir` mặc định: không thêm (mốc
   neo cạnh lịch sử đã ở phía Windows). `TSUGUARD_HOME` vẫn tắt mốc neo phía Windows như cũ.
2. Chuyển đổi: tệp chung cũ chỉ được chép sang chỗ riêng (khi chỗ riêng chưa có) rồi xoá nếu **MAC đúng theo khoá của chính
   chuỗi này**; của bản cài khác ⇒ không đụng. Lỗi đọc/ghi ⇒ bỏ qua, không chặn việc mở lịch sử.
3. Không đổi luật kiểm (mục 3): thiếu mốc neo phía Windows vẫn chấp nhận được khi còn mốc neo khác; MAC sai vẫn là hỏng.
   Tư thế bảo mật giữ nguyên: số nơi lưu mốc neo vẫn là ba, mỗi nơi chỉ một chuỗi ghi.

**Kiểm chứng**: test `hai_ban_cai_ghi_xen_ke_khong_bao_dong_gia` (kèm đối chứng: cách cũ hỏng thật),
`chuyen_moc_neo_chung_cu_chi_khi_la_cua_minh`, `windows_anchor_path_rieng_tung_ban_cai`; chạy trên lịch sử thật 84 mục:
tệp chung chuyển sang `anchors\wsl-….json`, `history --verify` toàn vẹn.

**Lỗi thứ hai cùng triệu chứng (cùng ngày)**: `load_verified` đọc lịch sử KHÔNG khoá trong khi bên ghi giữ khoá độc quyền lúc
ghi mục + cập nhật mốc neo ⇒ đọc lịch sử cũ, mốc neo mới ⇒ "mất 1 mục cuối (cắt đuôi)" giả (`tsuguard history` đúng lúc
daemon ghi). Sửa: bên đọc giữ khoá CHIA SẺ trên tệp lịch sử suốt lúc đọc lịch sử + mốc neo (đọc qua chính handle giữ khoá -
Windows khoá cứng). Test `doc_kiem_song_song_voi_ghi_khong_bao_dong_gia`: mã cũ 254 lần báo hỏng giả / 300 lần ghi, mã mới 0.

## 9. Bổ sung 04/12/2026 - đổi vị trí theo `INSTALL_LOCATIONS.md` (Phase DP-0003)

Thư mục dữ liệu chuyển sang `%LOCALAPPDATA%\TsuMIND\TsuGuard\Data` / `$XDG_DATA_HOME/tsumind/tsuguard`, cấu hình sang
`%APPDATA%\TsuMIND\TsuGuard` / `$XDG_CONFIG_HOME/tsumind/tsuguard` (`docs/ARCHITECTURE.md` mục 8). Mốc neo phía Windows ở mục 8 nay là
`%LOCALAPPDATA%\TsuMIND\TsuGuard\Data\anchors\<wsl|win>-<id>.json` (`id` tính theo thư mục dữ liệu MỚI); lần mở đầu nhận lại mốc neo
cũ `%LOCALAPPDATA%\TsuGuard\anchors\...` (id theo thư mục dữ liệu cũ) khi MAC đúng khoá của mình, KHÔNG xoá bản cũ. Khoá DPAPI dùng
entropy cố định, không gắn đường dẫn ⇒ blob chép sang mở được; mốc neo/lịch sử không chứa đường dẫn ⇒ kiểm toàn vẹn đạt sau chép.
