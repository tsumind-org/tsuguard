# BẢN ĐỒ BỘ QUY ƯỚC TSUMIND (v3.1.0)

> Đọc theo nhu cầu, không cần đọc tuần tự. Bắt đầu từ
> [`../AGENTS.md`](../AGENTS.md) - đó là điểm vào bắt buộc của mọi phiên.

## Chuyển đổi TsuDEV → TsuMIND (từ v10.0.0)

[`TSUMIND_MIGRATION.md`](TSUMIND_MIGRATION.md) (đặc tả, quyết định D-01..D-12) · [`PLAN.md`](PLAN.md) (Phase TM1-TM11)
· [`NAMING_CONVENTION.md`](NAMING_CONVENTION.md) (bắt buộc mọi tên mới).

## Quyết định bắt buộc mới nhất (v12.1.0)

- [`AGENT_PROTOCOL.md`](AGENT_PROTOCOL.md) mục 6.4 - **tiếng Việt tuyệt đối** khi trao đổi/thảo luận/trả lời chủ dự án, cả tin nhắn
  giữa phiên, phiếu, commit, PR. Mục 7.2 - **phiếu trao đổi liên dự án** bắt buộc: `WEB` cho website chính `tsumind.com`, `KN` kinh
  nghiệm, `XD` xung đột, `HD` hợp đồng dùng chung, `LO` lỗi ở repo khác.
- [ADR-0008](adr/0008-du-lieu-tuyet-doi-o-thiet-bi.md) - **dữ liệu tuyệt đối ở thiết bị**: sản phẩm chỉ dùng mạng để kiểm phiên bản/tải gói
  đã ký (E1-E5); không tài khoản, telemetry, báo lỗi qua mạng; cổng `scripts/check-network-egress.sh` + `templates/network-egress.json`.
- [ADR-0009](adr/0009-thu-tu-nen-tang-website-windows-android.md) - **thứ tự nền tảng tuyệt đối** Website → Windows → Android;
  Linux/macOS/iOS dừng, chủ dự án ấn định thời gian (Lotus Share: Linux song song).
- [ADR-0010](adr/0010-bo-cuc-projects-va-tang-dieu-huong-agent.md) - bố cục `~/projects` (**mục 3.1-3.4 do ADR-0049 thay**),
  `.tsu/project.json`, 5 tầng điều hướng agent (L0 máy → L1 workspace → L1b org → L2 repo → L3 module). Chuẩn
  [`PROJECTS_LAYOUT.md`](PROJECTS_LAYOUT.md), kế hoạch chuyển [`PROJECTS_MIGRATION.md`](PROJECTS_MIGRATION.md).
- [ADR-0011](adr/0011-bat-buoc-nguoi-duyet-tren-main-moi-repo.md) - **bắt buộc 1 người duyệt trên nhánh mặc định MỌI repo** (0 bypass,
  bỏ duyệt cũ khi push mới, người duyệt khác người push cuối); Dependabot gom vào PR của máy; bảo mật chi phí 0 (không mua Secret Protection).
  Dọn sạch cảnh báo: [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 4.5, `scripts/gh-ra-quet.sh`.
- [ADR-0012](adr/0012-chuong-trinh-huy-hieu-chung-nhan.md) - **mọi repo có "Kế hoạch huy hiệu"** trong `docs/PLAN.md` + hồ sơ
  `docs/certification/`; trả lời trung thực có bằng chứng; agent điền trên trình duyệt, 👤 đăng nhập. Chi tiết: [`CERTIFICATION.md`](CERTIFICATION.md).
- [ADR-0018](adr/0018-agent-tu-chon-phuong-an-toi-uu.md) - **agent tự chọn phương án tối ưu, không hỏi lại**; chỉ hỏi chủ dự án về
  giao diện/bố cục (G) và lựa chọn quan trọng (Q). Chi tiết: [`AGENT_PROTOCOL.md`](AGENT_PROTOCOL.md) mục 6.5. Hỏi giao diện ⇒ một tệp HTML
  chứa mọi mẫu, lưu Downloads + tự mở trình duyệt (`scripts/mau-giao-dien.sh`, mục 6.5 điểm 4a, từ v13.38.0).
- [ADR-0019](adr/0019-agent-tu-xoay-bi-mat.md) - **agent tự xoay bí mật nhóm A/B ngay, bảo mật ưu tiên tuyệt đối**; nhóm C chủ dự án chỉ
  làm bước web, nhóm D (khoá ký) chỉ chủ dự án. Chi tiết: [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 12.3.
- [ADR-0020](adr/0020-agent-tu-duyet-gop-ca-lan-c.md) - **agent tự duyệt và tự gộp mọi PR của máy, kể cả làn C** (cổng, workflow, cấu hình
  ký) sau rà độc lập bằng subagent opus; PR của tài khoản ngoài máy báo chủ dự án ngay.
- [ADR-0021](adr/0021-chi-tieng-viet-uu-tien-toc-do.md) - **sản phẩm chỉ tiếng Việt** tới khi có người dùng ổn định (bản vi/en gỡ EN
  ở lần phát hành kế, fork giữ bản dịch upstream); **tốc độ xây dựng** là tiêu chí ưu tiên, chỉ cắt lãng phí (04/12/2026, `v13.37.0`)
- [ADR-0022](adr/0022-quyen-agent-toan-phan-co-rao-chan.md) - **quyền agent toàn phần có rào chắn**: mẫu quyền máy + `autoMode.allow`,
  agent tự duyệt Environment deploy qua `duyet-moi-truong.py`; **Environment ký chỉ `nguyentrangtinhsu` duyệt** (mục 2.2.1, 24/12/2026)
- [ADR-0023](adr/0023-lan-ban-quyen-agent-duyet-co-rao.md) - **làn bản quyền**: agent Approve + gộp PR chỉ đỏ cổng `Bảo vệ bản quyền`
  qua `duyet-pr.py` (rà độc lập opus, tự chạy lại cổng) (05/12/2026, `v13.43.0`; mục 2.2 thay bởi ADR-0024)
- [ADR-0024](adr/0024-toan-quyen-agent-giu-4-rao-chan.md) - **toàn quyền agent, giữ 4 rào chắn**: tự duyệt + gộp MỌI PR của máy kể cả
  giấy phép/bản quyền/cổng (làn C), Dependabot kể cả MAJOR; giữ bí mật, khoá ký, không vượt ruleset + CI xanh, cảnh báo sửa rồi mới đóng (05/12/2026, `v13.46.0`)
- [ADR-0025](adr/0025-thu-nho-vhdx-tai-cho-khi-co-ban-xuat-ngoai-may.md) - **thu nhỏ VHDX tại chỗ** khi ổ C không đủ chỗ cho D2.3, nếu có
  bản xuất đầy đủ ở máy khác đã đối chiếu SHA-256 + `restic check --read-data` và người dùng gõ lại tên ổ (06/12/2026, `v13.51.0`)
- [ADR-0026](adr/0026-bo-ask-d1-production-theo-uy-quyen.md) - **bỏ mức `ask` cho lệnh D1 production** (execute/time-travel/import
  thành `allow`; agent ghi bookmark trước lệnh ghi), chủ dự án 07/12/2026, `v13.52.0`
- [ADR-0027](adr/0027-bo-check-ruleset-cua-nen-tang-da-dung.md) - **bỏ check ruleset của nền tảng đã dừng** (ADR-0009) không tính
  là nới khi job đã gỡ; `ruleset-mau.py --bo-check`, chủ dự án `--ghi`, `v13.53.0`
- [ADR-0028](adr/0028-web-su-kien-rieng-tu-wedding-sumy.md) - **loại "web sự kiện riêng tư có máy chủ"**: wedding-sumy nhập hệ
  (thay TS-4), không đăng nhập khách, riêng tư tối đa, repo ngoài org vì Vercel Hobby, `v13.54.0`
- [ADR-0029](adr/0029-doi-ten-tai-nguyen-nen-tang.md) - **đổi tên tài nguyên nền tảng `tsudev-*` → `tsumind-*`**: tên hiển thị đổi ngay;
  Worker đổi theo sổ tay (secret đặt lại từ nguồn hoặc xoay, cron gỡ cũ trước); Pages tạo mới, **không bao giờ xoá dự án cũ**; R2/D1/KV giữ tên, `v13.65.0`
- [ADR-0030](adr/0030-go-pro-chi-ung-ho-mo-ngoai-app-qua-modal.md) - (phần "Ủng hộ" đã bãi bỏ, ADR-0047) **gỡ hẳn TsuMIND Pro**: không bán gì,
  không quyền lợi/huy hiệu; mọi lối ra ngoài app qua modal
  xác nhận + danh sách trắng URL (`PRODUCT_POLICY.md` 3.9).
- [ADR-0031](adr/0031-token-goc-agent-tu-quan-ly-token-va-tai-nguyen.md) - **token gốc trong kho**: chủ dự án tạo một token gốc mỗi nền
  tảng; agent tự tạo/sửa/xoay/thu hồi token con và tài nguyên; token gốc hết hạn/thiếu quyền ⇒ báo chủ dự án (`API_ACCESS.md` mục 8,
  `AGENT_PROTOCOL.md` 6.7).
- [ADR-0034](adr/0034-chay-agent-tren-cloud-va-sao-luu-may-agent.md) - **agent trên cloud có ranh giới - phần cloud TẠM DỪNG từ 18/12/2026, sao lưu vẫn hiệu lực** (chỉ sửa mã + mở PR, GitHub App theo
  repo, không bí mật) và **sao lưu máy agent 3-2-1** (`AGENT_PROTOCOL.md` 7.3, `SECURITY_BASELINE.md` 12.11-12.12; 10/12/2026, `v13.80.0`).
- [ADR-0033](adr/0033-mau-duoc-trung-chuan-app-chung.md) - **màu được trùng giữa các sản phẩm**; một chuẩn
  giao diện cho mọi app (kính nhẹ, nút gradient dịu): [`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md) mục 5.1, mẫu `templates/app-ui/` (10/12/2026, `v13.77.0`)
- [ADR-0032](adr/0032-tac-gia-commit-la-chu-du-an.md) - **tác giả commit là chủ dự án**: máy ghi tác giả noreply `nguyentrangtinhsu`
  (đóng góp dồn về chủ dự án), `tsumind-tsudev` vẫn đẩy/mở PR/gộp; danh mục bắt buộc trước khi xoá một tài khoản GitHub (XD-0048); mục 2.4 khoá ký commit riêng đăng ký trên tài khoản của
  email tác giả (XD-0049, `v13.82.0`).
- [ADR-0035](adr/0035-app-cong-vu-dung-dinh-danh-don-vi.md) - **ngoại lệ "app công vụ dùng định danh đơn vị"**: khối `org_identity` của
  `network-egress.json`, `v13.96.0`; từ `v13.101.0` không còn sản phẩm nào dùng (TsuTmyLINK chuyển sang ADR-0037)
- [ADR-0036](adr/0036-khong-dan-lien-ket-github-tren-be-mat-nguoi-dung.md) - **không dẫn tới repo/Org GitHub của hệ trên bề mặt người dùng
  thấy**; giữ URL lớp máy (updater, winget, Scoop) và lệnh cài sao chép được; cổng `check-lien-ket-github.py`, `v13.99.0`
- [ADR-0037](adr/0037-danh-ba-ky-so-va-may-chu-quan-tri-rieng.md) - **ngoại lệ "dữ liệu dùng chung phát từ trang quản trị riêng"**: TsuTmyLINK
  tải danh bạ công khai có chữ ký, người dùng không đăng nhập; trang quản trị riêng sau Cloudflare Access; khối `signed_feed`, `v13.101.0`
- [ADR-0038](adr/0038-dong-hanh-thay-ung-ho-va-trang-moi-ca-phe.md) (đã bãi bỏ, ADR-0047) - **chữ "Đồng hành" thay "Ủng hộ"** trên bề mặt người dùng thấy (đường dẫn `/ung-ho` giữ nguyên);
  trang `tsumind.com/ung-ho` thành "Mời tác giả ly cà phê" (mức chọn nhanh, VietQR tự điền số tiền); ngoại lệ GitHub Sponsors đã bỏ (ADR-0046), `v13.102.0`
- [ADR-0039](adr/0039-sparse-vhd-chi-xet-lai-khi-co-ban-sao-day-du.md) - **sparse VHD vẫn cấm**, chỉ xét lại khi có bản sao đầy đủ đã kiểm chứng; nén VHDX theo chu kỳ (đề xuất).
- [ADR-0040](adr/0040-sao-luu-lm-mot-chieu-phan-tang-va-nhac-bat-lm.md) - **sao lưu sang LM: một chiều bất biến, một lượt mỗi ngày lúc 21 giờ, nhắc chủ dự án khi LM vắng**.
- [ADR-0041](adr/0041-muc-chuan-cong-cu-chung-va-nang-dinh-ky.md) - **mức chuẩn công cụ chung** (`toolchains.json`): ghim chính xác, N/N-1, hạn 30 ngày, mức tối thiểu bảo mật; UBND nhận khuyến nghị.
- [ADR-0042](adr/0042-an-toan-du-lieu-toan-may-sau-su-co-ssd.md) - **an toàn dữ liệu toàn máy** (LM-078): SMART hằng ngày, đẩy việc dở <= 30 phút, tối đa 2 phiên cục bộ, RPO/RTO, sổ kiểm kê, BitLocker.
- [ADR-0043](adr/0043-danh-tinh-chu-so-huu-va-dong-ban-quyen.md) - **danh tính chủ sở hữu**: tên commit `TsuMIND`, dòng bản quyền chỉ ghi `TsuMIND`, email liên hệ (HD-0243).
- [ADR-0044](adr/0044-he-thong-lam-viec-nhom-cua-to-chuc.md) - **ngoại lệ "hệ thống làm việc nhóm của tổ chức"**: TsuTmyLINK có tài khoản đơn vị cấp, máy chủ API riêng, FCM chỉ đánh thức; khối `org_workspace`, `v13.123.0`.
- [ADR-0045](adr/0045-duong-dan-url-tieng-anh-va-thuat-ngu-giao-dien.md) - **đường dẫn URL tiếng Anh, bảng thuật ngữ giao diện**; chi tiết [`URL_AND_UI_TERMS.md`](URL_AND_UI_TERMS.md), cổng `check-url-terms.py`
- [ADR-0046](adr/0046-han-che-tiep-can-ma-nguon-va-giay-phep-agpl.md) - **hạn chế tối đa tiếp cận mã nguồn**: gỡ hết GitHub khỏi bề mặt người dùng, kiểm trang đang chạy, giấy phép AGPL-3.0, repo Private không dùng CodeQL.
- [ADR-0047](adr/0047-khong-nhan-tien-ung-ho.md) - **không nhận tiền ủng hộ**: gỡ mọi donate, ủng hộ, đồng hành khỏi sản phẩm, bãi bỏ ADR-0038; cổng `check-ung-ho.py`, `v13.128.0`
- [ADR-0048](adr/0048-lam-viec-tren-nhieu-may-va-kenh-phieu-thoi-gian-thuc.md) - làm việc trên nhiều máy không xung đột (tiền tố nhánh theo máy, PR nháp làm khoá mềm), kênh phiếu máy chính - LM gần thời gian thực
- [ADR-0049](adr/0049-bo-cuc-owner-repo-cho-moi-may.md) - **bố cục `~/projects/<owner>/<repo>` cho mọi máy**, trùng remote GitHub; dời bằng `projects-move.py`, chủ dự án duyệt bảng trước
- [ADR-0050](adr/0050-cau-hinh-phat-hanh-do-agent-hoan-thien.md) - agent tự rà và hoàn thiện **cấu hình phát hành** bằng công cụ khuôn cứng; khoá ký do chủ dự án tạo
- [ADR-0051](adr/0051-giao-dien-website-dung-chung.md) - **website các sản phẩm được dùng chung một giao diện** (`tokens/web-default.json`), muốn khác thì khai riêng
- [ADR-0052](adr/0052-ba-may-agent-cung-quyen.md) - **ba máy (TSUMIND-DEV, laptop DELL, laptop LM) có quyền như nhau cho agent**, mỗi máy access token riêng
- [ADR-0053](adr/0053-loc-ip-cho-token-dung-tren-may.md) - **lọc IP nguồn cho token dùng trên máy**, danh sách IP chỉ nằm trong kho
- [ADR-0054](adr/0054-duong-mang-website-chinh-hub-web.md) - **website chính khai đường mạng loại `hub-web`**, chủ dự án duyệt từng máy chủ
- [ADR-0055](adr/0055-mot-repo-mot-may-co-phien-ghi.md) - **mỗi repo một lúc chỉ một máy có phiên ghi**, kiểm bản cũ bằng `kiem-mot-may.py` trước khi sửa
- [ADR-0056](adr/0056-chan-dung-khi-bi-can-thiep.md) - **chặn dùng khi app bị can thiệp**: ĐỀ XUẤT, chờ chủ dự án chọn phương án
- Các ADR khác: [`adr/`](adr/) (0001-0007, 0013-0017).

## Đọc theo vai trò

**Bạn vừa vào dự án, chưa biết gì:**
1. [`../AGENTS.md`](../AGENTS.md) - điểm vào, nguyên tắc chung
2. [`ONBOARDING.md`](ONBOARDING.md) - đưa quy ước vào repo, bộ câu lệnh cho agent
3. [`PROJECT_STRUCTURE.md`](PROJECT_STRUCTURE.md) - file mới đặt ở đâu (trong repo); [`PROJECTS_LAYOUT.md`](PROJECTS_LAYOUT.md) - repo đặt ở đâu trên máy

**Bạn sắp khởi tạo một project mới:**
1. [`LANGUAGE_SELECTION.md`](LANGUAGE_SELECTION.md) - chọn ngôn ngữ và framework; ngôn ngữ mạnh + kiến trúc bảo mật (5.2); thứ tự nền tảng Website → Windows → Android, Linux/macOS/iOS dừng (5.3, ADR-0009)
2. [`FREE_TIER_STACK.md`](FREE_TIER_STACK.md) - chọn hạ tầng 0 đồng
3. [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 10.1 - checklist khởi tạo
4. [`SYNC.md`](SYNC.md) mục 3 - đồng bộ bộ quy ước

**Bạn đang viết mã:**
1. [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) - bắt buộc trước khi đụng xác thực, tải tệp, truy vấn
   - cấp quyền API cho agent (token/ứng dụng chủ dự án tạo một lần): [`API_ACCESS.md`](API_ACCESS.md)
2. [`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md) - token, không hard-code giao diện
3. [`TESTING_QUALITY.md`](TESTING_QUALITY.md) - ngưỡng chất lượng và kiểm thử
4. [`ACCESSIBILITY.md`](ACCESSIBILITY.md) - WCAG 2.1 AA
5. [`BRAND_ASSETS.md`](BRAND_ASSETS.md) - khi đụng logo, favicon, icon ứng dụng (bộ TsuMIND: mục 16; logo giao diện không nền, không chữ: mục 15.1; hiện trọn vẹn, sắc nét: mục 15.2); quy chuẩn thương
   hiệu TsuMIND (màu, phông, vùng an toàn, điều cấm): [`BRAND_GUIDELINES.md`](BRAND_GUIDELINES.md)
6. [`NAMING_CONVENTION.md`](NAMING_CONVENTION.md) - đặt tên thương hiệu, repo, tệp, định danh code (TsuMIND)

**Bạn đang soạn chính sách, điều khoản, hồ sơ pháp lý, thông báo website:**
1. [`LEGAL_COMPLIANCE.md`](LEGAL_COMPLIANCE.md) - văn bản hiện hành, nghĩa vụ kèm điều khoản và ngày tra, việc [OWNER]
2. [`../templates/legal/README.md`](../templates/legal/README.md) - 10 mẫu (chân trang, DLCN, điều khoản, an toàn thông tin, cookie, hồ sơ đánh giá tác động, thông báo TMĐT, DSR, chuyển đổi thương hiệu)
3. [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 9 - sự cố và thông báo

**Bạn đang làm chức năng đăng nhập, đăng ký, tài khoản:**
1. [`AUTH_AND_ACCOUNT.md`](AUTH_AND_ACCOUNT.md) - kiến trúc, ba lối vào, xác minh, ma trận quyền, lối đăng nhập chủ động - không nhắc tự động (14.4)
2. [`CROSS_DEVICE_LOGIN.md`](CROSS_DEVICE_LOGIN.md) - "Quét để đăng nhập" bằng QR + mã khớp
3. [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 6 - ngưỡng mật khẩu, phiên, phân quyền
4. [`ECOSYSTEM_IDENTITY.md`](ECOSYSTEM_IDENTITY.md) mục 6 và 7 - ảnh đại diện, trang hồ sơ

**Bạn đang làm bảng, danh sách, modal có bản ghi:**
1. [`DATA_TABLE.md`](DATA_TABLE.md) - bộ chọn số bản ghi, vị trí, hành vi
2. [`SEARCH_AND_FILTER.md`](SEARCH_AND_FILTER.md) mục 7 - tham số API và trần `page_size`
3. [`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md) mục 5 - kiểu dáng bảng và modal

**Bạn sắp phát hành một sản phẩm mới:**
1. [`ECOSYSTEM_IDENTITY.md`](ECOSYSTEM_IDENTITY.md) mục 2 - siêu dữ liệu bắt buộc
2. [`BRAND_ASSETS.md`](BRAND_ASSETS.md) mục 12 - bộ tài sản nhận diện bắt buộc
3. [`VERSIONING.md`](VERSIONING.md) - đặt tên bản phát hành
4. [`PACKAGING.md`](PACKAGING.md) - cài bằng lệnh: winget, Scoop, apt/rpm, Homebrew
5. [`DISTRIBUTION_TRUST.md`](DISTRIBUTION_TRUST.md) - cửa hàng, ký mã, chống báo nhầm antivirus, hồ sơ nền tảng
6. [`PRODUCT_POLICY.md`](PRODUCT_POLICY.md) - chỉ tiếng Việt (ADR-0021), giao diện theo hệ thống, không quảng cáo, không bán gì, không donate (3.7, ADR-0030, ADR-0047), modal trước khi ra ngoài app (3.9), không liên kết GitHub của hệ (3.10, ADR-0036), nền tảng theo giai đoạn (iOS GĐ3), website riêng không trùng bố cục (5.1), ảnh/video website, dữ liệu chỉ ở thiết bị - đồng bộ trực tiếp giữa thiết bị (mục 7)
7. [`STORE_SUBMISSION.md`](STORE_SUBMISSION.md) - phiên agent tự điền biểu mẫu nộp duyệt cửa hàng/antivirus
   + [`CERTIFICATION.md`](CERTIFICATION.md) - kế hoạch + hồ sơ huy hiệu/chứng nhận/nhãn hiệu (ADR-0012)
8. [`EMAIL.md`](EMAIL.md) - địa chỉ `@tsumind.com` công bố trên README, cửa hàng, SECURITY/PRIVACY phải có trong danh mục
9. [`APPLE_CICD.md`](APPLE_CICD.md) - bản iOS/iPadOS/macOS: dựng, ký, TestFlight từ Ubuntu (không cần Mac)

**Bạn sắp commit hoặc mở PR:**
1. [`GIT_WORKFLOW.md`](GIT_WORKFLOW.md) - nhánh, commit, PR
2. [`GITIGNORE_POLICY.md`](GITIGNORE_POLICY.md) - trước khi commit file mới
3. [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 10.2 và 10.3 - checklist

**Bạn là agent AI:**
1. [`AGENT_PROTOCOL.md`](AGENT_PROTOCOL.md) - toàn bộ quy trình phiên làm việc
2. [`KNOWLEDGE_BASE.md`](KNOWLEDGE_BASE.md) - kho tri thức AKB: `akb start` đầu phiên, `akb search` trước khi tự mò, `akb sync` cuối phiên
3. [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) mục 12 - ranh giới của agent
4. [`LANGUAGE_SELECTION.md`](LANGUAGE_SELECTION.md) mục 8 - ràng buộc khi chọn stack

**Bạn đang đụng tới thư điện tử (`*@tsumind.com`, `*@tsudev.com`, gửi thư từ mã, DNS thư):**
1. [`EMAIL.md`](EMAIL.md) - danh mục địa chỉ, gửi qua Resend, DNS chỉ phiên điều phối sửa, quy trình thêm địa chỉ, bảng lỗi

**Bạn đang làm chức năng nội dung:**
1. [`RICH_TEXT_EDITOR.md`](RICH_TEXT_EDITOR.md) - trình soạn thảo ngang Word
2. [`SEARCH_AND_FILTER.md`](SEARCH_AND_FILTER.md) - tìm kiếm và lọc tiếng Việt

## Danh mục đầy đủ

| File | Nội dung | Mức ràng buộc |
| --- | --- | --- |
| [`../AGENTS.md`](../AGENTS.md) | Điểm vào bắt buộc, nguyên tắc chung | Bất khả xâm phạm |
| [`../SECURITY.md`](../SECURITY.md) | Chính sách và kênh báo lỗ hổng | Bất khả xâm phạm |
| [`AGENT_PROTOCOL.md`](AGENT_PROTOCOL.md) | Phiên làm việc, khóa file, bàn giao | Bất khả xâm phạm |
| [`KNOWLEDGE_BASE.md`](KNOWLEDGE_BASE.md) | Kho tri thức agent ngoài repo (AKB): cấu trúc, schema, CLI `akb`, lint | Bất khả xâm phạm |
| [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md) | Chuẩn bảo mật kỹ thuật | Bất khả xâm phạm |
| [`GITIGNORE_POLICY.md`](GITIGNORE_POLICY.md) | Duy trì `.gitignore` | Bất khả xâm phạm |
| [`GIT_WORKFLOW.md`](GIT_WORKFLOW.md) | Nhánh, commit, PR, phát hành; mục 4.8 workflow định kỳ chỉ kiểm + mở issue (`v13.84.0`) | Bất khả xâm phạm |
| [`VERSIONING.md`](VERSIONING.md) | Ba khuôn phiên bản, thẻ git, tên tệp phát hành | Bất khả xâm phạm |
| [`SYNC.md`](SYNC.md) | Đồng bộ quy ước xuống repo con | Bất khả xâm phạm |
| [`PROJECT_STRUCTURE.md`](PROJECT_STRUCTURE.md) | Cây thư mục chuẩn; mục 2.1 tài nguyên tĩnh package dùng chung có ở mọi host (`v13.83.0`) | Bất khả xâm phạm |
| [`PROJECTS_LAYOUT.md`](PROJECTS_LAYOUT.md) | Bố cục `~/projects/<owner>/<repo>`, vòng đời dự án (tạo, đổi tên, dời, xoá), `.tsu/project.json`, tầng điều hướng agent (ADR-0049, ADR-0010) | Bất khả xâm phạm |
| [`PROJECTS_MIGRATION.md`](PROJECTS_MIGRATION.md) | Kế hoạch chuyển `~/projects` sang bố cục mới, quy trình một dự án, hoàn tác, sẵn sàng bàn giao | Kế hoạch |
| [`AUTH_AND_ACCOUNT.md`](AUTH_AND_ACCOUNT.md) | (LỊCH SỬ từ v12.0.0, ADR-0008) Đăng nhập, đăng ký, xác minh tài khoản - chỉ dùng khi gỡ | Lịch sử |
| [`CROSS_DEVICE_LOGIN.md`](CROSS_DEVICE_LOGIN.md) | Đăng nhập chéo thiết bị bằng QR + mã khớp | Bất khả xâm phạm |
| [`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md) | Giao diện, token, component | Bất khả xâm phạm |
| [`DATA_TABLE.md`](DATA_TABLE.md) | Vùng bản ghi, bộ chọn số bản ghi | Bất khả xâm phạm |
| [`BRAND_ASSETS.md`](BRAND_ASSETS.md) | Logo, wordmark, favicon, icon ứng dụng | Bất khả xâm phạm |
| [`BRAND_GUIDELINES.md`](BRAND_GUIDELINES.md) | Sổ tay nhận diện TsuMIND: biến thể, tỷ lệ, màu, phông, giọng văn, bảo hộ | Bất khả xâm phạm |
| [`ECOSYSTEM_IDENTITY.md`](ECOSYSTEM_IDENTITY.md) | tsumind.com, ảnh đại diện, trang hồ sơ | Bất khả xâm phạm |
| [`ACCESSIBILITY.md`](ACCESSIBILITY.md) | WCAG 2.1 AA | Bất khả xâm phạm |
| [`TESTING_QUALITY.md`](TESTING_QUALITY.md) | Kiểm thử và chất lượng mã | Bất khả xâm phạm |
| [`LANGUAGE_SELECTION.md`](LANGUAGE_SELECTION.md) | Chọn ngôn ngữ theo loại project; ngôn ngữ mạnh, kiến trúc bảo mật, thứ tự nền tảng Website → Windows → Android (ADR-0009) | Bất khả xâm phạm |
| [`FREE_TIER_STACK.md`](FREE_TIER_STACK.md) | Hạ tầng 0 đồng | Bất khả xâm phạm |
| [`PACKAGING.md`](PACKAGING.md) | Phân phối, cài bằng lệnh, ký gói | Bất khả xâm phạm |
| [`DISTRIBUTION_TRUST.md`](DISTRIBUTION_TRUST.md) | Cài không bị chặn: cửa hàng, ký mã, notarize, chống báo nhầm, hồ sơ nền tảng, tuyên bố liên tục khoá ký (2.1) | Bất khả xâm phạm |
| [`PRODUCT_POLICY.md`](PRODUCT_POLICY.md) | Chính sách sản phẩm: mặc định theo hệ thống, không quảng cáo, không donate, modal ra ngoài app, iOS, website có hình/video, dữ liệu chỉ ở thiết bị, mục đích đăng nhập | Bất khả xâm phạm |
| [`APP_INTEGRITY.md`](APP_INTEGRITY.md) | Toàn vẹn ứng dụng: bản kê có chữ ký, bắt buộc cập nhật (modal khoá), huy hiệu bản cũ, cập nhật một chạm, làm rối mã PRIVATE an toàn với antivirus | Bất khả xâm phạm |
| [`INSTALL_LOCATIONS.md`](INSTALL_LOCATIONS.md) | Vị trí cài đặt và dữ liệu chuẩn: cài theo người dùng (không UAC), thư mục `TsuMIND\<Sp>` theo hệ điều hành, cấm Documents/OneDrive, tắt sao lưu đám mây | Bất khả xâm phạm |
| [`CONTROL_PLANE.md`](CONTROL_PLANE.md) | Trạm điều hành `console.tsumind.com` (Cloudflare Access + 7 lớp khoá) và cổng xác thực tập trung `id.tsumind.com`; website công khai chỉ đọc; hợp đồng điều hành website sản phẩm | Bất khả xâm phạm |
| [`MACHINE_REBUILD.md`](MACHINE_REBUILD.md) | Sổ tay dựng lại máy chính sau mất ổ: cứu hộ PXE, chẩn đoán ổ, 13 bước, kênh LM, khôi phục restic, đối chiếu GitHub, cứu nhánh `cuu/*`, gỡ đường vào cứu hộ, bẫy, kho gương và LM không ngủ (ADR-0042 2.8, KN-0069) | Bắt buộc khi dựng lại máy |
| [`DISK_AND_WSL_SAFETY.md`](DISK_AND_WSL_SAFETY.md) | An toàn ổ đĩa/VHDX/WSL: tiền kiểm, chờ có điều kiện, nhật ký TRƯỚC/SAU; agent không tắt WSL của chính mình; mục 5 terminal và tải máy (hàng đợi `nang`, tmux tối giản + `da` + báo "cần xem", `.wslconfig`) | Bất khả xâm phạm |
| [`LOCAL_SYNC.md`](LOCAL_SYNC.md) | TsuLink: đồng bộ trực tiếp giữa thiết bị qua Wi-Fi nội bộ/Bluetooth/QR, không internet; nhóm khoá lai `X25519MLKEM768`, thay khoá thiết bị (v13.39.0; chứng thư thay khoá riêng v13.40.0); sao lưu `.tsubak` | Bất khả xâm phạm |
| [`STORE_SUBMISSION.md`](STORE_SUBMISSION.md) | Nộp duyệt cửa hàng/nền tảng: phiên agent điền biểu mẫu trên trình duyệt | Bất khả xâm phạm |
| [`CERTIFICATION.md`](CERTIFICATION.md) | Huy hiệu/chứng nhận/nhãn hiệu/bản quyền: danh mục theo loại sản phẩm, Kế hoạch huy hiệu, hồ sơ trong repo, sổ hồ sơ OpenSSF (ADR-0012) | Bất khả xâm phạm |
| [`APPLE_CICD.md`](APPLE_CICD.md) | Apple iOS/iPadOS/macOS: CI/CD từ Ubuntu, ký, TestFlight, bí mật `APPLE_*`, script `scripts/apple/` | Bất khả xâm phạm |
| [`RICH_TEXT_EDITOR.md`](RICH_TEXT_EDITOR.md) | Trình soạn thảo nội dung | Bất khả xâm phạm |
| [`SEARCH_AND_FILTER.md`](SEARCH_AND_FILTER.md) | Tìm kiếm và lọc tiếng Việt | Bất khả xâm phạm |
| [`templates/RA_SOAT_DANG_NHAP.md`](templates/RA_SOAT_DANG_NHAP.md) | Phiếu rà soát một cổng đăng nhập ở repo sản phẩm | Mẫu |
| [`ONBOARDING.md`](ONBOARDING.md) | Triển khai và bộ câu lệnh agent | Hướng dẫn |
| [`templates/MO_NGOAI_APP.md`](templates/MO_NGOAI_APP.md) | Modal xác nhận mở ra ngoài app, danh sách trắng URL, ca test (ADR-0030) | Mẫu |
| [`templates/HANDOVER.md`](templates/HANDOVER.md) | Mẫu phiếu bàn giao | Mẫu |
| [`templates/PHAT-TRIEN.md`](templates/PHAT-TRIEN.md) | Mẫu `docs/vi/PHAT-TRIEN.md`: target x64, vòng Debug x64, chạy tay ARM64 (`TESTING_QUALITY.md` 9) | Mẫu |
| [`templates/PHIEU_TRAO_DOI.md`](templates/PHIEU_TRAO_DOI.md) | Mẫu phiếu trao đổi liên dự án `KN`/`XD`/`HD`/`LO` (`AGENT_PROTOCOL.md` 7.2) | Mẫu |
| [`templates/PHIEU_WEBSITE_CHINH.md`](templates/PHIEU_WEBSITE_CHINH.md) | Mẫu phiếu `WEB` gửi website chính `tsumind.com` | Mẫu |
| [`templates/ADR.md`](templates/ADR.md) | Mẫu ghi quyết định kiến trúc | Mẫu |
| [`templates/SECURITY_REVIEW.md`](templates/SECURITY_REVIEW.md) | Mẫu phiếu rà soát bảo mật | Mẫu |
| [`templates/TRUST_TICKET.md`](templates/TRUST_TICKET.md) | Mẫu phiếu tin cậy phát hành `logs/trust/TRUST.md` (ký, kênh, hồ sơ nền tảng, pháp lý, nghiệm thu) | Mẫu |

## Ngoài thư mục docs

| Đường dẫn | Nội dung |
| --- | --- |
| `assets/brand/variants/` | Biến thể **không dùng cho sản phẩm** (`BRAND_ASSETS.md` mục 11) |
| `tokens/design-tokens.json` | Nguồn chân lý duy nhất của giao diện |
| `tokens/tokens.css` | Bản CSS sinh ra từ JSON, không sửa tay |
| `templates/gitignore/` | Bản `.gitignore` chuẩn theo nền tảng |
| `templates/logs/` | Mẫu `STATE.md`, `LOCKS.md`, `handover/` |
| `templates/AGENTS.downstream.md` | Mẫu `AGENTS.md` cho repo con |
| `scripts/sync-standards.sh` | Đồng bộ quy ước xuống repo con |
| `scripts/check-standards.sh` | Cổng kiểm quy ước |
| `scripts/sao-luu/` | Sao lưu máy agent lớp 1: mirror GitHub + timer systemd (ADR-0034 mục 3.5) |
| `scripts/build-tokens.mjs` | Sinh `tokens.css` từ JSON |
| `scripts/check-contrast.mjs` | Cổng canh tương phản WCAG |
| `proposals/` | Đề xuất đẩy ngược từ repo con |
| `exceptions/` | Ngoại lệ đã được duyệt |
