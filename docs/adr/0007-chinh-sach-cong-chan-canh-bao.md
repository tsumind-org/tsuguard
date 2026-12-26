# ADR-0007: Chính sách chặn/cảnh báo của các cổng (S1 Git, S2 Claude Code)

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 27/11/2026
- **Người quyết định**: chủ dự án (PLAN mục 8.2 ngày 26/11/2026; remote không rõ + prompt chặn ngày 27/11/2026)
- **Liên quan**: `docs/PLAN.md` Phase P2, mục 2 (fail-open), mục 8.2; ADR-0005; `crates/tsuguard-core/src/policy.rs`,
  `crates/tsuguard-core/src/config.rs`, `crates/tsuguard-core/src/scan/signals.rs`

## 1. Bối cảnh

P1 chấm *mức nghiêm trọng* cho mỗi phát hiện. P2 cần biến mức đó thành *hành động* ở từng cổng: commit, push (đích
public/private/cục bộ), lệnh Bash/tệp ghi/prompt của Claude Code. Yêu cầu của chủ dự án: chặn mức nghiêm trọng khi ra
đích công khai, còn lại chỉ cảnh báo; cấu hình đầy đủ (theo mức, luật, repo, đích); repo chỉ được siết; lối vượt từng
phát hiện có nhật ký; giải thích được vì sao chặn. Ràng buộc: chạy ngoại tuyến (Hạng C), không token (ADR-0002), lỗi nội
bộ không chặn người dùng (PLAN mục 2).

Phát hiện ở P1: `.tsuguard.toml`/`.gitleaksignore` nằm **trong** repo bị quét ⇒ repo độc có thể tự `[[allow]]`,
`scan.exclude`, `max_file_bytes = 0` để giấu secret khỏi cổng.

## 2. Các phương án đã cân nhắc

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| A. Bảng `cổng × mức → hành động` + ghi đè theo luật, ba lớp mặc định/người dùng/repo, repo chỉ siết | Đơn giản, giải thích được từng ô, repo độc không nới được | Phải khai báo remote private |
| B. Điểm rủi ro số + ngưỡng | Linh hoạt | Khó giải thích "vì sao chặn", khó cấu hình đúng |
| C. Tra `gh api` để biết repo public/private | Phân loại tự động | Cần mạng + token (trái Hạng C, ADR-0002); lỗi mạng ⇒ không quyết được |

## 3. Quyết định

Chọn **A**.

1. **Hành động** `off < warn < block`. **Cổng**: `pre_commit`, `push_public`, `push_private`, `push_local`,
   `claude_bash_egress` (lệnh Bash có dấu hiệu gửi ra ngoài), `claude_bash`, `claude_write`, `claude_prompt`; từ P5 (ADR-0009) thêm
   `shell` (S3, dòng lệnh gõ trong shell) và `publish` (S5, nội dung sắp phát hành); từ PT1 (ADR-0018) thêm `claude_output`
   (đầu ra công cụ đã vào ngữ cảnh agent).
2. **Mặc định** (mức `info` luôn `off`):

   | Cổng | critical | high | medium | low |
   | --- | --- | --- | --- | --- |
   | pre_commit | warn | warn | warn | warn |
   | push_public (gồm đích **không rõ**) | **block** | **block** | warn | warn |
   | push_private | **block** | warn | warn | warn |
   | push_local (đường dẫn, `file://`) | warn | warn | warn | warn |
   | claude_bash_egress | **block** | **block** | warn | warn |
   | claude_bash, claude_write | warn | warn | warn | warn |
   | claude_prompt | **block** | **block** | warn | warn |
   | claude_output (chỉ báo được, `block` có tác dụng như `warn`) | warn | warn | warn | off |
   | shell (S3; chỉ cảnh báo + giữ khỏi lịch sử, không chặn lệnh) | warn | warn | warn | warn |
   | publish (S5) | **block** | **block** | warn | warn |

3. **Phân loại đích** bằng `[[policy.destination]] pattern = "github.com/tsudev-org/*" visibility = "public|private|local"`
   trên URL đã chuẩn hoá (`host/owner/repo`, bỏ thông tin đăng nhập, cổng, `.git`). Remote không khớp mẫu nào ⇒
   **không rõ ⇒ xử như public** (chủ dự án chọn 27/11/2026: R1 bị chặn kể cả khi chưa khai báo gì). Remote là đường dẫn
   ⇒ cục bộ.
4. **Ba lớp**: mặc định ← người dùng (`~/.config/tsumind/tsuguard/config.toml`, `--config`: đặt tuỳ ý) ← repo (`.tsuguard.toml`:
   hành động hiệu lực = `max(người dùng, repo)`). Repo chỉ được khai báo remote là `public`. `scan.max_new_files` của repo
   chỉ được hạ.
5. **Chế độ nghiêm** ở cổng push ra đích public/không rõ: phát hiện mà chỉ cấu hình *repo* bỏ qua (`[[allow]]`,
   `scan.exclude`, `.gitleaksignore`) được trả riêng; nếu chính sách là `block` thì **vẫn chặn**; luôn in số phát hiện bị
   cấu hình repo bỏ qua. `max_file_bytes` của repo chỉ được nâng. Chỉ cấu hình người dùng nới được.
6. **Lối vượt** `TSUGUARD_ALLOW=<vân tay đầy đủ>[,...]`: hạ `block` ⇒ `warn` cho đúng vân tay đó, ghi
   `$TSUGUARD_HOME/bypass.jsonl` (thời điểm, cổng, repo, remote đã che thông tin đăng nhập, luật, vân tay; không giá trị).
   `--no-verify` của Git vẫn bỏ qua mọi hook (chuẩn Git, ADR-0005).
7. **Tín hiệu không phải secret** dùng chung bảng: thêm > `max_new_files` (mặc định 300) tệp, tên tệp chứa đường dẫn cá
   nhân ⇒ `medium` (R2); tệp thực thi/nhị phân mới, sửa `.husky`/`.github/workflows`/lefthook/pre-commit, thêm script
   `preinstall|install|postinstall` ⇒ `low`. Chỉ đọc siêu dữ liệu Git, không chạy gì trong repo.
8. Mọi quyết định kèm **lý do** (lớp nào, bảng nào, luật nào); `tsuguard policy explain` in ma trận hiệu lực.
9. Lỗi nội bộ, JSON hỏng, hết thời gian ⇒ **fail-open** (mã 0 + cảnh báo), đúng PLAN mục 2.

## 4. Hệ quả

**Tích cực:** R1 bị chặn ở pre-push kể cả khi chưa cấu hình; repo độc không tự nới; mỗi lần chặn đều giải thích được.

**Tiêu cực:**
- Push lên repo private chưa khai báo sẽ bị chặn với secret mức cao ⇒ người dùng phải khai báo mẫu private hoặc dùng
  `TSUGUARD_ALLOW`. Chấp nhận: thà phiền một lần còn hơn lộ.
- Chặn prompt chứa secret buộc gõ lại prompt (Claude Code không gửi prompt đó lên API) - đúng mục đích.
- Kẻ có quyền ghi `~/.config/tsumind/tsuguard/config.toml` nới được mọi thứ - cùng mức quyền đã sửa được gitconfig, chấp nhận
  (THREAT_MODEL).

## 5. Đường lùi

Nếu bảng quá thô: thêm cột theo `Kind` hoặc theo độ tin cậy mà không đổi định dạng TOML hiện có (thêm khoá mới).
Nếu cần phân loại tự động: lệnh tuỳ chọn ghi cache public/private từ `gh` (người dùng tự chạy, sau P-1) - không gọi mạng
trong hook.
