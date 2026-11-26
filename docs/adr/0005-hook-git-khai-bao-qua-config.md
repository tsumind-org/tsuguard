# ADR-0005: Cổng Git cài bằng `[hook "tsuguard"]` trong config toàn cục (Git ≥ 2.54), không đụng `core.hooksPath`

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 26/11/2026
- **Người quyết định**: chủ dự án (uỷ quyền chọn phương án cho agent, 26/11/2026)
- **Liên quan**: `docs/PLAN.md` Phase P0b (P0-3), P2 (S1 cổng Git, gỡ cài đặt đúng từng byte); `AGENTS.md` B.5;
  `spikes/p0-3-git-hooks/`

## 1. Bối cảnh

Tsu Guard phải chặn secret ở pre-commit/pre-push trên **mọi** repo của người dùng mà không phá công cụ hook sẵn có.
husky đặt `core.hooksPath=.husky/_` theo từng repo, lefthook ghi vào `.git/hooks`. Nếu đặt `core.hooksPath` toàn cục thì
hook của các repo không có husky sẽ tắt, và repo có husky sẽ đè lên Tsu Guard. Git 2.54 thêm hook khai báo qua config:
`[hook "<tên>"] event = ...; command = ...`. Hook kiểu này chạy theo thứ tự đọc config, còn hook trong hookdir **chạy
sau cùng**.

## 2. Phép thử (`spikes/p0-3-git-hooks/run.sh`)

Mỗi lần chạy dựng repo mới với husky 9.1.7 hoặc lefthook 2.2.4 thật (npm), khai báo Tsu Guard giả trong một tệp config
toàn cục **tạm** (`GIT_CONFIG_GLOBAL`, không đụng `~/.gitconfig`), remote là repo bare cục bộ (không mạng).

| # | Kịch bản | Git for Windows 2.56.1 + husky | Linux Git 2.56.1 + husky | Linux Git 2.56.1 + lefthook | Linux Git 2.53 + husky |
| --- | --- | --- | --- | --- | --- |
| 1 | Chỉ trình quản lý hook của repo | PASS | PASS | PASS | PASS |
| 2 | Tsu Guard (global) + hook repo cùng chạy, Tsu Guard trước | PASS | PASS | PASS | **FAIL: bị bỏ qua im lặng** |
| 3 | Tsu Guard trả mã 1 ⇒ commit bị chặn | PASS | PASS | PASS | FAIL |
| 4 | `--no-verify` bỏ qua mọi hook | PASS | PASS | PASS | PASS |
| 5 | `hook.tsuguard.enabled=false` (local) tắt riêng một repo | PASS | PASS | PASS | - |
| 7 | pre-push: Tsu Guard + hook repo | PASS | PASS | PASS | FAIL |
| 9 | Gỡ bằng `git config --global --remove-section hook.tsuguard` ⇒ tệp config **đúng từng byte** như trước | PASS | PASS | PASS | - |
| 10 | Sau gỡ chỉ còn hook repo | PASS | PASS | PASS | - |
| | **Tổng** | **9/9** | **9/9** | **9/9** | 6/9 |

Thời gian trung bình mỗi commit (hook Tsu Guard rỗng, chỉ đo chi phí khởi chạy): Linux 95 → 99 ms (husky), 185 → 186 ms
(lefthook); Git for Windows gọi từ WSL 2 392 → 2 525 ms (+133 ms, phần lớn là `sh` của Git for Windows và interop).
`git hook list --show-scope pre-commit` in `global tsuguard` rồi `hook from hookdir`, giúp tự kiểm sau khi cài.

Ghi nhận thêm: khi Tsu Guard chặn (mã 1), Git **vẫn chạy** hook hookdir (husky/lefthook) rồi mới huỷ commit.

## 3. Các phương án đã cân nhắc

| Phương án | Ưu | Nhược | Chi phí |
| --- | --- | --- | --- |
| A. `[hook "tsuguard"]` trong config toàn cục | Sống chung husky/lefthook (9/9); gỡ đúng từng byte; tắt theo repo bằng `enabled=false` | Cần Git ≥ 2.54; Git cũ bỏ qua **im lặng** | 0 |
| B. `core.hooksPath` toàn cục trỏ vào thư mục của Tsu Guard, chuỗi gọi tiếp hook repo | Chạy trên Git cũ | Bị `core.hooksPath` local của husky đè; tắt hook của mọi repo không có husky nếu chuỗi lỗi; AGENTS.md B.5 cấm | 0 |
| C. Ghi vào `.git/hooks` từng repo | Chạy mọi phiên bản | Đè hook có sẵn/lefthook; phải quét mọi repo; gỡ khó | 0 |

## 4. Quyết định

Chọn **A**:

1. `tsuguard install` chỉ thêm khối `[hook "tsuguard"]` (event `pre-commit` + `pre-push`, command đường dẫn tuyệt đối tới
   `tsuguard hook-run`) vào config **toàn cục** của từng Git: Git trong WSL dùng `~/.gitconfig`, Git for Windows dùng
   `%USERPROFILE%\.gitconfig`, đây là hai lần cài riêng. Trước khi sửa thì sao lưu tệp + sha256 vào nhật ký cài đặt.
2. **Kiểm phiên bản** trước khi cài: Git < 2.54 ⇒ không cài, báo rõ "cổng Git chưa bảo vệ" + hướng dẫn nâng Git. Không
   rơi về phương án B. Sau khi cài, **tự kiểm** bằng `git hook list pre-commit` (phải thấy `tsuguard`), vì Git cũ không báo lỗi.
3. Gỡ: `git config --global --remove-section hook.tsuguard`, so sha256 với bản sao lưu; lệch thì báo và giữ bản sao lưu,
   không ghi đè thay đổi của người dùng.
4. Lối vượt: `--no-verify` (chuẩn Git), tắt từng repo bằng `hook.tsuguard.enabled=false`. S8/`tsuguard posture` liệt kê
   các repo đang tắt để không bị tắt lén.

## 5. Hệ quả

**Tích cực:** không đụng `core.hooksPath`, husky trong `tsudev` vẫn chạy (đúng tiêu chí P2); gỡ sạch.

**Tiêu cực:**
- WSL đang có Git **2.53** ⇒ cần nâng (PPA git-core hoặc bản đóng gói của distro) trước P2. Spike dùng Git 2.56.1 tự
  build trong thư mục tạm (sha256 khớp `sha256sums.asc` của kernel.org).
- Hook repo vẫn chạy khi Tsu Guard đã chặn: tốn thời gian nhưng không gây hại.
- Một tiến trình cục bộ có quyền ghi `.git/config` có thể đặt `enabled=false`. Đây là rủi ro chấp nhận được (kẻ có quyền
  đó đã sửa được mọi thứ); việc liệt kê ở điểm 4 giúp phát hiện.

## 6. Đường lùi

Nếu một bản Git sau đổi ngữ nghĩa `[hook]`: ghim phiên bản tối thiểu đã kiểm, và chạy lại `run.sh` trong CI cho mỗi
bản Git mới (ma trận Linux/Windows sau P-1).
