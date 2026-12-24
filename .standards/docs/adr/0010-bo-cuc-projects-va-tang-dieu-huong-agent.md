# ADR-0010: Bố cục `~/projects/<org>/<kind>-<slug>`, tệp định danh `.tsu/project.json` và 5 tầng điều hướng agent

- **Bị thay một phần** (24/12/2026): mục 3.1-3.4 và hàng L1b của mục 3.6 do [ADR-0049](0049-bo-cuc-owner-repo-cho-moi-may.md) thay bằng `~/projects/<owner>/<repo>`. Phần còn lại vẫn hiệu lực
- **Trạng thái**: ĐÃ CHẤP NHẬN (bố cục, đặt tên, tầng agent) - 03/12/2026, chủ dự án chọn trực tiếp phương án "Lai: org/kind-slug" và
  phân loại chủ sở hữu (phiên điều phối `tsudev-standards-87`); ủy quyền agent chọn phương án thống nhất tên gọi, kể cả tên remote.
  **Việc di chuyển thư mục thật** chỉ làm theo cổng của [`PROJECTS_MIGRATION.md`](../PROJECTS_MIGRATION.md) (cổng G1: chủ dự án duyệt
  bản đồ đổi tên trên máy). Bộ quy ước `v12.2.0`
- **Ngày**: 03/12/2026
- **Danh sách dự án cụ thể** của org ngoài TsuMIND chỉ ở bản đồ máy `~/.local/share/tsumind/projects-map.tsv` (repo này công khai)
- **Đầu vào**: hai bản nháp của chủ dự án `TSUMIND-PROJECTS-RESTRUCTURE-SPEC.md` v0.1 và `TSU-STD-001_quy-uoc-projects-va-agent.md` v0.1
  (03/12/2026, để ở thư mục vỏ `~/projects/tsudev-standards/`, KHÔNG đưa vào repo công khai vì liệt kê tên dự án riêng tư)
- **Thay thế**: `NAMING_CONVENTION.md` mục 6.2 ("thư mục gốc PHẢI trùng slug repo"); điểm đến của Phase TM-L ("đưa repo lên
  `~/projects/tsumind-standards/`") - nay là `~/projects/tsumind/std-standards/`
- **Liên quan**: [`PROJECTS_LAYOUT.md`](../PROJECTS_LAYOUT.md) (chuẩn), [`PROJECTS_MIGRATION.md`](../PROJECTS_MIGRATION.md) (kế hoạch),
  `PROJECT_STRUCTURE.md` (cây BÊN TRONG repo - không đổi), `DISK_AND_WSL_SAFETY.md`, ADR-0003, ADR-0007 (bí mật), ADR-0009

## 1. Bối cảnh

Chủ dự án định hướng trên 50 dự án trên một máy WSL, mỗi dự án có website `*.tsumind.com`, cộng hệ `*.xanuicam.vn`. Kiểm kê chỉ đọc
03/12/2026 (`scripts/projects-inventory.sh --tom-tat`) cho thấy 54 mục cấp 1 trong `~/projects`, **0/54 đúng quy ước**:

| Nhóm | Số mục | Ví dụ | Vấn đề |
| --- | --- | --- | --- |
| Repo TsuMIND | 23 | `tsufiles`, `tsudev` (remote `tsumind`), `tsumind-infra` | Tên không cho biết loại; `tsudev` ≠ remote `tsumind` |
| Repo ngoài TsuMIND | 9 | hệ UBND xã Núi Cấm (7, gồm 1 bản clone trùng), dự án cá nhân (2) | Tài khoản GitHub, token, dữ liệu cá nhân KHÁC hẳn TsuMIND nhưng nằm lẫn và nạp chung quy tắc `~/.claude/CLAUDE.md` |
| **Git worktree** trông như dự án | 10 (+2 trong `.wt-b11/`) | `app-la-ban-a9`, `app-la-ban-mh1`, `tsuswico-pro3`, `tsufiles-ci` | Agent tưởng là sản phẩm/biến thể riêng |
| Thư mục chứa nhiều repo | 3 | `tsugamelabs/` (8 repo, 1 clone trùng), `tsudev-standards/` (vỏ), `.wt-b11/` | Tầng lồng không theo quy tắc nào |
| Không phải dự án | 9 (7 thư mục + 2 symlink) | `logs`, `luu-tru`, mã bên thứ ba chưa là repo, `.wrangler`, `.claude` (rỗng), `.wt-tk1`, `ban-do-3d` → `tsugamelabs/...` | Dữ liệu/trạng thái lẫn mã nguồn |

Cấu hình agent rải rác (đếm tới độ sâu 4, bỏ `node_modules`/`target`): 88 `AGENTS.md`, 28 `CLAUDE.md`, 22 thư mục `.claude/` (kể cả
bản trong worktree và `.standards/`); `~/.claude/CLAUDE.md` 251 dòng chứa cả quy tắc riêng
TsuMIND (org GitHub, token Cloudflare, thứ tự nền tảng) mà dự án UBND cũng bị nạp.

## 2. Phương án đã xét

| Phương án | Ưu | Nhược | Kết luận |
| --- | --- | --- | --- |
| A. Nhóm theo LOẠI: `~/projects/{products,tools,libs,web,infra}/<slug>` (RESTRUCTURE-SPEC) | Nhìn cây biết loại | Đổi loại ⇒ chuyển thư mục; dự án UBND, cá nhân, TsuMIND trộn trong cùng nhóm ⇒ không có ranh giới tài khoản/bàn giao; 2 cấp mà vẫn phải đoán chủ sở hữu | loại |
| B. Phẳng có tiền tố: `~/projects/<org>-<kind>-<slug>` (TSU-STD-001) | `ls`/`grep` một dòng; phân loại lại rẻ | Không đặt được quy tắc agent theo chủ sở hữu (Claude Code chỉ nạp `CLAUDE.md` theo cây cha); 50+ mục một cấp | loại |
| **C. Lai: `~/projects/<org>/<kind>-<slug>`** | Cấp 1 = **ranh giới pháp lý, tài khoản, token, bàn giao** (đúng ADR-0003 "dự án ở tài khoản khác/khách không gộp"); mỗi org có `CLAUDE.md` riêng tự nạp; cấp 2 phẳng, `ls` nhóm theo loại vì tiền tố `kind`; đường dẫn ngắn | Đổi `kind` (hiếm) ⇒ đổi tên thư mục qua `tsu mv` | **CHỌN** (chủ dự án chọn 03/12/2026) |
| D. `~/projects/github.com/<owner>/<repo>` (kiểu `ghq`) | Suy ra tự động từ remote | Tên GitHub cũ bất khả xâm phạm, không đổi được ⇒ giữ nguyên tên xấu (`qulythuchi`, `tsudev`); 4 owner GitHub cho cùng một chủ thể TsuMIND | loại |

## 3. Quyết định

### 3.1. Bố cục máy (`MUST`)

```text
~/projects/                      CHỈ chứa: CLAUDE.md, AGENTS.md, README.md và thư mục org (danh sách đóng mục 3.2)
~/projects/<org>/                CLAUDE.md + AGENTS.md của org (tầng L1b), rồi các repo
~/projects/<org>/<kind>-<slug>/  MỘT repo git; tên = tên chuẩn (mục 3.3)
~/worktrees/<org>/<kind>-<slug>/<nhanh-rut-gon>/   git worktree (tạm, xoá khi nhánh gộp)
~/archive/<org>/<kind>-<slug>/   bản lưu chỉ đọc của dự án đã bàn giao/xoá khỏi máy (bundle + tar)
~/.local/state/tsumind/          log, trạng thái chạy, registry sinh tự động (thay `~/projects/logs`, `*-state`)
~/.local/share/tsumind/          dữ liệu máy (danh sách tài khoản, bản đồ dự án, sổ hạn token) - đã có
~/.cache/tsumind/                bộ đệm (`CARGO_TARGET_DIR` tuỳ chọn)
~/.config/tsumind/               cấu hình + tệp `.env` token theo ADR-0003/0007 (700/600) - đã có
```

### 3.2. Org - danh sách đóng (thêm org ⇒ sửa ADR này)

| Thư mục | Chủ thể | Gồm | Ghi chú |
| --- | --- | --- | --- |
| `tsumind` | Hệ sinh thái TsuMIND (gồm TsuGameLabs, TsuTmyLINK) | Mọi sản phẩm, website, thư viện, hạ tầng, bộ quy ước | Tuân thủ toàn bộ bộ quy ước |
| `xanuicam` | Hệ UBND xã Núi Cấm và trang `*.xanuicam.vn` | Hệ điều hành công việc, cổng thông tin, trang con | Tài khoản GitHub/token riêng (ADR-0003 tầng 2, `ngoai-pham-vi` ADR-0004); dữ liệu cá nhân công dân |
| `personal` | Dự án cá nhân chủ dự án, không thuộc sản phẩm | Website, công cụ cá nhân | Không bàn giao cùng hệ |
| `external` | Mã nguồn bên thứ ba / fork | Công cụ mã nguồn mở dùng nội bộ | Giữ giấy phép gốc, không gắn thương hiệu TsuMIND |

### 3.3. Tên chuẩn (`MUST`, kiểm bằng regex)

`<kind>-<slug>` - chữ thường ASCII, kebab-case, 3-40 ký tự, regex
`^(app|cli|svc|web|lib|game|infra|std|org|dist|data|lab|arc)-[a-z0-9]+(-[a-z0-9]+)*$`.

- `kind` (danh sách đóng, nghĩa ở [`PROJECTS_LAYOUT.md`](../PROJECTS_LAYOUT.md) mục 3.2) - `game` thêm so với TSU-STD-001 vì mảng TsuGameLabs;
  `lab` thay `exp` (thử nghiệm có hạn dùng); `arc` cho dự án ngừng (vd. `tsusync` đã archived 25/11/2026).
- `slug` = tên ngắn bền của sản phẩm, **bỏ tiền tố thương hiệu** `tsu`/`tsumind`/`tsudev` vì org đã nói điều đó
  (`tsufiles` → `app-files`, `tsumind-ui-flutter` → `lib-ui-flutter`). Cấm: số phiên bản, model thiết bị, ngày, tên người, chuỗi ngẫu
  nhiên, hậu tố trạng thái (`-old`, `-new`, `-v2`, `-pro3`, `-a9`, `-copy`, `-final`, `-tong`).
- **Tên chuẩn đầy đủ** `<org>/<kind>-<slug>` (vd. `tsumind/app-files`) là định danh DUY NHẤT dùng trong phiếu, STATE, AKB, tin nhắn giữa phiên,
  registry. Tên cũ (thư mục cũ, tên remote, slug phân phối) ghi ở `aliases` của `.tsu/project.json`; `tsu find` tra được mọi bí danh.

### 3.4. Tên repo GitHub (remote) - quy tắc thống nhất

Chủ dự án ủy quyền chọn phương án thống nhất tên (03/12/2026). Agent chọn:

1. **Repo MỚI** (từ `v12.2.0`): tên remote = `<kind>-<slug>` trong org GitHub của chủ thể (`tsumind-org/app-<slug>`) ⇒ thư mục = remote, 1:1.
2. **Repo ĐÃ CÓ người dùng cài/kéo** (updater, winget, Scoop, Homebrew, APT/RPM, website tải, Release link - vd. `tsufiles`, `tsucwico`,
   `tsuswico`, `tsutramon`, `tsucontact`, `tsudisk`, `lotus-share`, `qulythuchi`, `app-la-ban`, `sound-db`, `tsuscan`, `tsuguard`) và repo
   tên do nền tảng ép (`homebrew-tap` phải có tiền tố `homebrew-`, `.github`): **GIỮ tên remote**, ánh xạ ở `.tsu/project.json` `repo.remote`.
   Lý do: mỗi lần đổi tên thêm một chuyển hướng GitHub phải giữ vĩnh viễn; 6 tên cũ đã bất khả xâm phạm (`~/.claude/CLAUDE.md` khối ⛔),
   và lỗi gãy chuyển hướng không cổng nào bắt được.
3. **Repo ĐÃ CÓ nhưng KHÔNG có người dùng ngoài** (chỉ agent/CI dùng): CÓ THỂ đổi sang `<kind>-<slug>` ở Phase CT7, mỗi repo một phiếu, tên cũ
   thêm vào khối ⛔ bất khả xâm phạm. Không bắt buộc.

### 3.5. Tệp định danh máy đọc được: `.tsu/project.json` (`MUST` ở mọi repo sau khi chuyển)

JSON (không YAML) để cổng đọc bằng `python3`/`jq` có sẵn, khớp `app-integrity.json`/`network-egress.json`. Thư mục `.tsu/` tránh đụng
`project.json` của Nx/.NET. Schema: [`templates/projects/project.schema.json`](../../templates/projects/project.schema.json) (`"v": 1`). Gồm
`id` (`PRJ-NNNN` bất biến, không tái dùng, không mang nghĩa), `org`, `kind`, `slug`, `name`, `lifecycle`, `repo.remote`, `aliases`, `website`,
`stack`, `license`, `data.personal_data`, `transfer_ready`. **Registry KHÔNG nằm trong repo công khai** (liệt kê dự án riêng tư): nguồn sự thật
là các `.tsu/project.json` + bản đồ máy `~/.local/share/tsumind/projects-map.tsv`; `tsu registry` sinh `~/.local/state/tsumind/registry.json`.

### 3.6. 5 tầng điều hướng agent, một chiều, không chép nội dung

| Tầng | Tệp | Nội dung | Trần |
| --- | --- | --- | --- |
| L0 máy | `~/.claude/CLAUDE.md`, `~/.claude/settings.json`, hook | Ngôn ngữ, Zero Secret Exposure, quyền chặn toàn cục - chung MỌI org | 120 dòng (mục tiêu 80) |
| L1 workspace | `~/projects/CLAUDE.md` (`@AGENTS.md`) + `~/projects/AGENTS.md` | Bản đồ org, quy tắc tên, `tsu`, nơi đặt worktree/log | 40 dòng |
| L1b org | `~/projects/<org>/CLAUDE.md` + `AGENTS.md` | Quy tắc riêng chủ thể: tài khoản GitHub, token, chính sách sản phẩm (TsuMIND: khối ⛔ 🔑 🏗️ 🤝 chuyển từ L0 xuống) | 120 dòng |
| L2 repo | `<repo>/AGENTS.md` + `<repo>/CLAUDE.md` chỉ `@AGENTS.md` | Lệnh build/test, kiến trúc, ngoại lệ có hạn - quy tắc chung CHỈ trỏ `.standards/` | giữ `AGENTS.downstream.md` |
| L3 module | `<repo>/<dir>/AGENTS.md` | Hiếm - chỉ khi vùng có quy tắc khác thật | 40 dòng |

Đã đối chiếu Claude Code 2.1.334: `CLAUDE.md` được nạp từ thư mục làm việc ngược lên các thư mục cha (dừng trước `/`), `CLAUDE.md` thư mục
con nạp khi agent đọc tệp ở đó, `@đường/dẫn` nhập tệp khác (tối đa 5 cấp). Claude Code KHÔNG tự đọc `AGENTS.md` ⇒ `CLAUDE.md` của mọi tầng
chỉ chứa `@AGENTS.md` (+ phần riêng Claude nếu cần). Nghiệm thu bằng `/memory` trong phiên thật (cổng G3).

Thứ tự ưu tiên khi xung đột: chỉ thị trực tiếp của chủ dự án trong phiên > Zero Secret Exposure + `SECURITY_BASELINE` > `.standards/` (L2 chuẩn) >
L2 repo (ngoại lệ có hạn) > L1b > L1 > L0 sở thích. Mâu thuẫn ⇒ dừng, báo, sửa nguồn sai; không tự chọn một bên.

### 3.7. Bí mật, quyền agent (giữ ADR-0003/0007, không đổi công cụ)

Hai bản nháp đề xuất `sops + age` - **không chọn**: ADR-0007 đã loại (khoá trên máy giải mã mọi thứ, không thu hồi, bí mật mã hoá nằm
vĩnh viễn trong git). Giữ `tsu-kv` + Bitwarden Secrets Manager và hook `noleak-guard`. Bổ sung lớp `permissions.deny` mẫu cho `.claude/settings.json`
cấp repo (`templates/projects/claude-settings.repo.json`) - lớp thứ hai, không thay hook.

## 4. Hệ quả

- Tốt: nhìn đường dẫn biết chủ thể + loại; quy tắc TsuMIND không còn nạp vào dự án UBND; mỗi repo bàn giao/bán độc lập với tệp định danh
  máy đọc được; worktree/log/trạng thái ra khỏi cây dự án; một tên chuẩn duy nhất cho mọi phiên agent.
- Xấu: đổi đường dẫn làm phiên Claude Code cũ "biến mất" (lưu theo đường dẫn ở `~/.claude/projects/<đường-dẫn-mã-hoá>/`) ⇒ quy trình
  di chuyển đổi tên thư mục phiên tương ứng; đường dẫn cứng trong script/systemd/hook ⇒ symlink tương thích 30 ngày + kiểm kê `grep`.
- Không đổi: tên miền, dự án Cloudflare Pages/Workers, định danh gói (winget/Scoop/`com.tsumind.*`), khoá ký - tên thư mục độc lập với chúng.
- Theo dõi: `tsu doctor` (Phase CT2) chạy đầu phiên và ở pre-commit; số mục sai quy ước ở `~/projects` phải về 0 sau CT6.
