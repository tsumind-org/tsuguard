# CẤU TRÚC THƯ MỤC CHUẨN - mọi repo trong hệ sinh thái tuân theo (v3.3.0)

Mục tiêu: bất kỳ lập trình viên hoặc agent AI nào mở repo đều biết ngay file,
biến, hàm nằm ở đâu - không phải suy đoán.

Quy ước nhận **hai hình trạng**. Repo tự khai mình theo hình trạng nào trong
`AGENTS.md` phần B. Mọi quy tắc ở mục 3 áp dụng cho **cả hai**.

---

## 1. Hình trạng A - ứng dụng đơn

Dùng cho: một app web, một app Electron, một CLI, một thư viện, một dịch vụ.

```
<ten-project>/
├── AGENTS.md                  # Điểm vào bắt buộc. Trỏ về .standards/ + phần riêng của repo
├── README.md                  # Giới thiệu ngắn + cách chạy trong 5 phút
├── SECURITY.md                # Chính sách bảo mật + kênh báo lỗ hổng
├── CHANGELOG.md               # Theo docs/VERSIONING.md mục 3
├── .gitignore                 # base + phần theo ngôn ngữ + phần riêng (KHÔNG xóa bớt base)
├── .gitattributes             # Chuẩn hóa kết thúc dòng
├── .editorconfig
├── .env.example               # Mẫu biến môi trường - KHÔNG chứa giá trị thật
├── .standards-version         # Sinh bởi script - repo đang ở bản quy ước nào
│
├── .standards/                # BẢN SAO CHỈ-ĐỌC của bộ quy ước (được commit, KHÔNG SỬA)
│   ├── AGENTS.md
│   ├── docs/
│   ├── tokens/
│   └── templates/
│
├── .github/
│   ├── workflows/             # CI: cổng kiểm quy ước, bảo mật, lint, test
│   ├── dependabot.yml
│   └── pull_request_template.md
│
├── docs/                      # Tài liệu CỦA RIÊNG repo này (chỉ markdown)
│   ├── ARCHITECTURE.md        # Quyết định kiến trúc, tech stack, phân loại dữ liệu, hạn mức đang dùng
│   └── adr/                   # Quyết định lớn, mỗi cái một file theo mẫu ADR
│
├── logs/                      # Trạng thái phối hợp giữa các phiên (ĐƯỢC COMMIT)
│   ├── STATE.md               # Hàng đợi task + đang làm + đã xong + quyết định
│   ├── LOCKS.md               # File đang bị khóa: path | agent | thời điểm
│   └── handover/              # Phiếu: YYYYMMDD_<LOAI>-<NNNN>_<chu-de>.md (ADR-0017)
│
├── src/                       # TOÀN BỘ mã nguồn
│   ├── main/  hoặc  app/      # Điểm vào ứng dụng
│   ├── components/            # Component giao diện tái sử dụng (mỗi cái một thư mục)
│   ├── features/              # Mỗi tính năng một thư mục: giao diện + logic + test đi cùng
│   ├── services/              # Gọi API, cơ sở dữ liệu, hệ thống file
│   ├── utils/                 # Hàm thuần tái sử dụng (không tác dụng phụ)
│   ├── styles/                # Style toàn cục - chỉ nhập từ tokens/, cấm định nghĩa màu mới
│   └── types/  hoặc  models/  # Kiểu dữ liệu dùng chung
│
├── assets/                    # brand/ (BRAND_ASSETS.md), icon/, fonts/, images/
├── tests/                     # Test tích hợp và E2E (unit test đặt cạnh mã trong features/)
├── scripts/                   # Script build, phát hành, đồng bộ (đặt tên theo động từ)
│   ├── sync-standards.sh
│   └── check-standards.sh
└── dist/  build/  release/    # Sản phẩm build - LUÔN nằm trong .gitignore
```

---

## 2. Hình trạng B - monorepo nhiều workspace

Dùng khi repo khai `workspaces` trong `package.json` (hoặc cơ chế tương đương ở
hệ khác), và các đơn vị bên trong có **ranh giới build hoặc ranh giới tiến trình
riêng**.

```
<ten-project>/
├── AGENTS.md, README.md, SECURITY.md, CHANGELOG.md, .gitignore, ...
├── .standards/                # Bản sao quy ước, đặt ở GỐC repo, dùng chung
├── docs/                      # Tài liệu dùng chung toàn repo
├── logs/                      # Điều phối phiên, dùng chung toàn repo
├── scripts/                   # Script dùng chung toàn repo
│
├── apps/                      # Ứng dụng chạy được, mỗi cái một workspace
│   └── frontend-main/
│       └── src/               # Hình trạng A thu nhỏ bên trong
│
├── services/                  # TIẾN TRÌNH ĐỘC LẬP, mỗi cái một workspace
│   ├── content-service/
│   │   └── src/
│   └── auth-service/
│       └── src/
│
└── packages/                  # Thư viện dùng chung, có ranh giới build riêng
    ├── ui/
    │   └── src/
    └── types/
        └── src/
```

**Khác biệt duy nhất so với hình trạng A** là **nơi** cây `src/` sống:

- **Không có `src/` ở gốc repo.** Gốc chỉ giữ thứ dùng chung: `docs/`, `logs/`,
  `.standards/`, `scripts/`, cấu hình build và CI.
- Mỗi workspace là một hình trạng A thu nhỏ: `<workspace>/src/...`.
- Quy tắc "hàm dùng chung từ 2 nơi trở lên phải gom lại" được thỏa bằng một
  package dùng chung (`packages/<tên>/`) thay vì `src/utils/`.

**Phân biệt `services/` với `src/services/`** - đây là chỗ hay nhầm:

| | Là gì | Ở đâu |
| --- | --- | --- |
| `services/` (gốc repo, hình trạng B) | **Tiến trình độc lập**, tự chạy, tự triển khai | Chỉ có ở monorepo |
| `src/services/` (trong một workspace) | **Thư mục mã** gọi API, cơ sở dữ liệu, hệ thống file | Có ở cả hai hình trạng |

Ranh giới sở hữu và quyền sửa file giữa các workspace `MUST` khai ở `AGENTS.md`
phần B.

### 2.1. Tài nguyên tĩnh của package dùng chung - có ở MỌI host (từ v3.2.0, phiếu KN-0052)

Package giao diện dùng chung (`packages/ui/`) tham chiếu ảnh, phông, biểu tượng bằng đường gốc (`/avatars/...`, `/eco/...`) thì đường đó
được hiểu trên **host đang chạy app**. Tách một app thành nhiều host (Worker/miền phụ như `id.`, `console.`) là lúc mọi đường gốc đổi
nghĩa: tệp chỉ nằm ở `public/` của app chính thì host phụ trả 3xx/404, CSP `img-src 'self'` chặn, hoặc Cloudflare Access trả trang đăng
nhập (HTML) - thành ảnh vỡ chỉ thấy trên production.

- Mọi app/host dùng package `MUST` phục vụ được mọi tệp package tham chiếu, bằng MỘT trong hai cách:
  (a) chép lúc dựng từ MỘT nơi gốc duy nhất (script chép của từng app, sản phẩm chép nằm trong `.gitignore`), hoặc
  (b) package trỏ URL tuyệt đối tới một nơi duy nhất (vd. `https://cdn.tsumind.com/...`) và nơi đó có trong CSP `img-src`/`font-src`
  của MỌI host dùng package.
- Script chép `MUST` chép theo thư mục mà package tham chiếu, không theo danh sách tay rời rạc dễ sót.
- `MUST` có test quét nguồn chạy trong CI: dò mọi thư mục gốc mà mã package tham chiếu, chạy script chép của từng app, đòi đủ tệp ở
  `public/` của app. Test tự phát hiện tham chiếu mới, không dùng danh sách tay. Mẫu:
  [`templates/shared-assets/shared-assets.test.ts`](../templates/shared-assets/shared-assets.test.ts).
- Chẩn nhanh ảnh vỡ trên host phụ: `curl -s -o /dev/null -w '%{http_code}' https://<host>/<đường ảnh>` (3xx/4xx = thiếu tệp hoặc bị
  chuyển hướng), rồi xem CSP `img-src` của host. `MUST NOT` in URL chuyển hướng của Cloudflare Access (chứa JWT trạng thái).

### 2.2. Ảnh bên thứ ba trong phiên đăng nhập (từ v3.3.0, phiếu HD-0215)

Thư viện xác thực (vd. next-auth) MẶC ĐỊNH chép ảnh hồ sơ của GitHub/Google vào phiên. Host có CSP chặt (`id.`, `console.`) chặn ảnh đó
thành ảnh vỡ; host có CSP lỏng thì hiện được, nhưng trình duyệt người dùng gọi thẳng bên thứ ba.

- Phiên đăng nhập `MUST NOT` mang URL ảnh của nhà cung cấp danh tính (`picture`, `image`, `avatar_url`). Xoá ở callback `jwt` (mọi lượt, để
  cookie đã phát được ghi lại sạch ở lượt đi qua route `/api/auth/*` hoặc middleware) VÀ ở callback `session` (chặn ngay cả khi cookie cũ chưa
  ghi lại, vd. chỉ đọc phiên trong Server Component). Avatar dùng ảnh tự lưu trữ.
- `MUST NOT` nới `img-src` của cổng xác thực/điều hành (thêm `https:` hay miền GitHub/Google) để chữa ảnh vỡ.
- `MUST` có test: hàm bỏ ảnh; callback gọi hàm đó TRƯỚC nhánh `return` sớm của lần đăng nhập đầu; `img-src` của host chặt không chứa
  `https:` trần. Mẫu: repo tsumind `apps/frontend-main/lib/sessionAvatar.ts`, `test/sessionAvatar.test.ts`.
- Component dùng chung nhận URL ảnh từ phiên hoặc CSDL `MUST` được thử trên host có CSP CHẶT NHẤT, không chỉ app chính.

| Dấu hiệu | Nguyên nhân | Cách sửa |
| --- | --- | --- |
| `curl` ảnh trên host phụ trả 3xx/404 | Thiếu tệp tĩnh trên host | Chép lúc dựng (mục 2.1) |
| `curl` trả 200, console báo `violates ... img-src`, URL là miền ngoài | Ảnh bên thứ ba trong phiên/CSDL | Bỏ ở nguồn, dùng ảnh tự lưu trữ |
| Cùng trang có avatar lành và avatar vỡ | Hai component lấy ảnh từ hai nguồn | Dồn về một nguồn |

---

## 3. Quy tắc áp dụng cho cả hai hình trạng

### 3.1. Đặt tên

- **Thư mục và file thường**: `kebab-case` (`user-profile/`, `date-format.ts`).
- **File markdown quy ước**: `UPPER_SNAKE.md` (`ARCHITECTURE.md`, `SECURITY.md`).
- **Biến và hàm**: `camelCase`, tên nói rõ việc (`formatDateVN()`, `loadTokens()`).
- **Hằng số**: `UPPER_SNAKE_CASE`.
- **Class và component**: `PascalCase`.
- **Hàm xử lý tiếng Việt**: tiền tố `vi` (`viNormalizeText()`) theo
  [`SEARCH_AND_FILTER.md`](SEARCH_AND_FILTER.md) mục 3.2.
- C#, C++, Java, Go theo chuẩn của ngôn ngữ, nhưng giữ nguyên ngữ nghĩa tên.
- `MUST NOT` viết tắt mơ hồ: `d`, `tmp2`, `handleIt`, `data2`.

### 3.2. Tổ chức mã

- **Mỗi file một trách nhiệm.** File vượt **400 dòng** `MUST` được cân nhắc tách.
- Hàm dùng chung ở **từ 2 nơi trở lên** `MUST` chuyển vào `src/utils/`,
  `src/services/`, hoặc package dùng chung. `MUST NOT` copy-paste.
- Mọi giá trị màu, cỡ chữ, khoảng cách `MUST` truy ngược được về
  `tokens/design-tokens.json`.

### 3.3. Vị trí bắt buộc

| Thứ này | Luôn nằm ở |
| --- | --- |
| Bộ quy ước | `.standards/` ở gốc repo, chỉ-đọc |
| Điều phối phiên | `logs/` ở gốc repo, được commit |
| Tài liệu riêng của repo | `docs/` ở gốc repo |
| Sản phẩm build | Trong `.gitignore`, không bao giờ commit |
| Secret | `.env` cục bộ hoặc kho secret của nền tảng - không bao giờ trong repo |
| Tài sản nhận diện của repo | `assets/brand/` ở gốc repo (bản gốc và biến thể) |
| Tài sản nhận diện đã sinh, web | `public/` của từng app - **sản phẩm sinh ra**, `MUST NOT` sửa tay |
| Luồng xác thực | `src/features/auth/` (hình trạng A) hoặc `packages/auth/` (hình trạng B) |
| Trang tài khoản, hồ sơ | `src/app/tai-khoan/` theo đường dẫn ở [`AUTH_AND_ACCOUNT.md`](AUTH_AND_ACCOUNT.md) mục 13.1 |
| Component bảng dùng chung | `packages/ui/src/components/DataTable/` theo [`DATA_TABLE.md`](DATA_TABLE.md) mục 11 |

---

## 3.1. Clean Codebase - không mã thừa, không tệp rác (từ v3.1.0)

- `MUST NOT` commit: mã chết (hàm/lớp/tệp không ai gọi), khối mã bị chú thích bỏ, `console.log`/`print` gỡ lỗi,
  tệp tạm (`*.bak`, `*.orig`, `tmp/`, `test-results/`, `coverage/`, ảnh chụp thử), thư mục rỗng, phụ thuộc không dùng.
  Ý tưởng chưa làm ⇒ issue hoặc phiếu, không để mã nửa vời.
- Cổng `MUST` trong CI (chặn merge), chọn theo ngôn ngữ, 0 đồng:

  | Ngôn ngữ | Mã chết / phụ thuộc thừa |
  | --- | --- |
  | TypeScript/JS | `knip` |
  | Rust | `cargo clippy -D warnings` + `cargo machete` |
  | Dart/Flutter | `dart analyze --fatal-infos` (bật `unused_*`), `dart pub deps` rà tay mỗi bản |
  | Python | `ruff` (F401, F841) + `vulture` |
  | C#/.NET | `dotnet build -warnaserror` (IDE0051, IDE0052) |

- Tệp rác bị bắt bằng `.gitignore` theo [`GITIGNORE_POLICY.md`](GITIGNORE_POLICY.md) + `git status --porcelain` sạch sau
  build trong CI. Tên tệp/thư mục theo mục 3, một trách nhiệm mỗi tệp.

## 4. Bộ quy ước và token trung tâm

Bộ `docs/` chuẩn, `tokens/` và `templates/` đặt tại repo trung tâm
**`tsumind-org/tsumind-standards`** (Public). Repo con lấy về bằng
`scripts/sync-standards.sh` - xem [`SYNC.md`](SYNC.md).

Đổi một mã màu ở trung tâm, chạy đồng bộ, toàn hệ sinh thái cập nhật. `MUST NOT`
chép tay file quy ước giữa các repo con.
