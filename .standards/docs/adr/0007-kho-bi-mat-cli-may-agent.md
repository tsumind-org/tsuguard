# ADR-0007: Kho bí mật có CLI cho máy agent - Bitwarden Secrets Manager (gói Free) + `tsu-kv`

- **Trạng thái**: ĐÃ CHẤP NHẬN - 02/12/2026, phiên điều phối chọn theo ủy quyền của chủ dự án (phiếu KV1 mục B5.1: "tự chọn phương án
  chuyên nghiệp, hiện đại, tối ưu nhất; dùng cho trên 50 dự án; ưu tiên chi phí 0 đồng; xem máy đang có gì, vd. KeePassXC"; vùng **US**).
  Bộ quy ước `v11.9.0`
- **Ngày**: 02/12/2026
- **Liên quan**: ADR-0003 (tầng token - ADR này THÊM tầng nạp, không thay), `SECURITY_BASELINE.md` 12.1-12.7, phiếu `20261202-KV1`

## 1. Bối cảnh

Agent nhận bí mật bằng `tsu-nhan-bi-mat`: chủ dự án bấm Copy, công cụ đọc clipboard Windows. Đã đo (phiếu KV1 B1): phụ thuộc tệp trợ giúp
ngoài git (mất ⇒ hỏng im lặng); bí mật đi qua clipboard + lịch sử Win+V dùng chung mọi ứng dụng Windows; chủ dự án phải thao tác đúng lúc
agent chờ; không nhật ký ai đọc gì; không bản gốc an toàn (mất `~/.config/tsumind` là mất hết). Hệ sinh thái sẽ vượt 50 repo.

Máy đang có (đo 02/12/2026): Windows **KeePassXC 2.8.0** (winget); WSL `pass`, `gpg`, `age`, `secret-tool`; chưa có `bws`, `bw`, `op`,
`sops`, `infisical`, `keepassxc-cli`.

## 2. Phương án đã xét

| Phương án | Chi phí | Điểm mạnh | Điểm yếu | Kết luận |
| --- | --- | --- | --- | --- |
| A. **Bitwarden Secrets Manager Free** (`bws`) | 0 | Mã nguồn mở, mã hoá đầu-cuối, kiểm toán độc lập; machine account chỉ đọc theo project, access token có hạn, **thu hồi phía máy chủ tức thì**; số bí mật không giới hạn; `bws run` tiêm biến chỉ vào tiến trình con; CLI Rust một tệp, bản phát hành có checksum + digest GitHub; GitHub Action chính thức | Free: 3 project, 3 machine account, 2 người | **CHỌN** |
| B. 1Password (`op` + Service Account) | trả phí | trải nghiệm tốt | đóng nguồn, tốn tiền theo người | loại (chi phí) |
| C. Infisical Cloud Free | 0 | project không giới hạn | 5 identity (người + máy) - chặt hơn A; bảng giá đổi 2 lần trong 2026 | dự phòng nếu A đổi hạn mức |
| D. KeePassXC (sẵn có) + `keepassxc-cli` | 0 | ngoại tuyến, không bên thứ ba | không machine account/quyền theo nhóm; tệp khoá trên máy mở TOÀN kho và bản sao `.kdbx` không thu hồi được; không nhật ký; gọi từ WSL qua interop | loại cho máy - **GIỮ làm kho của NGƯỜI** (mục 3.6) |
| E. `pass`/`gopass`, `sops`+`age` trong git | 0 | sẵn có, ngoại tuyến | khoá GPG/age trên máy giải mã mọi thứ, không thu hồi, không nhật ký; bí mật mã hoá nằm trong git vĩnh viễn | loại |
| F. Tự dựng Vaultwarden/OpenBao | 0 tiền, tốn vận hành | toàn quyền | tự gánh máy chủ bí mật 24/7, sao lưu, vá lỗi - trái `FREE_TIER_STACK`, tăng bề mặt tấn công | loại |

Hạn mức Free của A (3 project/3 machine account) KHÔNG giới hạn số repo: ADR-0003 nhóm token theo (tài khoản × nhóm quyền), không theo
repo, nên 50+ repo vẫn chỉ cần 3 nhóm. Hạn mức kiểm lại lúc tạo tổ chức (nguồn: `bitwarden.com/help/secrets-manager-plans`).

## 3. Quyết định

1. **Kho máy**: Bitwarden Secrets Manager, tổ chức **TsuMIND**, máy chủ **US** (`vault.bitwarden.com`), gói **Free**.
2. **Ba project - ba machine account** (mỗi machine account chỉ quyền **Can read**, KHÔNG BAO GIỜ quyền ghi):

   | Project | Chứa | Machine account | Đọc được | Tệp access token trên máy |
   | --- | --- | --- | --- | --- |
   | `tsumind-doc` | tầng 3 chỉ đọc | `may-agent-doc` | `tsumind-doc` | `~/.config/tsumind/bws-may-agent-doc.env` |
   | `tsumind-ghi` | tầng 1 + tầng 2 TsuMIND | `may-agent-ghi` | `tsumind-doc`, `tsumind-ghi` | `~/.config/tsumind/bws-may-agent-ghi.env` |
   | `tsumind-dieu-phoi` | nhóm hạ tầng nhạy (DNS, WAF, Access, ruleset) | `may-dieu-phoi` | cả ba | `~/.config/tsumind/bws-may-dieu-phoi.env` |

3. **Bó bí mật = tệp ADR-0003**: tên bí mật trong kho là `<BO>__<BIEN>`, `<BO>` = tên tệp ADR-0003 không đuôi viết hoa, `-` thành `_`.
   Vd. tệp `cloudflare-tsumind-chi-doc.env` (biến `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID`) ⇒ bí mật
   `CLOUDFLARE_TSUMIND_CHI_DOC__CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_TSUMIND_CHI_DOC__CLOUDFLARE_ACCOUNT_ID`. Ô ghi chú: quyền tóm tắt + hạn
   (`han=2027-03-02`) - không chứa giá trị.
4. **Agent chỉ dùng kho qua `tsu-kv`** (`scripts/kv/tsu-kv.py`, cài `~/.local/bin/tsu-kv`), không gọi `bws secret`/`bws run` trực tiếp
   (`bws secret list` in CẢ giá trị). `tsu-kv` nạp access token từ tệp 600, truyền cho `bws` qua biến môi trường của tiến trình con (không
   argv), cấu hình `bws` riêng (`state_opt_out` - không cache phiên ra đĩa), và:
   - `tsu-kv kiem` / `tsu-kv liet-ke`: tên project, tên bí mật, ghi chú, độ dài - KHÔNG giá trị.
   - `tsu-kv chay <bo>... -- <lệnh>`: tiêm biến của bó vào môi trường lệnh con, không ghi đĩa (cách ưu tiên).
   - `tsu-kv nap <bo> [--luu <tệp>]`: ghi tệp `KEY=VALUE` 600 nguyên tử (cho công cụ chỉ đọc được tệp; mặc định đúng đường dẫn ADR-0003).
   - `tsu-kv so-sanh <bo> <tệp>`: báo khớp/không khớp từng biến (đối chiếu sau di chuyển), không in giá trị.
   - Mọi lệnh ghi một dòng nhật ký cục bộ `~/.local/state/tsumind/kv-nhat-ky.tsv` (giờ, lệnh, bó, thư mục, kết quả - không giá trị).
5. **Ranh giới cứng**:
   - Khoá ký phát hành (updater, keystore APK, code signing, GPG kho gói) KHÔNG lên kho đám mây - giữ chế độ `SECURITY_BASELINE` 12.2/12.3.
   - Token ghi production của CI tầng 0 KHÔNG lấy từ kho này - giữ Environment secret từng repo + OIDC (tránh một khoá mở mọi repo).
   - Dự án tài khoản khách (`ubnd*`, `wedding-sumy`...) KHÔNG vào tổ chức TsuMIND - giữ tầng 2 tệp riêng hoặc tổ chức Free riêng của khách
     (điểm 9).
   - Agent KHÔNG giữ mật khẩu chính Bitwarden, KHÔNG dùng `bw` (kho của người), KHÔNG có quyền ghi kho.
6. **Kho của NGƯỜI**: chủ dự án giữ mật khẩu chính Bitwarden, mã khôi phục 2FA, mật khẩu tài khoản trong **KeePassXC** đã có (tệp `.kdbx`
   + mật khẩu chính mạnh + tệp khoá/YubiKey nếu có; bản sao `.kdbx` lên ổ ngoài là đủ - tệp đã mã hoá). Không cần Bitwarden Password Manager.
7. **Access token của machine account** là bí mật gốc duy nhất trên máy cho kho: hạn <= 90 ngày, ghi sổ hạn (`so-han.py them`), tệp 600 trong
   thư mục 700 trên ổ Linux. Nghi lộ ⇒ thu hồi trên web (toàn bộ agent mất quyền ngay) + phiếu XK.
8. **Chuyển dần**: token mới tạo/xoay ⇒ chủ dự án dán thẳng vào kho (giao diện web), agent `tsu-kv nap`/`chay`. Tệp `.env` cũ giữ nguyên tới
   lần xoay kế tiếp. `tsu-nhan-bi-mat` (clipboard) đưa vào git làm đường dự phòng, chỉ dùng để nhận access token machine account lần đầu.
9. **Kho của khách** (bổ sung 05/12/2026, phiếu XD-0012, chủ dự án chọn): khách có token nền tảng mà agent dự án dùng thường xuyên ⇒ một
   **tổ chức Bitwarden Free riêng của khách** (hạn mức gói Free tính theo tổ chức - không tốn tiền, không chiếm 3 project của TsuMIND),
   machine account riêng chỉ **Can read**, tên bó vẫn theo điểm 3. `tsu-kv` khai tài khoản khách trong `TK_KHACH` (tài khoản -> repo GitHub
   được dùng): ngoài repo đã khai, `tsu-kv` từ chối trước khi đọc access token. Token TsuMIND không đọc được kho khách và ngược lại.
   `tsu-kv tao-tep-nhap` từ chối bó khách vào project TsuMIND, bó TsuMIND vào project khách, và tệp trộn nhiều tổ chức (mỗi tổ chức một tệp).

   | Khách | Tổ chức | Project | Machine account | Repo được dùng |
   | --- | --- | --- | --- | --- |
   | UBND (`xanuicam.vn`) | `UBND` (US) | `ubnd-ha-tang` | `may-ubnd` | `xanuicam/ubnd` |

   Thêm khách mới: PR sửa `TK_KHACH` + `PROJECT` trong `tsu-kv.py` + dòng bảng trên + test.

## 4. Hệ quả

- Không còn chờ clipboard; chủ dự án dán token một lần vào kho, mọi phiên nạp lại được; mất máy ⇒ thu hồi 3 access token, cài lại, nạp lại.
- Kho đám mây trở thành bản gốc cho token nền tảng (không còn sao lưu `age` thủ công cho nhóm này).
- **Rủi ro còn lại**: mọi phiên agent chạy cùng một người dùng Unix nên đọc được cả 3 tệp access token - tách nhóm là tách logic (tránh dùng
  nhầm, thu hồi theo nhóm, nhật ký theo machine account), không cô lập giữa các phiên. Cô lập thật cần người dùng Unix riêng - ngoài phạm vi.
  Kẻ đọc được tệp access token đọc được mọi bí mật của nhóm tới khi bị thu hồi (như tệp `.env` hiện nay, nhưng thu hồi được tại một chỗ).
- Phụ thuộc nhà cung cấp: thấp - bí mật trong kho là token nền tảng tạo lại được; dữ liệu xuất được qua web.

## 5. Xem lại khi

Bitwarden đổi hạn mức/giá gói Free; cần > 3 nhóm quyền; có cộng tác viên thứ hai (2 người là trần Free); cần cô lập giữa các phiên agent;
nhật ký sự kiện máy chủ của gói Free không đủ cho điều tra sự cố.
