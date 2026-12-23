# ADR-0036: Không dẫn tới repo/Org GitHub của hệ trên bề mặt người dùng thấy - giữ URL lớp máy và lệnh cài sao chép được

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án yêu cầu 16/12/2026 ("bắt buộc tuân thủ tuyệt đối", phiếu `HD-0220` từ tsumind), chủ dự án làm
  rõ cùng ngày ở phiên điều phối: GIỮ các URL GitHub mà updater, winget, Scoop cần để chạy, và GIỮ công khai các khối lệnh cài sao chép được
  trên website. Bộ quy ước `v13.99.0`.
- **Sửa một phần bởi** [ADR-0038](0038-dong-hanh-thay-ung-ho-va-trang-moi-ca-phe.md) mục 2.3 (16/12/2026): đúng một liên kết
  `https://github.com/sponsors/nguyentrangtinhsu`, chỉ ở trang đồng hành của website chính
- **Sửa bởi** [ADR-0046](0046-han-che-tiep-can-ma-nguon-va-giay-phep-agpl.md) (23/12/2026): bỏ ngoại lệ Sponsors; mục 2 điểm 3 (lệnh cài) đi qua `tsumind.com/git`;
  điểm 7 TRƯỢT từ 01/02/2027
- **Ngày**: 16/12/2026
- **Liên quan**: sửa một phần ADR-0030 (danh sách trắng mở ngoài app); `ECOSYSTEM_IDENTITY.md` mục 3 (bỏ nút GitHub); `PRODUCT_POLICY.md` mục 3.7.7, 3.9, 3.10 (mới); `PACKAGING.md` mục 4, 8; `APP_INTEGRITY.md` mục 0, 2.1; `DISTRIBUTION_TRUST.md`
  mục 2; mẫu `templates/UNG_HO_VA_MO_NGOAI_APP.md`; cổng `scripts/check-lien-ket-github.py`; bài học LO-0043 (cổng mã gói).

## 1. Bối cảnh

Chủ dự án 16/12/2026 (nguyên ý): loại bỏ mọi liên kết tới repo/Org GitHub trong sản phẩm, gồm đường dẫn và nút bấm, ở nội dung, mô tả, giới
thiệu, để hạn chế tối đa người ngoài tiếp cận, nhìn thấy, sử dụng, tấn công, sao chép mã nguồn; GIỮ repo/Org Public để dùng các tính năng bảo
mật miễn phí của GitHub cho repo Public.

Bộ quy ước đang quy định NGƯỢC: `PRODUCT_POLICY.md` 3.7.7 cho nhãn OPEN "được hiện nút/liên kết tới repo, Releases, số người đóng góp"; 3.9 lấy
nút "Mã nguồn" làm ví dụ và đưa `github.com/tsumind-org/...` vào danh sách trắng mở ngoài app; `PACKAGING.md`/`DISTRIBUTION_TRUST.md` hướng
dẫn người dùng `gh attestation verify --repo tsumind-org/<repo>`.

Một số URL GitHub là hạ tầng chạy thật, gỡ là hỏng sản phẩm: updater của bản đã cài gọi GitHub Release, bản kê phiên bản có chữ ký ghi `url`
Release và máy chủ kiểm URL đó, manifest winget/Scoop trỏ tệp cài trên Release, bucket Scoop là một repo GitHub.

## 2. Quyết định

1. **Bề mặt người dùng thấy** - website (mọi `*.tsumind.com`), giao diện app, trang cửa hàng, email, ghi chú phát hành hiển thị trong app/web,
   ảnh chụp, mã QR, dữ liệu có cấu trúc (`sameAs` JSON-LD), `security.txt` - `MUST NOT` có liên kết, nút, biểu tượng hay địa chỉ dạng chữ dẫn
   tới repo/Org/tài khoản GitHub CỦA HỆ: `github.com/<chủ>`, `raw.githubusercontent.com/<chủ>`, `codeload.github.com/<chủ>`,
   `<chủ>.github.io`, chuỗi `<chủ>/<repo>`, trong đó `<chủ>` là mọi org/tài khoản của hệ (`tsumind-org`, `tsudev-org`, `tsudev-tsudev`,
   `tsumind-tsudev`, `nguyentrangtinhsu`, `TsuGameLabs`, `TsuTmyLINK` và org mới về sau). Kể cả huy hiệu (Scorecard, CI), nút "Mã nguồn",
   "Releases", "Báo lỗi trên GitHub", hồ sơ đội ngũ/người đóng góp dẫn GitHub.
2. **Lớp máy - GIỮ** (người dùng không thấy, không bấm được): endpoint updater, trường `url` của bản kê phiên bản, URL tệp cài trong manifest
   winget/Scoop/Homebrew, `catalog.json` của bucket/tap, `install.ps1`/`install.sh`, `network-egress.json`, script build đọc API GitHub. App
   `MUST NOT` hiện hay mở các URL này cho người dùng: lối "Ghi chú phát hành", "Tải thủ công" mở trang trên `tsumind.com`/website sản phẩm.
3. **Lệnh cài sao chép được - GIỮ CÔNG KHAI**: khối "Cài bằng lệnh" (`PACKAGING.md` mục 8) và README được hiện nguyên văn lệnh cần URL GitHub để
   chạy, vd. `scoop bucket add tsumind https://github.com/tsumind-org/scoop-bucket`. Điều kiện: là chữ trong khối mã có nút chép, KHÔNG là
   liên kết bấm được (`href`), không kèm nút/liên kết riêng tới repo bucket/tap. Khi đã đo được lệnh chạy qua địa chỉ `tsumind.com` (vd. chuyển
   hướng `git` cho Scoop) thì đổi sang địa chỉ đó - CHƯA đo, không đổi trước khi đo.
4. **Đường thay thế**: nút Tải về/Ghi chú phát hành dẫn trang trên `tsumind.com`/website sản phẩm; báo lỗ hổng qua email bảo mật
   (`security.txt` chỉ `mailto:` + trang chính sách trên `tsumind.com`); người dùng kiểm tệp bằng SHA-256 + chữ ký đã công bố trên website
   (attestation vẫn tạo trong CI, lệnh `gh attestation verify` chỉ ghi trong README repo và hồ sơ nộp duyệt); nhãn OPEN vẫn hiện (tên giấy phép,
   "mã nguồn mở") nhưng không liên kết.
5. **Giấy phép copyleft** (repo AGPL/GPL/MPL, thành phần bên thứ ba copyleft, bản fork): nơi giấy phép buộc chỉ nơi lấy mã nguồn tương ứng
   (vd. AGPL-3.0 mục 13), sản phẩm `MUST` có trang "Mã nguồn tương ứng" trên miền TsuMIND phát gói mã nguồn đúng phiên bản (tệp lưu trên
   `tsumind.com` hoặc chuyển hướng cố định tới tệp đính kèm Release - không phải trang repo). Chưa có trang đó thì được miễn trừ CÓ HẠN, không
   gỡ dòng chỉ nguồn mà giấy phép bắt buộc. Rà từng LICENSE trước (vd. `tsutramon` giấy phép riêng).
6. **Ngoài phạm vi**: liên kết tới repo BÊN THỨ BA (ghi công LocalSend, Filee, TrafficMonitor... và NOTICE giữ nguyên văn); README, CONTRIBUTING,
   SECURITY.md, tài liệu, workflow nằm TRONG repo (đã ở trên GitHub); hồ sơ nộp OpenSSF/SignPath/cửa hàng phần nội bộ; đăng nhập bằng GitHub
   OAuth; liên kết là dữ liệu người dùng nhập (`PRODUCT_POLICY.md` 3.9 điểm 5).
7. **Cổng** `check-lien-ket-github.py` (mục 5n `check-standards.sh`, đồng bộ xuống repo con): LƯU Ý tới hết 28/02/2027, TRƯỢT từ 01/03/2027.
   Bắt cả URL tách ra hằng (`ORG = 'tsumind-org'`, `` `github.com/${org}` ``) theo bài học LO-0043. Miễn trừ: `GHLINK-MAY: <lý do>` cho dòng
   lớp máy (vĩnh viễn, phải nói URL dùng vào việc gì), `GHLINK-EXCEPTION: <lý do> hạn DD/MM/YYYY` cho việc chưa kịp đổi (BẮT BUỘC có hạn, không xa quá 180 ngày), hoặc
   tệp `.standards-lien-ket-github-bo-qua` (`máy:` chỉ cho đường dẫn tệp cụ thể; glob có ký tự đại diện phải có hạn). `GHLINK-MAY` trên dòng có
   liên kết bấm được là vi phạm. Liên kết bấm được gồm `href`, liên kết markdown, `window.open`, `launchUrl*`, `onClick`, `Process.Start`.
8. Áp ở bản phát hành kế của từng repo; phiếu con `HD-0220.<repo>`.

## 3. Giới hạn - ghi thẳng

Gỡ liên kết chỉ **giảm mức dễ thấy**. Repo Public vẫn tìm được qua tìm kiếm GitHub, công cụ tìm kiếm, manifest winget/Scoop công khai, chính
lệnh `scoop bucket add` ở mục 2 điểm 3, lưu lượng mạng của app; ai cũng xem và sao chép được, và giấy phép MIT/Apache/AGPL đang dùng CHO PHÉP
dùng lại theo điều kiện của nó. Vì vậy:

- `MUST NOT` coi đây là biện pháp bảo mật hay lý do hạ rào: quét bí mật, push protection, ruleset, CodeQL, khoá ký ngoài repo, Environment có
  người duyệt giữ nguyên. An toàn vẫn dựa vào khoá và máy chủ (Kerckhoffs, `APP_INTEGRITY.md` mục 0).
- Muốn thật sự ngăn đọc mã thì chỉ có Private, hoặc tách phần nhạy cảm sang repo Private. Đổi giấy phép là quyết định riêng của chủ dự án và
  không rút lại được quyền đã cấp cho bản đã phát hành.
- `MUST NOT` viết câu chữ khiến người dùng hiểu sai (vd. "mã nguồn riêng tư" khi repo Public).

## 4. Phương án đã loại

| Phương án | Vì sao loại |
| --- | --- |
| Gỡ cả URL lớp máy, chuyển updater sang miền riêng ngay | Bản đã cài đang gọi GitHub; máy chủ bản kê kiểm URL GitHub; cần ADR riêng + đo, không làm gộp |
| Gỡ luôn lệnh `scoop bucket add <URL GitHub>` khỏi website | Chủ dự án yêu cầu giữ lệnh sao chép được để cài nhanh; Scoop cần URL git của bucket |
| Chuyển repo sang Private | Trái yêu cầu giữ Public để dùng tính năng bảo mật miễn phí |
| Cổng chỉ quét `github.com/tsumind-org` | Bỏ sót org khác của hệ và URL ghép từ hằng (LO-0043) |

## 5. Hệ quả

- Website chính sửa `apps/[slug].tsx`, `gioi-thieu.tsx` (`sameAs`), `security.tsx`, `people/[username].tsx`, `ContributorsModal.tsx`,
  `ecosystem.ts`, `security.txt` (kiểm kê ở HD-0220 mục 5); app gỡ nút "Mã nguồn"/liên kết GitHub ở trang Giới thiệu và danh sách trắng mở ngoài app.
- Test nhãn OPEN đổi chiều: có liên kết tới GitHub của hệ là trượt, bất kể Public hay Private.
