# ADR-0031: Token gốc trong kho - agent tự quản lý token và tài nguyên nền tảng

- **Trạng thái**: Chấp nhận (10/12/2026)
- **Người quyết định**: chủ dự án (ủy quyền trực tiếp trong phiên tsutramon và xác nhận ở phiên bộ quy ước, 10/12/2026); phiên bộ quy ước soạn
- **Nguồn**: phiếu HD-0114 (tsutramon)
- **Sửa**:
  - ADR-0003 mục 4.5: câu "agent không tự tạo/xoay token nền tảng".
  - ADR-0019 mục 2.2: nhóm C thu hẹp.
  - `SECURITY_BASELINE.md` mục 12.3 điểm 3 và mục 12.6 điểm 3.
  - `API_ACCESS.md` mục 0 điểm 1-2, bảng mục 2, mục 5; thêm mục 8.
  - `AGENT_PROTOCOL.md`: thêm mục 6.7.
- **Không thay**:
  - Zero Secret Exposure (12.1).
  - Khoá ký phát hành - nhóm D, chỉ chủ dự án (12.3 điểm 4).
  - Quyền/hook máy (12.9).
  - Tên repo/org bất khả xâm phạm.
  - ADR-0024 (4 rào chắn).
  - Nhóm hạ tầng nhạy (DNS, WAF, Access, ruleset): chỉ phiên điều phối (ADR-0003).

## 1. Bối cảnh

Website `tramon.tsumind.com` cần secret `CLOUDFLARE_API_TOKEN` cho CI. Theo ADR-0003 và ADR-0019, mỗi token như vậy là một bước 👤: chủ dự
án tạo trên dashboard, agent soạn phạm vi rồi chờ. Bước này lặp lại cho mỗi repo, mỗi lần xoay, dễ sai phạm vi và làm chậm việc xây dựng.

Chủ dự án (10/12/2026, ý nguyên văn rút gọn):

1. "Tôi ủy quyền cho phép bạn tự động tạo token mà không cần tôi phải thao tác (tôi sẽ tạo API token cần thiết để agent có quyền tự thực hiện)."
2. Bổ sung vào bộ quy ước "để mọi agent đều biết và sử dụng token để tự thực hiện tạo/sửa/xoá các token cần thiết (bao gồm việc khi token
   do agent có quyền thực hiện bị hết hạn thì thông báo cho tôi để tôi cập nhật/bổ sung thêm quyền và thời gian vào API token...)".
3. "Tôi cũng ủy quyền cho phép agent trên máy này có thể tự thực hiện tạo/sửa/xoá các nội dung trên mọi nền tảng/nhà cung cấp khác mà các
   dự án/project thuộc hệ sinh thái TsuMIND sử dụng (ví dụ như GitHub, Vercel, Render,...)."
4. Xác nhận ở phiên bộ quy ước: "cho phép mọi agent dùng token gốc trong kho để tự tạo/sửa/xoá token và tài nguyên trên mọi nền tảng của hệ
   TsuMIND (GitHub, Cloudflare, Vercel, Render...); token gốc hết hạn/thiếu quyền thì báo tôi."

Đã chạy thử thành công ở tsutramon:
- Token gốc Cloudflare có đúng một quyền `Account API Tokens: Edit`, lọc IP máy, hạn tới 09/01/2027.
- Agent dùng nó tạo token con `tsutramon-ci-pages` (chỉ `Pages Write`, hạn 90 ngày).
- Giá trị token con đi thẳng qua stdin vào `gh secret set --env production`, không chạm stdout hay tệp.
- Deploy CI xanh.

## 2. Quyết định

### 2.1. Token gốc

**Token gốc** là thông tin xác thực có quyền quản lý token, hoặc quản lý tài nguyên, của một nền tảng. Chủ dự án tạo nó trên web một lần cho
mỗi nền tảng.

1. **Cất CHỈ trong kho** (ADR-0007):
   - Bó `<nen-tang>-<tai-khoan>-tao-token` (vd. `cloudflare-tsumind-tao-token`), project `tsumind-ghi`.
   - `MUST NOT` chép ra `~/.config/tsumind/*.env`, đặt vào CI, Environment secret hay bất kỳ tệp nào.
   - Chỉ nạp vào tiến trình đúng một lệnh: `tsu-kv [--tai-khoan may-agent-ghi] chay <bo> -- <lệnh>`.
2. **Phạm vi hẹp nhất**:
   - Nền tảng có quyền "quản lý token" riêng: chỉ quyền đó, không gộp quyền nào khác. Cloudflare dùng Account API token với đúng
     `Account API Tokens: Edit`.
   - Nền tảng không có quyền riêng (GitHub, Vercel, Render...): chủ dự án chọn phạm vi nhỏ nhất đủ việc, theo bảng ở `API_ACCESS.md` mục 8.
3. **Hạn <= 30 ngày, lọc IP máy khi nền tảng hỗ trợ.** Token gốc tạo được token con có quyền bất kỳ trong phạm vi tài khoản, nên hạn ngắn
   là rào chắn chính. Nền tảng không đặt được hạn (Render API key): sổ hạn ghi hạn 30 ngày nhân tạo; tới hạn chủ dự án xoay (tạo mới, đặt
   trong kho, thu hồi cũ).
4. **Sổ hạn**: ghi `so-han.py them kho:<bo> ...` ngay khi chủ dự án báo đã tạo hoặc gia hạn. Phiên điều phối nhắc từ 3 ngày trước hạn, mỗi ngày một lần (sửa 24/12/2026, HD-0257).

### 2.2. Agent tự làm toàn phần

Có token gốc của một nền tảng thì mọi agent trên máy tự làm, không chờ chủ dự án:

- **Token con**: tạo, sửa phạm vi/hạn, xoay, thu hồi.
- **Tài nguyên** mà dự án TsuMIND dùng:
  - secret CI, biến môi trường, Environment;
  - dự án Pages/Workers, dự án Vercel/Render, webhook;
  - bucket/DB của dự án, cấu hình dịch vụ.
- **Phạm vi nền tảng**: mọi nền tảng của hệ (GitHub, Cloudflare, Vercel, Render, Supabase, Neon, Resend...).

ADR-0019 mục 2.2 đổi theo:
- Nền tảng đã có token gốc: token của nó chuyển từ nhóm C sang nhóm B.
- Nhóm C chỉ còn hai bước: tạo/gia hạn chính token gốc, và token của nền tảng chưa có token gốc.
- Nhóm D giữ nguyên.

### 2.3. Rào chắn (MUST)

1. **Zero Secret Exposure** (12.1):
   - Giá trị token con đi qua pipe/stdin thẳng vào nơi dùng: `gh secret set`, `wrangler secret put`, tệp `600`.
   - Không in, không tệp tạm. Chỉ in tên, id, quyền, hạn.
   - Tiến trình con không cần token gốc thì bỏ biến token gốc khỏi môi trường của nó.
2. **Token con hẹp và có hạn**:
   - Đặt tên `<repo>-<noi-dung>-<quyen>` (vd. `tsutramon-ci-pages`).
   - Phạm vi đúng việc cần, ghim tài khoản/tài nguyên.
   - Hạn theo 12.6: ghi production ở máy agent <= 30 ngày, CI và các loại còn lại <= 90 ngày.
3. **Không leo thang**:
   - `MUST NOT` tạo token con có quyền quản lý token (không tạo token gốc mới bằng token gốc).
   - `MUST NOT` tạo token con rộng hơn việc cần.
   - `MUST NOT` tạo token con cho nhóm hạ tầng nhạy (DNS, WAF, Access, ruleset, IAM) - trừ phiên điều phối.
4. **Kiểm trước khi ghi**:
   - Gọi `verify` token gốc.
   - Ghim `account_id`/org đúng giá trị khai trong repo.
   - Đã có token cùng tên thì dừng; muốn xoay thì xoay có chủ đích.
5. **Xoay có chủ đích** theo 12.3: tạo mới, cập nhật mọi nơi dùng, kiểm chứng, **thu hồi cũ**. Chưa thu hồi cũ là chưa xoay.
6. **Kiểm kê**:
   - Mỗi token con tạo ra có một dòng sổ hạn và một dòng STATE của repo dùng nó (tên, id, quyền, hạn, nơi dùng - không giá trị). Id token
     không phải bí mật và cần để thu hồi đúng token, nên được ghi ở STATE; sổ hạn chỉ là lịch nhắc nên không giữ id (12.6 điểm 4).
   - Phiên điều phối kiểm kê định kỳ: liệt kê token qua API, so với sổ hạn. Token không có trong sổ thì thu hồi.
7. **Thao tác không đảo ngược được**:
   - Xoá tài nguyên production (dự án, bucket, DB, tên miền, DNS đang phục vụ) chỉ khi task/Phase yêu cầu rõ, có sao lưu hoặc kế hoạch quay
     lui, và ghi STATE.
   - Rào chắn tuyệt đối giữ nguyên: không xoá/đổi tên/chuyển repo; không chạm tên repo/org bất khả xâm phạm; không `--admin`/force-push `main`;
     không chạm khoá ký/updater (nhóm D).
8. **Hook chặn thì không lách** (12.9).

### 2.4. Token gốc hết hạn hoặc thiếu quyền

**Dấu hiệu phát hiện**:
- `verify` báo hết hạn, hoặc nền tảng trả HTTP 401/403.
- Sổ hạn nhắc khi còn <= 3 ngày (chỉ ở phiên điều phối, `AGENT_PROTOCOL.md` mục 7.5).
- Việc cần quyền mà token gốc chưa có.

**Agent phải**:
1. **Báo ngay chủ dự án** đúng các ý:
   - nền tảng;
   - tên token gốc trên dashboard, bó trong kho;
   - quyền hoặc hạn cần thêm;
   - việc đang bị chặn.
2. Tạo phiếu `XD` ở repo bộ quy ước và ghi dòng 👤 vào STATE kèm mã phiếu.
3. Làm việc khác trong lúc chờ.

**Chủ dự án** cập nhật quyền/hạn trên dashboard, hoặc tạo mới rồi đặt giá trị trong kho bằng `tsu-kv dat-khoa`. Sau đó agent kiểm `verify`,
sửa sổ hạn và làm tiếp.

## 3. Hệ quả

- **Tốt**:
  - Bước 👤 lặp lại dồn về một việc: tạo/gia hạn token gốc theo nền tảng.
  - Token con nhất quán phạm vi/hạn, xoay nhanh trong phiên phát hiện.
  - Chủ dự án không phải thao tác dashboard cho từng repo.
- **Rủi ro**: token gốc rất mạnh, lộ nó là lộ quyền tạo token trong cả tài khoản. Giảm bằng 4 lớp:
  - chỉ ở kho, không bao giờ ra tệp/CI;
  - hạn <= 30 ngày;
  - lọc IP máy;
  - quyền chỉ quản lý token.

  Thấy nguy cơ lộ thì báo ngay và thu hồi theo 12.3 (chủ dự án thu hồi token gốc trên dashboard).
- **Đảo ngược**: chủ dự án thu hồi token gốc là mọi quyền tự quản lý dừng ngay. Token con vẫn chạy tới hạn, hoặc tới khi bị thu hồi.

## 4. Phương án đã cân nhắc

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| Token gốc trong kho, agent tự quản token con (chọn) | Bỏ bước 👤 lặp lại; phạm vi nhất quán; xoay nhanh | Token gốc mạnh ⇒ hạn ngắn, lọc IP, chỉ trong kho |
| Giữ ADR-0003/0019 (chủ dự án tạo từng token) | Ít quyền trên máy | Chậm, dễ sai phạm vi, thao tác lặp |
| Token quyền rộng (Global API Key, PAT classic) | Một token làm mọi việc | Lộ một khoá là mất cả hệ; không có hạn; trái 12.4 - loại |
