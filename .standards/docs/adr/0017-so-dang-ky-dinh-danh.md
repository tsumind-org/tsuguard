# ADR-0017: Sổ đăng ký định danh - mã phiếu cấp phát toàn hệ và mọi không gian tên

- **Trạng thái**: Chấp nhận (03/12/2026)
- **Người quyết định**: chủ dự án (khuôn mã, phạm vi, ủy quyền agent chọn cách xử lý phiếu cũ - 03/12/2026); phiên điều phối (chi tiết)
- **Bổ sung**: `NAMING_CONVENTION.md` v1.3.0 mục 19; `AGENT_PROTOCOL.md` mục 4.2 + 7.2; `KNOWLEDGE_BASE.md`; các mẫu phiếu;
  `scripts/tsu-phieu.py`, cổng 5k `scripts/check-phieu.sh`
- **Nguồn**: Phase ID1 (`docs/PLAN.md`); sự cố `HD7` (phiếu tsutmylink phải đổi sang `HD8` vì trùng)

## 1. Bối cảnh

Mã ngắn trong tên phiếu ("tiếp HD9", "phiếu LO1") là thứ các phiên dùng để gọi nhau, nhưng số do từng phiên tự đoán: không nơi cấp, không
cổng kiểm. Rà toàn `~/projects` ngày 03/12/2026 (48 repo git, script rà chỉ đọc; chạy lại bằng `tsu-phieu ra`):

| Không gian | Số lượng | Lệch / trùng | Ghi chú |
| --- | --- | --- | --- |
| Phiếu `logs/handover` | 1.718 tệp, 44 thư mục (đã gộp symlink) | 209 mã ngắn khác nhau; 35-49 mã dùng cho > 1 chủ đề (tuỳ cách gộp chủ đề) | `LO1` x3 cùng ngày 03/12 ở ba chủ đề; `KN1` x3; `XK1-3` mỗi repo tự đếm từ 1 (17 repo có phiếu XK); `TIEP` x5; `DP1`, `T3`; 508 phiếu `YYYYMMDD-NN` đếm theo repo/ngày |
| Phase (`docs/PLAN.md`) | 234 | 1 id trùng trong cùng PLAN (tsuguard `P-1`) | Phase thường mượn mã phiếu ("Phase HD9") nên kế thừa trùng của phiếu |
| ADR (`docs/adr/NNNN-*.md`, mọi nhánh local + remote) | 151 số | 0 số trùng giữa nhánh | Chưa trùng nhờ may: số do phiên tự lấy `ls | tail` trên nhánh đang đứng |
| Nhánh git (trừ `main`, `dependabot/`) | 2.496 | 566 lệch khuôn `<loại>/<mô-tả>` | Tiền tố lệch nhiều nhất: `phase-` 241, `perf` 35, `dot4` 34, `deps` 10, `rq1` 10, `sec` 9 |
| Tag | 511 | 156 không phải `v<SemVer>` | Gần hết là `deploy-YYYY.MM.DD.N` của repo triển khai |
| Tệp bí mật máy `~/.config/tsumind/*.env` | 24 | 5 tệp tầng 1 thiếu phần `<nhom-quyen>` | 6 tệp tầng 2 `<repo>-<nen-tang>.env` đúng ADR-0003; 4 tệp còn ở `~/.config/tsudev` (cũ) |
| Tệp được git theo dõi | 38.285 | 31 tên có khoảng trắng, 0 ngoài ASCII | 31 tệp là phông bản đồ vendor (`Noto Sans Italic/`) - ngoại lệ hợp lệ |

AKB không trùng vì ID có giờ phút + đuôi ngẫu nhiên. Kết luận: không gian **phiếu** là nơi trùng thật và gây sự cố; các không gian khác
cần khuôn + nơi cấp + cổng ghi thành văn trước khi trùng.

## 2. Quyết định

### 2.1. Khuôn mã phiếu: số tuần tự toàn hệ + cấp phát (chủ dự án chốt)

- Mã `<LOAI>-<NNNN>` (vd. `HD-0042`): số **không reset** theo ngày/repo, mỗi `LOAI` một dãy, tối thiểu 4 chữ số (vượt 9999 thì 5 chữ số).
- Mỗi máy một dãy số (từ `v13.154.0`, phiếu XD-0100): số chia 4 dư 1 là máy `vp`, dư 2 là `dell`, dư 3 là `lm`, dư 0 để dành. Công cụ lấy số nhỏ
  nhất lớn hơn mọi số đã thấy và thuộc dãy của máy, nên hai máy cấp cùng lúc không trùng dù không thấy sổ của nhau. Mã `PRJ-NNNN` theo cùng luật.
  Số vì thế có khoảng nhảy, không phải thiếu phiếu.
- Tệp: `logs/handover/YYYYMMDD_<MÃ>_<chu-de>.md` (gạch dưới giữa các phần; khuôn cũ dùng gạch nối `YYYYMMDD-<MÃ>` nên hai khuôn
  **không bao giờ** trùng nhau về cú pháp).
- Phiếu con gửi từng repo: `<LOAI>-<NNNN>.<repo>` (vd. `DP-0003.tsufiles`), cùng số với phiếu cha.
- Gọi nhau: "tiếp HD-0042", "phiếu KN-0007". Dòng đầu phiếu `- **Mã phiếu**: <MÃ>` PHẢI trùng mã trong tên tệp.
- Phase xử lý một phiếu dùng luôn mã phiếu làm id (`## Phase HD-0042 - ...`) - duy nhất toàn hệ không cần cấp thêm.

### 2.2. Danh mục LOAI (đóng - thêm LOAI mới bằng PR sửa ADR này + `tsu-phieu.py`)

| LOAI | Dùng cho |
| --- | --- |
| `BG` | Bàn giao giữa các phiên của cùng repo (thay khuôn `YYYYMMDD-NN`, mẫu `HANDOVER.md`) |
| `DP` | Điều phối: giao việc/quy ước mới cho nhiều repo (phiếu cha + phiếu con, vd. `TM7_PHIEU_REPO.md`) |
| `NM` | PR/deploy/push từ tài khoản ngoài máy (`AGENT_PROTOCOL.md` mục 6.3.1 điểm 5) |
| `HD`, `KN`, `LO`, `WEB`, `XD` | Phiếu trao đổi liên dự án (`AGENT_PROTOCOL.md` mục 7.2) |
| `RS` | Rà soát đặt trong `logs/handover` (vd. `RA_SOAT_DANG_NHAP.md`); phiếu rà soát đính PR (`SECURITY_REVIEW.md`) và `logs/trust/TRUST.md` không phải phiếu, không cần mã |
| `XK` | Xoay khoá/bí mật (`XOAY_KHOA.md`, `SECURITY_BASELINE.md` mục 12.3) |

### 2.3. Nơi cấp: `tsu-phieu` + sổ máy

- `tsu-phieu moi <LOAI> <chu-de> [--con r1,r2] [--tao]` cấp số dưới khoá tệp `flock` trên sổ máy
  `~/.local/share/tsumind/so-phieu.tsv` (quyền 600). Trước khi cấp, đối chiếu **sổ + tên tệp ở mọi `logs/handover` trong `~/projects` + mọi
  nhắc mã trong AKB** và lấy số lớn nhất + 1 - nên mất sổ cũng không cấp trùng, sổ dựng lại được.
- Sổ chỉ chứa siêu dữ liệu (loại bản ghi, mã, ngày, repo, đường dẫn, chủ đề, SHA, ghi chú) - không nội dung phiếu, không bí mật.
- Phiên không có sổ (máy khác, phiên đám mây): `tsu-phieu tam <LOAI>` ⇒ mã tạm `<LOAI>-T<4 ký tự Crockford base32 ngẫu nhiên>` (1/1.048.576
  khả năng trùng mỗi cặp, và cổng bắt trùng trong repo). Về máy agent: `tsu-phieu chinh-thuc <tệp>` cấp số chính, đổi tên tệp, sửa dòng mã,
  ghi bí danh tạm ⇒ chính. Cổng 5k báo LƯU Ý mọi mã tạm còn sót.
- Cài máy: `install -m 755 scripts/tsu-phieu.py ~/.local/bin/tsu-phieu`; repo con gọi `python3 -I .standards/scripts/tsu-phieu.py`.

### 2.4. Phiếu cũ (chủ dự án ủy quyền agent chọn - mục tiêu codebase sạch)

1. **Không đổi tên** phiếu cũ: commit, STATE, AKB, tin nhắn đang trỏ tới tên tệp - đổi tên làm gãy lịch sử.
2. Phiếu cũ còn `MỞ`/`ĐANG XỬ LÝ` mà mã ngắn trùng: `tsu-phieu bi-danh <MÃ-CŨ>@<YYYYMMDD> --repo . --sua <tệp>` cấp mã mới, ghi dòng
   "Mã mới (ADR-0017)" đầu phiếu, sổ ghi bí danh; từ đó gọi bằng mã mới. Phiếu cũ đã đóng trùng mã: để nguyên (không ai gọi nữa).
3. **Dọn**: phiếu trạng thái đóng hẳn (`HOÀN THÀNH`, `ĐÃ XỬ LÝ`, `ĐÓNG`, `KHÔNG LÀM`, `XONG` - không kèm "phần"/"chờ"), commit cuối
   > **30 ngày**, KHÔNG được nhắc bởi phiếu chưa đóng, 60 dòng đầu `logs/STATE.md` hay Phase `docs/PLAN.md` còn mục `- [ ]` ⇒ xoá khỏi cây.
   Phiên **của từng repo** tự dọn: `tsu-phieu don --kiem` (chạy thử, đọc danh sách) rồi `tsu-phieu don --xoa` + commit. Mỗi phiếu dọn ghi
   vào `logs/handover/DA-DON.tsv` (theo git) và sổ máy: mã, đường dẫn, SHA commit cuối còn tệp ⇒ đọc lại `git show <sha>:<đường dẫn>`;
   `tsu-phieu tra <mã>` in sẵn lệnh. Ngưỡng dưới 30 ngày bị công cụ từ chối.
4. Xoá khỏi cây **không** xoá khỏi lịch sử git: bí mật từng lộ trong phiếu vẫn coi là đã lộ, thu hồi theo `SECURITY_BASELINE.md` mục 9.2.
   Dọn phiếu không thay cho việc chuyển tri thức: bài học trong phiếu `KN`/`XD` phải đã nằm ở AKB/bộ quy ước trước khi phiếu đóng (mục 7.2
   điểm 5).

### 2.5. Bảo mật tên (repo public ⇒ tên phiếu là thông tin công khai)

Chủ đề chỉ `[a-z0-9]` nối bằng `-`, ≤ 60 ký tự, không ký tự điều khiển/`..`/`/`; không tên loại bí mật (`token`, `secret`, `password`,
`mat-khau`, `api-key`, `private-key`, `credential`, `cookie`, `seed`...), không chuỗi giống khoá/ngẫu nhiên (phần ≥ 20 ký tự, hex ≥ 12),
không địa chỉ IP, tên máy, tên người, khách hàng, dữ liệu cá nhân. Phiếu xoay khoá ghi nền tảng (`xoay-cloudflare`), không ghi tên biến
bí mật. Số tuần tự chỉ nói "đây là phiếu thứ N của loại này" - chấp nhận được; không mã hoá ngày giờ, repo nội bộ hay người gửi vào số.
`tsu-phieu` từ chối khi cấp; cổng 5k bắt lại ở repo nhận.

### 2.6. Các không gian định danh khác

Ghi thành bảng khuôn / nơi cấp / phạm vi duy nhất / cổng / bảo mật ở `NAMING_CONVENTION.md` mục 19: Phase, ADR (`tsu-phieu adr-so` tính số
trên MỌI nhánh, cổng bắt trùng số trong cây), nhánh git (thêm loại `perf`, `sec`; cổng LƯU Ý nhánh PR lệch khuôn), tag (`v<SemVer>` +
`deploy-YYYY.MM.DD.N`; tag không bao giờ dời/dùng lại), tệp + biến bí mật (ADR-0003), AKB, tên phiên agent, tệp/thư mục/mã nguồn (mục 6-8).

### 2.7. Hiệu lực

Phiếu đặt ngày **từ 04/12/2026** PHẢI theo khuôn mới (cổng 5k TRƯỢT nếu sai). Phiếu cũ hơn chỉ được kiểm trùng-còn-mở (LƯU Ý).

## 3. Phương án đã cân nhắc

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| **Số tuần tự toàn hệ + cấp phát (chọn)** | Ngắn, dễ đọc và gọi bằng lời; duy nhất toàn hệ; thứ tự thời gian nhìn ra ngay | Cần nơi cấp (sổ + khoá); phiên ngoài máy phải dùng mã tạm |
| Ngày + mã + đuôi ngẫu nhiên (kiểu AKB) | Không cần nơi cấp | Dài, khó gọi bằng lời ("tiếp 20261203-HD-7f2a"); không thấy thứ tự |
| Giữ mã ngắn, thêm cổng chống trùng | Ít thay đổi | Cổng chỉ thấy một repo; trùng xảy ra GIỮA các repo (sự cố HD7) |
| Đổi tên toàn bộ 1.718 phiếu cũ | Đồng nhất ngay | Gãy mọi liên kết lịch sử, commit, AKB, tin nhắn; rủi ro lớn, lợi ích nhỏ |
| Chuyển phiếu cũ sang kho riêng | Cây sạch | Mất bối cảnh cạnh mã; repo public lộ thêm một kho; trái quy tắc "AKB chỉ trỏ tới phiếu" |

## 4. Hệ quả

- Công cụ mới `scripts/tsu-phieu.py` (+ 48 ca test, gồm 12 tiến trình cấp đồng thời ⇒ 12 số liền khác nhau); cổng 5k qua vỏ
  `check-phieu.sh` (đồng bộ xuống repo con qua `sync-scripts.list`).
- Câu "KHÔNG chuyển `logs/handover` ra khỏi repo" (CLAUDE.md máy, `KNOWLEDGE_BASE.md`) nghĩa là không chuyển phiếu sang AKB; dọn phiếu
  đóng theo mục 2.4 là ngoại lệ có kiểm soát, ghi rõ ở `KNOWLEDGE_BASE.md`. Chủ dự án sửa câu tương ứng trong CLAUDE.md máy.
- Mẫu phiếu (`PHIEU_TRAO_DOI`, `HANDOVER`, `PHIEU_WEBSITE_CHINH`, `XOAY_KHOA`, `TM7_PHIEU_REPO`, `RA_SOAT_DANG_NHAP`) đổi dòng "Mã phiếu" sang khuôn mới.
- Sổ máy không sao lưu riêng: mất sổ chỉ mất bí danh + bản ghi dọn của máy (bản ghi dọn vẫn còn ở `DA-DON.tsv` của từng repo); số kế tiếp
  dựng lại từ đối chiếu đĩa.
- Rủi ro còn lại: hai máy agent cùng cấp offline - phòng bằng mã tạm; nếu vẫn trùng, cổng 5k ở repo nhận bắt được (trùng trong repo).
