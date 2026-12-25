# ADR-0011: Bắt buộc 1 người duyệt trên nhánh mặc định của MỌI repo; bảo mật chi phí 0

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án chốt 03/12/2026 (trả lời phiếu `20261203-RQ1` mục 5: "BẬT bắt buộc người duyệt trên `main`
  mọi repo, mọi lập trình viên/agent tuân thủ tuyệt đối, bảo mật tối đa"; "KHÔNG mua GitHub Secret Protection - toàn hệ chi phí 0 đồng")
- **Ngày**: 03/12/2026
- **Người quyết định**: chủ dự án; phiên điều phối soạn ruleset mẫu và lộ trình
- **Thay thế một phần**: ADR-0002 mục 1 + mục 3 "Theo dõi" (giả định ruleset 0 lượt duyệt ⇒ agent tự gộp không cần Approve) và ADR-0004
  mục 2.3 (Dependabot vá/minor tự gộp thẳng). Phần còn lại của ADR-0002/0004/0005 GIỮ NGUYÊN.
- **Liên quan**: `SECURITY_BASELINE.md` mục 4.2, 4.5, 11, 12.5; `AGENT_PROTOCOL.md` 6.3; `scripts/gh-ra-quet.sh`; phiếu `20261203-RQ1`

## 1. Bối cảnh

Đo 03/12/2026: ruleset `main` các repo `tsumind-org` đòi PR nhưng `required_approving_review_count = 0`; tài khoản agent tự gộp PR của
chính nó (ADR-0002). Scorecard báo Code-Review và Branch-Protection mức cao ở mọi repo. Một tài khoản bị chiếm (hoặc một phiên agent bị
chèn lệnh) là đủ đưa mã vào `main`. Ruleset bộ quy ước còn `bypass_actors: DeployKey (always)` dù repo không có deploy key nào.

Máy agent chỉ có MỘT tài khoản duyệt khác tác giả (`nguyentrangtinhsu`, vai trò `nguoi-duyet`, ADR-0005) ⇒ 2 người duyệt sẽ khoá mọi PR.

## 2. Quyết định

### 2.1. Ruleset mẫu cho nhánh mặc định (MUST, mọi repo hệ TsuMIND kể cả repo khách - chỉ phần repo)

| Tham số | Giá trị |
| --- | --- |
| `conditions.ref_name.include` | `["~DEFAULT_BRANCH"]` |
| `enforcement` | `active` |
| `bypass_actors` | `[]` - kể cả admin, DeployKey, app; ngoại lệ duy nhất ở mục 2.8 |
| luật | `deletion`, `non_fast_forward`, `pull_request`, check bắt buộc (`required_status_checks` trong ruleset HOẶC branch protection cổ điển) |
| `required_approving_review_count` | `1` |
| `dismiss_stale_reviews_on_push` | `true` - push mới xoá duyệt cũ |
| `require_last_push_approval` | `true` - người duyệt khác người push cuối |
| `required_review_thread_resolution` | `true` |
| `require_code_owner_review` | giữ giá trị repo đang có (không hạ) |
| `allowed_merge_methods` | giữ theo repo; repo chỉ cho squash ⇒ `["squash"]` |

Branch protection cổ điển (nếu repo còn dùng) `required_approving_review_count` cũng `1`, `enforce_admins: true`. Luật nào chặt hơn thắng.

### 2.2. Ai duyệt

1. PR tác giả vai trò `agent` (`tsumind-tsudev`): tài khoản `nguoi-duyet` Approve trong ĐÚNG rào chắn ADR-0005 mục 2.2 (check xanh, đọc
   toàn diff, `kiem-tai-khoan-may.sh` OK, `--tep-nhay-cam` thoát 0). Sau đó tài khoản agent gộp (ADR-0002 mục 2.6 giữ nguyên).
2. PR chạm tệp nhạy cảm (ADR-0005 mục 2.3: workflow, cổng, CODEOWNERS/ruleset, bản quyền, phát hành/ký/updater/deploy, kênh ủng hộ) hoặc
   làm yếu bảo mật: chủ dự án tự duyệt trên web/GitHub Mobile.
3. PR Dependabot (thay ADR-0004 mục 2.3): bản vá/minor đủ rào chắn ADR-0004 ⇒ agent **gom vào MỘT PR của máy** (`git cherry-pick -x` từng
   commit bot, chạy một vòng CI), PR đó đi luồng (1); PR bot đóng kèm liên kết. MAJOR ⇒ PR nâng cấp riêng (luồng 1 hoặc 2).
4. PR tài khoản ngoài máy (người ngoài, bot khác): giữ ADR-0002 mục 2.5 - thống kê, báo chủ dự án, không Approve.
5. **Bổ sung 03/12/2026 (phiếu HD3, chủ dự án ủy quyền)**: "tài khoản trên máy" và "PR của máy" đo bằng `kiem-tai-khoan-may.sh` +
   `--pr <n>` (tác giả PR vai trò `agent`, mọi commit có tác giả + committer là tài khoản trên máy). Luồng 1 là ủy quyền thường trực:
   agent tự làm trọn PR → CI → Approve → gộp → deploy, không hỏi lại. Luồng 4 báo chủ dự án **NGAY** (không đợi cuối phiên) kèm gợi ý
   theo mẫu `AGENT_PROTOCOL.md` 6.3.1 điểm 5. Điểm 2 (tệp nhạy cảm do chủ dự án duyệt) GIỮ NGUYÊN - phương án A của phiếu HD3.

### 2.3. Cấm (giữ nguyên + bổ sung)

- `gh pr merge --admin`, thêm bypass actor, hạ `required_approving_review_count` về 0, tắt `require_last_push_approval` hay
  `dismiss_stale_reviews_on_push` - kể cả tạm thời để gỡ nghẽn. Nghẽn ⇒ báo chủ dự án.
- Approve bằng tài khoản tác giả, tài khoản `cam`/`ngoai-pham-vi` (giữ tên `tsudev-tsudev`), hay `nguoi-duyet` ngoài rào chắn ADR-0005.
- Push vào nhánh PR bằng tài khoản `nguoi-duyet` (làm vô hiệu `require_last_push_approval`).

### 2.4. Điều kiện tiên quyết từng repo

- `nguoi-duyet` có quyền `write` trở lên trên repo (thành viên org/collaborator) - không thì lượt duyệt không được tính. Repo khách
  (`ubnd*`, `wedding-sumy`, tài khoản khác): chủ tài khoản đó quyết người duyệt; agent chỉ ghi đề xuất trong phiếu con.
- Repo có ruleset đang chặt hơn mẫu (ví dụ 2 người duyệt, code owner) ⇒ giữ nguyên, không hạ.

### 2.5. Lộ trình áp

1. **Thí điểm** `tsumind-org/tsumind-standards` ngay sau khi PR chứa ADR này được gộp: phiên điều phối áp ruleset mẫu bằng tài khoản admin
   (`GH_TOKEN=$(gh auth token --user tsumind-tsudev) gh api -X PUT repos/<r>/rulesets/<id> --input <json>`), gỡ bypass `DeployKey`,
   đo bằng `scripts/gh-ra-quet.sh` (dòng "Ruleset": số người duyệt 1, bypass 0).
2. **Từng repo** qua phiếu con `20261203-RQ1-<repo>` mục 6: agent repo kiểm điều kiện 2.4 và đường gộp PR đang mở, báo về; phiên điều phối
   áp ruleset (thao tác cấu hình là hướng siết, nên làm một lần cho cả hệ - agent repo con KHÔNG tự sửa ruleset), ghi
   `logs/RQ1_TRACKER.md`.
3. Repo chưa báo sau 48 giờ ⇒ phiên điều phối vẫn áp (quyết định của chủ dự án là bắt buộc), ghi lý do trong tracker.
4. **Sửa theo ADR-0014 2.3 điểm 4 (03/12/2026)**: ruleset thuộc nhóm DỪNG - hook `quyen-guard.py` chặn agent ghi ruleset. Ở điểm 1-3,
   "phiên điều phối áp" nghĩa là phiên điều phối soạn JSON (ảnh chụp trước + bản mới) và dòng `! GH_TOKEN=... gh api -X PUT ...`, chủ dự án
   chạy; phiên điều phối đối chiếu sau bằng `gh-ra-quet.sh` và ghi tracker.

### 2.6. Bảo mật chi phí 0 (MUST)

Toàn hệ mã nguồn mở, chi phí 0 đồng: KHÔNG mua GitHub Secret Protection / Code Security / Advanced Security hay gói trả phí khác cho bảo mật.
Tính năng trả phí được thay bằng công cụ miễn phí theo bảng `SECURITY_BASELINE.md` mục 11.1. `secret_scanning_non_provider_patterns` và
`secret_scanning_validity_checks` để `disabled` là trạng thái chấp nhận - không phải cảnh báo cần dọn.

### 2.7. Ngoại lệ 0 người duyệt (từ `v13.146.0`, phiếu XD-0092)

`tsumind-org/tsu2015` giữ 0 người duyệt như đang có. Căn cứ: phiếu XD-0092 ghi chủ dự án chọn mức này trong phiên tsu2015; ngày 24/12/2026 chủ dự án
uỷ quyền phiên bộ quy ước tự chọn phương án cho phiếu, phiên chọn giữ. Repo này vẫn `MUST` bắt buộc PR, check xanh, chặn force-push và xoá nhánh, 0 bypass.
Danh sách ngoại lệ là `MOT_NGUOI` trong `scripts/ruleset-mau.py`. Thêm repo cần quyết định của chủ dự án cho đúng repo đó. Mọi repo khác giữ mục 2.1 và 2.3.
Agent vẫn không tự ghi ruleset nhánh: chủ dự án chạy `ruleset-mau.py --ghi`. Ruleset thẻ `v*` theo ADR-0050 mục 2.1.1.

### 2.8. Khoá deploy của bot ở `scoop-bucket` (từ `v13.150.1`)

Chủ dự án duyệt ngày 24/12/2026, xác nhận lại ngày 25/12/2026: khoá deploy của bot excavator ở riêng `tsumind-org/scoop-bucket` được đẩy thẳng `main`. Điều kiện:

1. Repo có đúng **một** deploy key ghi được, tên bắt đầu bằng `tsumind-bot excavator`. GitHub áp bypass `DeployKey` cho mọi deploy key, nên thêm khoá ghi thứ hai là mất điều kiện;
   `ruleset-mau.py` khi đó báo lệch và gỡ bypass ở mọi ruleset nhánh của repo trong lần `--ghi`. Tên khoá không phải bằng chứng: ai có quyền admin repo vẫn đặt được khoá cùng tên.
2. Khoá riêng chỉ nằm ở environment `bot` (chỉ nhánh `main`), chỉ job đẩy dùng, job đó không chạy mã tải về và chỉ đổi phiên bản, mã băm theo hướng tăng (`docs/THREAT_MODEL.md` của repo đó).
3. Bypass của khoá bỏ qua cả check bắt buộc, không chỉ lượt duyệt; chặn ép đẩy và xoá nhánh vẫn áp cho khoá (ruleset riêng không có bypass).
4. Admin, app, vai trò khác vẫn không được bypass. PR của người và agent vẫn cần duyệt như mục 2.1.

Danh sách là `KHOA_BOT` trong `scripts/ruleset-mau.py`. Thêm repo cần quyết định của chủ dự án cho đúng repo đó.

## 3. Hệ quả

- Tốt: không tài khoản đơn lẻ nào đưa được mã vào `main`; Scorecard Code-Review/Branch-Protection được cải thiện; push mới sau khi duyệt
  bắt duyệt lại (chặn chèn commit sau duyệt).
- Giá: mỗi PR agent thêm một lượt Approve (máy móc, theo rào chắn ADR-0005); PR tệp nhạy cảm chờ chủ dự án như trước; Dependabot không còn
  tự gộp thẳng mà đi qua PR gom của máy.
- **Rủi ro chấp nhận**: tài khoản agent và `nguoi-duyet` cùng ở một máy ⇒ máy bị chiếm vẫn đủ hai chữ ký cho tệp thường. Giảm bằng rào
  chắn ADR-0005 (tệp nhạy cảm cần người thật), `kiem-tai-khoan-may.sh`, check bắt buộc (gitleaks, CodeQL), nhật ký STATE. Ghi vào
  `docs/THREAT_MODEL.md` mục rủi ro chấp nhận của repo có tệp đó.
- Đảo lại chỉ bằng ADR mới do chủ dự án duyệt.
