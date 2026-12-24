# ADR-0049: Bố cục `~/projects/<owner>/<repo>` cho mọi máy

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án chốt trực tiếp trong phiên máy chính ngày 24/12/2026. Việc dời thư mục thật vẫn qua cổng G1 (mục 4)
- **Ngày**: 24/12/2026
- **Thay thế**: [ADR-0010](0010-bo-cuc-projects-va-tang-dieu-huong-agent.md) mục 3.1, 3.2, 3.3, 3.4 và hàng L1b của mục 3.6 (thư mục theo owner GitHub, không theo org tự đặt)
- **Giữ nguyên của ADR-0010**: tệp `.tsu/project.json`, 5 tầng điều hướng agent, dữ liệu ngoài cây dự án theo XDG, nguyên tắc đảo ngược được
- **Liên quan**: [`PROJECTS_LAYOUT.md`](../PROJECTS_LAYOUT.md) (chuẩn), [`PROJECTS_MIGRATION.md`](../PROJECTS_MIGRATION.md) (kế hoạch dời), [ADR-0048](0048-lam-viec-tren-nhieu-may-va-kenh-phieu-thoi-gian-thuc.md), phiếu `HD-0254`

## 1. Bối cảnh

ADR-0010 chọn `~/projects/<org>/<kind>-<slug>` và loại phương án theo tên GitHub. Ba tuần sau, máy chính vẫn để phẳng, chưa theo bố cục đó.
Trong lúc đó laptop LM đã dựng 45 repo theo `<owner>/<repo>` mà không cần bản đồ tên. Hệ nay có ba máy, nên đường dẫn phải suy ra được ở máy nào cũng giống nhau.

| Tiêu chí | `<org>/<kind>-<slug>` (ADR-0010) | `<owner>/<repo>` (chọn) |
| --- | --- | --- |
| Biết đường dẫn từ remote | Không, cần bản đồ riêng từng máy | Có |
| Máy mới dựng lại | Chép bản đồ rồi mới clone | Clone thẳng |
| Ranh giới tài khoản, token | Theo org tự đặt | Trùng owner GitHub, đúng nơi cấp quyền |
| Số tên phải nhớ cho một dự án | Hai (thư mục và GitHub) | Một |
| Gom nhóm một chủ thể | Một thư mục | TsuMIND nằm ở ba owner: `tsumind-org`, `TsuGameLabs`, `TsuTmyLINK` |
| Tên GitHub chưa đẹp | Thư mục vẫn đẹp | Thư mục theo tên GitHub; muốn đổi thì đổi trên GitHub |

Hai điểm yếu cuối chấp nhận được: quy tắc chung của ba owner TsuMIND viết một nơi rồi trỏ tới (mục 2 điểm 6), và GitHub tự chuyển hướng tên cũ khi đổi tên repo.

## 2. Quyết định

1. `MUST`: mỗi repo nằm ở `~/projects/<owner>/<repo>`, trùng từng ký tự (kể cả hoa/thường) với `owner/repo` hiện hành trên GitHub. Áp cho mọi máy, mọi owner, mọi người và mọi agent.
2. `MUST`: định danh duy nhất của dự án trong phiếu, STATE, AKB, tin nhắn là `<owner>/<repo>`. Trong cùng hệ, viết tắt `<repo>` được khi không nhầm.
3. `MUST`: worktree ở `~/worktrees/<owner>/<repo>/<nhánh-rút-gọn>/`. `MUST NOT` đặt worktree, bản clone thứ hai, log hay tệp rời trong `~/projects`.
4. `MUST`: dự án nào cũng có remote trên GitHub trước khi có thư mục. Tạo, đổi tên, chuyển chủ, dời, xoá theo `PROJECTS_LAYOUT.md` mục 7.
5. Danh sách owner không đóng: owner mới trên GitHub thì có thư mục mới, không phải sửa ADR.
6. `~/projects/<owner>/AGENTS.md` giữ vai trò tầng L1b. Ba owner của TsuMIND dùng chung nội dung ở `~/projects/tsumind-org/AGENTS.md`.
7. `kind` thôi nằm trong tên thư mục, chuyển thành trường trong `.tsu/project.json` (khuôn `"v": 2`, bỏ `org` và `slug`).
8. Repo mới đặt tên theo `NAMING_CONVENTION.md` mục 6.1, không bắt buộc tiền tố `kind`.
9. Ngoại lệ: kho AKB ở `~/agent-kb` (công cụ `akb` trỏ cứng), kho gương sao lưu, thư mục làm việc của runner CI.

## 3. Hệ quả

- Công cụ `scripts/projects-inventory.sh` coi một repo là đúng khi đường dẫn trùng remote. `scripts/projects-move.py` lập kế hoạch và dời từng repo.
- `check-standards.sh` mục 5t báo `LƯU Ý` khi repo nằm sai chỗ trên máy. CI không bị ảnh hưởng.
- Bản đồ máy `projects-map.tsv` và mã `PRJ-NNNN` giữ để tra tên cũ, không còn quyết định đường dẫn. Phase CT2 (công cụ `tsu`) không còn là điều kiện để dời.
- Script, timer, đường dẫn sao lưu trỏ đường cũ chạy tiếp nhờ symlink 30 ngày; trong thời gian đó phải sửa hết.

## 4. Cổng dời

Quyết định này **chưa** cho phép dời thư mục. Mỗi máy cần chủ dự án duyệt bảng do `projects-move.py --kiem-github` in ra (cổng G1), dời từng repo khi không phiên nào đang mở nó.
Thứ tự: LM (đã đúng), máy chính, rồi `TSUMIND-DEV`.
