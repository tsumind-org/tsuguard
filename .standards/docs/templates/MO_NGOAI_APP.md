# Mẫu: modal xác nhận mở ra ngoài app

> Áp cho MỌI app TsuMIND (điện thoại, máy tính, web dạng app). Căn cứ: `PRODUCT_POLICY.md` mục 3.9, 3.10. Chuỗi chỉ tiếng Việt (ADR-0021), đặt trong tệp chuỗi `vi` của app.
> `{ten}` = tên sản phẩm hiển thị (vd. `TsuFiles`).
>
> Tên cũ của tệp: `UNG_HO_VA_MO_NGOAI_APP.md`. Mục 1-2 (nút và modal Đồng hành) đã bỏ theo [ADR-0047](../adr/0047-khong-nhan-tien-ung-ho.md); mục 3-4 giữ nguyên số vì mã ở repo
> con dẫn tới đó.

## 3. Modal xác nhận mở ra ngoài app (dùng cho MỌI liên kết ngoài)

| Phần | Chuỗi | Ví dụ |
| --- | --- | --- |
| Tiêu đề | Mở {dich} trên {mien}? | Mở trang chủ trên tsumind.com? |
| Mô tả | {ten} sẽ mở trình duyệt của bạn tới địa chỉ dưới đây. Bạn có thể quay lại {ten} bất cứ lúc nào. | |
| Dòng địa chỉ | `{url}` (phông mono, chọn/sao chép được, tên miền in đậm) | `https://tsumind.com/` |
| Nút chính | Mở {dich} | Mở trang chủ |
| Nút phụ | Huỷ | |

`{dich}` theo từng lối ra: "trang chủ" (`tsumind.com`), "trang sản phẩm" (`<ten>.tsumind.com`), "ghi chú phát hành" (trang trên miền TsuMIND), "mã nguồn tương ứng" (trang trên miền TsuMIND, chỉ khi giấy phép buộc),
"trang hợp tác" (`tsumind.com/hop-tac/<id>`), "trang cửa hàng". Đích là cửa hàng (scheme cửa hàng ở điểm 4) ⇒ mô tả đổi "trình duyệt" thành tên cửa hàng.

Hành vi (`MUST`):

1. Focus mặc định ở **Huỷ**; Esc, nút quay lại của hệ điều hành, chạm ra ngoài modal = Huỷ. Enter khi focus ở Huỷ = Huỷ.
2. Không có "Đừng hỏi lại" cho bất kỳ đích nào, để giữ một hành vi duy nhất (chủ dự án yêu cầu chống bấm nhầm).
3. Trợ năng: vai trò `alertdialog`, nhãn = tiêu đề, mô tả = câu mô tả + địa chỉ; bẫy focus trong modal; trả focus về nút gốc khi đóng;
   vùng chạm ≥ 44×44 px (`ACCESSIBILITY.md`).
4. **Danh sách trắng ghim trong mã** (không đọc từ tệp/cấu hình/bản kê). Chỉ hai dạng URL được mở:
   - **`https`**: không thông tin đăng nhập (kể cả `@` rỗng, `:@`), cổng 443 (bỏ trống hoặc ghi `:443`; cổng khác trượt), máy chủ khớp
     đúng một trong: `tsumind.com`; `*.tsumind.com` (so theo nhãn, KHÔNG so chuỗi con - `tsumind.com.evil.vn`, `eviltsumind.com` trượt);
     trang cửa hàng của chính app (`play.google.com/store/apps/details?id=<applicationId của app>`,
     `apps.microsoft.com/detail/<mã Store của app>`). **Từ ADR-0036 (16/12/2026) bỏ `github.com`** (trước đó: đường dẫn `/tsumind-org/` hoặc
     đúng repo của app); app gỡ ở bản phát hành kế, kèm ca test chuyển sang cột "Trượt".
   - **Scheme cửa hàng, danh sách đóng**: `market://details?id=<applicationId của app>`, `ms-windows-store://pdp/?productid=<mã Store của
     app>`. So khớp đủ scheme, host, đường dẫn và tham số. Mọi scheme khác (`intent:`, `javascript:`, `file:`, `data:`, `http:`...) trượt.
5. **Phân tích rồi mở đúng thứ đã kiểm**:
   - Kiểm **chuỗi gốc** trước khi phân tích: có ký tự điều khiển, khoảng trắng, `\` hoặc ký tự ngoài ASCII ⇒ trượt; phần authority (giữa `//`
     và `/`, `?`, `#` đầu tiên) có `%` ⇒ trượt (thư viện chuẩn tự giải mã `%74` thành `t` nên phải chặn trên chuỗi gốc).
   - Phân tích bằng thư viện chuẩn (Dart `Uri.parse`, Rust `url::Url`, C# `Uri.TryCreate(..., UriKind.Absolute)`); host so chữ thường. Host
     kết thúc bằng dấu chấm, hoặc có nhãn bắt đầu `xn--` ⇒ trượt (hệ không dùng tên miền IDN; chặn tên miền đồng hình mà không phải đổi
     IDN - Dart không đổi sang `xn--`).
   - Đường dẫn (trang cửa hàng) so trên đường dẫn đã chuẩn hoá; có `..`, `%2e`, `%2f`, `%5c` ⇒ trượt. Tham số `id`/`productid` xuất hiện đúng một lần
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
   URL đã tuần tự hoá lại; (d) bảng ca danh sách trắng:

   | Qua | Trượt |
   | --- | --- |
   | `https://tsumind.com/hop-tac/x?a=1` | `http://tsumind.com/` |
   | `HTTPS://TSUMIND.COM/` | `https://tsumind.com.evil.vn/`, `https://eviltsumind.com/` |
   | `https://files.tsumind.com/` | `https://user@tsumind.com/`, `https://@tsumind.com/`, `https://:@tsumind.com/` |
   | `https://tsumind.com:443/` | `https://tsumind.com:8443/` |
   | `https://tsumind.com/a%20b` (`%` ngoài authority) | `https://tsumind.com./`, `https://tsumind.com\@evil.vn/`, `https://%74sumind.com/` |
   | | `https://github.com/tsumind-org/tsufiles` (ADR-0036), `https://github.com/khac/tsufiles`, `https://github.com/tsumind-orgx/a` |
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
| Flutter | `tsumind_ui`: `showTsuOpenExternal(context, uri, dich:)`, `TsuLinkPolicy.isAllowed(uri)` | Mở bằng `url_launcher` `LaunchMode.externalApplication`; không WebView trong app |
| Tauri | lệnh Rust `mo_ngoai(url)` kiểm danh sách trắng ở phía Rust rồi gọi plugin `opener`; giao diện chỉ gọi lệnh này | Gỡ quyền `opener:allow-open-url` rộng khỏi capability, chỉ cho lệnh riêng |
| C# (WinUI/WPF) | `TsuLinkPolicy.IsAllowed(Uri)` + `ContentDialog`/`Window` modal, mở bằng `Process.Start(new ProcessStartInfo(url) { UseShellExecute = true })` sau khi kiểm | `Uri.TryCreate(..., UriKind.Absolute)`, `uri.IdnHost` |
| Web (app dạng PWA) | `<dialog>` + `URL` | Liên kết ngoài trong website thường (không phải app) không cần modal |

Repo chưa có thành phần dùng chung ⇒ tự viết đúng hành vi trên, khi `tsumind_ui` có thì chuyển sang dùng.
