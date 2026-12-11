# Mẫu: modal "Ủng hộ tính năng mới" + modal xác nhận mở ra ngoài app

> Áp cho MỌI app TsuMIND (điện thoại, máy tính, web dạng app). Căn cứ: `PRODUCT_POLICY.md` v7.2.0 mục 3, 3.7, 3.9;
> [ADR-0030](../adr/0030-go-pro-chi-ung-ho-mo-ngoai-app-qua-modal.md). Chuỗi chỉ tiếng Việt (ADR-0021), đặt trong tệp chuỗi `vi` của app.
> `{ten}` = tên sản phẩm hiển thị (vd. `TsuFiles`), `{slug}` = mã sản phẩm trong `tokens/products/<id>.json`.

## 1. Lối vào

- Nút **"Ủng hộ"** (biểu tượng trái tim, không chấm đỏ, không đếm) chỉ ở **Cài đặt** và màn **Giới thiệu**. `MUST NOT` tự bật modal, đặt
  ở màn khởi động, luồng làm việc chính, thông báo (`PRODUCT_POLICY.md` 3.8).
- Bản phân phối qua **Google Play / App Store**: KHÔNG có nút này (ADR-0030 mục 3.3). Dựng theo kênh: cờ dựng `TSU_KENH=play|appstore`
  ⇒ bỏ hẳn nút và chuỗi, không chỉ ẩn bằng giao diện.

## 2. Modal "Ủng hộ tính năng mới" (nguyên văn)

| Phần | Chuỗi |
| --- | --- |
| Tiêu đề | Ủng hộ tính năng mới |
| Thân, đoạn 1 | {ten} được tác giả xây dựng từ nhu cầu thực tế hằng ngày và phát hành miễn phí, không quảng cáo, không thu thập dữ liệu. |
| Thân, đoạn 2 | Nếu {ten} có ích với bạn, khoản ủng hộ giúp tác giả có thêm thời gian phát triển tính năng mới cho {ten}. Ủng hộ là tự nguyện và không mở khoá gì thêm: mọi tính năng vẫn miễn phí cho tất cả mọi người. |
| Thân, đoạn 3 | Kênh ủng hộ được công bố duy nhất tại tsumind.com. |
| Nút chính | Mở trang ủng hộ |
| Nút phụ | Đóng |

- Nút chính mở **modal xác nhận** ở mục 3 với đích `https://tsumind.com/ung-ho?app={slug}` (không kèm tham số nào khác: không mã cài đặt,
  phiên bản, ngôn ngữ). Hai lớp modal là có chủ đích: modal 2 nói rõ app sắp rời sang trình duyệt.
- `MUST NOT` trong modal: số tài khoản, mã QR, số tiền gợi ý, đếm ngược, câu bêu riếu kiểu "Không, tôi không muốn ủng hộ", chọn sẵn.
- Không dùng chữ "phi lợi nhuận", "quyên góp được khấu trừ thuế" (`PRODUCT_POLICY.md` 3.7.4). Dự án nhãn PRIVATE: bỏ cụm "mã nguồn mở" nếu
  có thêm vào (3.7.7).

## 3. Modal xác nhận mở ra ngoài app (dùng cho MỌI liên kết ngoài)

| Phần | Chuỗi | Ví dụ |
| --- | --- | --- |
| Tiêu đề | Mở {dich} trên {mien}? | Mở trang ủng hộ trên tsumind.com? |
| Mô tả | {ten} sẽ mở trình duyệt của bạn tới địa chỉ dưới đây. Bạn có thể quay lại {ten} bất cứ lúc nào. | |
| Dòng địa chỉ | `{url}` (phông mono, chọn/sao chép được, tên miền in đậm) | `https://tsumind.com/ung-ho?app=tsufiles` |
| Nút chính | Mở {dich} | Mở trang ủng hộ |
| Nút phụ | Huỷ | |

`{dich}` theo từng lối ra: "trang chủ" (`tsumind.com`), "trang sản phẩm" (`<ten>.tsumind.com`), "ghi chú phát hành", "mã nguồn trên GitHub",
"trang ủng hộ", "trang cửa hàng". Đích là cửa hàng (scheme cửa hàng ở điểm 4) ⇒ mô tả đổi "trình duyệt" thành tên cửa hàng.

Hành vi (`MUST`):

1. Focus mặc định ở **Huỷ**; Esc, nút quay lại của hệ điều hành, chạm ra ngoài modal = Huỷ. Enter khi focus ở Huỷ = Huỷ.
2. Không có "Đừng hỏi lại" cho trang ủng hộ. Các đích khác cũng không có, để giữ một hành vi duy nhất (chủ dự án yêu cầu chống bấm nhầm).
3. Trợ năng: vai trò `alertdialog`, nhãn = tiêu đề, mô tả = câu mô tả + địa chỉ; bẫy focus trong modal; trả focus về nút gốc khi đóng;
   vùng chạm ≥ 44×44 px (`ACCESSIBILITY.md`).
4. **Danh sách trắng ghim trong mã** (không đọc từ tệp/cấu hình/bản kê). Chỉ hai dạng URL được mở:
   - **`https`**: không thông tin đăng nhập (kể cả `@` rỗng, `:@`), cổng 443 (bỏ trống hoặc ghi `:443`; cổng khác trượt), máy chủ khớp
     đúng một trong: `tsumind.com`; `*.tsumind.com` (so theo nhãn, KHÔNG so chuỗi con - `tsumind.com.evil.vn`, `eviltsumind.com` trượt);
     `github.com` với đường dẫn bắt đầu `/tsumind-org/`; app ở org khác ghim thêm đúng repo của chính nó - đường dẫn bằng đúng
     `/<org>/<repo>` hoặc bắt đầu `/<org>/<repo>/` (vd. `/TsuGameLabs/tsumind-<x>`); trang cửa hàng của chính app (`play.google.com/store/apps/details?id=<applicationId của app>`,
     `apps.microsoft.com/detail/<mã Store của app>`).
   - **Scheme cửa hàng, danh sách đóng**: `market://details?id=<applicationId của app>`, `ms-windows-store://pdp/?productid=<mã Store của
     app>`. So khớp đủ scheme, host, đường dẫn và tham số. Mọi scheme khác (`intent:`, `javascript:`, `file:`, `data:`, `http:`...) trượt.
5. **Phân tích rồi mở đúng thứ đã kiểm**:
   - Kiểm **chuỗi gốc** trước khi phân tích: có ký tự điều khiển, khoảng trắng, `\` hoặc ký tự ngoài ASCII ⇒ trượt; phần authority (giữa `//`
     và `/`, `?`, `#` đầu tiên) có `%` ⇒ trượt (thư viện chuẩn tự giải mã `%74` thành `t` nên phải chặn trên chuỗi gốc).
   - Phân tích bằng thư viện chuẩn (Dart `Uri.parse`, Rust `url::Url`, C# `Uri.TryCreate(..., UriKind.Absolute)`); host so chữ thường. Host
     kết thúc bằng dấu chấm, hoặc có nhãn bắt đầu `xn--` ⇒ trượt (hệ không dùng tên miền IDN; chặn tên miền đồng hình mà không phải đổi
     IDN - Dart không đổi sang `xn--`).
   - Đường dẫn GitHub so trên đường dẫn đã chuẩn hoá; có `..`, `%2e`, `%2f`, `%5c` ⇒ trượt. Tham số `id`/`productid` xuất hiện đúng một lần
     và khớp tuyệt đối.
   - Qua hết thì `MUST` mở **chuỗi tuần tự hoá lại từ đối tượng đã phân tích** (Dart `uri.toString()`, Rust `url.as_str()`, C#
     `uri.AbsoluteUri`), không mở chuỗi gốc.
6. Không khớp ⇒ không mở, không hiện modal, ghi log cục bộ một dòng chỉ gồm scheme + host (cắt 100 ký tự) - URL từ tệp nhập/QR có thể
   chứa dữ liệu người dùng.
7. URL tới từ dữ liệu ngoài (bản kê phiên bản, tệp nhập, QR) vẫn phải qua bước 4-5 - chữ ký đúng không thay được danh sách trắng.
8. Danh sách trắng chỉ an toàn khi đích không chuyển tiếp tiếp: mọi host `*.tsumind.com` `MUST NOT` có điểm chuyển hướng tới URL do tham
   số quyết định (chuyển hướng mở), và bản ghi DNS trỏ dịch vụ bên ngoài `MUST` gỡ ngay khi bỏ dịch vụ (chống chiếm tên miền con) -
   trách nhiệm của repo website/hạ tầng (`tsumind`, `tsumind-infra`).
9. Test (`MUST`): (a) bấm lối ra ⇒ modal hiện, chưa gọi mở URL; (b) Huỷ/Esc/quay lại ⇒ không mở; (c) "Mở" ⇒ gọi mở đúng một lần với đúng
   URL đã tuần tự hoá lại; (e) bản dựng `play`/`appstore` không có nút Ủng hộ; (d) bảng ca danh sách trắng:

   | Qua | Trượt |
   | --- | --- |
   | `https://tsumind.com/ung-ho?app=x` | `http://tsumind.com/` |
   | `HTTPS://TSUMIND.COM/` | `https://tsumind.com.evil.vn/`, `https://eviltsumind.com/` |
   | `https://files.tsumind.com/` | `https://user@tsumind.com/`, `https://@tsumind.com/`, `https://:@tsumind.com/` |
   | `https://tsumind.com:443/` | `https://tsumind.com:8443/` |
   | `https://tsumind.com/a%20b` (`%` ngoài authority) | `https://tsumind.com./`, `https://tsumind.com\@evil.vn/`, `https://%74sumind.com/` |
   | `https://github.com/tsumind-org/tsufiles` | `https://github.com/khac/tsufiles`, `https://github.com/tsumind-orgx/a`, `https://github.com/TsuGameLabs/tsumind-xkhac` (app ghim `/TsuGameLabs/tsumind-x`) |
   | `market://details?id=<applicationId của app>` | `https://github.com/tsumind-org/../khac/x`, `https://github.com.evil.vn/tsumind-org/` |
   | `https://play.google.com/store/apps/details?id=<applicationId của app>` | cùng trang với `id` của app khác, hoặc `id` lặp hai lần |
   | | `https://xn--tsumnd-x.com/`, `https://tsumínd.com/`, `javascript:alert(1)`, `intent://...`, `file:///`, `data:text/html,x` |

### 3.1. Ngoại lệ: liên kết là dữ liệu của người dùng/đơn vị (phiếu `XD-0047`)

Chỉ cho sản phẩm mà mở liên kết do người dùng/đơn vị nhập là chức năng chính (danh bạ liên kết, dấu trang, trình đọc RSS); điều kiện ở
`PRODUCT_POLICY.md` mục 3.9 điểm 5. Với liên kết đó: KHÔNG danh sách trắng tên miền, KHÔNG modal (bấm "Mở" trên thẻ đã là ý định rõ; modal
mỗi lần làm mòn giá trị của modal ở lối ra thật). `MUST` giữ toàn bộ kiểm cú pháp điểm 5 ở mục 3 và ca "Trượt" của bảng điểm 9 trừ các ca
chỉ về danh sách trắng tên miền; cổng khác `443` được phép. Test: mọi ca cú pháp trượt vẫn trượt; liên kết hợp lệ mở đúng chuỗi tuần tự
hoá lại, đúng một lần, chỉ sau thao tác bấm. Lối ra của chính app trong cùng sản phẩm vẫn đúng mục 3.

## 4. Thành phần dùng chung

| Nền tảng | Thành phần | Ghi chú |
| --- | --- | --- |
| Flutter | `tsumind_ui`: `TsuSupportDialog`, `showTsuOpenExternal(context, uri, dich:)`, `TsuLinkPolicy.isAllowed(uri)` | Mở bằng `url_launcher` `LaunchMode.externalApplication`; không WebView trong app |
| Tauri | lệnh Rust `mo_ngoai(url)` kiểm danh sách trắng ở phía Rust rồi gọi plugin `opener`; giao diện chỉ gọi lệnh này | Gỡ quyền `opener:allow-open-url` rộng khỏi capability, chỉ cho lệnh riêng |
| C# (WinUI/WPF) | `TsuLinkPolicy.IsAllowed(Uri)` + `ContentDialog`/`Window` modal, mở bằng `Process.Start(new ProcessStartInfo(url) { UseShellExecute = true })` sau khi kiểm | `Uri.TryCreate(..., UriKind.Absolute)`, `uri.IdnHost` |
| Web (app dạng PWA) | `<dialog>` + `URL` | Liên kết ngoài trong website thường (không phải app) không cần modal |

Repo chưa có thành phần dùng chung ⇒ tự viết đúng hành vi trên, khi `tsumind_ui` có thì chuyển sang dùng.
