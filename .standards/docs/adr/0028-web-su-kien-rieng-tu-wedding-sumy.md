# ADR-0028: Loại "web sự kiện riêng tư có máy chủ" - wedding-sumy nhập hệ TsuMIND

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án 08/12/2026 (trong phiên wedding-sumy và phiên điều phối), phiếu `XD-0024` từ wedding-sumy,
  bộ quy ước `v13.54.0`. Thay quyết định TS-4 (24/08/2026, "`sumy-wedding` không thuộc hệ sinh thái").
- **Ngày**: 08/12/2026
- **Liên quan**: ADR-0003 (token theo tầng), ADR-0007 (kho bí mật), ADR-0008 (dữ liệu ở thiết bị), ADR-0009 (thứ tự nền tảng),
  ADR-0010 (vị trí repo), ADR-0011 (người duyệt `main`), ADR-0021 (chỉ tiếng Việt), `LEGAL_COMPLIANCE.md`, `SECURITY_BASELINE.md`.

## 1. Bối cảnh

`sumy-wedding` (thư mục `~/projects/wedding-sumy`) là website thiệp cưới chỉ dành cho khách được mời. Nó là web Next.js có máy chủ (Vercel
Hobby, Supabase Postgres, Upstash Redis, Resend, Turnstile), lưu xác nhận tham dự (RSVP), lời chúc và nhật ký truy cập (dữ liệu D2), có trang
quản trị cho cô dâu chú rể. Từ tháng 11/2026 repo phát triển liên tục và có phiên agent riêng, nên lý do của TS-4 ("thiệp một lần, đã ngủ")
không còn đúng. Ngày 08/12/2026 chủ dự án chốt: dự án thuộc hệ TsuMIND, giữ cấu trúc bảo mật hiện có, tên miền chính `sumy.tsumind.com`.
Chủ dự án nói rõ: **website không có tính năng đăng nhập**, chỉ dành cho khách được mời; website **riêng tư, bảo mật tối đa**.

ADR-0008 (dữ liệu chỉ ở thiết bị, cấm tài khoản và SDK có mạng) và ADR-0009 (website → Windows → Android) viết cho app, phần mềm, công cụ và
website giới thiệu sản phẩm. Một trang sự kiện nhận phản hồi của khách không thể chạy mà không có máy chủ. Khuôn E5 (ADR-0008 mục 2.3) cũng
không vừa, vì E5 đòi tính năng tắt mặc định và đích do người dùng nhập.

## 2. Quyết định

1. **Loại mới "web sự kiện riêng tư có máy chủ"**: web phục vụ một sự kiện cho nhóm người được mời, máy chủ lưu phản hồi của họ. Hiện chỉ có
   `sumy-wedding`. Mỗi repo muốn vào loại này `MUST` được chủ dự án duyệt riêng (ghi vào mục 4); agent không tự xếp repo vào đây.
2. **ADR-0008 không áp theo nguyên văn. Thay vào đó áp các điều kiện `MUST` sau:**
   - Không tài khoản, không đăng nhập cho khách, kể cả Google/Zalo/OAuth. Khách vào bằng mã thiệp hoặc đường dẫn mời và cookie thiết bị.
     Nếu đã có đăng nhập khách thì gỡ ở lần phát hành kế.
   - Trang quản trị không phải "tính năng đăng nhập" của sản phẩm. Nó chỉ dành cho chủ sự kiện và được bảo vệ mức cao nhất mà gói 0 đồng
     cho phép: khoá phần cứng hoặc mã một lần (TOTP), giới hạn tần suất, nhật ký kiểm toán. Không có đường đăng ký công khai.
   - Không telemetry, không phân tích sử dụng, không SDK báo lỗi hay quảng cáo của bên thứ ba. Báo lỗi chỉ ghi vào nhật ký trên máy chủ
     của chính dự án, kèm mã tham chiếu để khách đọc cho chủ sự kiện.
   - Chỉ thu dữ liệu tối thiểu cho sự kiện. Mỗi loại dữ liệu có hạn lưu (vd. lượt xem trang 7 ngày). Có trang chính sách quyền riêng tư
     và luồng yêu cầu xoá thông tin. Tuân thủ `LEGAL_COMPLIANCE.md` (Luật 91/2025, NĐ 356/2025).
   - Khai `network-egress.json` đủ mọi đích máy chủ gọi ra (cơ sở dữ liệu, bộ nhớ đệm, email, chống bot, tra IP, ảnh QR) kèm mục đích.
     Đích mới `MUST` cập nhật tệp này trong cùng PR. Khuôn (`v13.57.0`, phiếu XD-0026): `"kind": "event-web"`, `"adr"` trỏ tài liệu riêng của
     repo nhắc ADR-0028, đích khai ở `"server_egress"` (ADR-0008 mục 2.6 điểm 5, mẫu `templates/network-egress.event-web.json`).
   - Mọi bí mật chỉ ở máy chủ. Client không có bí mật. Khoá HMAC tách theo mục đích.
3. **Riêng tư tối đa** (`MUST`): repo GitHub để Private. Website trả `X-Robots-Tag: noindex, nofollow` và có `robots.txt` chặn toàn bộ.
   Không liệt kê ở `tsumind.com/apps`, không gửi phiếu `WEB`. Nhận diện TsuMIND chỉ có dòng chân trang "Thiết kế bởi TsuMIND" và metadata.
   Website không áp lớp nền thiết kế của hệ. Nội dung riêng của khách (tên, lời chúc, RSVP) chỉ người có mã thiệp hợp lệ hoặc quản trị
   mới xem được.
4. **ADR-0009 không áp**: chỉ có web, không dựng Windows/Android.
5. **Vị trí repo - ngoại lệ ADR-0010**: giữ `tsumind-tsudev/sumy-wedding` (tài khoản người dùng, Private), vì Vercel Hobby không deploy repo
   private của Organization. Chuyển vào `tsumind-org` thì phải trả Vercel Pro (trái chi phí 0 đồng) hoặc đổi hosting trước ngày cưới
   01/07/2027 (rủi ro cao). Vẫn áp đủ: đồng bộ `.standards/`, `AGENTS.md`/`PLAN.md`/`STATE.md`, ruleset nhánh `main` theo mẫu ADR-0011, PR +
   `duyet-pr.py`, cổng kiểm, Zero Secret Exposure, bật secret scanning + push protection + CodeQL. **Xét lại sau 01/07/2027**: chuyển vào org
   (đổi hosting) hoặc lưu trữ repo khi thôi phục vụ.
6. **Token** (ADR-0003/0007): token Vercel lấy qua `tsu-kv`. Khoá dịch vụ của tài khoản riêng của dự án (Supabase, Upstash, Resend,
   Turnstile) là tầng 2, có lý do ghi trong `AGENTS.md` của repo. Phiếu xoay khoá `XK-0004` giữ nguyên hiệu lực.
7. **ADR-0021**: trang đã thuần tiếng Việt, đạt.

## 3. Hệ quả

- Từ `v13.54.0`, wedding-sumy được đồng bộ `.standards/`. Cổng nào cứng theo loại "app/website sản phẩm" mà vướng (vd. nhận diện thương
  hiệu, `check-network-egress.sh` với đích máy chủ, ruleset check nền tảng) thì repo con mở phiếu `XD` về bộ quy ước. Không tự tắt cổng.
- TM7, UT1, ID1, RQ1 tracker ghi wedding-sumy là loại này. Mục "dự án khách" ở `SECURITY_BASELINE.md` 12.6 không còn nhắc wedding-sumy;
  token tầng 2 vẫn đúng theo điều kiện "nền tảng cô lập được theo tài nguyên".
- Đổi miền mang theo trạng thái (redirect 301 trong app kèm vé ký dùng một lần cho cookie thiết bị) là ứng viên runbook TM10 (phiếu `KN-0033` mục 14).

## 4. Repo thuộc loại này

| Repo | `product` trong `network-egress.json` | Chủ dự án duyệt | Xét lại |
| --- | --- | --- | --- |
| `tsumind-tsudev/sumy-wedding` | `wedding-sumy` | 08/12/2026 | sau 01/07/2027 |

Cổng `check-network-egress.sh` chỉ nhận `"kind": "event-web"` khi `product` có ở cột 2 bảng này (đọc từ bộ quy ước, `v13.57.0`). Thêm dòng
`MUST` có chủ dự án duyệt. Mục này chỉ có đúng một bảng. Cổng không biết repo đang chạy là repo nào, nên người rà PR đổi `network-egress.json` sang
`event-web` `MUST` đối chiếu repo đó với cột 1.

## 5. Phương án đã loại

- **Ngoại lệ E5 trong repo**: phải nới khuôn E5 (tắt mặc định, đích do người dùng nhập) cho một trường hợp không vừa khuôn. Làm vậy sẽ
  làm yếu khuôn chung.
- **Chuyển repo vào org + Vercel Pro**: khoảng 20 USD/tháng, trái chi phí 0 đồng.
- **Giữ TS-4**: trái quyết định của chủ dự án.
