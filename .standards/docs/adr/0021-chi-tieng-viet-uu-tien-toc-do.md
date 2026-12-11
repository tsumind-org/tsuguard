# ADR-0021: Sản phẩm chỉ làm tiếng Việt cho tới khi có người dùng ổn định; tốc độ xây dựng là tiêu chí ưu tiên, chỉ cắt lãng phí

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 04/12/2026
- **Người quyết định**: chủ dự án (chốt 3 lựa chọn ngày 04/12/2026, phiên điều phối)
- **Liên quan**: `PRODUCT_POLICY.md` mục 1 (thay quy tắc "tối thiểu vi + en" từ v3.x), `AGENT_PROTOCOL.md` mục 6.5, ADR-0008
  (không telemetry), ADR-0009 (thứ tự nền tảng), ADR-0018 (tự chọn phương án), `SECURITY_BASELINE.md` mục 12.4, phiếu `HD-0018`

## 1. Bối cảnh

- `PRODUCT_POLICY.md` mục 1 bắt mọi sản phẩm có tối thiểu **tiếng Việt + tiếng Anh**, dò ngôn ngữ hệ thống, dự phòng EN rồi VI, test
  khởi động `vi`/`en`/`ja`. Website có `hreflang` vi/en, màn mua có văn bản vi/en.
- Mỗi tính năng phải viết, dịch, rà soát hai bộ chuỗi, chụp ảnh cửa hàng hai ngôn ngữ, viết ghi chú phát hành hai lần. Toàn hệ chưa có
  người dùng thật (`NAMING_CONVENTION.md` mục 21). Người dùng mục tiêu giai đoạn đầu là người Việt.
- Chủ dự án yêu cầu (04/12/2026): mọi lập trình viên/agent ưu tiên hoàn thiện **một ngôn ngữ là tiếng Việt**; khi sản phẩm đã phát hành
  thương mại và có người dùng ổn định thì agent mới gợi ý kế hoạch thêm ngôn ngữ; bộ quy ước đặt **tốc độ xây dựng/phát triển/build/chạy
  lệnh** làm tiêu chí ưu tiên.
- Ràng buộc: sản phẩm không telemetry (ADR-0008), nên không đếm người dùng từ trong app được. Repo fork (Lotus Share từ LocalSend, TsuFiles
  từ Filee, TsuTramon từ TrafficMonitor) kế thừa bản dịch của upstream.

## 2. Các phương án đã cân nhắc

| Phương án | Ưu | Nhược |
| --- | --- | --- |
| A. Giữ vi + en cho mọi sản phẩm | Sẵn sàng thị trường quốc tế | Mỗi tính năng tốn thêm một vòng dịch, rà soát, chụp ảnh; không có người dùng EN để đáng công |
| B. Sản phẩm mới chỉ vi, bản đã phát hành giữ vi/en làm ngoại lệ | Không động vào bản cũ | Hệ có hai chuẩn; bản cũ vẫn phải dịch mọi chuỗi mới |
| C. Mọi sản phẩm chỉ vi; bản đã phát hành gỡ EN dần ở lần phát hành kế | Một chuẩn; bỏ công dịch ngay; gỡ EN không chen hàng đợi | Phiếu con cho từng repo |
| D. Như C nhưng gỡ EN ngay đồng loạt | Gọn nhất | Tốn công đồng loạt, chen vào hàng đợi các repo |

Về chuỗi giao diện: viết thẳng trong mã nhanh hơn chút lúc viết, nhưng khi thêm ngôn ngữ phải rút chuỗi ra khắp mã. Giữ **một tệp chuỗi
`vi`** (ARB/`.resx`/JSON) tốn gần như không gì (Flutter `gen-l10n` tự sinh) và thêm ngôn ngữ chỉ là thêm một tệp.

Về tốc độ: cho tốc độ đứng trên cổng bảo mật/test thì đi ngược `SECURITY_BASELINE.md` 12.4 và sinh lỗi phải sửa lại (chậm hơn về sau).

## 3. Quyết định

Chọn **C** + **một tệp chuỗi `vi`** + **tốc độ chỉ cắt lãng phí** (chủ dự án chốt cả ba theo đề xuất, 04/12/2026).

### 3.1. Một ngôn ngữ: tiếng Việt (MUST)

1. Mọi sản phẩm (app, tool, phần mềm, trò chơi, website sản phẩm, website chính `tsumind.com`) `MUST` chỉ có **tiếng Việt** cho tới khi
   có Phase "thêm ngôn ngữ" được chủ dự án duyệt (mục 3.3). Lần chạy đầu luôn tiếng Việt, không dò ngôn ngữ hệ thống; không mục "Ngôn
   ngữ" trong Cài đặt; website không `hreflang`, không trang `/en`; hồ sơ cửa hàng, winget, Scoop đặt ngôn ngữ mặc định `vi-VN`.
2. Chuỗi giao diện `MUST` nằm trong **một tệp chuỗi `vi`** của khuôn nền tảng (ARB, `.resx`, JSON i18n, `.ts` Qt...); `MUST NOT` viết
   cứng trong mã. Không tạo tệp ngôn ngữ thứ hai.
3. Định danh kỹ thuật (mã, khoá, nhánh, `type(scope)` commit, định danh gói) giữ tiếng Anh theo `NAMING_CONVENTION.md` mục 20. Tài liệu và
   trao đổi vẫn tiếng Việt (mục 6.4 `AGENT_PROTOCOL.md`).
4. Trường bắt buộc tiếng Anh của bên thứ ba (khuôn manifest chỉ nhận ASCII, khai báo pháp lý của cửa hàng chỉ có bản tiếng Anh) điền tối
   thiểu đúng yêu cầu của bên đó; đó không phải "ngôn ngữ thứ hai" của sản phẩm.

### 3.2. Sản phẩm đã phát hành có vi/en: gỡ EN dần

1. **Lần phát hành kế** của từng sản phẩm: tiếng Việt thành mặc định, bỏ dò ngôn ngữ hệ thống và mục chọn ngôn ngữ, gỡ tệp chuỗi EN, gỡ
   `hreflang`/trang `/en` của website, đổi hồ sơ cửa hàng sang `vi-VN`. Từ ngày nhận phiếu con, chuỗi mới **không** dịch EN.
2. Lựa chọn ngôn ngữ người dùng đã lưu là `en` ⇒ coi như "tiếng Việt" (không lỗi, không hỏi lại).
3. **Ngoại lệ repo fork**: bản dịch kế thừa nguyên văn từ upstream được **giữ** (xoá thì mỗi lần gộp upstream xung đột hàng loạt - cùng
   lý do ngoại lệ 3 ở `AGENTS.md` mục 7.1). Fork vẫn `MUST` đặt tiếng Việt làm mặc định, chuỗi fork tự thêm chỉ viết tiếng Việt, website
   và hồ sơ cửa hàng của fork chỉ tiếng Việt.
4. Không gỡ EN trong một PR trộn tính năng; PR riêng `refactor(i18n): ...`.

### 3.3. Khi nào gợi ý thêm ngôn ngữ (agent đề xuất, chủ dự án duyệt)

Không telemetry (ADR-0008) nên chỉ dùng số liệu công khai/cửa hàng: lượt tải GitHub Releases (`gh api .../releases --jq
'.[].assets[].download_count'`), Partner Center, Play Console, winget/Scoop. Agent `MUST` gợi ý lập Phase `⏰ Thêm ngôn ngữ <x>` vào
`docs/PLAN.md` của repo (kèm số liệu đo được, ngôn ngữ đề xuất, ước lượng công) khi **đủ cả ba**:

1. sản phẩm đã phát hành thương mại (có kênh Ủng hộ chạy thật, `PRODUCT_POLICY.md` mục 3);
2. **3 tháng liên tiếp** mỗi tháng >= **1.000 lượt cài/tải mới** cộng mọi kênh;
3. có tín hiệu nhu cầu ngôn ngữ: >= **20 %** lượt tải từ ngoài Việt Nam (số liệu cửa hàng theo quốc gia), hoặc yêu cầu ngôn ngữ từ người
   dùng qua kênh hỗ trợ.

Kiểm tại mỗi lần rà soát trước phát hành MINOR/MAJOR. Thiếu quyền đọc số liệu cửa hàng ⇒ ghi `[OWNER]` xin số liệu, không tự tạo token.
Ngưỡng do chủ dự án chỉnh; agent không tự thêm ngôn ngữ khi chưa có Phase được duyệt.

### 3.4. Tốc độ xây dựng là tiêu chí ưu tiên - chỉ cắt lãng phí (MUST)

1. Thứ tự tiêu chí chọn phương án (`AGENT_PROTOCOL.md` 6.5 điểm 1) thành: **bảo mật > đúng đắn > tốc độ xây dựng/phát triển > bền vững >
   hiệu năng > chi phí 0 > đơn giản**.
2. "Tốc độ" nghĩa là **bỏ việc thừa**: ngôn ngữ thứ hai, nền tảng đang dừng (ADR-0009), build/test lặp lại không đổi đầu vào, bước tay
   làm được bằng lệnh; và **làm nhanh việc cần**: cache phụ thuộc/build trong CI, build tăng dần, chạy test theo phạm vi thay đổi khi làm
   việc rồi chạy đủ trước PR, lệnh song song khi độc lập, công cụ nhanh tương đương (vd. `ripgrep`, `uv`, `pnpm`), `nang` cho build nặng.
3. `MUST NOT` lấy tốc độ làm lý do bỏ cổng bảo mật, test bắt buộc, ký phát hành, tiêu chí nghiệm thu, hay cắt phạm vi Phase (CLAUDE.md máy,
   mục "Tiết kiệm chỉ cắt lãng phí"; `SECURITY_BASELINE.md` 12.4).

## 4. Hệ quả

**Tích cực:** mỗi tính năng bớt một vòng dịch, rà, chụp ảnh, ghi chú phát hành; checklist ngắn hơn; một chuẩn cho cả hệ; mở ngôn ngữ sau
này chỉ thêm một tệp chuỗi.

**Tiêu cực và chi phí phải trả:** người dùng không đọc tiếng Việt không dùng được sản phẩm cho tới khi có Phase thêm ngôn ngữ; công gỡ EN ở
các repo đang có vi/en (làm theo lần phát hành kế, không chen hàng đợi).

**Việc phát sinh cần làm:**
- [x] `PRODUCT_POLICY.md` v6.0.0 mục 1, 4 (bảng huy hiệu, bỏ từ v7.0.0 - ADR-0030), 5.1, 8; `AGENT_PROTOCOL.md` 6.5; ADR-0009 mục 2.2 điểm 4; `APPLE_CICD.md`; `NAMING_CONVENTION.md`
      mục 3.3, 11.6; `AGENTS.md` mục 2.
- [x] Phiếu `HD-0018` + phiếu con ở các repo đang có vi/en.
- [ ] 👤 Chủ dự án thêm một dòng vào `~/.claude/CLAUDE.md` (agent không tự sửa tệp đó).

## 5. Đường lùi

Chủ dự án duyệt Phase "thêm ngôn ngữ" cho từng sản phẩm (mục 3.3), hoặc thay ADR này. Vì chuỗi luôn nằm trong tệp chuỗi, thêm lại EN chỉ là
thêm một tệp dịch + bật lại dò ngôn ngữ; bản EN cũ còn trong lịch sử git.
