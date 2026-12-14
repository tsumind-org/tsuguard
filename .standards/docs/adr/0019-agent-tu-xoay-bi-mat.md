# ADR-0019: Agent tự xoay bí mật; bảo mật ưu tiên tuyệt đối

- **Trạng thái**: Chấp nhận (04/12/2026)
- **Người quyết định**: chủ dự án (ủy quyền trực tiếp 04/12/2026); phiên bộ quy ước soạn
- **Sửa**: `SECURITY_BASELINE.md` mục 12.3 điểm 3 (bỏ điều kiện "ủy quyền rõ cho đúng bí mật đó"), thêm mục 12.3.1-12.3.4; ADR-0003 mục
  "agent KHÔNG tự tạo/xoay token nền tảng" chỉ còn áp cho bước cần đăng nhập web (nhóm C dưới đây)
- **Sửa bởi**: [ADR-0031](0031-token-goc-agent-tu-quan-ly-token-va-tai-nguyen.md) (10/12/2026) - nền tảng có token gốc trong kho thì token của nó chuyển từ nhóm C sang nhóm B; nhóm C chỉ còn bước tạo/gia hạn token gốc
- **Không thay**: Zero Secret Exposure (12.1), khoá ký phát hành chỉ chủ dự án xoay (12.3 điểm 4), quyền/hook máy (12.9), ADR-0005

## 1. Bối cảnh

Chủ dự án (04/12/2026, nguyên văn): "tôi uỷ quyền cho phép bạn tự thực hiện xoay khoá 20261202-XK3 (bao gồm bổ sung vào bộ quy
ước/nguyên tắc của hệ sinh thái TsuMIND để mọi lập trình viên và agent đều tuân thủ tuyệt đối ưu tiên bảo mật/an toàn thông tin cho mọi
dự án/project, bao gồm việc agent tự xoay khoá)."

Phiếu `20261202-XK3` mở từ 02/12/2026, mức CAO, nhưng chưa xoay được mục nào: quy tắc cũ bắt agent chờ ủy quyền cho từng bí mật, nên một
bí mật có nguy cơ lộ có thể nằm nguyên nhiều ngày dù agent làm được phần lớn việc xoay. Thời gian một bí mật lộ còn hiệu lực là rủi ro lớn
nhất; rút ngắn nó là nâng tư thế bảo mật.

## 2. Quyết định

### 2.1. Bảo mật ưu tiên tuyệt đối

Thứ tự tiêu chí ADR-0018 (bảo mật > đúng đắn > ...) thành `MUST` cho mọi lập trình viên và agent: không đổi bảo mật lấy tiến độ, chi phí
hay tiện lợi. Phiếu `XK` mức CAO còn `MỞ` ở repo nào thì việc xoay thuộc phần agent (nhóm A, B) đứng **trước** mọi task tính năng của repo đó.

### 2.2. Agent tự xoay, không chờ ủy quyền từng bí mật

Bí mật có nguy cơ lộ (định nghĩa ở 12.3 điểm 1) ⇒ agent của repo sở hữu **tự xoay ngay** phần thuộc nhóm A, B; nhóm C agent làm mọi bước
trừ bước cần đăng nhập web; nhóm D giữ nguyên chỉ chủ dự án.

| Nhóm | Loại | Ai làm |
| --- | --- | --- |
| **A** | Bí mật tự sinh: khoá HMAC/ký nội bộ, `NEXTAUTH_SECRET`, khoá webhook, JWK RP/OIDC, mật khẩu dịch vụ nội bộ | Agent toàn phần |
| **B** | Token/khoá nền tảng tạo + thu hồi được qua API bằng thông tin xác thực có quyền quản lý (Cloudflare API token qua token "API Tokens Edit", mật khẩu role Neon qua API, khoá có `full_access` của Resend...) | Agent toàn phần |
| **C** | Cần đăng nhập web/trình duyệt: GitHub PAT, OAuth `gh` (device flow), VirusTotal, khoá chỉ có trên dashboard | 👤 chỉ bước tạo trên web + thu hồi cũ; agent chuẩn bị phạm vi/hạn, nạp vào mọi nơi dùng, kiểm chứng, sổ hạn, nhắc thu hồi |
| **D** | Khoá ký phát hành: updater/bản kê, keystore APK, chứng chỉ ký mã, khoá đăng nhập `id.` dùng để ký | 👤 chỉ chủ dự án (12.3 điểm 4) - đổi sai làm mọi bản đã cài mất cập nhật, không đảo ngược được |

### 2.3. Rào chắn khi agent tự xoay (MUST)

1. Không gián đoạn dịch vụ: dùng giai đoạn chồng khoá khi nền tảng/mã hỗ trợ (`*_PREV`, `kid` mới song song); không hỗ trợ ⇒ đặt mới ở mọi
   nơi dùng trong một lượt, kiểm chứng ngay, có đường lùi (giữ khoá cũ chưa thu hồi tới khi kiểm chứng đạt).
2. Bí mật mới: sinh bằng CSPRNG (`openssl rand`, `crypto.getRandomValues`), độ dài >= bí mật cũ, phạm vi quyền không rộng hơn, có hạn theo
   ADR-0003; ghi thẳng vào tệp `600`/kho `tsu-kv`/`wrangler secret put` qua stdin - không in, không qua chat.
3. Trình tự: tạo mới → cập nhật mọi nơi dùng → kiểm chứng dịch vụ → **thu hồi cũ** → sổ hạn (`so-han.py`) → ghi phiếu. Chưa thu hồi cũ =
   chưa xoay.
4. Chỉ xoay bí mật của repo mình. Bí mật thuộc repo khác ⇒ phiếu `XK` con ở repo đó; phiên repo đó tự xoay theo ADR này.
5. Ghi một dòng kiểm toán vào phiếu `XK` mỗi bí mật: tên (không giá trị), nhóm, ngày, nơi đã cập nhật, cách kiểm chứng, đã thu hồi cũ chưa.
6. Rào chắn máy giữ nguyên: hook chặn thì không lách; agent không tự tạo token mới có quyền rộng hơn token đang có (với token gốc: không tạo
   token con có quyền quản lý token - ADR-0031 mục 2.3 điểm 3).

## 3. Hệ quả

- Tốt: bí mật lộ được xoay trong phiên phát hiện thay vì chờ nhiều ngày; chủ dự án chỉ còn bước web (C) và khoá ký (D).
- Rủi ro: agent đặt sai bí mật gây gián đoạn ⇒ rào chắn 2.3 điểm 1 và 3 (khoá cũ chỉ thu hồi sau kiểm chứng).
- Phiếu `XK` cũ mở trước ADR này: phiên nhận phân nhóm A-D lại và làm phần A, B ngay.
