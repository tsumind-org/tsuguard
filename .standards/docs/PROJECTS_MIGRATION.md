# PROJECTS_MIGRATION - Kế hoạch chuyển `~/projects` sang bố cục `<org>/<kind>-<slug>` (v1.0.1)

| Mục | Giá trị |
| --- | --- |
| Quyết định | [ADR-0010](adr/0010-bo-cuc-projects-va-tang-dieu-huong-agent.md); chuẩn đích [`PROJECTS_LAYOUT.md`](PROJECTS_LAYOUT.md) |
| Chủ trì | Phiên điều phối (repo bộ quy ước). Phiên repo chỉ sửa NỘI DUNG repo mình (mục 4 bước 7-9) theo phiếu `CT`; KHÔNG tự chuyển thư mục |
| Bản đồ máy | `~/.local/share/tsumind/projects-map.tsv` (mẫu [`templates/projects/projects-map.tsv`](../templates/projects/projects-map.tsv)) - nguồn sự thật tên cũ → tên chuẩn, `id`, bằng chứng, trạng thái từng dòng. KHÔNG commit vào repo công khai |
| Theo dõi | Phase `CT0`-`CT7` trong `docs/PLAN.md`; nhật ký `~/.local/state/tsumind/migration/MIGRATION-LOG.md` |

## 0. Ràng buộc cứng (mọi Phase)

1. **Không** di chuyển, đổi tên, xoá thư mục nào khi dòng của nó trong bản đồ máy chưa ở trạng thái `duyet` (cổng G1) và chưa có
   `git bundle` kiểm chứng (cổng G0).
2. **Không** chuyển thư mục đang có phiên Claude Code/IDE/dev server mở (`ListAgents` + `lsof +D <dir>` rỗng). Phiên đó dừng ở mốc Phase, đẩy
   nhánh, báo "sẵn sàng CT" qua phiếu rồi mới chuyển.
3. **Không** `rm -rf`, `git clean -fdx`, `git reset --hard`, `git push --force`. Dọn thư mục = chuyển vào `~/archive/` trước, xoá sau 30 ngày.
4. **Không** đọc/in tệp bí mật khi kiểm kê (`projects-inventory.sh` chỉ đọc siêu dữ liệu; `.env*` chỉ ghi nhận sự có mặt qua `noleak-inspect`).
5. Mọi bước ghi có `--dry-run` trước; một dự án một lần; sau mỗi dự án chạy nghiệm thu (mục 4 bước 10) trước khi sang dự án kế.
6. Tên cũ của thư mục giữ dạng symlink tương thích 30 ngày (ghi ngày gỡ vào bản đồ). Tên repo GitHub KHÔNG đổi trong CT0-CT6 (ADR-0010 3.4).

## 1. Bản đồ đổi tên đề xuất (đã kiểm chứng bằng `git remote`, `.git` là tệp/thư mục, README - 03/12/2026)

Dòng `?` cần phiên repo xác nhận `kind` trước G1. Cột đích bỏ tiền tố `~/projects/`.

| Hiện tại | Loại mục | Đích | Bằng chứng / ghi chú |
| --- | --- | --- | --- |
| `tsudev-standards/tsudev-standards` | repo trong vỏ | `tsumind/std-standards` | Gộp Phase TM-L; vỏ (`logo`, `zip`, spec, `.claude`) → `~/archive/tsumind/std-standards-vo/` |
| `tsudev` | repo | `tsumind/web-main` | remote `tsumind-org/tsumind` (tsumind.com) |
| `tsumind-infra` | repo | `tsumind/infra-core` | DNS/zone scripts |
| `tsudev-ui-flutter` | repo | `tsumind/lib-ui-flutter` | remote `tsumind-org/tsumind-ui-flutter` |
| `tsulink` | repo | `tsumind/lib-link` | README: thư viện đồng bộ giữa hai thiết bị |
| `tsudev-org-dotgithub` | repo | `tsumind/org-dotgithub` | remote `tsumind-org/.github` (tên nền tảng ép) |
| `homebrew-tap`, `scoop-bucket`, `linux-packages` | repo | `tsumind/dist-homebrew-tap`, `dist-scoop-bucket`, `dist-linux-packages` | Remote giữ (Homebrew ép tiền tố `homebrew-`) |
| `tsufiles`, `tsuguard`, `tsucwico`, `tsuswico`, `tsucontact`, `tsutramon`, `tsudisk`, `tsuscan` | repo | `tsumind/app-files`, `app-guard`, `app-cwico`, `app-swico`, `app-contact`, `app-tramon`, `app-disk`, `app-scan` | Remote giữ (updater/winget/Scoop) |
| `tsutmylink` | repo | `tsumind/app-tmylink` | remote `TsuTmyLINK/tsutmylink` |
| `lotus-share`, `qulythuchi`, `sound-db` | repo | `tsumind/app-lotus-share`, `app-qulythuchi`, `app-sound-db` | Tên sản phẩm không tiền tố `tsu` giữ nguyên |
| `app-la-ban` | repo | `tsumind/app-compass` `?` | Website `compass.tsumind.com`, tiền tố env `COMPASS_`; chủ dự án xác nhận slug `compass` hay `la-ban` |
| `tsusync` | repo | `tsumind/arc-sync` | README: ĐÃ NGỪNG 25/11/2026 - **thí điểm 1** |
| `tsu2015` | repo (không remote) | `tsumind/web-tsu2015` | Bảo tàng số website 2015; cần tạo remote private trước khi chuyển (G0) |
| `tsugamelabs/tsudev-<x>` (8 repo) | repo trong thư mục chứa | `tsumind/game-<x>`; `tsudev-game-kit` → `tsumind/lib-game-kit`; `tsudev-ban-do-3d` là clone trùng của `tsudev-nuicam3d` (cùng remote) ⇒ worktree hoặc bỏ sau khi so nhánh | Thư mục `tsugamelabs/README.md` → `~/archive/`; repo remote `TsuGameLabs/*` giữ |
| `app-la-ban-a9`, `app-la-ban-mh1` | worktree | `~/worktrees/tsumind/app-compass/<nhanh>` | `.git` là tệp; nhánh `phase/a9b-sua`, `sec/mh1-ma-hoa-khoa-cuc-bo` |
| `tsuswico-pro3` | worktree | `~/worktrees/tsumind/app-swico/feat-pro3-tu-nguyen-ung-ho` | Không phải sản phẩm riêng |
| `tsufiles-ci`, `tsufiles-state`, `tsufiles-sync` | worktree | `~/worktrees/tsumind/app-files/<nhanh>` | `tsufiles-state` là worktree nhánh `docs/state-ut1-xong`, không phải dữ liệu trạng thái |
| `tsulink-ut1` | worktree | `~/worktrees/tsumind/lib-link/chore-sync12-ut1-nb1r` | |
| `.wt-b11/co-lotus-share`, `.wt-b11/tsumind-codeowners` | worktree | `~/worktrees/tsumind/...` theo repo cha | |
| 10 mục của org `xanuicam`, `personal`, `external` (gồm 3 worktree và 1 bản clone trùng) | repo/worktree | `xanuicam/…`, `personal/…`, `external/…` | Chỉ ghi ở bản đồ máy (riêng tư) - repo này công khai |
| `logs` | dữ liệu máy | `~/.local/state/tsumind/workspace/` (ảnh chụp, sao lưu, công cụ); phiếu cấp máy `logs/handover/` → `~/.local/share/tsumind/handover/` | Rà bí mật/dữ liệu riêng trước khi đặt vào repo nào |
| `luu-tru` | tài liệu cũ | `~/archive/tsumind/game-nuicam3d-tai-lieu-cu/` | Chỉ chứa `tsudev-ban-do-3d-tai-lieu-cu` |
| `.wrangler`, `.claude` (rỗng), `.wt-tk1`, `.wt-tmd1` (rỗng) | rác | `~/archive/` rồi xoá sau 30 ngày | |
| `ban-do-3d`, `tsudev-lotus` | symlink tương thích cũ | gỡ ở CT6 | Kiểm không còn ai trỏ |

`id` `PRJ-NNNN` cấp theo thứ tự dòng trong bản đồ máy khi chủ dự án duyệt (G1); dự án mới cấp tiếp.

## 2. Phase

| Phase | Việc | Nghiệm thu / cổng | Hoàn tác |
| --- | --- | --- | --- |
| **CT0** Kiểm kê + sao lưu (chỉ đọc) | `projects-inventory.sh > ~/.local/state/tsumind/migration/inventory-<ngày>.tsv`; kiểm kê tệp agent (`find ~ -xdev -name CLAUDE.md -o -name AGENTS.md -o -name .claude`) → `agent-config-audit.tsv`; `grep -rIl "/home/tsumind/projects\|~/projects/"` trong `~/.claude`, `~/.config/systemd/user`, `crontab`, `~/.bashrc`, `~/agent-kb/_protocol`, repo (bỏ `.git`, `node_modules`, `target`) → `path-refs.tsv`; `git bundle create --all` từng repo → `~/archive/_bundle/<ngày>/` + `git -C <repo> bundle verify` (ngoài repo báo "need a repository"); repo/worktree lấy từ `git worktree list --porcelain` (worktree lồng như `.claude/worktrees/` bị `find -maxdepth` bỏ sót); bundle KHÔNG chứa tệp chưa commit ⇒ chụp thêm `git status --porcelain --untracked-files=all` (bỏ tệp bí mật, `node_modules`, `target`) vào `<ngày>-wip.tar.age` và `~/.claude/projects` + `~/.claude.json` vào `<ngày>-claude-projects.tar.age`; mã hoá `age -r` bằng khoá nhận trong `~/.config/tsumind/backup-age.env` (không cần nhập mật khẩu) ra ổ ngoài; kiểm bản trên `/mnt/<ổ>` qua `dd bs=64k` (drvfs/USB báo "Cannot allocate memory" với khối 1 MiB) + `sha256sum -c`; phiếu G0 `logs/handover/<ngày>-CT0_g0-*.md` cho mỗi repo còn thay đổi/nhánh chưa đẩy/worktree | **G0**: mọi repo không còn thay đổi chưa commit HOẶC phiên chủ của nó đã ghi lý do; khôi phục thử 2 bundle vào `~/.cache/tsumind/khoi-phuc-thu/` và build được | không thay đổi gì |
| **CT1** Chuẩn + bản đồ | ADR-0010, `PROJECTS_LAYOUT.md`, tài liệu này, `templates/projects/`, `projects-inventory.sh` + test; đặt bản đồ máy trạng thái `de-xuat` | **G1**: chủ dự án duyệt bản đồ (dòng `?` đã được phiên repo xác nhận) ⇒ trạng thái `duyet`, cấp `id` | sửa bản đồ |
| **CT2** Công cụ `tsu` (Rust) | Repo mới `tsumind-org/cli-tsu` → `tsumind/cli-tsu`: `inventory`, `doctor [--agents]`, `find`, `mv --dry-run` (mặc định), `registry`, `new`, `export --sanitize`; test trên cây giả; cổng 5h `check-standards.sh` (`.tsu/project.json` hợp schema) - PR cổng ⇒ chủ dự án duyệt; `akb` nhận bí danh slug | `tsu doctor` chạy được trên cây giả + bản sao thật; `cargo clippy -D warnings`, `cargo deny` xanh | không ảnh hưởng thư mục |
| **CT3** Tầng L1/L1b | Tạo `~/projects/{CLAUDE.md,AGENTS.md}` (mẫu `AGENTS.workspace.md`) và `~/projects/<org>/{CLAUDE.md,AGENTS.md}`: `tsumind` lấy các khối ⛔ 🔑 🏗️ 🇻🇳(phần phiếu) 🤝 từ L0 (BẢN SAO, L0 chưa xoá); `xanuicam` lấy quy tắc tài khoản riêng từ `AGENTS.md` của repo chính hệ đó | Mở phiên thử ở `~/projects/tsumind/<repo>` - `/memory` liệt kê đúng L0 → L1 → L1b → L2, không trùng | xoá tệp vừa tạo |
| **CT4** Thí điểm | (1) `tsusync` → `tsumind/arc-sync` (đã ngừng, không phiên, không updater); (2) `tsumind-infra` → `tsumind/infra-core` (có lịch sử phiên Claude để kiểm bước đổi thư mục phiên) | **G3**: `tsu doctor` xanh; build/test/script xanh; phiên Claude cũ mở lại thấy lịch sử; chỉnh lại chuẩn nếu có bài học | mục 5 |
| **CT5** Theo lô (3-5 mục/lô) | Lô A: worktree + rác (`~/worktrees`, `~/archive`); Lô B: `std-standards` (TM-L, chạy từ phiên mở ở `~/projects`); Lô C: `lib-*`, `dist-*`, `org-*`, `web-main`; Lô D: `game-*`; Lô E-F: `app-*` (mỗi app đợi phiên của nó báo sẵn sàng); Lô G: `xanuicam/*`, `personal/*`, `external/*` | Sau MỖI dự án: mục 4 bước 10; sau mỗi lô: `projects-inventory.sh --tom-tat` giảm đúng số mục | mục 5 cho từng dự án |
| **CT6** Khoá chuẩn | Gỡ symlink sau 30 ngày không ai trỏ (`find / -lname`), rút L0 về <= 120 dòng (xoá các khối đã sang L1b); `tsu doctor` vào hook SessionStart (chỉ báo) + pre-commit; phát hành bộ quy ước | `projects-inventory.sh --tom-tat` thoát 0 (mọi mục đúng); mọi repo có `.tsu/project.json` hợp schema | khôi phục L0 từ git `~/.claude` sao lưu |
| **CT7** (tuỳ chọn) Tên remote | Repo KHÔNG có người dùng ngoài đổi remote thành `<kind>-<slug>`, mỗi repo một phiếu; tên cũ vào khối ⛔ | Mọi `git remote`, CI, Pages/Workers deploy chạy; tên cũ chuyển hướng | đổi tên ngược (trước khi ai chiếm) |

## 3. Phối hợp với các phiên

- Phiên điều phối gửi phiếu `CT` (mẫu `PHIEU_TRAO_DOI.md`, loại `HD`) tới `logs/handover/` của từng repo trước lô của nó: tên chuẩn mới,
  lô, việc phiên repo làm (mục 4 bước 7-9), điều kiện "sẵn sàng" (đã đẩy nhánh, không worktree dở, phiên đã dừng).
- Phiên repo trả lời trong mục "Kết quả" + `SendMessage` một dòng "sẵn sàng CT". Không trả lời sau 24 giờ ⇒ để lô sau, không chuyển hộ.
- Trong lúc chuyển một dự án: ghi khoá vào `logs/LOCKS.md` của bộ quy ước (`~/projects/<cũ> | CT5 | <giờ>`), gỡ ngay khi xong.

## 4. Quy trình chuyển MỘT dự án (checklist bất biến - `tsu mv` tự động hoá đúng các bước này)

1. **Trước**: dòng bản đồ ở `duyet`; `git status --porcelain` rỗng (hoặc phiên chủ đã commit vào nhánh tạm `ct/luu-<ngày>`); `git push` mọi nhánh;
   `git bundle create ~/archive/_bundle/<ngày>/<ten-cu>.bundle --all` + `git bundle verify`.
2. Không phiên/IDE/dev server mở (`ListAgents`, `lsof +D`); ghi khoá LOCKS.
3. Ghi `git worktree list --porcelain` của repo.
4. `mkdir -p ~/projects/<org>` rồi `mv ~/projects/<cu> ~/projects/<org>/<kind>-<slug>` (cùng ext4 - không sao chép).
5. `git -C <moi> worktree repair` rồi chuyển từng worktree: `git -C <moi> worktree move <wt-cu> ~/worktrees/<org>/<kind>-<slug>/<nhanh-rut-gon>`;
   kiểm `git worktree list` trỏ đúng.
6. Symlink tương thích `ln -s <org>/<kind>-<slug> ~/projects/<cu>`; ghi ngày gỡ (+30 ngày) vào bản đồ.
7. **Lịch sử phiên Claude Code**: `mv ~/.claude/projects/-home-tsumind-projects-<cu> ~/.claude/projects/-home-tsumind-projects-<org>-<kind>-<slug>`
   (mã hoá = đường dẫn tuyệt đối thay `/` và `.` bằng `-`; đối chiếu tên thư mục có sẵn trước khi đổi). AKB: `akb` thêm bí danh slug cũ (CT2).
8. Sửa tham chiếu cứng liệt kê ở `path-refs.tsv`: script, systemd user unit (`tsuguard.service`), `.code-workspace`, hook, tài liệu. Rust:
   `cargo clean` (đường dẫn tuyệt đối trong `target/`); Flutter: `flutter clean`; Node: giữ `node_modules` trừ khi lỗi.
9. Trong repo (phiên repo hoặc điều phối khi được giao): thêm `.tsu/project.json` (đúng `id` từ bản đồ), `CLAUDE.md` = `@AGENTS.md` (giữ phần riêng
   Claude), `.claude/settings.json` theo mẫu (hợp nhất, không ghi đè), đầu `AGENTS.md` thêm dòng "Tên chuẩn: `<org>/<kind>-<slug>` · id · remote";
   commit `chore(ct): áp bố cục ADR-0010 - <org>/<kind>-<slug>` trên nhánh + PR.
10. **Nghiệm thu**: build + test + lint của repo như trước khi chuyển; `check-standards.sh` đạt; `projects-inventory.sh --kiem-ten <org>/<kind>-<slug>`
    thoát 0; mở phiên Claude ở thư mục mới ⇒ `/memory` đúng tầng; deploy/Pages/Workers không đổi (tên dự án Cloudflare độc lập với thư mục).
11. Ghi `MIGRATION-LOG.md` (giờ, cũ → mới, SHA, kết quả bước 10), bản đồ ⇒ `da-chuyen`, gỡ khoá LOCKS, phiếu repo ⇒ "Kết quả".

## 5. Hoàn tác một dự án

`rm ~/projects/<cu>` (chỉ symlink) → `mv ~/projects/<org>/<kind>-<slug> ~/projects/<cu>` → `git worktree move` ngược + `repair` → đổi ngược thư mục
phiên `~/.claude/projects/...` → bản đồ ⇒ `hoan-tac` + lý do. Hỏng dữ liệu ⇒ `git clone <bundle>` từ `~/archive/_bundle/<ngày>/`.

## 6. Rủi ro

| Rủi ro | Giảm thiểu |
| --- | --- |
| Đường dẫn cứng gãy (hook, systemd, script, AKB) | `path-refs.tsv` ở CT0; symlink 30 ngày; thí điểm trước |
| Mất lịch sử phiên Claude Code | Bước 7; sao lưu `~/.claude/projects` trong CT0 |
| Phiên song song đang sửa repo bị chuyển | Ràng buộc 2 + phiếu "sẵn sàng CT" + LOCKS |
| Ghi đè `AGENTS.md`/`.claude` có giá trị | Hợp nhất qua PR, bản cũ còn trong git; không tạo mới khi đã có |
| Phân loại sai `kind`/org | Dòng `?` do phiên repo xác nhận; đổi sau bằng `tsu mv` + `aliases` |
| Lộ dự án riêng tư qua repo công khai | Bản đồ + registry chỉ ở `~/.local/share|state/tsumind`; tài liệu công khai chỉ dùng ví dụ TsuMIND |
| Máy quá tải khi build lại hàng loạt | Một dự án một lần, tuần tự; theo `DISK_AND_WSL_SAFETY.md` |

## 7. Sẵn sàng bàn giao/chuyển nhượng (`transfer_ready: true`)

Chỉ đặt `true` khi đủ: `LICENSE` + `THIRD_PARTY_NOTICES` + SBOM (CycloneDX) sinh được; gitleaks sạch toàn lịch sử (khoá từng lộ đã xoay,
`SECURITY_BASELINE.md` 9.2); clone mới build được theo README trên máy sạch/CI, không phụ thuộc `../` hay đường dẫn máy; `docs/handover/`
có kiến trúc, runbook phát hành/khôi phục, danh mục tài khoản/tên miền/kho phân phối cần chuyển (không mật khẩu), danh sách TÊN biến
môi trường; gói xuất (`tsu export --sanitize`) loại `settings.local.json`, `CLAUDE.local.md`, lịch sử phiên, `.env*`; có checksum + chữ ký.
Vấn đề pháp lý khi chuyển nhượng (quyền sở hữu, mã có công cụ hỗ trợ) ⇒ chủ dự án hỏi tư vấn pháp lý; tài liệu công khai giữ quy tắc
"sản phẩm đứng tên chủ dự án" (`AGENT_PROTOCOL.md` 6.1).
