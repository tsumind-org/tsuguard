# ĐỒNG BỘ TRỰC TIẾP GIỮA THIẾT BỊ - TSU LINK (Wi-Fi nội bộ, Bluetooth, mã QR) (v1.2.0)

> **Bắt buộc cho mọi sản phẩm TsuMIND có dữ liệu người dùng** (chủ dự án 25/11/2026, bộ quy ước v7.0.0). Dữ liệu,
> tệp, cài đặt của người dùng **không bao giờ** rời thiết bị để lên internet, máy chủ TsuMIND hay tài khoản của nền
> tảng thứ ba (Google, Apple, GitHub, Microsoft...). Muốn có dữ liệu ở hai thiết bị ⇒ hai app đang mở trên hai thiết bị
> nói chuyện **trực tiếp** qua cùng mạng Wi-Fi/Ethernet, ghép đôi bằng mã QR hoặc so mã số, Bluetooth chỉ để ghép đôi.
> Ký hiệu `MUST`/`SHOULD`/`MAY` theo RFC 2119. Liên quan: [`APP_INTEGRITY.md`](APP_INTEGRITY.md),
> [`PRODUCT_POLICY.md`](PRODUCT_POLICY.md) mục 7, [`SECURITY_BASELINE.md`](SECURITY_BASELINE.md).

| Mục | Giá trị |
| :-- | :-- |
| **Phiên bản** | 1.2.0 - bộ quy ước v13.40.0 (05/12/2026): lời thay khoá chuyển sang chứng thư thứ hai, chứng thư đầu cuối luôn trơn - sửa chuỗi lồng nhau gấp đôi mỗi lần thay ở 1.1.0 (phiếu HD-0031). 1.1.0 - bộ quy ước v13.39.0 (05/12/2026): ghim nhóm khoá lai `X25519MLKEM768`, thay khoá thiết bị không ghép đôi lại (`tsulink` ADR-0009, ADR-0010, phiếu HD-0022). 1.0.2 - bộ quy ước v7.1.1 (26/11/2026): bước cam kết nonce khi so mã số (`tsulink` ADR-0003). 1.0.1: sửa công thức mã 6 chữ số, thứ tự nonce |
| **Nền tảng kỹ thuật** | Giao thức **Lotus v2** của Lotus Share (`tsumind-org/lotus-share` `docs/GIAO-THUC-LOTUS-V2.md`): khám phá multicast, TLS hai chiều, ghim vân tay chứng thư, đã kiểm thật nhiều nền tảng. TsuLink dùng lại và **siết thêm** (mục 2) |
| **Thay thế** | Đồng bộ/sao lưu đám mây (TsuDEV Sync, quyền lợi Pro Q3 cũ) - bỏ từ v7.0.0 |
| **Chi phí** | 0 đồng: không máy chủ, không băng thông internet |

## 1. Luật cứng

| # | Luật |
| :-: | :-- |
| L1 | **Không đi qua internet.** Không máy chủ trung gian, không relay, không STUN/TURN công cộng (kể cả của Google), không API lưu trữ đám mây (Drive, iCloud, OneDrive, Dropbox, GitHub Gist...). Chỉ địa chỉ mạng nội bộ (RFC 1918, link-local, IPv6 ULA/link-local); địa chỉ công cộng ⇒ từ chối kết nối. |
| L2 | **Ghép đôi bắt buộc.** Chỉ thiết bị đã ghép đôi (mục 3) mới đồng bộ được; thiết bị lạ khám phá được nhưng bị bỏ qua. Không có chế độ "tự nhận từ mọi thiết bị". |
| L3 | **Mã hoá + xác thực hai chiều.** TLS 1.3 hai chiều (mTLS), cả hai bên ghim vân tay chứng thư đã ghép đôi. **Không có chế độ `http`** (khác Lotus Share mục 5.2). |
| L4 | **Chỉ nghe khi người dùng mở màn đồng bộ.** Cổng TCP mở khi màn "Đồng bộ thiết bị" đang mở; tự đóng sau 10 phút không hoạt động hoặc khi rời màn. Không dịch vụ nền nghe thường trực. |
| L5 | **Cùng phiên bản.** Hai app `MUST` đều qua cổng phiên bản (`APP_INTEGRITY.md` mục 2); khác lược đồ dữ liệu ⇒ từ chối, nhắc cập nhật. |
| L6 | **Miễn phí cho mọi người.** Không tốn máy chủ (`PRODUCT_POLICY` 7.1 N7); sản phẩm không bán gì (ADR-0030). |
| L7 | **Thư viện chung, không tự viết lại.** Mọi repo dùng thư viện `tsulink` (mục 8); không tự cài đặt mật mã/giao thức. |

## 2. Danh tính thiết bị và vận chuyển

- Mỗi bản cài sinh **một cặp khoá ECDSA P-256** (hoặc Ed25519 nơi thư viện TLS hỗ trợ) và chứng thư X.509 tự ký, giữ
  trong kho khoá của nền tảng (AndroidKeyStore, Keychain, DPAPI/CNG, Secret Service); không xuất được nếu nền tảng cho
  phép. Không dùng RSA 2048 cho TsuLink (Lotus Share giữ RSA của mình để tương thích ngược).
- **Vân tay** = SHA-256 chứng thư DER, hex chữ HOA 64 ký tự (giống Lotus v2 mục 5.1).
- Vận chuyển: TLS 1.3 (rustls), ALPN `tsulink/1`, mTLS bắt buộc, cả hai bên so vân tay đối phương với danh sách đã ghép
  đôi; khác ⇒ đóng kết nối, ghi nhật ký cục bộ (trừ lời thay khoá hợp lệ, gạch "Thay khoá thiết bị" dưới).
- **Trao đổi khoá TLS** (từ v1.1.0): `X25519MLKEM768` (lai hậu lượng tử) ưu tiên, `X25519` dự phòng để nối với bản cũ; không
  nhóm nào khác. `MUST` ghim tường minh danh sách nhóm (rustls: `CryptoProvider.kx_groups`) kèm test khoá danh sách -
  `MUST NOT` dựa vào mặc định của nhà cung cấp TLS (rustls 0.23.48 lặng lẽ đổi mặc định `ring` thành `SECP384R1` trước
  `X25519` qua một bản vá phụ thuộc). Chữ ký chứng thư giữ ECDSA P-256/Ed25519; ML-DSA chờ rustls và nền tảng ổn định.
- **Thay khoá thiết bị** (từ v1.1.0, `tsulink` ADR-0010): xoay định kỳ, nghi lộ khi máy còn trong tay, nâng thuật toán - không
  ghép đôi lại, giữ quyền và con trỏ đồng bộ.
  - **Chứng thư đầu cuối luôn "trơn"** (từ v1.2.0, phiếu HD-0031): chứng thư đầu cuối - chứng thư được ghim, băm ra vân tay,
    ký bắt tay - `MUST NOT` mang phần mở rộng `TsuLinkRotation`; bên kiểm thấy phần mở rộng này ở chứng thư đầu cuối ⇒ từ chối.
    Nhờ vậy mọi vân tay đã ghim đều là của chứng thư trơn, kích thước cố định.
  - Lời thay khoá đi trong **chứng thư thứ hai** của thông điệp Certificate TLS 1.3 ("chứng thư thay khoá", cả vai máy khách lẫn
    máy chủ): chứng thư X.509 tự ký bằng khoá MỚI, SubjectPublicKeyInfo trùng từng byte với chứng thư đầu cuối, mang phần mở rộng
    **không tới hạn** `TsuLinkRotation`, OID `2.25.104718960851444369875132782593149105057` (UUID-OID theo ITU-T X.667, UUID
    `4ec82364-0466-4744-b0e3-88ea1c6df3a1`, bộ quy ước cấp; `MUST NOT` dùng OID khác). RFC 8446 mục 4.4.2 cho phép chứng thư sau
    không chứng thực chứng thư trước (`SHOULD`); bộ kiểm của TsuLink là bộ kiểm ghim riêng, `MUST NOT` dựng đường PKI qua chứng
    thư này.
  - Nội dung DER của phần mở rộng: `v = 1`, `alg` (lược đồ chữ ký, nay `ecdsa-p256-sha256`), `chain` tối đa **4** bước, cũ nhất
    trước. Mỗi bước = **chứng thư đầu cuối (trơn) cũ** DER + `issued_at` (giây Unix) + chữ ký của khoá cũ trên
    `"tsulink-rotate/1" ‖ SHA-256(chứng thư cũ) ‖ SHA-256(SubjectPublicKeyInfo của khoá kế) ‖ issued_at` (8 byte big-endian).
    SubjectPublicKeyInfo của chứng thư ở bước i+1 `MUST` trùng từng byte khoá kế mà bước i đã ký; bước cuối ký đúng
    SubjectPublicKeyInfo của chứng thư đầu cuối đang trình. Thay khoá lần nữa ⇒ chuỗi mới = tối đa 3 bước cuối của chuỗi cũ +
    bước mới (nhúng chứng thư đầu cuối trơn vừa thôi dùng). Mô phỏng 10 lần thay liên tiếp (P-256): chứng thư thay khoá dừng ở
    ~1,9 KB từ lần thứ 4, không tăng nữa (v1.1.0 nhúng chứng thư có phần mở rộng nên gấp đôi mỗi lần, vượt 8 KiB ở lần thứ 5).
  - Trần trước phân tích: thông điệp Certificate quá **2** chứng thư ⇒ từ chối; chứng thư thay khoá quá **10 KiB** hoặc phần mở
    rộng quá **8 KiB** ⇒ từ chối trước khi phân tích; bộ đọc an toàn bộ nhớ + đích fuzz (dữ liệu từ máy chưa tin).
  - Bên kiểm (cả vai máy khách lẫn máy chủ): vân tay chứng thư đầu cuối ĐÃ ghim ⇒ `MUST NOT` phân tích chứng thư thứ hai (bỏ qua,
    giảm bề mặt tấn công). Chưa ghim ⇒ chỉ xét đúng chứng thư thứ hai: kiểm tự ký của nó, SPKI trùng chứng thư đầu cuối, rồi đi
    `chain` từ bước có vân tay ĐANG ghim của thiết bị đó tới khoá của chứng thư đầu cuối; mọi chữ ký đúng (thư viện mật mã của
    nền tảng, không tự viết thuật toán), `issued_at` tăng dần, không ở tương lai quá 1 ngày; khoá đích không phải vân tay đã
    thay/đã gỡ hay của thiết bị khác đã ghép đôi, thuật toán khoá đích thuộc danh sách gạch đầu mục này (không hạ cấp). Sai bất
    kỳ điều gì ⇒ từ chối như vân tay lạ, không nói lý do cho bên kia. Chữ ký bắt tay TLS vẫn chứng minh bên kia giữ khoá MỚI.
    Chỉ vân tay chứng thư đầu cuối được ghim; vân tay chứng thư thay khoá không bao giờ được ghim hay làm gốc chuỗi.
  - Đạt ⇒ chuyển **nguyên tử** trong một lần ghi bền vững của kho thiết bị: vân tay mới nhận tên, ngày ghép đôi, quyền (KHÔNG
    nâng được bằng thay khoá) và con trỏ của vân tay cũ; vân tay cũ vào danh sách **đã thay** (180 ngày, chỉ để từ chối). Tắt
    giữa chừng ⇒ hoặc còn nguyên vân tay cũ, hoặc đã chuyển xong. Vân tay đã thay hoặc đã gỡ `MUST NOT` làm gốc chuỗi.
  - Máy đổi khoá lưu danh tính mới vào kho khoá hệ điều hành TRƯỚC khi dùng (ghi hỏng ⇒ vẫn còn khoá cũ), từ đó chỉ trình
    chứng thư mới; QR/so mã số sau đó dùng vân tay mới (của chứng thư đầu cuối). Danh tính lưu vẫn là HAI khối: "chứng thư" =
    chứng thư đầu cuối DER nối liền chứng thư thay khoá DER (nếu có) + khoá riêng PKCS#8.
  - Mất khoá (cài lại không sao lưu, đổi máy) ⇒ ghép đôi lại; máy mất/bị trộm ⇒ gỡ trên các máy còn lại. Không có khôi phục
    không chứng minh, không có thiết bị thứ ba bảo lãnh.
  - App `MUST` ghi nhật ký cục bộ và hiện cho người dùng mỗi lần một thiết bị đổi khoá ("Điện thoại của An vừa đổi khoá bảo
    mật") - đây là cách duy nhất phát hiện kẻ giữ khoá cũ thay khoá trước chủ thật. Bản cũ không hiểu phần mở rộng ⇒ từ chối
    như vân tay lạ ⇒ app báo "thiết bị X đã đổi khoá, cập nhật app trên máy này" rồi ghép đôi lại.
- Khám phá: dùng chung multicast Lotus v2 (`224.0.0.168:53420`, `ff12::1075:5ea0`, mở socket với `SO_REUSEADDR`/
  `SO_REUSEPORT` như Lotus v2 mục 6), thêm trường `tsulink: {"app": "<ma-san-pham>", "v": 1}`; mỗi app một cổng TCP riêng
  (khai trong trường `port`), không chiếm 53420. Mạng chặn multicast ⇒ dùng địa chỉ trong mã QR (mục 3).

## 3. Ghép đôi (một lần cho mỗi cặp thiết bị, mỗi app)

| Cách | Khi nào | Nội dung |
| :-- | :-- | :-- |
| **Mã QR** (mặc định) | Một bên có camera (điện thoại ↔ máy tính) | Thiết bị A hiện QR `tsulink:1?app=<ma>&fp=<vân tay A>&a=<IP:cổng>[,<IP:cổng>]&t=<mã ghép đôi 128 bit base64url>&exp=<unix>`. B quét, mở mTLS tới A (ghim `fp`), gửi `t`. A kiểm `t` (một lần, hạn **120 giây**), lưu vân tay B; B lưu vân tay A |
| **So mã số** | Hai máy không có camera (PC ↔ PC) | Hai bên kết nối mTLS tạm (ALPN `tsulink-pair/1`). Bên được gọi gửi **cam kết** SHA-256(`tsulink-sas-commit|` ‖ nonce của mình) TRƯỚC, bên gọi gửi nonce, bên được gọi mới mở nonce và bên gọi kiểm cam kết (chặn kẻ đứng giữa thử nonce cho trùng mã); nonce 16 byte ngẫu nhiên; cùng hiện **6 chữ số** = (4 byte đầu, big-endian, của SHA-256(`tsulink-sas|` ‖ vân tay nhỏ hơn ‖ vân tay lớn hơn ‖ nonce của bên vân tay nhỏ ‖ nonce của bên vân tay lớn)) mod 1 000 000, đủ 6 chữ số (như so số của Bluetooth; "nhỏ/lớn" theo thứ tự byte của chuỗi hex chữ HOA). Vector: `tsulink` `conformance/sas-vector-1.txt`. Người dùng xác nhận trùng trên CẢ HAI máy. Lệch ⇒ huỷ |
| **Bluetooth LE** (`MAY`) | Không cùng Wi-Fi ngay lúc đó / tiện hơn quét QR | Trao đúng nội dung QR qua một đặc tính GATT, rồi vẫn so 6 chữ số. **Không** chuyển dữ liệu người dùng qua BLE (băng thông thấp, nền tảng desktop hỗ trợ không đều) |

- Giới hạn: tối đa 5 lần ghép đôi sai/10 phút ⇒ khoá 10 phút. Danh sách thiết bị đã ghép đôi xem/xoá được trong Cài đặt;
  thiết bị không đồng bộ 180 ngày ⇒ tự gỡ.
- Màn ghép đôi nói rõ: dữ liệu đi thẳng giữa hai thiết bị trong cùng mạng, không qua internet.

## 4. Giao thức đồng bộ dữ liệu

- **Mô hình dữ liệu**: CRDT để hai máy sửa ngoại tuyến rồi gộp không mất dữ liệu: **Automerge** (Rust crate
  `automerge`, MIT) cho tài liệu/cây; bảng bản ghi dùng LWW theo **đồng hồ logic lai (HLC)** + bia mộ cho bản ghi xoá.
  Mỗi repo ghi ADR chọn mô hình và quy tắc xung đột của mình.
- **Trao đổi**: giao thức đồng bộ của Automerge (bloom filter + thay đổi còn thiếu) hoặc trao "HLC cao nhất đã thấy" cho
  bảng; gửi phần thay đổi (delta), lặp lại không tạo bản sao (idempotent).
- **Tệp**: chia khối 1 MiB, mỗi khối kiểm BLAKE3, nối lại khi đứt giữa chừng; tệp hoàn tất mới thay thế bản cũ (ghi ra
  tệp tạm rồi đổi tên nguyên tử).
- **Phiên bản lược đồ**: bắt tay trao `schema_version`; khác ⇒ dừng, nhắc cập nhật (L5).
- Mọi thao tác chạy ở luồng nền/isolate; giao diện hiện tiến độ, huỷ được; đứt mạng không làm hỏng dữ liệu cục bộ.

## 5. Nền tảng

| Nền tảng | Trạng thái |
| :-- | :-- |
| Android, Windows, Linux, macOS | Đầy đủ (Lotus v2 đã chạy trên các nền tảng này). Android 13+: quyền `NEARBY_WIFI_DEVICES` khi cần; Windows: tường lửa hỏi lần đầu - giải thích trước khi bật |
| iOS/iPadOS app gốc (sau H1 02/2027) | `NSLocalNetworkUsageDescription`, `NSBonjourServices`, quyền multicast của Apple (H7 `APPLE_CICD.md`) như lotus-share |
| iPhone/iPad bản web/PWA (trước 02/2027) | Trình duyệt không mở cổng nghe, không multicast. Hướng thử: WebRTC DataChannel chỉ dùng ứng viên `host` (`iceServers: []`, không STUN/TURN), trao offer/answer qua mã QR hai chiều trong cùng Wi-Fi. **Thử nghiệm** - phải chạy thật trên Safari iOS (ứng viên mDNS `.local`) trước khi hứa với người dùng; chưa đạt ⇒ chỉ có "Xuất/nhập tệp" (mục 9) |
| Web (máy tính) | Như PWA; app desktop cùng sản phẩm `SHOULD` là đầu kia |

## 6. Bảo mật dữ liệu tại chỗ

- Dữ liệu D2+ (`SECURITY_BASELINE` mục 2) mã hoá khi lưu: SQLCipher/khoá trong kho khoá nền tảng; web dùng khoá
  WebCrypto không xuất được.
- Nhật ký đồng bộ chỉ ghi: thời điểm, vân tay rút gọn, số bản ghi; không ghi nội dung.
- Ứng dụng có khoá app (PIN/sinh trắc) ⇒ màn đồng bộ đòi mở khoá trước.

## 7. Đăng nhập tài khoản không mang dữ liệu

Tài khoản tsumind.com (và đăng nhập qua Google/GitHub/Apple) chỉ để: định danh người dùng, ghi nhận đóng góp,
ghi nhận app đã dùng, chống lạm dụng/truy cập trái phép (`PRODUCT_POLICY` 7.7). **Không** dùng tài khoản
để chuyển hay lưu dữ liệu người dùng. Không xin quyền Drive/iCloud/Photos/Contacts của nhà cung cấp.

## 8. Thư viện `tsulink`

- Repo mới `tsumind-org/tsulink` (công khai, OPEN): crate Rust tách từ lõi Lotus v2 (`lotus-share/packages/core`):
  khám phá, mTLS + ghim, ghép đôi QR/so mã số, khung đồng bộ CRDT, truyền tệp; vector kiểm thử chéo.
- Ràng buộc: Flutter qua `flutter_rust_bridge` (như lotus-share); .NET qua C ABI; Tauri dùng trực tiếp; web/PWA một gói
  TypeScript `@tsumind/link` (WebRTC, mục 5).
- Giao diện chung: màn "Đồng bộ thiết bị" (QR, quét QR, so mã số, danh sách thiết bị đã ghép đôi, tiến độ) trong
  `tsumind_ui` / `@tsumind/ui` - repo không tự vẽ khác.
- Lotus Share vẫn là app chuyển tệp; TsuLink dùng chung khám phá để hai app chạy cạnh nhau (Lotus v2 mục 6).

## 9. Sao lưu và mang dữ liệu đi (miễn phí, thay sao lưu đám mây)

- **Xuất dữ liệu**: định dạng mở (CSV/JSON + tệp gốc) trong một tệp `.tsubak` (zip) do người dùng chọn nơi lưu.
- Mã hoá tuỳ chọn (mặc định BẬT cho dữ liệu D2+): libsodium `crypto_secretstream_xchacha20poly1305`, khoá suy bằng
  Argon2id ≥ 64 MiB / 3 lượt từ mật khẩu chuẩn hoá NFKC - giữ nguyên bộ mật mã và vector đối chiếu chéo 4 ngôn ngữ của
  TsuDEV Sync cũ (`PRODUCT_POLICY` v1.4 mục 7.4) để không viết lại.
- Nút **Xuất dữ liệu** luôn có ở Cài đặt và ở modal khoá/không chính thức (`APP_INTEGRITY.md` I6).

## 10. Kiểm thử bắt buộc

- Ghép đôi: QR đúng ⇒ thành công; QR hết hạn/dùng lại ⇒ từ chối; vân tay giả (MITM với chứng thư khác) ⇒ đóng kết nối;
  so mã số lệch ⇒ huỷ; quá 5 lần sai ⇒ khoá.
- Địa chỉ công cộng ⇒ từ chối (L1); máy chưa ghép đôi ⇒ bị bỏ qua (L2); không có đường `http` (L3); cổng đóng khi rời màn (L4).
- CRDT: hai máy sửa cùng bản ghi ngoại tuyến ⇒ gộp đúng quy tắc ADR; xoá + sửa đồng thời; đứt giữa chừng ⇒ nối lại, không
  nhân đôi; lược đồ khác ⇒ dừng.
- Trao đổi khoá (v1.1.0): hai bản mới thật sự thương lượng `X25519MLKEM768`; bản mới với bản chỉ có `X25519` vẫn nối được;
  test khoá đúng danh sách nhóm đã ghim.
- Thay khoá (v1.2.0): chuỗi đúng (1 và 4 bước) ⇒ nhận, giữ tên/quyền/con trỏ; thay khoá >= 5 lần liên tiếp (máy kia theo kịp
  từng lần) ⇒ kích thước chứng thư thay khoá không tăng sau lần thứ 4; chữ ký sai, `issued_at` lùi hoặc ở tương lai, quá 4 bước,
  quá 8 KiB, gốc là vân tay đã thay/đã gỡ, khoá đích trùng thiết bị khác ⇒ từ chối; chứng thư thứ hai có SPKI khác chứng thư đầu
  cuối, SPKI giữa hai bước liền nhau không khớp, chứng thư đầu cuối mang `TsuLinkRotation`, quá 2 chứng thư ⇒ từ chối; vân tay đã
  ghim + chứng thư thứ hai hỏng ⇒ vẫn nối (không phân tích); tắt giữa lúc chuyển ⇒ không mất trạng thái; vector chéo `tsulink`
  `conformance/rotation-vector-1` (định dạng v1.2.0) cho app ngoài Rust; fuzz bộ đọc phần mở rộng.
- `.tsubak`: xuất rồi nhập lại trên máy khác bằng đúng mật khẩu ⇒ khớp từng byte; sai mật khẩu ⇒ lỗi rõ, không hỏng dữ liệu.

## 11. Triển khai

Phiếu toàn hệ `20261125-SYN1`: (1) gỡ đồng bộ đám mây khỏi mọi repo + lưu trữ (archive) `tsumind-org/tsusync`;
(2) `tsulink` từ lõi Lotus v2; (3) màn chung trong `tsumind_ui`/`@tsumind/ui`; (4) từng app theo đợt ≤ 3 repo, pilot là
app có dữ liệu nhiều nhất (qulythuchi).
