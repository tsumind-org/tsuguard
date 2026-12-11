# TÀI SẢN THƯƠNG HIỆU (v4.10.0)

> Logo, dấu hiệu thu gọn, wordmark, favicon và icon ứng dụng của hệ sinh thái
> TsuMIND: bản gốc nằm ở đâu, sinh ra bằng gì, dùng dấu hiệu nào ở cỡ nào.
>
> Màu giao diện nằm ở [`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md), không phải ở đây.
> Tài liệu này nói về **hình ảnh nhận diện** và **màu của chính dấu hiệu**.
>
> **v4.10.0** (10/12/2026, bộ quy ước v13.78.0, phiếu HD-0137 từ tsutramon, chủ dự án yêu cầu 10/12/2026): mục 15.2 MỚI - bộ
> biểu tượng/logo/favicon `MUST` hiện trọn vẹn, sắc nét trên mọi hệ điều hành và thiết bị: không cắt vào hình ở bất kỳ cỡ nào, không
> bo/cắt logo trong suốt bằng CSS, icon có mặt nạ thu vừa vùng an toàn (đo bằng máy), đủ lớp mật độ điểm ảnh, nghiệm thu bằng ảnh chụp
> thật. Cổng `check-logo-nen.py` thêm luật chạm mép, vùng an toàn maskable/Android adaptive, `--css`. Mục 6, 8, 14, 15 điểm 2 sửa theo.
>
> **v4.9.0** (10/12/2026, bộ quy ước v13.75.0, phiếu HD-0092 từ repo website chính, chủ dự án yêu cầu 10/12/2026): mục 15.1 MỚI -
> logo dùng trên giao diện ở MỌI website/phần mềm/tool/app không nền màu, không khung, không chữ thừa trong ảnh; cổng
> `scripts/check-logo-nen.py`; repo sản phẩm là nguồn logo cho thẻ app ở tsumind.com.
>
> **v4.7.0** (04/12/2026, bộ quy ước v13.24.0, phiếu KN-0006 từ tsuscan): mục 15 điểm 2 thêm mẫu Python một script (Real-ESRGAN + khử
> pha trộn nền + Pillow + `--check` chỉ thư viện chuẩn) và bẫy thu nhỏ alpha/`monochrome`; điểm 4 ngoại lệ logo minh hoạ có quầng sáng.

## 1. Bản gốc chính thức và nơi sinh tài sản

> **Từ D-18 (30/11/2026):** bộ logo hiện hành của thương hiệu mẹ là **TsuMIND** (mục 16). Mục 1-5 tả **bộ logo cũ** (cú +
> chữ "tsudev") ở repo website `tsumind`, còn dùng tới khi website gốc chuyển ở Phase TM6; tệp `logo-tsudev*` giữ tên vì là
> URL công khai (mục 3).

Hệ sinh thái đã có sẵn một dây chuyền hoàn chỉnh, đặt tại repo website:

| Thứ | Đường dẫn (repo `tsumind-org/tsumind`) |
| --- | --- |
| **Bản gốc** | `packages/brand/source/logo-tsudev.png` - `1254x1254`, cú + chữ "tsudev" trên nền đen (từ 13/11/2026) |
| **Dây chuyền sinh** | `packages/brand/build-assets.js` (xoá nền đen, mọi cỡ `fit: contain` - không biến dạng) |
| Tài liệu dây chuyền | `packages/brand/README.md` |

SHA-256 của bản gốc:

```
2ad933bde3f5bc81325fd21896b036df883787b12723020e544b2b8d582577ba
```

Chạy lại dây chuyền:

```bash
node packages/brand/build-assets.js   # sharp có sẵn trong node_modules (qua Next)
```

**Repo quy ước này KHÔNG giữ bản sao của bản gốc.** Hai bản gốc song song là hai
bản gốc sẽ trôi khỏi nhau. Repo nào cần thì lấy từ đường dẫn trên và đối chiếu
chuỗi băm.

`MUST NOT` sửa file trong `apps/*/public/` - chúng là **sản phẩm sinh ra**, lần
chạy lại dây chuyền sẽ ghi đè. Sửa thì sửa ở `packages/brand/source/`.

## 2. Bộ dấu hiệu và dùng ở cỡ nào

| Dấu hiệu | File sinh ra | Là gì | Dùng khi |
| --- | --- | --- | --- |
| **Logo** | `brand/logo-tsudev.png` (`1024x1024`), `brand/logo-tsudev-256.png` | NGUYÊN logo: cú + chữ "tsudev", nền trong suốt | Mọi nơi - giao diện, ảnh chia sẻ, tài liệu, bản in |
| **Bản cho giao diện** | `brand/logo-tsudev-{48,96,144,192}.{avif,webp}` | Như trên, đa cỡ | Header/footer qua `<picture>` (AVIF → WebP → PNG) |
| **Favicon / icon** | `favicon.ico` (7 lớp), `favicon-*.png`, `android-chrome-*`, `apple-touch-icon.png` | NGUYÊN logo (có chữ) | Tab trình duyệt, PWA, màn hình chính |

Từ 13/11/2026 chủ dự án chốt dùng **logo hoàn chỉnh có chữ ở MỌI cỡ**, kể cả favicon - thay bộ cũ (logo đầy đủ +
dấu hiệu "chỉ hình cú" + wordmark + bản `-dark`, đã gỡ). Logo tự có nền tối riêng trong hình nên không cần bản `-dark`.
Ở cỡ rất nhỏ (16-32px) chữ "tsudev" khó đọc - đó là đánh đổi chủ dự án đã chọn; repo nào cần icon không chữ cho khay
hệ thống hoặc icon đơn sắc `MAY` cắt dấu hiệu riêng từ chính logo, ghi rõ trong tài liệu brand của repo.

Bản cài đặt tham chiếu: `packages/ui/src/components/Logo.tsx` ở repo `tsumind` - khung vuông `object-contain`, không vẽ
thêm chữ HTML cạnh logo (chữ đã nằm trong logo).

Sản phẩm có **logo riêng** (khác logo thương hiệu mẹ): mục 15.

## 3. Quy tắc đặt tên

```
tsumind-<loại>[-<biến-thể>][-<cỡ>].<đuôi>
```

- `<loại>`: `logo` (đầy đủ) | `mark` (thu gọn, không chữ) | `wordmark` | `favicon`.
- `<biến-thể>`: `dark` cho nền tối, `square` cho bản vuông, `mono` cho một màu.
- `<cỡ>`: số pixel cạnh ngắn, chỉ dùng cho bản sinh ra (`tsumind-mark-256.png`).
- Chữ thường, phân tách bằng gạch ngang ngắn `-`, không dấu, không khoảng trắng,
  không số phiên bản trong tên file.

Hai repo đang chạy dùng lược đồ tên riêng có trước quy ước này: `tsumind` (website) dùng
`logo-full` / `logo-mark` / `logo-wordmark`, `tsucwico` (trước là `tsudev-cwico`) dùng
`tsudev-logo.png` cho chính **dấu hiệu thu gọn**. `MUST NOT` đổi tên chúng chỉ để
hợp quy ước - tên file trong `public/` là URL công khai, đổi là hỏng liên kết và
hỏng cache. Quy tắc trên áp cho **file mới**.

## 4. Biến thể theo nền

Logo từ 13/11/2026 là **một bản cho mọi nền**: chữ "tsudev" có viền tối vẽ sẵn trong hình nên đọc được trên cả
Sáng lẫn Tối (mục 2). Không có bản `-dark`; các tệp `logo-full-dark.png` / `logo-wordmark-dark.png` của v2.8.0 đã gỡ
cùng bộ logo cũ. Nơi buộc phải có nền đặc (apple-touch, maskable, `og-image`) dùng `#0A0A0A` - hằng thương hiệu.

Xoá nền đen của bản gốc `MUST` theo dây chuyền ở `packages/brand/README.md` (repo `tsumind`): đóng hình thái học mặt
nạ để không thủng các mảng đen nằm trong lòng logo - trên nền Tối lỗ thủng vô hình, trên nền Sáng thành lỗ trắng.

## 5. Màu của dấu hiệu

> **Từ v5.0.0:** mục này tả logo hiện hành (13/11/2026). Bảng cam `#FE7B2E` / `#C2410C` của các bản trước thuộc logo
> cũ (cú navy, chữ "dev" cam) - **đã gỡ**. Việc TS-8 ("dev" xanh ở website, cam ở TsuCwico) đóng theo logo mới:
> chữ "dev" của logo cũ là **xanh**; dải `--color-dev-*` cam ở repo con là di sản, `MUST` gỡ ở PR kế tiếp của repo đó.

Đo trực tiếp từ `packages/brand/source/logo-tsudev.png` (21/11/2026, trung bình điểm ảnh vùng chữ):

| Vai trò trong ảnh | Mã màu |
| --- | --- |
| Chữ `tsu` | trắng ngả xanh ~`#EFF2F5` |
| Chữ `dev` | dải xanh lơ ~`#30C8F0` (đỉnh) → xanh dương ~`#1E90FF` (chân), trung bình `#21B7F6` |
| Con cú, mạch, quầng | xanh lơ / xanh dương cùng dải với chữ `dev` |

- Logo là ảnh hoàn chỉnh có chữ: `MUST NOT` dựng lại wordmark bằng chữ HTML bên cạnh hay đè lên logo (mục 2).
- Nơi bắt buộc phải viết chữ "TsuDEV" bằng text có màu thương hiệu (ví dụ dòng chữ trong email thuần văn bản HTML):
  `Tsu` dùng `text-primary`, `MIND` dùng `text-link` **của lớp nền chung** (`DESIGN_SYSTEM.md` mục 1.1) - không dùng
  `text-link` của sản phẩm, vì đó là tên thương hiệu mẹ chứ không phải tên sản phẩm.
- **Màu dấu hiệu KHÔNG phải token giao diện.** Màu nhấn của từng sản phẩm lấy từ lớp bản sắc
  (`DESIGN_SYSTEM.md` mục 1.2), có cổng kiểm WCAG và chống trùng; repo `MUST NOT` tự khai dải màu thương hiệu riêng
  để tô giao diện.

## 6. Kích thước tối thiểu và vùng an toàn

| Dùng ở đâu | Tối thiểu |
| --- | --- |
| Logo đầy đủ (có tagline) | cạnh ngắn **160px**; dưới đó dùng dấu hiệu thu gọn |
| Logo đầy đủ khi in | **30mm** |
| Dấu hiệu thu gọn, trên màn hình | cạnh ngắn **16px** |
| Favicon | `.ico` nhiều lớp 16/24/32/48/64/128/256 + PNG 16/32/96, `MUST NOT` co một ảnh PNG duy nhất (mục 15.2 điểm 4) |

**Vùng an toàn**: chừa quanh dấu hiệu khoảng trống tối thiểu bằng **1/4 cạnh
ngắn** của chính nó. Không đặt chữ, viền, hay ảnh khác vào vùng này.

Vùng an toàn ở đây là khoảng trống quanh dấu hiệu **trên giao diện**; vùng an toàn của icon có mặt nạ hệ điều hành (maskable,
Android adaptive) đo theo mục 15.2 điểm 3.

## 7. Sinh bộ icon

Một bản gốc, một script, mọi bản sinh ra từ đó. `MUST NOT` cắt tay từng cỡ.

- Nguồn để sinh icon `MUST` là **dấu hiệu thu gọn**, không phải logo đầy đủ.
- Nguồn `MUST` có cạnh ngắn **lớn hơn hoặc bằng cỡ icon lớn nhất sẽ sinh ra**.
  Phóng to ảnh nhỏ rồi lưu lại không tạo thêm chi tiết nào, chỉ tạo cảm giác mờ.
- `.ico` `MUST` là file nhiều lớp `16/24/32/48/64/128/256`, không phải một ảnh
  256 đổi đuôi.
- Nội suy `MUST` dùng LANCZOS hoặc tương đương, giữ kênh alpha.

Hai bản cài đặt tham chiếu, dùng cho hai loại sản phẩm:

| Dây chuyền | Repo | Sinh ra |
| --- | --- | --- |
| `packages/brand/build-assets.js` | `tsumind` (website) | Tài sản web: logo, favicon, avatar, ảnh chia sẻ |
| `tools/gen_icons.py` | `tsucwico` | Icon desktop: bộ Tauri, tile Microsoft Store, bộ web |

## 8. Điều cấm

`MUST NOT`:

- Kéo méo, xoay, lật, cắt cụt, hay đổi tỉ lệ giữa các phần của dấu hiệu.
- Làm "dấu hiệu thu gọn" bằng cách cắt phóng vào một phần logo khi phần cắt làm mất đường bao (tai, đỉnh, góc) - mục 15.2 điểm 1.
- Đặt `border-radius`, `clip-path`, `mask`, `object-fit: cover` hay khung tròn lên logo nền trong suốt - mục 15.2 điểm 2.
- Đổi màu dấu hiệu, thêm đổ bóng, viền, hay hiệu ứng chuyển màu.
- Đặt logo lên nền đặc khác `#0A0A0A` ở chỗ cần nền đặc (mục 4), hoặc dựng thêm chữ HTML cạnh logo (mục 2).
- Sửa file trong `apps/*/public/` thay vì sửa bản gốc rồi chạy lại dây chuyền.
- Đặt dấu hiệu lên ảnh nền rối hoặc nền tương phản thấp.
- Dùng dấu hiệu TsuMIND cho sản phẩm không thuộc hệ sinh thái TsuMIND.

## 9. Khả năng truy cập

- Dấu hiệu đi kèm chữ dựng bằng text: ảnh `MUST` khai `alt=""` và
  `aria-hidden="true"` - chữ bên cạnh đã mang nghĩa, đọc hai lần là nhiễu.
- Dấu hiệu đứng một mình mà có chức năng: `MUST` có nhãn mô tả **hành động**,
  không phải mô tả hình.
- Dấu hiệu thuần trang trí: `alt=""`.

## 10. Nợ đã biết

| Việc | Ở đâu | Ghi chú |
| --- | --- | --- |
| (không còn) | | Món nợ nguồn sinh icon dưới chuẩn đã trả ở `v2.7.0`; món nợ bản logo cho nền tối đã trả ở `v2.8.0` |

## 11. Biến thể không dùng cho sản phẩm

```
assets/brand/variants/tsudev-badge-cyan.png
```

Huy hiệu cú xanh cyan trên vòng mạch, `1024x1024`, có chữ "tsudev" nướng sẵn
trong ảnh. Tạo ngày 23/08/2026, **chưa từng được dùng ở repo nào**.

`MUST NOT` dùng file này trong bất kỳ sản phẩm nào. Nó giữ ở đây để không mất
(trước đó chỉ tồn tại trên một máy cá nhân) và để đối chiếu khi bàn về nhận diện.
Nó **không** phải bản độ phân giải cao của dấu hiệu chính thức: khác hẳn cả hình
lẫn màu, và không có bản chỉ-hình để làm icon.

Muốn chuyển hệ sinh thái sang biến thể này thì đó là một cuộc **đổi nhận diện**,
`MUST` làm đồng loạt ở website, app, favicon, avatar và ảnh chia sẻ, không phải
đổi lẻ một repo. Chi phí thật nằm ở chỗ mọi bản in, mọi ảnh chụp màn hình trong
tài liệu, và mọi icon đã phát hành đều phải làm lại.

## 12. Bộ tài sản BẮT BUỘC cho mọi project

> Thêm ở `v3.0.0`. Trước bản này, tài liệu mô tả **có những tài sản nào**; nó
> không nói **project nào phải có cái gì**. Khoảng trống đó là lý do một sản phẩm
> phát hành ra mà tab trình duyệt trống trơn.

**Quy tắc cứng:** không sản phẩm nào của hệ sinh thái được phát hành khi còn
thiếu một dòng nào trong bảng dưới đây. Đây là điều kiện phát hành, không phải
việc để dành làm sau.

### 12.1. Bảng bắt buộc theo loại sản phẩm

| Tài sản | Web | Desktop | Nguồn |
| --- | --- | --- | --- |
| `favicon.ico` nhiều lớp `16/24/32/48/64/128/256` | `MUST` | - | mục 6 |
| `favicon-96x96.png` | `MUST` | - | mục 6 |
| `apple-touch-icon.png` `180x180`, nền đặc | `MUST` | - | mục 6 |
| Icon PWA `192x192`, `512x512`, kèm bản `maskable` | `MUST` khi có `manifest` | - | mục 6 |
| `og-image.png` `1200x630` | `MUST` | - | mục 1 |
| Dấu hiệu thu gọn trong giao diện | `MUST` | `MUST` | mục 2 |
| Đọc được trên cả nền Sáng và Tối (một bản, hoặc bản `-dark` nếu logo riêng cần) | `MUST` | `MUST` | mục 4 |
| Icon ứng dụng theo nền tảng (`.ico`, `.icns`, PNG bộ Linux) | - | `MUST` | mục 7 |
| Icon khay hệ thống `16/20/24/32/40/48/64` (DPI 100-400%) | - | `MUST` khi có khay | mục 15.2 điểm 4 |
| Ảnh mở đầu bản cài | - | `MUST` khi có bộ cài | mục 2 |
| Ảnh đại diện tổ chức/repo trên GitHub | `MUST` | `MUST` | dấu hiệu thu gọn |

- Toàn bộ `MUST` sinh từ **bản gốc chính thức** ở mục 1, qua đúng một trong hai
  dây chuyền ở mục 7. `MUST NOT` cắt tay, `MUST NOT` sao chép tài sản đã sinh từ
  repo khác rồi phóng to.
- Siêu dữ liệu khai báo các tài sản này (`<link rel="icon">`, `manifest`,
  Open Graph) `MUST` theo [`ECOSYSTEM_IDENTITY.md`](ECOSYSTEM_IDENTITY.md) mục 2.
- Ảnh chia sẻ `SHOULD` nặng dưới 300 KB (Zalo/Messenger bỏ hoặc cắt ảnh nặng) và URL
  trong `og:image` `SHOULD` mang `?v=<phiên bản ảnh>`, đổi mỗi khi ảnh đổi: ứng dụng
  chat giữ bộ nhớ đệm ảnh theo URL rất lâu (v4.8.0, phiếu `KN-0033` mục 12 từ wedding-sumy).
- Thiếu tài sản nào thì `MUST` mở việc trong `logs/STATE.md` của repo đó **trước**
  khi phát hành, không phải sau.

### 12.2. Cổng kiểm

Repo con `MUST` để cổng kiểm CI chặn khi thiếu tài sản bắt buộc. Bản kiểm tối
thiểu, thêm vào `.github/workflows/standards.yml`:

```yaml
- name: Kiem tra tai san nhan dien
  run: |
    set -e
    for f in favicon.ico favicon-96x96.png apple-touch-icon.png og-image.png; do
      find . -path ./node_modules -prune -o -name "$f" -print | grep -q . \
        || { echo "Thieu tai san bat buoc: $f (BRAND_ASSETS.md muc 12)"; exit 1; }
    done
```

Sản phẩm desktop thay danh sách trên bằng danh sách icon của nền tảng mình.

### 12.3. Thương hiệu mẹ là MỘT, bản sắc sản phẩm là RIÊNG (từ v5.0.0)

- Logo TsuMIND là một, `MUST NOT` vẽ biến thể "cho hợp với sản phẩm này". Nơi nó xuất hiện (chân trang, khối "nhà
  làm", thẻ trên tsumind.com/apps) giữ đúng logo và màu chữ ở mục 5, ở MỌI sản phẩm.
- Sản phẩm `MAY` có logo riêng khi chủ dự án duyệt (mục 15) và `MUST` khai lớp bản sắc theo
  `DESIGN_SYSTEM.md` mục 1.2 ở repo này: màu được trùng sản phẩm khác, chỉ bố cục website phải khác (ADR-0033). Bảng màu
  riêng tự khai tại repo con, ngoài lớp bản sắc, vẫn là lỗi.
- **Liên kết về tsumind.com (từ v4.1.0).** Mọi phần mềm/app/tool có liên kết tới `tsumind.com` (chân trang, Giới thiệu,
  Tài khoản, Ủng hộ) `MUST` đặt **dấu hiệu TsuMIND** (logo mục 2, ≥ 16px, kèm `alt="TsuMIND"`) ngay trước chữ liên kết,
  không chỉ chữ trơn. Trang web của sản phẩm `MUST` có đủ favicon mục 12 của **chính sản phẩm**; dấu hiệu TsuMIND nằm
  trong khối "nhà làm" ở chân trang.
- Sản phẩm dùng chung logo TsuMIND mà cần phân biệt trong khay hệ thống thì `MAY` thêm một **huy hiệu phụ nhỏ ở góc**
  tô bằng `primary` của sản phẩm, `MUST NOT` thay logo.

---

## 13. Kho lưu và kho dùng

Hai kho, đừng lẫn:

| Kho | Đường dẫn | Dùng được trong sản phẩm? |
| --- | --- | --- |
| **Kho dùng** | Tài sản sinh ra bởi dây chuyền ở mục 1 và mục 7 | Có, và chỉ những thứ này |
| **Kho lưu** | `assets/brand/variants/` ở repo quy ước | **Không**, xem mục 11 |

Ai đó đưa cho bạn một file ảnh logo rời và bảo "dùng cái này": việc đầu tiên
`MUST` là đối chiếu chuỗi băm với bản gốc ở mục 1. Không khớp thì nó là **biến
thể**, thuộc kho lưu, và `MUST NOT` đi vào sản phẩm cho tới khi có quyết định đổi
nhận diện được ghi vào `logs/STATE.md` mục "Quyết định quan trọng".

Đã xảy ra thật: file `logo-tsudev.png` đặt ở thư mục làm việc, tên nghe như bản
chính thức, thực chất là **bản sao đúng từng byte** của
`assets/brand/variants/tsudev-badge-cyan.png` - biến thể `MUST NOT` dùng. Tên file
không phải bằng chứng. Chuỗi băm mới là bằng chứng.

---

## 14. Checklist trước khi thêm hoặc đổi tài sản thương hiệu

1. Sửa ở `packages/brand/source/`, không sửa file trong `public/`.
2. Chạy lại dây chuyền, không cắt tay.
3. Chọn đúng dấu hiệu theo cỡ hiển thị (mục 2 và 6).
4. Nguồn sinh icon có cạnh ngắn lớn hơn hoặc bằng cỡ icon lớn nhất.
5. Không dựng lại chữ của logo bằng text; màu nhấn lấy từ lớp bản sắc (mục 5).
6. Không hard-code màu dấu hiệu vào chỗ lẽ ra phải dùng token.
7. Ảnh có `alt` đúng vai trò theo mục 9.
8. File ảnh lớn không cần lúc chạy `MUST` vào `.gitignore`.
9. Bộ tài sản bắt buộc ở mục 12 đã đủ, và cổng kiểm CI của repo đã canh nó.
10. File ảnh nhận được từ bên ngoài đã đối chiếu chuỗi băm theo mục 13.
11. Logo giao diện đạt mục 15.1 (không nền, không chữ thừa) và `check-logo-nen.py` đạt.
12. Hiện trọn vẹn, sắc nét theo mục 15.2: không cắt vào hình, không bo/cắt bằng CSS (`check-logo-nen.py --css`), icon có mặt nạ trong
    vùng an toàn, đủ lớp mật độ điểm ảnh, và có ảnh chụp thật ghi trong tiêu chí xong của Phase.

## 15. Logo sản phẩm riêng (từ v3.6.0)

Một sản phẩm `MAY` có logo riêng thay logo thương hiệu mẹ khi **chủ dự án duyệt** (đề xuất
`logs/handover/20261112-01_de-xuat-logo-rieng-tung-san-pham.md`). Khi đó repo `MUST`:

1. Giữ **một ảnh gốc duy nhất** ở `assets/brand/source/` (ghi SHA-256 trong tài liệu brand của repo). Mọi bản khác
   SINH từ đó - `MUST NOT` cắt tay từng cỡ. Đổi logo = thay một tệp + chạy một lệnh.
2. Có cấu hình sinh `assets/brand/brand.json` và **một script sinh mọi bản** có chế độ `--check`, chạy trong CI để bắt
   tệp đã commit lệch ảnh gốc. Mẫu đã chạy thật:
   - `website/scripts/brand-assets.mjs` (Node + sharp; tsucwico, tsuswico, tsucontact) - chế độ `tile` cho
     logo vẽ sẵn trên ô nền đặc (giữ nền, bo góc) và `no-white` cho logo nền trắng (flood fill từ mép, khử nhân với trắng);
   - `tools/brand/build_brand.py` + `assets/brand/brand.json` (tsudev-trafficmonitor) - logo nền đen.
   - `tools/brand/make_master.py` + `tools/brand/build_brand.py` + `assets/brand/brand.json` + `assets/brand/MANIFEST.json` (tsuscan,
     Python - cho repo không có Node/sharp): `make_master.py` cắt vùng dấu hiệu theo toạ độ trong `brand.json`, phóng x4 Real-ESRGAN
     `anime6b` (kiểm SHA-256 trọng số, `torch.load(weights_only=True)`), khử pha trộn nền đơn sắc như mục 16.1 (giữ quầng sáng bán trong
     suốt), bản `-light` pha điểm ảnh gần trắng sang màu nền gốc; `build_brand.py` dùng Pillow ≥ 11 (tự có AVIF/WebP/ICO nhiều lớp/ICNS)
     sinh đủ bảng mục 12.1 + Android adaptive (có `monochrome`), iOS (không alpha), macOS (lưới 824/1024), `.ico` 7 lớp, web Flutter,
     asset 1x/2x/3x. **`--check` chỉ dùng thư viện chuẩn**: so SHA-256 nguồn + công cụ + tệp sinh với `MANIFEST.json`, báo thiếu/lệch/
     rỗng/thừa ⇒ CI không cần Pillow và không phụ thuộc tính tất định của bộ mã hoá ảnh giữa các phiên bản (mẫu `SHOULD` cho repo mới).
   - Ô cắt (`mark_box`, toạ độ vùng dấu hiệu trong `brand.json`) `MUST` chứa trọn đường bao của dấu hiệu - kể cả tai, đỉnh, góc -
     cộng lề trong suốt; cắt bớt khoảng trống quanh hình thì được, cắt vào hình thì không (mục 15.2 điểm 1). Chế độ `tile` (giữ ô nền,
     bo góc) chỉ cho icon hệ điều hành/cửa hàng, `MUST NOT` dùng làm logo giao diện (mục 15.1).
   - **Bẫy khi sinh** (`MUST` tránh): thu nhỏ ảnh có alpha bằng LANCZOS trên màu CHƯA nhân alpha ⇒ viền tối quanh nét - nhân alpha trước,
     thu nhỏ, khử nhân sau. Icon Android `monochrome` chỉ dùng alpha ⇒ quầng sáng (alpha thấp) loang thành vệt trắng - cắt alpha dưới
     ~0,45 cho riêng lớp `monochrome`.
3. Đủ bộ tài sản bắt buộc ở mục 12 (favicon.ico 7 lớp, apple-touch nền đặc, PWA + maskable riêng, og-image) và icon
   ứng dụng desktop (`assets/brand/app/`), web phục vụ `<picture>` AVIF → WebP → PNG.
4. **Logo dùng trên GIAO DIỆN (website, danh bạ, header, favicon) `MUST` nền trong suốt và là SVG** (từ v4.2.0, chủ dự
   án 24/11/2026: ô nền tối làm giao diện thiếu chuyên nghiệp, PNG nhỏ phóng to thì mờ). Logo giao dạng ảnh trên ô nền đặc
   ⇒ vector hoá bằng dây chuyền `packages/brand/build-vector-marks.js` của repo `tsumind` (khoá màu toàn ảnh + khử nhân,
   lượng tử hoá vài màu, `vtracer`, SVGO) thành hai bản: `mark.svg` (nền Tối) và `mark-light.svg` (nền Sáng - nét trắng
   đổi sang màu nền gốc của logo), mỗi màu ≥ 3:1 với nền; `mark-adaptive.svg` (theo `prefers-color-scheme`) làm
   `favicon.svg`. Logo nền trắng: xoá vùng nền NỐI LIỀN mép ảnh (`no-white`). Icon ỨNG DỤNG của hệ điều hành
   (`.ico`, Android launcher, `.icns`, apple-touch, maskable) vẫn là ô nền đặc theo quy ước nền tảng - sinh từ SVG.
   **Ngoại lệ logo minh hoạ** (v4.7.0, cùng kết luận mục 16.1): logo có quầng sáng, chuyển sắc, độ sâu mà vector hoá tự động làm mất
   (so mắt bản SVG với master; SVG nặng hàng trăm KB là dấu hiệu) ⇒ dùng **raster nền trong suốt**: master ≥ 1,5 lần cỡ icon lớn nhất,
   web phục vụ `<picture>` AVIF → WebP → PNG đa cỡ (`srcset` theo mật độ điểm ảnh), favicon `.ico` + PNG. Ghi lý do + bằng chứng (kích
   thước SVG, ảnh so sánh) trong tài liệu brand của repo. Có tệp vector gốc ⇒ quay về SVG.
5. Giữ liên kết về hệ sinh thái (chân trang dẫn về tsumind.com với logo thương hiệu mẹ - `ECOSYSTEM_IDENTITY.md`). Khối "nhà
   làm" trong giao diện app (logo + chữ thương hiệu mẹ) giữ logo thương hiệu mẹ, không thay bằng logo sản phẩm.
6. Báo phiên repo `tsumind` URL logo trên website sản phẩm để danh bạ tsumind.com/apps lấy từ đó
   (`packages/brand/build-eco-icons.js`).

Ảnh gốc `SHOULD` có cạnh ngắn từ 1024px hoặc là SVG; ảnh nhỏ hơn thì bản 512/1024 là phóng to - ghi nợ trong repo.

### 15.1. Logo giao diện không nền, không chữ thừa (từ v4.9.0, MỌI sản phẩm)

Chủ dự án yêu cầu 10/12/2026 (phiếu HD-0092): logo trong thẻ app ở `tsumind.com`, `/apps`, website sản phẩm, menu hệ sinh
thái và giao diện phần mềm/tool/app `MUST` đồng bộ toàn hệ - bỏ màu nền và chữ không cần thiết trong ảnh logo, vẫn sắc nét,
không vỡ. Áp cho logo sản phẩm riêng (mục 15) và mọi nơi đặt logo sản phẩm; logo TsuMIND theo mục 16.

1. **Một tệp nguồn ở repo sản phẩm**: **SVG** (ưu tiên) hoặc PNG/WebP lossless **nền trong suốt**, cạnh ngắn >= **512 px**. `MUST NOT`
   có nền màu, ô nền bo góc, khung, viền nền; `MUST NOT` có chữ (tên sản phẩm, khẩu hiệu, phiên bản) trong ảnh - tên đặt bằng chữ HTML/
   giao diện cạnh logo (chữ trong ảnh không đọc được bởi trình đọc màn hình, không dịch, mờ khi thu nhỏ). Chữ cái là CHÍNH dấu hiệu (vd.
   chữ lồng) thì được, vì đó là hình chứ không phải tên.
   **Ngoại lệ** - icon của hệ điều hành/cửa hàng giữ nền đặc theo yêu cầu nền tảng, sinh TỪ logo trong suốt và đặt tên rõ để cổng nhận
   diện: launcher Android (`mipmap-*`, `ic_launcher*`), `.ico`/`.icns`, `apple-touch-icon*`, `*maskable*`, `og-image*`, ảnh cửa hàng
   (`*store*`), màn hình chờ (`*splash*`), ô Windows (`*-tile*`, `mstile-*`), favicon trình duyệt (`favicon*`, `android-chrome-*`), `*app-icon*`, đầu ra huy hiệu cập nhật của `templates/update-badge/ghep-huy-hieu.mjs` (`*-warning[-hc]-<n>.png`, `*-critical[-hc]-<n>.png`; huy hiệu cố ý sát góc, cỡ đích đã thu nhỏ - chỉ quét nguồn SVG, XD-0052), bộ `*.iconset`/`*.appiconset`/`Assets.xcassets`.
   Ngoại lệ này chỉ miễn luật nền/chữ: icon raster maskable và Android adaptive foreground/monochrome vẫn bị kiểm vùng an toàn (mục 15.2 điểm 3, 6).
2. **Hai chế độ**: logo không đủ tương phản (>= 3:1) trên cả nền Sáng và Tối ⇒ thêm bản `-light` (dùng trên nền Sáng) cạnh bản mặc định
   (nền Tối), và `-adaptive.svg` theo `prefers-color-scheme` khi cần một tệp - như `swico.svg`/`swico-light.svg`/`swico-adaptive.svg`
   ở `apps/frontend-main/public/eco/` của repo website chính (mục 15 điểm 4).
3. **Xử lý ảnh raster** (khi chưa có vector): làm ở **kích thước gốc**, `MUST NOT` phóng to, `MUST NOT` nén mất dữ liệu trong lúc tách nền
   (xuất WebP lossless/PNG, nén có mất dữ liệu chỉ ở bản phục vụ cuối). Nền đồng nhất ⇒ ngưỡng màu + flood fill từ mép + khử pha trộn nền
   (khử răng cưa, không viền mờ màu nền cũ); ô nền bo góc/chuyển sắc ⇒ vẽ lại vector (mục 15 điểm 4) hoặc xin tệp gốc. Thu nhỏ theo bẫy
   ở mục 15 điểm 2 (nhân alpha trước).
4. **Cổng kiểm** `MUST` cho repo có website hoặc giữ logo nguồn: `python3 -I .standards/scripts/check-logo-nen.py <thư mục logo>...`
   trong CI (repo trung tâm: `scripts/check-logo-nen.py`, test `scripts/test-check-logo-nen.py`). Cổng dò: raster 4 góc đục cùng màu;
   raster vòng viền thụt 8% cạnh đục cùng màu (ô nền bo góc - ca TsuScan 10/12/2026: góc trong suốt nhưng ô nền chiếm 92% ảnh); raster
   cạnh ngắn < 512 px (`--min-px` hạ cho bản phục vụ đã thu nhỏ, `MUST NOT` hạ cho tệp nguồn); SVG có `<text>`, nhúng `<image>`, hoặc
   hình đầu tiên là khối tô đục phủ khung. PNG đọc bằng thư viện chuẩn; WebP/AVIF cần Pillow (CI cài bản ghim) - thiếu thì cổng báo lỗi,
   không bỏ qua im lặng. Ngoại lệ ngoài điểm 1 ⇒ `--bo-qua <glob>` kèm một dòng lý do trong tài liệu brand của repo; cổng in **LƯU Ý** số tệp
   bỏ qua. Đầu vào hỏng/quá lớn (> 32 MiB, > 16 triệu điểm ảnh, bom nén, SVG có DOCTYPE) ⇒ mã 2; symlink bỏ qua. Cổng KHÔNG kết luận
   (không báo) khi SVG dùng `transform`, `<svg>` lồng hay màu từ class/`<style>`, và khi ô nền raster chuyển sắc mạnh - cùng chữ vẽ sẵn
   trong raster, các ca này soát bằng mắt khi duyệt PR đổi logo.
5. **Một nguồn cho thẻ app**: repo sản phẩm giao logo đạt điểm 1-2 (URL trên website sản phẩm hoặc tệp trong repo) cho repo website chính
   qua phiếu `WEB` (`AGENT_PROTOCOL.md` mục 7.2); repo website chính lấy về `apps/frontend-main/public/eco/` (mục 15 điểm 6), không tự vẽ
   lại hay tách nền thay repo sản phẩm trừ khi chờ quá một lần phát hành (ghi nợ trong PLAN của website).


### 15.2. Hiển thị trọn vẹn, sắc nét trên mọi hệ điều hành và thiết bị (từ v4.10.0, MỌI sản phẩm)

Chủ dự án yêu cầu 10/12/2026 (phiếu HD-0137, ca `tramon.tsumind.com`: logo đầu trang mất tai cú vì dấu hiệu thu gọn cắt phóng vào mặt
cú và CSS bo góc 22%): mọi lập trình viên/agent khi xây dựng, phát triển sản phẩm `MUST` chú ý bộ biểu tượng/logo/favicon để hình ảnh
của dự án hiện **hoàn chỉnh, sắc nét** trên mọi hệ điều hành, mọi thiết bị, mọi chế độ Sáng/Tối. Áp cho logo TsuMIND (mục 16) và logo
sản phẩm (mục 15, 15.1).

1. **Không cắt vào hình ở bất kỳ cỡ nào.** Cỡ nhỏ dùng **nguyên hình**, chỉ bớt lề; `MUST NOT` làm dấu hiệu thu gọn bằng cách cắt phóng
   vào một phần logo khi phần cắt làm mất đường bao đặc trưng (tai, đỉnh, góc, đuôi). Hình quá chi tiết ở 16 px ⇒ vẽ một bản đơn giản
   hoá **trọn hình** (bớt chi tiết, giữ đường bao) và chủ dự án duyệt, không cắt. Tệp logo raster giữ **lề trong suốt** quanh hình (cổng
   đòi tối thiểu 0,5% cạnh ngắn, >= 2 px) để bộ lọc thu nhỏ và khử răng cưa không xén nét.
2. **CSS/giao diện không bo, không cắt logo trong suốt**: `MUST NOT` đặt `border-radius`, `clip-path`, `mask`/`-webkit-mask`,
   `object-fit: cover`, khung tròn hay `overflow: hidden` bo góc lên logo nền trong suốt (kể cả lớp tiện ích kiểu `rounded-full`).
   Co giãn bằng `width`/`height` một chiều + `object-fit: contain` (hoặc không đặt), giữ tỉ lệ gốc. Logo cần ô nền (icon ứng dụng trên
   giao diện) dùng tệp icon có ô nền sinh sẵn, không bo bằng CSS.
3. **Icon có mặt nạ của hệ điều hành** - PWA `maskable`, Android adaptive (`ic_launcher_foreground`/`monochrome`), khay/launcher bo tròn:
   đo **bằng máy** điểm có nội dung xa tâm nhất rồi thu hình vừa vùng an toàn, không ước bằng mắt. Vùng an toàn: maskable = vòng tròn
   bán kính **40%** cạnh, phủ kín nền tới mép; Android adaptive = vòng tròn đường kính **66dp trong 108dp** (bán kính ~30,6% cạnh), lớp
   foreground nền trong suốt. Dây chuyền sinh icon (mục 7, 15 điểm 2) tính tỉ lệ thu từ hộp bao nội dung đo được, không hằng số đoán.
4. **Đủ lớp cho mọi mật độ điểm ảnh**: `.ico` 16/24/32/48/64/128/256; favicon PNG 16/32/96 (+ `favicon.svg` khi logo là vector);
   `apple-touch-icon` 180 nền đặc; PWA 192/512 + maskable 192/512; icon khay Windows 16/20/24/32/40/48/64 (DPI 100-400%); asset giao
   diện 1x/2x/3x hoặc `srcset` theo mật độ. Mọi lớp **thu nhỏ từ nguồn >= 512 px** (hoặc SVG), nhân alpha trước khi thu (bẫy mục 15
   điểm 2), không phóng to lớp nhỏ.
5. **Nghiệm thu bằng ảnh chụp thật** - tiêu chí xong của mọi Phase/PR đụng tới logo, favicon, icon `MUST` có ảnh chụp (đính PR hoặc lưu
   `docs/brand/anh-chup/`, ghi đường dẫn trong PLAN): đầu trang website ở **390 px và 1280 px**, chế độ **Sáng và Tối**; favicon trên tab
   trình duyệt; icon ứng dụng + icon khay trên hệ điều hành đang hỗ trợ (ADR-0009: Windows, Android); maskable xem qua mặt nạ tròn/giọt
   nước. Xem đủ hình ở cỡ nhỏ nhất (16 px) và trên màn hình mật độ cao (>= 2x). Bản xem thử cỡ lớn trong công cụ sinh KHÔNG thay được
   ảnh chụp: cổng chỉ so tệp sinh với nguồn nên không bắt được ô cắt sai.
6. **Cổng kiểm** `check-logo-nen.py` (mục 15.1 điểm 4) có thêm:
   - raster logo giao diện có điểm đục trong lề ngoài cùng (0,5% cạnh ngắn, >= 2 px) ⇒ LỖI "chạm mép" - dấu hiệu của ô cắt phóng vào
     hình. Cổng không phân biệt được "cắt sát" với "cắt vào hình rồi thêm lề", nên ảnh chụp ở điểm 5 vẫn bắt buộc; logo xuất kiểu cắt
     sát hộp bao (trim) - rất phổ biến - sẽ trượt: thêm lề trong suốt khi sinh, không phải ảnh bị hỏng;
   - icon raster `*maskable*`, `ic_launcher_foreground*`, `ic_launcher_monochrome*`, `*adaptive*foreground*`/`*adaptive*monochrome*` có
     nội dung ngoài vùng an toàn điểm 3, hoặc maskable có góc trong suốt ⇒ LỖI (áp cả khi tệp thuộc ngoại lệ mục 15.1 điểm 1; chỉ
     `--bo-qua` bỏ được);
   - `--css <thư mục>`: bộ chọn logo (chứa `logo`/`brand`/`thuong-hieu`/`bieu-tuong`/`mark`) đặt `clip-path`, `mask`, `object-fit: cover`,
     hoặc `border-radius` lên `img`/`svg`/`picture` (hay lớp `*logo`/`*mark` kèm `overflow: hidden`) ⇒ LỖI. Quét `.css`/`.scss`/`.less`
     và khối `<style>` trong `.html`/`.astro`/`.vue`/`.svelte`.
   Repo có website `MUST` chạy trong CI: `python3 -I .standards/scripts/check-logo-nen.py <thư mục logo>... --css <thư mục giao diện>`;
   repo app thêm thư mục icon maskable/adaptive. SVG/XML vector drawable có mặt nạ, lớp tiện ích CSS và style nội dòng soát bằng mắt
   qua ảnh chụp điểm 5.

## 16. Bộ nhận diện TsuMIND (từ v10.0.0; bộ chuẩn hoá từ v10.2.0)

Hệ sinh thái đổi tên TsuDEV → **TsuMIND** ([`TSUMIND_MIGRATION.md`](TSUMIND_MIGRATION.md), quyết định D-12). Bộ logo
TsuMIND có **một nguồn duy nhất** ở repo bộ quy ước - khác mục 1 (logo cũ nằm ở repo website) vì mọi repo con
nhận bộ quy ước qua đồng bộ, và website (repo `tsumind`) cũng chuyển sang bộ này ở Phase TM6. Quy chuẩn dùng (biến thể,
vùng an toàn, cỡ tối thiểu, màu, phông, điều cấm): [`BRAND_GUIDELINES.md`](BRAND_GUIDELINES.md).

**Lịch sử:** TM1 (`v10.0.0`) bộ thử vẽ tay → `v10.1.0` gói zip 27/11/2026 (biểu tượng, logo ngang, icon app bị
**xén mất nửa dưới con cú**) → `v10.2.0` (28/11/2026) chuẩn hoá lại từ **5 hình chủ dự án chốt**, cú trong vòng tròn
hoàn chỉnh.

### 16.1. Ba tầng nguồn (`assets/brand/tsumind/`)

| Tầng | Đường dẫn | Nội dung | Ai sửa |
| --- | --- | --- | --- |
| Gốc | `source/original/` | `0-logo-tsumind.png` (huy hiệu 1024, alpha thật + dấu ✦), `1-primary-emblem.png` (bản 255px của 0, chỉ đối chiếu), `2-horizontal-lockup.jpg` (255x143), `3-brand-mark.jpg` (255x255), `4-app-icon-squircle.jpg` (255x255) | Chỉ chủ dự án - **bất biến**, giữ làm bằng chứng gốc (`BRAND_GUIDELINES.md` mục 9) |
| Master | `source/master/` | PNG RGBA nền trong suốt: `tsumind-emblem` (1040), `tsumind-mark` (820), `tsumind-lockup` + `-light` (910x409), `tsumind-wordmark` + `-light` (499x126), `tsumind-squircle` (1024) | Sinh bằng `tools/make_masters.py`, commit |
| Chữ | `source/text/` | Tuyên ngôn + tên miền dạng path SVG (ảnh chia sẻ) | Tay |
| Sinh | `dist/` (122 tệp) | Bảng mục 16.2 | `build.mjs` - `MUST NOT` sửa tay |

`MANIFEST.json` băm SHA-256 cả ba tầng nguồn, `tools/` và `dist/`; CI chạy `node build.mjs --check` (bắt lệch, thừa,
tệp rỗng do build bị cắt ngang).

**`tools/make_masters.py`** (chạy tay khi đổi hình gốc; môi trường ở `~/.cache/tsumind-brand/`, phụ thuộc ghim ở
`tools/requirements.txt`):

- Hình 2-4 chỉ 255px ⇒ phóng x4 bằng **Real-ESRGAN** (mô hình `anime6b`, nét logo minh hoạ gọn hơn `x4plus` - so mắt
  28/11/2026). Trọng số chính thức `github.com/xinntao/Real-ESRGAN`, kiểm SHA-256 trước khi nạp, nạp
  `torch.load(weights_only=True)`; chạy CPU ~1 phút.
- Tách nền: nền đơn sắc nối mép ảnh, **khử pha trộn** giữ quầng sáng (`F = (C - (1-a)·nền)/a`); hình 0 có alpha thật,
  chỉ xoá ✦ (giữ điểm ảnh cách thân ≤ 3px).
- Logo ngang: thân cú ở hình 2 trùng màu nền (tách sẽ thủng) ⇒ lấy **phần chữ** của hình 2, ghép **cú master** của
  hình 3 đúng cỡ/khoảng cách. Bản `-light`: chữ Midnight Navy cho nền sáng.
- Squircle: mặt nạ **khớp siêu elip** (dạng squircle iOS/macOS, n ≈ 6,75), siêu lấy mẫu 4x4 khử răng cưa; nền phóng lên
  1024px rồi ghép đè cú master nét sắc (vị trí tìm bằng tương quan chéo).
- Đã thử và loại: vector hoá tự động (vtracer 27/11/2026 mất viền đậm, độ sâu). SVG chỉ có khi chủ dự án có tệp vector gốc.

### 16.2. Dùng ở đâu (`dist/`)

| Dấu hiệu | Tệp | Dùng khi |
| --- | --- | --- |
| Logo chính | `logo/tsumind-logo-primary-{128,192,256,384,512,1024}.{avif,webp,png}` | Trang giới thiệu, ảnh bìa, tài liệu - rộng ≥ 120px |
| Biểu tượng | `symbol/tsumind-symbol-{32,64,128,256,512,768}.*` | Ảnh đại diện, avatar, chỗ hẹp, watermark |
| Logo ngang nền tối | `horizontal/tsumind-logo-horizontal-{240,360,480,720,910}w.*` | Header website (cao 36-44px ⇒ `240w`/`360w`/`480w` cho 1x/2x/3x), README, khối "Thuộc hệ sinh thái TsuMIND" |
| Logo ngang nền sáng | `horizontal/tsumind-logo-horizontal-light-*w.*` | Như trên, trên nền trắng/sáng |
| Dải chữ | `wordmark/tsumind-wordmark{,-light}-{240,360,499}w.*` | Ghép cạnh biểu tượng |
| Favicon + PWA | `favicon/`: `favicon.ico` (16/32/48), `favicon-{16,32,48,96}x*.png`, `apple-touch-icon.png` (180, nền liền), `android-chrome-{192,512}` (squircle, `any`), `maskable-{192,512}` (cú 70% trên nền liền), `site.webmanifest`, `head-snippet.html` (thẻ `<head>` chép sẵn) | Đủ bảng mục 12.1 |
| iOS / cửa hàng | `app-icon/tsumind-app-icon-{256,512,1024}.png`, `google-play-icon-512.png` - vuông, không trong suốt, không bo góc | App Store, Google Play, Android cũ |
| macOS | `app-icon/tsumind.icns` (16-1024, gồm @2x) + `tsumind-macos-1024.png` - squircle theo lưới Apple 824/1024 | Gói `.app` |
| Windows | `app-icon/tsumind-app.ico` (16-32 biểu tượng tròn giản lược, 48-256 squircle) | `.exe`, MSIX, lối tắt |
| Linux | `app-icon/linux/hicolor/{16..512}x*/apps/tsumind.png` - chép thẳng vào `/usr/share/icons/hicolor/` | `.deb`, `.rpm`, AppImage |
| Android adaptive | `app-icon/android-adaptive-{background,foreground,monochrome}-1024.png` (cú 62/108 trong vùng an toàn 66dp; đơn sắc = nét sáng của cú cho themed icon) | `mipmap-anydpi-v26` |
| Squircle trong suốt | `app-icon/tsumind-app-icon-squircle-{128,256,512,1024}.png` | Minh hoạ, Microsoft Store, trang tải |
| Ảnh chia sẻ / đại diện | `social/og-image-1200x630.{png,webp,avif}`, `avatar-app-icon-500.png`, `avatar-logo-primary-500.png` | Open Graph, ảnh tổ chức GitHub, mạng xã hội |

Định dạng: **AVIF** (nhỏ nhất, ~1/5 PNG) → **WebP** (~1/5) → **PNG** (dự phòng mọi trình duyệt, hệ điều hành) qua
`<picture>`; chỉ thu nhỏ từ master; ≤ 64px làm nét nhẹ. Mẫu dùng trên web:

```html
<picture>
  <source type="image/avif" srcset="tsumind-logo-horizontal-240w.avif 1x, tsumind-logo-horizontal-480w.avif 2x, tsumind-logo-horizontal-720w.avif 3x">
  <source type="image/webp" srcset="tsumind-logo-horizontal-240w.webp 1x, tsumind-logo-horizontal-480w.webp 2x, tsumind-logo-horizontal-720w.webp 3x">
  <img src="tsumind-logo-horizontal-240w.png" srcset="tsumind-logo-horizontal-480w.png 2x" width="240" height="108" alt="TsuMIND">
</picture>
```

- **Sổ tay TSUMIND 1.0 của chủ dự án ↔ bộ quy ước** (phiếu XD4, 03/12/2026): bảng đối chiếu ở
  [`BRAND_GUIDELINES.md`](BRAND_GUIDELINES.md) mục 0 - giao diện số theo token; Midnight Navy `#0A1B3D` chỉ làm nền đặc của
  tài sản đồ hoạ (OG, cửa hàng, icon Android, màn chờ PWA). `head-snippet.html` sinh `theme-color` theo `bg-base` hai chế độ.
- Dải chữ `TSUMIND` in hoa trong logo là đồ hoạ. Mọi văn bản `MUST` viết `TsuMIND`
  ([`NAMING_CONVENTION.md`](NAMING_CONVENTION.md) mục 3.1, chủ dự án chốt lại 27/11/2026).
- Favicon 16px là giới hạn vật lý của hình chi tiết: đọc được dạng đĩa tròn có mắt sáng; không thay bằng bản vẽ khác
  khi chủ dự án chưa duyệt.
- Sản phẩm có logo riêng vẫn theo mục 15; khối "nhà làm" đổi từ logo cũ sang logo ngang TsuMIND ở Phase TM6-TM7
  ([`ECOSYSTEM_IDENTITY.md`](ECOSYSTEM_IDENTITY.md) mục 4.4). Repo con chỉ thay logo khi nhận phiếu `TM6`/`TM7`.
- Đổi hình: chủ dự án đặt hình mới vào `source/original/` (giữ tên số thứ tự) → `tools/make_masters.py` → soát mắt
  master trên nền trắng và nền tối → `npm ci && node build.mjs` → commit cả ba tầng + `dist/` + `MANIFEST.json`.
