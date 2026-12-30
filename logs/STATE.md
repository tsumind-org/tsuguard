# STATE.md - Trạng thái project tsuguard (Tsu Guard)

> Agent đọc file này ở đầu mỗi phiên và cập nhật ở cuối mỗi phiên. Quy trình: `.standards/docs/AGENT_PROTOCOL.md`.
> Checklist chi tiết: `docs/PLAN.md` phần "Checklist theo Phase".

> **Gắn cloud (ADR-0034, CL5 bộ quy ước)** - 18/12/2026: `kiem-dieu-kien-cloud.py` đạt mọi mục trừ cấu hình Claude của repo (PR này thêm)
> và quyền Claude GitHub App (chưa cài). Có phát hành sau này ⇒ phải có ruleset thẻ + App phát hành riêng trước (mục T1). Chưa có cloud task nào.

## ⛔ Giới hạn còn hiệu lực

Phiếu XK3 đóng 17/12/2026 ⇒ điều kiện chặn của ADR-0010 đã hết (ADR-0017): CI được deploy website và dựng bản phát hành. Vẫn cấm agent
sinh/xoay khoá ký và dựng bản phát hành trên máy. Đầu phiên kiểm Infatica + posture theo `AGENTS.md` B.0.

> Dọn build (27/12/2026): ~0,7 GB (`node_modules` của khay và website); còn `fuzz/target` 1,03 GB, `website/dist` (công cụ giữ vì vừa ghi dưới 120 phút) và `target` 2,1 GB.
> Dọn build (24/12/2026): ~2,3 GB (`target/debug`, bản dựng khay và phần sinh lại được).

## Chờ chủ dự án

> 27/12/2026: Phase PT1 xong phần mã (ADR-0018), còn bản phát hành kế để máy này nhận. Máy này đã cài 26.12.2401 ở cả Windows (khay, cổng Git; thử
> thật: commit cảnh báo, đẩy lên đích công khai bị chặn) và WSL (daemon `systemd --user`, cổng Git, hook Claude). Bản đang cài còn lỗi `~/projects`:
> daemon theo dõi 0 thư mục cho tới khi lên bản mới hoặc sửa tay (dòng 24). Đã thêm Phase PT2 (daemon Windows), PT3 (lỗ hổng mã), PT4 (thống kê).
> PR #109: rà độc lập lượt 1 chưa cho gộp (quét lại cảnh báo cũ 6,8-16,3 s mỗi lần gọi với 300 mục); đã sửa, đo lại tối đa 212 ms. Lượt 2 không còn lỗi
> chặn gộp; các mục nhỏ đã sửa cùng PR. Chưa thử hook mới trong phiên Claude Code thật (chờ bản phát hành).
> Fuzz ngắn ở CI của PR này tìm ra lỗi có sẵn trên `main`: tar khai kích thước sát `u64::MAX` làm bộ đọc mục lục tràn số (bản có kiểm tràn thì panic, bản
> phát hành đọc tiếp sai chỗ). Đã sửa cùng PR, kèm test và hạt giống `fuzz/seeds/archive_list/`. Mục nhỏ còn lại của lượt rà nằm ở Phase PT4.
> PR #109 ĐÃ GỘP 27/12/2026 qua `duyet-pr.py --gop` (làn C, rà độc lập opus 5 lượt, lượt cuối NÊN GỘP tại `8460ee8`, CI 21/21 đạt). Bước tiếp: phát hành bản kế,
> cập nhật máy này, chạy lại `tsuguard install --claude`, thử bằng token giả trong Claude Code thật (mục cuối Phase PT1).
> 27/12/2026: chuẩn bị bản 26.12.2701 (nhánh `feat/phat-hanh-26.12.2701`). Rà trước phát hành: cấu hình phát hành đạt 5/5; quét định kỳ 0 vi phạm; 3 cảnh báo
> Scorecard đang mở không chặn phát hành (repo mới dưới 90 ngày; mức bảo vệ nhánh; RUSTSEC-2026-0370..0372 chỉ báo `zvariant`/`zbus_names` ngừng bảo trì, chỉ
> kéo vào ở Linux, không có trong gói Windows hay ELF WSL). Bước ký chờ chủ dự án duyệt Environment `release` (ADR-0050: agent không duyệt hộ).
> 29/12/2026: **đã công bố 26.12.2701** (chủ dự án duyệt ký, chấp nhận cờ VirusTotal 1/74 và cho công bố). PR #111 gộp làn C, rà độc lập opus lượt 2
> đạt; lượt phát hành 52009100100; `Kenh phat hanh` lượt 52384811271 nâng kênh `github`. Máy này: Windows cập nhật từ 26.12.2401 trong 31 giây bằng lệnh
> `update install --tray` (luồng mà nút Cập nhật gọi; chưa bấm chính nút đó), khay tự mở lại với `--resume`; WSL đã `wsl sync`, daemon theo dõi 10 381 thư mục. `wsl sync` lộ lỗi không thử lại việc khởi động
> lại daemon (mục mới ở PLAN P7). Thử token giả qua tệp chạy đã cài và daemon thật: đầu ra lệnh, ghi tệp chưa gitignore, script khác ghi (6,5 giây) đều
> tới agent, không lộ giá trị, không báo lặp. Độ trễ hook ĐẠT ngưỡng 150 ms khi máy rảnh (tải 2,3 trên 3 nhân):
> PreToolUse 34-44 ms, PostToolUse 51-96 ms, UserPromptSubmit 74 ms (trung vị); lúc máy tải 18 thì lên 206-522 ms. Cửa sổ khay mở lại sau cập nhật, có phản hồi.
> HD-0214 còn một việc: bấm nút Cập nhật thật trong cửa sổ ở lần lên bản kế, xem bộ lọc cảnh báo có giữ nguyên.
> CI đỏ vì RUSTSEC-2026-0724 (`zbus` 5.19.0, từ chối dịch vụ qua D-Bus) mới công bố: nâng `zbus` 5.19.1 ở khoá của khay. Chỉ có ở bản dựng Linux,
> gói Windows và ELF WSL không chứa nên không cần phát hành lại.
> Chủ dự án đã cài lại hook ở WSL và Windows (đủ 5 sự kiện). Phiên Claude Code thật ở WSL: cả 3 tình huống token giả đều tới agent. Windows: Claude Code
> chưa đăng nhập nên chưa thử phiên thật; gọi thẳng hook thì đạt, nhưng độ trễ 161-191 ms, vượt ngưỡng 150 ms do gọi `git` mỗi lần (PLAN PT1).
> Dọn build: ~1,55 GB (giữ `target` 2,6 GB: bước kế còn biên dịch). Bước tiếp: sửa độ trễ Windows và lời báo `claude_output` ở PT1, hai lỗi `wsl sync`
> ở P7, rồi phát hành bản kế.
> 29/12/2026 (chiều): PT1 sửa xong hai mục mã (nhánh `fix/pt1-do-tre-hook-va-dau-ra-an`): hook bỏ gọi git khi gốc repo không có tệp cấu hình; cổng
> `claude_output` bỏ trường ẩn `bashEditDiff`, dòng thêm trong đó dẫn tới kiểm tệp ngay. PT1 còn: phiên thật trên Windows (hàng 25).
> 29/12/2026: theo yêu cầu chủ dự án, gia hạn tại chỗ tới 28/01/2027 hai token Cloudflare bằng token gốc (giá trị, quyền không đổi):
> `ci-tsutmylink-pages-production` (id a2d8b2d9f82c0aaefd7a1b215efb41b4), `cloudflare-tsumind-turnstile` (id be5c1c2ec401cf4c23da02ba46990d6d). Đã ghi sổ hạn.
> 29/12/2026: chủ dự án ủy quyền ⇒ vô hiệu hoá (status=disabled, khôi phục được) token cũ `tsumind-workers-deploy-20261202`; token thay thế
> `tsumind-workers-deploy-20261221` đang dùng. Job nào báo 401/403 thì kiểm token này trước.
> 29/12/2026: PR #116 đã gộp. Độ trễ hook Windows đo lại: trung vị 60-106 ms (bản cũ 204-340 ms), đạt ngưỡng 150 ms. PT1 chỉ còn phiên
> Claude Code thật trên Windows (hàng 25, chờ chủ dự án đăng nhập). Bản sửa chưa phát hành.
> 29/12/2026 (tối): chủ dự án đã đăng nhập Claude Code trên Windows; phiên thật đạt cả 3 tình huống token giả. Chuẩn bị bản 26.12.2901
> (nhánh `feat/phat-hanh-26.12.2901`); cảnh báo đang mở chỉ là 3 mục Scorecard đã rà ngày 27/12. Bước ký chờ chủ dự án duyệt Environment `release`.
> 30/12/2026: PR #118 đã gộp, chủ dự án đã duyệt ký, Release 26.12.2901 đang NHÁP. VirusTotal gắn cờ 10 rồi 13/70 (nhãn phỏng đoán `Fugrafa`,
> `Wacatac.B!ml` và học máy); nhiều khả năng báo nhầm. Hồ sơ, nơi nộp và thư: `docs/store/antivirus.md` mục 4. Bước tiếp: nộp báo nhầm, chờ
> Bitdefender và Microsoft, phân tích lại, rồi chủ dự án quyết định công bố. Sau công bố: chốt website và bản kê, cập nhật máy này, đóng PT1.
> 30/12/2026: CI đỏ vì RUSTSEC-2026-0740/0741 (`zbus`, `zvariant`) mới công bố: nâng `zbus` 5.19.2, `zvariant` 5.15.2 ở khoá của khay. Chỉ có ở bản dựng
> Linux, gói Windows không chứa nên không cần dựng lại 26.12.2901. `cargo update` tự lùi cạnh `windows-sys`: đã giữ nguyên các cạnh đó.
>
> 30/12/2026: PR #119 đã gộp. Đã gửi thư báo nhầm 26.12.2901 tới 10 hãng; VIPRE và GData đã báo nhận cùng ngày.
> Microsoft đã nhận hồ sơ 30/12, mã `1c38b21c-46f9-436b-a440-73a81ac90caf` (Submitted; chi tiết chỉ giữ 30 ngày).
> **Mốc dừng 30/12/2026 (chủ dự án khởi động lại máy)**: `main` ở PR #131, CI đạt, website deploy lại bình thường. Phase PT1 còn mở, chờ công bố bản
> 26.12.2901; chủ dự án đồng ý chờ lần đo VirusTotal 02/01/2027, Release giữ ở bản nháp. Mở lại phiên: (1) làm tiếp phiếu XK-0014: mở trình duyệt để chủ dự
> án đăng nhập `support.mwti.net` và hộp Gmail chính (lần 30/12 mới vào hộp dev, eScan chưa đăng nhập); (2) 02/01 đo lại VirusTotal. Bộ cài
> ở thư mục tạm mất khi khởi động lại, tải lại từ Release nháp và đối chiếu SHA-256.
> Bước kế: đo lại VirusTotal 02/01 và 06/01/2027 (bấm Reanalyze trước). LO-0098, LO-0102, LO-0106 đã xong.
> Phiếu HD-0322 xong: SHA `virustotal.yml` mới, sổ duy nhất `docs/store/antivirus.md`. Release 26.12.2901 vẫn NHÁP.
> 30/12/2026: gom Dependabot #126-#129 vào một PR (ADR-0011 của bộ quy ước), đã gộp ở PR #131: ureq 3.6.1, vite 8.4.6, plugin-react 6.4.0, astro 7.5.3, marked 18.4.4, install-action 2.91.10,
> codeql-action 4.39.7. Bản nháp 26.12.2901 dựng trước đó nên không chứa. `virustotal.yml` không đổi ở SHA `f212c03f` nên giữ ghim `4c8e4229`.

> 14/12/2026 (chiều): PB3 xong - cài/gỡ thật bộ cài thử không ký trên Windows máy này (không UAC, AUMID lối tắt đúng, gỡ sạch giữ dữ liệu). Chốt mục 7 + 12 (dưới).
> 14/12/2026: PR #55 (PB1-PB6 phần mã) ĐÃ GỘP qua `duyet-pr.py --gop` (làn C, rà độc lập opus ĐẠT). Nhánh `feat/hd-0205-0209-cap-nhat-giao-dien`: bộ quy ước v13.92.0, HD-0205 + HD-0209 xong.
> 14/12/2026 (ADR-0016): repo đã **Public**; secret scanning + push protection, CodeQL, báo lỗ hổng riêng đã bật. 👤 Tạo ruleset `main-protection` (hook chặn agent): `GH_TOKEN=$(gh auth token --user tsumind-tsudev) gh api -X POST repos/tsumind-org/tsuguard/rulesets --input <tệp JSON mẫu theo tsufiles, 7 check CI>`. PR #55 đã chạy lại CI.

> 26/12/2026: Phase PE và HD-0214 không còn việc agent tự làm được: PE chờ bật chế độ máy bay thật trên Windows (ngắt mạng của chính máy
> này, việc #22), HD-0214 chờ bản phát hành thứ hai để thử cập nhật từ 26.12.2401. PR #104 đã gộp: Scorecard 8/10. Hồ sơ OpenSSF 18734 đạt passing.
> Fuzz bộ đọc cập nhật và JSON của hook Claude: xong 26/12/2026 (4 đích mới, số liệu ở PLAN Phase P7). Hồ sơ OpenSSF đã nộp ghi 11 đích,
> nay là 15: sửa ở lần cập nhật hồ sơ kế. Bước tiếp của P7: chờ winget (#21) và bản phát hành thứ hai để thử cập nhật thật từ 26.12.2401.

Danh sách duyệt theo lô (ADR-0014 mục 2.6 bộ quy ước v13.8.0): chỉ nhóm DỪNG (2.3) và nhóm C (2.5). Việc khác agent tự làm, kể cả PR
chạm tệp nhạy cảm (ADR-0014 2.1-2.2, hậu kiểm ghi ở "Đang thực hiện"). Phiên điều phối gom mục này khi chủ dự án hỏi.

| # | Việc | Nhóm | Rủi ro nếu để | Lệnh / cách làm |
| --- | --- | --- | --- | --- |
| ~~13~~ | ~~Posture lệch mốc 8 mục (OneDrive, Edge, EdgeWebView, TsuFiles)~~ - **xong 14/12/2026**: chủ dự án chạy `tsuguard posture --accept-baseline` sau khi agent kiểm chữ ký (7/8 Microsoft hợp lệ, `TsuFiles.exe` chưa ký); posture sạch, 8 mục đã hết | - | - | - |
| ~~14~~ | ~~PR Dependabot #52/#62 bị xếp MAJOR~~ - **xong 14/12/2026** (chủ dự án yêu cầu PR nâng cấp riêng): **#67** đã gộp (devDeps khay + Cargo.lock khay; gói kéo theo đổi major chỉ ở công cụ test: bcp-47 3, bcp-47-match 3, @oxc-project/types 0.161, r-efi 7), đóng #52/#62 | - | - | - |
| ~~0~~ | ~~Tạo ruleset `main-protection`~~ - **xong 14/12/2026** (chủ dự án chạy lệnh): id 29462651, active, bypass rỗng (`current_user_can_bypass: never`), chặn xoá/force-push, PR 1 duyệt + last-push approval, 7 check bắt buộc | - | - | - |
| ~~1~~ | ~~Khoá ký phát hành, Environment `release`, ruleset thẻ~~ - **xong 24/12/2026** (chủ dự án): Environment `release` (duyệt `nguyentrangtinhsu`, chỉ thẻ `v*`, quản trị không vượt), ruleset `release-tags` + `release-tags-admin-only`, `VT_API_KEY`. Khoá updater `tsuguard-updater-2026` do chủ dự án tự tạo bằng script chạy trong RAM trên máy làm việc này (chủ dự án chọn, thay vì thiết bị riêng), bản sao có mật khẩu đã mở thử được; lần tạo đầu bị bỏ vì chưa sao lưu được, chưa ký gì | - | - | - |
| ~~19~~ | ~~Công bố bản đầu 26.12.2401~~ - **xong 24/12/2026** (chủ dự án giao công bố, chấp nhận cờ báo nhầm của Trapmine và đã gửi thư cho hãng; theo dõi ở `docs/store/antivirus.md`) | - | - | - |
| ~~20~~ | ~~Bản kê phiên bản nhận bản mới (XD-0055)~~ - **xong 24/12/2026**: `Kenh phat hanh` lượt 51518517912 nâng kênh `github` lên 26.12.2401; kênh `scoop` nâng sau khi scoop-bucket #77 gộp (HD-0258); winget chưa có gói | - | - | - |
| 21 | winget `tsumind.TsuGuard` 26.12.2401: chủ dự án đã nộp 24/12/2026 (microsoft/winget-pkgs#516027), chờ Microsoft duyệt. Gộp xong thì `Kenh phat hanh` tự nâng kênh `winget`; agent thêm lệnh winget vào website và gửi phiếu WEB | Chờ bên ngoài | Chưa cài được bằng winget; tải trực tiếp và Scoop vẫn đủ | `gh pr view 516027 -R microsoft/winget-pkgs` |
| ~~24~~ | ~~Tạm sửa `project_roots` trên máy này~~ - **xong 29/12/2026**: 26.12.2701 tự mở rộng `~/projects`, daemon theo dõi 10 381 thư mục, không cần sửa cấu hình | - | - | - |
| ~~25~~ | ~~Đăng nhập Claude Code trên Windows~~ - **xong 29/12/2026** (chủ dự án): phiên thật đạt 3 tình huống | C | - | - |
| ~~26~~ | ~~Lấy tên hãng gắn cờ bộ cài 26.12.2701, gửi thư báo nhầm~~ - **xong phần Trapmine 30/12/2026**; thư gửi Rising bị máy chủ hãng từ chối (danh sách chặn), phiên điều phối tìm kênh khác (HD-0318) | - | - | - |
| 27 | Báo nhầm 26.12.2901: Microsoft đã nhận 30/12/2026 (mã `1c38b21c-46f9-436b-a440-73a81ac90caf`), chờ trả lời; đo lại VirusTotal 02/01 và 06/01/2027 | Chờ bên ngoài | Bản nháp giữ cờ Wacatac tới khi Microsoft gỡ | `docs/store/antivirus.md` mục 4 |
| 28 | Quyết định công bố Release nháp 26.12.2901 sau khi các hãng trả lời và đo lại VirusTotal | Chờ chủ dự án | Người dùng chưa nhận bản có cảnh báo cho agent (PT1) | Bấm "Reanalyze" trên VirusTotal rồi đo lại 02/01 và 06/01/2027 |
| 29 | Đổi mật khẩu tài khoản hỗ trợ eScan và xoá thư chứa mật khẩu cũ | C (chủ dự án) | Mật khẩu đã hiện trong lịch sử phiên agent; mức thấp | Phiếu XK-0014 |
| 22 | Phase PE: bật chế độ máy bay trên Windows, mở Tsu Guard và dùng thử vài phút, ghi lại có lỗi gì không | C (máy của chủ dự án) | Chưa có bằng chứng chạy được khi mất mạng hoàn toàn; phép đo qua proxy và chặn mạng đã đạt | Bật Airplane mode ⇒ mở khay ⇒ xem cảnh báo, quét thử ⇒ tắt Airplane mode |
| ~~23~~ | ~~Đăng nhập GitHub trong công cụ nộp hồ sơ OpenSSF~~ - **xong 26/12/2026**: chủ dự án đăng nhập, agent điền và nộp; hồ sơ 18734 đạt passing 100% | - | - | - |
| 2 | Hoàn tất phiếu XK của `quansu-xanuicam` và `app-la-ban` (chi tiết chỉ ở phiếu trong repo đó) | C (khoá ký) | Rủi ro khoá ký | Phiếu XK ở hai repo đó |
| ~~15~~ | ~~Thay khoá lịch sử và xem lại mốc tư thế sau lần cài lại Windows 22/12/2026~~ - **xong 24/12/2026** (chủ dự án giao, agent chạy): `history rekey` giữ khoá và lịch sử cũ, chuỗi toàn vẹn; chủ dự án xác nhận 8 mục lệch, `posture --accept-baseline`, quét lại sạch | - | - | - |
| ~~16~~ | ~~Git >= 2.54 và `tsuguard install --git`~~ - **xong 24/12/2026**: Git 2.56.1; bản phát triển cài vào `~/.cargo/bin/tsuguard` (`cargo install --debug --locked --path crates/tsuguard-cli`, để đường dẫn không phụ thuộc `target/` và chỗ đặt repo). Thử bằng secret giả: hook pre-push chặn khi đích là repo công khai, cảnh báo khi commit và khi đẩy tới đường dẫn trên máy | - | - | - |
| ~~17~~ | ~~Cấu hình người dùng còn khai repo này là Private dù đã Public (ADR-0016), nên đẩy secret mức cao chỉ bị cảnh báo~~ - **xong 24/12/2026**: `.tsuguard.toml` của repo khai `public` (ADR-0007 mục 4, repo chỉ siết), pre-push đã chặn | - | - | - |
| ~~18~~ | ~~Cài lại hook Claude Code của Tsu Guard~~ - **xong 24/12/2026** (chủ dự án chạy); gọi trực tiếp với secret giả: chặn prompt và lệnh `curl` gửi ra ngoài, nội dung sạch qua | - | - | - |
| ~~14b~~ | ~~P-1b: xác nhận kết quả đọc lại mã viết trên máy cũ~~ - **xong 24/12/2026**: chủ dự án chấp nhận, Phase P-1b đóng | - | - | - |
| ~~3~~ | ~~Nạp secret `CLOUDFLARE_API_TOKEN` vào Environment `production`~~ - **xong 24/12/2026** (chủ dự án nạp, hạn 30 ngày, đã vào sổ hạn): `guard.tsumind.com` lên mạng, phiếu `WEB-0048` gửi website chính | - | - | - |
| 4 | Cài `zsh` để test P5 `zsh_keeps_secret_line_out_of_history` chạy | C (`sudo`) | Test zsh tự bỏ qua | `! sudo apt install -y zsh` |
| 5 | Xoá `KMSP1CO_Setup_..._Activation.zip` (công cụ bẻ khoá, hay kèm mã độc) trong `Download` của điện thoại; tuỳ chọn "Free up space" `%USERPROFILE%\CrossDevice` (~1,7 GB) | C (điện thoại) | Mã độc quay lại qua đồng bộ điện thoại | Trên điện thoại / Explorer |
| 6 | Khuyến nghị: passkey/2FA GitHub + email từ điện thoại, thu hồi PAT/SSH key không dùng | C (2FA) | Chiếm tài khoản | Trên điện thoại |
| ~~7~~ | ~~Xác nhận ADR-0013 mục 2.4~~ - **chốt 14/12/2026** (chủ dự án ủy quyền agent chọn): GIỮ 2.4 - bản cũ chỉ khoá GIAO DIỆN khay, cổng Git/hook/daemon vẫn bảo vệ; lệch có chủ đích với APP_INTEGRITY 2.2 "dừng dịch vụ nền" vì với công cụ bảo mật, tắt lớp bảo vệ khi chưa cập nhật làm người dùng kém an toàn hơn (ADR-0013 mục 2.4.3) | - | - | - |
| ~~12~~ | ~~`docs/INCIDENT-RUNBOOK.md` khi repo Public~~ - **chốt 14/12/2026** (agent theo ủy quyền): GIỮ trong repo. ĐÍNH CHÍNH (rà độc lập PR #57): dòng 36 có mật khẩu dev của dự án UBND (trùng `.env.example` repo đó) ⇒ đã che khỏi HEAD 14/12/2026, coi như ĐÃ LỘ (lịch sử công khai từ commit 772fdeb), phiếu xoay ở `~/projects/ubnd/logs/handover` (XK). Phần còn lại: IOC (băm, IP máy chủ proxy, tên task) có ích cho người khác; lịch sử git đã công khai nên gỡ khỏi HEAD không thu hồi được, còn viết lại lịch sử thì bị cấm | - | - | - |
| ~~10~~ | ~~PR chuyển `tmp` của S5 sang `cache_dir()`~~ - agent tự duyệt theo ADR-0024 (phiếu HD-0047), làm 10/12/2026 | - | - | - |
| ~~11~~ | ~~Đồng ý `allow-git` tsulink (PR #43)~~ - **xong 04/12/2026** (chủ dự án đồng ý, đã gộp) | - | - | - |
| ~~9~~ | ~~Dọn nhánh đã gộp~~ - **xong 03/12/2026** (chủ dự án chạy lệnh xoá nhánh remote + cục bộ) | - | - | - |
| ~~8~~ | ~~Quyền gộp squash cho agent~~ - **xong 04/12/2026**: bộ quy ước `13.22.1` (phiếu HD-0003) thêm 6 quy tắc `gh pr merge --squash` vào mẫu, chủ dự án đã chạy `ap-mau-quyen.py --ghi` | - | - | - |

## Hàng đợi task (làm từ trên xuống)

Lộ trình chốt 26/11/2026 (chi tiết + checklist: `docs/PLAN.md` "Lộ trình tới khi xong"; phiếu
`logs/handover/20261126-02_lo-trinh-den-02-2027.md`). Một ngữ cảnh = một Phase; xong thì dừng, báo `/clear`.

**Chặng 1 - agent, trên máy hiện tại, cục bộ (ADR-0002), tới 02/2027:**

- [x] **Phase P1** - lõi phát hiện + `tsuguard scan` (ADR-0004 + ngưỡng mục 6) - xong 27/11/2026
- [x] **Phase P2** - S1 cổng Git + S2 hook Claude Code + install/uninstall (ADR-0005, ADR-0007) - xong 27/11/2026
- [x] **Phase P3** - daemon + thông báo (ADR-0003) + S4 theo dõi tệp + S8 định kỳ + HMAC lịch sử (ADR-0008) - xong 27/11/2026
- [ ] **Phase PB** - nhận diện + giao diện chuyên nghiệp (PLAN "Phase PB", gom 7 phiếu HD-0072/0084/0105/0126/0141/0162/0184). Cập nhật 14/12/2026:
      PB1-PB4 xong (PB4 PR #60 đã gộp: trạng thái tải/lỗi/rỗng, thanh tiêu đề theo Sáng/Tối, test DPI 100-200%, axe wcag22aa). PB5 PR #61
      (logo đầu trang trong suốt, ảnh khay thật `npm run chup-khay`, dây chuyền canh favicon/manifest website); còn ảnh trang bộ cài NSIS ⇒ PB7.
      PB6 còn job `nang-latest` ⇒ P7 (chưa có `release.yml`). PB7: mục Website XONG 14/12/2026 (đầu trang + favicon trên tab Edge thật, PR #69); phần Windows
      (trang bộ cài, Start menu, thanh tác vụ/Alt+Tab, khay 100/150/200% DPI, toast, "Cài đặt ⇒ Ứng dụng", Explorer, cửa sổ Sáng/Tối, favicon
      trên tab) cần thao tác trên màn hình Windows của chủ dự án (đổi DPI cần đăng xuất) ⇒ 👤 hoặc phiên có quyền điều khiển desktop.
- [x] **Phase P4a** - khay Tauri bản Linux/WSLg (chỉ build debug) - xong 02/12/2026
- [x] **Phase P5** - S3 shell, S5 publish, S6 clipboard opt-in + `PRIVACY.md` (ADR-0009) - xong 02/12/2026
- [x] **Phase P6** - S7 kiểm định kỳ, S8 đầy đủ, S9 chỉ báo - xong 02/12/2026
- [x] **Phiếu TG1** - xong 02/12/2026: rekey thật (20 mục cũ ghim vào #21, bản lưu chỉ-đọc `history.jsonl.pre-rekey-1796199763`
      + nhãn), ADR-0010, rà lịch sử, repo **Private** `tsumind-org/tsuguard`, CI Linux 5 check xanh, Dependabot. Gói Free ⇒
      KHÔNG có ruleset/secret scanning/CodeQL cho Private (ADR-0010 mục 3.1, lớp bù: gitleaks CI + chỉ đổi `main` qua PR xanh)
- [x] **Phase PN** - xong 02/12/2026 (PR #9): crypto-agility (lịch sử v2 + `alg`/`mac_alg`, tiêu đề tệp khoá, IPC `proto`,
      `[[allow]] fingerprint_alg`; ADR-0008 mục 7), 4 target fuzz 1 giờ sạch, THREAT_MODEL T-T8/T-W1/T-W2. SBOM ⏸ P7
- [x] **Phase PD** - xong 02/12/2026 (nhánh `feat/pd-an-toan-o-dia`, PR #10: CI xanh 5/5; chạm tệp nhạy cảm `scripts/check-standards.sh` + `.standards/` ⇒ 👤 chủ dự án duyệt, KHÔNG duyệt thay theo ADR-0005): bộ quy ước lên `v11.9.0`; cổng Git chặn tệp toàn
      byte 0 (D5); cảnh báo bí mật không mã hoá trên ổ ngoài/tệp nén (S4 + S7, mục lục ZIP/tar tự viết, fuzz `archive_list` 1 giờ: 4 194 238 lượt, 0 crash); S7 quét
      worktree phụ; `PRIVACY.md` v3 ⇒ đồng ý S6 cũ hết hiệu lực (chưa ai bật S6). Chạy thật: 3 phát hiện ⇒ phiếu XK ở repo khác (dưới)
- [x] **Phiếu UT1 + NB1R** - xong 03/12/2026 (PR #11): ARCHITECTURE/AGENTS/PLAN theo ADR-0009 (Website → Windows; Linux, macOS tạm
      dừng), ADR-0011 bản WSL (= mẫu chung ADR-0009 mục 2.4.1), `network-egress.json` + Phase PE; bộ quy ước `v12.1.0`, cổng 5f/5g đạt
- [x] **Phase P4b-dev** - xong 03/12/2026 (nhánh `feat/p4b-dev-khay-windows`): khay Windows bản dev chạy, biểu tượng trong khay,
      dữ liệu thật qua cầu nối `wsl.exe` ⇄ `ipc-relay` (ADR-0003 mục 7). Sau đó chặng 2 chờ XK3
- [x] **Phase P4b** - xong 03/12/2026 (nhánh `feat/p4b-windows-msvc`, PR #14): engine/CLI trên MSVC, 11 bộ test Windows gốc
      (`scripts/test-windows.sh`), S7 ACL Windows (ADR-0012: crate `tsuguard-winacl` là nơi DUY NHẤT có `unsafe` ⇒ agent rà
      sâu `crates/tsuguard-winacl/src/ffi.rs` khi duyệt PR theo ADR-0014 2.2), khay Windows qua IPC (AUMID ⇒ P7), P0-1/P0-3 trên Windows đã cài lại,
      `audit` Windows 8,3 s (tệp đám mây, T-D4), **`tsuguard.exe wsl install|uninstall|sync|status`** (ADR-0011 mục 5: chép qua
      stdin `wsl.exe`, kiểm sha256 trong WSL; `install --daemon` + `install --status`; chạy thật Ubuntu + Ubuntu-24.04, gỡ đúng từng
      byte; THREAT_MODEL T-W5). Ubuntu-24.04 có Git 2.43 ⇒ cổng Git không cài được ở đó (chưa cần). (⇒ "Chờ chủ dự án" #5) lần chạy cũ đã kéo ~1,7 GB vào
      `%USERPROFILE%\CrossDevice` (MAKET.zip 930 MB...) - muốn lấy lại chỗ: Explorer ⇒ chuột phải ⇒ "Free up space"; trong
      `Download` của điện thoại có `KMSP1CO_Setup_..._Activation.zip` (công cụ bẻ khoá kích hoạt, hay kèm mã độc) - nên xoá trên điện thoại.
      Ghi nhận: test `daemon.rs` S4 trượt ngưỡng 2 s khi máy tải cao (load 3,8 - cũng trượt trên mã trước thay đổi; chạy lại 1 312 ms)
- [x] **Phase PE - mục updater** - xong 03/12/2026 (nhánh `feat/pe-updater`, xếp chồng trên `feat/p4b-windows-msvc`): ADR-0013,
      `tsuguard-core::update` (JWS EdDSA, bản kê, chống phát lại/hạ cấp, chốt chặn kênh + nền tảng) + `tsuguard update status|check|install`
      (ureq/rustls, kho chứng chỉ OS, chỉ `UPDATE_HOSTS`, chỉ header `X-Tsu-App`); chạy thật Linux + Windows gốc với bản kê thật
      tsumind.com. `PRIVACY.md` lên **v4** ⇒ đồng ý S6 cũ hết hiệu lực (chưa ai bật). `keys::RELEASE` rỗng tới P7.
      Xác nhận ADR-0013 mục 2.4 ⇒ mục "Chờ chủ dự án" #7.
      Siết khoá 03/12 (yêu cầu chủ dự án): khoá dính + lệnh tương tác trả mã 4, bảo vệ vẫn chạy (commit 0e93df6).
      PR #15 ĐÃ GỘP vào `feat/p4b-windows-msvc` (0f8e35e)
- [x] **Phase PE - đo mạng** - xong 03/12/2026, PR #16 ĐÃ GỘP (03/12/2026, nhánh `feat/pe-updater`, **PR #16** base `feat/p4b-windows-msvc` - 👤 duyệt: chạm `PRIVACY.md` v5): `scripts/do-mang.sh` + kết quả trong PLAN Phase PE.
      CLI/daemon Linux + `tsuguard.exe` + updater: ĐẠT. Khay: ĐẠT theo hướng (d) - ADR-0014 (03/12/2026): khay chạy nền không
      WebView (pha nền 0/0/0), WebView2 chỉ sống khi người dùng mở cửa sổ; `PRIVACY.md` lên **v5** (đồng ý S6 cũ hết hiệu lực,
      chưa ai bật). Phiếu `20261203-KN6` gửi tsumind-standards (trường manifest cho thành phần HĐH).
      Còn lại của Phase PE: chế độ máy bay THẬT trên máy sạch (P7, chờ XK3). `/privacy` website đã xong cùng PW (PR #18).
      **Lỗi thật tìm được khi đo, đã sửa**: mốc neo lịch sử phía Windows dùng chung mọi bản cài ⇒ báo động giả "LỊCH SỬ BỊ
      SỬA" (ADR-0008 mục 8; mốc neo riêng `%LOCALAPPDATA%\TsuGuard\anchors\`) + đọc-kiểm không khoá ⇒ "cắt đuôi" giả khi đọc
      đúng lúc daemon ghi (nay khoá chia sẻ). Lịch sử thật đã chuyển đổi, toàn vẹn 84 mục.
      Sau khi merge: `cargo install --path crates/tsuguard-cli --locked` + `systemctl --user restart tsuguard` - agent đã làm
      03/12/2026 (nhóm A ADR-0014 2.5): daemon `active`, posture 0 IOC, 0 phát hiện mới
- [x] **Phiếu RQ1** - xong 03/12/2026: sau = mọi số 0, `--cong` đạt; Dependabot alerts + security updates BẬT; ruleset/secret
      scanning/PVR không có trên Private Free (lớp bù ADR-0010); người duyệt có quyền admin
- [x] **Phase PW** - xong 24/12/2026: `guard.tsumind.com` lên mạng, LCP 1,5 s, phiếu `WEB-0048`. Ghi chép cũ (03/12/2026, nhánh `feat/pw-website` xếp trên `chore/sync-v13.3.0`): `website/` dựng xong, mọi cổng cục bộ
      đạt (check-dist 0, axe 6 trang × 2 chế độ 0, giao diện 0, audit 0, JS 9,4 KB). Lúc đó còn: deploy (chặn bởi ADR-0010/XK3 + 👤 token
      tầng 0), đo LCP trên bản thật, phiếu `WEB` khi ra mắt, lớp bản sắc `guard` (phiếu `20261203-KN8`).
- [~] Phiếu **HD4R** (huy hiệu chi phí 0): mục 1-3 xong 03/12/2026 (PR #18); mục 5 sync `13.5.0` khi phát hành
- [~] Phiếu **FM1** (phông mã + lớp `guard`): mục 3-4 đã đạt; mục 1-2 khi bộ quy ước **13.6.0** phát hành (PR #212) ⇒ sync,
      `data-product="guard"`, bỏ lệch B.4
- [x] Phiếu **KN6R** - xong 03/12/2026: sync `v13.4.0`, `os_components` webview2 trong `network-egress.json`
- [x] **Phiếu HD3** - xong 03/12/2026: sync bộ quy ước `v13.3.0` + `workflow_dispatch` cho CI (nhánh `chore/sync-v13.3.0`, chạm
      `.standards/` + workflow); PR #11, #12, #14 chạm tệp nhạy cảm (từ 03/12 agent tự duyệt theo ADR-0014); #13 gộp theo thứ tự chuỗi
- [x] Phiếu HH1 (kế hoạch huy hiệu) xong 03/12/2026; C10/C11 `không áp dụng: có phí` (chủ dự án: mục tiêu mọi dự án 0 đồng)
- [x] Job CI Windows MSVC - xong 03/12/2026 (PR #23, chủ dự án yêu cầu): `windows-2025` chạy clippy workspace + `cargo test
      --workspace` (gate.rs với Git for Windows 2.56.1 của runner, 10/10) + clippy khay, ~7 phút; chỉ chạy khi PR chạm mã Rust/khay/CI
      (job `windows-can`), push `main`, chạy tay - tiết kiệm phút gói Free (Windows x2). Lần chạy đầu bắt **3 lỗi thật** chỉ lộ trên
      Windows: checkout CRLF ⇒ bộ luật nhúng lệch mã băm ghim + mẫu bash/pwsh thiếu khối bọc phát hành (sửa: `.gitattributes`
      `eol=lf`); `audit` không nhận ra khoá ký do git theo dõi khi đường dẫn là tên ngắn 8.3 (sửa: chuẩn hoá trong `in_repo`);
      nhãn `cargo publish` in `src\lib.rs` (sửa: dùng `/`)

- [x] **Phase PK** (ADR-0015, xong 04/12/2026): **PK1 xong 03/12/2026** (nhánh `feat/pk1-tsubak`): crate `crates/tsuguard-tsubak` = bản chép
      NGUYÊN module `tsubak` của tsulink `75b244a` (Apache-2.0, `SOURCE.md` ghi sha256 + 4 chỗ sửa; test `tests/nguon_ghim.rs`
      ghim 9 tệp nguyên). 36 vector chéo + 23 test nhập/xuất/zip bom/đường dẫn thoát xanh (1 test bộ nhớ 1 GiB `#[ignore]` như
      nguồn); clippy/deny/audit/machete đạt; 3 target fuzz `tsubak_*` thêm vào `fuzz/run.sh`, chạy 10 phút/target: open 758 312, inner 190 457, payload 2 699 705 lượt, 0 crash. Phiếu `20261203-KN10` gửi tsulink
      (đề xuất tách crate `tsubak` không mạng). PR #28 xanh 9/9 (PK2 = PR mới trên `feat/pk2-xuat`; PR #29 đóng do commit cũ bị GitGuardian báo dương tính giả mật khẩu thử, đẩy ép bị chặn), agent đã rà làn B (`.gitleaksignore` 8 dòng vector công khai,
      LICENSE/NOTICE Apache-2.0); bộ phân loại quyền chặn lệnh Approve/gộp ⇒ chủ dự án chạy, **PR #28 ĐÃ GỘP 03/12/2026** (ffa9ae5).
      **PK2 xong 03/12/2026** (nhánh `feat/pk2-xuat` xếp trên PK1): `tsuguard export --out TỆP [--no-encrypt] [--overwrite] [--json]`,
      mật khẩu chỉ qua stdin (terminal ⇒ từ chối), danh sách CHO PHÉP (lịch sử + bản lưu, `alerts.json` từ SQLite, đồng ý, bypass,
      báo cáo, `config.toml`, `ioc/`), không khoá/mốc neo/`update/`/`backups/`; ghi 600 nguyên tử; `export` vào `allowed_when_locked`;
      `PRIVACY.md` **v6** (đồng ý S6 cũ hết hiệu lực, chưa ai bật); THREAT_MODEL T-I10; test `tests/export.rs` (xuất ⇒ nhập khớp từng
      byte, sai mật khẩu, mật khẩu yếu không ghi tệp). Chạy thật: 8 tệp, 25 KB, 600.
      **PK3 xong 03/12/2026** (nhánh `feat/pk3-khay-kiem-phien-ban`, ADR-0015 mục 5): lõi đếm `k` theo `recent` (HD9R), `update
      check --json` thêm `behind`/`badge`; khay `update_gate.rs`: CLI đường dẫn cố định, kiểm lúc khởi động/mở ≥ 30 phút/6 giờ,
      biểu tượng khay + tooltip + mục menu đầu + overlay thanh tác vụ theo bộ huy hiệu CHUNG (`scripts/ghep-huy-hieu-khay.sh`,
      tái lập từng byte), `-hc`, vi/en; lệnh `update_gate`/`update_now`/`export_data` (ACL 10 lệnh); THREAT_MODEL T-U5. Test: lõi 4
      ca huy hiệu, khay 7 test, clippy Linux + Windows (cargo-xwin). Thử thật Windows bằng CLI giả: đỏ/vàng/`k` = 0 đạt (overlay
      + tiêu đề cửa sổ; biểu tượng khay nằm vùng ẩn ⇒ chủ dự án xem bằng mắt khi tiện). **PR #32 ĐÃ GỘP 03/12/2026** (c7b4e1e; duyệt qua
      `duyet-pr.py`); CLI đã cài lại + daemon khởi động lại (`active`). CI lần đầu đỏ (huy hiệu trong `icons/` do `tools/brand` sở hữu ⇒
      chuyển `badges/`) ⇒ phiếu **KN-0001** gửi bộ quy ước. **PK4 xong 04/12/2026** (nhánh `feat/pk4-modal-khoa-xuat-du-lieu`, ADR-0015 mục 6): modal khoá vi/en nguyên văn (lõi
      `lock_text_in`, test so bảng `APP_INTEGRITY` 2.2), hộp xuất dữ liệu (hộp chọn nơi lưu mở từ Rust, không quyền `dialog:*` cho
      WebView), mục "Dữ liệu" ở cửa sổ chính, sửa lỗi PK3 đọc JSON nhiều dòng; THREAT_MODEL T-U6; Playwright 20 + axe 0 lỗi.
      👤 khi tiện: thử hộp chọn nơi lưu thật trên khay Windows. **PK5 xong 04/12/2026** (nhánh `feat/pk5-do-mang-khay`): `do-mang.sh khay` tiêu chí ADR-0015 mục 5 (hai proxy, pha nền ≥ 1 và chỉ E1 của CLI con, 0 WebView2), `network-egress.json` `update_clients`, sửa lỗi mã thoát luôn 0; đo thật `tat-ca` ĐẠT. **Nghiệm thu PK xong 04/12/2026** (nhánh `feat/pk-nghiem-thu`): `scripts/doi-chieu-tsubak.sh` - `.tsubak` của Tsu Guard mở bằng `tsulink` thật và ngược lại, có/không mã hoá ⇒ ĐẠT (thử âm bắt lệch); mẫu hợp đồng chung `testdata/hop-dong/` cho `update check --json` (test CLI + test khay cùng đọc; thử âm: sửa mẫu ⇒ cả hai đỏ). Chuỗi bản kê ký thật ⇒ khay ⏸ P7 (`keys::RELEASE` rỗng). Sửa kèm lỗi test chập chờn có sẵn `Text file busy` (ETXTBSY: luồng test khác fork thừa hưởng fd ghi script giả) - helper `ghi_thuc_thi` ghi qua tiến trình con (`tsuguard-agent/src/test_support.rs`, `tsuguard-cli/tests/common/mod.rs`), AKB ISS-20261204-0113-78c3. Phiếu KN-0003 (gửi bộ quy ước) ĐÃ XỬ LÝ ở v13.18.1 (`update_clients` + bẫy `{ } | tee`) ⇒ sync khi tiện. ⇒ **Phase PK xong**; việc kế: Phase PE/PW/P7 đều chờ XK3 - chọn việc không chặn (sync bộ quy ước 13.18.1)
- [x] **Phiếu DP-0003** (04/12/2026, nhánh `feat/dp-0003-cap-nhat-mot-cham` xếp trên `chore/sync-v13.20.0`): sync `13.22.0`, bảng vị trí `docs/ARCHITECTURE.md` mục 8, `app-integrity.json` (`install_scope`), lập **Phase DP-0003** trong PLAN (đổi đường dẫn + chép, cài ngầm, test (a)-(e)) ⇒ việc kế: làm Phase DP-0003 (không cần XK3, trừ kiểm tay ở P7). Bộ quy ước `13.22.1` (HD-0003, mẫu quyền gộp squash) đã phát hành + chủ dự án đã áp lên máy ⇒ sync `13.22.1` ở Phase DP-0003
  - 04/12/2026 mốc 1 (nhánh `feat/dp-0003-vi-tri-du-lieu`, PR riêng theo `INSTALL_LOCATIONS.md` 6.3): `paths.rs` sang `TsuMIND\TsuGuard`
    (`Data`/`Cache`) + `tsumind/tsuguard`, `cache_dir()`; chép một lần `migrate.rs` (gọi đầu `main`); mốc neo WSL cũ nhận lại
    (`keystore::windows_anchor_for`); test Linux + Windows gốc; sửa test Windows có sẵn `van_ban_khoa_khop_nguyen_van_bo_quy_uoc`.
    Phiếu XD-0001 gửi bộ quy ước (`~/.config/tsumind/<sp>` chung gốc với `.env` máy agent). **Việc kế**: sau gộp - dừng daemon cũ, cài lại
    CLI, khởi động daemon, kiểm chép thật (posture 0 IOC, lịch sử toàn vẹn) ⇒ rồi PR 2: cập nhật một chạm 2.7 + test (a)-(e)
  - 04/12/2026 mốc 2: PR #39 gộp; chép thật WSL + Windows gốc đạt (sửa `migrate::SHARED` ở nhánh `fix/dp-0003-chep-windows-co-anchors`).
    Phiếu KN-0005 (tsulink tách crate `tsubak`) tiếp nhận - làm sau DP-0003 khi có thẻ tsulink `v0.11.0`.
    **Việc kế**: PR 2 cập nhật một chạm `APP_INTEGRITY.md` 2.7 + test (a)-(e) ⇒ `silent_update`; PR nhỏ `tmp` S5 sang `cache_dir()` (chờ chủ dự án, mục #10)
  - 04/12/2026 mốc 3 (nhánh `feat/dp-0003-cap-nhat-ngam`): cập nhật một chạm 2.7 (lõi `update::apply`, CLI `install --progress-json` +
    `update finish`, khay modal tiến trình/Huỷ/Thử lại/Tải thủ công), test (a)-(e), `silent_update: true`, THREAT_MODEL T-T11, PRIVACY
    (giữ v6), ARCHITECTURE mục 8. Cổng 5e đạt. Kiểm tay gói NSIS thật ⇒ P7. Lưu ý: `daemon::r4_alert_latency` đỏ chập chờn khi máy tải
    nặng (load 23: 2133 ms > 2 s), không liên quan. **⇒ Phase DP-0003 xong.** Tin từ phiên bộ quy ước: XD-0001 chốt phương án A
    (v13.24.0, không sửa đường dẫn); `INSTALL_LOCATIONS` 1.1.0 mục 5 thêm test "hàm xuất/sao lưu từ chối đường dẫn ngoài `<sp>/` (`..`,
    liên kết tượng trưng)" ⇒ **Việc kế**: PR sync bộ quy ước `v13.24.1` + đối chiếu mục 5 với `export`/`migrate`; PR nhỏ `tmp` S5 (#10)
  - 04/12/2026 (nhánh `chore/sync-v13.24.1`): sync `13.24.1` (cổng đạt, 7 lưu ý như cũ); đối chiếu `INSTALL_LOCATIONS` 1.1.0 mục 5 tìm
    **2 lỗ thật**: `export` và `migrate::merge_shared` gọi `read_dir` trên thư mục con (`reports/`, `ioc/`, `anchors/`) không kiểm liên kết
    tượng trưng ⇒ đọc được tệp ngoài `<sp>/`. Sửa: `export::inside` (chỉ tên thường, không chặng nào là liên kết) cho mọi đường dẫn xuất,
    `merge_shared` bỏ thư mục con là liên kết; 3 test mới, thử âm đỏ. APP_INTEGRITY 2.3.0 mục 2.7.1 (mô tả gói ký): `release.json`
    (ADR-0013) đạt thực chất, lệch khuôn tên tệp/trường `arch` ⇒ thêm mục vào PLAN P7 (chưa phát hành, không gấp). **Việc kế**: KN-0005 (tsulink đã có thẻ `v0.11.0`, commit 3bfd5c5) ⇒ đổi
    `crates/tsuguard-tsubak` sang phụ thuộc git ghim; PR nhỏ `tmp` S5 (#10)
  - 04/12/2026: PR #42 GỘP (591cfaa; CI Windows lần đầu đỏ: hàm test chỉ dùng trên unix ⇒ `#[cfg(unix)]`).
    **Phiếu KN-0005** (nhánh `refactor/kn-0005-tsubak-tu-tsulink`): gỡ `crates/tsuguard-tsubak`, dùng `tsubak` của tsulink ghim
    `rev` 3bfd5c5 (thẻ v0.11.0), `deny.toml` `allow-git` chỉ repo tsulink; vector chuyển `testdata/tsubak/` + test
    `tsuguard-cli/tests/tsubak_vector.rs` (API công khai, thử âm đỏ); `doi-chieu-tsubak.sh` so tsulink cục bộ ⇄ bản ghim ĐẠT; ADR-0015
    mục 7. Phiếu **DP-0005** (tuyên bố liên tục khoá ký) ⇒ không áp dụng (chưa phát hành, chưa có khoá - ADR-0010), đã đóng.
    PR #43 GỘP (e45eab4), làn B, đã rà: `.gitleaksignore` chỉ thêm vector công khai, LICENSE/NOTICE chuyển chỗ, `allow-git` chỉ
    repo tsulink + bắt buộc `rev` (chủ dự án đồng ý). Cài lại CLI, daemon `active`, posture 0 IOC.
    Sync bộ quy ước `13.26.0` (nhánh `chore/sync-v13.26.0`): mã winget đổi thành `tsumind.TsuGuard` (`PACKAGING.md` 1.5.0).
    PR #44 GỘP (7c98997, chủ dự án chạy lệnh gộp), làn B, đã rà: `scripts/check-standards.sh` trùng byte thẻ `v13.26.0`, chỉ thêm kiểm tra.
    **Việc kế** (dừng 04/12/2026, chủ dự án khởi động lại WSL): trên nhánh `fix/s5-tmp-cache-dir` (mới có commit STATE này, CHƯA sửa mã) đổi `tmp`
    của S5 ở `crates/tsuguard-cli/src/publish.rs` sang `cache_dir()`, mở PR, chủ dự án duyệt (#10). Phase PE/PW/P7 chờ XK3
  - 10/12/2026 (nhánh `fix/s5-tmp-cache-dir`): tệp tạm S5 chuyển sang `cache_dir()`; clippy đạt, test đạt trừ `r4_alert_latency` (2205 ms,
    load 21). **Việc kế**: sync bộ quy ước `13.78.0` rồi xử lý phiếu HD-0007/0018/0029/0047/0072/0084/0105/0126/0141/0162 (HD-0029, 0072, 0105 trước)

- [x] **Sync bộ quy ước `v13.20.0`** - xong 04/12/2026 (nhánh `chore/sync-v13.20.0`): cổng đạt (7 lưu ý, đều ở `.standards/` hoặc `.npmrc` đã miễn trừ); cổng đăng nhập (bản mới) nghi 2 ô mật khẩu ở `apps/tray/src/Gate.tsx` = mật khẩu mã hoá tệp `.tsubak` khi xuất, không phải đăng nhập ⇒ khai `.central-login-allow`; 13.20.0 (team `maintainers`) không áp dụng: repo không có CODEOWNERS/`config/ban-quyen.json`; `tsu-phieu don --kiem` 0 phiếu; 2 quy tắc quyền ở "Chờ chủ dự án" #8 qua `kiem-quyen-claude.py --quy-tac` = đúng khuôn. Việc kế: Phase PE (máy bay thật), PW (deploy), P7 đều chờ XK3
      Phiếu **HD9R** (03/12/2026, bộ quy ước 13.14.0 - PR tsumind-standards#229 chờ phát hành): cách đếm vàng/đỏ theo trường
      `recent` của bản kê (thiếu ⇒ vàng), dùng `templates/update-badge/` (`ghep-huy-hieu.mjs`, ICO overlay thanh tác vụ) ⇒ áp ở
      **PK3** sau khi sync 13.14.0 - ĐÃ ÁP ở PK3 (03/12/2026); còn `app-integrity.json` `update_gate.badge` ở P7

**Bảo vệ trên máy này (cài thật 02/12/2026, agent theo ủy quyền toàn phần của chủ dự án):**

- [x] Binary dùng riêng `~/.cargo/bin/tsuguard` (`cargo install --path crates/tsuguard-cli --locked`; không phải bản phát hành -
      ADR-0011 mục 4). Cập nhật sau mỗi lần merge: chạy lại lệnh đó rồi `systemctl --user restart tsuguard`
- [x] `~/.config/tsuguard/config.toml` (600): `project_roots = ["~/projects"]` + 11 repo PRIVATE (kiểm `gh`) khai `private`; remote
      khác ⇒ public (siết). Repo đổi sang Public ⇒ XOÁ dòng tương ứng
- [x] Hook Claude Code (S2) trong `~/.claude/settings.json` (PreToolUse + UserPromptSubmit, 51 ms/lần, lỗi nội bộ ⇒ cho qua; noleak-guard giữ
      nguyên); gỡ: `tsuguard uninstall --claude`
- [x] Daemon `systemd --user` `tsuguard.service` enable + chạy: S4 theo dõi 316 thư mục `~/projects`, S8 posture định kỳ (0 phát hiện),
      ~12 MB RAM; toast Windows thử 1154 ms (đã hiện)
- [x] Cổng Git (S1) cài 02/12/2026 sau khi chủ dự án nâng Git WSL lên 2.56.1 (PPA git-core): `[hook "tsuguard"]` pre-commit + pre-push
      trong `~/.gitconfig`; commit vô hại qua (44 ms), `gate.rs` 10/10 với Git hệ thống; posture "đủ ≥ 2.54, đã cài". Tắt một repo:
      `git config hook.tsuguard.enabled false`; gỡ: `tsuguard uninstall --git`
- [ ] Bảo vệ phía Windows gốc (`tsuguard.exe`, khay Windows): P4b/P7, sau khi XK3 đóng (ADR-0010)

**Chặng 2 - sau khi cài lại Windows (dự kiến 02/2027):**

- [ ] P-1 phần còn lại (⇒ "Chờ chủ dự án" #1): runbook A (ngắt mạng), B (xoay bí mật từ thiết bị sạch), C (cài lại), khoá ký mới
- [x] P-1b chuyển mã sang máy sạch - xong 24/12/2026 (ADR-0016, ADR-0017; chi tiết PLAN Phase P-1b)
- [ ] P4b build Windows MSVC + khay Windows; PW website `guard.tsumind.com`; P7 đóng gói, ký số (macOS = GĐ3)

- [x] Đồng bộ bộ quy ước: lên thẳng v11.1.0 ngày 02/12/2026 (phiếu NN1). `check-standards.sh` đạt (1 lưu ý ở
      `.standards/`), `check-central-login.sh` không nghi vấn - Tsu Guard Hạng C, không đăng nhập ⇒ không cần phiếu
      RA_SOAT_DANG_NHAP.

**Chờ chủ dự án (không chặn chặng 1):**

- [x] Bản WSL phân phối bằng kênh nào? ⇒ **ADR-0011** (02/12/2026, agent theo ủy quyền toàn phần): ELF musl đi kèm gói Windows đã ký,
      `tsuguard.exe wsl install` đặt vào WSL; KHÔNG asset/gói Linux riêng

- [ ] (⇒ "Chờ chủ dự án" #2) Hai phiếu XK ở `quansu-xanuicam` và `app-la-ban` (02/12/2026) còn mở; chi tiết chỉ ở phiếu trong repo đó.
      Khoá ký: agent không xoay

- [ ] 👤 (câu (1) và (2) dưới đây đã được phiên điều phối trả lời thay theo ủy quyền của chủ dự án - phiếu TG1: rekey CÓ,
      gỡ một phần ADR-0002. TG1 mục 4: ổ WSL KHÔNG bị xoá khi cài lại ⇒ khoá ký/token trước 29/11 còn nguyên, giai đoạn B CHƯA
      làm - phiếu tsumind-standards XK3; khoá ký/build phát hành/Public giữ cấm tới khi XK3 đóng) **Windows đã cài lại 29/11/2026** (agent kiểm `systeminfo` 02/12; posture 0 IOC, task `\infatica` đã hết). Cần chủ
      dự án: (1) xác nhận rồi cho chạy `tsuguard history rekey --confirm-lost-key` (khoá DPAPI cũ mất; đến lúc đó posture
      KHÔNG ghi lịch sử); (2) cho biết giai đoạn A/B (xoay bí mật từ thiết bị sạch) đã làm chưa và có gỡ chặn ADR-0002 /
      sang chặng 2 sớm hơn 02/2027 không. Mốc posture cũ "11" không còn dùng - mốc mới 0.

- [x] Gói GitHub: chốt 02/12/2026 (agent theo ủy quyền) giữ Free + lớp bù, sau XK3 + P-1b chuyển Public - ADR-0010 mục 3.2
- [x] Git test ≥ 2.54: dựng lại 02/12/2026 (`~/.local/opt/git-2.56.1`, chữ ký + sha256 khớp); `gate.rs` 9/9 xanh cục bộ và trên
      CI. Script thêm máy chủ/khoá dự phòng (PR #7) vì kernel.org trả 502 chập chờn
- [ ] Cài `zsh` (⇒ "Chờ chủ dự án" #4): cần mật khẩu sudo ⇒ chủ dự án gõ `! sudo apt install -y zsh` (agent không có/không nên có sudo); tới lúc đó
      test `zsh_keeps_secret_line_out_of_history` (P5) tự bỏ qua
- [x] Soát giao diện khay 02/12/2026 bằng ảnh chụp Playwright sáng/tối (dữ liệu giả): bố cục, tiếng Việt, DD/MM/YYYY, tương
      phản ổn; sửa mock không nhất quán (PR #7). Còn tuỳ chọn 👤: `cd apps/tray && npm run tauri dev` với daemon thật
- [x] `cargo-machete` 0.10.1 cài 02/12/2026: không có phụ thuộc thừa
- [~] (thử 02/12/2026 kênh toast trả về 1154 ms; chủ dự án xác nhận bằng mắt khi tiện) Xác nhận bằng mắt toast đã hiện (ADR-0003 mục 5): chạy `cargo run -q -p tsuguard -- agent test-notify`
- [x] (02/12/2026 đã cài, xem "Bảo vệ trên máy này") Có cài daemon thật (`tsuguard daemon --print-unit` ⇒ `~/.config/systemd/user/tsuguard.service`) và khai
      `[posture] project_roots` không (mặc định KHÔNG, như P2)
- [x] (02/12/2026 chủ dự án nâng lên 2.56.1) Nâng Git WSL ≥ 2.54 (`ppa:git-core/ppa`, cần sudo) - chỉ cần khi CÀI THẬT cổng Git (Git hệ thống vẫn 2.53;
      test P2 dùng bản tự build `~/.local/opt/git-2.56.1`)
- [x] (02/12/2026 đã cài S2 + daemon; S1 chờ nâng Git) Có cài thật Tsu Guard lên máy này trước 02/2027 không (`tsuguard install`; mặc định KHÔNG - PLAN P2 ⏸).
      Nếu có: khai báo remote private trong `~/.config/tsuguard/config.toml` (`[[policy.destination]]`), vì remote chưa
      khai báo bị xử như public (ADR-0007)
- [ ] Khuyến nghị (⇒ "Chờ chủ dự án" #6, không bắt buộc) trong lúc chờ 02/2027: từ điện thoại bật passkey/2FA GitHub + email, thu hồi PAT/SSH
      key không dùng; tránh đăng nhập tài khoản mới trên máy này

## Mã băm commit cuối mỗi Phase (đối chiếu khi chuyển máy, ADR-0002 mục 6)

| Phase | Commit | Ngày |
| --- | --- | --- |
| P0a | 772fdeb | 26/11/2026 |
| P1a | d5f90c3 | 26/11/2026 |
| P0b | 304064a | 26/11/2026 |
| P1 | 8e55fce | 27/11/2026 |
| P2 | 6639774 | 27/11/2026 |
| P3 | 26cbedb | 27/11/2026 |
| P4a | 7d45dc1 | 02/12/2026 |
| P5 | aaa8c6e | 02/12/2026 |
| P6 | f5f55e8 | 02/12/2026 |
| TG1 (push đầu lên `origin/main`) | b4e01dd | 02/12/2026 |
| PN (commit mã, PR #9) | 30ac95d | 02/12/2026 |
| PD (commit mã, PR #10) | 2e08a93 | 02/12/2026 |

## Đang thực hiện

- 24/12/2026 - **Đã gộp #85, #86, #87, #88, #89** (đồng bộ 13.128.0; Phase TM: AGPL, gỡ GitHub/ủng hộ, chỉ tiếng Việt; walkdir 3.1.1 +
  rusqlite 0.44; P7: mô tả gói 2.7.1 + `release.yml`; công cụ website). CI nay chạy cả test khay và cài/gỡ ngầm bộ cài thử trên Windows.
  Thêm `fuzz-git.yml` (fuzz ngắn + ma trận Git, hằng tuần). `release.yml` chưa chạy lần nào. `scripts/do-mang.sh linux` đo lại 24/12/2026: 0 gói IP, ĐẠT. Phần còn lại của PLAN chờ hàng 19, 20 và phần ảnh Windows PB7 cần chụp màn hình (👤 màn hình),
  đo chế độ máy bay PE (👤). **Bước tiếp**: gộp PR phát hành 26.12.2401 (đã ghim khoá,
  đặt phiên bản) ⇒ đẩy thẻ, theo dõi `release.yml`. Đề nghị 👤 thêm check "Cổng kiểm quy ước" vào ruleset `main-protection`.

- 14/12/2026 (khuya) - **Rà 20 phiếu cũ** trong `logs/handover/`: ĐÓNG 10 (AV1 ⇒ mục P7, QR1, UI2 - đo CLS 0-0,042, 02, GH1, 06,
  HD9R, DP-0003, HD-0047 - sửa `AGENTS.md` B.5 theo ADR-0024); ĐANG XỬ LÝ 10 (TM7 + HD-0007 + HD-0018 ⇒ **Phase TM** mới trong PLAN; HD-0029
  ⇒ P7; 7 phiếu PB ⇒ đóng khi PB7 xong). GH1: **secret scanning 16 → 0** (khoá mẫu công khai trong allowlist gitleaks v8.30.1, trùng từng
  byte - `false_positive`); **CodeQL 5 → 0** (sửa regex test + chốt namespace `do-mang-helper.py`; 2 FFI `winacl` dương tính giả, 2 Python
  `used in tests`). Chạy lại `scripts/do-mang.sh linux` sau chốt namespace: **0 gói IP mọi lệnh** (đạt mục chính) nhưng báo KHÔNG ĐẠT vì
  mã thoát lệch: lượt có mạng interop WSL lỗi lúc máy tải ~20 (`history` 2, `schtasks` lỗi); lượt máy bay `posture` thấy 115 task Windows
  "mới" (nghi trong namespace không đọc được mốc vừa `--accept-baseline`) ⇒ **cần điều tra + đo lại khi máy rảnh** trước khi P7.
  Việc kế (chọn một): việc đo lại trên, Phase TM (không chặn) hoặc PB7 ảnh Windows (👤).

- 14/12/2026 (tối) - PR #67 (thay #52/#62, phụ thuộc khay) và **PR #69** đã gộp: PB7 ảnh favicon trên tab (`npm run chup-favicon-tab`,
  chưa ổn định khi máy tải cao - ghi ở PLAN) + sửa test e2e chập chờn (axe `finishRun` treo ⇒ `setLegacyMode(true)`, helper
  `apps/tray/e2e/axe.ts`; AKB ISS-20261214-2136-5b1f). Việc kế của PB: ảnh Windows PB7 (👤 màn hình) rồi đóng 7 phiếu HD.

- 14/12/2026 - **Dọn PR Dependabot**: #45 (actions, làn C, rà độc lập opus ĐẠT) đã gộp; #53 ⇒ thay bằng **#63** (đã gộp): nhóm cargo-minor
  + rustls 0.23.49 đánh dấu `ring::default_provider` lỗi thời ⇒ giữ `ring` có lý do (ADR-0013 mục 4.1, `#[expect(deprecated)]`); #47 ⇒
  thay bằng **#64** (đã gộp): windows-sys 0.101.0 cho `tsuguard-winacl`, đã so mã sinh (cùng chữ ký/bố cục). CLI cài lại, daemon `active`.
  #52/#62 chờ chủ dự án (mục 14). PE còn mục máy bay THẬT (chờ XK3/P7); PB7 còn favicon trên tab + toàn bộ ảnh Windows (👤 màn hình).

- 03/12/2026 - **Phiếu DP-0001.tsuguard** (ADR-0017, nhánh `chore/dp-0001-sync-13.15.0`): sync bộ quy ước `v13.15.0` (gồm 13.14.0 ⇒
  mở khoá PK3/HD9R); Phase trùng id đổi thành `P-1r`; cổng 5k ĐẠT, 0 phiếu dọn. Từ 04/12/2026 phiếu mới cấp mã bằng `tsu-phieu moi`.
  Bước kế: gộp PR rồi **PK3** (khay Rust, dùng `templates/update-badge/`).

- 03/12/2026 - **Phase PK mở** (ADR-0015, nhánh `docs/pk-khay-kiem-phien-ban`): chủ dự án chọn "chỉ báo ở khay" + yêu cầu quy tắc
  toàn hệ huy hiệu chấm than vàng/đỏ ⇒ phiếu `20261203-HD9` đã đặt ở bộ quy ước + nhắn `tsudev-standards-87`. Xuất dữ liệu = `.tsubak`
  chép từ tsulink (ủy quyền chọn phương án). Bước kế: **PK1** (crate `tsuguard-tsubak`).

- 03/12/2026 - **P7 mục `wsl` kiểm kiến trúc** (nhánh `feat/p7-wsl-kiem-kien-truc`): Phase PE chỉ còn "chế độ máy bay THẬT trên máy sạch"
  (chặn bởi XK3) ⇒ làm mục P7 không cần khoá ký. `wsl install|sync` so `uname -m` của bản WSL với `e_machine` của ELF trong gói, lệch ⇒ bỏ
  qua, báo "chưa hỗ trợ <arch>"; test `other_arch_distro_is_skipped_without_placing`, `elf_arch_reads_machine`. Workspace test + clippy
  xanh cục bộ. Mục P7 còn làm được trước XK3: CI dựng musl (chỉ CI, không phát hành), khay kiểm bản kê 6 giờ/lần.

- 03/12/2026 - **KN5R khép**: sync bộ quy ước `v13.10.1` (nhánh `chore/kn5r-sync-13.10.1`, sửa LO5) ⇒ cổng 5j chạy bằng
  `.standards/scripts/check-kien-truc-phu.sh` trong repo, ĐẠT; `check-standards.sh` rc 0 (7 lưu ý cũ).
- 03/12/2026 - **Phiếu KN5R** xong (nhánh `chore/kn5r-standards-13.10.0`): bộ quy ước `v13.10.0`, `docs/vi/PHAT-TRIEN.md` (target x64,
  vòng Debug x64), ARCHITECTURE mục 6 "chỉ x64", PLAN P7 thêm kiểm `uname -m` bản WSL (máy ARM). Cổng 5j đạt khi chạy bản trung tâm;
  bản sao trong repo thiếu `check-kien-truc-phu.py` do lỗi sync ⇒ phiếu `20261203-LO5` bộ quy ước, sync lại khi có bản sửa.
- 03/12/2026 - Hậu kiểm làn B (ADR-0014 2.2 điểm 5):
  - PR #21, làn B, đã rà: `.standards/` khớp MANIFEST v13.8.0; `check-dist.mjs` chỉ thêm kiểm (regex `<html>` nới nhưng vẫn buộc
    `data-theme`); ngoài nhóm DỪNG. Approve do chủ dự án chạy dòng `!` (bộ phân loại chặn agent), agent gộp (f7f61c5).
  - PR #14, làn B, đã rà: đổi gốc → `main` (hai merge giữ cây trùng byte); workflow chỉ thêm job + `workflow_dispatch`, action cùng SHA
    đã ghim, không `permissions`/`secrets`/trigger mới; `unsafe` chỉ `tsuguard-winacl/src/ffi.rs` (đọc DACL, `SAFETY` đủ; 2 điểm nhỏ
    cho P7: SID không kiểm `GetLengthSid` theo `AceSize`, ACE object 5/6 xếp `Other`); `keys::RELEASE` rỗng, không cấu hình ký. Lượt
    Approve cũ còn hiệu lực (gói Free không huỷ duyệt khi push) ⇒ agent gộp vào `main` (e779b6a); cây `main` trùng chuỗi.
  - PR #23, làn B, đã rà: workflow chỉ thêm job `windows-can` + `windows`, action cùng SHA đã ghim, không `permissions`/`secrets`/
    trigger mới, giá trị sự kiện qua `env` (không nội suy vào shell); mã sửa: `.gitattributes`, `audit::in_repo` chuẩn hoá đường dẫn
    (chỉ đọc), nhãn `publish.rs`; ngoài nhóm DỪNG.
  - Chuỗi PR xếp chồng đã về hết `main`; không còn PR mở. Dọn nhánh đã gộp (`chore/sync-v13.3.0`, `docs/ut1-nb1r`, `feat/brand-logo`
    ở remote + nhánh cục bộ) bị bộ phân loại chặn ⇒ "Chờ chủ dự án" #9.

- 03/12/2026 - Sync bộ quy ước `v13.8.0` (nhánh `chore/sync-v13.8.0` → `feat/p4b-windows-msvc`): ADR-0014 tự duyệt/gộp toàn phần
  (phiếu KN9R), mục "Chờ chủ dự án", lớp bản sắc `guard` cho website (FM1 mục 1-2), HD4R mục 5. Phiếu HD6 (tsuguard gửi) đã đóng ⇒ ADR-0014.

- 03/12/2026 - PR #11, #12, #13 CI xanh, chờ chủ dự án duyệt/gộp (#11 chạm `.standards/` + cổng ⇒ không duyệt thay, ADR-0005).
- 03/12/2026 - **Phase P4b** (nhánh `feat/p4b-windows-msvc`, tách từ `feat/p4b-dev-khay-windows`): mục 1 xong - engine + CLI
  dựng/clippy/test trên Windows MSVC; sửa lỗi lịch sử không ghi được trên Windows (khoá `LockFileEx`). Bước tiếp: cổng test tích
  hợp chạy trên Windows gốc, rồi `tsuguard.exe wsl install|uninstall|sync` (ADR-0011).
  Mục 2 xong 03/12/2026: `scripts/test-windows.sh` - 9 bộ test xanh trên Windows gốc; sửa 3 lỗi thật chỉ lộ trên Windows (`HOME`
  ⇒ dự phòng `USERPROFILE`; lệnh hook `\\?\C:\` ⇒ `C:/`; đường dẫn worktree `C:/a/b`). Bước tiếp: `tsuguard.exe wsl install|
  uninstall|sync` (ADR-0011) hoặc S7 ACL Windows (mục mới trong PLAN P4b).
  CI PR #14 (commit 2960771) xanh 5/5.

| Task | Agent | Bắt đầu |
| --- | --- | --- |

## Đã hoàn thành (mới nhất trên cùng)

- 03/12/2026 - Phase P4b-dev: `tsuguard-tray.exe` (debug, không ký) dựng chéo bằng `cargo-xwin` 0.24.2, đặt ở
  `%LOCALAPPDATA%\TsuGuard-dev\`; khay giữ một `wsl.exe --exec sh -c <hằng>` ⇒ `~/.cargo/bin/tsuguard agent ipc-relay` (đã cài lại
  binary từ nhánh để có lệnh này). Bẫy: `cc-rs` không thấy `llvm-ar` (Ubuntu không đặt lên PATH); `cmd.exe start` từ WSL treo tới khi
  khay thoát ⇒ mở qua `explorer.exe`. Gỡ: `scripts/tray-windows-dev.sh uninstall`.

- 03/12/2026 - Bộ nhận diện Tsu Guard (logo riêng, BRAND_ASSETS mục 15; chủ dự án giao `logo-tsuguard.png`): ảnh gốc về
  `assets/brand/source/` (SHA-256 trong `assets/brand/README.md`), dây chuyền duy nhất `tools/brand/build-brand.mjs`
  (khớp nền chuyển sắc ⇒ bỏ chữ TSUGUARD/nền xám/dấu ✦; vector hoá `vtracer` 0.6.4; SVG Tối/Sáng/adaptive, icon app
  vector, `.ico` 7 lớp, web AVIF/WebP/PNG + favicon + PWA maskable + apple-touch), 43 tệp sinh, `--check` khớp từng byte;
  job CI `brand`. Khay: icon Tauri mới, header đổi logo theo `data-theme`, gỡ `icon.svg` cũ + `icon.icns` (macOS dừng).
  Còn nợ: `og-image.png` + ảnh mở đầu bộ cài (làm cùng website PW / bộ cài P4b-P7). Phiếu WEB gửi website chính.

- 02/12/2026 - Phase PN (agent-tsuguard, PR #9): mục lịch sử v2 (`v`, `alg=sha256`, `mac_alg=hmac-sha256` nằm trong băm;
  v1 chỉ là tiền tố ⇒ chống hạ cấp), mô-đun `keyfile` (tiêu đề `tsuguard-key v=1 kind alg wrap`; tệp cũ nâng nguyên tử sau
  khi mở được), IPC `proto` hai chiều, `[[allow]] fingerprint_alg`. **Dữ liệu thật**: 39 mục v1 + v2 #40 toàn vẹn; blob DPAPI
  262→331 byte, `fingerprint.key` 32→96 byte; bản lưu trước nâng `*.pre-pn-1796212843` (600, thư mục dữ liệu - xoá được
  sau vài tuần ổn). Fuzz 1 giờ × 4 target sạch. CI 5 check xanh. Posture đầu phiên: lần 1 báo 1 mục mốc (task
  `\Mozilla\Firefox Developer Edition Background Update`, Firefox tự tạo rồi tự gỡ ~40 s sau) - không phải IOC, tự đóng;
  posture về 0. Gợi ý cho PD/S8: Firefox dựng/gỡ task cập nhật nền thường xuyên ⇒ cân nhắc lọc theo nhà phát hành đã ký.

- 02/12/2026 - Phiếu TG1 (tsuguard-fa): `history::rekey` thêm bản lưu chỉ-đọc 0400 + nhãn SHA-256 (test), rekey thật (DPAPI
  `MethodInvocationException`; 21 mục toàn vẹn; blob cũ `.lost-1796199763`); posture 0. ADR-0010 + ADR-0008 6.1 + ADR-0002
  trạng thái; AGENTS B.0; bộ quy ước v11.3.1. Rà trước push: 9/9 mã băm Phase là tổ tiên `HEAD`, 1 tác giả, gitleaks toàn
  lịch sử sạch, rà tay `build.rs`/scripts/package.json. Repo Private tạo + push; CI (gitleaks, Rust lõi có `gate.rs` với Git
  2.56.1 dựng trong CI, audit/deny, khay). **Lỗi lớn CI bắt được**: `crates/tsuguard-core/src/secret.rs` + `apps/tray/.npmrc`
  bị mẫu `.gitignore` `*secret*`/`.npmrc` giấu khỏi git từ P1 (PR #1, AKB `ISS-20261202-1539-38b3`). Gói Free: AKB
  `LES-20261202-1540-0fb8`.

- 02/12/2026 - Phase P6 (tsuguard-p6): S8 đầy đủ (`schtasks /xml` ⇒ posture ~5 s thay ~13 s; mốc task/autorun
  `posture-baseline.json` + `--accept-baseline`; Defender; IOC `proxyware-pup` + IOC bổ sung chưa ký `<cấu hình>/ioc/`), S7
  `tsuguard audit` + daemon 7 ngày (khoá ký R3, dump R5, quyền tệp bí mật, `.gitignore`, `insteadOf` T-T4, lịch sử git), S9
  `tsuguard hygiene` (build > 5 GiB, VHDX chưa sparse - chỉ báo). `PRIVACY.md` v2. Nghiệm thu: clippy sạch, `cargo audit`
  sạch; test lõi 55 + hồi quy 8 (R6), agent 38 + `regression_p6` 3 (R3, R5, R7), daemon 2, shell 9; `gate.rs` 9 đỏ do môi
  trường (Git < 2.54, 👤 đã biết). **Chạy thật**: posture 0 phát hiện, mốc thử 205 mục; hygiene: 4 `target/` vượt ngưỡng
  (≥ 89,8 GiB build), VHDX `Ubuntu` 147,9 GiB + `Ubuntu-24.04` chưa sparse (R7); audit 47 repo, 224 631 mục trong `~`
  (4 phút 51 giây): 17 khoá ký ngoài kho an toàn (R3), 14 tệp bí mật quyền rộng, 17 repo có phát hiện trong lịch sử git
  (9 cao), 36 repo `.gitignore` thiếu mẫu. Báo nhầm đã sửa: khoá mẫu trong test SDK Flutter, migration seed có INSERT.
  Báo cáo: `~/.local/share/tsuguard/reports/audit-2026-12-02.md` (bản trước khi sửa báo nhầm; chạy lại `tsuguard audit`).

- 02/12/2026 - Phase P5 (tsuguard-p5): S3 (`shell init`/`hook shell`/`install --shell`; bash bẫy DEBUG + `history -d`,
  zsh `zshaddhistory`, PowerShell AddToHistoryHandler nối chuỗi), S5 (`hook publish` + S2 tách lệnh Bash; dựng lại nội
  dung bằng `npm pack --ignore-scripts`/`cargo package --list`/`docker save`/tệp gh release; cổng `publish` chặn cao),
  S6 (clipboard tắt mặc định, đồng ý gắn `PRIVACY_VERSION`, chỉ khay bật, kiểm toán HMAC), khay mục "Quyền riêng tư",
  `PRIVACY.md` v1, ADR-0009, ADR-0007 thêm 2 cổng. Nghiệm thu: clippy sạch; test lõi 51, agent 31, daemon 2 (gồm
  `s6_clipboard_needs_consent`), shell 9 (zsh tự bỏ qua - 👤), Vitest 13/13, Playwright + axe 9/9, `npm audit` 0,
  `cargo audit` sạch. `tests/gate.rs` đỏ vì môi trường (Git ≥ 2.54 mất khi cài lại - 👤 cũ).

- 02/12/2026 - Phase P4a (tsuguard-p4a): IPC ghi (`add_gitignore`, `mark_false_positive`, chỉ nhận `id`, nhật ký
  kiểm toán HMAC); khay `apps/tray` Tauri 2 + React/TS (danh sách cảnh báo đã che, thêm `.gitignore`, dương tính giả, hướng
  dẫn thu hồi theo nhà cung cấp bằng URL cố định, giao diện sáng/tối theo token chung, ngày DD/MM/YYYY). Nghiệm thu: Vitest
  9/9, Playwright + axe WCAG 2.1 AA 7/7, `npm audit` 0, clippy sạch, đầu-cuối daemon thật. Posture/Infatica đầu phiên:
  không có tiến trình/task; posture 0 IOC vì Windows đã cài lại 29/11 (xem mục 👤 đầu danh sách chờ).

- 27/11/2026 - Phase P3 (tsuguard-p3): crate `tsuguard-agent` (paths/probe chuyển từ CLI). Lịch sử HMAC + mốc neo 3 nơi,
  khoá bọc DPAPI qua powershell (ADR-0008; chủ dự án chọn DPAPI vì WSL không có Secret Service; Secret Service Linux thuần
  ⇒ P7; `fingerprint.key` vẫn tệp 600 vì hook cần nhanh). Daemon `tsuguard daemon`: S4 inotify (R4), S8 định kỳ + DLL GAC +
  task đổi trạng thái, SQLite đã che, khử trùng lặp, giới hạn 5/phút mỗi cảm biến, IPC Unix socket 600, toast PowerShell
  thường trực tự dựng lại. Lịch sử thật đã chuyển sang MAC (20 mục, toàn vẹn). Đo: toast lạnh 1,0-1,3 s, ấm ~10 ms, hồi
  phục 0,86-1,2 s, S4 đầu-cuối 456-509 ms. Lỗi tự phát hiện + sửa: bộ lọc thư mục S4 xét cả phần trên gốc; socket quá
  108 byte khi `TSUGUARD_HOME` sâu; lượt S8 đầu nuốt hạn mức của cảnh báo secret S4.

- 27/11/2026 - Phase P2 (tsuguard-p2): chính sách cổng ADR-0007 (`policy.rs`, repo chỉ siết, remote không rõ = public,
  chế độ nghiêm chống repo tự giấu phát hiện), tín hiệu R2/chuỗi cung ứng, `tsuguard hook git` (pre-commit cảnh báo,
  pre-push chặn), `tsuguard hook claude` (chặn lệnh gửi ra ngoài + prompt chứa secret mức cao), `install|uninstall`
  (gỡ đúng từng byte), `policy explain`, posture liệt kê repo tắt cổng. Git 2.56.1 tự build (kernel.org, sha256 + GPG)
  ở `~/.local/opt/git-2.56.1` cho test. Nghiệm thu husky thật `scripts/p2-acceptance.sh` 12/12. Sửa lỗi tự phát hiện:
  `install --dry-run` từng in lại cả `settings.json` (không lộ gì lần chạy đó - `env` chỉ có tên mô hình).

- 27/11/2026 - Phase P1 (tsuguard-p1): lõi phát hiện `tsuguard-core` (secret/che/vân tay HMAC, bộ luật gitleaks v8.30.1
  ghim sha256 + luật riêng, kiểm hình thức, mức nghiêm trọng theo ngữ cảnh, `.tsuguard.toml`/`.gitleaksignore`) +
  `tsuguard scan [--staged|--history]`. Đạt ngưỡng ADR-0004: bộ giả 100 %/0 báo nhầm, CredData F1 61,6 vs gitleaks 58,9
  (ADR-0006), 101 MB/s, hook 1 MB p95 236 ms, CLI 3,2 MB, fuzz 1 giờ 0 crash, `cargo deny` ok. Dữ liệu CredData ở
  `~/.cache/tsuguard-creddata` (~1 GB, ngoài repo, xoá được).

- 26/11/2026 - Phase P0b (tsuguard-p0b): 3 spike trong `spikes/` + ADR-0003 (toast WSL qua powershell thường trực, stdin JSON), ADR-0004 (engine B, ngưỡng P1), ADR-0005 (`[hook]` Git ≥ 2.54, 9/9 với husky/lefthook). Tắt task `\infatica` (Disabled, qua UAC). Phát hiện DLL `Microsoft.PowerShell.Commands.Utility` trong GAC bị hỏng (runbook mục 0). Posture: vẫn 10 dấu hiệu mở.

- 26/11/2026 - Phase P1a (tsuguard-a6): `tsuguard posture` + `tsuguard history` (S8 tối thiểu + lịch sử chuỗi băm).
  Quét thật: 10 dấu hiệu Infatica/KMSPico đang mở trong `~/.local/share/tsuguard/history.jsonl`.

- 26/11/2026 - Phase P0a (tsuguard-a6): git cục bộ, `.standards` v8.3.0, AGENTS.md, ADR-0001/0002, ARCHITECTURE,
  THREAT_MODEL (STRIDE), checklist Phase; đóng phiếu 01 + SEC1; ghi kết quả AV1/QR1/UI2 (giữ mở tới P4/P7).
- 26/11/2026 - P-1 một phần (tsuguard-a6): thu bằng chứng, dừng `infatica_agent.exe` (10 kết nối proxy cổng 8886).

## Quyết định quan trọng

- 03/12/2026 - Chủ dự án: Tsu Guard dùng **logo riêng** (`assets/brand/source/logo-tsuguard.png`) làm bộ nhận diện
  (BRAND_ASSETS mục 15 - đổi nhận diện ghi tại đây theo mục 13). Bỏ chữ + nền của ảnh gốc, chỉ giữ biểu tượng.

- 27/11/2026 - Chủ dự án: remote pre-push chưa khai báo ⇒ xử như public; `UserPromptSubmit` chặn secret mức cao trở lên
  (ADR-0007, PLAN S2 cập nhật).

- 26/11/2026 - PLAN mục 8 đã trả lời: macOS xin ngoại lệ phí Apple (không được ⇒ CLI không notarize); pre-push public
  chặn mức nghiêm trọng, cảnh báo phần còn lại, chính sách cấu hình đầy đủ (thiết kế ở P2); agent AI chỉ Claude Code.

- 26/11/2026 - Tên Tsu Guard / `tsuguard`: `docs/adr/0001-ten-tsu-guard.md`
- 26/11/2026 - Phát triển cục bộ khi máy bị nhiễm: `docs/adr/0002-phat-trien-cuc-bo-khi-may-bi-nhiem.md`
- 26/11/2026 - Toast WSL → Windows: `docs/adr/0003-cau-noi-wsl-toast-windows.md`
- 26/11/2026 - Engine phát hiện B (không nhúng kingfisher): `docs/adr/0004-engine-phat-hien.md`
- 26/11/2026 - Cổng Git bằng `[hook "tsuguard"]`: `docs/adr/0005-hook-git-khai-bao-qua-config.md`

## Sự cố bảo mật

- 19/11/2026 - mã độc proxyware Infatica + loader KMSPico giả, nhiễm từ 25/06/2026: `docs/INCIDENT-RUNBOOK.md`.
  26/11: agent đã dừng tiến trình; 23:05 task `\infatica` đã Disabled (còn tồn tại); tệp mã độc còn; DLL PowerShell GAC hỏng. Bằng chứng:
  `~/.local/share/tsuguard-forensics/20261126/`.
