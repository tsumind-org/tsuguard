# Mô hình mối đe doạ - Tsu Guard (STRIDE, bản 1, 26/11/2026)

> Đầu vào: `docs/PLAN.md` mục 2-3, `docs/ARCHITECTURE.md`. Ánh xạ tới `.standards/docs/SECURITY_BASELINE.md`.
> Mỗi mối đe doạ có mã để test, ADR và mã nguồn dẫn chiếu được. Cập nhật mỗi khi thêm cảm biến, kênh IPC hoặc đích mạng.

## 1. Tài sản cần bảo vệ

| Mã | Tài sản | Phân loại | Vì sao quý |
| --- | --- | --- | --- |
| A1 | Secret người dùng mà Tsu Guard **nhìn thấy** lúc quét (token, khoá riêng, chuỗi kết nối) | D3 | Tsu Guard đọc chúng, nên nó là điểm tập trung rủi ro |
| A2 | Khoá HMAC cục bộ dùng tạo vân tay | D3 | Có khoá + vân tay ⇒ dò ngược được secret ngắn |
| A3 | CSDL sự kiện (SQLite: loại, file:dòng, bản che, vân tay) | D2 | Bản đồ "secret nằm ở đâu" trên máy |
| A4 | Cấu hình bên thứ ba Tsu Guard sửa (gitconfig, `settings.json` của Claude Code, profile shell) + nhật ký thay đổi | D1 | Sửa sai ⇒ hỏng công việc của người dùng; nhật ký giả ⇒ gỡ cài đặt ghi đè sai |
| A5 | Khoá ký phát hành và kênh cập nhật | D3 | Mất ⇒ kẻ tấn công phát hành bản Tsu Guard cài cắm tới mọi máy đã cài |
| A6 | Danh sách bỏ qua (`.tsuguard.toml`, `.gitleaksignore`, `TSUGUARD_ALLOW`) | D1 | Ghi được ⇒ tắt cảnh báo một cách im lặng |

## 2. Ranh giới tin cậy

```
[Người dùng / agent AI / git / shell]  --(argv, stdin JSON của hook)-->  tsuguard CLI (tiến trình ngắn)
        tsuguard CLI  --(Unix socket 0600 | named pipe DACL chủ sở hữu)-->  tsuguard-agent (daemon người dùng)
        tsuguard-agent --(D-Bus | toast AUMID | interop WSL→tsuguard.exe, stdin JSON đã che)-->  thông báo hệ điều hành
        tsuguard-agent --(HTTPS, chỉ khi kiểm bản mới)-->  GitHub Releases (manifest có chữ ký)
        Repo được quét (KHÔNG tin cậy: tệp, tên tệp, .gitattributes, cấu hình trong repo)  -->  tsuguard-core
```

Nguyên tắc: **mọi thứ đọc từ repo đang quét là dữ liệu thù địch** (tên tệp chứa ký tự điều khiển, tệp khổng lồ, symlink
ra ngoài, regex trong cấu hình repo gây ReDoS).

## 3. Mối đe doạ STRIDE

| Mã | STRIDE | Mối đe doạ | Biện pháp (thiết kế) | Kiểm chứng |
| --- | --- | --- | --- | --- |
| T-S1 | Spoofing | Tiến trình khác của cùng máy giả làm CLI gửi lệnh tới daemon (vd. "allow" một vân tay) | Socket 0600 trong `$XDG_RUNTIME_DIR`; Windows: named pipe DACL chỉ SID chủ sở hữu + kiểm SID đầu bên kia (`GetNamedPipeClientProcessId`); lệnh thay đổi chính sách cần xác nhận qua UI khay | Test tích hợp: kết nối từ UID khác bị từ chối |
| T-S2 | Spoofing | Thông báo giả mạo "Tsu Guard" để lừa người dùng chạy lệnh | Thông báo không bao giờ chứa lệnh để dán; thao tác chỉ qua UI khay đã ký | Rà UI ở P4 |
| T-T1 | Tampering | Repo độc hại đặt `.tsuguard.toml` / `.gitleaksignore` để tắt quy tắc hoặc nới chính sách | ADR-0007: lớp repo chỉ được *siết* chính sách, không tự nhận remote private; ở pre-push ra đích public/không rõ (chế độ nghiêm) phát hiện bị cấu hình repo bỏ qua mà chính sách là `block` vẫn chặn, số bị bỏ qua luôn được in; repo không hạ được `max_file_bytes`, không nâng ngưỡng R2 | Test P2 `private_blocks_only_critical_and_repo_config_cannot_hide`, `policy::tests::repo_can_only_tighten` |
| T-T4 | Tampering | `url.<x>.insteadOf` (cấu hình người dùng/repo cục bộ) làm Git truyền URL đã viết lại cho pre-push ⇒ remote public bị phân loại "cục bộ" | Chấp nhận: chỉ người có quyền ghi cấu hình Git trên máy mới đặt được (đã đủ quyền tắt hook); S7 (P6) báo `insteadOf`/`pushInsteadOf` viết lại remote mạng thành đường dẫn cục bộ trong mọi repo của thư mục dự án | Đã quan sát 27/11 (Git 2.56.1); test `audit::tests::insteadof_local_rewrite_detection` |
| T-T6 | Tampering | Mã độc thêm task/autorun rồi thêm luôn dấu băm của nó vào mốc S8 `posture-baseline.json` để không bị báo "mới" | Mốc chỉ che phần "mới so với lần trước"; khớp IOC (proxyware, Infatica) và Defender tắt vẫn báo bất kể mốc; mọi phát hiện đã mở nằm trong lịch sử HMAC. Còn hở: cùng phiên người dùng sửa được mốc (chấp nhận như T-T3b; P7 có thể ký mốc bằng khoá lịch sử) | Test `r6_proxyware_new_autorun_and_defender_off` |
| T-T7 | Tampering | Bộ IOC bổ sung `<cấu hình>/ioc/*.toml` chưa ký (chữ ký ở P7) | IOC chỉ dùng để CHỈ BÁO, không xoá/chặn gì; không ghi đè/trùng id bộ đóng gói; tệp > 1 MB hoặc lỗi cú pháp bị bỏ và báo | Test `baseline_file_lifecycle_and_extra_ioc_dir` |
| T-T5 | Tampering | Thay tệp thực thi mà `hook.tsuguard.command` trỏ tới (đường dẫn tuyệt đối) để chạy mã khi commit/push | Cài từ bản đóng gói vào thư mục chỉ người dùng ghi được (P7); P3 daemon so sha256 tệp thực thi với nhật ký cài đặt | P7 |
| T-T3b | Tampering | Mã độc sửa/xoá lịch sử phát hiện để che dấu vết | Chuỗi băm SHA-256 (P1a) + HMAC từng mục với khoá bọc DPAPI + mốc neo ở 3 nơi (P3, ADR-0008): sửa/xoá/chèn giữa, viết lại cả chuỗi, cắt đuôi, xoá mốc neo ⇒ báo. Còn hở: mã độc cùng phiên người dùng Windows gọi được DPAPI (cần mốc neo ngoài máy, P7) | Test `detects_tampering`, `detects_full_rewrite_without_key`, `detects_tail_truncation_and_missing_anchors` + chạy thật DPAPI (cắt 2 mục ⇒ báo) |
| T-T8 | Tampering | Hạ cấp định dạng: bỏ/sửa trường phiên bản, thuật toán của mục lịch sử, tệp khoá, IPC để Tsu Guard kiểm bằng luật cũ/yếu hơn hoặc hiểu sai dữ liệu | Phase PN (ADR-0008 mục 7): mục v2 băm phủ `v`/`alg`/`mac_alg`, mục v1 chỉ là tiền tố; tệp khoá có tiêu đề `tsuguard-key v=1 kind alg wrap`; IPC `proto` hai chiều; `[[allow]] fingerprint_alg`. Bản/thuật toán lạ ⇒ lỗi rõ, không đoán, không tự sinh khoá | Test `pre_pn_history_stays_readable_and_new_entries_are_versioned`, `legacy_blob_and_plain_key_are_upgraded_with_header`, `ipc::proto_tests`; fuzz `history_line`, `key_header`, `ipc_request`, `repo_config` |
| T-W1 | Tampering/Elevation | Khay Tauri: nội dung cảnh báo (tên tệp, tiêu đề do repo lạ kiểm soát) chèn script vào webview, rồi gọi lệnh Tauri để ghi `.gitignore`/`[[allow]]` hoặc mở URL tuỳ ý | React tự thoát HTML (không `dangerouslySetInnerHTML`); CSP `default-src 'self'`, `script-src 'self'`, `connect-src` chỉ IPC Tauri; ACL `capabilities/default.json` chỉ 7 lệnh riêng, không fs/shell/http; lệnh ghi chỉ nhận `id`, daemon tự lấy đường dẫn + ghi kiểm toán HMAC; mở hướng dẫn thu hồi chỉ theo `id` nhà cung cấp tới URL cố định trong `revoke.rs` | Vitest + Playwright/axe khay; test `revoke`; rà ACL khi thêm lệnh |
| T-W2 | Spoofing | Tiến trình khác giả daemon (đặt socket trước) để khay hiển thị dữ liệu giả/xin đồng ý S6 | Socket trong thư mục 700 của người dùng; khay kiểm `proto` trả lời; đồng ý S6 cần ô tick + `privacy_version` khớp văn bản đang hiện | Test IPC; P4b: named pipe DACL |
| T-W3 | Spoofing/Elevation | Khay Windows (P4b-dev) chạy `wsl.exe`: kẻ tấn công cài `wsl.exe` giả lên PATH hoặc chèn tham số qua tên distro để chạy lệnh khác trong WSL | `wsl.exe` theo đường dẫn tuyệt đối `%SystemRoot%\System32`; kịch bản `sh -c` là hằng, không ghép dữ liệu; `TSUGUARD_WSL_DISTRO` chỉ nhận `[A-Za-z0-9._-]`; relay kiểm từng dòng như daemon; không cổng mạng (ADR-0003 mục 7) | Test `relay_forwards_validates_and_survives_daemon_down`, `stdio_client_keeps_child_and_restarts_once` |
| T-W4 | Tampering/DoS | S7 Windows đọc DACL qua FFI (`unsafe`): ACL dị dạng/tệp do kẻ tấn công đặt ACL lạ làm đọc vượt bộ nhớ hoặc sập `audit` | `unsafe` chỉ trong `tsuguard-winacl/src/ffi.rs` (ADR-0012), mỗi khối một thao tác + `// SAFETY:`; kiểm `AceSize` trước khi đọc ACE, `read_unaligned`, `IsValidSid` trước khi đổi SID, chặn trên độ dài chuỗi SID, `LocalFree` qua Drop; chỉ đọc, không sửa ACL; lỗi đọc ACL ⇒ bỏ qua tệp (không sập) | Test `broad_readers` (thuần), `acl_windows` trên NTFS thật (ACE cho phép/từ chối, thư mục, đường dẫn không tồn tại) |
| T-T2 | Tampering | Sửa nhật ký thay đổi để `uninstall` ghi đè sai tệp cấu hình | Nhật ký lưu băm SHA-256 trước/sau từng tệp; `uninstall` từ chối khôi phục khi băm hiện tại khác "sau" mà không hỏi | Test P2: khôi phục đúng từng byte, từ chối khi lệch |
| T-T3 | Tampering | Mã độc trên máy dev sửa mã nguồn/build của chính Tsu Guard (đã xảy ra: máy nhiễm từ 25/06) | ADR-0002; build phát hành chỉ trên CI; `Cargo.lock` + `cargo-vet`; attestation SLSA; tái lập build | P7 |
| T-R1 | Repudiation | Người dùng/agent vượt chặn `TSUGUARD_ALLOW` rồi chối | P2: mỗi lần vượt ghi `$TSUGUARD_HOME/bypass.jsonl` (600: thời điểm, cổng, repo, remote đã bỏ thông tin đăng nhập, luật, vân tay); P3 chuyển vào SQLite + tác nhân (tiến trình cha) | Test P2 `r1_commit_warns_push_to_public_blocks_then_bypass_logged` |
| T-I1 | Info disclosure | Secret gốc lọt vào log, thông báo, SQLite, panic message, core dump | Kiểu `Secret` không có `Debug`/`Display`, chỉ có `masked()`; `zeroize` khi drop; `panic = "abort"` + không in giá trị; test grep toàn bộ đầu ra | Test hồi quy bắt buộc (PLAN P3) |
| T-I2 | Info disclosure | Dò ngược vân tay bằng từ điển | HMAC-SHA256 với khoá 32 byte trong kho khoá hệ điều hành (không phải SHA thuần); bản che chỉ 4 ký tự đầu + độ dài | Test: vân tay khác nhau giữa hai máy với cùng secret |
| T-I3 | Info disclosure | Tính năng "xác minh secret còn sống" gửi secret ra mạng | Tắt mặc định, bật từng lần, chỉ gọi đúng nhà cung cấp của secret đó | P5 |
| T-I5 | Info disclosure | Đầu ra hook Claude Code nằm trong ngữ cảnh mô hình + bản ghi phiên; `install --dry-run` in lại `settings.json` (có thể chứa `env` bí mật) | Thông điệp hook Claude không có bản che (chỉ luật, mức, vị trí, vân tay); `--dry-run` chỉ in phần sẽ thêm (lỗi tìm thấy + sửa 27/11) | Test P2 `claude_hook_blocks_egress_and_prompt_without_leaking`, `install_uninstall_restores_bytes_exactly` |
| T-I4 | Info disclosure | Cầu nối WSL → Windows lộ secret qua dòng lệnh (hiện trong danh sách tiến trình) | Chỉ truyền JSON **đã che** qua stdin, không qua argv | Spike P0-1 |
| T-I6 | Info disclosure | S6 đọc clipboard (mật khẩu, tin nhắn riêng) mà người dùng không biết; hoặc script/agent tự bật | Tắt mặc định; chỉ khay bật được, kèm `privacy_version` khớp `PRIVACY.md` + ô tick bắt buộc; CLI chỉ rút; mọi thay đổi ghi lịch sử HMAC; nội dung chỉ giữ dấu băm trong bộ nhớ, không ghi đĩa (ADR-0009) | Test `s6_clipboard_needs_consent`, `consent::tests`, vitest + axe màn hình đồng ý |
| T-I8 | Info disclosure | S7 duyệt `~` và đọc phần đầu tệp nghi khoá/dump; báo cáo tuần lộ đường dẫn nhạy cảm | Tệp bí mật đã biết chỉ đọc quyền; tệp nghi khoá/dump chỉ đọc ≤ 64 KB đầu trong bộ nhớ để phân loại; báo cáo chỉ có đường dẫn + mô tả, quyền 600 trong thư mục 700, không gửi đi đâu | Test `r3_signing_keys_scattered_in_home` (báo cáo không chứa nội dung khoá giả) |
| T-I9 | Info disclosure | Phase PD: S4/S7 duyệt ổ ngoài/ổ rời (USB, `/mnt/<ổ>`) và đọc mục lục tệp nén - thấy tên tệp riêng tư; báo cáo lộ đường dẫn | Chỉ đọc tên tệp, ≤ 4 KiB đầu của tệp TÊN đã nghi (khoá, `.env`, tệp nén) và mục lục ZIP/tar (không giải nén); báo cáo/cảnh báo chỉ có đường dẫn + tên mục; ổ nhận diện từ `/proc/self/mounts`, không cần quyền; khai trong `PRIVACY.md` v3 | Test `regression_pd` (báo cáo không chứa nội dung token giả), `exposure::tests` |
| T-I7 | Info disclosure | S3 làm lộ dòng lệnh: truyền qua argv (hiện trong danh sách tiến trình) hoặc tệp tạm | Dòng lệnh chỉ đi qua stdin, quét trong bộ nhớ; thông điệp chỉ có bản che; dòng có secret giữ khỏi tệp lịch sử shell | `crates/tsuguard-cli/tests/shell.rs` |
| T-E3 | Elevation | S5 giải nén gói/image **không tin cậy** (path traversal, symlink, bom giải nén, `npm` chạy script vòng đời) | `npm pack --ignore-scripts`; giải nén vào thư mục riêng 700 bằng `tar --no-same-owner --no-same-permissions`; quét không theo symlink ra ngoài gốc; giới hạn MB image + hạn giờ ⇒ fail-open; xoá khi xong. Còn hở: `tar` GNU chặn `..` nhưng chưa có giới hạn tổng dung lượng sau giải nén (P7: giải nén bằng crate Rust có hạn mức) | Test publish trong `tests/shell.rs` |
| T-D1 | DoS | ReDoS / tệp khổng lồ làm hook treo, chặn commit | Engine `regex` (thời gian tuyến tính, không backtracking); giới hạn kích thước tệp; mọi hook có timeout; lỗi nội bộ ⇒ fail-open | Fuzz `cargo-fuzz` 1 giờ (P1) |
| T-D2 | DoS | Bão sự kiện từ theo dõi tệp (vd. `npm install`) | Bỏ qua `target/`, `node_modules/`, `.git/objects`; khử trùng lặp + giới hạn tần suất | Ngân sách < 1% CPU (P3) |
| T-D3 | DoS | Tệp nén độc hại trên ổ rời/trong `~` (ZIP thư mục trung tâm khổng lồ/số mục giả, tar tên dài vô hạn, kích thước bát phân sai) làm S7/S4 treo hoặc cạn bộ nhớ; ổ 9p rất chậm | Chỉ đọc mục lục, không giải nén; trần 100.000 mục, 64 MiB thư mục trung tâm, 64 KiB tên mục, tar > 4 GiB bỏ qua; mọi độ dài kiểm biên trước khi cấp phát; chỉ mở tệp có tên đáng ngờ (ổ ngoài đo thật 9m49s ⇒ 1m07s); S4 theo dõi ổ ngoài nông 3 cấp/2.000 thư mục trong luồng riêng | Fuzz `archive_list` 1 giờ; test `archive::tests::garbage_is_error_not_panic` |
| T-D4 | DoS / lộ ra mạng | P4b: duyệt `%USERPROFILE%` gặp tệp chỉ có trên đám mây (OneDrive Files On-Demand, Phone Link `CrossDevice`): mở/đọc làm Windows tải về qua mạng (đo 03/12/2026: `audit` > 5 phút, kéo ~1,7 GB từ điện thoại) - sản phẩm gây lưu lượng mạng trái ADR-0008 | `tsuguard_core::cloud`: thuộc tính `OFFLINE`/`RECALL_ON_OPEN`/`RECALL_ON_DATA_ACCESS` (đọc từ siêu dữ liệu, không kích hoạt tải) ⇒ không mở, không đi vào thư mục; áp ở bộ quét lõi, S7 `walk_home`/`sniff`, `exposure::check_file`/`scan_mounts`; báo số mục bỏ qua (`cloud_only`) để thấy vùng không phủ. Sau sửa: `audit` 8,3 s, 2 878 mục bỏ qua | `cloud::tests::placeholder_attributes`; chạy thật `tsuguard.exe audit` trên hồ sơ Windows |
| T-T9 | Tampering | Né cổng tệp toàn byte 0 (D5) bằng cách đặt tên tệp 40 hex như corpus fuzz | Chấp nhận: tín hiệu này bắt HỎNG HỆ TỆP, không phải đối thủ (tệp hỏng giữ tên gốc); ngoại lệ hẹp đúng 40 hex chữ thường | Test `records_full_blobs_and_fuzz_corpus_names` |
| T-E1 | Elevation | Tsu Guard chạy quyền cao rồi bị lợi dụng | Chỉ chạy quyền người dùng; không dịch vụ SYSTEM/root, không driver | Rà gói cài P7 |
| T-E2 | Elevation | Đường dẫn cấu hình/hook do repo kiểm soát khiến Tsu Guard **thực thi** mã của repo | Tsu Guard không bao giờ chạy lệnh lấy từ repo được quét; không theo symlink ra ngoài gốc repo | Test `testdata/hostile/` |
| T-SC1 | Chuỗi cung ứng | Khoá ký bị lấy từ máy dev | Khoá chỉ ở GitHub Actions secret / token phần cứng (PLAN mục 0) | ADR khi tạo khoá |
| T-SC2 | Chuỗi cung ứng | Phụ thuộc Rust độc hại/có lỗ hổng | `cargo-deny` (giấy phép + advisories), `cargo-audit`, `cargo-vet`, giữ cây phụ thuộc nhỏ | Cổng CI |
| T-SC3 | Chuỗi cung ứng | Updater bị chuyển hướng tới bản giả | Manifest ký minisign, khoá công khai nhúng vào bản cài; xoay khoá có kế hoạch | P7 |
| T-SC4 | Chuỗi cung ứng | Token/khoá dùng trên máy đang nhiễm | ADR-0002 | Đang áp dụng |

## 4. Rủi ro chấp nhận (có thời hạn)

- Đến hết P-1: máy dev bị coi là đã bị chiếm quyền; mọi commit cục bộ phải rà bằng mắt khi chuyển máy (ADR-0002).
- Người dùng có quyền admin trên chính máy mình luôn tắt được Tsu Guard. Đây là công cụ hỗ trợ, không phải DLP cưỡng chế.
