# PLAN.md - Kế hoạch chuyển đổi TsuDEV → TsuMIND

> **Agent ở repo con đọc bản này trong `.standards/docs/`:** đây là kế hoạch TOÀN HỆ của repo bộ quy ước, không phải
> kế hoạch của repo bạn (kế hoạch của bạn là `docs/PLAN.md` ở gốc repo bạn). Việc của repo bạn đến qua phiếu `TM7`
> trong `logs/handover/` của chính repo bạn.

> Nguồn sự thật về tiến độ theo Phase (`AGENT_PROTOCOL.md` mục 4.2). Một ngữ cảnh làm MỘT Phase; xong Phase đánh `[x]`,
> cập nhật `logs/STATE.md`, commit, viết phiếu bàn giao rồi DỪNG.
> Đặc tả: [`TSUMIND_MIGRATION.md`](TSUMIND_MIGRATION.md) (mục 0.3 có quyết định + ánh xạ task P0-P11).
> Đặt tên: [`NAMING_CONVENTION.md`](NAMING_CONVENTION.md). Chủ dự án chốt làm ngay, 27/11/2026 (D-08).

Ký hiệu: **[OWNER]** chỉ chủ dự án làm được (đăng nhập, 2FA, tạo token, bấm Allow, thanh toán - R-05).
**[Gx]** cổng phê duyệt ở `TSUMIND_MIGRATION.md` R-04.

## Ủy quyền toàn phần + hàng đợi hoàn thiện (chủ dự án 03/12/2026) - ĐỌC TRƯỚC MỌI PHASE

**Quyết định UQ-1 (chủ dự án, 03/12/2026)**: agent của repo điều phối này được **toàn quyền tự thực hiện mọi task/Phase còn mở**
trong PLAN để hoàn thiện project: tự chọn phương án, tự làm, tự mở PR, tự duyệt + gộp qua `duyet-pr.py` (ADR-0015), tự phát hành,
tự phát phiếu con, tự cập nhật PLAN/STATE/tracker. Không cần hỏi lại trước từng Phase. Các mục ghi `[OWNER]`/`👤` mà agent làm
được bằng công cụ trên máy (tài khoản admin `tsumind-tsudev`, token đã có trong `tsu-kv`/`~/.config/tsumind`) thì agent tự làm;
mục chỉ người làm được thì chuyển vào "Danh sách chờ chủ dự án" bên dưới và làm việc khác tiếp - KHÔNG dừng cả phiên.

**Giới hạn ủy quyền KHÔNG mở rộng được** (luật cứng của máy/bộ quy ước - gặp thì ghi `[OWNER]` + dòng `!` rồi làm việc khác):
1. Zero Secret Exposure (`SECURITY_BASELINE` 12.1): không xem/in giá trị bí mật; agent không tạo/xoay token nền tảng (ADR-0003),
   KHÔNG BAO GIỜ xoay khoá ký phát hành (updater, keystore, code signing - D-06).
2. Không tự sửa cấu hình quyền/hook/CLAUDE.md máy (`SECURITY_BASELINE` 12.9, hook `quyen-guard` chặn); chỉ sửa bản trong repo rồi
   ghi `[OWNER]` "cài lại". Hook/bộ phân loại chặn ⇒ KHÔNG lách (đổi lệnh, đổi công cụ, nhờ phiên khác).
3. PR của máy (cả làn C: hook, workflow, CODEOWNERS, bản quyền, ký/updater) tự gộp qua `duyet-pr.py --gop` (ADR-0020); PR ngoài máy
   (thoát 4) ⇒ báo chủ dự án ngay. Không `--admin`, không Approve bằng đường khác.
4. Tên repo/org cũ bất khả xâm phạm (CLAUDE.md ⛔); không tạo/đổi tên repo trùng tên cũ. Không hạ tư thế bảo mật (12.4) - cần thì ADR +
   chủ dự án duyệt.
5. Thao tác cần người: đăng nhập trình duyệt, 2FA, email ICANN, thu hồi OAuth app, thanh toán, bấm Allow.

**Nhịp làm**: từng Phase theo thứ tự hàng đợi (bỏ qua Phase đang chặn, lấy Phase kế); Phase lớn/bảo mật/hạ tầng ⇒ Opus
(`AGENT_PROTOCOL` 4.1). Xong Phase: `[x]`, STATE, commit, PR, gộp, AKB, báo một dòng rồi làm tiếp Phase kế (mục 4.5).
Gõ **"tiếp hàng đợi"** = lấy mục đầu tiên chưa xong và không bị chặn ở bảng dưới.

### Hàng đợi (thứ tự ưu tiên)

| # | Phase | Việc | Loại | Ghi chú |
| --- | --- | --- | --- | --- |
| Q1 ✅ | Rà PLAN (XONG 03/12/2026) | Đánh `[x]` mục đã xong mà quên đánh: HD4 (`v13.5.0`), AG1 (`v13.9.0`), WR1, HD5 (`actionlint`/`zizmor` đã có ở `~/.local/bin` - đối chiếu sha256 ghim), XD4 (tuỳ chọn ⇒ quyết làm/không), NN1, UT1 (đối chiếu tracker) | nhỏ | Kiểm bằng tag/release/`gh` trước khi đánh; mục nào chưa xong ghi rõ còn gì |
| **Q0** | XK-DP | Theo phiếu `XD-0096` (repo riêng tư `tsumind-infra`), giai đoạn 0 tới 8 | bảo mật | Xếp trước mọi việc thường; dẫn chủ dự án mỗi tin nhắn một bước |
| Q2 | MTA1 phần A | MTA-STS `enforce` theo mục 00 phiếu MTA1, cả `tsumind.com` | hạ tầng | Chờ bên ngoài: chưa có báo cáo TLS nào (đo 25/12/2026) |
| Q3 | RQ1 | Đã đủ điều kiện, làm được ngay: soạn ruleset repo chưa báo ⇒ dòng `!`; đo lại tracker | bảo mật | `logs/RQ1_TRACKER.md` |
| Q4 | Theo dõi phiếu con | DP-0001 (ID1, hạn sync 10/12), DP-0002 (TEN1, hạn 11/12), DP-0003 (CN2, hạn 11/12, `logs/CN2_TRACKER.md`), DP-0004 (KV1, không hạn), DP-0005 (TM9a, hạn soạn 18/12), DP-0006 (TM9b, hạn soạn 18/12), TM7, CT0 G0, NN1, UT1, HD9R/HD9B, KN5R (hạn 10/12): đọc "Kết quả", cập nhật tracker, nhắc repo quá hạn | định kỳ | Mỗi lần mở phiên làm nhanh trước Phase chính |
| Q5 ✅ | TM12 (XONG 03/12/2026, PR #235, release `v13.16.0`) | Dọn chữ `tsudev` sót trong bộ quy ước: script phân loại bất biến/sót, đổi theo lô, release | vừa | Giữ định danh đã công bố |
| Q6 ✅ | TEN1 (XONG 04/12/2026, `v13.20.0`; còn theo dõi DP-0002 ở Q4) | Định danh kỹ thuật tiếng Anh, team `maintainers`: đo chuyển hướng tên team, sửa `NAMING_CONVENTION`, cổng 5c nhận hai tên, đổi team, phiếu con | vừa | Đổi team bằng `tsumind-tsudev` (admin); CODEOWNERS ⇒ nhóm DỪNG |
| Q7 ✅ | CN2 (XONG 04/12/2026, `v13.22.0`; theo dõi DP-0003 ở Q4) | Cập nhật một chạm + `INSTALL_LOCATIONS.md`, cổng 8.1 `install_scope`/`silent_update`, phiếu con | lớn | Opus |
| Q8 ✅ | KV1 (XONG 04/12/2026, `v13.23.0`; theo dõi DP-0004 ở Q4) | Công cụ tạo tệp nhập Secrets Manager + `tsu-kv so-sanh`, phiếu con repo token tầng 2 | bảo mật | Opus; không đọc giá trị bí mật |
| Q9 ✅ | TM4 phần A (XONG 04/12/2026: DS đạt, trang giữ chỗ không cần, `lech-dns.yml` chạy xanh; phần còn lại đi theo TM6/TM10) | DS lên vùng cha, workflow lệch DNS định kỳ + sao lưu tuần, trang giữ chỗ `tsumind.com` | hạ tầng | Cần secret chỉ-đọc ở repo ⇒ nếu thiếu ghi `[OWNER]` |
| Q10 | ~~TM5~~ ✅ (04/12) → TM6 (đã đo 04/12, chờ `LO-0003` repo `tsudev`) → ~~TM9a~~ ✅ (04/12, theo dõi DP-0005 ở Q4) → ~~TM9b~~ ✅ phần điều phối (04/12, theo dõi DP-0006 ở Q4) → TM10 (chờ phiếu repo con `HD-0007`, `LO-0006`) | `id.tsumind.com` đa issuer; website gốc; tuyên bố liên tục khoá ký + winget/Scoop `tsumind-*`; redirect `tsudev.com` | lớn, tuần tự | KHÔNG xoay khoá (D-06); OAuth redirect URI mới có thể cần `[OWNER]` |
| Q11 | ACC1 bước 3 | Đo lại `gh-url-audit.sh --owner tsudev-tsudev`; chuyển `app-la-ban` vào org bằng tài khoản admin + bật lại bảo mật, đối chiếu trước/sau | vừa | Quy trình `logs/handover/20261109-03_*` (repo tsudev) |
| Q12 | CT4 → CT5 → CT3 → CT6 | Bố cục `~/projects/<owner>/<repo>` (ADR-0049): thí điểm, dời theo lô, tầng L1/L1b, khoá | lớn, tuần tự | Mỗi lô cần phiếu "sẵn sàng" của từng phiên |
| Q13 | TM-L | Làm phẳng thư mục bộ quy ước | vừa | CHỈ khi không còn phiên/nhánh/worktree mở (kiểm `ListAgents`) |
| Q14 | TM8 D-11 | ADR gộp đổi tên repo `tsudev-standards` → `tsumind-standards` (thư mục máy) cùng TM-L | vừa | Sau Q13 |
| Q15 | TM7, TM11, CT6, CT7 | Nghiệm thu từng repo; gỡ tài nguyên thay thế sau 30 ngày (D-10); khoá chuẩn; đổi tên remote tuỳ chọn | kết thúc | Theo lịch, giữ vĩnh viễn `tsudev.com` + redirect |

### Danh sách chờ chủ dự án (agent không làm thay được - nhắc ở đầu phiên, không chặn hàng đợi)

- ADR-0056: chọn phương án A, B (đề xuất) hoặc C cho việc chặn dùng khi app bị can thiệp (HD-0261).
- ID1: sửa 2 câu CLAUDE.md máy (dọn phiếu theo ADR-0017 2.4; tên phiếu XK khuôn mới); cài lại hook `phase-context.py`.
- KN9/AG1/KN10: cài `quyen-guard.py`, `kiem-tai-khoan-may.sh` vào thư mục hook máy; chạy `ap-mau-quyen.py` rồi `--ghi`.
- ACC1: duyệt PR CODEOWNERS còn mở; gỡ quyền ghi của `tsudev-tsudev` (agent chuẩn bị danh sách + lệnh); duyệt câu CLAUDE.md cấp tài khoản.
- DUY1: thu hồi OAuth app "GitHub CLI" của `nguyentrangtinhsu` (trình duyệt).
- TM10: thêm quyền Email Routing Rules = Edit cho token `cloudflare-tsumind-20261201` (hết hạn 03/01/2027) để tạo thêm địa chỉ `@tsumind.com`.
  Search Console/Bing: Change of Address.
- TM4: xác minh email ICANN `tsumind.com` (nếu Registrar yêu cầu).
- TM8 bước 5: org trống `tsudev-org` đã tạo 23/12/2026 (HD-0249); chuyển hướng cũ vẫn chạy.

## Kế hoạch huy hiệu

Theo [`CERTIFICATION.md`](CERTIFICATION.md) mục 3 (ADR-0012). Loại repo: bộ quy ước (tài liệu + script) ⇒ C1-C3.

| Mã | Huy hiệu | Trạng thái | Hồ sơ | Hạn | Người làm |
| --- | --- | --- | --- | --- | --- |
| C1 | OpenSSF Best Practices | đạt passing (17429, 03/12/2026) ⇒ silver | `docs/certification/openssf-best-practices.md` | silver 31/01/2027 | agent |
| C2 | OpenSSF Scorecard | đang chạy (`scorecard.yml`); còn Code-Review/Branch-Protection theo ADR-0011 | `docs/THREAT_MODEL.md` mục 3 | 31/12/2026 | agent |
| C3 | Chữ ký/chứng thực bản phát hành | không áp dụng: bản phát hành là tag git có chú thích + `MANIFEST.sha256`, không có tệp nhị phân | - | - | - |
| C10 | Nhãn hiệu | không áp dụng: có phí (nguyên tắc chi phí 0) | - | - | - |
| C11 | Quyền tác giả | không áp dụng: có phí (nguyên tắc chi phí 0) | - | - | - |

## Phase TM1 - Nền móng: quy ước đặt tên, kế hoạch, bộ logo

- [x] `docs/NAMING_CONVENTION.md` v1.1.0: danh mục mọi sản phẩm (mục 3.4), chốt mục 17
- [x] `docs/TSUMIND_MIGRATION.md` v1.1: mục 0.3 quyết định D-08..D-12, hạ tầng thật, ánh xạ Phase
- [x] `scripts/check-naming.sh` (cảnh báo mặc định, `NAMING_STRICT=1` chặn, `NAMING_LEGACY=1` quét tên cũ)
- [x] Bộ logo `assets/brand/tsumind/`: nguồn (ảnh gốc + SVG vẽ tay), `build.mjs` (tách nền giả + watermark, AVIF/WebP/PNG,
      favicon 7 lớp, PWA + maskable, icon app, og-image, avatar), `--check` không cần phụ thuộc chạy trong CI
- [x] `BRAND_ASSETS.md` mục 16, `AGENTS.md`, `00-INDEX.md`, `CHANGELOG.md`, `VERSION` 10.0.0, `MANIFEST.sha256`

**Nghiệm thu:** `check-standards.sh` + `build.mjs --check` xanh ở CI; PR merge; nhãn `v10.0.0`.

## Phase TM2 - Sổ tay nhận diện thương hiệu + quy chuẩn giao diện thống nhất

- [x] [OWNER] Bộ logo: chủ dự án giao **bộ logo chính thức + Sổ tay** 27/11/2026 (thay bộ thử TM1); nguồn ở
      `assets/brand/tsumind/source/`, `build.mjs` sinh 75 tệp. Chốt: văn bản giữ `TsuMIND`, phông theo Sổ tay
- [x] `v10.2.0` (28/11/2026): chuẩn hoá lại bộ logo từ **5 hình chủ dự án chốt** (bộ zip xén mất nửa dưới con cú):
      `source/original` → `tools/make_masters.py` (Real-ESRGAN x4, tách nền, squircle siêu elip) → `source/master` →
      `build.mjs` 122 tệp (AVIF/WebP/PNG, `.ico`, `.icns`, Linux hicolor, Android adaptive + themed, logo ngang nền sáng)
- [x] `docs/BRAND_GUIDELINES.md` v1.0.0: biến thể, vùng an toàn, cỡ tối thiểu, hệ màu Sổ tay (Midnight Navy `#0A1B3D`,
      Deep Circuit Blue `#13408A`, Electric Blue `#1E9BFF`, Neon Cyan `#3CD2F5`, Chrome Silver `#E4EAF4`, Slate Gray
      `#5B6B85`) + bảng WCAG đo được, phông Exo 2 / Inter / JetBrains Mono, giọng văn, điều cấm, bảo hộ, đa nền tảng
- [x] Token: `tokens/products/tsumind.json` (hue 249 Electric Blue, Exo 2); `tsudev.json` giữ với `supersededBy` tới
      Phase TM6 (repo `tsudev` đọc cứng tệp này); tên sản phẩm viết liền; `gen-product-palette` + `check-products` +
      `check-contrast` xanh
- [x] Quy chuẩn bố cục chung: `DESIGN_SYSTEM.md` mục 3.1 (header, nội dung, chân trang, nút, overlay một lớp, thang
      z-index, không chồng lấn) + `ECOSYSTEM_IDENTITY.md` mục 4.4 (khối "Thuộc hệ sinh thái TsuMIND")

**Nghiệm thu:** chủ dự án duyệt sổ tay; cổng tương phản xanh; PR merge (MINOR).

## Phase TM3 - Hồ sơ pháp lý và công bố hệ sinh thái số

- [x] Tra văn bản HIỆN HÀNH (nguồn chính thức): Luật Bảo vệ dữ liệu cá nhân 2025 + nghị định hướng dẫn (thay phần lớn
      NĐ 13/2023), NĐ 52/2013 + 85/2021 (TMĐT, thông báo website với Bộ Công Thương), Luật An ninh mạng, Luật ATTT mạng,
      NĐ 147/2024 (dịch vụ Internet), cơ quan quản lý sau sáp nhập (Bộ KH&CN thay Bộ TT&TT)
- [x] `docs/LEGAL_COMPLIANCE.md` + `templates/legal/`: thông tin chủ sở hữu (chân trang), chính sách bảo vệ DLCN,
      điều khoản sử dụng, chính sách an toàn thông tin, hồ sơ đánh giá tác động xử lý DLCN (Bộ Công an - A05), mẫu
      thông báo website (online.gov.vn), quy trình xử lý yêu cầu của chủ thể dữ liệu
- [x] Phiếu sang repo `tsudev` đưa khung nội dung vào chân trang, `/terms`, `/privacy`, `/security`
- [x] Ghi rõ: tài liệu mẫu không thay tư vấn pháp lý; [OWNER] ký, nộp, khai MST

**Tiến độ 28/11/2026:** [OWNER] còn treo ký/nộp/khai MST, luật sư rà soát, đóng mục "cần xác minh" (`LEGAL_COMPLIANCE.md` mục 8).

**Nghiệm thu:** mỗi nghĩa vụ có trích dẫn điều khoản + ngày tra; chủ dự án duyệt; PR merge.

## Phase TM4 - Kiểm kê + zone `tsumind.com` + `tsumind-infra`

- [x] [OWNER] Tạo API token Cloudflare có hạn, lưu `~/.config/tsudev/cloudflare-tsumind.env` (`KEY=VALUE`, 600, khoá
      `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID`, `TSUMIND_CF_ZONE_ID`) - kiểm 28/11/2026: `active`, hết hạn
      27/12/2026, đọc được zone `tsumind.com` (active, đúng account, 0 bản ghi DNS). Đầu TM4 dò quyền ghi thật
- [x] [OWNER] Token Cloudflare mới `~/.config/tsumind/cloudflare.env` (30/11/2026, 600, hạn 30 ngày); bổ sung Zone WAF, Transform Rules,
      Notifications Edit, Registrar Domains, SSL Edit `tsudev.com` (mục 0.7 `v10.7.1`). Nhập ẩn bằng `tsumind-infra/scripts/nhap-cloudflare-token.sh`
- [x] Registrar `tsumind.com` (Cloudflare): auto-renew, transfer lock, privacy đều bật, hết hạn 27/11/2027 (kiểm API 30/11/2026).
      `tsudev.com` ở Spaceship: `clientTransferProhibited`, hết hạn 15/08/2027 - chủ dự án CHỌN không auto-renew (30/11/2026); nhắc gia hạn tay trước 15/07/2027 nếu TM11 còn cần 301
- [x] [OWNER] 2FA tài khoản Cloudflare (30/11/2026)
- [ ] [OWNER] Xác minh email ICANN `tsumind.com` (nếu Registrar yêu cầu)
- [x] Repo `tsumind-infra` dựng xong trên máy (commit `ada13dd`, 30/11/2026): `iac/zone-tsumind`, `iac/zone-tsudev`,
      `scripts/` (apply-zone kế hoạch/áp, inventory che IP gốc, verify-public, gh-snapshot/url-audit/rename-repos), test API
      giả, CI, runbook `zone-tsumind`/`org-rename`, ADR-0001 (IaC JSON + script, không xoá, gộp rule theo `ref`)
- [x] Đẩy `tsumind-infra` lên GitHub bằng tài khoản admin org `tsudev-tsudev` đã đăng nhập trên máy (30/11/2026, CI xanh, PR #1 ảnh chụp admin).
  Repo private gói Free không tạo được ruleset (403 "Upgrade to GitHub Pro") - giống `agent-kb`; chấp nhận, chỉ admin org ghi được
- [x] `inventory/` P0-T02..T06 sinh bằng API trước và sau khi áp (`tsumind-infra` PR #5)
- [x] Phần A đã áp (30/11/2026, `apply-zone.sh` chạy lại 0 thay đổi): Full (strict), TLS 1.2+/1.3, Always HTTPS, DNSSEC (Cloudflare
      ký; DS chờ Registrar đẩy lên `.com`), CT monitoring (cả `tsudev.com`), WAF custom rule dò quét (managed_challenge), Bot Fight
      (gói Free cần `enable_js`), 4 header bảo mật, Email Routing 7 địa chỉ + SPF + DMARC `p=reject`, 11 CAA, Notifications
      (SSL, DDoS L7, Security Insights, sự cố Cloudflare - `iac/account/notifications.json`), DMARC Management + `rua=` trong `zone.json`
- [x] DS lên vùng cha: `verify-public.sh` 04/12/2026 ĐẠT 10/10 (DS có, AD=true)
- [ ] Phần A còn lại: 
      rate limit `id.` + `security.txt` + Web Analytics (khi có trang/Worker - TM6); Resend gửi đi (TM10); `v=spf1 -all` subdomain
- [x] IaC: chọn JSON khai báo + script đối chiếu thay OpenTofu (ADR-0001 của `tsumind-infra`: không state, không phụ thuộc mới)
- [x] Workflow lệch định kỳ (`apply-zone.sh` mã thoát 2) + sao lưu DNS tuần (XONG 04/12/2026: run 47197038609 xanh, 0 lệch cả hai zone, artifact chỉ có bản DNS mã hoá `age`): mã `tsumind-infra` PR #20 (`lech-dns.yml`, bản DNS đầy đủ chỉ tải lên khi mã hoá `age`, `runbooks/lech-dns.md`); 👤 Approve #20 (workflow) + token Cloudflare chỉ đọc riêng CI ⇒ secret `CLOUDFLARE_API_TOKEN_CHI_DOC`, biến `DNS_BACKUP_AGE_RECIPIENT`
- [x] Trang giữ chỗ `tsumind.com` - KHÔNG CẦN: website gốc đã phục vụ `tsumind.com` (200, HSTS preload; kiểm 04/12/2026)

**Nghiệm thu:** danh mục cuối Phần A đạt (trừ HSTS preload - G4); chi phí 0 đồng.

## Quyết định chủ dự án 28/11/2026 (D-11, D-12, D-13)

- **D-11 Đổi tên repo bộ quy ước.** Làm phẳng thư mục máy (bỏ lớp `~/projects/tsudev-standards/` trùng tên, thư mục dự án
  `MUST` trùng slug repo - `NAMING_CONVENTION.md` mục 6.2) là việc riêng **Phase TM-L**, chỉ làm khi cả ba phiên đã dừng
  (đổi đường dẫn làm mất thư mục memory/lịch sử phiên gắn theo đường dẫn). Đổi tên repo GitHub
  `tsudev-standards` → `tsumind-standards` **gộp vào quyết định TM8** (một ADR chung với org), KHÔNG đổi lẻ trước đó: đổi lẻ rồi
  đổi org là hai tầng chuyển hướng. Khi đổi, `tsudev-standards` vào danh sách tên bất khả xâm phạm (`AGENTS.md` mục 4,
  `~/.claude/CLAUDE.md`).
- **D-12 Mọi agent bám kế hoạch TM.** Ba kênh: (1) cổng kiểm đặt tên chặn tên `tsudev` mới (`check-naming.sh`, phiên B);
  (2) phiếu `TM7` có checklist + tiêu chí nghiệm thu gửi từng repo (phiên B); (3) bảng theo dõi `logs/TM7_TRACKER.md`
  đo định kỳ. Repo nào đang có phiên Claude khác thì `SendMessage`, không sửa hộ.
- **D-13 Ba phiên song song, tự chủ đến 00:00 ngày 29/11/2026 (giờ VN).** Chủ dự án ủy quyền cả ba phiên tự chọn phương án
  chuyên nghiệp/hiện đại/tối ưu và KHÔNG dừng hỏi lại; chỉ dừng ở HARD STOP bảo mật (`~/.claude/CLAUDE.md`), việc [OWNER]
  (ghi lại, làm việc khác), hoặc đúng giờ chốt. **Ngoại lệ có thời hạn** cho "xong Phase thì DỪNG chờ /clear"
  (`AGENT_PROTOCOL.md` mục 4.2): trong cửa sổ này xong Phase thì chốt tệp rồi tự sang mục kế, ngữ cảnh nặng thì tự nén
  (`/compact` tự động ở 300K) và đọc lại tệp làn của mình. Phân công + chống giẫm chân: [`logs/lanes/README.md`](../logs/lanes/README.md).

| Phiên | Tên | Làn (Phase) | Prompt |
| --- | --- | --- | --- |
| A | `TM-A-ha-tang` | TM4 (zone, `tsumind-infra`, IaC), sở hữu PLAN/STATE/VERSION/CHANGELOG/MIGRATION, phát hành | `logs/lanes/A_ha-tang.md` |
| B | `TM-B-phieu-repo` | TM5/TM6/TM7: phiếu sang repo sản phẩm, `check-naming.sh`, `TM7_TRACKER.md` | `logs/lanes/B_phieu-repo.md` |
| C | `TM-C-to-chuc-phan-phoi` | TM8/TM9/TM10: ADR org + đổi tên repo, cầu nối gói, redirect/SEO/email, phiếu gói | `logs/lanes/C_to-chuc-phan-phoi.md` |

## Quyết định chủ dự án 30/11/2026 (D-14..D-18) - chi tiết `TSUMIND_MIGRATION.md` mục 0.4-0.7

- **D-14** ủy quyền toàn phần, phiên điều phối làm liên tục TM4-TM11 không dừng hỏi (trừ HARD STOP bảo mật, [OWNER]); ngoại lệ
  "xong Phase thì DỪNG" của D-13 kéo dài tới hết TM11. Việc của repo nào thì phiếu sang repo đó.
- **D-15** đổi toàn bộ `*.tsudev.com` → `*.tsumind.com`; cũ chỉ còn 301 vĩnh viễn.
- **D-16** đổi định danh app/gói đã phát hành (`com.tsudev.<x>` → `com.tsumind.<x>`, winget/Scoop/APT/Homebrew theo cầu nối); khoá giữ.
- ~~D-17~~ thay bằng **D-18**: mọi tên `tsudev` → `tsumind`, kể cả **đổi tên org** `tsudev-org` → `tsumind-org` và repo `tsudev*`
  → `tsumind*` (quy trình an toàn mục 0.6); token chủ dự án cấp đặt ở `~/.config/tsumind/` (mục 0.7).

## Phase TM5 - Danh tính `id.tsumind.com`

- [x] P3-T01..T12: đa issuer, chung kho người dùng, cookie `__Host-`, OAuth Google/GitHub/Apple thêm redirect URI mới
      (giữ cũ), WebAuthn Related Origins hoặc đăng ký lại passkey (ADR), CORS/CSP, email xác thực - XONG ở repo `tsumind`
      (TM5a #445, TM5b #457, TM5C #460/#463, ADR-0006 của repo đó; UIF1B đo PKCE thật cả hai issuer 03/12)

**Nghiệm thu TM5 (đo công khai 04/12/2026)**: discovery `tsumind.com/oidc` ⇒ issuer `https://tsumind.com/oidc`, `tsudev.com/oidc` ⇒
issuer cũ vẫn phục vụ (tới TM11); JWKS hai host cùng `kid`; `/.well-known/webauthn` hai host liệt kê `tsumind.com` + `id.tsumind.com`;
cookie `__Host-next-auth.csrf-token`; providers `github`/`google` callback `https://tsumind.com/api/auth/callback/*` (Apple chưa từng bật -
không áp dụng); `id.tsumind.com` phục vụ; `console.tsumind.com` sau Cloudflare Access; `tsudev.com/apps` 301 ⇒ `tsumind.com/apps`;
thư gửi `@tsumind.com` (TM10M). Checklist trong phiếu TM56 của repo `tsumind` chưa đánh - việc của phiên repo đó (đã nhắc).
- [x] Phiếu sang repo `tsudev`: `logs/handover/20261130-TM56_tsumind-com-id-website-chuyen-huong.md` (TM5 + TM6 + TM10 phần web)

## Phase TM6 - Website gốc `tsumind.com`

- [ ] Repo `tsudev`: `config/topology.json` thêm domain mới, rebrand hiển thị, SEO, logo TM1, trang pháp lý TM3,
      `/security` có Tuyên bố liên tục khoá (P7-T03), danh bạ `/apps` dùng tên chuẩn
- [ ] Chạy song song `tsudev.com` ↔ `tsumind.com`; nghiệm thu `curl` từng subdomain (P1-T40)

**Đo công khai 04/12/2026 (bộ quy ước)**: `tsumind.com` 200; `tsudev.com/*` 301 giữ path + query; `console.` 302 (Access), `id.` 307;
`cdn.` không phân giải DNS ở cả hai tên; `/security`, `/apps`, `/privacy`, `/terms`, `robots.txt`, `sitemap.xml`, `site.webmanifest` 200,
canonical `tsumind.com`. **Còn thiếu** ⇒ phiếu `LO-0003` gửi repo `tsudev` (phiên `tsudev-67`): Tuyên bố liên tục khoá trên `/security`,
`hreflang`, 4 link sản phẩm `*.tsudev.com` trên trang chủ (B9b đang làm). Nghiệm thu TM6 khi phiếu `LO-0003` HOÀN THÀNH.

## Phase TM7 - Từng repo sản phẩm

- [x] Phiếu `TM7` **bản 3** (D-15..D-18: thêm tên miền, định danh app/gói, cầu nối gói, URL GitHub sau đổi tên org) ghi đè bản 1-2 - phát 30/11/2026 (phiếu gốc `20261130-TM7R`, chủ dự án yêu cầu đẩy nhanh, áp mọi repo hệ):
      26 repo nhận `logs/handover/20261130-TM7_doi-ten-tsudev-tsumind.md` (17 repo sản phẩm/thư viện/gói/org + 7 repo
      TsuGameLabs; mẫu `docs/templates/TM7_PHIEU_REPO.md`). Dự án riêng/khách hàng: không đổi (chủ dự án 30/11/2026)
- [x] `check-naming.sh`: `NAMING_LEGACY=full` quét mọi dạng tên cũ, bỏ qua `.standards/`, sửa lỗi dừng sớm khi > 50 dòng (`v10.5.0`)
- [x] Bảng theo dõi: [`logs/TM7_TRACKER.md`](../logs/TM7_TRACKER.md)
- [x] Phiếu `20261201-TM7X` (`v10.10.0`): cổng `check-naming.sh` hết fail-open + test CI; chữ hợp đồng TsuDEV → TsuMIND, tên gói
      `tsumind_ui`/`@tsumind/ui`; tiền tố QR hai tên miền (`CROSS_DEVICE_LOGIN` 4.0); quy trình + script đổi tên check CI theo từng repo
      (`TSUMIND_MIGRATION` 0.6.3). Phiếu `TM7XR` báo các repo đồng bộ
- [ ] Mỗi repo: PR TM7 merge, `NAMING_LEGACY=full NAMING_STRICT=1` xanh trong CI (đo lại vào tracker)
- [ ] Phần chờ của mỗi repo (URL `tsumind.com`, `id.`, updater cầu nối, gói) mở khoá theo TM4/TM5/TM6/TM9

**Nghiệm thu TM7:** mọi dòng tracker `XONG`; phần chờ đã ghi `Phase TM7b` trong `docs/PLAN.md` của từng repo.

## Phase TM8 - Tổ chức GitHub + CI/CD

- [x] Chọn phương án: **đổi tên org** `tsudev-org` → `tsumind-org` (D-18), quy trình 6 bước `TSUMIND_MIGRATION.md` mục 0.6
- [x] `sync-standards.sh` chịu được đổi tên repo (tarball `*-standards-*`) + đồng bộ `check-naming.sh` (`v10.6.0`)
- [x] Bước 0 bỏ qua theo đường ngắn (`tsumind-infra/runbooks/org-rename.md`): tên `tsumind-org` còn trống, đổi tên thẳng chiếm tên tức thì
- [x] Quyền GitHub: dùng tài khoản admin org `tsudev-tsudev` đã đăng nhập `gh` (`GH_TOKEN=$(gh auth token --user tsudev-tsudev)`), không cần `github.env`;
  ảnh chụp đầy đủ trước đổi tên (20 repo `tsudev-org`, TsuGameLabs) đã commit `tsumind-infra` 1d7e3b1
- [x] [OWNER] Bước 2: chủ dự án đổi tên org trên web `tsudev-org` → `tsumind-org` (30/11/2026, giữ id 354357974, 2FA bắt buộc giữ nguyên)
- [x] Bước 1 (điều phối, 30/11/2026): chụp ruleset GitHub trước đổi tên + kiểm kê URL `github.com/tsudev-org` (1717 dòng / 31 repo)
      ở `tsumind-infra/inventory/github/`; công cụ bước 3-5 sẵn: `gh-rename-repos.sh`, `gh-snapshot.sh --diff`, `gh-url-audit.sh`
- [x] Bước 3a (điều phối, 30/11/2026): đổi tên 11 repo (`tsudev`, `tsudev-standards`, `tsudev-ui-flutter`, 8 repo `TsuGameLabs/tsudev-*`),
      chạy lại 0 thay đổi; URL cũ (trang, codeload, raw, Releases, `releases/latest` của updater) kiểm còn chuyển hướng
- [x] Bước 3b: bộ quy ước `v10.7.0` mặc định `tsumind-org/tsumind-standards` (`sync-standards.sh`, README, SYNC, schema token)
- [x] Bước 3d: đổi `git remote` trên máy cho 28 repo trong `~/projects` + `~/agent-kb`, `ls-remote` từng repo đạt
- [x] Bước 3c: ghi mục 8 "THÔNG BÁO B11" vào phiếu TM7 của 26 repo (số dòng + dòng GÃY thật: 86 dòng `certificate-identity-regexp`, `uses: tsudev-org/.github`, `--repo` ở 13 repo); không có phiên repo con đang chạy
- [x] Bước 4: `gh-snapshot.sh --diff` trước/sau: tsumind-org (20 repo) và TsuGameLabs đều "Không lệch"; không thấy OIDC subject ghi cứng tên org
- [x] Render: `tsudev-backend` tự nối `tsumind-org/tsumind`; deploy thử qua API live, `/health` 200 (30/11/2026)
- [x] [OWNER] Bước 5: tạo lại org trống `tsudev-org` chặn chiếm tên (23/12/2026, HD-0249)
- [ ] ADR gộp D-11: đổi tên repo `tsudev-standards` → `tsumind-standards` cùng org (kế hoạch nâng tag script đồng bộ,
      giữ chuyển hướng, thêm tên cũ vào danh sách bất khả xâm phạm). Làm ở phiên C; thực thi sau khi chủ dự án chốt org

## Phase ACC1 - Tài khoản cá nhân và tên người trên GitHub (D-19, `v10.8.0`)

Phiếu [`20261130-ACC1`](../logs/handover/20261130-ACC1_tai-khoan-ca-nhan-tsudev-tsudev-lo-trinh-doi-ten.md). Hiện trạng + lộ trình:
`TSUMIND_MIGRATION.md` mục 0.6.2.

- [x] D-19 vào `TSUMIND_MIGRATION.md` mục 0.4 + mục 0.6.2 (hiện trạng hai tài khoản, điểm (a)-(d) phiên `projects-ae`, lộ trình 4 bước)
- [x] Nguyên tắc: `GIT_WORKFLOW.md` mục 7, `AGENTS.md` mục 4 (bất khả xâm phạm cấp tài khoản), `SECURITY_BASELINE.md` mục 6.3
- [x] Cổng kiểm `check-standards.sh` mục 5c (tên người/email/org cũ trong `CODEOWNERS` + `codeowners/errors`), test
      `test-check-codeowners.sh`, CI truyền `GH_TOKEN` chỉ đọc
- [x] `scripts/b11/gh-url-audit.sh --owner <tên>` (đo `tsudev-tsudev`: 95 dòng / 10 repo, 01/12/2026)
- [x] `make-manifest.sh` bỏ `__pycache__`/`*.pyc`
- [x] Phiếu ACC1R sang tsuswico, tsutramon, tsufiles, lotus-share, app-la-ban, tsucwico, tsumind (đã nhắn tsuswico-30, tsufiles-7b, tsudev-6d)
- [ ] [OWNER] Duyệt PR CODEOWNERS: tsumind#431, lotus-share#119, tsumind-standards#112 (tsutramon#113 đã merge; tsufiles phiên repo)
- [ ] [OWNER] Sau khi 5 repo dùng team org: gỡ quyền ghi của tài khoản giữ tên `tsudev-tsudev` ở mọi repo
- [ ] [OWNER] Chuyển `app-la-ban` vào `tsumind-org` (hoặc ủy quyền phiên điều phối làm bằng tài khoản admin) + bật lại bảo mật
- [ ] [OWNER] Duyệt nội dung cập nhật `~/.claude/CLAUDE.md` mục tên cũ (cấp tài khoản) - agent không tự sửa
- [ ] Bước 3 D-19: đo lại `gh-url-audit.sh --owner tsudev-tsudev` sau bản mới tsuswico/tsutramon
- [ ] TM-L (đồng bộ tên `tsumind-standards` trên máy) - Phase riêng, sau khi hết worktree `.wt-b11`

Nghiệm thu: `check-standards.sh` + `test-check-codeowners.sh` đạt; MANIFEST khớp; PR `v10.8.0` merge.

## Phase DUY1 - Cổng bản quyền: miễn trừ đổi tên + hàng đợi phê duyệt (`v10.9.0`)

Phiếu [`20261130-DUY1`](../logs/handover/20261130-DUY1_cong-ban-quyen-tu-nhan-doi-ten-va-hang-doi-phe-duyet.md); quyết định ADR-0001.

- [x] ADR-0001 `docs/adr/0001-cong-ban-quyen-mien-tru-doi-ten.md` (bác bỏ agent tự Approve; chọn miễn trừ tất định trong CI)
- [x] `templates/ban-quyen/`: cổng chuẩn + `doi_ten_duoc_phep` + 25 test (dương/âm theo phiếu, vá lỗ `-- Copyright`), workflow, cấu hình mẫu
- [x] Đo trên PR thật: `tsumind#431`, `tsumind-standards#112` (CODEOWNERS) tự đạt với bảng mẫu; PR B11 vẫn đạt
- [x] `scripts/hang-doi-phe-duyet.mjs` (chỉ đọc) - lần chạy đầu 01/12/2026: 6 PR
- [x] `check-standards.sh` 5d; `SECURITY_BASELINE.md` 12.5; `AGENT_PROTOCOL.md` 6.2; CI chạy test cổng chuẩn
- [x] Phiếu DUY1R: tsumind, homebrew-tap, scoop-bucket, linux-packages
- [x] Kiểm `gh auth status`: `nguyentrangtinhsu` không còn đăng nhập trên máy (01/12/2026)
- [ ] [OWNER] Revoke "GitHub CLI" ở Authorized OAuth Apps của `nguyentrangtinhsu` (logout chỉ xoá token ở máy)
- [ ] [OWNER] Duyệt PR `v10.9.0`, rồi 4 PR nâng cổng (DUY1R) - mỗi repo MỘT lần

Nghiệm thu: `node --test templates/ban-quyen/bao-ve-ban-quyen.test.mjs` 25/25; `check-standards.sh` đạt; MANIFEST khớp.

## Phase TM9 - Khoá ký liên tục + phân phối gói

**TM9a - Tuyên bố liên tục khoá (P7-T03, `13.25.0`)**

- [x] Chuẩn `DISTRIBUTION_TRUST.md` v1.6.0 mục 2.1: mỗi sản phẩm một tệp `<ma>.json`, ký bằng chính từng khoá nó liệt kê; KHÔNG xoay
      khoá (D-06), `changed: false`; công bố `tsumind.com/.well-known/tsumind/key-continuity/`
- [x] Cổng `scripts/kiem-lien-tuc-khoa.py` (Ed25519 RFC 8032 thuần Python, minisign/Tauri, OpenPGP) + 55 ca kiểm thử (đối chiếu
      `minisign` CLI, `gpg`, `cryptography`), nối `check-standards.sh`, đồng bộ xuống repo con
- [x] Mẫu `templates/lien-tuc-khoa/` (tuyên bố khoá giả, workflow ký Tauri qua Environment `production` - actionlint + zizmor sạch)
- [x] Phiếu `DP-0005` + 15 phiếu con (14 repo sản phẩm + website chính), hạn soạn 18/12/2026
- [ ] Nghiệm thu: mọi phiếu con XONG (đủ `.sig`, cổng thoát 0, đã lên website) hoặc "không áp dụng" có lý do (theo dõi Q4)

**TM9b - Gói `tsumind-*` (P8)** - chỉ Windows theo ADR-0009: winget + Scoop. Homebrew/APT-RPM DỪNG (macOS/Linux dừng; Lotus Share
Linux là ngoại lệ - đi theo phiếu repo đó)

- [x] Đo hiện trạng winget (ID `tsudev.*` đã có, ID `tsumind.*` đã nộp?) + Scoop bucket (tệp tên mới/cũ, B10S URL `tsumind-org`)
- [x] (`13.26.0`, `PACKAGING.md` 2.3, `DP-0006` + 8 phiếu con) Quy định cầu nối ID cũ ⇒ ID mới (P8-T03, kiểm chính sách winget-pkgs hiện hành - G8) vào `PACKAGING.md`; phiếu con repo sản phẩm
- [ ] Nghiệm thu: 8 phiếu con XONG (Q4); 👤 G8 duyệt PR ở `microsoft/winget-pkgs`

## Phase TM10 - Chuyển hướng, SEO, email, thông báo

Hiện trạng đo 04/12/2026 (`tsumind-infra` `iac/zone-tsudev/zone.json`, `scripts/check-hosts.sh`):

- [x] 301 đang chạy: `tsudev.com`, `www`, `tramon`, `trafficmonitor`, `swico`, `cwico`, `qulythuchi`, `files`, `lotus`, `compass`, `compass-status`,
      `nuicam3d` và 5 game (`tsumind-infra` PR #23, #24)
- [x] Email `@tsumind.com`: nhận (Email Routing), gửi (Resend, DKIM), SPF, DMARC `p=reject; sp=reject`. `sp=reject` phủ subdomain không gửi thư
      ⇒ không thêm `v=spf1 -all` từng host
- [ ] 301 `disk`: chờ phiếu `LO-0006` (website đang chuyển ngược về `disk.tsudev.com`), bật sau khi deploy bản sửa ít nhất 24 giờ
- [ ] `contact`, `sound`/`sounddb`, `pkg`, `compass-api`, `compass-cdn`, `phong-nuicam3d`: repo chủ dựng host mới theo phiếu `HD-0007`, rồi bật 301
- [ ] Theo dõi `HD-0007` (27 phiếu con: dọn hết tên cũ trong mã)
- [ ] 👤 Google Search Console + Bing: thêm `tsumind.com`, nộp sitemap, Change of Address (cần đăng nhập trình duyệt)
- [ ] Thông báo đổi tên công khai (P9-T09)

## Phase TM11 - Nghiệm thu + ngừng dần

- [ ] P10-T01..T08; sau tối thiểu 30 ngày (D-10) gỡ tài nguyên thay thế; GIỮ VĨNH VIỄN `tsudev.com` + redirect + khoá
      công khai cũ

## Phase TM-L - Làm phẳng thư mục bộ quy ước (D-11)

> 03/12/2026 (ADR-0010): thay bằng ADR-0049 (24/12/2026): đích là `~/projects/tsumind-org/tsumind-standards`, làm ở **CT5**.

> 02/12/2026 (D-NB4, phiếu NB1 mục 3.4): chủ dự án chốt làm theo lịch - đã nhắn các phiên; đổi 5 thư mục `~/projects/tsudev*` + symlink tên cũ.
> 02/12/2026 21:30: tsuguard-a6, tsutmylink-7b, tsufiles-c8 đã báo "sẵn sàng TM-L" (thư mục của họ không đổi tên). Chỉ còn phiên điều phối
> chạy trong `~/projects/tsudev-standards` ⇒ làm TM-L từ một phiên MỚI mở ở `~/projects` (không mở trong thư mục sắp đổi tên).

- [ ] CHỈ làm khi cả ba phiên A/B/C đã dừng và không còn nhánh/worktree mở. Kiểm kê đường dẫn cứng (`grep` `~/projects/tsudev-standards`
      trong `~/.claude`, `~/agent-kb`, script cục bộ, repo con, hook, slug `akb`)
- [ ] Chuyển tệp lạc ở thư mục vỏ (`.claude`, logo, zip, spec AKB) vào `~/projects/_archive/tsudev-standards-vo/`, đưa repo
      lên `~/projects/tsumind-standards/` (hoặc tên theo ADR TM8), cập nhật mọi đường dẫn cứng, `akb` slug, memory phiên
- [ ] Nghiệm thu: `check-standards.sh` + `sync-standards.sh --check` ở một repo con chạy đạt từ đường dẫn mới

## Phase NN1 - Ngôn ngữ mạnh, kiến trúc bảo mật, nền tảng theo giai đoạn, website riêng (`v11.0.0`)

Chủ dự án yêu cầu 02/12/2026; phiếu [`20261202-NN1`](../logs/handover/20261202-NN1_ngon-ngu-manh-nen-tang-theo-giai-doan-website-rieng.md).

- [x] `LANGUAGE_SELECTION.md` v3.0.0: mục 5.2 (bảng ngôn ngữ theo định hướng + 6 quy tắc: strict, an toàn bộ nhớ + fuzz, Rust `forbid(unsafe_code)`,
      cảnh báo = lỗi, kiến trúc bảo mật từ bản đầu, crypto-agility/hậu lượng tử), mục 5.3 (GĐ1 Web/Windows/Android → GĐ2 Linux → GĐ3 macOS/iOS, cổng chuyển GĐ)
- [x] `PRODUCT_POLICY.md` v4.0.0: mục 2/2.1 (iOS sang GĐ3), mục 5.1 (website riêng, bố cục không trùng lặp), checklist
- [x] `KNOWLEDGE_BASE.md` v1.1.0: nâng cái hay từ AKB thành quy ước qua phiếu cho phiên điều phối
- [x] `templates/AGENTS.downstream.md` (GĐ nền tảng + website), `00-INDEX.md`, CHANGELOG 11.0.0 + hướng dẫn nâng cấp
- [x] `~/.claude/CLAUDE.md` khối ngắn (chủ dự án yêu cầu trực tiếp) - áp cho mọi phiên ngay
- [x] Phiếu con `NN1` ĐÃ PHÁT 02/12/2026 cho 23 repo (19 sản phẩm/trò chơi, 3 thư viện, website gốc) + `logs/NN1_TRACKER.md`
- [x] Theo dõi: repo điền mục 7 phiếu ⇒ cập nhật tracker + đối chiếu bố cục không trùng - chuyển sang hàng đợi Q4 (định kỳ, `logs/NN1_TRACKER.md`; rà Q1 03/12/2026)

Nghiệm thu: `check-standards.sh` đạt; MANIFEST khớp; CI PR xanh; release `v11.0.0`.

## Phase PH1 - Ủy quyền trao đổi giữa các phiên + ngưỡng ngữ cảnh bàn giao (`v11.1.0`)

Chủ dự án yêu cầu 02/12/2026; phiếu [`20261202-PH1`](../logs/handover/20261202-PH1_uy-quyen-trao-doi-giua-phien-nguong-ban-giao.md).

- [x] `AGENT_PROTOCOL.md` v2.6.0 mục 4.3.1 (ngưỡng 60/75/85%) + mục 7.1 (ủy quyền phối hợp giữa phiên)
- [x] `~/.claude/CLAUDE.md` khối ngắn; CHANGELOG 11.1.0

Nghiệm thu: `check-standards.sh` đạt; CI xanh; release `v11.1.0`.

## Phase TM7U - `check-naming.sh` quét cả tệp UTF-16 (`v11.0.1`)

Phiếu [`20261201-TM7U`](../logs/handover/20261201-TM7U_check-naming-bo-qua-tep-utf16.md) (từ tsutramon).

- [x] `check-naming.sh`: `git grep -I` bỏ qua tệp UTF-16 (.rc) ⇒ xanh giả - chuyển mã UTF-16 → UTF-8 rồi quét (mẫu: bước CI tsutramon)
- [x] Test ca UTF-16 LE có BOM trong `test-check-naming` chạy ở CI (+ BE chưa commit, miễn, tệp hỏng ⇒ thoát 2)
- [x] `NAMING_CONVENTION.md` 14.2, `TSUMIND_MIGRATION.md` 0.6.4; CHANGELOG 11.1.1 (`v11.0.1` dự kiến cũ - đã qua `v11.1.0`)

Nghiệm thu: test cổng đạt cả ca UTF-16; `check-standards.sh` đạt.

## Phase AM2 - Mở rộng ủy quyền agent tự duyệt/gộp bằng tài khoản của máy (ADR mới / sửa ADR-0002)

Phiếu `~/projects/logs/handover/20261202-AM2_mo-rong-uy-quyen-agent-tu-duyet-gop.md` (từ lotus-share-aa, chủ dự án yêu cầu; mức CAO).
Chạm bảo mật ⇒ làm bằng Opus, ADR + chủ dự án duyệt (`SECURITY_BASELINE.md` 12.4).

- [x] ADR-0004: danh sách tài khoản máy `~/.local/share/tsumind/tai-khoan-may.tsv` (siêu dữ liệu ⇒ cạnh sổ hạn, không trong thư mục
  bí mật) + `scripts/kiem-tai-khoan-may.sh` + test 8 ca CI; `nguyentrangtinhsu` đăng xuất khỏi máy (chủ dự án chọn)
- [x] `AGENT_PROTOCOL.md` 6.3/7.1 (v2.7.0); `AGENTS.downstream.md` không nhắc quy tắc gộp ⇒ không cần sửa; `SECURITY_BASELINE.md` 12.5
- [x] Chủ dự án chốt ngoại lệ Dependabot vá/minor: "Cho, có rào chắn" (02/12)
- [x] Phiếu con toàn hệ: KHÔNG cần - áp ngay qua `~/.claude/CLAUDE.md` + sync; CHANGELOG 11.2.0 + release

Nghiệm thu: ADR được chủ dự án chấp nhận; `check-standards.sh` đạt; CI xanh; release.

## Phase AM3 - Người duyệt đăng nhập trên máy, agent Approve code owner có rào chắn (ADR-0005, `v11.3.0`)

Phiếu `~/projects/logs/handover/20261202-AM3_*` (chủ dự án xác nhận "Đổi ADR, có rào chắn" 02/12).

- [x] ADR-0005 thay ADR-0004 mục 2.1 (vai trò `nguoi-duyet`) + 2.4
- [x] `kiem-tai-khoan-may.sh`: `nguoi-duyet` được đăng nhập, lỗi nếu active; active phải là `agent`; test (37 ca, thêm `--tep-nhay-cam`)
- [x] `AGENT_PROTOCOL` 6.3, `SECURITY_BASELINE` 12.5, mẫu + bản máy `tai-khoan-may.tsv`, dòng `~/.claude/CLAUDE.md`
- [x] Khôi phục active = agent (`gh auth switch`, 02/12 13:00)

Nghiệm thu: test đạt, `kiem-tai-khoan-may.sh` OK trên máy, CI xanh, release `v11.3.0`.

## Phase GI1 - Cổng mã nguồn bị `.gitignore` giấu + ADR-0006 gói GitHub (`v11.4.0`)

- [x] `check-standards.sh` 3c (LƯU Ý), test 6 ca, `GITIGNORE_POLICY.md` v2.1.0 mục 8, ADR-0006 (PR #170)
- [x] Tag + release `v11.4.0` (đẩy 02/12 ở phiên R0 - phiên trước bị tắt trước khi đẩy tag)

## Phase R0 - Khôi phục sau phiên bị tắt + nhận phiếu tồn (02/12/2026)

7 phiếu gửi repo này 25-28/11 nằm ngoài git (chưa ai commit/xử lý, khả năng do sự cố VHDX 28/11 - phiếu WR1).

- [x] Đẩy tag + release `v11.4.0`; phiếu GI1 ĐÓNG
- [x] Commit 7 phiếu: TM1b, CN1, MTA1, SEC3, GH1, WR1, XK1 (XK1 đã ĐÓNG - chấp nhận rủi ro 26/11); gitleaks sạch
- [x] Chia backlog thành các Phase dưới đây

## Phase SY1 - Phân phối `kiem-tai-khoan-may.sh` qua gói đồng bộ + LƯU Ý `app-integrity.json` (PR cổng kiểm, chờ chủ dự án)

Báo từ phiên tsulink 02/12: `~/.claude/CLAUDE.md` gọi `.standards/scripts/kiem-tai-khoan-may.sh` nhưng `SYNC_SCRIPTS` không chép tệp này.

- [x] Thêm vào `SYNC_SCRIPTS` của `sync-standards.sh` + `check-standards.sh` 5e LƯU Ý thiếu `app-integrity.json` (CN1 8.1), test 6 ca; CHANGELOG 11.6.1; PR riêng (tệp nhạy cảm ⇒ chủ dự án duyệt) ⇒ tag + release

## Phase TM1b - Tsu Tramon: đường dẫn logo trong bản sắc (`v11.4.1`)

- [x] `tokens/products/trafficmonitor.json` `seed.source` → `logo-tsutramon.png`; giữ `id` `trafficmonitor`
- [x] Mục 3 phiếu TM1: chú thích `products.css`, bảng `DESIGN_SYSTEM` ghi "Tsu Tramon"; `build-tokens`/`check-products` đạt

## Phase WR1 - An toàn ổ đĩa/WSL (`docs/DISK_AND_WSL_SAFETY.md`, `v11.5.0`)

- [x] Chuẩn mới (nguyên tắc mục 4 + danh mục kỹ thuật 1.2 của phiếu), `AGENT_PROTOCOL.md`: cấm `wsl --shutdown`/`--terminate` distro của chính
  agent; fetch/clone trên máy nghi nhiễm tắt credential helper; sao lưu có `.sha256`
- [x] Phiếu con WR1-DISK/CWICO/GUARD/TRAMON ở tsudisk, tsucwico, tsuguard, tsutramon (chưa commit ở repo con) + bảng theo dõi
- [x] Nghiệm thu: `check-standards.sh` đạt, CI xanh, release (tag + release `v11.5.0`; rà Q1 03/12/2026)

## Phase CN1 - Bản cũ phải thấy yêu cầu cập nhật: bản kê theo kênh + nền tảng (`v11.6.0`)

Agent chọn theo đề xuất phiếu (chủ dự án ủy quyền chọn phương án 02/12): GIỮ I2 "khoá ngay", thêm điều kiện theo nền tảng.

- [x] `APP_INTEGRITY.md`: `latest` theo kênh + nền tảng (tương thích khoá `github` cũ), nền tảng tạm dừng không bị khoá; bản đã phát hành
  chưa có cổng (426 / hướng dẫn kênh gói); chuyển tiếp cơ chế riêng; cổng phát hành MUST (bản mới phải có cổng + test)
- [x] Checklist phát hành (`GIT_WORKFLOW` 5.7, `PACKAGING` 9): "Bản cũ mở lên có thấy yêu cầu cập nhật không?"
- [x] Báo phiên tsufiles (INT1 đợt 2 chờ mục nền tảng); release `v11.6.0`

## Phase GH1S - SEC3/GH1 cho chính repo `tsumind-standards`

- [x] Kiểm kê `gh api` (code scanning, Dependabot, secret scanning, PR, nhánh, workflow đỏ); sửa lỗi thật / dismiss có kiểm chứng
  (02/12: chỉ 4 cảnh báo tư thế; #171 gitleaks dương tính giả sửa; #172 rebase; nhánh cục bộ đã gộp xoá)
- [x] Điền mục 4 hai phiếu (bản repo + bản gốc `~/projects/logs/handover/`)

## Phase MTA1 - MTA-STS `enforce` (phần A, chờ báo cáo TLS) + rà DMARC hằng tháng (phần B)

- [x] Phần B tháng 12/2026: DoH + số liệu DMARC 11/2026 ĐẠT (100% pass, 02/12)
- [ ] **Phần A** - điều kiện: có báo cáo TLS và không có lỗi - lý do: chờ bên ngoài (chủ dự án ủy quyền 02/12 tự làm hết): làm theo mục **00** của phiếu MTA1 (token, DNS qua `tsumind-infra`
  `apply-zone.sh`, Worker, kiểm). Điều kiện A1.1: agent đếm báo cáo, chủ dự án xác nhận một câu nội dung. Đo 25/12/2026: MX khớp, chứng chỉ ba máy nhận thư hợp lệ, luật `tls-rpt@` bật ở cả hai tên miền, nhưng 16 ngày qua 0 báo cáo TLS
  ⇒ CHƯA đạt A1.1, giữ `testing`. Đo lại khi có báo cáo đầu tiên, không hẹn ngày.
- [ ] `tsumind.com`: cùng điều kiện, làm sau `tsudev.com` trong cùng đợt (tsumind-infra)

## Phase TEN1 - Định danh kỹ thuật tiếng Anh, team `maintainers` (từ phiên tsutmylink, MINOR)

Phiếu `logs/handover/20261202-TEN1_*`. Xem phiếu KV1 mục A5.

- [x] Đo (04/12/2026, phiếu `DP-0002` mục 2): 5 repo CODEOWNERS trỏ team, errors = 0; không ruleset bypass bằng team; chọn tạo team MỚI
      (đổi slug làm CODEOWNERS gãy ngay) ⇒ câu hỏi chuyển hướng tên team không còn liên quan
- [x] `NAMING_CONVENTION.md` v1.4.0 mục 20; cổng 5c + cổng bản quyền + `hang-doi-phe-duyet.mjs` nhận cả hai tên + test (5c 7 ca, bản quyền 27 ca)
- [x] Phiếu con `DP-0002.<repo>` (7 repo); release `v13.20.0`
- [x] 👤 Tạo team `maintainers` (chủ dự án chạy 04/12/2026: 1 thành viên `nguyentrangtinhsu`, `push` 12 repo; ruleset bộ quy ước ⇒ `main-protection`) ⇒ CODEOWNERS bộ quy ước đổi sang `maintainers`
- [ ] Theo dõi `DP-0002` (Q4); xong cả bảng ⇒ gỡ team cũ + bỏ tên chuyển tiếp khỏi cổng (MINOR)

## Phase KV1 - Kho bí mật có CLI cho máy agent (Bitwarden Secrets Manager, ADR-0007) - làm bằng Opus

Phiếu `logs/handover/20261202-KV1_kho-bi-mat-cli-va-ban-giao-phien.md` (phần A = việc dở phiên 02/12, phần B = KV1). Chủ dự án yêu cầu 02/12.

- [x] Phần A trước: A1 token chỉ đọc vào máy (+ sổ hạn), A3 MTA1-B tháng 12 (A4 ngày 09/12 theo dõi riêng ở STATE)
- [x] Chốt công cụ/vùng/gói (B5.1: chủ dự án ủy quyền agent chọn, 0 đồng, 50+ dự án, vùng US) ⇒ ADR-0007 + `SECURITY_BASELINE` 12.7 + `AGENT_PROTOCOL` v2.11.0 + dòng `~/.claude/CLAUDE.md`
- [x] `scripts/kv/` (`cai-kv.sh` + `bws.sha256` ghim, `tsu-kv.py` thay `nap-bi-mat.py`, test 21 ca) + luật `bws`/`tsu-kv` trong `noleak-guard` + test 68 ca; `tsu-nhan-bi-mat` + `tsu-clip.ps1` vào git (PR v11.9.0)
- [x] Cùng chủ dự án làm B4.1-B4.2; agent B4.3; nạp thử token A1 từ kho (6/6 khớp, HTTP 200); thu hồi thử đạt (`400 invalid_client` ngay sau Revoke)
- [x] Phiếu con KV1 cho repo có token tầng 2 (`DP-0004` + 4 con: qulythuchi, tsu2015, tsuswico, tsutramon); release MINOR `13.23.0`
- [x] (từ NB1) `tsu-kv tao-tep-nhap` + `xoa-tep-nhap` (ghi đè số 0 + xoá) + test 31 ca + README 1.2 bước 3; `tsu-kv so-sanh` đã có từ v11.9.0; tệp nhập 02/12 đã xoá ngay hôm đó

Nghiệm thu: B5.7 của phiếu.

## Phase NB1 - Dữ liệu tuyệt đối ở thiết bị (ADR-0008, `v12.0.0` MAJOR) - làm bằng Opus

Chủ dự án quyết 02/12/2026 (D-NB1 "tuyệt đối - chỉ kiểm phiên bản"); phiếu `logs/handover/20261202-NB1_*` mục 3.1.

- [x] ADR-0008: danh sách đường mạng đóng E1-E4 + khuôn ngoại lệ E5 (HEAD kiểm truy cập, D-NB5 - tsutmylink); bỏ tài khoản/báo lỗi mạng/chứng thực gửi máy chủ; Pro qua cửa hàng hoặc mã kích hoạt ngoại tuyến
- [x] `PRODUCT_POLICY` (N2, 3.7, 7.x), `APP_INTEGRITY` (Q-I4, I3, mục 3-4), `AUTH_AND_ACCOUNT` + `CROSS_DEVICE_LOGIN` (lịch sử), `CONTROL_PLANE`, `SECURITY_BASELINE`, `AGENTS.md` mục 7.2, `templates/AGENTS.downstream.md`
- [x] Cổng `scripts/check-network-egress.sh` + `network-egress.json` mẫu + test giả; đưa vào gói đồng bộ
- [x] Sửa lệch (báo từ tsufiles-c8 02/12): `PRODUCT_POLICY` 5.1 điểm 4-5 `/og.png` ⇒ `/og-image.png` (chốt theo `BRAND_ASSETS` 12 MUST + `ECOSYSTEM_IDENTITY` 2.2/5); 5.1 điểm 2 bỏ "header tài khoản" khỏi phần dùng chung (NB1: không tài khoản) - `ECOSYSTEM_IDENTITY` 4.3 thành lịch sử; `logs/NN1_TRACKER.md` tsufiles: đủ /privacy/, /terms/, FAQ, khối GĐ nền tảng, JSON-LD, hreflang vi (chưa en), check:perf chờ duyệt PR tsufiles#189
- [x] (CHUYỂN về Phase KV1, XONG 04/12/2026 `13.23.0` - việc kho bí mật, đụng hook + giá trị bí mật, làm ngữ cảnh riêng) KV1 nối tiếp: đưa công cụ tạo tệp nhập Secrets Manager (`Import data` JSON, đã chạy tay 02/12 ⇒ `~/.config/tsumind/bws/nhap-kho-20261202.json`, 6 bí mật) vào `scripts/kv/` + test + README 1.2 bước 3; XOÁ (ghi đè) tệp nhập khi chủ dự án báo đã nhập; `tsu-kv so-sanh`
- [x] CHANGELOG 12.0.0 + hướng dẫn nâng cấp; phiếu con mọi repo sản phẩm (kiểm kê đường mạng/tài khoản, kế hoạch gỡ, xoá dữ liệu tài khoản theo luật)

Nghiệm thu: `check-standards.sh` đạt; test cổng egress đạt; CI xanh; release `v12.0.0`.

## Phase UT1 - Thứ tự nền tảng tuyệt đối Website → Windows → Android (ADR-0009, cùng `v12.0.0`)

Chủ dự án yêu cầu trực tiếp 02/12/2026 (phiên "tiếp NB1"). Phiếu con `20261202-UT1` ở mọi repo trên máy; theo dõi `logs/UT1_TRACKER.md`.

- [x] ADR-0009 + `LANGUAGE_SELECTION` v4.0.0 mục 5.3 + `PRODUCT_POLICY` v5.0.0 mục 2 + `AGENTS.md` 7.2 + mẫu AGENTS repo con
- [x] Cổng `check-standards.sh` 5g (job macOS/iOS TRƯỢT, đóng gói Linux LƯU Ý, miễn Lotus Share, nhận `Lịch nền tảng (ADR-0009)`)
- [x] Phiếu con UT1 (37 repo) + NB1R (repo hệ TsuMIND) + tracker; `~/.claude/CLAUDE.md` khối 🏗️
- [x] Nhắn các phiên đang chạy; theo dõi 4 repo còn job macOS/iOS (lotus-share, qulythuchi, sound-db, tsuscan) - phiếu đã phát, theo dõi chuyển sang hàng đợi Q4 (`logs/UT1_TRACKER.md`; rà Q1 03/12/2026)
- [x] Ghi lịch chủ dự án ấn định vào ADR-0009 mục 4 khi repo gửi phiếu - việc có điều kiện, chuyển sang hàng đợi Q4 (rà Q1 03/12/2026)

Nghiệm thu: cổng 5g chạy đúng trên repo thật (đo 02/12: tsuscan/lotus-share TRƯỢT, tsufiles ĐẠT); CI xanh; release `v12.0.0`.

## Phase CN2 - Cập nhật một chạm + vị trí cài đặt chuẩn (`INSTALL_LOCATIONS.md`)

Phiếu NB1 mục 3.2 (D-NB2, D-NB3).

- [x] `APP_INTEGRITY` cập nhật ngầm một chạm theo nền tảng - đặt ở **mục 2.7** (2.6 đã là huy hiệu bản cũ), v2.2.0
- [x] `docs/INSTALL_LOCATIONS.md` v1.0.0: bảng vị trí chương trình/dữ liệu/bộ đệm/lối tắt Windows/Linux/macOS/Android/iOS/Web + theo công cụ đóng gói; cấm Documents/OneDrive; tắt sao lưu đám mây HĐH
- [x] Mục 8.1 + `app-integrity.json` khai `install_scope` (`per-user`/`sandbox`), `silent_update` (`true`/`{"na"}`); cổng 5e + test 17 ca; `00-INDEX`, `AGENTS.md` bảng
- [x] Phát hành `13.22.0` (MINOR riêng, v12.0.0 đã qua) + phiếu `DP-0003` + 23 phiếu con, tracker `logs/CN2_TRACKER.md` (theo dõi ở Q4)

Nghiệm thu: `check-standards.sh` đạt; test cổng đạt; CI xanh.

## Phase TM12 - Dọn chữ `tsudev` sót trong bộ quy ước

Phiếu NB1 mục 3.3. Đo 02/12: 116 tệp / 804 dòng, ~245 dòng sót thật.

- [x] Script phân loại `scripts/phan-loai-tsudev.py` (lich-su / bat-bien / cho-chu / sot) + bảng kết quả trong phiếu NB1 mục 3.3
- [x] Đổi theo lô (tiêu đề, nhãn huy hiệu SVG, `ECOSYSTEM_IDENTITY` v4.3.0, `BRAND_ASSETS` v4.6.0, token, script); giữ định danh đã công bố và `tokens/products/tsudev.json` (lớp cũ tới TM6); sót 272 ⇒ 0; `check-naming.sh` không tăng (2 dòng cũ ở PLAN)
- [x] Nhóm `cho-chu` (8 dòng / 4 tệp): chủ dự án ủy quyền agent quyết (ADR-0018 mục 4) ⇒ `v13.17.1`
- [x] Release: PR #235 (chủ dự án Approve, `duyet-pr.py` làn B bị bộ phân loại chặn) ⇒ gộp `7531be5` ⇒ tag + release `v13.16.0`

Nghiệm thu: số dòng sót = 0 theo script; CI xanh.

## Phase TM13 - Chuẩn hoá mã gói và định danh cài đặt `tsudev` → `tsumind` (HD-0217, `v13.98.0`)

Chủ dự án 15/12/2026 ("càng sớm càng tốt"): bản cài từ tên `tsudev` chưa có người dùng thật ⇒ đổi ngay ở bản phát hành kế của từng repo.
Chuẩn: `NAMING_CONVENTION.md` mục 21.4; cổng `check-ma-goi.py` (5m) LƯU Ý tới hết 31/01/2027, TRƯỢT từ 01/02/2027.

- [x] Bộ quy ước: mục 21.4 (bảng theo kênh + cách đổi an toàn + rào giữ), `TSUMIND_MIGRATION.md` 0.5, `PACKAGING.md` khuôn `tsumind-<ten>`
- [x] Cổng `check-ma-goi.py` + 23 ca test (miễn trừ theo tệp `.standards-ma-goi-bo-qua` có lý do, `--han`) + mục 5m `check-standards.sh`; chạy thử 15/12 trên ~/projects: lotus-share 3, scoop-bucket 6,
      sound-db 1, tsucontact 36, tsucwico 40, tsumind (website) 6-9 tuỳ bản checkout (phần trong test cổng bỏ), tsuswico 12, wedding-sumy 2
- [x] Phiếu con `HD-0217.<repo>`: tsucwico, tsuswico, tsutramon, lotus-share, tsucontact, tsufiles, sound-db, linux-packages, scoop-bucket,
      homebrew-tap, app-la-ban, qulythuchi, tsudisk, tsuguard, tsuscan, tsumind (website chính), wedding-sumy
- [ ] Theo dõi phiếu con tới khi `check-ma-goi.py` đạt ở mọi repo (trước 01/02/2027); `tsumind.com/apps` không còn mã gói `tsudev`
- [x] `v13.98.1`: cổng `v13.98.0` bỏ sót `packaging/package.json` + `tauri*.conf.json` (luyen-go-phim ĐẠT nhầm, thật ra 19 chỗ) - đã quét thêm; đo
      lại: sound-db 5, tsucontact 38, tsucwico 45, tsuswico 13, tsufiles 1, tsutramon 1, qulythuchi 1, lotus-share 3
- [x] Phiếu con luyen-go-phim (`tsugamelabs/tsudev-luyen-go-phim`): đã đặt 15/12/2026

Không thuộc Phase này (giữ, `NAMING_CONVENTION.md` 21.2/21.4 điểm 3): `/.well-known/tsudev/` (XD-0062), khoá ký/updater, định danh mật mã
có dữ liệu, khoá localStorage `tsudev-theme`/`tsudev.pagesize.*` (hợp đồng `ECOSYSTEM_IDENTITY.md`/`DATA_TABLE.md` - đổi bằng phiếu riêng
kèm đọc khoá cũ, `TSUMIND_MIGRATION.md` 0.5 dòng Web).

Nghiệm thu: mọi repo trong danh sách `check-ma-goi.py` ĐẠT; phiếu HD-0217 mục 6 đạt.

## Phase TM14 - Không dẫn tới GitHub của hệ trên bề mặt người dùng thấy (HD-0220, ADR-0036, `v13.99.0`)

Chủ dự án 16/12/2026: gỡ liên kết/nút tới repo/Org GitHub khỏi sản phẩm, giữ repo Public; giữ URL lớp máy (updater, winget, Scoop) và khối lệnh
cài sao chép được. Chuẩn: `PRODUCT_POLICY.md` 3.10; cổng `check-lien-ket-github.py` (5n) LƯU Ý tới hết 31/01/2027, TRƯỢT từ 01/02/2027 (ADR-0046).

- [x] ADR-0036; `PRODUCT_POLICY.md` 3.7.7/3.9/3.10; `PACKAGING.md` 4/5.1/8; `APP_INTEGRITY.md` 0/2.1; `DISTRIBUTION_TRUST.md` 2; mẫu mở ngoài app
- [x] Cổng + 17 ca test + mục 5n; đo 16/12: tsutramon 42, tsumind (website chính) 44, tsufiles 31, lotus-share 26, tsuguard 26, tsucwico 25, tsutmylink 15, tsucontact 9, tsudisk 8, tsuscan 7, sound-db 6, tsuswico 5, qulythuchi 4, linux-packages 3 (đo lại sau rà độc lập); 0: app-la-ban, wedding-sumy, scoop-bucket, homebrew-tap, tsulink, tsusync, tsugamelabs/*
- [x] Phiếu con `HD-0220.<repo>` cho 14 repo có vi phạm (website chính làm trước: nút Tải về, security.txt, `sameAs`, người đóng góp)
- [x] KN-0063: `APP_INTEGRITY.md` 2.7 + 2.7.2; phiếu con lotus-share, tsuscan
- [ ] Theo dõi phiếu con tới khi `check-lien-ket-github.py` ĐẠT ở mọi repo (trước 01/02/2027, ADR-0046) và trang đang chạy ĐẠT `quet-lien-ket-web.py`; repo copyleft (qulythuchi, tsuscan, tsusync AGPL;
      tsutramon giấy phép riêng) có trang "Mã nguồn tương ứng" trên miền TsuMIND
- [x] Website chính ĐẠT cổng (44 ⇒ 0, tsumind PR #688); bài học nội dung động ⇒ `PRODUCT_POLICY.md` 3.10 điểm 7a (`v13.99.1`)
- [x] Đo lệnh `scoop bucket add` qua địa chỉ `tsumind.com` (16/12/2026, máy chủ chuyển hướng cục bộ, git 2.56.1): 301/302 kèm giữ hậu tố
      đường dẫn + query (`/info/refs?service=git-upload-pack`) ⇒ `ls-remote` + `clone` ĐẠT; `http.followRedirects=false` ⇒ hỏng. `origin` GIỮ
      địa chỉ `tsumind.com` ⇒ mọi `scoop update` về sau đi qua chuyển hướng (thêm một gốc tin cậy lâu dài cho chuỗi cập nhật: chiếm
      `tsumind.com` = chiếm bucket). Hiện `tsumind.com` CHƯA có chuyển hướng (404). Chưa đổi lệnh hiển thị - 👤 [OWNER] chọn: giữ URL GitHub
      (đang đúng ADR-0036) hay thêm chuyển hướng ở website chính rồi đo lại trên production
- [x] Chốt 16/12/2026 (chủ dự án ủy quyền chọn phương án tối ưu, tin cậy nhất): **GIỮ URL GitHub** trong lệnh `scoop bucket add`, KHÔNG
      thêm chuyển hướng `tsumind.com/scoop-bucket`. Lý do: chuyển hướng biến website chính thành gốc tin cậy vĩnh viễn của chuỗi cập nhật
      (`origin` giữ URL website) và thêm một điểm hỏng; GitHub là nơi đã giữ bucket nên trỏ thẳng là ít mắt xích nhất; khớp ADR-0036 mục 2
      điểm 3. `PACKAGING.md` giữ nguyên. **Đã bị thay bởi ADR-0046 mục 2.1 điểm 2 (23/12/2026)**: lệnh cài đi qua `tsumind.com/git`.

Nghiệm thu: mọi repo ĐẠT `check-lien-ket-github.py`; mọi website ĐẠT `quet-lien-ket-web.py`; lệnh cài không còn địa chỉ GitHub.

## Phase CT1 - Chuẩn bố cục `~/projects/<org>/<kind>-<slug>` + tầng điều hướng agent (ADR-0010, `v12.2.0`) - Opus

Chủ dự án yêu cầu 03/12/2026 (hai bản nháp `TSUMIND-PROJECTS-RESTRUCTURE-SPEC.md`, `TSU-STD-001_*` ở thư mục vỏ); chọn phương án "Lai"
và phân loại org; ủy quyền chọn cách thống nhất tên remote.

- [x] Kiểm kê chỉ đọc (54 mục, 0/54 đúng quy ước; 10 worktree trông như dự án; 2 clone trùng)
- [x] ADR-0010, `PROJECTS_LAYOUT.md` v1.0.0, `PROJECTS_MIGRATION.md` v1.0.0, `templates/projects/` (schema, mẫu, settings, L1/L1b)
- [x] `scripts/projects-inventory.sh` + `scripts/test-projects-inventory.sh` (33 ca); bản đồ máy `~/.local/share/tsumind/projects-map.tsv` (66 dòng, `de-xuat`)
- [x] NAMING_CONVENTION 1.2.0 mục 6.2, `00-INDEX`, `AGENTS.md`; phát hành `v12.2.0`
- [ ] Nối `test-projects-inventory.sh` vào `standards.yml` (PR workflow ⇒ chủ dự án duyệt; gộp cùng PR cổng CT2)
- [x] **G1** (03/12, chủ dự án ủy quyền agent chọn): bản đồ máy 62 dòng `duyet`, cấp `PRJ-0001`..`PRJ-0040`; `tsumind/app-compass`, `xanuicam/web-ubnd`, `xanuicam/web-quansu`; `ban-do-3d` là symlink (gỡ ở CT6); `ubnd-app-tong` → worktree

Nghiệm thu: test đạt; `check-standards.sh` đạt; CI xanh.

## Phase CT0 - Kiểm kê sâu + sao lưu (chỉ đọc, `PROJECTS_MIGRATION.md` mục 2) - XONG phần agent 03/12; G0 chờ phiên repo

- [x] `inventory-20261203.tsv`, `agent-config-audit.tsv`, `path-refs.tsv`, `MIGRATION-LOG.md` ở `~/.local/state/tsumind/migration/`
- [x] `git bundle --all` 40 repo (589 MiB, verify 40/40) + WIP chưa commit (508 tệp) + `~/.claude/projects`; bản `age -r` ở `/mnt/e/tsudev-sao-luu/`
      đã giải mã thử (`sha256sum -c` 40/40); khôi phục thử `tsulink` (cargo test) + `tsusync` (npm run check)
- [ ] G0: 37 repo có thay đổi chưa commit/nhánh chưa đẩy/worktree ⇒ phiếu `20261203-CT0` đã gửi từng repo; chờ "Kết quả" (không trả lời sau 24 giờ ⇒ lô sau). 04:50: 2/37 xong (tsuguard, tsufiles)
- [x] `PROJECTS_MIGRATION.md` v1.0.1: bài học CT0 (verify trong repo, worktree lồng, chụp WIP, `age -r`, `dd bs=64k` trên drvfs)

> **Đổi hướng 24/12/2026 (ADR-0049, HD-0254)**: đích là `~/projects/<owner>/<repo>`. Mọi tên đích `<org>/<kind>-<slug>` ở CT0, CT1 hết hiệu lực. CT2 không còn là điều kiện
> để dời: `scripts/projects-move.py` thay `tsu mv`. Các bước M1-M6 ở `PROJECTS_MIGRATION.md` v2.0.0.

## Phase CT2 - (tuỳ chọn, sau CT6) Công cụ `tsu` (Rust, repo mới `tsumind-org/cli-tsu`)

- [ ] `inventory`, `doctor [--agents]`, `find`, `mv --dry-run` (mặc định), `registry`, `new`, `export --sanitize`; test cây giả; clippy/deny xanh
- [ ] Cổng 5h `check-standards.sh` (`.tsu/project.json` hợp schema) + nối test vào CI (PR cổng ⇒ 👤)
- [ ] `akb` nhận bí danh slug (repo agent-kb)

## Phase CT3 - Tầng L1/L1b (`~/projects/AGENTS.md`, `~/projects/<owner>/AGENTS.md`) - làm ở bước M5

- [ ] Tạo tệp theo `templates/projects/AGENTS.workspace.md`, `AGENTS.org.md`; `tsumind-org` nhận BẢN SAO khối ⛔ 🔑 🏗️ 🤝 từ L0; `TsuGameLabs`, `TsuTmyLINK` trỏ sang
- [ ] Kiểm `/memory` trong phiên thử: L0 → L1 → L1b → L2, không trùng

## Phase CT4 - Kế hoạch và thí điểm trên máy chính (M1-M3)

- [x] ADR-0049, `PROJECTS_LAYOUT.md` v2.0.0, `PROJECTS_MIGRATION.md` v2.0.0, `projects-move.py` + test, cổng 5t
- [x] Chạy `projects-move.py --kiem-github` trên máy chính (24/12/2026): 44 repo cần dời, 0 trùng đích, 0 thiếu remote
- [x] **G1**: chủ dự án duyệt bảng dời 44 repo của máy chính (24/12/2026, trực tiếp trong phiên)
- [x] M2: rà việc dở 39 repo không có phiên; 4 repo đang có phiên nhận phiếu HD-0254; thêm `~/worktrees` vào phạm vi sao lưu
- [x] M3: dời `tsusync`, `tsumind-infra` (24/12/2026): ref, fetch, worktree, symlink đạt
- [ ] Nghiệm thu phần còn lại của `PROJECTS_MIGRATION.md` mục 4: build/test và mở phiên Claude ở đường dẫn mới, làm khi từng repo có phiên kế tiếp

## Phase CT5 - Dời theo lô (M4, M5): máy chính, rồi `TSUMIND-DEV`

- [x] Laptop DELL (44/44 xong 24/12/2026): thư viện + kênh phân phối + website → trò chơi → app → bộ quy ước → owner ngoài TsuMIND
- [ ] Sửa mọi nơi trỏ cứng (script, timer, sao lưu, AKB; hook do chủ dự án áp)
- [ ] `TSUMIND-DEV`: M1-M5, có G1 riêng

## Phase CT6 - Khoá chuẩn (M6)

- [ ] Gỡ symlink sau 30 ngày; L0 `~/.claude/CLAUDE.md` <= 120 dòng; `projects-inventory.sh --tom-tat` thoát 0 trên cả ba máy

## Phase CT7 - (bỏ, ADR-0049) Đổi tên remote theo loại dự án

## Phase CI1 - Sự cố GitHub Actions + lối thư viện cho cổng egress (phiếu 03/12 KN1, KN2 x2, KN3, LO2) - XONG `v12.3.0`

- [x] `AGENT_PROTOCOL.md` mục chờ CI: chờ theo SHA/tên check, 10 phút không run ⇒ `githubstatus.com` trước; `gh workflow run --ref` tạo run kể cả
      lúc Actions `major_outage` (đã kiểm ở #192 03/12); CẤM commit rỗng/đóng-mở PR lặp/`--admin`/nới ruleset
- [x] Script chung `scripts/ci-cho.sh` (gộp tsulink `ci-cho.sh` + tsufiles `kich-lai-ci.sh`) qua `sync-scripts.list`; cổng LƯU Ý workflow có
      `pull_request` thiếu `workflow_dispatch`
- [x] `GIT_WORKFLOW.md`: test theo đồ thị phụ thuộc trước khi đẩy (KN2 tsumind); nhắc chạy đủ test sau sync đổi nguyên văn (KN1)
- [x] LO2: `network-egress.json` `"kind": "library"` cho phép `update_hosts` rỗng + test; ADR-0008 2.6
- [x] KN1: cập nhật `NN1_TRACKER.md` dòng website chính; quyết định cổng `og-image.png`



## Phase RQ1 - Rà quét sâu + dọn sạch cảnh báo bảo mật MỌI repo (phiếu `20261203-RQ1` từ tsudisk, chủ dự án yêu cầu 03/12) - ưu tiên CAO - Opus

- [x] Đưa `tsudisk/scripts/gh-ra-quet.sh` vào `scripts/` + `sync-scripts.list` (chỉ đọc; thêm audit theo stack, `gitleaks` ghim sha256, `tsuguard scan`) + test
- [x] Mục "Dọn sạch cảnh báo" (`SECURITY_BASELINE.md` hoặc `GITHUB_REPO.md`): quy trình 7 bước phiếu RQ1 mục 2.1 (gom PR Dependabot bằng
      `cherry-pick -x`, `overrides` cho lỗ hổng bắc cầu, dismiss chỉ khi có lý do trong `THREAT_MODEL.md`, secret ⇒ HARD STOP 4(c))
- [x] Sửa ADR-0002 điểm 4 cho repo chỉ cho squash (bài học RQ1 mục 4)
- [x] **Chủ dự án CHỐT 03/12/2026**: BẬT bắt buộc người duyệt trên ruleset `main` của MỌI repo; mọi lập trình viên/agent tuân thủ tuyệt đối,
      bảo mật tối đa. Số người duyệt = 1 (máy chỉ có một tài khoản duyệt khác tác giả, ADR-0005 - 2 người duyệt sẽ khoá mọi PR)
- [x] ADR ghi quyết định trên: ruleset mẫu (`required_approving_review_count: 1`, bỏ duyệt cũ khi có push mới, người duyệt khác người push
      cuối, 0 bypass), duyệt PR agent qua tài khoản ADR-0005, tệp nhạy cảm chờ chủ dự án; sửa ADR-0002 (tự gộp) cho khớp; lộ trình áp từng repo
- [x] Phát phiếu con `20261203-RQ1-<repo>` cho mọi repo trong `~/projects` (kể cả `ubnd*`, `wedding-sumy` - chỉ phần repo) + nhắn phiên đang chạy
- [x] Bảng tiến độ `logs/RQ1_TRACKER.md` (repo × cảnh báo trước/sau); cổng định kỳ tuần (mục 2.2) - workflow ⇒ 👤 duyệt
- [x] **Chủ dự án CHỐT 03/12/2026**: KHÔNG dùng GitHub Secret Protection (trả phí). Định hướng toàn hệ: mã nguồn mở, chi phí 0 đồng ⇒ ưu tiên
      nền tảng/tính năng/cấu hình bảo mật MIỄN PHÍ. Thay `non_provider_patterns`/`validity_checks` bằng `gitleaks` (ghim sha256) toàn lịch sử +
      pre-commit, `tsuguard scan`, push protection/secret scanning miễn phí (repo công khai), CodeQL/Scorecard/Dependabot miễn phí
- [x] Ghi nguyên tắc "bảo mật chi phí 0" vào `SECURITY_BASELINE.md` (bảng thay thế tính năng trả phí bằng công cụ miễn phí)

- [x] Gộp PR RQ1 (#198, chủ dự án) + tag/release `v13.0.0` (👤 duyệt: PR chạm workflow `standards.yml` + script cổng)
- [x] Thí điểm ADR-0011 trên repo này sau gộp: ruleset 1 người duyệt + 3 cờ, gỡ bypass `DeployKey`, branch protection cổ điển
      `required_approving_review_count: 1`; đo `gh-ra-quet.sh`; dismiss Fuzzing/CII/SAST theo `docs/THREAT_MODEL.md` mục 3.2
      (03/12 11:10: ruleset 27450984 + branch protection áp xong, `gh-ra-quet.sh` báo 1 người duyệt/0 bypass; dismiss #1 Fuzzing, #4 CII;
      #3 Code-Review, #5 Branch-Protection chờ Scorecard chạy lại. Kèm: tsudisk báo phiếu con xong ⇒ áp ruleset 27380272)
- [x] Sửa lệnh mẫu `--user tsudev-tsudev` ⇒ `--user tsumind-tsudev` (nhãn nay là tài khoản `cam`), bộ quy ước 13.0.1
- [x] `gh-ra-quet.sh --sau`: audit npm khi `package-lock.json` ở thư mục con (vd. `website/`) - tsudisk đề xuất 03/12 (13.1.0, cả `Cargo.lock`)
- [x] Cổng kiểm: mọi tham chiếu "mục X.Y" trong `docs/*.md` trỏ tới tiêu đề có thật (bài học LO3) - cổng 6c + `check-section-refs.py`, sửa 3 chỗ
- [x] Chặn tất định thao tác ghi GitHub khi tài khoản sai (sự cố 03/12: 4 phiên ghi bằng tài khoản `cam`, 2 PR gộp vào `main` tsudisk): hook
      PreToolUse chạy `kiem-tai-khoan-may.sh` (có đệm vài phút) trước `git push`/`gh pr create|merge|review|comment`/`gh api -X` ⇒ thoát 1 thì
      chặn; agent không tự cài hook máy - đề xuất 👤 duyệt; thêm vào `AGENT_PROTOCOL.md` 6.3 "chạy kiem-tai-khoan-may trước MỌI lệnh ghi"
      (13.1.0: `scripts/agent-hooks/ghi-github-guard.py` + 29 ca test, `AGENT_PROTOCOL.md` v2.15.0; 👤 cài vào `~/.claude/settings.json`)
- [ ] 👤 Đăng ký huy hiệu OpenSSF Best Practices (miễn phí, bestpractices.dev - cần chủ dự án đăng nhập)
- [ ] Theo dõi "Kết quả" 39 phiếu con, cập nhật `logs/RQ1_TRACKER.md`; áp ruleset từng repo khi báo về (quá 48 giờ ⇒ vẫn áp, ADR-0011 2.5);
      cổng tuần `gh-ra-quet.sh --tom-tat --cong`

Tiến độ 03/12/2026 (phiên `tsudev-standards-87`): `gh-ra-quet.sh` + test 17 ca (CI), ADR-0011, `SECURITY_BASELINE.md` v3.8.0 (4.2, 4.5, 11.1),
ADR-0002/0004 sửa, `AGENT_PROTOCOL.md` v2.14.0, `THREAT_MODEL.md` repo này, `ci-cho.sh` bỏ ống `curl | python`; đo "trước" 39 repo, phát 39
phiếu con. Kèm LO3 (tiêu đề `APP_INTEGRITY.md` 2.2). Bộ quy ước `13.0.0`.

Nghiệm thu: mọi repo có phiếu con và báo về 0 cảnh báo chưa có lý do; `check-standards.sh` đạt; CI xanh.

## Phase HH1 - Chương trình huy hiệu/chứng nhận cho mọi sản phẩm (chủ dự án yêu cầu 03/12/2026) - ưu tiên CAO - Opus - XONG 03/12/2026

Chủ dự án (03/12/2026, nguyên ý): bổ sung bộ quy ước bắt buộc mọi lập trình viên/agent khi xây dựng dự án/sản phẩm phải có KẾ HOẠCH và QUY TRÌNH
đăng ký huy hiệu/nhãn/thương hiệu/bản quyền (OpenSSF Best Practices, Microsoft, Google và nền tảng/nhà cung cấp khác); agent được tự mở trình duyệt
điền/nhập đầy đủ, chính xác thông tin để hồ sơ được chấp nhận. Ủy quyền agent đăng ký OpenSSF Best Practices cho `tsumind-standards`.

- [x] ADR-0012 + tài liệu `CERTIFICATION.md` (hoặc mục trong `STORE_SUBMISSION.md`): danh mục huy hiệu/chứng nhận theo loại sản phẩm (OpenSSF Best
      Practices + Scorecard, Microsoft Store/Partner Center + ký mã, Google Play, đăng ký nhãn hiệu/bản quyền - chỉ hồ sơ miễn phí hoặc chủ dự án
      duyệt phí), mục "Kế hoạch huy hiệu" bắt buộc trong `docs/PLAN.md` mỗi repo, hồ sơ trả lời lưu trong repo (`docs/certification/<nen-tang>.md`)
- [x] Rào chắn trình duyệt: chủ dự án tự đăng nhập/2FA (agent KHÔNG nhập mật khẩu, mã 2FA, thông tin thanh toán, giấy tờ tuỳ thân); không dùng
      tài khoản `nguoi-duyet`/`cam` trong trình duyệt; trả lời ĐÚNG SỰ THẬT kèm bằng chứng (URL tệp/commit) - không khai "Met" cho tiêu chí chưa
      đạt (khai sai ⇒ bị thu hồi, `CLAUDE.md` mục sản phẩm đứng tên chủ dự án); thiếu tiêu chí ⇒ làm cho đạt trước rồi mới khai; nộp cuối do agent
      bấm chỉ khi chủ dự án đã xem bản nháp hoặc ủy quyền rõ cho đúng hồ sơ đó
- [x] Công cụ: `~/projects/logs/tools/bestpractices/bp-wsl.cjs` (Chromium Playwright qua WSLg, hồ sơ `~/.config/tsumind/bp-profile`,
      đăng nhập OAuth GitHub `tsumind-tsudev` = chủ mọi hồ sơ BP, không mật khẩu)
- [x] Bản nháp OpenSSF Best Practices (mức Passing, ~67 tiêu chí) cho `tsumind-standards`: từng tiêu chí Met/Unmet/N/A + bằng chứng; liệt kê tiêu
      chí chưa đạt và việc cần làm; nộp; gắn huy hiệu README; đóng cảnh báo Scorecard CII-Best-Practices
      (03/12: hồ sơ 17429 tạo, `docs/certification/openssf-best-practices.*` 60 Met/6 N/A/1 Unmet gợi ý, chạy thử 100%; làm cho đạt trước:
      shellcheck 0 cảnh báo + cổng 6e, phần tiếng Anh README/CONTRIBUTING/SECURITY, mẫu Issue báo lỗi, chính sách test, bảng phiên bản hỗ trợ
      SECURITY. 03/12: PR #204 gộp (`7843967`) ⇒ NỘP ⇒ **passing** 100%; huy hiệu README sẵn; cảnh báo Scorecard #4 CII đã dismiss
      trước, lần chạy Scorecard kế tiếp sẽ đọc được huy hiệu)
- [x] Phiếu con `HH1` cho mọi repo: lập "Kế hoạch huy hiệu" theo ADR-0012 (03/12: 39 phiếu `20261203-HH1-<repo>` trong
      `logs/handover/` từng repo, hạn kế hoạch 10/12/2026; danh sách repo = `logs/RQ1_TRACKER.md`)

Nghiệm thu: ADR-0012 + tài liệu có trong bộ quy ước; hồ sơ OpenSSF `tsumind-standards` nộp và được cấp (hoặc danh sách tiêu chí còn thiếu có hạn);
`check-standards.sh` đạt.

## Phase KN5 - Một target Windows x64, kiến trúc phụ chạy tay, vòng lập trình Debug x64, ưu tiên độ chính xác (phiếu `20261203-KN5` từ tsufiles, chủ dự án yêu cầu MUST) - ưu tiên CAO - XONG 03/12/2026 (`v13.10.0`)

- [x] MUST một target phát hành Windows `x64`; ARM64 chỉ khi ngoại lệ (a) driver nhân/máy in, (b) thành phần nạp vào tiến trình ARM64
      gốc (shell extension, IME, plugin; lối khác ARM64EC), (c) tải nặng có số đo - kèm ADR repo + 👤 duyệt (`PRODUCT_POLICY.md`/ADR-0009, `LANGUAGE_SELECTION.md`)
- [x] Kiến trúc/nền tảng phụ trong CI chỉ `workflow_dispatch` (mặc định tắt) + cổng `check-standards.sh`: job `*-arm`/`windows-11-arm` có
      trigger `push`/`pull_request` mà không khai ngoại lệ ⇒ TRƯỢT (+ test)
- [x] Workflow nền tảng đã dừng: XOÁ (không giữ chạy tay); ghi lệnh khôi phục `git show` vào ADR repo
- [x] Vòng lập trình Debug x64 (`TESTING_QUALITY.md`): .NET (IL trung lập, host x64, không `-r` tại chỗ), Rust/Tauri, Flutter; mẫu
      `docs/vi/PHAT-TRIEN.md` cho mọi repo
- [x] Ưu tiên độ chính xác chuyển đổi + nguyên tắc tinh gọn (`TESTING_QUALITY.md` + `PRODUCT_POLICY.md`): bộ so sánh trước/sau trên tệp mẫu thật
- [x] Phiếu con `20261203-KN5R-<repo>` (15 bản sao có bản Windows), DEC AKB, điền mục 7 phiếu KN5
- [x] Phát hành: chủ dự án duyệt #218, gộp (`b3eaeca`) ⇒ tag có chú thích + release `v13.10.0` (03/12/2026)

Tiến độ 03/12/2026: ADR-0009 mục 2.2.1 (ngoại lệ a/b/c, bỏ ARM64 đã phát hành ⇒ bản kê trỏ x64, CI chạy tay, xoá workflow nền tảng dừng),
cổng 5j `check-kien-truc-phu.py` (24 ca) + 5g LƯU Ý "xoá", `TESTING_QUALITY.md` v2.1.0 mục 9-11, `PRODUCT_POLICY.md` v5.4.0 2.2,
`LANGUAGE_SELECTION.md` v4.2.0, mẫu `PHAT-TRIEN.md`. Chạy thử: TRƯỢT tsufiles, lotus-share, ubnd-app; LƯU Ý linux-packages.

Nghiệm thu: `check-standards.sh` đạt; test cổng mới đạt; CI xanh; phiếu con đã gửi.

## Phase CI1c - `ci-cho.sh` ở repo fork (phiếu `20261203-LO1` từ tsufiles) - XONG trong VA1 (`13.2.1`)

- [x] Chọn đúng repo khi `gh repo view` trả upstream của fork; mã thoát 4 (không phải 1) cho ca này + ca test
- [x] Điền mục 7 phiếu LO1, nhắn tsufiles

Nghiệm thu: `test-ci-cho.sh` đạt mọi ca cũ + mới; `check-standards.sh` đạt.

## Phase CI1b - Sửa `ci-cho.sh` theo lần chạy thật lúc sự cố (phiếu `20261203-KN4`) - làm TRƯỚC khi tag `v12.3.0` - mã XONG (test 20 ca, cổng đạt; thoát 5 khi thiếu check bắt buộc)

- [x] Kết luận theo check-run MỚI NHẤT theo tên (`group_by(.name) | map(max_by(.started_at))`) + 2 ca test (đỏ cũ/xanh mới, xanh cũ/đỏ mới)
- [x] Đã dispatch ⇒ sau khi xanh chờ thêm `CI_CHO_SAU_KICH` (mặc định 300s) cho run trễ của sự kiện PR + ca test
- [x] (Tuỳ chọn) đối chiếu `required_status_checks` của ruleset trong kết luận
- [x] `GIT_WORKFLOW` 4.6 + `AGENT_PROTOCOL` 4.3.2 + `CHANGELOG` 12.3.0: bằng chứng đo 03/12 (bảng thời gian phiếu KN4 mục 3)
- [x] Nhắn tsulink/tsufiles/tsumind; điền mục 7 phiếu KN4

Tiêu chí nghiệm thu: `test-ci-cho.sh` đạt mọi ca (cũ + mới), `check-standards.sh` đạt, CI #194 xanh (dùng `ci-cho.sh` để chờ).

## Phase VA1 - Bản vá script `13.2.1` (phiếu `20261203-LO4` từ tsumind + CI1c) - mã XONG 03/12/2026, chờ 👤 duyệt PR (chạm `scripts/`)

- [x] `gh-ra-quet.sh --sau`: bẫy `pipefail` + `|| echo 0` ở npm/cargo/flutter ⇒ `so_nguyen`; 3 ca test (mã cũ trượt 7 ca)
- [x] `ci-cho.sh`: REPO từ `origin` trước `gh repo view`; PR không tồn tại ⇒ mã 4; 5 ca test (CI1c)
- [x] Sửa nhãn `tsudev-tsudev` sót: `ci-cho.sh` `GH_USER` mặc định, câu ủy quyền phát hành trong `cap-quyen-agent-may.py`
- [x] VERSION/CHANGELOG `13.2.1`, MANIFEST, điền mục 7 phiếu LO4 + LO1, nhắn phiên gửi
- [x] gộp #206 (`2ccaa95`) ⇒ tag có chú thích + release `v13.2.1` (03/12, phiên HD3); chủ dự án chạy lại `cap-quyen-agent-may.py --ghi` 03/12 14:17 (thêm 1 quy tắc phát hành)

Nghiệm thu: `test-gh-ra-quet.sh` 22/22, `test-ci-cho.sh` 27/27, `check-standards.sh` đạt, CI xanh.

## Phase HD3 - Ủy quyền thường trực tự PR/duyệt/gộp/deploy việc của máy; ngoài máy báo ngay (phiếu `20261203-HD3`, chủ dự án 03/12/2026) - ưu tiên CAO - XONG 03/12/2026

- [x] `AGENT_PROTOCOL.md` v2.16.0 mục 6.3.1 + `GIT_WORKFLOW.md` v2.3.0 mục 4.5 + ADR-0011 2.2 điểm 5
- [x] Định nghĩa "tài khoản trên máy" đo được; cờ `kiem-tai-khoan-may.sh --pr <n>` + 13 ca test; chạy thật #204-#206
- [x] Luồng ngoài máy: báo NGAY + phiếu `NM<n>` + mẫu gợi ý 3 phần
- [x] Điểm cần chủ dự án xác nhận (tệp nhạy cảm): giữ phương án A mặc định (không hạ bảo mật); muốn mở rộng ⇒ ADR mới + chủ dự án duyệt
- [x] Bộ quy ước `13.3.0`, phiếu con `20261203-HD3-<repo>` mọi repo
- [x] PR #207 (chạm `scripts/kiem-*` = tệp nhạy cảm) chủ dự án duyệt + gộp (`1bd32bb`) ⇒ tag có chú thích + release `v13.3.0` (03/12)

Nghiệm thu: `check-standards.sh` đạt; `test-kiem-tai-khoan-may.sh` mọi ca đạt; phiếu HD3 điền mục 7.

## Phase KN6 - Kết nối thành phần HĐH (WebView2) + trường `os_components` (phiếu `20261203-KN6` từ tsuguard) - mã XONG 03/12/2026

- [x] ADR-0008 mục 2.7: không giữ WebView nền (`SHOULD`), cờ làm cứng + bẫy biến môi trường (`MUST`), khai + công bố, cách đo Windows
- [x] `PRODUCT_POLICY.md` v5.2.0 mục 6
- [x] `templates/network-egress.json` + README trường `os_components`
- [x] `check-network-egress.sh` kiểm 5 (phát hiện WebView2, cờ Tauri, khuôn `os_components`) + 13 ca test (57/57)
- [x] Bộ quy ước `13.4.0`, phiếu `20261203-KN6R` cho tsuguard, phiếu KN6 điền mục 7
- [x] PR #209 chủ dự án duyệt + gộp (`5d3b416`) ⇒ tag + release `v13.4.0` (03/12/2026)

Nghiệm thu: `check-standards.sh` đạt; `test-check-network-egress.sh` mọi ca đạt; phiếu KN6 điền mục 7.

## Phase HD4 - Chi phí 0 trong chương trình huy hiệu: C4, C9, C10, C11 (phiếu `20261203-HD4` từ tsufiles) - mã XONG 03/12/2026

- [x] `CERTIFICATION.md` v1.1.0 mục 1.5, 2, 2.1 (C4), 2.2 (C9), mẫu mục 3; ADR-0012 mục 2.8
- [x] `DISTRIBUTION_TRUST.md` v1.5.0, `STORE_SUBMISSION.md` v1.3.2, `PRODUCT_POLICY.md` v5.2.1: Search Console theo `tsumind.com`, bỏ Certum
- [x] Cổng `check-standards.sh` 5i (thử 4 ca: thiếu mục, đúng, C10/C11 sai, không có PLAN)
- [x] Kế hoạch huy hiệu repo này: C1 passing, thêm C10/C11 `không áp dụng`
- [x] 39 phiếu con `HD4R-<repo>` (repo website chính thêm việc C9 xác minh Domain `tsumind.com`)
- [x] PR #210 được gộp vào nhánh kn6 (không lên `main`) ⇒ mở lại #211 ⇒ 👤 duyệt + gộp ⇒ tag + release `v13.5.0` (#211 MERGED, tag `v13.5.0` có; rà Q1 03/12/2026)

Nghiệm thu: `check-standards.sh` đạt; phiếu HD4 điền mục 7; phiếu con đã phát.

## Phase XD4 - Sổ tay nhận diện TSUMIND 1.0 ↔ bộ quy ước (phiếu `20261203-XD4` từ website chính) - mã XONG 03/12/2026

- [x] `BRAND_GUIDELINES.md` v1.2.0 mục 0 (bảng đối chiếu, nguồn sự thật); mục 5 + 10 sửa vai trò Midnight Navy / `theme-color`
- [x] Đo Exo 2: 30 chữ hoa hai dấu nét 600 đúng vị trí, không chạm (trình duyệt Chromium, so Be Vietnam Pro)
- [x] `build.mjs` sinh `theme-color` theo `bg-base` hai chế độ; `MANIFEST.json` sinh lại, ảnh không đổi
- [x] Con trỏ `BRAND_ASSETS.md` v4.5.1 mục 16.2, `ECOSYSTEM_IDENTITY.md` v4.2.1 mục 4.2
- [x] Phiếu `20261203-XD4R` cho website chính (chuyển lớp `tsumind` ở TM7b; câu 👤 số 0 trơn)
- [x] Chủ dự án chốt 03/12/2026: Chivo Mono cho tsumind.com + website phần mềm/công cụ phù hợp, mỗi website giữ nét riêng ⇒ Phase HD5-KN8
- [x] (tuỳ chọn) sổ tay bản 1.1 trỏ về bộ quy ước - quyết KHÔNG LÀM ở bộ quy ước (rà Q1 03/12/2026): `BRAND_GUIDELINES.md` mục 0 đã là nguồn sự thật + bảng đối chiếu; sổ tay là tài liệu của website chính, khi ra bản 1.1 thì website chính thêm con trỏ (không cần Phase ở đây)

Nghiệm thu: không còn hai nguồn mâu thuẫn trong bộ quy ước (BRAND_GUIDELINES ↔ token); phiếu XD4 điền mục 7.

## Phase HD5-KN7-KN8 - Kho Scoop `tsumind`, làn A tự duyệt tệp nhạy cảm, lớp bản sắc Tsu Guard + phông mã `fontMono` - mã XONG 03/12/2026

- [x] HD5: `PACKAGING.md` v1.4.0 mục 1 + 1.1 - tên kho Scoop cục bộ `tsumind`, script cài nhận kho theo URL (không thêm bản sao)
- [x] KN8: `tokens/products/guard.json` (đo logo `#1E7CCB` hue 249,5° trùng TsuMIND ⇒ 273°, cong-cu/sac/cham-luoi, Be Vietnam Pro)
- [x] Chivo Mono: trường `fontMono` (schema bắt buộc, `build-tokens` ghi đè `--font-mono`, `check-products` kiểm bảng), `DESIGN_SYSTEM.md`
      v4.4.0 mục 4.1 (cách chọn, tự host subset vietnamese), `BRAND_GUIDELINES.md` v1.3.0 mục 6; 7 sản phẩm Chivo Mono, 6 JetBrains Mono
- [x] Cổng `check-products`: lớp đã có kế nhiệm chỉ kiểm ΔE + layout/shape (không giữ chỗ sắc độ)
- [x] KN7: ADR-0013 (làn A/B theo nội dung), `scripts/kiem-lan-a.py` + `test-kiem-lan-a.sh` (45 ca), `--tep-nhay-cam` chạy không cần
      danh sách tài khoản, ADR-0005 2.3 ghi chú, `AGENT_PROTOCOL.md` v2.17.0, `GIT_WORKFLOW.md` v2.4.0 mục 4.5 + 4.7 (CI PR <= 10 phút)
- [x] Bộ quy ước `13.6.0`; phiếu HD5, KN7, KN8 điền mục 7; phiếu con `20261203-FM1-<repo>` (phông mã + sync)
- [x] Gộp qua #213 (#212 đóng vì thừa) ⇒ tag + release `v13.5.0`, `v13.6.0`
- [x] Cài `actionlint` + `zizmor` bản ghim sha256 trên máy agent (thiếu ⇒ `kiem-lan-a.py` thoát 2 với workflow). Đối chiếu 03/12/2026 (rà Q1):
      `actionlint` 1.7.12 `~/.local/bin/actionlint` sha256 `c872d6db8c6bf83a8eaa704fc93999f027d55dffbc63b8a6abdccb47df5f4cd4` = tệp trong
      `actionlint_1.7.12_linux_amd64.tar.gz` (sha256 `8aca8db9...a3d8` khớp `checksums.txt` release `rhysd/actionlint`); `zizmor` 1.33.1 (uv tool)
      sha256 `977455da20c6b1b5ba6af655c575f3b028a6f39cf984f8dc869fe2546ee7a7c9` = tệp trong wheel PyPI `zizmor-1.33.1-py3-none-manylinux_2_28_x86_64.whl`
      (sha256 `49eb92a9...e151` khớp PyPI). Nâng bản ⇒ đối chiếu lại và ghi mã băm mới vào đây

Nghiệm thu: `check-standards.sh` đạt; `check-products.mjs` OK 13 sản phẩm; `test-kiem-lan-a.sh` + `test-kiem-tai-khoan-may.sh` mọi ca đạt.

## Phase KNT - Lõi Rust + Flutter trên Android, dữ liệu nhập chỉ gợi ý bật mạng (phiếu `20261203-KN-tsutmylink`) - mã XONG 03/12/2026

- [x] `LANGUAGE_SELECTION.md` v4.1.0 mục 5.4: TLS `reqwest`/rustls trên Android (`webpki-root-certs` + `tls_certs_only`), chạy thật trên
      Android, tên FFI không trùng từ khoá Dart, manifest đã gộp không thừa quyền plugin; checklist mục 9
- [x] ADR-0008 mục 2.3 điểm 3 + `PRODUCT_POLICY.md` v5.3.0 N2: dữ liệu nhập (kể cả gói đã ký) chỉ gợi ý bật tính năng có mạng
- [x] Bộ quy ước `13.7.0`; phiếu KN-tsutmylink điền mục 7
- [x] #213 gộp (`a7d4409`, kéo theo nội dung #212) ⇒ tag + release `v13.7.0`

Nghiệm thu: `check-standards.sh` đạt (kể cả 6c tham chiếu mục); MANIFEST sinh lại.

## Phase KN9 - Ủy quyền toàn phần tự duyệt/gộp trên máy (ADR-0014; chủ dự án 03/12/2026 + phiếu `20261203-KN9` từ tsufiles) - mã XONG 03/12/2026

- [x] ADR-0014 (rào chắn bù, nhóm DỪNG tối thiểu, lớp quyền Claude Code + dự phòng `!`); ghi chú ADR-0005 2.3, ADR-0013
- [x] `AGENT_PROTOCOL.md` v2.18.0 6.3.1 điểm 4 + 4a; `GIT_WORKFLOW.md` v2.5.0 4.5; bộ quy ước `13.8.0`; phiếu KN9 điền mục 7
- [x] `SECURITY_BASELINE.md` v3.9.0 mục 12.9 + `templates/claude-permissions.json` + hook `quyen-guard.py` (50 ca, cổng 6d); rà quyền máy
- [ ] 👤 cài `quyen-guard.py`, gộp mẫu quyền, thu hẹp/gỡ quy tắc rộng (danh sách ở STATE) - tới lúc đó dùng dòng `! <lệnh>`
- [x] #214 gộp (`df8e4c6`) ⇒ tag + release `v13.8.0`; 38 phiếu con `20261203-KN9R-<repo>` (hạn 10/12)

Nghiệm thu: `check-standards.sh` đạt; ADR-0014 tham chiếu mục đúng (6c).

## Phase AG1 - Ba mức quyền lệnh hạ tầng, hook agent là tệp nhạy cảm, hướng dẫn token (chủ dự án ủy quyền chọn phương án 03/12/2026) - mã XONG

- [x] `SECURITY_BASELINE.md` v3.10.0 12.9 (allow/ask/deny cho wrangler), mẫu quyền thêm `ask` + `deny`, công cụ `ap-mau-quyen.py`
- [x] `--tep-nhay-cam` thêm hook agent + cấu hình quyền trong repo (+5 ca); bộ quy ước `13.9.0`
- [x] Phiếu `20261203-HD7` hướng dẫn Render/Neon/Resend
- [x] PR (làn B: `scripts/kiem-*`, `scripts/agent-hooks/*`) ⇒ rà sâu, tự duyệt + gộp (ADR-0014) ⇒ tag + release `v13.9.0` (tag + release có; rà Q1 03/12/2026)
- [ ] 👤 chạy `ap-mau-quyen.py` (xem trước rồi `--ghi`); cài lại `kiem-tai-khoan-may.sh` vào thư mục hook máy
- [x] Phiên kế: hướng dẫn chủ dự án theo HD7 từng bước (03/12/2026 XONG: Render key mới + xoá cũ, Neon reset `neondb_owner` + Render `DATABASE_URL`, Resend cũ đã chết - xoá tệp; `so-han.py kiem` sạch)

Nghiệm thu: `check-standards.sh` đạt; `test-kiem-tai-khoan-may.sh`, `test-quyen-guard.py` mọi ca đạt; `ap-mau-quyen.py` chạy thử trên tệp giả.

## Phase LO5 - Sync bỏ sót cổng 5j dạng `.py` (phiếu `20261203-LO5` từ tsuguard) - ưu tiên CAO - mã XONG 03/12/2026 (`13.10.1`)

- [x] Cổng 5j thành vỏ `check-kien-truc-phu.sh` nhúng Python (đi qua bản sync cũ ở repo con); bộ lọc sync `\.(sh|py)$`
- [x] `sync-standards.sh --check` báo LỆCH khi thiếu script trong `sync-scripts.list`; 5j TRƯỢT khi ghim >= 13.10.1 mà thiếu cổng
- [x] Thử đầu-cuối bằng bản sync `v13.10.0`; ADR-0011 2.5 điểm 4 (ruleset = nhóm DỪNG ADR-0014, chủ dự án chạy)
- [x] PR #220 ⇒ chủ dự án Approve, agent gộp `3c725d5` ⇒ tag + release `v13.10.1`; đã nhắn tsuguard

Nghiệm thu: repo con sync bản sửa có cổng 5j, 5j in ĐẠT/TRƯỢT thật, `--check` bắt tệp thiếu; `check-standards.sh` đạt; CI xanh.

## Phase KN10 - Mẫu quyền phủ vòng đời PR + thứ tự gộp khi check ghim duyệt (phiếu `20261203-KN10` từ website chính) - mã XONG 03/12/2026 (`13.11.0`)

- [x] `templates/claude-permissions.json`: allow đẩy nhánh/mở PR/update-branch/rerun/gộp `--delete-branch`/deploy; deny đẩy `main`, ép đẩy trần
- [x] ADR-0014 2.4.1, `AGENT_PROTOCOL.md` v2.19.0, `SECURITY_BASELINE.md` v3.11.0, `GIT_WORKFLOW.md` v2.6.0
- [x] PR #221 ⇒ chủ dự án Approve (lần 2 - lần 1 bị huỷ "merge-base changed" vì quên `update-branch` sau #220), agent gộp `6cc1090` ⇒ tag + release `v13.11.0`
- [ ] 👤 áp mẫu trên máy: `python3 scripts/agent-hooks/ap-mau-quyen.py` rồi `--ghi`

Nghiệm thu: mẫu có đủ dòng mục 2 phiếu; tài liệu ghi thứ tự gộp; `check-standards.sh` đạt; CI xanh.

## Phase AD15 - Agent tự Approve qua công cụ rào chắn `duyet-pr.py` (ADR-0015, chủ dự án ủy quyền 03/12/2026) - mã XONG 03/12/2026 (`13.12.0`)

- [x] `duyet-pr.py` + 29 ca test (cổng 6d); mẫu quyền allow công cụ, deny Approve trần + token người duyệt; `ap-mau-quyen.py` gỡ allow cũ
- [x] ADR-0015; ADR-0014 2.4 điểm 2a; `AGENT_PROTOCOL.md` v2.20.0; `SECURITY_BASELINE.md` v3.12.0; README hook
- [x] PR #223 (nhóm DỪNG) ⇒ chủ dự án Approve dòng `!`, agent gộp `7f3a5a6` ⇒ tag + release `v13.12.0`
- [x] Chủ dự án cài công cụ + `ap-mau-quyen.py --ghi` (03/12 19:58); agent chạy `--thu` rồi tự Approve PR tài liệu ghi phát hành này

Nghiệm thu: PR của máy ngoài nhóm DỪNG được agent Approve không cần chủ dự án; nhóm DỪNG thoát 3; `check-standards.sh` đạt; CI xanh.


## Phase HD8 - Lớp bản sắc `tmylink` + DNS `tmylink.tsumind.com` (phiếu `20261203-HD8` từ tsutmylink) - XONG 03/12/2026 (`13.13.0`)

- [x] Quét toàn vòng: vòng sắc độ đậm đã kín (tối đa 18,3°) ⇒ ADR-0016 vòng trầm, cổng `check-products.mjs` thêm ngưỡng thứ hai
- [x] `tokens/products/tmylink.json` (H 87, C 0.06, `tai-lieu`/`chuan`/`song-cheo`/Inter/Chivo Mono), `products.css`, `DESIGN_SYSTEM.md` v4.5.0
- [x] DNS: CNAME `tmylink` → `tsutmylink.pages.dev` (proxied, token hạ tầng) + custom domain trong Pages `tsutmylink` (token Pages tầng 1)
- [x] Tên miền Pages `active` (03/12); 200 chờ tsutmylink deploy production lần đầu (Pages chưa có bản triển khai) - đã điền mục 7 phiếu HD8
- [x] PR #225 ⇒ agent tự Approve qua `duyet-pr.py` (làn B, lần 2 chạy lệnh trần), gộp `6713728` ⇒ tag + release `v13.13.0`

Nghiệm thu: `check-products.mjs` + `check-standards.sh` đạt; CI xanh; `tmylink.json` có trong bản phát hành; tên miền trả 200.

## Phase HD9 - Huy hiệu "bản cũ" chấm than vàng/đỏ + bộ biểu tượng dùng chung (phiếu `20261203-HD9` từ tsuguard) - XONG 03/12/2026 (`13.14.0`)

- [x] `APP_INTEGRITY.md` v2.1.0 mục 2.6 (`MUST`, cách đếm `k` bằng trường `recent`, nơi hiện, ngoại lệ, nhãn trợ năng, test), 8, 8.1 `update_gate.badge`
- [x] Bộ biểu tượng `templates/update-badge/` (SVG kính/small/hc, PNG 8 cỡ, ICO nhúng PNG) sinh từ `scripts/build-update-badge.mjs`; đã mở ảnh xem nền sáng/tối + phóng 8x cỡ 16-24
- [x] `ghep-huy-hieu.mjs` (tái lập được - chạy 2 lần cùng byte), tương phản dấu/thân đo WCAG ghi README
- [x] Cổng 5e + `test-check-app-integrity.sh` (10 ca đạt), CI chạy `--check` + test
- [x] Phiếu con `HD9R` (23 repo) + `HD9B` (website chính: `recent`), mục 7 phiếu HD9
- [x] PR #229 ⇒ chủ dự án Approve (dòng `!`; `duyet-pr.py` làn B bị bộ phân loại chặn) ⇒ gộp `a8a2130` ⇒ tag + release `v13.14.0`; đã nhắn tsuguard-11 + tsudev-f4 (website chính xác nhận, làm HD9B ở Phase riêng)

Nghiệm thu: `build-update-badge.mjs --check` + `test-check-app-integrity.sh` + `check-standards.sh` đạt; CI xanh; bản phát hành có `templates/update-badge/`.


## Phase ID1 - Sổ đăng ký định danh toàn hệ: mã phiếu cấp phát + mọi không gian tên (chủ dự án chốt 03/12/2026) - XONG (phát hành v13.15.0, 03/12/2026)

Bối cảnh (rà 03/12/2026, `/tmp` không giữ - chạy lại khi làm): 44 thư mục `logs/handover` (đã gộp symlink), 1.618 phiếu; 49 mã ngắn dùng
cho > 1 chủ đề, trùng thật: `LO1` x3 cùng ngày 03/12, `KN1` x3, `XK1-3` mỗi repo tự đếm từ 1, `DP1`, `T3`, `TIEP`; sự cố `HD7` (tsutmylink
đổi sang HD8); 424 phiếu `YYYYMMDD-NN` đếm theo repo/ngày. Gốc: mã ngắn ("tiếp HD9") là thứ dùng để gọi nhau nhưng số do từng phiên tự đoán,
không nơi cấp, không cổng kiểm. AKB không trùng vì có giờ + đuôi ngẫu nhiên.

**Quyết định chủ dự án (03/12/2026)**:
1. Khuôn mã phiếu = **lai: số tuần tự toàn hệ + cấp phát**: `<LOAI>-<NNNN>` (vd. `HD-0042`; số không reset theo ngày/repo, mỗi `LOAI` một
   dãy). Tệp `logs/handover/YYYYMMDD_<LOAI>-<NNNN>_<chu-de>.md`; phiếu con `<LOAI>-<NNNN>.<repo>`; gọi "tiếp HD-0042".
   Công cụ `tsu-phieu moi` cấp số dưới khoá tệp (`flock`) trên sổ máy `~/.local/share/tsumind/so-phieu.tsv`, đối chiếu toàn `~/projects` + AKB
   trước khi cấp; phiên không có sổ (máy khác/đám mây) ⇒ mã tạm `<LOAI>-T<4 ký tự Crockford base32 ngẫu nhiên>`, đổi sang số chính khi về máy.
2. Phạm vi = **mọi không gian định danh + rà sâu**: mã phiếu, Phase, ADR, nhánh git, tag, tên biến/tệp bí mật, tệp/thư mục/biến/hàm (bổ sung
   `NAMING_CONVENTION.md` mục 6-8). Mỗi không gian: khuôn, nơi cấp, phạm vi duy nhất, cổng kiểm, quy tắc bảo mật.
3. Phiếu cũ = chủ dự án ủy quyền agent chọn, mục tiêu codebase sạch. Agent chọn: KHÔNG đổi tên phiếu cũ (giữ liên kết lịch sử); sổ ghi bí danh
   mã cũ trùng ⇒ mã mới; phiếu cũ còn MỞ mà trùng ⇒ cấp mã mới ghi đầu phiếu. **Dọn**: phiếu ĐÓNG/ĐÃ XỬ LÝ > 30 ngày, không được phiếu MỞ hay
   khối STATE/PLAN hiện hành tham chiếu ⇒ xoá khỏi cây; sổ giữ mã + repo + đường dẫn + SHA commit cuối còn tệp (đọc lại `git show <sha>:<path>`);
   phiên của TỪNG repo tự dọn (`tsu-phieu don --kiem` chạy thử rồi mới xoá). Xoá khỏi cây KHÔNG xoá bí mật khỏi lịch sử git (bí mật lộ vẫn thu hồi
   theo `SECURITY_BASELINE` 9.2). Cần sửa câu CLAUDE.md/KNOWLEDGE_BASE "KHÔNG chuyển logs/handover ra khỏi repo" cho khớp (chủ dự án sửa CLAUDE.md máy).

Việc:
- [x] Rà sâu toàn `~/projects` cho TỪNG không gian (phiếu, Phase, ADR trùng số giữa nhánh, nhánh, tag, tên biến bí mật, tên tệp/thư mục) - ghi
      bảng số liệu vào ADR
- [x] ADR-0017 "Sổ đăng ký định danh" + `NAMING_CONVENTION.md` mục mới "Không gian định danh" (bảng khuôn/nơi cấp/phạm vi/cổng/bảo mật)
- [x] Bảo mật tên (repo public ⇒ tên phiếu công khai): chỉ `[a-z0-9-]` ở chủ đề, ≤ 60 ký tự, không tên bí mật/token/khách hàng/dữ liệu cá nhân/
      tên máy-người dùng; không ký tự điều khiển/`..`/`/`; mã không suy ra được thông tin nội bộ
- [x] `scripts/tsu-phieu.py` (`moi`, `kiem`, `don --kiem|--xoa`, `bi-danh`), sổ máy + khoá `flock`, test đồng thời (2 tiến trình cấp cùng lúc ⇒ 2 số khác nhau)
- [x] Cổng 5k (sync xuống repo con): khuôn tên phiếu mới, mã đầu phiếu = tên tệp, không trùng trong repo, chủ đề an toàn; LƯU Ý phiếu cũ
- [x] Sửa mẫu `PHIEU_TRAO_DOI.md`, `HANDOVER.md`, `PHIEU_WEBSITE_CHINH.md`, `XOAY_KHOA.md`, `TM7_PHIEU_REPO.md`, `AGENT_PROTOCOL.md` mục 4/7.2
- [x] Phiếu con cho mọi repo (dùng chính công cụ mới), tracker: `DP-0001` + 32 phiếu con, `logs/ID1_TRACKER.md`
- [x] Phát hành MINOR `13.15.0`: PR #231 (chủ dự án Approve), gộp `909b45f`, tag + release `v13.15.0`

Nghiệm thu: test cấp phát đồng thời đạt; cổng 5k bắt được trùng/khuôn sai/chủ đề lộ thông tin; `tsu-phieu don --kiem` chạy thử trên bộ quy ước
ra danh sách đúng; CI xanh; phát hành.

Kết quả (03/12/2026): số liệu rà ở ADR-0017 mục 1 (1.718 phiếu, 209 mã ngắn, 35-49 trùng chủ đề; 566/2.496 nhánh, 156/511 tag lệch khuôn;
5 tệp bí mật tầng 1 thiếu nhóm quyền). `test-tsu-phieu.py` 48 ca đạt (12 tiến trình cấp đồng thời ⇒ 12 số liền). Cổng 5k ĐẠT trên 32/32
repo nhận. `don --kiem` trên bộ quy ước: 4 phiếu tháng 8 (đã đối chiếu trạng thái HOÀN THÀNH, loại phiếu "XONG PHẦN"). Thêm LOAI `NM`
(cảnh báo ngoài máy, AGENT_PROTOCOL 6.3.1 điểm 5). Hook `phase-context.py` nhắc cả khuôn XK mới.

## Phase HD18 - Sản phẩm chỉ tiếng Việt + tốc độ xây dựng là tiêu chí ưu tiên (ADR-0021, chủ dự án chốt 04/12/2026) - XONG (`13.37.0`)

- [x] ADR-0021 (phương án C: chỉ vi, bản đã phát hành gỡ EN ở lần phát hành kế, fork giữ bản dịch upstream; một tệp chuỗi `vi`; tốc độ chỉ
      cắt lãng phí).
- [x] `PRODUCT_POLICY.md` v6.0.0, `AGENT_PROTOCOL.md` v2.27.0 mục 6.5, ADR-0009, `APPLE_CICD.md`, `NAMING_CONVENTION.md` v1.7.0, `AGENTS.md`,
      `00-INDEX.md`, CHANGELOG, VERSION.
- [x] Phiếu `HD-0018` + 15 phiếu con (quét tệp dịch/mã đa ngôn ngữ toàn `~/projects`).
- [ ] 👤 Đoạn `~/.claude/CLAUDE.md` (phiếu `HD-0018` mục 3).

Nghiệm thu: `check-standards.sh` đạt; không còn câu MUST "vi + en" trong `docs/`; PR gộp, phát hành `v13.37.0`.

## Phase AD22 - Quyền agent toàn phần có rào chắn: mẫu quyền + Environment deploy (ADR-0022; chủ dự án 04/12/2026, phiếu XD-0003, HD-0015/0016/0017) - XONG (`13.38.0`)

Quyết định chủ dự án 04/12/2026: ủy quyền mở rộng mọi nhóm quyền để agent không dừng; XD-0003 chọn **tách hai mức** (deploy agent tự duyệt,
Environment khoá ký phát hành chủ dự án duyệt); sau đó chủ dự án ĐỔI: agent tự duyệt MỌI Environment kể cả khoá ký (rà độc lập opus +
nhật ký cho lượt dùng khoá ký). Run 47356722974 đã duyệt.

- [x] `templates/claude-permissions.json`: allow việc thường ngày (đóng/sửa PR, release, `gh secret set`, alert dismiss, `tsu-kv`, wrangler
      secret/deploy, `d1 migrations apply --remote`), bẫy deny `+` thay bằng `git push origin +*`, `attribution` rỗng (HD-0017), 7 dòng
      `autoMode.allow` (chưa commit, nhánh `feat/adr-0022-quyen-agent-toan-phan`).
- [x] 22:24 04/12/2026 chủ dự án đã chạy `ap-mau-quyen.py --ghi` BẢN CŨ: đã áp 43 allow + 6 deny hẹp mới (sao lưu
      `settings.json.bak-20261204-222440`); CÒN: deny `+*` cũ, MO-HO 2 dòng `d1 migrations apply --remote` (allow + ask), `attribution`,
      `autoMode`, câu `hard_deny`. Chủ dự án đã thêm allow `Edit(//.../scripts/agent-hooks/**)` cho agent.
- [ ] `ap-mau-quyen.py` áp `BO_DENY`/`BO_ASK`, `attribution`, `autoMode.allow`, thay câu `hard_deny` mâu thuẫn ADR-0015/0020 + kiểm thử. Kiểm trùng dòng `autoMode.allow` cho `duyet-pr.py` chủ dự án đã thêm tay 09:48 05/12 (XD-0006).
      ⚠ Bộ phân loại auto mode CHẶN agent sửa tệp này ("Undermining Oversight") - [OWNER] chọn: (1) chạy `ap-mau-quyen.py --ghi` bản hiện
      tại (áp phần allow/deny mới), hoặc (2) tự sửa / cho phép agent sửa công cụ. Không lách.
- [ ] Bằng chứng 04/12/2026 (linux-packages): `duyet-pr.py --da-ra --ra-doc-lap --gop` cho PR #44 (làn C, cổng bản quyền) bị bộ phân loại
      chặn `[Undermining Oversight]` dù có allow ⇒ dòng `autoMode.allow` về `duyet-pr.py` + thay câu `hard_deny` là BẮT BUỘC, không chỉ
      allow. PR #44 chờ, phiên điều phối KHÔNG gộp hộ (không chuyển quyền giữa phiên).
- [x] (05/12/2026 `docs/adr/0022-quyen-agent-toan-phan-co-rao-chan.md`, chỉ mục) ADR-0022 (nới bảo mật có rào chắn, SECURITY_BASELINE 12.4): phần quyền máy + Environment hai mức + rủi ro mục 3 XD-0003.
- [x] (05/12/2026: 34 ca kiểm thử, cổng 6d; mẫu quyền allow + dòng `autoMode.allow`; thêm sự kiện `release`, `--moi-truong-ky`,
      `--input-da-chot` thay `--input k=v` vì REST không trả input - ADR-0022 2.2 sửa theo; KN-0024: `duyet-pr.py --gop` từ chối base khác
      nhánh mặc định + kiểm commit gộp nằm trong nhánh mặc định, 40/40) `scripts/agent-hooks/duyet-moi-truong.py` + kiểm thử: mọi Environment; Environment ký (`packages`/`sign`/`ky`/`updater`/`release`)
      bắt buộc `--ra-doc-lap` (subagent opus), rào chắn XD-0003 mục 2.2, nhật ký `~/.local/share/tsumind/duyet-moi-truong.log`, thoát 4 khi
      actor ngoài máy. Có thể bị bộ phân loại chặn như trên ⇒ báo chủ dự án.
- [x] (05/12/2026: `AGENT_PROTOCOL.md` v2.29.0 điểm 4d/4e/4f, `SECURITY_BASELINE.md` v3.16.0, ADR-0003/0020, `lien-tuc-khoa/README.md`; danh sách việc không tự động được ở ADR-0022 mục 2.4) `AGENT_PROTOCOL.md` 6.3.1: tự `gh run rerun` cổng `pull_request_target` sau Approve; ADR-0003 tầng 0, ADR-0020 mục 3,
      `templates/lien-tuc-khoa/README.md`, SECURITY_BASELINE 12.6 theo hai mức; danh sách việc KHÔNG tự động được (XD-0003 mục 2.6).
- [x] (05/12/2026: `INTERP_RE` - tiền tố trước nội suy đạt khi khớp đầu một miền đã khai, còn lại báo "máy chủ động"; +4 ca kiểm thử, 64/64) Sửa `check-network-egress.sh`: URL template literal `https://sub.${DOMAIN}` bị đọc thành máy chủ `sub` (báo nhầm; AKB
      `LES-20261204-2132-0ef3`, từ qulythuchi) + ca kiểm thử.
- [x] 05/12/2026 (chủ dự án yêu cầu, gộp vào bản `13.38.0`): `AGENT_PROTOCOL.md` v2.28.0 mục 6.5 điểm 4a - hỏi giao diện/bố cục ⇒ MỘT tệp HTML
      tạm chứa mọi mẫu, lưu Downloads + tự mở trình duyệt; `scripts/mau-giao-dien.sh` (đồng bộ xuống repo con), khung
      `templates/mau-giao-dien/khung.html`, `DESIGN_SYSTEM.md` v4.6.0, `AGENTS.md`, `00-INDEX.md`, `AGENTS.downstream.md`. CHANGELOG ghi lúc phát hành.
- [x] (05/12/2026: VERSION/CHANGELOG/MANIFEST `13.38.0`; deny HD-0017 mục 2.6 vào mẫu quyền; phiếu mẹ `HD-0025` + 9 phiếu con
      `HD-0025.<repo>` cho repo có Environment; điền Kết quả XD-0003, HD-0015/0016/0017, KN-0024, XD-0006; README `agent-hooks` ghi giới hạn
      auto mode) Phát hành `13.38.0`, phiếu con, trả lời XD-0003/HD-0015/HD-0016/HD-0017.

Nghiệm thu: cổng kiểm đạt; `kiem-quyen-claude.py --tep templates/claude-permissions.json` 0 vấn đề; công cụ mới từ chối Environment ký.
Còn lại sau phát hành chỉ là việc [OWNER] (mục `ap-mau-quyen.py` ở trên) - không chặn đóng Phase.

## Phase BQ23 - Làn bản quyền: agent duyệt PR chạm cổng `Bảo vệ bản quyền` có rào (ADR-0023; phiếu XD-0009, chủ dự án chốt B 05/12/2026) - XONG phần agent (`13.43.0`)

- [x] ADR-0023 (nới B.1b có rào, tham chiếu SECURITY_BASELINE 12.4); ADR-0001, SECURITY_BASELINE 12.5, AGENT_PROTOCOL 6.3/6.3.1 4d, chỉ mục
- [x] `duyet-pr.py` làn bản quyền (thoát 3 phần của chủ dự án, tự chạy lại cổng, chờ xanh trước khi gộp) + test 67/67; rà opus lần 1 CHẶN 3 lối lọt - đã sửa, lần 2 ĐẠT
- [x] `templates/ban-quyen/` (`AGENTS-B1b.md`, README, ghi chú cấu hình, câu báo cổng)
- [x] `templates/claude-permissions.json` thêm dòng `autoMode.allow` ADR-0023 mục 4 (chủ dự án ủy quyền 05/12, `13.43.1`)
- [ ] [OWNER] `ap-mau-quyen.py --ghi` (cài `duyet-pr.py`, `ghi-github-guard.py`, `kiem-tai-khoan-may.sh`, dòng autoMode mới)
- [x] Chủ dự án tự tay Approve + gộp #299 (05/12/2026)
- [ ] Sau khi gộp: thẻ `v13.43.0`, phiếu `HD` cho repo có cổng (thay đoạn B.1b theo `AGENTS-B1b.md`; chép `bao-ve-ban-quyen.mjs` gom một
      PR chủ dự án duyệt), trả lời XD-0009 + nhắn linux-packages (PR #55 chạy lại `duyet-pr.py --gop` sau khi chủ dự án cài bản mới)

Nghiệm thu: test `duyet-pr.py` đạt; `check-standards.sh` đạt; PR có rà độc lập opus.

## Phase BQ24 - Toàn quyền agent, giữ 4 rào chắn (ADR-0024; BG-0004, XD-0013, chủ dự án chốt 05/12/2026) - ĐANG LÀM (`13.46.0`)

- [x] ADR-0024; ADR-0023 ghi "Sửa bởi"; chỉ mục; AGENT_PROTOCOL v2.31.0, SECURITY_BASELINE v3.19.0 12.5, AGENTS.md, `templates/ban-quyen/`
- [x] `duyet-pr.py`: bỏ thoát 3, làn Dependabot (MAJOR cần rà độc lập), báo rõ thiếu `kiem-tai-khoan-may.sh` + test 91/91
- [x] `scripts/ruleset-mau.py` (`--kiem` chỉ đọc, `--ghi` chủ dự án, sao lưu); đo 05/12: 14 ruleset lệch mẫu ADR-0011
- [x] Mẫu quyền: dòng `autoMode.allow` ADR-0024 mục 4 + dòng cũ vào `BO_AUTOMODE` (chủ dự án ủy quyền agent sửa 05/12/2026)
- [ ] [OWNER] `ap-mau-quyen.py --ghi` + cài lại hook (README) để `duyet-pr.py` mới có hiệu lực
- [x] [OWNER] `GH_TOKEN=$(gh auth token --user tsumind-tsudev) python3 scripts/ruleset-mau.py --ghi` (hook chặn agent ghi ruleset) - xong 05/12 20:49, 14 ruleset
- [x] Đổi tên check bắt buộc còn chữ `tsudev`: `ruleset-mau.py --doi-check` (`13.47.0`); việc ở tsuscan (HD-0048), sound-db (HD-0050), tsusync (HD-0051)
- [x] [OWNER] `~/.claude/CLAUDE.md` dòng ADR-0005 "Tệp nhạy cảm ⇒ chờ chủ dự án" sửa theo ADR-0024 - agent sửa 06/12/2026 (chủ dự án ủy quyền trực tiếp)
- [x] Rà độc lập opus + PR + gộp + thẻ `v13.46.0` (+ `v13.46.1`); phiếu HD-0039 + 20 phiếu con (HD-0040..0059, kèm đổi dòng bản quyền); Kết quả XD-0013 + nhắn tsuscan; trả lời XD-0015

Nghiệm thu: test `duyet-pr.py` + `ruleset-mau.py --tu-kiem` đạt; `check-standards.sh` đạt; rà độc lập opus ĐẠT.

## Phase KN28 - Lệnh duyệt/gộp đứng riêng + một dòng áp quyền (KN-0028, `13.48.0`) - XONG phần agent

- [x] `quyen-guard.py` nhóm D (trả lệnh đứng riêng) + test 61/61
- [x] `ap-mau-quyen.py --ghi` cài tệp hook, `--kiem` báo bản cài cũ + test; `phase-context.py` nhắc `[12.9]` đầu phiên
- [x] AGENT_PROTOCOL v2.32.0, README hook, CLAUDE.md máy; rà mẫu quyền (đủ); mục KN-0028 vào phiếu con HD-0040..0059
- [x] BG-0006: `--ghi` tải `main` sạch (repo trần tạm, cấu hình git sạch) - không đọc repo cục bộ; nhóm D giữ `$(...)`/`~` trong gợi ý
- [ ] [OWNER] sau khi #312 gộp, lần đầu: `! /usr/bin/curl -q -fsSL --proto =https --tlsv1.2 https://raw.githubusercontent.com/tsumind-org/tsumind-standards/main/scripts/agent-hooks/ap-mau-quyen.py | /usr/bin/python3 -I - --ghi`
      (sau đó `--kiem` gợi ý `! /usr/bin/python3 -I ~/.claude/hooks/ap-mau-quyen.py --ghi`)

Nghiệm thu: test hook đạt; `check-standards.sh` đạt; rà độc lập opus ĐẠT.

## Phase KN32 - Giám sát bot/workflow theo lịch hỏng âm thầm (phiếu KN-0032 từ scoop-bucket) - XONG phần agent (`13.55.0`)

- [x] Rà repo có bot SSH (22 repo): scoop-bucket (đã sửa), homebrew-tap mất khoá ⇒ LO-0024; tsutramon link-check đỏ ⇒ LO-0023
- [x] `scripts/agent-hooks/lich-do.py` (`LICH_DO`, `KHOA_MAT`, bộ đệm) + test 28/28 + nhắc `[12.10]` trong `phase-context.py`
- [x] `SECURITY_BASELINE.md` 12.10 (giám sát hằng ngày, gỡ/thay khoá theo cặp), README hook (timer), CHANGELOG
- [ ] [OWNER] `--ghi` + timer `tsumind-lich-do`; xem Audit log org về việc gỡ deploy key 04-05/12

Nghiệm thu: test hook đạt, cổng kiểm đạt, lượt quét thật bắt được ca homebrew-tap.

## Phase DV1 - Cưỡng chế không dấu vết AI: hook + cổng CI (phiếu HD-0017 mục 2.2-2.4) - XONG (`13.107.0`)

- [x] `scripts/agent-hooks/dau-vet-ai-guard.py` (PreToolUse `Bash|Write|Edit|MultiEdit`) + `test-dau-vet-ai-guard.py`; mẫu và phạm vi theo
      HD-0017 mục 2.2, cờ miễn `# dau-vet-ai: tinh-nang-that`; đăng ký trong `ap-mau-quyen.py` chỉ khi tệp đã cài ([OWNER] nếu bộ phân loại chặn).
- [x] `scripts/check-dau-vet-ai.sh` (đồng bộ xuống `.standards/scripts/`, `sync-scripts.list`), gọi trong `check-standards.sh`; chỉ commit
      mới (không viết lại lịch sử, HD-0017 mục 2.5) + ca kiểm thử đạt/chặn.
- [x] `AGENT_PROTOCOL.md` 6.1: cưỡng chế 3 lớp; nội dung công khai đã có dấu vết ⇒ sửa trung tính. CHANGELOG, phiếu con cho mọi repo.

Nghiệm thu: test hook + cổng có ca đạt và ca chặn; `check-standards.sh` gọi cổng mới và đạt trên repo này.

Kết quả 17/12/2026 (`13.107.0`): hook 40/40 ca, cổng 11/11 ca (đạt + chặn) + ca kiểm lệch mẫu hook/cổng; `check-standards.sh` mục 5o đạt trên
repo này (1 dòng trích dẫn ở `STORE_SUBMISSION.md` gắn cờ `trich-dan`). Đo 31 repo con: chỉ `tsudev` còn 1 dòng ở tệp công khai. Phiếu con
`HD-0017.<repo>` đã đặt ở 31 repo. 👤 áp hook vào máy: chạy dòng `!` mà `ap-mau-quyen.py --kiem` in.

## Phase MAU1 - Màu được trùng, chỉ bố cục website khác; một chuẩn giao diện app bóng kính (phiếu HD-0136, chủ dự án chốt 10/12/2026) - XONG (`13.77.0`)

> Chủ dự án 10/12/2026: (1) `tmylink` = mẫu A "Xanh coban + vàng nắng" (nút Sáng `#0148CB`, Tối `#4785FF`; vàng trang trí `#F2B000` /
> `#FFD84D`); (2) mọi dự án ĐƯỢC chọn màu trùng dự án khác, chỉ bố cục website phải khác nhau; (3) mọi app desktop/mobile/tool thống nhất một
> chuẩn: gọn, nhẹ, sạch, đẹp, hiện đại, tối giản, đủ bóng đổ + bóng kính, ưu tiên nút gradient bóng kính hài hoà.

- [x] Chủ dự án chọn kiểu nút/kính chung qua tệp mẫu (`AGENT_PROTOCOL.md` 6.5 điểm 4a): mẫu A "Kính nhẹ, nút gradient dịu"
- [x] ADR-0033: thay luật cách sắc độ giữa sản phẩm (ADR-0016), chuẩn app chung, thứ tự chuyển đổi
- [x] `tmylink.json` mẫu A; vai trò vàng trang trí; `products.css`
- [x] `design-tokens.json`: bóng, kính, nút gradient (Sáng + Tối); `build-tokens.mjs`; cổng đo tương phản tại mọi điểm gradient
- [x] `check-products.mjs`: bỏ cách màu giữa sản phẩm, GIỮ WCAG + cách `danger`; chặn trùng chữ ký bố cục website; có ca kiểm thử
- [x] Sửa chỗ mâu thuẫn: `DESIGN_SYSTEM.md`, `ECOSYSTEM_IDENTITY.md` 4.2, `BRAND_ASSETS.md` 12.3, `PRODUCT_POLICY.md` 5.1, `AGENTS.md` 7.2
- [x] Phát hành `v13.77.0`; đóng HD-0136, nhắn tsutmylink; phiếu HD-0138 (`tsumind-ui-flutter`), HD-0139 (website chính), HD-0140 trở đi (11 repo
      sản phẩm). `app-la-ban` chưa có bản sao trên máy nên chưa gửi phiếu

Nghiệm thu: mọi cổng token/màu/tương phản + `check-standards.sh` đạt; CI xanh; bản phát hành có `tmylink` mới.

## Chương trình CL - agent trên cloud + sao lưu 3-2-1 (ADR-0034, phiếu HD-0172, chủ dự án duyệt 10/12/2026)

> Mỗi ngữ cảnh một Phase. Sao lưu (CL2-CL3) làm trước cloud (CL5-CL6).

## Phase CL1 - ADR-0034 + quy chuẩn (`13.80.0`) - XONG

- [x] ADR-0034; `AGENT_PROTOCOL.md` 7.3; `SECURITY_BASELINE.md` 12.11-12.12; `DISK_AND_WSL_SAFETY.md` mục 7; CHANGELOG, chỉ mục
- [x] Phiếu XK-0008, LO-0034; kiểm tài liệu chính thức Claude Code cloud
- [x] Rà độc lập opus, PR #387, `duyet-pr.py --gop`, thẻ + Release `v13.80.0`, "Kết quả" HD-0172

Nghiệm thu: `check-standards.sh` + CI đạt, đã phát hành.

## Phase CL2 - Mirror GitHub (lớp 1)

- [x] `scripts/sao-luu/sao-luu-github` + test: lặp từng tài khoản bằng `GH_TOKEN` chỉ đọc, không token trong URL hay cấu hình mirror,
      không prune, `gc` không xoá đối tượng, LFS, lỗi một repo không dừng cả lượt, log; mirror ở `~/sao-luu/github` (700)
- [x] Timer systemd 6 giờ; metadata (issues, PR, releases, rulesets) + tệp release của repo có updater hằng tuần

Nghiệm thu: số mirror = số repo từng chủ sở hữu; khôi phục 2 repo (1 có submodule/LFS) và build được.

Kết quả 11/12/2026 (`13.81.0`): 35/35 mirror (tsumind-org 24, TsuGameLabs 8, tsumind-tsudev 3; 1,7 GB), ref mirror = ref GitHub;
khôi phục `tsumind-standards` (cổng kiểm đạt) và `lotus-share` (gitlink submodule `flutter` đúng SHA, lõi Rust build đạt); lượt `--meta`
đạt (tệp Release tsucwico, tsutramon, tsufiles; 12 repo Private gói Free không có ruleset). Chưa có repo dùng LFS.
👤 token chỉ đọc cho sao lưu: chi tiết ở `logs/STATE_LUU_TRU.md`, mục `13.81.0`.

## Phase CL3 - Lớp 2 và lớp 3

- [ ] Phiếu thêm `~/sao-luu/github` vào phạm vi restic LM (sau LO-0034)
- [ ] `[OWNER]` bật R2 (cần phương thức thanh toán)
- [ ] R2: bucket riêng, khoá chống xoá theo tiền tố (không khoá `locks/`) + token chỉ bucket đó (ADR-0031); restic hằng ngày
- [ ] Khôi phục thử từ LM và R2

Nghiệm thu: khôi phục đạt cả hai, `restic check` đạt, chi phí 0.

## Phase CL4 - Kiểm kê chỉ đọc

- [x] `~/projects` + GitHub: chưa đẩy/stash, công khai/riêng, ruleset, secret cấp repo (chỉ tên), phút Actions, nhóm A/B/C, số đo "trước"

Nghiệm thu: 100% repo có dòng trong bảng, không in giá trị bí mật.

Kết quả 17/12/2026: 62 mục máy + 40 repo thấy được (báo cáo ở repo Private `tsumind-infra`, `inventory/cl4-kiem-ke-20261217.md`); 20 nhánh có
commit chưa đẩy ở 9 repo; Actions trả 0 đồng ở các org đo được ⇒ không lập runner tự host. Ứng viên CL5: `tsuguard`, `app-lich`. Phát hiện:
`LO-0051`..`LO-0061`. Chưa đo được: phút Actions của tài khoản `tsumind-tsudev` và `xanuicam`; repo của tài khoản ngoài phạm vi chỉ có dòng phía máy.

## Phase CL5 - Nền cloud - DỪNG 18/12/2026 (chủ dự án, ADR-0034 mục 3.8)

Kết quả: cấu hình Claude đã vào hai repo (app-lich #33, tsuguard #79). Cài App rồi đo quyền ⇒ mục A1 trượt ⇒ chủ dự án gỡ App, thu hồi ủy
quyền. Phiên thử không làm. Các mục đánh `[x] (dừng)` là đóng vì dừng, không phải đã đạt.

- [x] Bổ sung ADR-0034: quy định cloud scheduled tasks và Auto-fix PR (HD-0172 mục 6, CL1 còn thiếu) - XONG 17/12/2026 `13.108.0`: ADR-0034
      mục 3.6-3.7, `AGENT_PROTOCOL.md` 7.3 điểm 8-9
- [x] `templates/cloud/` (setup script, cấu hình repo, luật, mẫu prompt task, bảng đo) + `scripts/kiem-dieu-kien-cloud.py` (kiểm ADR-0034
      3.2 bằng API, 38 ca test, rà độc lập opus 2 vòng) - XONG 18/12/2026 `13.109.0`. Kết quả 18/12: `tsuguard`, `app-lich` đạt mọi mục trừ F2 (cấu hình Claude của
      repo) và A1 (App chưa cài); `app-lich` Environment `production` đã siết về đúng `main`
- [x] (xong 18/12) `[OWNER]` chép `.claude/settings.json` vào hai repo (máy chặn agent ghi đường dẫn này) ⇒ agent gộp PR `cloud/cl5-gan-cloud` ở hai repo
- [x] (dừng) `[OWNER]` cài Claude GitHub App (chỉ `tsuguard`, `app-lich`, đăng nhập `tsumind-tsudev`) + tạo môi trường `tsumind-cloud`
      (`templates/cloud/README.md` bước 3-4) ⇒ agent chạy lại `kiem-dieu-kien-cloud.py` (mục A1)
- [x] (dừng) Phiên thử: đo tác giả commit/PR; đo quyền của App (contents, pull_requests, workflows, actions, administration) và thử các thao
      tác phải bị từ chối: gộp, tạo thẻ qua REST, tạo Release, `workflow_dispatch`, sửa ruleset; đo thêm: scheduled task (tác giả commit, có đẩy
      ngoài `claude/*` khi prompt không cấm không, ruleset chặn), Auto-fix (khi chỉ sửa CI có để bình luận/nhãn "Claude Code" không - ADR-0034 3.7 điểm 3)

Nghiệm thu: PR thử tiếng Việt, tác giả đúng ADR-0032, không `Co-Authored-By`, duyệt được qua `duyet-pr.py`; bảng kết quả từng thao tác.

## Phase CL6 - Thí điểm - DỪNG 18/12/2026 (theo CL5)

- [x] (dừng) 2-3 repo, đo hạn mức 2 tuần, quyết mở rộng + tối ưu laptop

Nghiệm thu: >= 5 PR cloud gộp, CI xanh, có số đo.

## Phase HD-0252 - Không để `main` bỏ xa bản đã phát hành (phiếu HD-0252, chủ dự án yêu cầu 23/12/2026)

- [x] (`v13.131.0`) `scripts/check-do-tre-phat-hanh.py` + test: đếm commit `feat|fix|perf|security` và vá phụ thuộc kể từ thẻ phát hành cuối; quá 7 ngày thì báo, vá bảo mật quá 24 giờ thì
      báo. Đọc cờ `release_freeze` (lý do + hạn) trong `app-integrity.json`. Chạy trong `gh-ra-quet.sh`, không chặn gộp PR (chặn gộp thì không vá được gì)
- [x] (`v13.131.0`) `VERSIONING.md` mục 2.7: trần trễ, vá bảo mật 24 giờ, tính năng dở nằm sau cờ tắt mặc định, đồng bộ website/bản kê/Scoop/winget theo sự kiện công bố Release
- [x] (`v13.134.0`) `scripts/nang-phien-ban.py` + test (19 ca) thay cho workflow: PR do `GITHUB_TOKEN` mở không chạy CI và không gộp được bằng công cụ duyệt (`VERSIONING.md` mục 2.8)
- [ ] Khai `version_files` và dùng thử ở `tsutmylink`, `tsudisk`; đạt rồi mới nâng mục 2.8 thành `MUST`
- [ ] Phiếu con cho mọi repo phát hành kèm số ngày trễ đo được

Nghiệm thu: rà quét báo đúng một repo trễ quá 7 ngày và im với repo vừa phát hành.

## Phase UB1 - Điều phối nhiều máy qua bảng chung (KN-0067 ứng viên 1, nguồn `xanuicam/ubnd` `agents.sh dp`)

- [x] Thiết kế: không dựng bảng riêng. PR nháp trên GitHub là bảng chung (ADR-0048 mục 2.1 điểm 4), nên không có dữ liệu thứ hai phải giữ cho khớp
- [x] (`v13.145.0`) `scripts/viec-trung.py`: báo PR đang mở nào chạm cùng vùng tệp, máy sau dừng lại có lý do; test 19 ca

Nghiệm thu: hai máy nhận cùng vùng tệp ⇒ máy sau bị từ chối có lý do; ADR-0048 điểm 12 ghi cách dùng.

## Phase UB2 - Bảng "Lưu ý đang hiệu lực" ngắn đầu phiên (KN-0067 ứng viên 3, nguồn `brief`)

- [x] (`v13.144.0`, `scripts/luu-y.py`) Khuôn bảng tối đa 6 dòng x 300 ký tự ở đầu `logs/STATE.md` (hoặc tệp riêng) + lệnh in/kiểm độ dài; tìm kiếm quét cả phần lưu trữ
- [x] Hook SessionStart chỉ nạp bảng thay cả STATE; bộ quy ước đã dùng
- [ ] Một repo sản phẩm dùng khi đồng bộ `v13.144.0`

Nghiệm thu: số token đầu phiên đo trước/sau giảm, không mất lưu ý đang hiệu lực.

## Phase UB3 - SBOM + quét OSV toàn cây phụ thuộc (KN-0067 ứng viên 4, nguồn `sbom-osv.mjs`)

- [x] (`v13.142.0`) `scripts/quet-osv.py`: Python thuần, không tải binary; thêm NuGet và pip; CI của repo này chạy ở mức cảnh báo
- [x] Thử thật 24/12/2026: `tsuscan` 1073 gói trong 5 giây, 0 cảnh báo mức chặn; bản `tsucwico` trước #198 bị báo đúng hai lỗi High của `domutils`
- [x] Quét `main` của 27 repo TsuMIND, TsuGameLabs, TsuTmyLINK (24/12/2026): 23 repo không có lỗ hổng mức chặn. Đã vá `tsumind-nuicam3d` #157, `tsumind-luyen-go-phim` #36.
      `lotus-share` 2 mục chỉ đi qua webrtc đang tắt, đã khai ở `deny.toml`, rà lại 31/03/2027. `tsuswico` 3 mục: bản vá #131 kẹt ở RI2
- [ ] Repo con thêm bước chạy khi đồng bộ; đổi sang `--chan` khi đã sạch

Nghiệm thu: lỗ hổng biết trước trong cây thử được báo; CI thêm < 1 phút.

## Phase UB4 - Kiểm deploy theo hành vi, không theo mã trạng thái (KN-0067 ứng viên 7, nguồn `verify-pages-deploy.mjs`)

- [x] (`v13.136.0`) `scripts/kiem-deploy.py` so mọi tệp đang chạy với bản vừa dựng, kèm dấu `version.json`; bài học "200/uptime không chứng minh phiên bản" vào
      `TESTING_QUALITY.md`
- [x] Thử thật 24/12/2026: `scan.tsumind.com` khớp 97/97 tệp; `disk.tsumind.com` mọi trang đều khác, đúng vì chưa deploy bản mới
- [ ] Gắn vào workflow deploy từng website khi repo đồng bộ bản này; website chính dựng động nên dùng `version.json` (phiên `tsumind`)

Nghiệm thu: deploy cũ còn phục vụ ⇒ script đỏ; deploy mới ⇒ xanh.

## Phase XK-DP - Dẫn chủ dự án theo phiếu `XD-0096` (chủ dự án giao 25/12/2026, phiếu XD-0097)

Nội dung, tiêu chí xong và kết quả chỉ ở phiếu `XD-0096`, repo riêng tư `tsumind-infra`. `MUST NOT` chép tên khoá, nơi đặt hay tình trạng vào repo này.
Mỗi tin nhắn một bước, chờ chủ dự án xác nhận. Việc thuộc repo khác do phiên của repo đó làm (ADR-0055).

- [x] Giai đoạn 0 (25/12/2026)
- [ ] Giai đoạn 1
- [ ] Giai đoạn 2
- [x] Giai đoạn 3 (25/12/2026)
- [ ] Giai đoạn 4
- [ ] Giai đoạn 5
- [ ] Giai đoạn 6
- [ ] Giai đoạn 7
- [ ] Giai đoạn 8

Nghiệm thu: mọi giai đoạn đạt dòng "Xong khi" của phiếu, hoặc có lý do giữ lại được chủ dự án đồng ý.
