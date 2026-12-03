# PROJECTS_LAYOUT - Bố cục `~/projects`, đặt tên dự án và tầng điều hướng agent (v1.0.0)

| Mục | Giá trị |
| --- | --- |
| Trạng thái | Bắt buộc (Normative) từ bộ quy ước `v12.2.0` - dự án MỚI áp ngay; dự án đang có chuyển theo [`PROJECTS_MIGRATION.md`](PROJECTS_MIGRATION.md) |
| Quyết định | [ADR-0010](adr/0010-bo-cuc-projects-va-tang-dieu-huong-agent.md) (lý do, phương án đã loại) |
| Phạm vi | Mọi thư mục trên máy phát triển WSL dưới `~/projects`, `~/worktrees`, `~/archive`; mọi lập trình viên và agent (Claude Code, subagent, `claude -p`) |
| Không thay | Cây BÊN TRONG một repo: [`PROJECT_STRUCTURE.md`](PROJECT_STRUCTURE.md). Tên sản phẩm/định danh phân phối: [`NAMING_CONVENTION.md`](NAMING_CONVENTION.md) |

## 0. Chỉ thị nhanh cho agent (đọc trước)

1. Dự án nằm ở `~/projects/<org>/<kind>-<slug>`; gọi dự án bằng **tên chuẩn** `<org>/<kind>-<slug>` trong mọi phiếu, STATE, AKB, tin nhắn.
2. KHÔNG tạo thư mục mới ở cấp 1 hay cấp 2 của `~/projects` ngoài quy tắc mục 2-3. Worktree ở `~/worktrees/...`, log/trạng thái ở
   `~/.local/state/tsumind/...` - không bao giờ cạnh repo.
3. Không biết dự án ở đâu ⇒ `tsu find <từ khoá>` (khi đã có, Phase CT2) hoặc `scripts/projects-inventory.sh --tim <từ khoá>`; không đoán theo tên cũ.
4. `CLAUDE.md` mọi tầng chỉ chứa `@AGENTS.md` (+ phần riêng Claude Code). Quy tắc dùng cho từ 2 repo trở lên ⇒ viết ở bộ quy ước, không chép.
5. Đổi tên/chuyển thư mục dự án CHỈ theo [`PROJECTS_MIGRATION.md`](PROJECTS_MIGRATION.md) mục 4 (một dự án, không phiên nào đang mở nó).

## 1. Nguyên tắc

| # | Nguyên tắc | Hệ quả |
| --- | --- | --- |
| N1 | Một dự án = một repo git = một thư mục = một đơn vị bàn giao | Không thư mục chứa nhiều repo; không phụ thuộc `../<repo-khác>` (dùng gói có phiên bản hoặc git ghim tag) |
| N2 | Tên chỉ mã hoá điều **bất biến** (chủ thể, loại, tên sản phẩm); điều đổi theo thời gian nằm ở `.tsu/project.json` | Không phiên bản, thiết bị, ngày, trạng thái trong tên |
| N3 | Ranh giới chủ thể = ranh giới thư mục cấp 1 | Tài khoản, token, quy tắc agent, bàn giao tách theo org |
| N4 | Mã nguồn ≠ cấu hình ≠ bí mật ≠ trạng thái ≠ bộ đệm ≠ log | Mỗi loại một nơi (mục 5) |
| N5 | Máy đọc được trước | Regex + JSON Schema + `tsu doctor`, không dựa trí nhớ agent |
| N6 | Mọi thay đổi cấu trúc đảo ngược được | `git bundle` trước, symlink tương thích có hạn, nhật ký `MIGRATION-LOG` |

## 2. Cấp 1 - org (danh sách đóng)

```text
~/projects/
├── CLAUDE.md          @AGENTS.md (L1)
├── AGENTS.md          bản đồ org + quy tắc tên + lệnh tsu (<= 40 dòng)
├── README.md          sơ đồ cây cho người
├── tsumind/           Hệ sinh thái TsuMIND (gồm TsuGameLabs, TsuTmyLINK)
├── xanuicam/          Hệ UBND xã Núi Cấm, *.xanuicam.vn
├── personal/          Dự án cá nhân của chủ dự án, không thuộc sản phẩm
└── external/          Mã nguồn bên thứ ba / fork
```

Thêm org ⇒ sửa ADR-0010 mục 3.2 + regex trong `scripts/projects-inventory.sh`. Mỗi org có `CLAUDE.md` (`@AGENTS.md`) + `AGENTS.md` (L1b,
mục 6): tài khoản GitHub, nhóm token, chính sách sản phẩm của chủ thể đó.

## 3. Cấp 2 - tên dự án `<kind>-<slug>`

### 3.1. Cú pháp

```text
^(app|cli|svc|web|lib|game|infra|std|org|dist|data|lab|arc)-[a-z0-9]+(-[a-z0-9]+)*$     độ dài 3-40
```

Chữ thường ASCII, gạch nối; cấm dấu tiếng Việt, khoảng trắng, `_`, chữ hoa. Cấm trong slug: số phiên bản (`v2`, `pro3`), model thiết bị
(`a9`, `mh1`), năm/ngày (trừ khi là TÊN sản phẩm đã đăng ký, vd. `tsu2015`), tên người, chuỗi ngẫu nhiên (`x7k2q9`), hậu tố trạng thái
(`old`, `new`, `copy`, `final`, `backup`, `test`, `tong`, `wt`).

### 3.2. `kind`

| `kind` | Dùng cho | Ví dụ |
| --- | --- | --- |
| `app` | Phần mềm người dùng cuối (desktop/mobile), kèm website sản phẩm trong `website/` | `tsumind/app-files`, `tsumind/app-cwico` |
| `cli` | Công cụ dòng lệnh độc lập | `tsumind/cli-tsu` |
| `svc` | Dịch vụ/API/Worker không có giao diện người dùng cuối | `xanuicam/svc-...` |
| `web` | Website/ứng dụng web độc lập (không thuộc một app) | `tsumind/web-main` (tsumind.com), `xanuicam/web-<trang-con>` |
| `lib` | Thư viện, SDK, UI kit dùng chung | `tsumind/lib-ui-flutter`, `tsumind/lib-link` |
| `game` | Trò chơi (TsuGameLabs) | `tsumind/game-nuicam3d` |
| `infra` | Hạ tầng, DNS, IaC, cấu hình triển khai | `tsumind/infra-core` |
| `std` | Bộ quy ước, mẫu | `tsumind/std-standards` |
| `org` | Repo cấp tổ chức (`.github`) | `tsumind/org-dotgithub` |
| `dist` | Kênh phân phối gói (Homebrew, Scoop, APT/RPM) | `tsumind/dist-scoop-bucket` |
| `data` | Bộ dữ liệu/CSDL tham chiếu không có app | `tsumind/data-...` |
| `lab` | Thử nghiệm có hạn dùng (ghi `lifecycle: lab` + ngày hết hạn) | `tsumind/lab-ocr-onnx` |
| `arc` | Dự án đã ngừng, chỉ đọc | `tsumind/arc-sync` |

Một sản phẩm cần nhiều repo ⇒ thêm vai trò ở cuối slug: `app-files`, `svc-files-api`, `lib-files-core` (vai trò theo `NAMING_CONVENTION.md` 6.1).

### 3.3. `slug`

- Tên ngắn bền của sản phẩm, **bỏ tiền tố thương hiệu** `tsu`/`tsumind`/`tsudev` vì org đã nói điều đó: `tsufiles` → `files`,
  `tsumind-ui-flutter` → `ui-flutter`, `tsudev` (website chính) → `main`. Tên sản phẩm không có tiền tố giữ nguyên (`lotus-share`, `qulythuchi`).
- Một sản phẩm = một slug; slug đã cấp KHÔNG tái dùng kể cả khi dự án đã bàn giao/xoá.
- Tên chuẩn KHÔNG đổi khi đổi tên hiển thị; đổi `kind` (vd. `lab` → `app`, `app` → `arc`) bằng `tsu mv` + dòng `aliases`.

### 3.4. Biến thể, nhánh, worktree

| Bản chất | Biểu diễn đúng | Sai |
| --- | --- | --- |
| Làm song song một nhánh | `git worktree add ~/worktrees/<org>/<kind>-<slug>/<nhanh-rut-gon>` | `~/projects/tsufiles-ci`, `app-la-ban-a9` |
| Cấu hình/thiết bị/edition khác của cùng mã | flavor/profile/feature flag trong cùng repo | thư mục `-pro3`, `-mh1` |
| Bản sao thứ hai của cùng remote | worktree (không clone lần hai) | thư mục `<repo>-tong` cùng remote với `<repo>` |
| Bản cũ ngừng hỗ trợ | tag `vX.Y.Z` (+ `arc-<slug>` nếu cả dự án ngừng) | thư mục `legacy/` sống mãi |

`<nhanh-rut-gon>` = tên nhánh thay `/` bằng `-` (`feat/p4b-dev-khay` → `feat-p4b-dev-khay`). Worktree xoá ngay khi nhánh gộp
(`git worktree remove`), `tsu doctor` báo worktree quá 14 ngày không commit.

### 3.5. Tên repo GitHub

Theo ADR-0010 mục 3.4: repo MỚI đặt remote = `<kind>-<slug>`; repo đã có người dùng cài/kéo GIỮ tên remote, ánh xạ ở `.tsu/project.json`
`repo.remote` + `aliases`. Mọi tên đã từng dùng là bất khả xâm phạm (không tạo lại, không fork trùng tên).

## 4. Tệp định danh `.tsu/project.json`

Bắt buộc ở gốc mọi repo đã chuyển. Schema [`templates/projects/project.schema.json`](../templates/projects/project.schema.json), mẫu
[`project.example.json`](../templates/projects/project.example.json). Quy tắc:

- `id` dạng `PRJ-NNNN`, cấp tuần tự từ bản đồ máy `~/.local/share/tsumind/projects-map.tsv`, bất biến, không tái dùng, không mang nghĩa.
- `org` + `kind` + `slug` PHẢI khớp đường dẫn thư mục (`tsu doctor` kiểm).
- `aliases`: mọi tên cũ (thư mục cũ, remote, slug phân phối, tên AKB) - để tra ngược.
- Không chứa bí mật, đường dẫn tuyệt đối của máy, email cá nhân. Chỉ trỏ TÊN nhóm bí mật (`secrets_group`, ADR-0007), không giá trị.
- Registry toàn máy sinh tự động (`tsu registry` → `~/.local/state/tsumind/registry.json`), KHÔNG sửa tay, KHÔNG commit vào repo công khai.

## 5. Dữ liệu ngoài cây dự án (XDG)

| Loại | Nơi | Vào git? | Agent đọc? |
| --- | --- | --- | --- |
| Mã nguồn, tài liệu, cấu hình mẫu (`*.example`) | repo | có | có |
| Bí mật (token, khoá, `.env` thật) | `~/.config/tsumind/*.env` (600) hoặc `tsu-kv` (ADR-0007) | KHÔNG | KHÔNG (hook chặn) |
| Log, trạng thái chạy, ảnh chụp kiểm thử | `~/.local/state/tsumind/<org>/<kind>-<slug>/` | KHÔNG | có, đã lọc |
| Dữ liệu máy dùng chung (tài khoản máy, bản đồ dự án, sổ hạn) | `~/.local/share/tsumind/` | KHÔNG | có (chỉ siêu dữ liệu) |
| Bộ đệm, `target/`, `node_modules/`, `.wrangler/` | trong repo (gitignore) hoặc `~/.cache/tsumind/` | KHÔNG | không cần |
| Phiếu/STATE/PLAN của dự án | `<repo>/logs/`, `<repo>/docs/` | có | có |
| Phiếu cấp máy (không thuộc repo nào) | `~/projects/tsumind/std-standards/logs/handover/` (nếu không chứa dữ liệu riêng) hoặc `~/.local/share/tsumind/handover/` | tuỳ | có |

Mã nguồn chỉ ở ext4 của WSL (`/home/...`), không ở `/mnt/c|d|e` ([`DISK_AND_WSL_SAFETY.md`](DISK_AND_WSL_SAFETY.md)).

## 6. Tầng điều hướng agent

| Tầng | Tệp | Chứa | Không chứa | Trần |
| --- | --- | --- | --- | --- |
| L0 | `~/.claude/CLAUDE.md` + `~/.claude/settings.json` + hook | Tiếng Việt, Zero Secret Exposure, chặn toàn cục, mô hình/Phase | Quy tắc riêng một org | 120 dòng |
| L1 | `~/projects/CLAUDE.md` → `@AGENTS.md` | Bản đồ org, quy tắc tên, `tsu`, vị trí worktree/log | Quy tắc kỹ thuật chi tiết | 40 dòng |
| L1b | `~/projects/<org>/CLAUDE.md` → `@AGENTS.md` | Tài khoản/token/chính sách của chủ thể | Nội dung chép từ bộ quy ước | 120 dòng |
| L2 | `<repo>/CLAUDE.md` → `@AGENTS.md`; `<repo>/AGENTS.md` theo [`templates/AGENTS.downstream.md`](../templates/AGENTS.downstream.md) | Lệnh build/test, kiến trúc, ngoại lệ có hạn, trỏ `.standards/` | Bí mật, đường dẫn tuyệt đối, chép nguyên văn chuẩn | - |
| L3 | `<repo>/<dir>/AGENTS.md` | Quy tắc riêng một vùng | - | 40 dòng |

Quy tắc:

- **Một quy tắc - một nơi**: dùng cho từ 2 repo ⇒ bộ quy ước (đồng bộ qua `.standards/`); dùng cho cả một org ⇒ L1b; dùng cho mọi org ⇒ L0.
- `.claude/` của repo: `settings.json` (commit - quyền, hook, mẫu [`claude-settings.repo.json`](../templates/projects/claude-settings.repo.json)),
  `settings.local.json` + `CLAUDE.local.md` (KHÔNG commit), `agents/`, `commands/`, `skills/`, `rules/` CHỈ thứ riêng dự án. Cấm transcript, token,
  đường dẫn tuyệt đối trong tệp commit.
- Không tạo `CLAUDE.md`/`AGENTS.md`/`.claude/` ở `~/projects/<org>/` hay `~/projects/` ngoài các tệp trên; không có `.claude/` ở `~/projects`.
- Thứ tự ưu tiên khi xung đột: ADR-0010 mục 3.6. Mâu thuẫn ⇒ dừng, báo, sửa nguồn sai.

## 7. Tạo dự án mới (từ `v12.2.0`)

1. Chọn `org`, `kind`, `slug` theo mục 2-3; kiểm `scripts/projects-inventory.sh --kiem-ten <org>/<kind>-<slug>` (thoát 0).
2. Cấp `id` = PRJ kế tiếp trong `~/.local/share/tsumind/projects-map.tsv` (thêm dòng trước khi tạo repo).
3. Tạo repo GitHub tên `<kind>-<slug>` trong org của chủ thể (TsuMIND: `tsumind-org`), private, ruleset + secret scanning theo `SECURITY_BASELINE.md`.
4. Clone vào `~/projects/<org>/<kind>-<slug>`; thêm `.tsu/project.json`, `AGENTS.md`, `CLAUDE.md` (`@AGENTS.md`), `.claude/settings.json`,
   `.gitignore` theo [`GITIGNORE_POLICY.md`](GITIGNORE_POLICY.md), đồng bộ `.standards/`.
5. Có website ⇒ phiếu `WEB` tới `tsumind/web-main` (`AGENT_PROTOCOL.md` 7.2).

## 8. Kiểm tra tự động

| Kiểm | Công cụ | Từ |
| --- | --- | --- |
| Kiểm kê chỉ đọc + đối chiếu tên với regex | `scripts/projects-inventory.sh` | `v12.2.0` |
| Tên, `.tsu/project.json` hợp schema và khớp đường dẫn, `CLAUDE.md` = `@AGENTS.md`, worktree đúng chỗ, `.standards` khớp MANIFEST | `tsu doctor` (Rust, Phase CT2) | CT2 |
| Cổng 5h trong `check-standards.sh`: repo có `.tsu/project.json` thì phải hợp schema | `check-standards.sh` | CT2 (PR cổng - chủ dự án duyệt) |
