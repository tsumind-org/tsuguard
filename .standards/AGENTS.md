# AGENTS.md - Bộ quy ước dùng chung TsuMIND (v10.7.0)

> **ĐÂY LÀ NGUỒN CHÂN LÝ.** Bộ quy ước được biên tập tại repo
> `tsumind-org/tsumind-standards`. Repo con mang một BẢN SAO CHỈ-ĐỌC tại
> `.standards/` và đồng bộ xuống từ đây. Sửa quy ước thì sửa ở đây rồi mới đồng
> bộ xuống, **KHÔNG sửa ngược**. Cơ chế: [`docs/SYNC.md`](docs/SYNC.md).
>
> Repo con chèn phần phân vai riêng vào mục "Phần B" trong bản `AGENTS.md` của
> nó; phần đó không thuộc bộ quy ước và không tồn tại ở đây.

---

> **ĐỌC FILE NÀY ĐẦU TIÊN trong mọi phiên làm việc mới.** Áp dụng cho toàn bộ
> project, cho cả lập trình viên và agent AI.
>
> Các file quy ước (`AGENTS.md`, `SECURITY.md`, `docs/*`, `tokens/*`,
> `templates/*`, `.gitignore`) là **BẤT KHẢ XÂM PHẠM**: chỉ đọc-hiểu-tuân thủ,
> KHÔNG sửa/xóa trừ khi chủ project yêu cầu trực tiếp.

## 0. Câu lệnh khởi động phiên

Dán nguyên khối này vào đầu mọi phiên terminal mới:

```
Đọc AGENTS.md, logs/STATE.md và phiếu bàn giao mới nhất trong logs/handover/.
Tuân thủ toàn bộ quy ước. Nhận task tiếp theo trong hàng đợi của STATE.md,
khóa file mình sẽ sửa vào logs/LOCKS.md rồi mới bắt đầu. Trả lời ngắn gọn,
tiết kiệm token, không lặp lại nội dung đã có trong file quy ước.
```

Bộ câu lệnh đầy đủ cho mọi tình huống: [`docs/ONBOARDING.md`](docs/ONBOARDING.md) phần 2.

## 1. Bản đồ quy ước

File này là **điểm vào**, giữ ngắn có chủ đích. Chi tiết nằm ở các tài liệu
chuyên đề. Bản đồ đầy đủ: [`docs/00-INDEX.md`](docs/00-INDEX.md).

| Cần gì | Đọc |
| --- | --- |
| Quy trình phiên, khóa file, bàn giao | [`docs/AGENT_PROTOCOL.md`](docs/AGENT_PROTOCOL.md) |
| **Bảo mật bắt buộc** | [`docs/SECURITY_BASELINE.md`](docs/SECURITY_BASELINE.md) |
| **Pháp lý Việt Nam**: dữ liệu cá nhân (Luật 91/2025, NĐ 356/2025), TMĐT (NĐ 248/2026), an ninh mạng (Luật 116/2025); mẫu chính sách, hồ sơ Bộ Công an, thông báo website | [`docs/LEGAL_COMPLIANCE.md`](docs/LEGAL_COMPLIANCE.md), [`templates/legal/`](templates/legal/README.md) |
| Quy tắc `.gitignore` | [`docs/GITIGNORE_POLICY.md`](docs/GITIGNORE_POLICY.md) |
| Nhánh, commit, PR, phát hành | [`docs/GIT_WORKFLOW.md`](docs/GIT_WORKFLOW.md) |
| **Repo đặt ở đâu trên máy, tên chuẩn `<org>/<kind>-<slug>`, `CLAUDE.md`/`AGENTS.md` tầng nào** | [`docs/PROJECTS_LAYOUT.md`](docs/PROJECTS_LAYOUT.md) (ADR-0010), kế hoạch [`docs/PROJECTS_MIGRATION.md`](docs/PROJECTS_MIGRATION.md) |
| Hạ tầng 0 đồng | [`docs/FREE_TIER_STACK.md`](docs/FREE_TIER_STACK.md) |
| Chọn ngôn ngữ, framework | [`docs/LANGUAGE_SELECTION.md`](docs/LANGUAGE_SELECTION.md) |
| **Đăng nhập, đăng ký, xác minh tài khoản** | [`docs/AUTH_AND_ACCOUNT.md`](docs/AUTH_AND_ACCOUNT.md) |
| **Đăng nhập bằng mã QR (chéo thiết bị)** | [`docs/CROSS_DEVICE_LOGIN.md`](docs/CROSS_DEVICE_LOGIN.md) |
| Giao diện, token, component | [`docs/DESIGN_SYSTEM.md`](docs/DESIGN_SYSTEM.md) |
| Bảng bản ghi, bộ chọn số bản ghi | [`docs/DATA_TABLE.md`](docs/DATA_TABLE.md) |
| Logo, favicon, icon ứng dụng | [`docs/BRAND_ASSETS.md`](docs/BRAND_ASSETS.md) |
| **Sổ tay thương hiệu TsuMIND**: màu, phông, vùng an toàn, điều cấm | [`docs/BRAND_GUIDELINES.md`](docs/BRAND_GUIDELINES.md) |
| **Đặt tên** thương hiệu, repo, tệp, biến, hàm, định danh (TsuMIND) | [`docs/NAMING_CONVENTION.md`](docs/NAMING_CONVENTION.md) |
| **Chuyển đổi TsuDEV → TsuMIND**: tên miền `tsumind.com`, Phase TM1-TM11 | [`docs/TSUMIND_MIGRATION.md`](docs/TSUMIND_MIGRATION.md), [`docs/PLAN.md`](docs/PLAN.md) |
| tsudev.com, ảnh đại diện, trang hồ sơ | [`docs/ECOSYSTEM_IDENTITY.md`](docs/ECOSYSTEM_IDENTITY.md) |
| Cấu trúc thư mục | [`docs/PROJECT_STRUCTURE.md`](docs/PROJECT_STRUCTURE.md) |
| Khả năng truy cập | [`docs/ACCESSIBILITY.md`](docs/ACCESSIBILITY.md) |
| Kiểm thử và chất lượng mã | [`docs/TESTING_QUALITY.md`](docs/TESTING_QUALITY.md) |
| Trình soạn thảo nội dung | [`docs/RICH_TEXT_EDITOR.md`](docs/RICH_TEXT_EDITOR.md) |
| Tìm kiếm và lọc tiếng Việt | [`docs/SEARCH_AND_FILTER.md`](docs/SEARCH_AND_FILTER.md) |
| Phiên bản, thẻ git, tên tệp, CHANGELOG | [`docs/VERSIONING.md`](docs/VERSIONING.md) |
| Cài đặt bằng lệnh (winget, Scoop, APT/RPM, Homebrew) | [`docs/PACKAGING.md`](docs/PACKAGING.md) |
| **Cài không bị chặn**: cửa hàng, ký mã, chống báo nhầm | [`docs/DISTRIBUTION_TRUST.md`](docs/DISTRIBUTION_TRUST.md) |
| **Apple (iOS, iPadOS, macOS)**: CI/CD từ Ubuntu, ký, TestFlight, bí mật `APPLE_*` | [`docs/APPLE_CICD.md`](docs/APPLE_CICD.md) |
| **Chính sách sản phẩm**: ngôn ngữ/giao diện theo hệ thống, KHÔNG quảng cáo, Pro + Ủng hộ, huy hiệu, iOS, website có hình/video, **dữ liệu chỉ ở thiết bị - không đồng bộ đám mây** | [`docs/PRODUCT_POLICY.md`](docs/PRODUCT_POLICY.md) |
| **Toàn vẹn ứng dụng**: bản kê có chữ ký, **bắt buộc cập nhật bản mới nhất (modal khoá)**, **cập nhật một chạm**, làm rối mã PRIVATE | [`docs/APP_INTEGRITY.md`](docs/APP_INTEGRITY.md) |
| **Vị trí cài đặt + dữ liệu**: cài theo người dùng, `TsuMIND\<Sp>`, cấm Documents/OneDrive | [`docs/INSTALL_LOCATIONS.md`](docs/INSTALL_LOCATIONS.md) |
| **Trạm điều hành + cổng xác thực tập trung**: `console.` sau Cloudflare Access, `id.` cho đăng nhập, website công khai CHỈ ĐỌC, website sản phẩm không có trang quản trị riêng | [`docs/CONTROL_PLANE.md`](docs/CONTROL_PLANE.md) |
| **An toàn ổ đĩa, VHDX, WSL** (sản phẩm chạm phân vùng/Windows; agent không `wsl --shutdown`) | [`docs/DISK_AND_WSL_SAFETY.md`](docs/DISK_AND_WSL_SAFETY.md) |
| **Đồng bộ giữa thiết bị** qua Wi-Fi nội bộ/Bluetooth/QR (TsuLink), không internet | [`docs/LOCAL_SYNC.md`](docs/LOCAL_SYNC.md) |
| **Nộp duyệt** cửa hàng/antivirus: đề xuất phiên agent tự điền biểu mẫu | [`docs/STORE_SUBMISSION.md`](docs/STORE_SUBMISSION.md) |
| **Kho tri thức agent (AKB)** ngoài repo: lỗi, mẹo, quyết định dùng chung mọi dự án - `akb start` / `akb search` | [`docs/KNOWLEDGE_BASE.md`](docs/KNOWLEDGE_BASE.md) |
| Đồng bộ quy ước xuống repo con | [`docs/SYNC.md`](docs/SYNC.md) |

## 2. Tiết kiệm token và ngữ cảnh

- Không đọc lại file đã nắm nội dung trong cùng phiên; không in toàn bộ file dài
  ra hội thoại - chỉ trích phần liên quan.
- Trả lời và ghi log **ngắn gọn, gạch đầu dòng, không văn mẫu**. Không lặp lại
  quy ước đã có sẵn trong tài liệu.
- Tri thức dùng lại được (quyết định kiến trúc, cách chạy build, lỗi đã gặp) ghi
  vào file markdown tương ứng **một lần duy nhất**; các phiên sau chỉ tham chiếu
  đường dẫn.
- Task lớn phải chia nhỏ; làm xong phần nào chốt phần đó vào log ngay, để mất
  phiên không mất công.
- **Mô hình + Phase + ngữ cảnh** (từ `v8.1.0`): Sonnet thực thi, lên Opus khi việc khó
  (`EnterPlanMode` hoặc subagent `model: "opus"`); một ngữ cảnh một Phase của
  `docs/PLAN.md`, xong Phase thì đánh `[x]`, cập nhật STATE, commit rồi dừng chờ `/clear`.
  Chi tiết: [`docs/AGENT_PROTOCOL.md`](docs/AGENT_PROTOCOL.md) mục 4.1-4.3.
- **Nhiều tài khoản Claude** (từ `v9.1.0`): máy chủ dự án có lệnh `cc <số|tên>` đổi tài khoản tức thì, chủ dự án
  tự chạy khi hết hạn mức. Agent không tự đổi/xoay tài khoản, không đụng `~/.claude-*`; phiên có thể bị cắt ngang
  bất cứ lúc nào nên chốt tiến độ vào `PLAN.md`/`STATE.md` ngay mỗi mốc. Chi tiết: `docs/AGENT_PROTOCOL.md` mục 4.4.
- **Tiếng Việt tuyệt đối** (từ `v12.1.0`, chủ dự án 02/12/2026): mọi lập trình viên/agent trao đổi, thảo luận, trả lời chủ dự án
  bằng tiếng Việt có dấu - kể cả khi công cụ, phiên khác hay tài liệu nguồn dùng tiếng Anh; tin nhắn giữa phiên, phiếu, STATE,
  PLAN, ADR, commit, PR cũng tiếng Việt (định danh mã, lệnh, đường dẫn giữ nguyên). Chi tiết: `docs/AGENT_PROTOCOL.md` mục 6.4.
- **Phiếu trao đổi liên dự án** (từ `v12.1.0`): website sản phẩm dựng mới/ra mắt/đổi thông tin/phát hành ⇒ phiếu `WEB` ở
  `logs/handover/` của website chính `tsumind-org/tsumind` để phiên đó cập nhật `tsumind.com`; kinh nghiệm dùng lại (`KN`), xung đột
  và cách xử lý (`XD`), đổi hợp đồng dùng chung (`HD`), lỗi ở repo khác (`LO`) ⇒ phiếu ở repo nhận + tin nhắn. Chỉ nhắn mà không
  có phiếu = chưa gửi. Chi tiết: `docs/AGENT_PROTOCOL.md` mục 7.2, mẫu `docs/templates/PHIEU_TRAO_DOI.md`, `PHIEU_WEBSITE_CHINH.md`.

- **Tự chọn phương án tối ưu** (từ `v13.17.0`, [ADR-0018](docs/adr/0018-agent-tu-chon-phuong-an-toi-uu.md), chủ dự án 03/12/2026): mọi
  agent tự chọn và làm phương án chuyên nghiệp, hiện đại, mạnh mẽ, tối ưu nhất mà không hỏi lại; CHỈ hỏi chủ dự án về **giao diện/bố
  cục** người dùng thấy và **lựa chọn quan trọng** (tốn tiền, pháp lý, hạ bảo mật, không đảo ngược được, phạm vi sản phẩm, công khai
  lần đầu, đảo quyết định đã chốt). Tự quyết thì ghi một dòng lý do. Rào chắn máy (bí mật, khoá ký, hook, nhóm DỪNG) không đổi.
  Chi tiết: `docs/AGENT_PROTOCOL.md` mục 6.5.
- **Sự cố ⇒ tự khắc phục + ghi nhận + phiếu** (từ `v13.18.0`): mọi sự cố/vấn đề/xung đột dù nhỏ khi làm task/Phase ⇒ tự sửa và kiểm
  chứng, ghi AKB + dòng STATE, lập phiếu `LO`/`XD`/`KN`/`HD` (`tsu-phieu moi`) khi bên thứ hai cần biết; vướng rào chắn thì ghi `[OWNER]`
  rồi làm tiếp. Chi tiết: `docs/AGENT_PROTOCOL.md` mục 6.6.

- **Hệ sinh thái đổi tên thành TsuMIND** (từ `v10.0.0`, chủ dự án 27/11/2026): tên miền chính `tsumind.com`, mọi tên
  mới `MUST` theo [`docs/NAMING_CONVENTION.md`](docs/NAMING_CONVENTION.md) (hiển thị `TsuMIND`, sản phẩm viết liền
  `TsuCwico`; định danh code `TsuMind`/`tsuMind`/`tsu_mind`/`TSUMIND_`). Từ `v10.5.0` (D-15..D-17, 30/11/2026):
  mọi `*.tsudev.com` → `*.tsumind.com` (cũ chỉ còn 301 vĩnh viễn); định danh app/gói đổi `com.tsudev.*` → `com.tsumind.*`
  theo quy trình cầu nối (`TSUMIND_MIGRATION.md` mục 0.4-0.5); khoá ký và khoá updater `MUST NOT` đổi. Từ `v10.6.0`
  (D-18): **mọi tên `tsudev` thành `tsumind`**, kể cả org `tsudev-org` → `tsumind-org` (đổi tên org, quy trình mục 0.6). Repo con làm phần của mình theo phiếu `TM7`, không tự đổi tên repo/org/tên
  miền ngoài kế hoạch [`docs/PLAN.md`](docs/PLAN.md).

## 3. Đội ngũ agent và chống giẫm chân

- Mỗi agent nhận **một nhiệm vụ duy nhất** tại một thời điểm, ghi rõ trong
  `logs/STATE.md` mục "Đang thực hiện".
- **Trước khi sửa bất kỳ file nào**: kiểm tra `logs/LOCKS.md`. File chưa ai khóa
  thì thêm dòng `<đường dẫn> | <agent/nhiệm vụ> | <HH:mm DD/MM/YYYY>` rồi mới
  sửa. Sửa xong thì xóa dòng khóa ngay.
- File **đang bị agent khác khóa**: TUYỆT ĐỐI không sửa. Tạo phiếu bàn giao tại
  `logs/handover/` theo mẫu [`docs/templates/HANDOVER.md`](docs/templates/HANDOVER.md).
- Agent đang giữ khóa **có trách nhiệm đọc phiếu gửi đến mình trước khi nhả
  khóa** và ghi kết quả vào chính phiếu đó.
- Không bao giờ can thiệp nhiệm vụ, nhánh git, hay file của agent khác.

Chi tiết: [`docs/AGENT_PROTOCOL.md`](docs/AGENT_PROTOCOL.md).

## 4. Bảo mật - checklist trước mọi commit / PR / merge / deploy / push

> Chuẩn đầy đủ: [`docs/SECURITY_BASELINE.md`](docs/SECURITY_BASELINE.md).
> Đây chỉ là phần phải thuộc lòng.

1. `git status` sạch - không có file lạ ngoài phạm vi task.
2. Không có secret, khóa API, token, mật khẩu, chuỗi kết nối trong diễn biến -
   kể cả trong comment, log, và file test.
3. File mới thuộc nhóm nhạy cảm hoặc cache đã vào `.gitignore`.
4. Build và test tối thiểu của task đã qua.
5. Commit message dạng `loại(phạm-vi): mô tả ngắn`, ví dụ `fix(auth): sửa hết
   hạn token`.

**Quy tắc cứng:**

- `.gitignore` gốc của repo là chuẩn tối thiểu. Hễ **tạo ra** file/thư mục chứa
  secret, credential, cache, build output, hay dữ liệu cá nhân thì **bổ sung
  ngay vào `.gitignore` trước khi commit**.
- Lỡ commit secret = **secret đã lộ**. Thu hồi hoặc đổi khóa NGAY (đó là bước
  một, không phải bước xóa lịch sử git), rồi làm tiếp theo
  [`docs/SECURITY_BASELINE.md`](docs/SECURITY_BASELINE.md) mục 9.2.
- Không tắt kiểm tra HTTPS/SSL, không hạ cấp thuật toán mã hóa, không mở cổng
  hay quyền rộng hơn mức task cần.
- Không nới lỏng bảo mật để cho mã chạy được. Gặp bế tắc thì báo cáo, không tự quyết.
- **Zero Secret Exposure** (từ `v8.2.0`): `MUST NOT` in giá trị bí mật ở bất kỳ đâu, `MUST NOT`
  `cat`/`grep`/`cut`/`printenv`... trên tệp hay biến bí mật (kể cả ngoài dự án); chỉ xem tên khoá bằng
  `noleak-inspect.py`. Tệp bí mật không theo `KEY=VALUE` = **HARD STOP, báo chủ dự án**. Chi tiết:
  [`docs/SECURITY_BASELINE.md`](docs/SECURITY_BASELINE.md) mục 12.1.
- **Bí mật lúc lưu trữ + xoay khoá** (từ `v8.3.0`): tệp bí mật `600`, thư mục `700`, không bản rõ trên ổ
  Windows/đám mây, sao lưu mã hoá `age`; thấy nguy cơ lộ -> báo ngay chủ dự án + phiếu `XK` (hook nhắc mọi phiên
  tới khi xoay); mọi task giữ hoặc nâng tư thế bảo mật. Chi tiết: `SECURITY_BASELINE.md` mục 12.2-12.4.
- **Tên repo GitHub cũ là bất khả xâm phạm.** Repo hệ sinh thái nằm trong Organization
  `tsumind-org` (đổi tên từ `tsudev-org` ngày 30/11/2026, D-18, `TSUMIND_MIGRATION.md` mục 0.6); quy tắc dưới đây áp cho cả org mới,
  và mọi tên repo `tsudev*` vừa đổi đi cũng thành tên bất khả xâm phạm (chuyển từ tài khoản `tsudev-tsudev` ngày 09/11/2026). `MUST NOT` tạo,
  fork hay đổi tên một repo thành tên repo cũ dưới `tsudev-tsudev` - GitHub bỏ chuyển
  hướng ngay khi tên cũ bị chiếm lại, và mọi URL cũ (updater của bản app đã cài,
  winget, `git remote`, URL đồng bộ bộ quy ước) gãy không báo lỗi. Repo mới tạo trong
  `tsumind-org`. Chuyển repo vào org tắt secret scanning, push protection và CodeQL
  default setup - `MUST` bật lại ngay và đối chiếu trước/sau.
  Cùng luật cho tên đã đổi **trong** `tsudev-org` (từ `v4.5.0`): `tsudev-swico` (nay
  `tsuswico`), `tsudev-cwico` (nay `tsucwico`), `tsudev-contact` (nay `tsucontact`),
  `tsudev-files` (nay `tsufiles`) `MUST NOT` được tạo, fork hay đổi tên lại thành, ở cả
  `tsudev-org` lẫn `tsudev-tsudev` - updater, Scoop/winget và link Release cũ chỉ còn chạy
  nhờ chuyển hướng của các tên này.
  **Cấp tài khoản** (từ `v10.8.0`, D-19): tên `tsudev-tsudev` (nay là tài khoản giữ tên; tài khoản làm việc của chủ dự án là
  `tsumind-tsudev`) và mọi tên tài khoản/org đã đổi đi cũng bất khả xâm phạm - `MUST NOT` đổi tên, xoá hay tạo repo trùng tên cũ
  trong tài khoản giữ tên. `CODEOWNERS`/ruleset/updater chỉ dùng team/org, không tên người (`GIT_WORKFLOW.md` mục 7).

## 5. Chi phí 0 đồng

- **Luôn ưu tiên gói miễn phí** trước khi cân nhắc trả phí. Chỉ đề xuất trả phí
  khi đã chứng minh gói miễn phí không đủ, **kèm số liệu đo được**.
- Chọn **vùng gần Việt Nam**: ưu tiên Singapore, kế đến Nhật Bản (Tokyo/Osaka)
  cho mọi dịch vụ cho chọn vùng.
- Tận dụng cache và CDN miễn phí, nén tài nguyên, tránh hỏi liên tục (polling).
- Trước khi thêm phụ thuộc hoặc dịch vụ mới: kiểm tra project đã có thứ tương
  đương chưa; ưu tiên thư viện nhẹ, mã nguồn mở.

Bảng nhà cung cấp và hạn mức: [`docs/FREE_TIER_STACK.md`](docs/FREE_TIER_STACK.md).

## 6. Kết thúc phiên và bàn giao

Khi (a) hàng đợi trong `logs/STATE.md` cạn, (b) được yêu cầu bàn giao, hoặc
(c) ngữ cảnh sắp cạn:

1. Ghi vào `logs/STATE.md`: việc đã làm, việc dang dở **kèm bước tiếp theo cụ
   thể**, quyết định quan trọng.
2. Tạo phiếu bàn giao `logs/handover/YYYYMMDD_BG-<NNNN>_<chu-de>.md` theo mẫu (mã cấp bằng `tsu-phieu moi BG <chu-de>`,
   từ `v13.15.0`, [ADR-0017](docs/adr/0017-so-dang-ky-dinh-danh.md) - mọi mã phiếu cấp phát toàn hệ, không tự đoán số), đủ để
   phiên sau làm tiếp **không cần hỏi lại**, kể cả khi máy tắt đột ngột.
3. Nhả toàn bộ khóa của mình trong `logs/LOCKS.md`.
4. Dọn tàn dư: xóa file tạm, không để thay đổi chưa commit nằm ngoài phạm vi
   bàn giao.
5. Đề xuất chủ project đóng terminal và mở phiên mới cho task kế tiếp.

## 7. Quy ước giao diện và văn bản

### 7.1. Gạch ngang: chỉ dùng `-`

**Mọi lập trình viên và mọi agent AI bắt buộc đọc-hiểu-tuân thủ-thực hiện mục
này.** Đây là quy tắc mức `MUST`, không phải khuyến nghị.

- **Chỉ dùng gạch ngang ngắn `-` (hyphen, U+002D)** trong MỌI văn bản do người
  hoặc agent sinh ra: mã nguồn, comment, chuỗi hiển thị, tài liệu, log, commit
  message, tiêu đề PR, nội dung issue, phiếu bàn giao, tên file, tên nhánh, tên
  khóa cấu hình, và **cả câu trả lời của agent trong hội thoại**.
- **`MUST NOT` dùng em-dash (U+2014)** ở bất kỳ đâu. Nó phá tính thống nhất của
  giao diện, khó gõ trên bàn phím Việt, và hiển thị sai ở một số phông đơn cách.
  Nơi cần ngắt ý, dùng `-` có khoảng trắng hai bên, hoặc tách thành hai câu.
- **En-dash (U+2013)** `SHOULD NOT` dùng. Khoảng số viết `3-5`, `14-15px`.
- Quy tắc này áp cho cả **agent AI sinh văn bản tự do**. Model quen sinh em-dash
  theo thói quen huấn luyện; ở hệ sinh thái này, thói quen đó `MUST` bị ghi đè.
  Nghi ngờ thì gõ `-`.

**Ba ngoại lệ, chỉ ba:**

1. **File migration đã áp dụng là bất biến** - không sửa kể cả gạch ngang trong
   comment, vì sửa làm lệch checksum của công cụ di trú.
2. **Dòng trích dẫn chính ký tự này để định nghĩa quy tắc** thì `MUST` ghi kèm mã
   điểm `U+2014` trên cùng dòng - cổng kiểm nhận diện miễn trừ theo đúng dấu này.
3. **Dòng kế thừa NGUYÊN VĂN từ upstream ở repo fork** (từ `v3.3.0`). Repo fork
   (ví dụ `tsudev-lotus` từ LocalSend, `tsufiles` từ Filee) sửa em-dash trong
   mã của upstream thì mỗi lần gộp upstream lại xung đột hàng chục file, và cổng
   kiểm đỏ thường trực thì mất tác dụng chặn với cả mã mới của fork. Cách dùng:
   - Đặt file `.standards-upstream` ở gốc repo con (repo con sở hữu, không nằm
     trong `.standards/`), mẫu ở `templates/standards-upstream.example`:
     `repo=<owner>/<tên>` và `ref=<SHA đủ 40 ký tự>` của commit upstream đã gộp
     gần nhất. Gộp upstream xong `MUST` nâng `ref` trong cùng PR.
   - Miễn **theo dòng, không theo file**: một dòng chỉ được miễn khi nội dung của
     nó (bỏ khoảng trắng đầu/cuối) có nguyên văn ở commit `ref`. Em-dash fork tự
     thêm, kể cả sửa một dòng kế thừa, kể cả trong file kế thừa, vẫn trượt.
   - `ref` `MUST` là tổ tiên của HEAD. CI `MUST` chạy cổng kiểm với
     `STANDARDS_VERIFY_UPSTREAM=1`: cổng kiểm tải `ref` từ chính
     `https://github.com/<repo>`, commit không thuộc upstream đã khai thì trượt.
   - Cổng kiểm in **LƯU Ý** kèm số dòng được miễn mỗi lần chạy, để ngoại lệ không
     bao giờ trở nên vô hình. Kiểm thử: `scripts/test-upstream-exempt.sh`.
   - Repo không phải fork `MUST NOT` tạo file này.

Ngoài ba ca trên, không có ngoại lệ nào khác. Comment trong mã **không** là
ngoại lệ: agent đọc comment cũng đọc `-` tốt như đọc bất kỳ ký tự nào khác, nên
lý do "dùng em-dash cho agent dễ đọc" không đứng vững.

**Cổng kiểm:** mục 4 của `scripts/check-standards.sh` quét toàn bộ file được git
theo dõi thuộc mọi đuôi văn bản và mã nguồn. Vi phạm = cổng kiểm đỏ = không merge
được. Sửa nhanh toàn repo:

```bash
# Xem truoc pham vi anh huong
git grep -lP '\x{2014}' -- . | grep -v '^migrations/'
```

### 7.2. Các quy ước khác

- Mọi thay đổi giao diện phải dùng token trong `tokens/` - **cấm hard-code màu,
  cỡ chữ, radius**. Chi tiết: [`docs/DESIGN_SYSTEM.md`](docs/DESIGN_SYSTEM.md).
- Mỗi sản phẩm có **bản sắc riêng** (màu nhấn từ logo, bố cục, bo góc, hoạ tiết,
  font tiêu đề) khai ở `tokens/products/<id>.json`, dùng qua
  `<html data-product="<id>">`; nền, chữ, trạng thái và khả năng tiếp cận là chung
  (từ `v5.0.0`, [`docs/DESIGN_SYSTEM.md`](docs/DESIGN_SYSTEM.md) mục 1.2).
- Mọi vùng hiển thị danh sách bản ghi phải có bộ chọn số bản ghi đúng vị trí và
  đúng các mốc `10/20/50/100/200`, mặc định `10`. Chi tiết:
  [`docs/DATA_TABLE.md`](docs/DATA_TABLE.md).
- **Dữ liệu tuyệt đối ở thiết bị** (từ `v12.0.0`, [ADR-0008](docs/adr/0008-du-lieu-tuyet-doi-o-thiet-bi.md)): sản phẩm KHÔNG có tài
  khoản/đăng nhập, telemetry, báo lỗi qua mạng, chứng thực gửi máy chủ, SDK bên thứ ba có mạng; mạng chỉ để kiểm bản kê phiên bản +
  tải gói đã ký (E1-E5). Repo sản phẩm khai `network-egress.json`, cổng `.standards/scripts/check-network-egress.sh` phải đạt. Quy tắc
  "một cổng đăng nhập" `v9.0.0` (`check-central-login.sh`) chỉ còn dùng khi gỡ đăng nhập cũ.
- **Thứ tự nền tảng tuyệt đối** (từ `v12.0.0`, [ADR-0009](docs/adr/0009-thu-tu-nen-tang-website-windows-android.md)): website giới thiệu
  riêng (tối giản, không trùng bố cục) → Windows hoàn thiện (`.exe` + `winget`/`scoop`) → Android. Linux/macOS/iOS **dừng**, không job
  CI `macos-*`; tới lúc cần ⇒ hỏi chủ dự án ngày rồi ghi Phase `⏰` vào PLAN. Riêng Lotus Share làm Linux song song.
- Mọi sản phẩm **không quảng cáo, không thông báo làm phiền**: `MUST NOT` tự hiện modal,
  thông báo, biểu ngữ hay chấm đỏ mời Pro, xin Ủng hộ hay xin đánh giá. Chi tiết:
  [`docs/PRODUCT_POLICY.md`](docs/PRODUCT_POLICY.md) mục 3.8.
- Mọi sản phẩm phải đủ bộ logo/favicon/icon và siêu dữ liệu nối về `tsudev.com`.
  Chi tiết: [`docs/BRAND_ASSETS.md`](docs/BRAND_ASSETS.md) mục 12 và
  [`docs/ECOSYSTEM_IDENTITY.md`](docs/ECOSYSTEM_IDENTITY.md).
- Ngày hiển thị dạng số `DD/MM/YYYY`, ngày giờ `HH:mm DD/MM/YYYY`.
- Tên bản phát hành app/tool theo [`docs/VERSIONING.md`](docs/VERSIONING.md) mục 2.
- Tạo file mới phải đặt đúng vị trí theo
  [`docs/PROJECT_STRUCTURE.md`](docs/PROJECT_STRUCTURE.md).

## 8. Cổng kiểm

Mọi repo `MUST` chạy được và chạy đạt:

```bash
./scripts/check-standards.sh      # cổng kiểm quy ước
./scripts/sync-standards.sh --check   # đối chiếu với bản trung tâm (repo con)
```

CI `MUST` chặn merge khi cổng kiểm thất bại. Không tắt cổng kiểm để merge cho
kịp - cổng kiểm đỏ nghĩa là chưa xong.

`scripts/check-standards.sh` **thuộc bộ quy ước**, không phải file riêng của repo
con: mỗi lần đồng bộ nó được ghi đè theo bản trung tâm, và `--check` bắt lỗi nếu
nó đã cũ đi. Sửa cổng kiểm thì sửa ở trung tâm. Chi tiết:
[`docs/SYNC.md`](docs/SYNC.md) mục 1 và mục 5.

`--check` đối chiếu với **nhãn repo đang ghim**, không phải với `main`. Nó trả
lời "bản sao của tôi có bị sửa trộm không", không trả lời "tôi đã nâng cấp
chưa" - câu sau là việc của PR định kỳ ở `docs/SYNC.md` mục 5.2.
