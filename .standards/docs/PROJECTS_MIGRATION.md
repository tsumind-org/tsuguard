# PROJECTS_MIGRATION - Kế hoạch dời `~/projects` sang bố cục `<owner>/<repo>` (v2.0.0)

| Mục | Giá trị |
| --- | --- |
| Quyết định | [ADR-0049](adr/0049-bo-cuc-owner-repo-cho-moi-may.md); chuẩn đích [`PROJECTS_LAYOUT.md`](PROJECTS_LAYOUT.md). v1.x (bố cục theo org) hết hiệu lực, chưa repo nào dời theo bản đó |
| Chủ trì | Phiên điều phối trên máy được dời, có chủ dự án. Phiên repo KHÔNG tự dời thư mục của mình |
| Bản đồ cũ → mới | Sinh từ remote bằng `scripts/projects-move.py --kiem-github`. KHÔNG commit vào repo công khai |
| Theo dõi | Phase `CT4`-`CT6` trong `docs/PLAN.md`; nhật ký từng lần dời `~/.local/state/tsumind/migration/doi-*.json` |

## 0. Ràng buộc cứng

1. Không dời gì khi chủ dự án chưa duyệt bản đồ của **đúng máy đó** (cổng G1).
2. Không dời repo đang có phiên Claude Code, IDE, dev server, runner hoặc timer dùng tới. Phiên đó dừng ở mốc, đẩy nhánh, báo "sẵn sàng" rồi mới dời.
3. Repo không được có tệp đang sửa. Tệp chưa theo dõi (thường là phiếu bàn giao) và commit chưa đẩy phải rà trước, rồi ghi lý do bằng `--da-ra`: đổi tên thư mục không làm mất chúng.
   Người dời `MUST NOT` commit hộ, stash hộ hay bỏ hộ việc của phiên khác.
4. Không `rm -rf`, `git clean -fdx`, `git reset --hard`, đẩy ép. Thư mục thừa chuyển vào `~/archive/` trước, xoá sau 30 ngày.
5. Không đọc, in tệp bí mật. Tệp `.env` đi theo thư mục khi đổi tên, không chép ra ngoài.
6. Mỗi lần một repo, nghiệm thu xong mới sang repo kế. Mỗi lần một máy.
7. Có bản sao lưu ĐẠT trong ngày trước khi bắt đầu.

## 1. Thứ tự máy

| Máy | Trạng thái |
| --- | --- |
| Laptop LM | Đã đúng bố cục (45 repo, 23/12/2026) |
| Máy chính DELL | 24/12/2026: đã dời 39/44 repo, 0 lỗi. Còn 4 repo chờ phiên đang chạy đóng và `tsumind-standards` dời cuối |
| `TSUMIND-DEV` | Sau khi máy chính nghiệm thu xong |

## 2. Các bước trên một máy

| Bước | Việc | Cổng |
| --- | --- | --- |
| **M1** Kế hoạch | `projects-move.py --kiem-github`; sửa mọi remote cũ mà lệnh báo; liệt kê nơi trỏ đường dẫn cũ (script, systemd, hook, sao lưu, AKB, runner) | **G1**: chủ dự án duyệt bảng |
| **M2** Dọn việc dở | Repo đang có phiên: phiếu tới phiên đó, chờ báo sẵn sàng. Repo không có phiên: phiên điều phối rà tệp chưa theo dõi và commit chưa đẩy | 0 tệp đang sửa |
| **M3** Thí điểm | `tsusync` (đã ngừng), rồi `tsumind-infra` | Mục 4 đạt cho cả hai |
| **M4** Theo lô 3-5 repo | Thư viện, kênh phân phối, website → trò chơi → app → bộ quy ước → owner ngoài TsuMIND | Mục 4 đạt cho từng repo |
| **M5** Sửa nơi trỏ cứng | Script, timer, đường dẫn sao lưu, hook (chủ dự án áp phần hook), AKB, tài liệu; tạo tệp tầng L1, L1b theo mẫu | Chạy đúng khi tạm không có symlink |
| **M6** Khoá | Sau 30 ngày: gỡ symlink không còn ai trỏ, dọn thư mục vỏ rỗng | `projects-inventory.sh --tom-tat` thoát 0 |

Bộ quy ước dời gần cuối vì hook và công cụ của máy trỏ vào đó; dời từ một phiên mở ở `~`, không phải từ trong repo.

## 3. Dời một repo

```bash
python3 -I scripts/projects-move.py --kiem-github --doi ~/projects/<cũ>          # chạy thử, in từng bước và lý do bị chặn
python3 -I scripts/projects-move.py --kiem-github --doi ~/projects/<cũ> --ghi    # dời thật
```

Công cụ làm: đổi tên thư mục (cùng phân vùng, không chép), dời worktree phụ sang `~/worktrees/<owner>/<repo>/`, nối lại worktree, dời thư mục phiên và bộ nhớ Claude Code, để
symlink ở đường dẫn cũ, so HEAD và trạng thái trước/sau, ghi nhật ký. Lỗi giữa chừng thì tự hoàn tác.

Công cụ **không** làm, phải xử lý tay:

- Phiên Claude của thư mục con: in ra dòng `xem tay`.
- Bộ đệm build chứa đường dẫn tuyệt đối: `cargo clean`, `flutter clean`, tạo lại `.venv`.
- `node_modules` là symlink tuyệt đối tới repo khác: còn chạy nhờ symlink cũ, phải tạo lại trước bước M6.
- Worktree phụ có submodule: công cụ chặn. Đẩy hết, `git worktree remove`, dời, rồi tạo lại.
- Runner CI tự chạy, dịch vụ systemd, tệp `.code-workspace`.

## 4. Nghiệm thu một repo

1. `git status`, `git fetch`, `git worktree list` ở đường dẫn mới đều chạy; số nhánh và HEAD như cũ.
2. Build và test của repo cho kết quả như trước khi dời.
3. Mở phiên Claude Code ở thư mục mới: thấy lịch sử và bộ nhớ cũ.
4. `projects-inventory.sh` ghi `dung` cho repo.

## 5. Hoàn tác

`python3 -I scripts/projects-move.py --hoan-tac ~/.local/state/tsumind/migration/doi-<giờ>-<repo>.json`. Sau khi đã sửa nơi trỏ cứng (M5) thì phải sửa ngược cả các nơi đó.

## 6. Rủi ro

| Rủi ro | Giảm thiểu |
| --- | --- |
| Script, timer, sao lưu trỏ đường cũ | Symlink 30 ngày; bước M5 liệt kê và sửa hết |
| Sao lưu đi qua symlink nên chép thiếu | Phạm vi sao lưu là cả `~/projects`; thêm `~/worktrees` trước khi dời; chạy một lượt sao lưu và so số tệp sau lô đầu |
| Mất lịch sử, bộ nhớ Claude Code | Công cụ dời kèm; nhật ký cho phép hoàn tác |
| Phiên song song đang sửa repo | Ràng buộc 2; công cụ chặn khi có tiến trình mở |
| Hai máy lệch bố cục trong lúc dời | Phiếu ghi `<owner>/<repo>`, không ghi đường dẫn của một máy |
| Lộ dự án riêng tư | Bản đồ chỉ ở máy; tài liệu công khai chỉ nêu ví dụ TsuMIND |

## 7. Sẵn sàng bàn giao/chuyển nhượng (`transfer_ready: true`)

Chỉ đặt `true` khi đủ: `LICENSE` + `THIRD_PARTY_NOTICES` + SBOM (CycloneDX) sinh được; gitleaks sạch toàn lịch sử (khoá từng lộ đã xoay,
`SECURITY_BASELINE.md` 9.2); clone mới build được theo README trên máy sạch/CI, không phụ thuộc `../` hay đường dẫn máy; `docs/handover/`
có kiến trúc, runbook phát hành/khôi phục, danh mục tài khoản/tên miền/kho phân phối cần chuyển (không mật khẩu), danh sách TÊN biến
môi trường; gói xuất loại `settings.local.json`, `CLAUDE.local.md`, lịch sử phiên, `.env*`; có checksum + chữ ký.
Vấn đề pháp lý khi chuyển nhượng (quyền sở hữu, mã có công cụ hỗ trợ) ⇒ chủ dự án hỏi tư vấn pháp lý; tài liệu công khai giữ quy tắc
"sản phẩm đứng tên chủ dự án" (`AGENT_PROTOCOL.md` 6.1).
