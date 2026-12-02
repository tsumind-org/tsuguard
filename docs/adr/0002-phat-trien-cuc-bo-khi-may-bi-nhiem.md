# ADR-0002: Khi máy trạm còn nhiễm mã độc, chỉ phát triển cục bộ: không remote, không token, không khoá ký

- **Trạng thái**: ĐÃ CHẤP NHẬN - thay MỘT PHẦN bởi ADR-0010 (02/12/2026): remote Private, push, CI được phép; khoá ký, build phát hành, Public vẫn cấm
- **Ngày**: 26/11/2026
- **Người quyết định**: chủ dự án (uỷ quyền chọn phương án cho agent, 26/11/2026)
- **Liên quan**: `docs/PLAN.md` mục 0, `docs/INCIDENT-RUNBOOK.md`, `docs/THREAT_MODEL.md` (T-SC1..T-SC4)

## 1. Bối cảnh

Lúc 22:20 ngày 26/11/2026, máy trạm vẫn nhiễm mã độc: `infatica_agent.exe` (sha256 `4F966328…`) giữ 10 kết nối tới
cổng 8886 của các máy chủ proxy bên ngoài, scheduled task `\infatica` bật lại ở mỗi lần đăng nhập, thư mục loader
`lrpjava`/`Precipitator` vẫn còn. Giai đoạn A-C của runbook chưa làm. Agent đã dừng tiến trình, nhưng **không tắt
được task** (cần quyền admin); máy vẫn phải coi là đã bị chiếm quyền.

PLAN mục 0 cấm bắt đầu code trước P-1. Chủ dự án lại yêu cầu tiến hành tối đa và "mọi dữ liệu trên máy không bị đưa
lên internet". Cần một ranh giới rõ: việc gì làm được trên máy này mà không tạo rủi ro chuỗi cung ứng.

- Ràng buộc 0 đồng: không mua thêm máy/dịch vụ.
- Mức phân loại dữ liệu: mã nguồn Tsu Guard sẽ công khai (D0); khoá ký và token là D3.

## 2. Các phương án đã cân nhắc

| Phương án | Ưu | Nhược | Chi phí |
| --- | --- | --- | --- |
| A. Không làm gì đến khi máy sạch | Không rủi ro | Dự án đứng yên | 0 |
| B. Làm đầy đủ: tạo repo GitHub, push, CI, khoá ký | Nhanh | Token GitHub/khoá ký dùng trên máy bị chiếm có thể bị lấy, kẻ tấn công cài mã vào bản phát hành của **phần mềm bảo mật**: đúng rủi ro PLAN mục 0 cảnh báo | 0, nhưng hậu quả nặng |
| C. Phát triển cục bộ: git không remote, không dùng token, không sinh khoá ký, không build bản phát hành | Tiến được P0-P1 (tài liệu, lõi, test) mà không tạo bí mật nào trên máy | Mã viết trên máy bị nhiễm phải rà lại bằng mắt trước khi đưa lên máy sạch | 0 |

## 3. Quyết định

Chọn **C**. Khi chưa đạt cả ba điều kiện "đã cài lại Windows sạch, đã xoay khoá giai đoạn B, P-1 đã tick hết",
mọi phiên trên máy này:

1. `MUST NOT` thêm remote, push, tạo repo GitHub, dùng token (GitHub/Cloudflare/...) cho repo này.
2. `MUST NOT` sinh hoặc đặt khoá ký (minisign/updater, GPG, Authenticode) trên máy; `MUST NOT` build bản phát hành.
3. Được: `git init` cục bộ, viết tài liệu/ADR, viết mã + test (`cargo test` chỉ chạy trên dữ liệu giả), tải phụ thuộc
   công khai có ghim phiên bản (`Cargo.lock`), chạy spike không cần bí mật.
4. Chuyển sang máy sạch theo runbook mục 4: `git format-patch` → **đọc lại bằng mắt từng patch** → áp vào repo
   `git clone` mới; không chép `.git/hooks`, `target/`, `node_modules/`.

## 4. Hệ quả

**Tích cực:** dự án tiến được mà không tạo bí mật mới trên máy bị nhiễm; mọi thay đổi có lịch sử git để rà.

**Tiêu cực:** chưa có CI và chưa có cổng kiểm từ xa; chỉ chạy cổng cục bộ. Phải rà patch thủ công khi chuyển máy.

**Việc phát sinh cần làm:**
- [ ] 👤 Chủ dự án: tắt task `\infatica` bằng PowerShell quyền admin, rồi làm runbook giai đoạn A-C.
- [ ] Khi máy sạch: thay ADR này bằng ADR mới ghi ngày hết hiệu lực, tạo repo theo PLAN mục 0 bước 3.

## 5. Đường lùi

Hết hiệu lực khi P-1 đã tick hết. Nếu phát hiện commit cục bộ bị sửa (so `git log` với nhật ký phiên/AKB), bỏ cả nhánh
và viết lại từ tài liệu trên máy sạch: mất tối đa số công sức của các phiên trên máy này.

## 6. Cập nhật 26/11/2026 - thời hạn dự kiến

Chủ dự án dự kiến ngắt mạng + cài lại Windows vào **02/2027** ⇒ ADR này có hiệu lực khoảng 3 tháng, bao trùm P1-P6
(`docs/PLAN.md` "Lộ trình tới khi xong"). Vì thời gian dài, lượng patch phải rà khi chuyển máy sẽ lớn. Để giảm rủi ro:

- Mỗi Phase là một chuỗi commit nhỏ, thông điệp rõ; **mã băm commit cuối của mỗi Phase ghi vào `logs/STATE.md` và phiên
  AKB** ⇒ khi chuyển máy, đối chiếu để phát hiện commit bị sửa/chèn.
- Đầu mỗi phiên chạy `tsuguard posture`; số phát hiện tăng ⇒ dừng, báo chủ dự án.
- Không thêm phụ thuộc có script build lạ khi chưa đọc (`build.rs`, `postinstall`); ghi lý do thêm vào commit.

