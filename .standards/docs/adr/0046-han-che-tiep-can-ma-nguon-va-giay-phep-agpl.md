# ADR-0046: Hạn chế tối đa tiếp cận mã nguồn - gỡ hết GitHub khỏi bề mặt người dùng, giấy phép AGPL-3.0

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án yêu cầu trực tiếp 23/12/2026 ở phiên bộ quy ước, và trong phiếu `HD-0248` (tsumind). Bộ quy ước `v13.126.0`
- **Ngày**: 23/12/2026
- **Sửa**: [ADR-0036](0036-khong-dan-lien-ket-github-tren-be-mat-nguoi-dung.md) mục 2 điểm 3, 7; [ADR-0006](0006-goi-github-free-va-lop-bu-repo-private.md) mục 3 điểm 2
- **Bãi bỏ**: [ADR-0038](0038-dong-hanh-thay-ung-ho-va-trang-moi-ca-phe.md) mục 2.3 (ngoại lệ GitHub Sponsors)
- **Giữ nguyên**: ADR-0036 mục 2 điểm 2 (URL lớp máy) và điểm 5 (trang "Mã nguồn tương ứng"); ADR-0043 (dòng bản quyền chỉ ghi `TsuMIND`, chủ dự án xác nhận lại 23/12/2026)

## 1. Bối cảnh

Định hướng của chủ dự án cho mọi sản phẩm: repo có thể Public, nhưng hạn chế tối đa việc người ngoài thấy, tiếp cận, sao chép mã; sản phẩm đủ chức năng, bảo mật, và
thông tin bản quyền thuộc TsuMIND.

Đo ngày 23/12/2026:

- Bảy website đang chạy còn liên kết bấm được tới GitHub của hệ: cwico, disk, swico, tramon, qulythuchi, compass, pkg. Còn một
  địa chỉ dạng chữ: lotus, `tsumind.com/security`. Đạt: files, lich, tmylink, sáu trang trò chơi.
- Mã của `app-la-ban` ĐẠT cổng tĩnh nhưng trang compass đang chạy vẫn có liên kết, vì URL lấy từ dữ liệu lúc build. Cổng tĩnh không đủ.
- Phần lớn repo Public dùng MIT hoặc Apache-2.0: ai cũng được chép vào sản phẩm đóng. Gỡ liên kết không đổi được điều này.

## 2. Quyết định

### 2.1. Bề mặt người dùng thấy

1. Website, app, cửa hàng, email `MUST NOT` có liên kết, nút, biểu tượng, huy hiệu hay địa chỉ dạng chữ tới GitHub của hệ, cũng không có chữ giới thiệu hay mô tả GitHub (ADR-0047 mục 2 điểm 6). **Không còn ngoại lệ GitHub Sponsors.**
2. **Lệnh cài không ghi địa chỉ GitHub.** Windows: `irm https://tsumind.com/win/<gói> | iex`, winget, hoặc
   `scoop bucket add tsumind https://tsumind.com/git/scoop-bucket`. Linux: `curl -fsSL https://tsumind.com/linux/<gói> | sh`. macOS: `brew install --cask tsumind-org/tap/<gói>`.
   Bảng đầy đủ: `PACKAGING.md` mục 8.
   - Đã đo đạt trên production 23/12/2026 bằng Scoop thật (PowerShell 5.1) và 4 bản Linux: repo con ĐƯỢC đổi lệnh. `/git/<kho>` là chuyển hướng 307, nên git vẫn in
     địa chỉ GitHub khi chạy; chấp nhận vì bản chuyển tiếp hay lỗi 502 (LO-0068). Bảng và điều kiện: `PACKAGING.md` mục 8.
   - Điểm này thay quyết định 16/12/2026 ở Phase TM14 của `docs/PLAN.md` (giữ URL GitHub). Đổi lại là rủi ro gốc tin cậy, ghi ở mục 3.
   - `MUST NOT` đặt tên tap là `tsumind/tap`: tài khoản GitHub `Tsumind` thuộc người khác, máy chưa thêm nguồn sẽ lấy tap của họ. Chữ `tsumind-org/tap` là ngoại lệ vì an toàn.
   - Lệnh `gh attestation verify`, `cosign` có URL GitHub chỉ để trong README. Website công bố SHA-256 và chữ ký.
3. **Tải tệp qua miền của sản phẩm**: nút tải dẫn `/tai/<tệp>` trên chính website (mẫu: tsufiles, lotus-share). Báo lỗi và lỗ hổng dùng email.
4. **Siêu dữ liệu gói** hiện cho người dùng (`homepage`, `PackageUrl`, `PublisherUrl`, `ReleaseNotesUrl`...) trỏ website. URL tệp cài, `checkver`, updater giữ GitHub.
5. **Hồ sơ Org và README** dẫn tới website cho tải về và hướng dẫn. `MUST NOT` đăng ký repo vào danh mục, danh sách "awesome" hay bài giới thiệu.
6. `MUST NOT` viết khiến người dùng hiểu là mã riêng tư khi repo Public.

### 2.2. Kiểm

1. Cổng tĩnh `check-lien-ket-github.py`: TRƯỢT từ **01/02/2027** (trước là 01/03/2027).
2. **Kiểm trang đang chạy**: `python3 -I scripts/quet-lien-ket-web.py <tên miền>` sau mỗi lần deploy và mỗi bản phát hành. Phải ĐẠT mới coi là xong.
   Miễn trừ `--bo-qua` chỉ cho dòng chỉ nguồn mà giấy phép bắt buộc và khai báo kết nối mạng ở trang quyền riêng tư.

### 2.3. Giấy phép

1. Mã do TsuMIND viết, đang ở repo Public có giấy phép mở, chuyển sang **`AGPL-3.0-only`** từ bản phát hành kế. Áp cho: `app-lich`, `homebrew-tap`, `linux-packages`, `scoop-bucket`,
   `sound-db`, `tsucontact`, `tsucwico`, `tsudisk`, `tsuguard` (khai MIT, thiếu tệp `LICENSE`), `tsulink`, `tsumind`, `tsumind-org/.github`, `tsumind-standards`, `tsuswico`.
   Đã là AGPL: `qulythuchi`, `tsuscan`, `tsumind-ui-flutter`, `tsusync`.
2. **Không áp cho**:
   - Bản có mã gốc của người khác: `tsufiles`, `lotus-share`, `tsutramon`, `luyen-go-phim`. Giữ giấy phép gốc.
   - Repo đang "Mọi quyền được bảo lưu" (`tsutmylink`, `app-la-ban`, trò chơi `TsuGameLabs`). Chuyển sang AGPL là nới lỏng, trái mục tiêu.
   - `tsufiles-assets`: tài sản đi kèm bản fork, rà riêng.
   - Tài sản bên thứ ba (phông, âm thanh, mô hình, dữ liệu): giữ giấy phép riêng của từng tài sản.
3. Cách làm: `LICENSE` là nguyên văn AGPL-3.0, không sửa chữ nào để GitHub nhận đúng; `NOTICE` mở đầu bằng `Copyright (c) <năm> TsuMIND`, nêu bản trước vẫn theo giấy phép cũ, chép nguyên văn
   thông báo của giấy phép cũ (MIT, Apache-2.0 buộc giữ), và tên,
   logo TsuMIND không nằm trong giấy phép; mọi trường `license` ghi `AGPL-3.0-only`. Trước khi đổi `MUST` kiểm phụ thuộc tương thích AGPL và mã đóng góp của người ngoài.
4. PR đổi giấy phép thuộc làn C, cần rà độc lập. `MUST NOT` gộp mã của người ngoài khi chưa có thoả thuận bằng văn bản cho TsuMIND cấp lại giấy phép.
5. TsuMIND là chủ bản quyền nên vẫn dùng được mã của mình trong sản phẩm bảo lưu mọi quyền (vd. `tsuguard` trong `tsutmylink`).
6. Bản sao `.standards/` ở repo con mang theo `LICENSE` và `NOTICE` của bộ quy ước. Giấy phép đó chỉ áp cho tệp của bộ quy ước (`.standards/` và bản chép của
   chúng ở `scripts/`, mẫu), không đổi giấy phép của repo con. Repo con cập nhật `scripts/sync-standards.sh` trước, rồi đồng bộ lại để nhận hai tệp này.
7. **Không phải dựng trang "Mã nguồn tương ứng" chỉ vì repo chuyển sang AGPL**: giấy phép ràng buộc người nhận, không ràng buộc chủ bản quyền. Trang đó chỉ cần khi sản phẩm
   chứa thành phần copyleft của người khác.

### 2.4. Repo Private

1. Repo đang Private **giữ Private**. Chủ dự án chốt 23/12/2026 cho 8 repo: `tsu2015` và 7 repo `TsuGameLabs/*`. Mở Public là lần công khai đầu tiên, chỉ chủ dự án
   quyết. Lớp bù `MUST` có ở mỗi repo: `gitleaks` toàn lịch sử (CI và trước commit), Semgrep CE trong CI, Dependabot, công cụ kiểm phụ thuộc của từng ngôn ngữ.
2. **Đính chính ADR-0006**: `MUST NOT` chạy CodeQL trên repo Private. Giấy phép CodeQL CLI chỉ cho dùng trong CI với mã có giấy phép OSI đặt trên GitHub.com, trừ khi mua
   GitHub Code Security. Thay bằng Semgrep CE, `gitleaks` toàn lịch sử, OSV-Scanner và công cụ của từng ngôn ngữ.
3. Cùng lý do, repo Public không có giấy phép OSI (`tsutmylink`, `app-la-ban`, `tsutramon`) `MUST NOT` tự chạy CodeQL CLI ngoài code scanning của GitHub; ưu tiên Semgrep CE.

| | Public | Private, gói Free |
| --- | --- | --- |
| Người ngoài xem được mã | Có | Không |
| Quét bí mật phía máy chủ, chặn khi đẩy | Có, miễn phí | Không; `gitleaks` trong CI chỉ báo sau khi đã đẩy |
| Phân tích mã | CodeQL | Semgrep CE (thường nông hơn CodeQL) |
| Ruleset chặn đẩy thẳng `main` | Có | Không; dựa vào quy trình |
| Cảnh báo Dependabot | Có | Có |

## 3. Giới hạn - ghi thẳng

- Repo Public thì ai cũng tìm, xem và fork trên GitHub được. AGPL **cho phép** chép, sửa và phân phối, kể cả thu tiền, miễn là giữ dòng bản quyền và công bố mã theo AGPL.
  Muốn cấm hẳn phải dùng "Mọi quyền được bảo lưu"; muốn không ai xem phải Private.
- Bản đã phát hành theo MIT, Apache-2.0 vẫn theo giấy phép đó mãi mãi.
- `git` in dòng chuyển hướng về GitHub khi thêm nguồn qua `tsumind.com/git/...`, nên người cài vẫn có thể thấy địa chỉ.
- `tsumind.com` thành một gốc tin cậy của kênh Scoop và Homebrew: mất quyền điều khiển website là mất kho gói. SHA-256 trong manifest không chặn được, vì manifest cũng đi qua đường đó.
- Đây không phải biện pháp bảo mật. Mọi rào hiện có giữ nguyên.

## 4. Phương án đã loại

| Phương án | Vì sao loại |
| --- | --- |
| "Mọi quyền được bảo lưu" cho mọi repo | Chủ dự án chọn AGPL; giữ được SignPath, OpenSSF, F-Droid và CodeQL |
| Giữ MIT, Apache-2.0 | Cho phép chép vào sản phẩm đóng |
| Chuyển mọi repo sang Private | Updater, winget, Scoop đang tải từ Release công khai; mất tính năng bảo mật miễn phí |
| Chỉ dùng cổng tĩnh | Không thấy URL từ dữ liệu (compass) |

## 5. Hệ quả

- Phiếu con cho từng repo gộp hai việc: gỡ liên kết và đổi giấy phép. Website chính làm phần `tsumind.com/git` và Sponsors theo HD-0248.
- Hồ sơ OpenSSF của repo đổi giấy phép phải cập nhật mục `floss_license`.
- Đổi topic, mô tả, Discussions, Wiki trên GitHub: soạn danh sách cho chủ dự án duyệt trước.
