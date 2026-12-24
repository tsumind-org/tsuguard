# URL_AND_UI_TERMS.md - Đường dẫn website và thuật ngữ giao diện (v1.0.0)

> Quyết định: [ADR-0045](adr/0045-duong-dan-url-tieng-anh-va-thuat-ngu-giao-dien.md). Áp cho website sản phẩm `<sp>.tsumind.com` và chuỗi giao diện mọi sản phẩm.
> Nội dung người dùng đọc vẫn chỉ tiếng Việt (ADR-0021).

## 1. Khuôn đường dẫn (MUST)

1. Chữ thường ASCII, `kebab-case`, tiếng Anh. Không dấu, không `_`, không đuôi `.html`.
2. Trang đơn dùng số ít (`/download/`), danh sách dùng số nhiều (`/docs/`). Trang nội dung sâu tối đa 3 cấp.
3. Trang của website sản phẩm kết thúc bằng `/`; dạng không có `/` chuyển 301. Website chính `tsumind.com` giữ dạng không có `/` cuối. Một host chuẩn `https://<sp>.tsumind.com`, không `www`.
4. Tham số truy vấn tiếng Anh, theo `DATA_TABLE.md` và `SEARCH_AND_FILTER.md`.
5. **Đường dẫn đã công bố là hợp đồng**: đổi thì 301 vĩnh viễn kèm test, cập nhật sitemap, canonical, JSON-LD và liên kết nội bộ. `MUST NOT` tái dùng đường dẫn cũ cho nội dung khác.
6. 301 đi thẳng tới đích cuối, không qua nhiều chặng, và giữ nguyên chuỗi truy vấn.
7. Giữ theo chuẩn riêng: `/.well-known/*`, `/robots.txt`, `/sitemap.xml`, `/favicon.ico`, `/404`.

## 2. Bảng đường dẫn chuẩn

| Trang | Đường dẫn | Nhãn menu | Đường dẫn cũ (301) |
| --- | --- | --- | --- |
| Tải về | `/download/` | Tải về | `/tai-ve/` |
| Hướng dẫn | `/docs/`, `/docs/<trang>/` | Hướng dẫn | `/huong-dan/...` |
| Nhật ký thay đổi | `/changelog/` | Nhật ký thay đổi | `/nhat-ky/` |
| Bảo mật | `/security/` | Bảo mật | `/bao-mat/`, `/an-toan/` |
| Kiến trúc bảo mật | `/security/architecture/` | Kiến trúc bảo mật | `/bao-mat/kien-truc/` |
| Quyền riêng tư | `/privacy/` | Quyền riêng tư | `/quyen-rieng-tu/` |
| Điều khoản | `/terms/` | Điều khoản | `/dieu-khoan/` |
| Giấy phép | `/license/` | Giấy phép | `/ban-quyen/` |
| Chính sách ký mã | `/code-signing-policy/` | Chính sách ký mã | `/chinh-sach-ky-ma/` |
| Dòng lệnh | `/cli/` | Dòng lệnh | `/dong-lenh/` |
| Góp ý | `/feedback/` | Góp ý | `/gop-y/` |

Trang riêng đã đo ở các site: `/dinh-dang/` thành `/formats/`, `/thu-cong/` thành `/manual/`, `/trien-khai/` thành `/deployment/`, `/bao-cao-mau/` thành `/sample-report/`,
`/luat-phat-hien/` thành `/detection-rules/`, `/co-so-du-lieu/` thành `/database/`, `/tinh-chinh/` thành `/tuning/`.

- Trang riêng khác của sản phẩm tự chọn tên tiếng Anh theo mục 1.
- Site có hai trang cùng khái niệm thì gộp nội dung vào trang chuẩn trước, rồi mới chuyển 301.
- **Trang ủng hộ đã bỏ** (ADR-0047): `https://tsumind.com/ung-ho` chuyển về trang chủ, giữ vô thời hạn. Trang `/ung-ho/` trên website sản phẩm chuyển 301 về trang chủ của website đó.
- Đường dẫn nhúng trong app đã phát hành, manifest winget/Scoop hoặc cửa hàng: 301 giữ vĩnh viễn; bản phát hành sau trỏ thẳng địa chỉ mới.

## 3. Thuật ngữ giao diện (MUST)

1. **Tên thành phần trong mã**: `Header`, `Footer`, `NavBar`, `Sidebar`, `Breadcrumb`, `Tabs`, `Menu`, `ContextMenu`, `Dialog`, `AlertDialog` (xác nhận việc phá huỷ), `Drawer`,
   `Toast`, `Banner`, `Tooltip`, `Popover`, `Card`, `DataTable`, `EmptyState`, `Skeleton`, `Stepper`. Khung có tên sẵn (`ContentDialog` của WinUI) thì giữ tên của khung.
2. **Nhãn tiếng Việt**: nguồn là [`templates/ui-terms.vi.json`](../templates/ui-terms.vi.json). Một hành động một nhãn.
3. Tiêu đề hộp thoại là động từ + đối tượng ("Xoá phân vùng?"); nút lặp lại động từ ("Xoá"), không dùng "OK" hay "Có".
4. Thứ tự menu website: Trang chủ, Tải về, Hướng dẫn, Nhật ký thay đổi, Bảo mật. Chân trang: Quyền riêng tư, Điều khoản, Giấy phép, Mã nguồn. Chỉ thống nhất tên và thứ tự; bố cục
   trang chủ vẫn phải riêng (`PRODUCT_POLICY.md` mục 5.1).

App đã phát hành sửa nhãn ở lần phát hành kế, không cần ra bản riêng.

## 4. Cổng kiểm

```bash
python3 -I .standards/scripts/check-url-terms.py --trang website/src/pages --chuoi <tệp chuỗi vi>
```

- `--trang`: tên tệp trang Astro sai khuôn hoặc trùng tên cũ ở mục 2 là LỖI.
- `--chuoi`: nhận `.json`, `.arb`, `.resx`, `.resw` và `strings.xml` của Android. Nhãn đúng bằng một nhãn bị cấm (không phân biệt hoa thường) là LỖI.
- Miễn trừ: `--bo-qua <mẫu>` cho cả tệp, hoặc `--bo-qua '<tệp>:<khoá>'` cho một nhãn, kèm lý do trong README của repo.
- **Giới hạn**: cổng không đọc nhãn viết thẳng trong mã nguồn (`.astro`, `.ts`, `.dart`), không kiểm slug của trang động, và không nhận ra tên tiếng Việt bỏ dấu ngoài bảng.
- Repo thêm bước này vào CI **sau khi** đã đổi đường dẫn theo phiếu con.
- Cổng không kiểm được 301. Repo tự có test cho từng đường dẫn cũ.
