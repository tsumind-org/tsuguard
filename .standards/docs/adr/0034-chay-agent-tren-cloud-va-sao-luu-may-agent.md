# ADR-0034: Chạy agent trên cloud có ranh giới; sao lưu máy agent theo 3-2-1

- **Trạng thái**: ĐÃ CHẤP NHẬN (10/12/2026)
- **Người quyết định**: chủ dự án (chạy agent trên cloud, gói Pro, ủy quyền chọn phương án sao lưu; duyệt phương án 10/12/2026)
- **Liên quan**: phiếu HD-0172, LO-0034, XK-0008; ADR-0003, ADR-0005, ADR-0006, ADR-0009, ADR-0011, ADR-0024, ADR-0031, ADR-0032;
  `SECURITY_BASELINE.md` mục 12.11-12.12; `AGENT_PROTOCOL.md` mục 7.3

## 1. Bối cảnh

Laptop của chủ dự án chạy nhiều phiên và build cùng lúc; chủ dự án muốn chuyển việc nặng lên phiên Claude Code cloud. Đo chỉ đọc
10/12/2026:

- Một phần bản sao nằm trên cùng ổ vật lý với dữ liệu gốc, nên không phải bản trên thiết bị khác.
- Đã có sao lưu restic chỉ-thêm sang thiết bị thứ hai, nhưng chưa có bản ở địa điểm khác; mã trên GitHub chỉ có bản của những repo
  đang clone.
- 37 repo trên GitHub, khoảng 1,65 GB.

Tài liệu chính thức (đọc 10/12/2026): VM 4 vCPU / 16 GB / 30 GB; không phí riêng, trừ hạn mức gói; mạng mặc định Limited; biến môi
trường ai dùng môi trường cũng đọc được, network secret thì không vào VM; `~/.claude` của máy không đi theo phiên; proxy GitHub chặn
đẩy thẻ, xoá nhánh, GraphQL và repo không gắn, nhưng **không giới hạn nhánh được đẩy**; commit mặc định kèm dòng `Co-Authored-By`.
Tài liệu không nói tác giả commit của phiên cloud thường là ai.

## 2. Phương án

| Phương án | Kết luận |
| --- | --- |
| A. Giữ mọi việc ở laptop | Không giải được tải máy |
| B. Cloud làm trọn (kể cả gộp, deploy), nối bằng `/web-setup` | Loại: gửi token quyền admin org lên claude.ai, trái tối thiểu quyền |
| C. **Cloud chỉ sửa mã và mở PR, nối bằng GitHub App theo repo; ký/deploy/gộp giữ nguyên chỗ cũ** | **CHỌN** |

Sao lưu: đề xuất ban đầu thêm một kho restic trên máy chính - loại, vì không thêm thiết bị nào; dùng kho trên thiết bị thứ hai đã có.

## 3. Quyết định

### 3.1. Phiên cloud

1. Được: sửa mã, tài liệu; test, lint, build Linux/web; mở PR từ nhánh `claude/*`.
2. Cấm: giữ token production hay khoá ký; deploy; gộp PR; tạo, đổi tên, xoá repo; đổi ruleset, secret, cấu hình repo.
3. Build và ký Windows, Android giữ nguyên nơi hiện tại của từng repo (CI tầng 0 theo ADR-0003 hoặc máy chủ dự án); phiên cloud
   không bao giờ ký.
4. Nối GitHub **chỉ** bằng Claude GitHub App, chọn từng repo, ủy quyền bằng tài khoản `tsumind-tsudev`. `MUST NOT` chạy
   `/web-setup`. Không ủy quyền bằng `nguyentrangtinhsu`: người đó là người duyệt, không tự duyệt được PR của chính mình.
5. Môi trường: mạng Limited; không bí mật trong biến môi trường; network secret chỉ khi có ADR riêng cho từng khoá.
6. Luật máy đi theo setup script (ghi `/root/.claude/CLAUDE.md`) và `.claude/settings.json` đã commit của repo
   (`"attribution": {"commit": "", "pr": "", "sessionUrl": false}`, kiểm bí mật). Quy tắc không `Co-Authored-By` AI
   (`AGENT_PROTOCOL.md` mục 6.1) giữ nguyên; setup script đặt danh tính git theo ADR-0032 mục 2.1.
7. Gói Pro: tối đa 2 phiên song song, mặc định Sonnet. Tăng chỉ khi có số đo hạn mức.

### 3.2. Điều kiện gắn một repo vào cloud (đủ cả, kiểm trước khi cài App)

1. Nhánh mặc định có ruleset **do máy chủ cưỡng chế**; JSON từ `gh api repos/<o>/<r>/rulesets` khớp đủ ADR-0011 mục 2.1, đặc biệt
   không có `bypass_actors` (tài khoản ủy quyền là quản trị org). Mọi nhánh kích hoạt phát hành/deploy (`gh-pages`, `release/*`, nhánh
   nguồn Pages) có cùng ruleset. Repo Private trên gói Free không có ruleset (ADR-0006) ⇒ **chưa gắn**; lớp bù của ADR-0006 là hook máy
   và quy trình, cả hai không có trên cloud.
2. Không đường nào để mã trên nhánh `claude/*` dùng quyền ghi. Giả định phiên cloud sửa được workflow và workflow đó tự khai được
   `permissions`:
   - không secret ghi cấp repo/org; secret ghi chỉ trong Environment giới hạn `main` (ADR-0003);
   - không workflow `pull_request_target`/`workflow_run` dùng secret hay token ghi trên mã của PR;
   - chính sách tin cậy OIDC ghim `environment:production` hoặc `ref:refs/heads/main`; mọi Environment có secret hay OIDC (kể cả
     `github-pages`) chỉ cho nhánh `main` triển khai, kiểm bằng `gh api repos/<o>/<r>/environments`;
   - Claude GitHub App không có quyền `workflows` (xem ở màn cài App, đo lại ở CL5 trước khi gắn repo thật). Có quyền đó thì `GITHUB_TOKEN`
     tự nâng quyền thay được tệp của Release đã có (`contents`) hoặc gọi `workflow_dispatch` trên `main` (`actions`): repo có updater
     **chưa gắn**; repo có workflow phát hành/deploy chỉ gắn khi `production` bắt buộc người duyệt và workflow không nhận input tùy ý;
   - bản xem trước (Cloudflare Pages, Vercel, Render) dựng từ nhánh `claude/*` không nhận biến bí mật, hoặc tắt preview cho nhánh đó;
   - repo có phát hành (thẻ/Release mà người dùng, updater hay bản đồng bộ tiêu thụ): thẻ chỉ do workflow trên `main` dưới
     `environment: production` tạo, bằng token của một GitHub App phát hành riêng; ruleset thẻ (`refs/tags/*`) chặn tạo, xoá, sửa và
     App đó là bên bỏ qua duy nhất (không cho vai trò quản trị hay `github-actions`). Máy agent và App cloud dùng chung tài khoản nên
     ruleset không phân biệt được hai bên. Repo chưa có đường này ⇒ **chưa gắn**;
   - tắt "Allow GitHub Actions to create and approve pull requests".
3. Repo có `AGENTS.md`/`CLAUDE.md` nêu lệnh cài, build, test và `.claude/settings.json` theo điểm 3.1.6.
4. Repo dùng runner tự host không bao giờ gắn cloud.

### 3.3. Gộp PR của cloud

- Vẫn qua `duyet-pr.py` (ADR-0005, ADR-0024). Không tự gộp trên cloud, không `claude-code-action` làm đường chính.
- `kiem-tai-khoan-may.sh --pr` có thể xếp PR cloud là "ngoài máy" nếu tác giả commit khác hai vai trò của máy. Đo ở phiên thử (CL5);
  **không nới luật này khi chưa đo**.
- Bài học từ phiên cloud ghi mục "Bài học" trong PR (kể cả PR đóng không gộp); phiên laptop đưa vào AKB.

### 3.4. Chi phí và runner

Không phát sinh chi phí ngoài gói Pro. Runner GitHub Actions tự host trên Windows của laptop chỉ lập khi kiểm kê (CL4) cho thấy repo
private vượt phút miễn phí, và đủ: không bao giờ gắn cho repo public; runner group riêng giới hạn repo; tài khoản Windows quyền
thường, không đọc được ổ chứa bản sao lưu hay khoá; chỉ job từ `main`/thẻ qua `environment: production`; không giữ token ngoài
Environment secret; tắt khi không dùng. Không lập runner khi XK-0008 còn mở. Gói Free không giới hạn được runner group theo workflow
thì chỉ gắn runner ở cấp repo.

### 3.5. Sao lưu máy agent (3-2-1)

| Lớp | Nơi | Nội dung | Tần suất |
| --- | --- | --- | --- |
| 1 | `~/sao-luu/github/<owner>/<repo>.git` (thư mục `700`) | mirror bare mọi repo mọi tài khoản + org, LFS, không prune | 6 giờ |
| 2 | restic chỉ-thêm trên máy thứ hai (HD-LM-01) | phạm vi hiện có + lớp 1 | hằng ngày |
| 3 | restic trên Cloudflare R2, bucket riêng có khoá chống xoá, token chỉ bucket đó (ADR-0031) | lớp 1 + metadata + tệp `.age` bí mật; không gửi cả `~/projects` | hằng ngày |
| tuần | lớp 1 | issues, PR, release, ruleset (JSON) + tệp release mới nhất của repo có updater | hằng tuần |

- Lớp 1 dùng token chỉ đọc (Contents, Metadata, Issues, Pull requests, Administration đọc cho ruleset), không dùng token quản trị.
  Không prune nhưng refspec mirror vẫn bị force-push phía GitHub ghi đè: chống việc này là nhờ bản chụp của lớp 2 và 3. Trong mirror đặt
  `gc.auto=0` hoặc `gc.pruneExpire=never`.
- Khoá chống xoá của lớp 3 đặt theo tiền tố `data/`, `index/`, `snapshots/`, `keys/`, giữ 90 ngày; **không** khoá `locks/` (restic phải
  tạo rồi xoá). Dung lượng khi chưa prune được phải còn trong 10 GB miễn phí.
- Thực thi lớp 1 (CL2, `13.81.0`): `scripts/sao-luu/sao-luu-github.sh` (cài thành `~/.local/bin/sao-luu-github` bằng `--cai-dat`, timer
  `tsumind-saoluu-github` 6 giờ + `tsumind-saoluu-github-meta` tuần, `--kiem` báo trượt > 26 giờ). Submodule trỏ repo ngoài hệ (vd.
  `flutter/flutter`) không được mirror: mirror chỉ giữ gitlink SHA.
- `sao-luu-tuan` ghi sang G: giữ nguyên nhưng **không tính** là bản trên thiết bị khác.
- Lớp 3 thay cho ổ USB rút rời mà chủ dự án chưa duyệt ngày 07/12; chỉ tập con nhỏ nên nằm trong hạn mức miễn phí. Bật R2 luôn đòi phương
  thức thanh toán, kể cả gói miễn phí: việc của chủ dự án; vượt hạn mức ⇒ dừng, hỏi chủ dự án.
- Diễn tập khôi phục hằng tháng: một repo ngẫu nhiên, đối chiếu mọi ref và SHA-256.

## 4. Hệ quả

- Tốt: việc nặng rời laptop; bí mật không lên cloud; mất tài khoản/org hay hỏng SSD vẫn còn mã.
- Giá phải trả: repo Private (12/37) chưa chạy cloud được; quy tắc phải chép theo repo; hạn mức Pro dùng chung nên song song ít.
- Rủi ro còn lại: phiên cloud đẩy được vào nhánh không bảo vệ của repo đã gắn; REST trong giới hạn quyền App không bị proxy chặn
  (điều cấm ở `AGENT_PROTOCOL.md` 7.3 là quy tắc, đo quyền thật ở CL5); bản xem trước Pages/Vercel dựng từ nhánh `claude/*` có URL
  công khai; nếu App có quyền `workflows` thì `GITHUB_TOKEN` sửa được Release và gọi được workflow trên `main` ở repo đã gắn; nội dung
  repo gửi cho nhà cung cấp mô hình (như phiên local hiện nay).

## 5. Đường lùi

Gỡ repo khỏi Claude GitHub App (hoặc gỡ App) và xoá môi trường cloud: mọi việc về lại laptop, không phải đổi gì trong repo. Lớp sao
lưu độc lập với quyết định cloud.
