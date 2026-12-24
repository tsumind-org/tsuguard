# ADR-0041: Mức chuẩn công cụ chung của hệ - ghim chính xác, N/N-1, nâng định kỳ, mức tối thiểu bảo mật

- **Trạng thái**: CHẤP THUẬN (chủ dự án 18/12/2026)
- **Nguồn**: thảo luận với chủ dự án 18/12/2026, số đo cùng ngày khi chuyển TsuLich từ laptop LM về máy chính
- **Liên quan**: ADR-0004 (Dependabot), ADR-0018 (tự chọn phương án), `docs/LANGUAGE_SELECTION.md`, `docs/SECURITY_BASELINE.md`,
  `docs/DISK_AND_WSL_SAFETY.md` mục 6

## 1. Bối cảnh (số đo 18/12/2026)

Bộ quy ước chưa có quy định nào về phiên bản công cụ. Mỗi repo tự ghim:

| Công cụ | Các bản đang dùng |
| --- | --- |
| Flutter | 3.47.8 (tsuscan, tsutmylink, tsulink, app-la-ban), 3.47.9 (lotus-share), 3.50.1 (qulythuchi), 3.50.2 (app-lich) |
| Rust | 1.97.1, 1.99.1, `stable` không ghim (tsucwico) |
| JDK | 17, 21 |
| Node | `24` (chỉ bản lớn), 24.19.0, 26.15.0 |

Hệ quả: máy agent giữ 4 bản Flutter SDK (mỗi bản 1,5-2 GB) và 2 bản JDK. Repo ghim `stable` dựng ra trình biên dịch khác
nhau theo ngày, nên bản dựng không tái lập được. Khi một bản có lỗ hổng, không có chỗ nào cho biết repo nào đang dính.

## 2. Quyết định

1. **Một nguồn sự thật**: `docs/toolchains.json`, đồng bộ xuống mọi repo con ở `.standards/docs/toolchains.json`. Mỗi công cụ
   có `chuan` (N), `truoc` (N-1), `nang_ngay`, `toi_thieu_bao_mat`. Phạm vi hiện tại: Flutter, Rust, Node, JDK.
2. **Ghim chính xác** bằng tệp gốc của công cụ: `rust-toolchain.toml`, `.nvmrc`, `flutter-version`/`FLUTTER_VERSION` trong CI,
   `java-version`. `MUST NOT` ghim trôi (`stable`, `beta`, `nightly` trần, `lts/*`, chỉ bản lớn của Node, `latest`).
   JDK so theo bản lớn (21, 17).
3. **Cửa sổ N/N-1 có hạn**: repo ghim N hoặc N-1 thì đạt. Lệch hoặc ghim trôi: cổng `LƯU Ý` tới hết ngày liền trước hạn chót
   `nang_ngay + han_ngay` (30 ngày), `TRƯỢT` từ đúng ngày hạn chót (LO-0064). Repo đang giữa một đợt phát hành không phải đổi công cụ giữa chừng: hạn 30 ngày đủ cho một vòng phát hành.
4. **Mức tối thiểu bảo mật**: khi một bản có lỗ hổng nghiêm trọng (CVE, advisory của nhà cung cấp), phiên điều phối ghi
   `toi_thieu_bao_mat`. Repo dưới mức này `TRƯỢT` ngay, không có hạn chờ, ngoại lệ không miễn được.
5. **Ai nâng, nâng thế nào** (phiên điều phối bộ quy ước):
   - Mỗi tháng rà bản phát hành và advisory của các công cụ trong tệp; vá bảo mật thì làm ngay khi biết.
   - Bản phát hành thường phải ra được ít nhất `cho_ngay` (7) ngày mới được làm mức chuẩn: tấn công chuỗi cung ứng thường bị phát
     hiện và gỡ trong vài ngày đầu. Bản vá bảo mật không phải chờ.
   - Thử trên 1-2 repo ít rủi ro trước, rồi mới nâng `chuan` và gửi phiếu `HD` cho mọi repo dùng công cụ đó.
   - Nâng bản lớn (Flutter 3 ⇒ 4, JDK 21 ⇒ 25, Node LTS mới) là một Phase riêng có ADR, không gộp vào đợt định kỳ.
6. **Ngoại lệ phải khai**: `.tsu/toolchain-ngoai-le.json` của repo, mỗi mục `cong_cu`, `ban`, `ly_do`, `het_han` (bắt buộc). Dùng cho
   repo fork bị upstream ràng buộc hoặc lý do kỹ thuật có thật. Cổng in ngoại lệ mỗi lần chạy; hết hạn thì xét như lệch.
7. **Chỉ thống nhất công cụ, không thống nhất thư viện**: thư viện của từng dự án (pub, npm, crate) giữ lockfile + Dependabot +
   cổng quét lỗ hổng riêng (ADR-0004); ép cùng bản thư viện giữa các dự án sinh xung đột nhiều hơn là gỡ. Ngoại lệ: thư viện dùng
   chung của hệ (`tsumind_ui`) và mức tối thiểu bảo mật.
8. **Máy agent cài một bản cho mỗi mức**: bộ công cụ cài ở `~/.local/opt/<công cụ>` (hoặc `~/.local/opt/<công cụ>-<bản>` khi giữ
   song song N và N-1), tải từ nguồn chính thức có đối chiếu SHA-256 (Flutter), `rustup`, `nvm` (có kiểm checksum). Bản không còn
   repo nào ghim thì dọn theo `DISK_AND_WSL_SAFETY.md` mục 6.
9. **Trao đổi cơ chế hai chiều với UBND** (chủ dự án 18/12/2026): repo UBND (`xanuicam/*` và các org khách) tự quản bộ quy tắc riêng
   nên chỉ nhận **phiếu khuyến nghị**, không bị cổng này ép. Ngược lại, cơ chế tốt của bộ quy tắc UBND (hook điều phối, bảng phân
   việc...) được phiên điều phối rà và đưa vào bộ quy ước TsuMIND khi phù hợp. Mỗi lần trao đổi ghi phiếu `KN`.

## 3. Thực thi

- Cổng `scripts/check-toolchain.py`, gọi ở mục 5p của `check-standards.sh`; test `scripts/test-check-toolchain.sh` chạy trong CI.
- Mức chuẩn đầu tiên (18/12/2026): Flutter 3.50.3 (N-1 3.50.2), Rust 1.100.1 (N-1 1.99.1), Node 26.15.0 (N-1 26.14.0), JDK 21 (N-1 17).
  Hạn chót cho mọi repo: **17/01/2027** (từ ngày này cổng `TRƯỢT`).
- Nâng lần 1 (24/12/2026, `v13.129.0`): Node 26.15.1, N-1 26.15.0, hạn chót 23/01/2027. Mức tối thiểu bảo mật 26.15.0, vì bản đó vá bốn lỗ hổng mức High
  (CVE-2026-143941, 143942, 143943, 143948 ở `http2`, `tls`, `crypto`). Đã chạy thử ở `tsumind` trước.
- Mẫu trong `templates/` của bộ quy ước `MUST` theo mức chuẩn ngay trong PR nâng mức: repo trung tâm quét bằng
  `check-toolchain.py --mau`, không hạn chờ (LO-0064).
- Phiếu `HD` gửi mọi repo đang lệch; phiếu khuyến nghị gửi UBND.

## 4. Hệ quả

- Được: bản dựng tái lập được; biết ngay repo nào dính lỗ hổng công cụ; máy agent bớt nhiều bản SDK trùng; agent chuyển giữa
  các dự án không phải cài lại công cụ.
- Mất: mỗi tháng phiên điều phối tốn một lượt rà; repo phải nâng công cụ trong 30 ngày kể cả khi đang bận việc khác.
- Rủi ro: nâng đồng loạt làm gãy bản dựng. Giảm bằng N-1, chờ 7 ngày, thử trước trên 1-2 repo, và bản lớn đi Phase riêng.
