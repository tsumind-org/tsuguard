# ADR-0038: "Đồng hành" thay "Ủng hộ" trên bề mặt người dùng thấy; trang `tsumind.com/ung-ho` thành "Mời tác giả ly cà phê"

- **Trạng thái**: ĐÃ BÃI BỎ 23/12/2026 bởi [ADR-0047](0047-khong-nhan-tien-ung-ho.md). Trước đó: ĐÃ CHẤP NHẬN - chủ dự án yêu cầu trực tiếp 16/12/2026 ở phiên bộ quy ước (phiếu `HD-0227`), gộp phiếu `HD-0225` (ngoại lệ
  GitHub Sponsors). Bộ quy ước `v13.102.0`
- **Ngày**: 16/12/2026
- **Sửa đổi**: 17/12/2026 - mục 2.2 (nội dung chuyển khoản có mã đối soát, tải QR dạng JPG, ô "Tùy tâm" tự cập nhật +
  thanh kéo), chủ dự án yêu cầu trực tiếp cho `tsumind.com/ung-ho`, phiếu `HD-0236`, mã ở `tsumind-org/tsumind#713`. Bộ quy ước `v13.104.0`
- **Sửa một phần**: [ADR-0030](0030-go-pro-chi-ung-ho-mo-ngoai-app-qua-modal.md) mục 3 điểm 2 (tên nút, modal), [ADR-0036](0036-khong-dan-lien-ket-github-tren-be-mat-nguoi-dung.md)
  mục 2 (một ngoại lệ đích danh)
- **Liên quan**: `PRODUCT_POLICY.md` mục 3, 3.7, 3.10; `templates/UNG_HO_VA_MO_NGOAI_APP.md`; `templates/legal/TERMS_OF_USE.md`

## 1. Bối cảnh

Chủ dự án 16/12/2026 (nguyên ý): mọi sản phẩm dùng chữ **"Đồng hành"** thay "Ủng hộ" để người dùng thấy thân thiện, dễ gửi đóng góp hơn; nút
"Đồng hành" dẫn tới trang `tsumind.com/ung-ho` có đủ VietQR, PayPal, GitHub Sponsors; trang đó tái cấu trúc thành "Mời tác giả ly cà phê", có
mức "Mời" chọn nhanh, mã VietQR tự điền số tiền, hoạt ảnh thân thiện.

Hai chỗ vướng: chữ "Ủng hộ" là nguyên văn bắt buộc ở `PRODUCT_POLICY.md` 3.7 và mẫu modal; ADR-0036 cấm mọi liên kết tới tài khoản GitHub
của hệ, kể cả `github.com/sponsors/nguyentrangtinhsu` (website đang giữ bằng miễn trừ tạm `GHLINK-EXCEPTION` hạn 13/06/2027, phiếu `HD-0225`).

## 2. Quyết định

### 2.1. Chữ "Đồng hành"

1. Trên **bề mặt người dùng thấy** (giao diện app, website, cửa hàng, README hướng tới người dùng, ghi chú phát hành) chữ gọi việc góp tiền tự
   nguyện là **"Đồng hành"**: nút "Đồng hành", "trang đồng hành", "kênh đồng hành". `MUST NOT` dùng "Ủng hộ"/"ủng hộ" cho việc này ở mã và chuỗi
   mới; chuỗi cũ đổi ở bản phát hành kế của từng repo (phiếu con `HD-0227.<repo>`).
2. **Không đổi lớp máy**: đường dẫn `https://tsumind.com/ung-ho?app=<slug>` GIỮ NGUYÊN vì bản app đã cài đang mở đúng địa chỉ này; tên định
   danh trong mã (`UngHo*`, `ung-ho.json`, `/api/ung-ho/vietqr`), `FUNDING.yml`, mẫu nhận diện "kênh ủng hộ" của công cụ duyệt PR không đổi.
3. **Văn bản pháp lý** (Điều khoản, Quyền riêng tư, hồ sơ thuế/TMĐT) được viết "đồng hành (ủng hộ tự nguyện)" để rõ bản chất. Quy tắc gọi đúng
   tên (`PRODUCT_POLICY.md` 3.7.4) giữ nguyên: là đóng góp tự nguyện, không đổi lấy gì; vẫn cấm "mua", "gói", "thành viên", "phi lợi nhuận",
   "khấu trừ thuế".

### 2.2. Trang `tsumind.com/ung-ho` (hợp đồng nội dung, repo website chính làm)

| Vùng | Yêu cầu |
| --- | --- |
| Đầu trang | Bỏ dòng "Hệ sinh thái TsuMIND". Tiêu đề **"Mời tác giả ly cà phê"** + biểu tượng ly cà phê có hoạt ảnh |
| Lời dẫn (nguyên văn) | "Tất cả công cụ tại TsuMIND đều miễn phí và không quảng cáo khó chịu. Nếu các tiện ích này giúp tiết kiệm thời gian của bạn, hãy mời mình một ly cà phê để có thêm động lực duy trì server nhé!" |
| Khung cảnh báo cũ | Bỏ khối "Trang này là nơi duy nhất công bố kênh ủng hộ..." |
| Chuyển khoản ngân hàng (VietQR) | Ảnh mã QR kèm logo VietQR chính thức; nút **"Tải QR về máy"** tải ảnh **JPG** (mở được ở thư viện ảnh mọi điện thoại; SVG thì không) vẽ lại từ payload đã qua bước kiểm ở ràng buộc 2: chưa chọn mức ⇒ payload tĩnh ghim trong dữ liệu kênh (kiểm lúc build, cùng dữ liệu với ảnh mã đang hiện), đã chọn mức ⇒ payload dựng từ kênh ghim và kiểm ở trình duyệt. Ảnh nền trắng, vùng lặng 4 ô, kèm dòng chữ ngân hàng, số tài khoản, chủ tài khoản (có số tiền thì thêm số tiền + nội dung) để người nhận ảnh tự đối chiếu. Không tải payload nào chưa qua bước kiểm; bỏ nút "Chép" ở dòng Số tài khoản, Chủ tài khoản (chữ vẫn chọn được) |
| Mã QR kèm số tiền | Mức chọn nhanh: "1 Ly cà phê sữa: 20.000đ", "1 Ly cà phê đặc biệt: 50.000đ", "Tiếp sức duy trì Server: 100.000đ", "Tùy tâm" (ô tự nhập). Bấm một mức ⇒ mã VietQR bên cạnh cập nhật ngay số tiền + nội dung chuyển khoản, không cần bấm thêm. Ô "Tùy tâm" cập nhật mã ngay khi gõ (không nút "Cập nhật mã"), đơn vị nghìn với đuôi cố định `.000đ` (không đoán đơn vị từ số gõ vào), kèm thanh kéo mệnh giá đồng bộ hai chiều với ô (ô giữ đúng số đã gõ, thanh nhảy về nấc gần nhất); vị trí 0 của thanh kéo = chưa chọn (ràng buộc 1) |
| Kênh quốc tế | PayPal (GitHub Sponsors đã bỏ, ADR-0046) |
| Bản chất đóng góp (`MUST`) | Một câu ngắn gần vùng mức chọn nhanh hoặc ở câu hỏi thường gặp: "Đồng hành là tự nguyện, không đổi lấy hàng hoá, dịch vụ hay quyền lợi nào." Không thay lời dẫn của chủ dự án; tên mức ("1 Ly cà phê sữa"...) là lời mời, không phải hàng bán (`PRODUCT_POLICY.md` 3.7.4) |
| Câu hỏi thường gặp | Giữ câu "Làm sao biết đúng tài khoản?" và trả lời thêm cách người dùng tự kiểm: trước khi xác nhận, đối chiếu tên chủ tài khoản app ngân hàng hiện ra với tên in trên trang. Sau khi bỏ khung cảnh báo, đây là chỗ còn lại giúp người dùng nhận ra QR giả |

Ràng buộc `MUST` (điểm 2 sửa 17/12/2026, `HD-0236`; các điểm khác không đổi):

1. **Không chọn sẵn mức nào** (`PRODUCT_POLICY.md` 3.7 điểm 3); không đếm ngược, không câu bêu riếu, không tự bật modal.
2. **Mã VietQR có số tiền dẫn xuất từ kênh đã ghim**: BIN và số tài khoản không bao giờ đến từ request hay tham số; nội dung chuyển khoản do máy
   chủ sinh, chỉ ASCII, ≤ 25 ký tự, dạng `DONG HANH <TÊN> <MÃ ĐỐI SOÁT>` (`<TÊN>` = `TSUMIND`, hoặc tên sản phẩm khi `?app=` hợp lệ; tên dài
   ⇒ `DH <TÊN>`, cắt tên chứ không cắt mã - mã luôn nguyên vẹn ở cuối). Mã đối soát 6 ký tự: 5 ký tự ngẫu nhiên (nguồn ngẫu nhiên mật mã)
   + 1 ký tự kiểm, bảng `23456789ABCDEFGHJKLMNPQRSTUVWXYZ` (bỏ 0/O/1/I), trọng số lẻ mod 32 để bắt mọi lỗi sai một ký tự. Mã chỉ để người
   nhận đối soát sao kê: máy chủ cấp một mã ở lượt chọn mức đầu tiên của mỗi lần tải trang (đổi số tiền sau đó thì trình duyệt dựng lại mã từ kênh ghim, giữ nguyên nội dung), KHÔNG lưu, KHÔNG ghi nhật ký kèm IP/thiết bị, KHÔNG gắn với người dùng hay phiên
   (ADR-0008); trình duyệt kiểm lại (CRC,
   NAPAS, VND, BIN + số tài khoản trùng kênh đã ghim) trước khi vẽ. Bấm nhanh liên tiếp ⇒ chỉ vẽ mã của lần bấm cuối. Lỗi ⇒ báo và chỉ về mã
   không kèm số tiền. Có bản chữ: số tiền, nội dung, số tài khoản luôn hiện để đối chiếu.
3. **Logo VietQR** là nhãn hiệu của NAPAS: dùng đúng tệp và quy định thương hiệu do NAPAS công bố, không vẽ lại, không đổi màu; tự lưu trữ.
   Không tìm thấy quy định cho phép cá nhân dùng ⇒ không đặt logo, giữ chữ "VietQR · NAPAS 247" như hiện nay, ghi lý do vào phiếu.
4. **Hoạt ảnh** (ly cà phê, nhân vật/con vật ngộ nghĩnh): tự lưu trữ, không tải từ CDN lúc chạy (CSP `'self'`); không thư viện có mạng hay
   theo dõi; tài sản tự vẽ hoặc giấy phép cho phép dùng thương mại (ghi nguồn + giấy phép trong repo), không nhân vật có bản quyền của bên khác;
   tắt hoặc thay bằng ảnh tĩnh khi `prefers-reduced-motion`; không nhấp nháy quá 3 lần/giây; tổng dung lượng hoạt ảnh ≤ 150 KB nén. Ưu tiên SVG
   + CSS (không thêm phụ thuộc); dùng Lottie/Rive chỉ khi cần và đạt các điều trên.
5. Chọn phương án hoạt ảnh và bố cục là việc **giao diện**: phiên website hỏi chủ dự án bằng một tệp HTML chứa mọi mẫu (`AGENT_PROTOCOL.md`
   mục 6.5 điểm 4a) trước khi làm.
6. Đạt `ACCESSIBILITY.md`: nút mức là nút thật có `aria-pressed`, vùng chạm ≥ 44×44 px, tương phản ≥ 4.5:1 ở Sáng/Tối, ảnh QR có `alt`.

### 2.3. Ngoại lệ ADR-0036: đúng một liên kết GitHub Sponsors

> **ĐÃ BÃI BỎ 23/12/2026** bởi [ADR-0046](0046-han-che-tiep-can-ma-nguon-va-giay-phep-agpl.md) mục 2.1. Phần dưới chỉ còn giá trị lịch sử.

1. Được hiện liên kết bấm được tới **đúng** `https://github.com/sponsors/nguyentrangtinhsu` (không đường dẫn con, không tham số), kèm biểu tượng
   GitHub, **chỉ** ở trang đồng hành của repo website chính `tsumind-org/tsumind`. Vĩnh viễn, thay miễn trừ tạm của `HD-0225`.
2. App, website sản phẩm và mọi trang khác vẫn theo ADR-0036. App vẫn `MUST NOT` nhúng kênh thanh toán (`PRODUCT_POLICY.md` 3.7 điểm 2).
3. Cổng `check-lien-ket-github.py` tự miễn URL này chỉ khi đủ ba điều: repo đang quét là `tsumind-org/tsumind` (`GITHUB_REPOSITORY` trong CI,
   hoặc `origin` khi chạy máy); tệp hay thư mục tên đúng `ung-ho`/`ungHo`/`dong-hanh`; URL nằm trọn trong cặp nháy cùng loại hoặc cặp
   ngoặc, không ghép chuỗi sát URL, và phần còn lại của dòng không nhắc tên chủ nào của hệ.
   Cổng quét theo dòng nên KHÔNG bắt được URL ghép qua dòng kế hay qua biến (`const u = '<URL Sponsors>'` rồi `u + '/../..'`): người
   rà PR chạm tệp trang đồng hành `MUST` xem mọi chỗ dùng hằng chứa URL này. Cổng in LƯU Ý số
   dòng được miễn. Nơi khác URL này vẫn là vi phạm. Workflow `MUST NOT` tự đặt `GITHUB_REPOSITORY` để được miễn.
4. Tên `nguyentrangtinhsu` vốn đã công khai (tác giả commit, ADR-0032). Tài khoản này là người duyệt PR (ADR-0005) nên `MUST` giữ khoá
   2 lớp bằng passkey/khoá phần cứng; thêm liên kết không đổi quyền nào của nó.

5. Trang GitHub Sponsors `MUST NOT` có bậc tài trợ kèm quyền lợi (`PRODUCT_POLICY.md` 3.7.4); website sản phẩm `MUST NOT` tự thêm kênh này.
## 3. Phương án đã loại

- **Đổi đường dẫn sang `/dong-hanh`**: gãy nút ở mọi bản app đã cài; thêm chuyển hướng thì có hai địa chỉ phải giữ. Chữ người dùng thấy đã đủ.
- **Dấu miễn trừ theo dòng cho Sponsors**: repo nào cũng tự gắn được, trái "chỉ ở trang đồng hành".
- **Nội dung chuyển khoản `UNG HO TSUMIND`**: lệch chữ "Đồng hành" người dùng vừa đọc trên trang.

## 4. Hệ quả

- Mọi repo có nút/chuỗi "Ủng hộ" đổi ở bản phát hành kế (phiếu con). Bản trên Google Play/App Store vẫn không có nút (ADR-0030 mục 3.3).
- Website chính gỡ dòng `GHLINK-EXCEPTION` của GitHub Sponsors sau khi đồng bộ bản này.
- Bỏ khung cảnh báo làm giảm lời nhắc chống lừa đảo trên trang; phần kiểm kỹ thuật (ghim SHA-256, kiểm VietQR lúc dựng và trên trình duyệt) giữ
  nguyên, và câu hỏi thường gặp vẫn chỉ cách nhận ra QR giả.
