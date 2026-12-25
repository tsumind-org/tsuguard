# PROJECTS_LAYOUT - Bố cục `~/projects`, vòng đời dự án và tầng điều hướng agent (v2.0.0)

| Mục | Giá trị |
| --- | --- |
| Trạng thái | Bắt buộc (Normative). v2.0.0 (24/12/2026): bố cục `<owner>/<repo>` thay bố cục theo org và loại dự án. Dự án MỚI và máy dựng mới áp ngay; dự án đang có dời theo [`PROJECTS_MIGRATION.md`](PROJECTS_MIGRATION.md) |
| Quyết định | [ADR-0049](adr/0049-bo-cuc-owner-repo-cho-moi-may.md) (bố cục, tên); [ADR-0010](adr/0010-bo-cuc-projects-va-tang-dieu-huong-agent.md) (tầng agent, `.tsu/project.json`) |
| Phạm vi | Mọi máy phát triển, mọi thư mục dưới `~/projects`, `~/worktrees`, `~/archive`; mọi lập trình viên và agent (Claude Code, subagent, `claude -p`) |
| Không thay | Cây BÊN TRONG một repo: [`PROJECT_STRUCTURE.md`](PROJECT_STRUCTURE.md). Tên sản phẩm/định danh phân phối: [`NAMING_CONVENTION.md`](NAMING_CONVENTION.md) |

## 0. Chỉ thị nhanh cho agent (đọc trước)

1. Repo `owner/repo` trên GitHub nằm ở `~/projects/<owner>/<repo>`, đúng từng ký tự. Gọi dự án bằng chính tên đó trong phiếu, STATE, AKB, tin nhắn.
2. `MUST NOT` tạo tệp, thư mục, worktree hay bản clone thứ hai trong `~/projects`. Worktree ở `~/worktrees/<owner>/<repo>/<nhánh>`, log và trạng thái ở
   `~/.local/state/tsumind/`.
3. Tạo, đổi tên, chuyển chủ, dời, xoá dự án: CHỈ theo mục 7.
4. Không biết dự án ở đâu ⇒ `scripts/projects-inventory.sh --tim <từ khoá>` (tra cả tên cũ). Không đoán.
5. `CLAUDE.md` mọi tầng chỉ chứa `@AGENTS.md` (+ phần riêng Claude Code). Quy tắc dùng cho từ 2 repo trở lên ⇒ viết ở bộ quy ước, không chép.

## 1. Nguyên tắc

| # | Nguyên tắc | Hệ quả |
| --- | --- | --- |
| N1 | Một dự án = một repo git = một thư mục = một đơn vị bàn giao | Không thư mục chứa nhiều repo; không phụ thuộc `../<repo-khác>` (dùng gói có phiên bản hoặc git ghim tag) |
| N2 | Đường dẫn trên máy **suy ra từ remote**, không đặt tên thứ hai | Máy nào cũng giống nhau; thông tin khác nằm ở `.tsu/project.json` |
| N3 | Ranh giới chủ thể = ranh giới thư mục cấp 1 | Tài khoản, token, quy tắc agent, bàn giao tách theo owner GitHub |
| N4 | Mã nguồn ≠ cấu hình ≠ bí mật ≠ trạng thái ≠ bộ đệm ≠ log | Mỗi loại một nơi (mục 5) |
| N5 | Máy đọc được trước | So đường dẫn với remote bằng script, không dựa trí nhớ agent |
| N6 | Mọi thay đổi cấu trúc đảo ngược được | Đẩy hết trước, symlink tương thích có hạn, nhật ký dời |

## 2. Cấp 1 - owner GitHub

```text
~/projects/
├── CLAUDE.md          @AGENTS.md (L1)
├── AGENTS.md          quy tắc bố cục, bản đồ owner (<= 40 dòng)
├── tsumind-org/       TsuMIND: sản phẩm, website, thư viện, hạ tầng, bộ quy ước
├── TsuGameLabs/       TsuMIND: trò chơi
├── TsuTmyLINK/        TsuMIND: Tsu TmyLink
└── <owner khác>/      mỗi owner GitHub một thư mục (hệ khách hàng, dự án cá nhân, mã bên thứ ba)
```

- Tên thư mục là tên owner trên GitHub, giữ nguyên hoa/thường. Danh sách không đóng: có owner mới thì có thư mục mới, không phải sửa ADR.
- Trong thư mục owner chỉ có `CLAUDE.md`, `AGENTS.md` (L1b, mục 6) và các repo.
- Repo bộ quy ước công khai: `MUST NOT` thêm tên owner hoặc repo riêng tư ngoài TsuMIND vào tài liệu, phiếu ở đây.

## 3. Cấp 2 - repo

### 3.1. Tên

Thư mục trùng tên repo trên GitHub.

- Repo **sắp tạo**: theo `NAMING_CONVENTION.md` mục 6.1 - chữ thường ASCII, gạch nối, 3-40 ký tự. Cấm phiên bản (`v2`, `pro3`), model thiết bị (`a9`, `mh1`), chuỗi ngẫu
  nhiên, tên người, hậu tố trạng thái (`old`, `new`, `copy`, `final`, `backup`, `test`, `tong`, `wt`). Kiểm: `scripts/projects-inventory.sh --kiem-ten <owner>/<repo>`.
- Repo **đã có**: giữ tên. Muốn đổi thì đổi trên GitHub theo mục 7.3. Mọi tên từng dùng là bất khả xâm phạm (không tạo lại, không fork trùng tên).

### 3.2. `kind` (trường trong `.tsu/project.json`, không nằm trong tên thư mục)

| `kind` | Dùng cho |
| --- | --- |
| `app` | Phần mềm người dùng cuối (desktop/mobile), kèm website sản phẩm trong `website/` |
| `cli` | Công cụ dòng lệnh độc lập |
| `svc` | Dịch vụ/API/Worker không có giao diện người dùng cuối |
| `web` | Website/ứng dụng web độc lập (không thuộc một app) |
| `lib` | Thư viện, SDK, UI kit dùng chung |
| `game` | Trò chơi (TsuGameLabs) |
| `infra` | Hạ tầng, DNS, IaC, cấu hình triển khai |
| `std` | Bộ quy ước, mẫu |
| `org` | Repo cấp tổ chức (`.github`) |
| `dist` | Kênh phân phối gói (Homebrew, Scoop, APT/RPM) |
| `data` | Bộ dữ liệu/CSDL tham chiếu không có app |
| `lab` | Thử nghiệm có hạn dùng (ghi `lifecycle: lab` + `lab_expires`) |
| `arc` | Dự án đã ngừng, chỉ đọc |

### 3.3. Nhận diện khi đổi tên

`SHOULD` ghi `git config tsumind.repo-id <id>`, với `<id>` là ID số của repo (`gh api repos/<owner>/<repo> --jq .id`). ID không đổi khi repo đổi tên hay đổi chủ, nên công
cụ nhận ra repo để dời thay vì clone trùng.

### 3.4. Biến thể, nhánh, worktree

| Bản chất | Biểu diễn đúng | Sai |
| --- | --- | --- |
| Làm song song một nhánh | `git worktree add ~/worktrees/<owner>/<repo>/<nhanh-rut-gon>` | `~/projects/tsufiles-ci`, `app-la-ban-a9` |
| Cấu hình/thiết bị/edition khác của cùng mã | flavor/profile/feature flag trong cùng repo | thư mục `-pro3`, `-mh1` |
| Bản sao thứ hai của cùng remote | worktree (không clone lần hai) | thư mục `<repo>-tong` cùng remote với `<repo>` |
| Bản cũ ngừng hỗ trợ | tag `vX.Y.Z`; cả dự án ngừng thì theo mục 7.5 | thư mục `legacy/` sống mãi |

`<nhanh-rut-gon>` = tên nhánh thay `/` bằng `-` (`feat/p4b-dev-khay` → `feat-p4b-dev-khay`). Worktree xoá ngay khi nhánh gộp (`git worktree remove`).

## 4. Tệp định danh `.tsu/project.json`

Bắt buộc ở gốc mọi repo đã chuyển. Schema [`templates/projects/project.schema.json`](../templates/projects/project.schema.json), mẫu
[`project.example.json`](../templates/projects/project.example.json). Khuôn `"v": 2` (ADR-0049) bỏ `org`, `slug` của `"v": 1`. Quy tắc:

- `id` dạng `PRJ-NNNN`, cấp bằng `tsu-phieu prj` (mỗi máy một dãy số, ADR-0017 mục 2.1; không tự đoán số), bất biến, không tái dùng, không mang nghĩa.
- `repo.remote` PHẢI trùng `<owner>/<repo>` của đường dẫn.
- `aliases`: mọi tên cũ (thư mục cũ, remote cũ, slug phân phối, tên AKB) - để tra ngược.
- Không chứa bí mật, đường dẫn tuyệt đối của máy, email cá nhân. Chỉ trỏ TÊN nhóm bí mật (`secrets_group`, ADR-0007), không giá trị.
- Danh sách dự án toàn máy lấy từ `scripts/projects-inventory.sh`, KHÔNG commit vào repo công khai.

## 5. Dữ liệu ngoài cây dự án (XDG)

| Loại | Nơi | Vào git? | Agent đọc? |
| --- | --- | --- | --- |
| Mã nguồn, tài liệu, cấu hình mẫu (`*.example`) | repo | có | có |
| Bí mật (token, khoá, `.env` thật) | `~/.config/tsumind/*.env` (600) hoặc `tsu-kv` (ADR-0007) | KHÔNG | KHÔNG (hook chặn) |
| Log, trạng thái chạy, ảnh chụp kiểm thử | `~/.local/state/tsumind/<owner>/<repo>/` | KHÔNG | có, đã lọc |
| Dữ liệu máy dùng chung (tài khoản máy, bản đồ dự án, sổ hạn) | `~/.local/share/tsumind/` | KHÔNG | có (chỉ siêu dữ liệu) |
| Bộ đệm, `target/`, `node_modules/`, `.wrangler/` | trong repo (gitignore) hoặc `~/.cache/tsumind/` | KHÔNG | không cần |
| Phiếu/STATE/PLAN của dự án | `<repo>/logs/`, `<repo>/docs/` | có | có |
| Phiếu cấp máy (không thuộc repo nào) | `~/projects/tsumind-org/tsumind-standards/logs/handover/` (nếu không chứa dữ liệu riêng) hoặc `~/.local/share/tsumind/handover/` | tuỳ | có |

Mã nguồn chỉ ở ext4 của WSL (`/home/...`), không ở `/mnt/c|d|e` ([`DISK_AND_WSL_SAFETY.md`](DISK_AND_WSL_SAFETY.md)).

## 6. Tầng điều hướng agent

| Tầng | Tệp | Chứa | Không chứa | Trần |
| --- | --- | --- | --- | --- |
| L0 | `~/.claude/CLAUDE.md` + `~/.claude/settings.json` + hook | Tiếng Việt, Zero Secret Exposure, chặn toàn cục, mô hình/Phase | Quy tắc riêng một owner | 120 dòng |
| L1 | `~/projects/CLAUDE.md` → `@AGENTS.md` | Bản đồ owner, quy tắc bố cục, vị trí worktree/log | Quy tắc kỹ thuật chi tiết | 40 dòng |
| L1b | `~/projects/<owner>/CLAUDE.md` → `@AGENTS.md`; của `TsuGameLabs`, `TsuTmyLINK` → `@../tsumind-org/AGENTS.md` | Tài khoản/token/chính sách của chủ thể | Nội dung chép từ bộ quy ước | 120 dòng |
| L2 | `<repo>/CLAUDE.md` → `@AGENTS.md`; `<repo>/AGENTS.md` theo [`templates/AGENTS.downstream.md`](../templates/AGENTS.downstream.md) | Lệnh build/test, kiến trúc, ngoại lệ có hạn, trỏ `.standards/` | Bí mật, đường dẫn tuyệt đối, chép nguyên văn chuẩn | - |
| L3 | `<repo>/<dir>/AGENTS.md` | Quy tắc riêng một vùng | - | 40 dòng |

Quy tắc:

- **Một quy tắc - một nơi**: dùng cho từ 2 repo ⇒ bộ quy ước (đồng bộ qua `.standards/`); dùng cho cả một owner ⇒ L1b; dùng cho mọi owner ⇒ L0.
- `.claude/` của repo: `settings.json` (commit - quyền, hook, mẫu [`claude-settings.repo.json`](../templates/projects/claude-settings.repo.json)),
  `settings.local.json` + `CLAUDE.local.md` (KHÔNG commit), `agents/`, `commands/`, `skills/`, `rules/` CHỈ thứ riêng dự án. Cấm transcript, token,
  đường dẫn tuyệt đối trong tệp commit.
- Không tạo `CLAUDE.md`/`AGENTS.md`/`.claude/` ở `~/projects/<owner>/` hay `~/projects/` ngoài các tệp trên; không có `.claude/` ở `~/projects`.
- Thứ tự ưu tiên khi xung đột: ADR-0010 mục 3.6. Mâu thuẫn ⇒ dừng, báo, sửa nguồn sai.

## 7. Vòng đời dự án: tạo, sửa, đổi tên, dời, xoá (`MUST`)

### 7.1. Tạo mới

1. Chọn owner và tên; `scripts/projects-inventory.sh --kiem-ten <owner>/<repo>` thoát 0; đối chiếu danh sách tên cũ bất khả xâm phạm.
2. Tạo repo **Private** trên GitHub trước (ruleset, secret scanning theo `SECURITY_BASELINE.md`; khi chuyển Public thì tạo ngay ruleset thẻ `v*`, ADR-0050 mục 2.1.1). `MUST NOT` bắt đầu bằng `git init` trong `~/projects`.
3. `git clone --filter=blob:none <url> ~/projects/<owner>/<repo>`; ghi `tsumind.repo-id`.
4. Thêm `.tsu/project.json`, `AGENTS.md`, `CLAUDE.md` (`@AGENTS.md`), `.claude/settings.json`, `.gitignore` theo [`GITIGNORE_POLICY.md`](GITIGNORE_POLICY.md), đồng bộ
   `.standards/`.
5. Có website ⇒ phiếu `WEB` tới repo website chính (`AGENT_PROTOCOL.md` 7.2).

### 7.2. Lấy về và làm việc

- Clone đúng `~/projects/<owner>/<repo>`, `origin` trỏ thẳng GitHub. Mỗi máy một bản clone; việc song song dùng worktree (mục 3.4).
- Chỉ cài thư viện và build ở repo đang làm. Thử nghiệm, tệp tạm để ở thư mục tạm của hệ thống, không ở `~/projects`.
- Fork: để dưới owner của bản fork, thêm remote `upstream`.

### 7.3. Đổi tên hoặc chuyển chủ trên GitHub

1. Chỉ chủ dự án hoặc phiên điều phối đổi trên GitHub, sau khi kiểm updater, gói phân phối, CI, deploy.
2. Ngay sau đó, trên **từng máy**: `git remote set-url origin <url mới>`, rồi dời thư mục theo mục 7.4. Không để thư mục và remote lệch nhau qua ngày.
3. Ghi tên cũ vào `aliases` và danh sách bất khả xâm phạm.

### 7.4. Dời thư mục

`MUST NOT` dùng `mv` tay. Dùng `scripts/projects-move.py --doi <đường dẫn>` (chạy thử), đạt rồi mới thêm `--ghi`. Công cụ chặn khi còn việc chưa commit, chưa đẩy hoặc có
tiến trình đang mở; dời kèm worktree và thư mục phiên Claude Code; để lại symlink; tự hoàn tác khi lỗi. Dời cả máy theo [`PROJECTS_MIGRATION.md`](PROJECTS_MIGRATION.md).

### 7.5. Ngừng hoặc xoá

1. Ngừng dự án: `lifecycle: archived`, chủ dự án lưu trữ (archive) repo trên GitHub. Agent `MUST NOT` xoá hay archive repo trên GitHub.
2. Gỡ bản làm việc khỏi máy: chỉ khi 0 tệp chưa commit, 0 commit chưa đẩy, 0 stash, 0 worktree và không có tệp `.env` chỉ nằm ở máy này. Đủ điều kiện thì chuyển vào
   `~/archive/<owner>/<repo>/`, xoá hẳn sau 30 ngày.
3. Không đủ điều kiện, hoặc không chắc tệp của ai ⇒ dừng, hỏi chủ dự án.

## 8. Kiểm tra tự động

| Kiểm | Công cụ | Mức |
| --- | --- | --- |
| Đường dẫn trùng remote, mục lạ trong `~/projects` | `scripts/projects-inventory.sh [--tom-tat]` | Thoát 1 khi còn mục sai |
| Tên repo sắp tạo | `scripts/projects-inventory.sh --kiem-ten <owner>/<repo>` | Thoát 1 khi sai |
| Kế hoạch dời, remote cũ sau đổi tên | `scripts/projects-move.py --kiem-github` | Chỉ đọc |
| Repo hiện tại nằm sai chỗ trên máy | `check-standards.sh` mục 5t | `LƯU Ý`; bỏ qua trong CI |
