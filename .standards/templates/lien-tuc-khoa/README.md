# Tuyên bố liên tục khoá ký - mẫu và quy trình (DISTRIBUTION_TRUST 2.1, P7-T03, D-06)

Đổi tên TsuDEV ⇒ TsuMIND **không đổi khoá ký**. Mỗi sản phẩm có phát hành công bố MỘT tệp `<ma-san-pham>.json` nói rõ điều
đó, ký bằng CHÍNH từng khoá nó liệt kê. Người dùng (và phiên agent) kiểm được bằng khoá công khai họ đã có từ bản cũ.

| Tệp | Vai trò |
| --- | --- |
| `ma-san-pham.json` | Mẫu tuyên bố (khoá GIẢ - thay hết). Kiểm: `python3 -I .standards/scripts/kiem-lien-tuc-khoa.py --nhap <tệp>` |
| `ky-tuyen-bo-tauri.yml` | Mẫu workflow ký bằng khoá updater Tauri sẵn có (Environment `production`, chủ dự án duyệt) |

## Quy trình 5 bước

1. **Repo sản phẩm soạn** `docs/key-continuity/<ma>.json` từ mẫu: mỗi khoá ký CÔNG KHAI đang dùng (updater Tauri =
   chuỗi `plugins.updater.pubkey` của bản đã phát hành; khoá Ed25519 thô; khoá OpenPGP kho gói), `fingerprint` lấy bằng
   `kiem-lien-tuc-khoa.py --van-tay <alg> <tệp-khoá-công-khai>`, `changed: false`. Không có khoá nào ⇒ ghi "không áp
   dụng" vào phiếu (sản phẩm chỉ phát hành qua cửa hàng).
2. `kiem-lien-tuc-khoa.py --nhap` thoát 3 (khuôn đạt, chưa ký) ⇒ gộp PR, **chốt SHA-256** của tệp vào phiếu. Từ đây
   KHÔNG sửa tệp (sửa một byte là mọi chữ ký phải làm lại).
3. **Ký** bằng từng khoá, trong CI với Environment `production` (không ký trên máy agent, agent không chạm khoá riêng):
   - Tauri: workflow từ `ky-tuyen-bo-tauri.yml`, nhập SHA-256 đã chốt; chữ ký in ở tóm tắt job.
   - minisign: `minisign -S -s <khoá> -m <ma>.json -x <ma>.json.<id>.sig` (chủ dự án chạy, khoá ngoại tuyến).
   - OpenPGP (kho gói): `gpg --armor --detach-sign -u <vân-tay> -o <ma>.json.<id>.sig <ma>.json`.
   - Ed25519 thô: base64 của 64 byte chữ ký trên đúng byte tệp.
4. Chữ ký đặt cạnh tệp: `<ma>.json.<id-khoá>.sig`. `kiem-lien-tuc-khoa.py <tệp>` (không `--nhap`) thoát 0.
5. **Công bố** qua phiếu `WEB` tới repo website chính: `https://tsumind.com/.well-known/tsumind/key-continuity/<ma>.json`
   + các `.sig`; trang `/security` liệt kê vân tay + lệnh kiểm. `tsudev.com` chuyển hướng 301 giữ đường dẫn nên cùng URL
   cũ vẫn tới đúng tệp (G7). Website chạy `kiem-lien-tuc-khoa.py` trong CI cho mọi tệp trước khi deploy.

## Người dùng kiểm thế nào

```sh
curl -fsSLO https://tsumind.com/.well-known/tsumind/key-continuity/<ma>.json
curl -fsSLO https://tsumind.com/.well-known/tsumind/key-continuity/<ma>.json.<ma>-updater.sig
minisign -V -P <khoá-công-khai-đã-có-từ-bản-cũ> -m <ma>.json -x <ma>.json.<ma>-updater.sig
```

Chữ ký `.sig` và chuỗi `pubkey` kiểu Tauri là base64 của tệp minisign: giải `base64 -d` trước khi đưa cho `minisign -V`
(`-P` nhận dòng thứ hai của tệp khoá công khai).

## Cấm

- Đưa khoá riêng, mật khẩu, tệp `*.key` vào tuyên bố hay repo (script từ chối tệp có dấu hiệu khoá riêng).
- Dùng tuyên bố để **xoay** khoá: `changed` luôn `false`. Xoay khoá là việc riêng, ký chéo theo P7-T08, chủ dự án quyết.
- Agent tự chạy bước ký: bước 3 cần chủ dự án duyệt Environment `production` hoặc tự chạy với khoá ngoại tuyến.
