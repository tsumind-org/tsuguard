# ADR-0050: Agent tự rà và hoàn thiện cấu hình phát hành bằng công cụ khuôn cứng

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án đồng ý trực tiếp trong phiên điều phối trên laptop DELL ngày 24/12/2026
- **Ngày**: 24/12/2026
- **Nguyên văn**: "đồng ý cho agent dùng một công cụ giới hạn, chỉ để tạo mới hoặc siết chặt luật bảo vệ thẻ v* và Environment ký trên các repo còn
  khóa ký vẫn do tôi tự tạo (agent sẽ cung cấp script để tôi chạy mà không cần phải nhập/điền/thao tác thủ công)"
- **Sửa**: [ADR-0014](0014-uy-quyen-tu-duyet-gop-toan-phan-tren-may.md) mục 2.3 điểm 4 và [ADR-0022](0022-quyen-agent-toan-phan-co-rao-chan.md) mục 2.2 ("sửa Environment"),
  chỉ trong phạm vi mục 2.2 dưới đây
- **Nguồn**: phiếu `HD-0256` (tsuguard)

## 1. Bối cảnh

Cấu hình phát hành (ruleset thẻ, Environment ký, secret) nằm ngoài mã nên CI và rà PR không thấy, chỉ lộ ra lúc sắp phát hành. Chủ dự án phải tự dò từng
ô trong Settings. Đo 24/12/2026 trên sáu repo: ba kiểu cấu hình khác nhau, chỉ `tsuguard` đạt đủ bốn mục.

## 2. Quyết định

### 2.1. Rà bắt buộc

Repo có sản phẩm cài được thì agent của repo `MUST` chạy `scripts/cau-hinh-phat-hanh.py --kiem <owner/repo>` từ bản sao bộ quy ước trước khi báo "sẵn sàng
phát hành" và mỗi khi đồng bộ bản quy ước mới. Mục trượt thì tự sửa phần được phép; phần còn lại gom thành MỘT danh sách cho chủ dự án.

### 2.1.1. Mọi repo có thẻ `v*` (từ `v13.156.0`, phiếu HD-0277, chủ dự án đồng ý 25/12/2026)

Mọi repo Public của ba org ở mục 2.2 `MUST` có `release-tags` và `release-tags-admin-only` trước thẻ `v*` đầu tiên, kể cả repo không có sản phẩm cài được (thư viện,
bộ quy ước). Agent của repo tự tạo bằng `cau-hinh-phat-hanh.py --ghi --chi-the <owner/repo>`, không chờ chủ dự án.

- Repo Private ở gói Free không đặt được ruleset (ADR-0006): tạo ngay khi chuyển sang Public, trước thẻ kế tiếp.
- Trước khi tạo, kiểm workflow: thẻ phải do người hoặc agent đẩy bằng tài khoản quản trị. Workflow tạo thẻ bằng `GITHUB_TOKEN` sẽ bị chặn, sửa workflow trước.
- `gh-ra-quet.sh --cong` báo vi phạm khi repo có thẻ `v*` mà còn ai xoá, ghi đè được thẻ, hoặc ngoài quản trị còn ai tạo được thẻ.

### 2.2. Phạm vi agent được ghi

Chỉ qua `cau-hinh-phat-hanh.py --ghi`, chỉ repo của `tsumind-org`, `TsuGameLabs`, `TsuTmyLINK`:

1. Tạo hai ruleset thẻ `release-tags`, `release-tags-admin-only`; ruleset cùng tên đã có thì chỉ thêm luật, thêm phạm vi thẻ, bật lại, bỏ người vượt.
2. Tạo Environment ký khi CHƯA có: người duyệt là chủ dự án, chỉ thẻ `v*`, quản trị không vượt được bước duyệt. Lần tạo trước dở dang (đúng khuôn, chưa
   nhận thẻ nào) thì thêm nốt thẻ `v*`. Environment ký đã có được phép nhận nhánh `main` thay cho thẻ (repo ký theo lượt chạy trên `main`).

Environment tạo ra chỉ có `nguyentrangtinhsu` duyệt, nên `duyet-moi-truong.py` của agent sẽ trượt: chủ dự án tự bấm duyệt mỗi lượt ký. Để agent duyệt hộ
là trái ADR-0022 mục 2.2.1.

Vẫn cấm: ruleset nhánh, xoá hoặc nới bất cứ luật nào, sửa Environment đã có (công cụ chỉ báo chỗ lệch), ghi ruleset bằng `gh api` trần (hook vẫn chặn),
chạm khoá ký. Công cụ không nhận nội dung cấu hình từ người gọi. Bản cũ và nhật ký ở `~/.local/share/tsumind/ruleset-sao-luu/`.

### 2.3. Khoá ký

Chủ dự án tự tạo, một lần mỗi sản phẩm, bằng `scripts/tao-khoa-cap-nhat.sh`. Agent chuẩn bị Environment rồi đưa cả dòng lệnh đã điền đủ tham số. Script từ
chối khi agent chạy, khi Environment chưa đạt khuôn hoặc khi đã có khoá. Khoá riêng chỉ ở trong bộ nhớ, bản sao lưu mã hoá và secret của Environment.
Để không phải gõ cụm mật khẩu sao lưu, chủ dự án đưa tệp khoá công khai `age` (`--nguoi-nhan`); khoá mở bản sao lưu do chủ dự án giữ ngoài máy agent.

Dấu hiệu "agent đang chạy" trong script chỉ chống nhầm, không phải ranh giới bảo mật. Ranh giới là quy tắc của ADR này và người duyệt Environment;
người duyệt cũng có giới hạn, vì tài khoản `nguyentrangtinhsu` có đăng nhập `gh` trên máy agent (ADR-0005).

## 3. Hệ quả

- (+) Repo mới đi từ "chưa có gì" tới "chỉ còn khoá ký" mà không mở Settings.
- (-) Agent có thêm một đường ghi cấu hình bảo vệ. Giới hạn bằng khuôn cứng, chỉ siết, có nhật ký và bản cũ để đảo lại.
- Environment cũ lệch khuôn vẫn cần chủ dự án sửa tay: sửa bằng API là ghi đè cả danh sách người duyệt.

## 4. Phương án đã loại

- **Mở hook cho `gh api` ghi ruleset**: không phân biệt được siết với nới.
- **Agent sinh khoá ký**: máy agent bị chiếm thì ký được bản cập nhật giả cho mọi người dùng.
- **`VT_API_KEY` dùng chung**: làm riêng sau khi chủ dự án cất khoá vào `tsu-kv`.
