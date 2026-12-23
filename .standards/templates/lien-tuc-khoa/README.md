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

## Thuật toán `alg` (cổng `kiem-lien-tuc-khoa.py`)

| `alg` | `public_key` | Chữ ký `.sig` | Vân tay |
| --- | --- | --- | --- |
| `minisign` | dòng base64 của khoá công khai minisign (hoặc cả tệp mã hoá base64 như cấu hình Tauri) | tệp minisign (hoặc base64 của nó) | `minisign:<id khoá>` |
| `ed25519` | base64 32 byte thô | base64 64 byte | `sha256:` + SHA-256 khoá thô |
| `ecdsa-p256` | base64 SubjectPublicKeyInfo DER P-256 không nén (91 byte) - đúng chuỗi app .NET ghim | base64 64 byte `r\|\|s` (IEEE P1363) trên SHA-256 của tệp | `sha256:` + SHA-256 của SPKI DER (khớp `sha256sum` của DER do `openssl` xuất) |
| `openpgp` | khoá OpenPGP bọc ASCII | chữ ký tách bọc ASCII | `openpgp:<40 hex>` |

`ecdsa-p256` (XD-0045): ký bằng đúng công cụ ký tệp kiểm tổng của sản phẩm (vd. `tools/sign-checksums-vn.sh` của TsuFiles), chủ dự án ký
ngoại tuyến; cổng chỉ KIỂM (khoá công khai), viết thuần Python, không gói ngoài. Khoá đã ghim trong bản cài KHÔNG được đổi thuật toán để
qua cổng - đổi là xoay khoá.

## Cấm

- Đưa khoá riêng, mật khẩu, tệp `*.key` vào tuyên bố hay repo (script từ chối tệp có dấu hiệu khoá riêng).
- Dùng tuyên bố để **quyết** xoay khoá. Xoay khoá là việc riêng, chủ dự án quyết; đã xoay xong (hoặc đang chuyển) trước lúc công bố
  thì ghi lại bằng khuôn `v: 2` ở mục dưới, không giữ câu "mọi khoá giữ nguyên" (cổng bắt câu đó khi có khoá đổi).
- Ký tuyên bố bằng khoá **nghi lộ** (`reason: compromised_suspected|compromised`): chữ ký đó không chứng minh gì - cổng trượt nếu có `.sig`.
- Agent chạm khoá riêng hay ký bằng khoá ngoại tuyến (minisign trên máy chủ dự án) - việc của chủ dự án.
- Từ ADR-0022 (bộ quy ước `13.38.0`) agent ĐƯỢC tự kích hoạt lượt ký trong CI và tự duyệt Environment của bước 3 CHỈ qua
  `duyet-moi-truong.py` (`AGENT_PROTOCOL.md` 6.3.1 điểm 4f): `--input-da-chot` ghi SHA-256 tuyên bố đã chốt, `--ra-doc-lap` của subagent
  opus. Không duyệt tay bằng lệnh `gh api` trần.

## Khuôn `v: 2` - đổi tên kèm xoay khoá (từ bộ quy ước `13.42.0`, phiếu XD-0007)

Dùng khi chủ dự án đã quyết xoay một hay nhiều khoá trước lúc công bố. Khoá không đổi giữ như `v: 1`. Mỗi cặp cũ/mới:

```json
{ "id": "tsu-versions-2026",  "alg": "ed25519", "purpose": "versions", "public_key": "...", "fingerprint": "sha256:...",
  "changed": true, "status": "retiring", "reason": "compromised_suspected",
  "replaced_by": "tsu-versions-2026b", "retire_date": "2026-12-31" },
{ "id": "tsu-versions-2026b", "alg": "ed25519", "purpose": "versions", "public_key": "...", "fingerprint": "sha256:...",
  "changed": true, "replaces": "tsu-versions-2026" }
```

| Trường | Luật (cổng kiểm) |
| --- | --- |
| `status` | `active` (mặc định), `retiring` (máy chủ còn ký tới `retire_date` để app cũ chuyển; KHÔNG dùng với `compromised`), `retired` |
| khoá cũ | `changed: true`, `reason` (`routine`/`compromised_suspected`/`compromised`), `replaced_by` trỏ khoá active cùng `purpose`, `retire_date` |
| khoá mới | `changed: true`, `replaces` trỏ ngược khoá cũ; vân tay khác mọi khoá trong tệp (cổng bắt trùng) |
| chữ ký | khoá active ký; `routine` thì khoá cũ ký chéo; khoá nghi lộ KHÔNG ký |
| `trust_anchors` | bắt buộc khi có khoá nghi lộ: `{"type":"https","url":"https://tsumind.com/.well-known/tsumind/key-continuity/<ma>.json"}` + `{"type":"sigstore","identity":"https://github.com/tsumind-org/<ma>/.github/workflows/<tệp>.yml@refs/heads/main","issuer":"https://token.actions.githubusercontent.com"}` (chỉ `main`; `rename.repo_to` phải là `https://github.com/tsumind-org/<ma>`). Thêm tuỳ chọn (lời khai, cổng không kiểm): `{"type":"pinned-in-app","apps":["<ma>"]}`, `{"type":"signed-git-tag","repo":"https://github.com/...","tag":"..."}` |
| `v: 2` | chỉ khi có ít nhất một khoá `changed: true`; không xoay ⇒ `v: 1` |

Neo `sigstore`: CI repo ký keyless `cosign sign-blob --bundle <ma>.json.sigstore.json <ma>.json` (OIDC, không khoá dài hạn); website chạy
`kiem-lien-tuc-khoa.py --sigstore <tệp>` (cần `cosign`). Có khoá nghi lộ mà không chạy `--sigstore` ⇒ chính thức thoát 1, nháp thoát 3.
Người dùng kiểm:

```sh
cosign verify-blob --bundle <ma>.json.sigstore.json \
  --certificate-identity https://github.com/tsumind-org/<repo>/.github/workflows/<tệp>@refs/heads/main \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com <ma>.json
```

**Đừng để công cụ định dạng chạm tệp đã ký** (KN-0023): đưa thư mục chứa tuyên bố và chữ ký vào `.prettierignore`. `lint-staged` chạy `prettier --write *.json` lúc commit
sẽ đổi byte và làm hỏng chữ ký.
