# ADR-0004: Engine phát hiện là B (regex + aho-corasick + bộ luật TOML gitleaks) viết bằng Rust thuần, không nhúng kingfisher

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 26/11/2026
- **Người quyết định**: chủ dự án (uỷ quyền chọn phương án cho agent, 26/11/2026)
- **Liên quan**: `docs/PLAN.md` mục 4 + Phase P0b (P0-2) + P1; `spikes/p0-2-engine/`; `AGENTS.md` B.5 (không AGPL)

## 1. Bối cảnh

`tsuguard-core` cần một engine phát hiện secret chạy trong hook pre-commit (đòi hỏi nhanh), trong daemon (chạy lâu)
và trên Windows/Linux/macOS. Có hai hướng: nhúng **kingfisher** (MongoDB, Rust, Apache-2.0, dùng Vectorscan) hoặc tự
viết engine **B**: lọc từ khoá bằng aho-corasick, sau đó chạy crate `regex` với bộ luật TOML của gitleaks (MIT).
TruffleHog bị loại từ đầu vì AGPL.

## 2. Phương pháp đo (lặp lại được: `spikes/p0-2-engine/README.md`)

- **Độ phủ/báo nhầm:** `gen_corpus.py` sinh 1 000 secret **giả** có hình dạng thật thuộc 25 loại (GitHub có checksum
  CRC32 đúng, AWS, Slack, Stripe, OpenAI, Anthropic, PEM...), cài vào tệp mã giả, cộng thêm 4 000 dòng âm tính (băm,
  UUID, SRI, digest ảnh). Chấm điểm theo cặp (tệp, dòng).
- **Tốc độ:** mã nguồn crate công khai `~/.cargo/registry/src`: 88 614 tệp, 1,7 GB (1,15 GB văn bản). Chỉ đếm số
  phát hiện, không in giá trị. Linux (WSL2, 4 nhân, 11 GB RAM), chạy lần 2 khi cache đĩa đã nóng.
- Phiên bản: kingfisher 2.20.0 (bản phát hành chính thức, đã kiểm sha256), chạy `--no-validate --no-update-check`
  (không gửi gì ra mạng). gitleaks 8.30.1 làm mốc đối chiếu. Engine B dùng `gitleaks.toml` v8.30.1 (sha256 `e163e53b…`).

## 3. Số đo (26/11/2026)

| Tiêu chí | B (spike) | kingfisher 2.20.0 | gitleaks 8.30.1 (mốc) |
| --- | --- | --- | --- |
| Độ phủ trên bộ giả (25 loại) | **92,1 %** | 87,8 % | 92,1 % |
| Báo nhầm trên 4 000 dòng âm tính | 0 | 0 | 0 |
| Quét 1,15 GB (cache nóng) | **8,4-9,8 s (~125 MB/s)** | 9,7-13,5 s | 65-180 s |
| RAM đỉnh | 185-190 MB | 160-188 MB | 135-142 MB |
| Số dòng phát hiện trên mã crate | 569 (100 % nằm trong tập của gitleaks) | 90 (75 trùng B/gitleaks) | 577 |
| Kích thước tệp chạy | **2,15 MB** | 54 MB | - |
| Build Linux | `cargo build` 43 s, Rust thuần | cần cmake + Boost + Vectorscan (C++); máy không có cmake ⇒ phải dùng bản build sẵn | - |
| Luật biên dịch được | 222/222 (sau khi chuyển `{` kiểu Go) | - | - |

Độ phủ theo loại: B/gitleaks trượt `postgres-uri` (0/40), `generic-password` (6/40), `azure-storage` (35/40).
Kingfisher trượt `aws-secret-key` (0/40, cần đi cặp với key id), `private-key` (0/40: nhiều khả năng do nó kiểm cấu trúc
khoá, mà thân PEM giả là byte ngẫu nhiên, không phải khoá hợp lệ; chưa xác minh trong mã nguồn kingfisher) và `generic-password`
(0/40); bù lại nó bắt đủ `postgres-uri` và `azure-storage`.

**Giới hạn của phép đo:** bộ giả có hình dạng bám theo các mẫu công khai nên nghiêng về luật kiểu gitleaks. Chưa đo trên
CredData (bộ dữ liệu có nhãn, P1). Windows MSVC chưa build (ADR-0002: kiểm lại trên máy sạch).

## 4. Các phương án đã cân nhắc

| Phương án | Ưu | Nhược | Chi phí |
| --- | --- | --- | --- |
| A. Nhúng kingfisher | Ít báo nhầm trên mã thật (90 so với 569); kiểm checksum/cấu trúc; bộ luật rộng | Kéo theo Vectorscan C++ (cmake/Boost, rủi ro build MSVC, `unsafe` FFI, trái với `forbid(unsafe_code)`); tệp chạy 54 MB; khó cắt gọn cho hook | 0 |
| B. Tự viết: aho-corasick + `regex` + TOML gitleaks | Rust thuần; 2 MB; nhanh ngang kingfisher; tương thích bộ luật gitleaks người dùng đã quen; kiểm soát hoàn toàn | Báo nhầm nhiều hơn trên mã thật; phải tự thêm kiểm checksum/ngữ cảnh | 0 |
| C. Gọi gitleaks/kingfisher như tiến trình ngoài | Không phải viết engine | Chậm (gitleaks 65-180 s); phụ thuộc tệp nhị phân ngoài; khó che dữ liệu đúng chuẩn Tsu Guard | 0 |

## 5. Quyết định

Chọn **B** làm lõi `tsuguard-core`, vay có chọn lọc **ý tưởng** của kingfisher (Apache-2.0, ghi NOTICE nếu chép luật):

1. Bộ luật TOML tương thích gitleaks (đóng gói bản ghim + sha256), có lớp chuyển cú pháp Go → Rust (`go_to_rust`).
2. Lọc từ khoá aho-corasick (không phân biệt hoa thường), sau đó mới chạy regex của các luật ứng viên; entropy Shannon;
   allowlist toàn cục và theo từng luật (`regexTarget`, `condition`, `stopwords`).
3. Thêm lớp "kiểm hình thức" giảm báo nhầm: checksum CRC32 của token GitHub, cặp AWS key id + secret, phân tích cấu trúc
   khoá PEM, URI CSDL có mật khẩu. Đây là các luật riêng của Tsu Guard.
4. Không xác minh qua mạng mặc định (PLAN mục 7).

## 6. Ngưỡng nghiệm thu cho P1 (chốt ở P0b)

| Chỉ số | Ngưỡng |
| --- | --- |
| Độ phủ trên bộ giả `gen_corpus.py` (seed 20261126, 25 loại x 40) | ≥ 98 % (hiện 92,1 %: phải bắt được `postgres-uri`, `azure-storage`, ≥ 50 % `generic-password`) |
| Báo nhầm trên dòng âm tính của bộ giả | 0 |
| CredData | F1 ≥ F1 của gitleaks 8.30.1 trên cùng bộ, cùng máy (ghi số vào ADR mới) |
| Tốc độ quét thư mục (cache nóng, 4 nhân) | ≥ 100 MB/s |
| Hook pre-commit: diff staged ≤ 1 MB | p95 ≤ 300 ms từ đầu tới cuối (nạp luật hiện ~50 ms) |
| Kích thước `tsuguard` CLI (release, strip) | ≤ 10 MB |
| Fuzz | 1 giờ không crash (đã có trong PLAN) |

## 7. Hệ quả

**Tích cực:** chuỗi cung ứng gọn (không C++), phù hợp `forbid(unsafe_code)`, nhanh đủ cho hook.

**Tiêu cực:** phải tự bảo trì bộ luật và lớp kiểm hình thức; trên mã thật báo nhiều hơn kingfisher ⇒ cần cơ chế
đánh dấu dương tính giả (P4) và baseline.

## 8. Đường lùi

Nếu P1 không đạt ngưỡng F1 trên CredData sau khi thêm lớp kiểm hình thức: đánh giá lại phương án A với bản kingfisher build
từ nguồn trên máy sạch (MSVC), hoặc dùng bộ luật YAML của kingfisher (Apache-2.0) trên engine B.
