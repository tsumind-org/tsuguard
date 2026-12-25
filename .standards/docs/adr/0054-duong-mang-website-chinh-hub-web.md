# ADR-0054: Loại khai `hub-web` cho website chính

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án đồng ý 24/12/2026 (phiếu XD-0094)
- **Bổ sung**: ADR-0008 mục 2.6 (cổng đường mạng). Danh sách đóng E1-E5 của sản phẩm cài trên máy không đổi

## 1. Bối cảnh

Website chính `tsumind.com` có máy chủ, tài khoản tuỳ chọn và trạm điều hành, nên không khai được theo `app`, `library` hay `event-web`. Không có tệp khai
thì không cổng nào báo khi website kết nối tới nơi mới.

## 2. Quyết định

1. Thêm `"kind": "hub-web"`, chỉ cho `product` có trong bảng mục 4. Khuôn `server_egress` dùng lại của `event-web`.
2. **Duyệt từng máy chủ, không duyệt cả sản phẩm.** Mỗi máy chủ trong `server_egress` phải khớp đúng một dòng của bảng, kể cả cột "Từ". Thêm đích mới `MUST` có
   chủ dự án duyệt và thêm dòng ở đây trước. So đúng tên máy chủ, không tính tên miền con; kết nối tới các máy chủ này phải mã hoá. `update_hosts` chỉ nhận `tsumind.com`, `tsudev.com`
   và tên miền con. `exceptions`, `allow_open_in_browser`, `neutral_hosts`, `local_network` không dùng. `scan_exclude` chỉ nhận công cụ dựng: `scripts/`,
   `packages/brand/build-*`, `packages/ui/.storybook/`.
3. **Báo động gửi ra ngoài phải lọc dữ liệu cá nhân.** Mục có `api.telegram.org` `MUST` có `"redaction_test"` trỏ tệp kiểm thử của repo, chứng minh email, IP, mã phiên,
   token và số điện thoại bị che trước khi gửi, ở mọi nơi gửi. Áp cho cả kênh thư báo động.
4. Kiểm 1-4 của ADR-0008 giữ nguyên, kể cả cấm SDK telemetry. Ghép chuỗi tên gói để cổng không thấy là vi phạm.
5. Không nới cổng cho hai ca báo nhầm trong phiếu, sửa ở mã:
   - Nguồn CSP chỉ dùng khi dev (`ws:`, `http:`) tách ra hằng riêng, và test `MUST` chứng minh CSP production không có nguồn trần.
   - Địa chỉ ghép đường dẫn viết `https://tsumind.com/` có dấu `/` ngay sau tên máy chủ, hoặc `new URL(duongDan, 'https://tsumind.com')`.

## 3. Giới hạn

- Cổng quét mã tĩnh, không thấy đích lấy từ biến môi trường: máy chủ cơ sở dữ liệu Neon (`DATABASE_URL`) và địa chỉ nhận thư báo động (`ALERT_EMAIL_WEBHOOK`).
- Cổng không chặn được `img-src https:` và CSP viết `https://*.<đuôi>`.
- Địa chỉ ghép từ biến ngay sau `https://`, tệp `.mts`, `.sh`, mã trong `vendor/`, `build/`, `test/` không được quét.
- Ngoại lệ đã biết: CSP của `console.` cho cả tên miền con của máy chủ R2 trong bảng, vì URL tải lên đã ký đặt tên bucket ở đầu tên máy chủ.
- Cột "Từ" chỉ so với tệp khai, không biết đoạn mã nào chạy ở trình duyệt.
- `redaction_test`: cổng chỉ kiểm tệp có thật và có nhắc Telegram. Test có phủ mọi nơi gửi, gồm cả thư, là việc của người rà và CI của repo.

Repo `MUST` liệt kê đích từ biến môi trường và có bảng kiểm kê
riêng (website chính: `docs/adr/0010-duong-mang-cua-website-chinh.md`). Người rà PR đổi `network-egress.json` sang `hub-web` `MUST` đối chiếu repo với cột 1.

## 4. Máy chủ được duyệt

| Repo | `product` | Máy chủ | Từ | Dùng cho | Duyệt |
| --- | --- | --- | --- | --- | --- |
| `tsumind-org/tsumind` | `tsumind` | `console.neon.tech` | server | đọc hạn mức cơ sở dữ liệu | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `9541f44e84433a32b013ec31bae14848.r2.cloudflarestorage.com` | server+browser | lưu và tải tệp cài đặt, tệp tải lên | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `api.resend.com` | server | thư xác minh, đặt lại mật khẩu, thư hợp tác | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `challenges.cloudflare.com` | server+browser | chống bot (Turnstile) | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `accounts.google.com` | server+browser | đăng nhập Google do người dùng chọn | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `oauth2.googleapis.com` | server | đăng nhập Google: đổi mã, lấy khoá công khai và hồ sơ | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `openidconnect.googleapis.com` | server | đăng nhập Google: đổi mã, lấy khoá công khai và hồ sơ | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `www.googleapis.com` | server | đăng nhập Google: đổi mã, lấy khoá công khai và hồ sơ | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `github.com` | server+browser | đăng nhập GitHub do người dùng chọn | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `api.github.com` | server | lấy email đã xác minh, đọc bản thử nghiệm | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `api.pwnedpasswords.com` | server | kiểm mật khẩu đã lộ, chỉ gửi 5 ký tự đầu mã băm | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `api.telegram.org` | server | báo động cho chủ dự án, đã lọc dữ liệu cá nhân | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `api.cloudflare.com` | server | bí danh thư nội bộ | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `www.virustotal.com` | server | tra mã băm bản phát hành | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `www.youtube-nocookie.com` | browser | video nhúng trong bài | 24/12/2026 |
| `tsumind-org/tsumind` | `tsumind` | `player.vimeo.com` | browser | video nhúng trong bài | 24/12/2026 |

Mục này chỉ có đúng một bảng. Cổng đọc bảng từ bộ quy ước, không đọc từ repo.

## 5. Phương án đã loại

- Cho website chính mượn `event-web`: sai loại, và bảng ADR-0028 chỉ duyệt tên sản phẩm.
- Khai qua `exceptions`: khuôn đó chỉ nhận `GET`/`HEAD`, khai vào là sai sự thật.
- Dạy cổng bỏ qua biểu thức `dev ? ... : ''`: đặt tên biến là `dev` thì qua được cổng ở mọi sản phẩm.
