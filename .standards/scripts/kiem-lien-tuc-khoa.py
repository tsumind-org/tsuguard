#!/usr/bin/env python3
"""kiem-lien-tuc-khoa.py - kiểm Tuyên bố liên tục khoá ký của một sản phẩm (DISTRIBUTION_TRUST mục 2.1, P7-T03, D-06).

Mỗi sản phẩm có MỘT tệp tuyên bố `<ma-san-pham>.json` (khuôn `templates/lien-tuc-khoa/`), liệt kê mọi khoá ký công khai
đang dùng (updater, bản kê phiên bản, kho gói...) và cam kết khoá KHÔNG đổi khi đổi tên TsuDEV ⇒ TsuMIND. Tệp được ký
bằng CHÍNH từng khoá nó liệt kê: chữ ký tách đặt cạnh tệp, tên `<ma-san-pham>.json.<id-khoa>.sig`.

Script chỉ dùng khoá CÔNG KHAI: kiểm khuôn, tính lại vân tay, kiểm từng chữ ký trên đúng các byte của tệp.
Ed25519 viết thuần Python (RFC 8032) để chạy được ở CI không cần gói ngoài; OpenPGP dùng `gpg` với thư mục khoá tạm.

Thuật toán (`alg`):
  minisign  khoá minisign/Tauri (`public_key` = dòng base64 của tệp khoá công khai, hoặc cả tệp mã hoá base64 như cấu
            hình Tauri); chữ ký = tệp minisign (hoặc base64 của nó như `.sig` Tauri). Kiểm cả chữ ký toàn cục.
  ed25519   khoá Ed25519 thô (`public_key` = base64 32 byte); chữ ký = base64 64 byte.
  ecdsa-p256 khoá ECDSA P-256 (`public_key` = base64 SubjectPublicKeyInfo DER, như updater .NET ghim); vân tay = SHA-256
            của SPKI DER; chữ ký = base64 64 byte r||s (IEEE P1363) trên SHA-256 của tệp.
  openpgp   khoá OpenPGP bọc ASCII; chữ ký tách bọc ASCII; vân tay = 40 ký tự hex của khoá chính.

Cách dùng:
  ./scripts/kiem-lien-tuc-khoa.py <tệp.json>              kiểm khuôn + đủ chữ ký hợp lệ
  ./scripts/kiem-lien-tuc-khoa.py --nhap <tệp.json>       bản nháp: kiểm khuôn + vân tay, chữ ký nào có thì kiểm
  ./scripts/kiem-lien-tuc-khoa.py --van-tay <alg> <tệp>   in vân tay của một khoá công khai (để điền tuyên bố)

  ./scripts/kiem-lien-tuc-khoa.py --sigstore <tệp.json>   thêm: kiểm bó Sigstore `<tệp>.sigstore.json` bằng `cosign`

Khuôn `v: 1` - đổi tên, MỌI khoá `changed: false`, ký bằng chính từng khoá.
Khuôn `v: 2` (từ 13.42.0, phiếu XD-0007) - đổi tên KÈM xoay khoá. Mỗi khoá có `status`:
  active    đang dùng: `changed: false` (khoá cũ giữ nguyên) hoặc `changed: true` + `replaces` (khoá mới). PHẢI ký.
  retiring  đang thôi dùng (máy chủ còn ký tới `retire_date`), retired = đã thôi: `changed: true`, `replaced_by`, `reason`.
            reason `routine` (khoá cũ còn tin được) ⇒ PHẢI ký chéo (P7-T08).
            reason `compromised_suspected` | `compromised` ⇒ KHÔNG được ký (chữ ký của khoá có thể đã lộ không chứng minh gì;
            có tệp `.sig` cho khoá đó ⇒ trượt) và tệp PHẢI khai `trust_anchors`: neo `https` đúng URL công bố + neo `sigstore`
            (ghim repo `tsumind-org/<product>` = `rename.repo_to`, chỉ nhánh main) - neo DUY NHẤT công cụ kiểm được bằng mật mã; thoát 0 chỉ khi chạy
            `--sigstore` và bó hợp lệ (không cờ: nháp thoát 3, chính thức thoát 1). `pinned-in-app`/`signed-git-tag` chỉ là
            lời khai bổ sung, không thay được sigstore. `compromised` (đã xác nhận) phải `retired`; `retiring` chỉ cho
            `compromised_suspected` (máy chủ còn ký tới `retire_date` để app cũ chuyển sang khoá mới).
Mọi khuôn: hai khoá trùng vân tay ⇒ trượt (khoá "mới" không được là khoá cũ đổi id).

Thoát: 0 = đạt; 1 = sai khuôn/vân tay/chữ ký; 2 = lỗi dùng/thiếu công cụ; 3 = (--nhap) khuôn đạt nhưng còn thiếu chữ ký.
Không bao giờ đọc hay in khoá riêng: tệp chứa dấu hiệu khoá riêng bị từ chối ngay.
"""
from __future__ import annotations

import argparse
import base64
import binascii
import datetime as _dt
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

# ---------------------------------------------------------------------------------------------------------------------
# Ed25519 (RFC 8032 mục 5.1) - thuần Python. `ky` chỉ dùng cho kiểm thử với khoá giả; công cụ không bao giờ ký thật.
# ---------------------------------------------------------------------------------------------------------------------
_P = 2**255 - 19
_L = 2**252 + 27742317777372353535851937790883648493
_D = (-121665 * pow(121666, _P - 2, _P)) % _P
_I = pow(2, (_P - 1) // 4, _P)


def _inv(x: int) -> int:
    return pow(x, _P - 2, _P)


def _cong(a, b):
    x1, y1, z1, t1 = a
    x2, y2, z2, t2 = b
    aa = (y1 - x1) * (y2 - x2) % _P
    bb = (y1 + x1) * (y2 + x2) % _P
    cc = 2 * t1 * t2 * _D % _P
    dd = 2 * z1 * z2 % _P
    e, f, g, h = bb - aa, dd - cc, dd + cc, bb + aa
    return (e * f % _P, g * h % _P, f * g % _P, e * h % _P)


def _nhan(s: int, p):
    q = (0, 1, 1, 0)
    while s > 0:
        if s & 1:
            q = _cong(q, p)
        p = _cong(p, p)
        s >>= 1
    return q


def _bang(a, b) -> bool:
    x1, y1, z1, _ = a
    x2, y2, z2, _ = b
    return (x1 * z2 - x2 * z1) % _P == 0 and (y1 * z2 - y2 * z1) % _P == 0


def _x_tu_y(y: int, dau: int):
    if y >= _P:
        return None
    x2 = (y * y - 1) * _inv(_D * y * y + 1)
    if x2 == 0:
        return None if dau else 0
    x = pow(x2, (_P + 3) // 8, _P)
    if (x * x - x2) % _P != 0:
        x = x * _I % _P
    if (x * x - x2) % _P != 0:
        return None
    if (x & 1) != dau:
        x = _P - x
    return x


_GY = 4 * _inv(5) % _P
_G = (_x_tu_y(_GY, 0), _GY, 1, _x_tu_y(_GY, 0) * _GY % _P)


def _nen(p) -> bytes:
    x, y, z, _ = p
    zi = _inv(z)
    x, y = x * zi % _P, y * zi % _P
    return int.to_bytes(y | ((x & 1) << 255), 32, "little")


def _giai_nen(s: bytes):
    if len(s) != 32:
        return None
    y = int.from_bytes(s, "little")
    dau = y >> 255
    y &= (1 << 255) - 1
    x = _x_tu_y(y, dau)
    if x is None:
        return None
    return (x, y, 1, x * y % _P)


def _h(m: bytes) -> int:
    return int.from_bytes(hashlib.sha512(m).digest(), "little")


def ed25519_kiem(pk: bytes, msg: bytes, sig: bytes) -> bool:
    """Kiểm chữ ký Ed25519 thuần (RFC 8032). Sai độ dài/điểm không hợp lệ ⇒ False."""
    if len(pk) != 32 or len(sig) != 64:
        return False
    a = _giai_nen(pk)
    r = _giai_nen(sig[:32])
    if a is None or r is None:
        return False
    s = int.from_bytes(sig[32:], "little")
    if s >= _L:
        return False
    k = _h(sig[:32] + pk + msg) % _L
    return _bang(_nhan(s, _G), _cong(r, _nhan(k, a)))


def ed25519_khoa_cong_khai(hat: bytes) -> bytes:
    """CHỈ cho kiểm thử: khoá công khai từ hạt giống 32 byte."""
    h = hashlib.sha512(hat).digest()
    a = int.from_bytes(h[:32], "little") & ((1 << 254) - 8) | (1 << 254)
    return _nen(_nhan(a, _G))


def ed25519_ky(hat: bytes, msg: bytes) -> bytes:
    """CHỈ cho kiểm thử với hạt giống giả - công cụ không ký bằng khoá thật."""
    h = hashlib.sha512(hat).digest()
    a = int.from_bytes(h[:32], "little") & ((1 << 254) - 8) | (1 << 254)
    pk = _nen(_nhan(a, _G))
    r = _h(h[32:] + msg) % _L
    rr = _nen(_nhan(r, _G))
    k = _h(rr + pk + msg) % _L
    s = (r + k * a) % _L
    return rr + int.to_bytes(s, 32, "little")


# ---------------------------------------------------------------------------------------------------------------------
# Định dạng khoá/chữ ký
# ---------------------------------------------------------------------------------------------------------------------
class LoiKhuon(Exception):
    pass


_DAU_KHOA_RIENG = (
    "PRIVATE KEY",
    "secret key",
    "BEGIN PGP PRIVATE",
    "private_key",
    "secret_key",
    "password",
    "passphrase",
)


def _b64(s: str, ten: str) -> bytes:
    try:
        return base64.b64decode("".join(s.split()), validate=True)
    except (binascii.Error, ValueError) as e:
        raise LoiKhuon(f"{ten}: không phải base64 hợp lệ") from e


def _dong_minisign(van_ban: str) -> list[str]:
    """Trả các dòng của tệp minisign; nhận cả dạng base64 của cả tệp (cấu hình/`.sig` Tauri)."""
    t = van_ban.strip()
    if not t.startswith("untrusted comment:"):
        try:
            t = base64.b64decode("".join(t.split()), validate=True).decode("utf-8").strip()
        except (binascii.Error, ValueError, UnicodeDecodeError):
            return [van_ban.strip()]
    return [d for d in t.splitlines() if d.strip()]


def minisign_khoa(public_key: str) -> tuple[bytes, bytes]:
    """(id khoá 8 byte, khoá công khai 32 byte)."""
    dong = _dong_minisign(public_key)
    nd = dong[1] if dong and dong[0].startswith("untrusted comment:") and len(dong) >= 2 else dong[0]
    raw = _b64(nd, "public_key minisign")
    if len(raw) != 42 or raw[:2] != b"Ed":
        raise LoiKhuon("public_key minisign: phải là 42 byte bắt đầu bằng 'Ed'")
    return raw[2:10], raw[10:]


def minisign_kiem(public_key: str, msg: bytes, sig_text: str) -> str | None:
    """None nếu đạt, ngược lại lý do."""
    kid, pk = minisign_khoa(public_key)
    dong = _dong_minisign(sig_text)
    if len(dong) < 4 or not dong[0].startswith("untrusted comment:") or not dong[2].startswith("trusted comment: "):
        return "chữ ký minisign sai khuôn (cần 4 dòng: untrusted comment, chữ ký, trusted comment, chữ ký toàn cục)"
    try:
        raw = _b64(dong[1], "chữ ký minisign")
        toan_cuc = _b64(dong[3], "chữ ký toàn cục minisign")
    except LoiKhuon as e:
        return str(e)
    if len(raw) != 74 or len(toan_cuc) != 64:
        return "chữ ký minisign sai độ dài"
    alg, skid, sig = raw[:2], raw[2:10], raw[10:]
    if skid != kid:
        return "chữ ký minisign mang id khoá khác khoá đã khai"
    if alg == b"Ed":
        noi_dung = msg
    elif alg == b"ED":
        noi_dung = hashlib.blake2b(msg, digest_size=64).digest()
    else:
        return "thuật toán minisign không hỗ trợ"
    if not ed25519_kiem(pk, noi_dung, sig):
        return "chữ ký minisign KHÔNG khớp nội dung tệp"
    trusted = dong[2][len("trusted comment: "):].encode("utf-8")
    if not ed25519_kiem(pk, sig + trusted, toan_cuc):
        return "chữ ký toàn cục minisign (trusted comment) KHÔNG hợp lệ"
    return None


def ed25519_khoa(public_key: str) -> bytes:
    pk = _b64(public_key, "public_key ed25519")
    if len(pk) != 32:
        raise LoiKhuon("public_key ed25519: phải đúng 32 byte")
    return pk


# ECDSA P-256 / SHA-256 (khoá updater .NET kiểu `ECDsa.ImportSubjectPublicKeyInfo`, chữ ký IEEE P1363 r||s 64 byte) - viết
# thuần Python (FIPS 186-4, SEC 1) như Ed25519 ở trên để CI không cần gói ngoài. Chỉ KIỂM (khoá công khai), không ký.
_EP = 0xFFFFFFFF00000001000000000000000000000000FFFFFFFFFFFFFFFFFFFFFFFF
_EA = _EP - 3
_EB = 0x5AC635D8AA3A93E7B3EBBD55769886BC651D06B0CC53B0F63BCE3C3E27D2604B
_EN = 0xFFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551
_EG = (0x6B17D1F2E12C4247F8BCE6E563A440F277037D812DEB33A0F4A13945D898C296,
       0x4FE342E2FE1A7F9B8EE7EB4A7C0F9E162BCE33576B315ECECBB6406837BF51F5)
# Tiền tố DER cố định của SubjectPublicKeyInfo P-256 không nén: SEQ{SEQ{id-ecPublicKey, prime256v1}, BIT STRING 0x04||X||Y}.
_SPKI_P256 = bytes.fromhex("3059301306072a8648ce3d020106082a8648ce3d030107034200")


def _ec_cong(a, b):
    if a is None:
        return b
    if b is None:
        return a
    if a[0] == b[0]:
        if (a[1] + b[1]) % _EP == 0:
            return None
        m = (3 * a[0] * a[0] + _EA) * pow(2 * a[1], -1, _EP) % _EP
    else:
        m = (b[1] - a[1]) * pow(b[0] - a[0], -1, _EP) % _EP
    x = (m * m - a[0] - b[0]) % _EP
    return (x, (m * (a[0] - x) - a[1]) % _EP)


def _ec_nhan(k: int, p):
    r = None
    while k:
        if k & 1:
            r = _ec_cong(r, p)
        p = _ec_cong(p, p)
        k >>= 1
    return r


def ecdsa_p256_khoa(public_key: str) -> tuple[bytes, tuple[int, int]]:
    """(SPKI DER, điểm (x, y)). `public_key` = base64 SubjectPublicKeyInfo DER (91 byte) - đúng chuỗi ghim trong app."""
    der = _b64(public_key, "public_key ecdsa-p256")
    if len(der) != 91 or der[:26] != _SPKI_P256 or der[26] != 4:
        raise LoiKhuon("public_key ecdsa-p256: phải là base64 SubjectPublicKeyInfo P-256 không nén (91 byte DER)")
    x, y = int.from_bytes(der[27:59], "big"), int.from_bytes(der[59:91], "big")
    if not (x < _EP and y < _EP and (y * y - x * x * x - _EA * x - _EB) % _EP == 0):
        raise LoiKhuon("public_key ecdsa-p256: điểm không nằm trên đường cong P-256")
    return der, (x, y)


def ecdsa_p256_kiem(public_key: str, msg: bytes, sig_text: str) -> str | None:
    """None nếu đạt. Chữ ký = base64 của 64 byte r||s (IEEE P1363) trên SHA-256(msg)."""
    try:
        q = ecdsa_p256_khoa(public_key)[1]
        sig = _b64(sig_text, "chữ ký ecdsa-p256")
    except LoiKhuon as e:
        return str(e)
    if len(sig) != 64:
        return "chữ ký ecdsa-p256 phải đúng 64 byte r||s (IEEE P1363)"
    r, s = int.from_bytes(sig[:32], "big"), int.from_bytes(sig[32:], "big")
    if not (0 < r < _EN and 0 < s < _EN):
        return "chữ ký ecdsa-p256 ngoài miền"
    e = int.from_bytes(hashlib.sha256(msg).digest(), "big")
    w = pow(s, -1, _EN)
    p = _ec_cong(_ec_nhan(e * w % _EN, _EG), _ec_nhan(r * w % _EN, q))
    if p is None or p[0] % _EN != r:
        return "chữ ký ecdsa-p256 KHÔNG khớp nội dung tệp"
    return None


def _gpg() -> str | None:
    return shutil.which("gpg")


def _gpg_chay(thu_muc: str, *args: str, du_lieu: bytes | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["gpg", "--homedir", thu_muc, "--batch", "--no-tty", "--no-autostart", *args],
        input=du_lieu,
        capture_output=True,
        timeout=60,
        check=False,
    )


def openpgp_van_tay(public_key: str) -> str:
    if "BEGIN PGP PUBLIC KEY BLOCK" not in public_key:
        raise LoiKhuon("public_key openpgp: cần khối 'BEGIN PGP PUBLIC KEY BLOCK'")
    if not _gpg():
        raise RuntimeError("thiếu gpg")
    with tempfile.TemporaryDirectory() as td:
        os.chmod(td, 0o700)
        kq = _gpg_chay(td, "--with-colons", "--import-options", "show-only", "--import", du_lieu=public_key.encode())
        fprs = []
        dang_khoa_chinh = False
        for d in kq.stdout.decode("utf-8", "replace").splitlines():
            truong = d.split(":")
            if truong[0] == "pub":
                dang_khoa_chinh = True
                continue
            if truong[0] == "sub":
                dang_khoa_chinh = False
            if truong[0] == "fpr" and dang_khoa_chinh:
                fprs.append(truong[9].upper())
                dang_khoa_chinh = False
        if len(fprs) != 1:
            raise LoiKhuon(f"public_key openpgp: cần đúng 1 khoá chính, thấy {len(fprs)}")
        return fprs[0]


def openpgp_kiem(public_key: str, fpr: str, msg: bytes, sig_text: str) -> str | None:
    if not _gpg():
        raise RuntimeError("thiếu gpg")
    with tempfile.TemporaryDirectory() as td:
        os.chmod(td, 0o700)
        kq = _gpg_chay(td, "--import", du_lieu=public_key.encode())
        if kq.returncode != 0:
            return "không nhập được khoá OpenPGP"
        tm = Path(td) / "m"
        ts = Path(td) / "m.sig"
        tm.write_bytes(msg)
        ts.write_text(sig_text, encoding="utf-8")
        kq = _gpg_chay(td, "--status-fd", "1", "--verify", str(ts), str(tm))
        for d in kq.stdout.decode("utf-8", "replace").splitlines():
            truong = d.split()
            if len(truong) >= 3 and truong[0] == "[GNUPG:]" and truong[1] == "VALIDSIG":
                chinh = truong[11] if len(truong) > 11 else truong[2]
                if chinh.upper() == fpr.upper():
                    return None
                return "chữ ký OpenPGP hợp lệ nhưng bởi khoá chính khác vân tay đã khai"
        return "chữ ký OpenPGP KHÔNG hợp lệ"


def van_tay(alg: str, public_key: str) -> str:
    if alg == "minisign":
        return "sha256:" + hashlib.sha256(minisign_khoa(public_key)[1]).hexdigest()
    if alg == "ed25519":
        return "sha256:" + hashlib.sha256(ed25519_khoa(public_key)).hexdigest()
    if alg == "openpgp":
        return "openpgp:" + openpgp_van_tay(public_key)
    if alg == "ecdsa-p256":
        return "sha256:" + hashlib.sha256(ecdsa_p256_khoa(public_key)[0]).hexdigest()
    raise LoiKhuon(f"alg không hỗ trợ: {alg}")


# ---------------------------------------------------------------------------------------------------------------------
# Khuôn tuyên bố
# ---------------------------------------------------------------------------------------------------------------------
_KEBAB = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
_MUC_DICH = {"updater", "versions", "package-repo", "release", "manifest"}
_KHOA_GOC = {"v", "type", "product", "effective_date", "rename", "keys", "statement"}
_KHOA_GOC_V2 = _KHOA_GOC | {"trust_anchors"}
_KHOA_RENAME = {"brand_from", "brand_to", "names_from", "name_to", "repo_from", "repo_to"}
_KHOA_KEY = {"id", "alg", "purpose", "public_key", "fingerprint", "changed", "note"}
_KHOA_KEY_V2 = _KHOA_KEY | {"status", "reason", "replaces", "replaced_by", "retire_date"}
_ALG = ("minisign", "ed25519", "ecdsa-p256", "openpgp")
_TRANG_THAI = {"active", "retiring", "retired"}
_LY_DO = {"routine", "compromised_suspected", "compromised"}
_LY_DO_LO = {"compromised_suspected", "compromised"}
_URL_CONG_BO = "https://tsumind.com/.well-known/tsumind/key-continuity/{sp}.json"
_ISSUER_GITHUB = "https://token.actions.githubusercontent.com"
_NEO = {
    "https": {"type", "url", "note"},
    "sigstore": {"type", "identity", "issuer", "note"},
    "pinned-in-app": {"type", "apps", "note"},
    "signed-git-tag": {"type", "repo", "tag", "note"},
}


_NGAY = re.compile(r"^\d{4}-\d{2}-\d{2}$")


def la_ngay(v) -> bool:
    if not (isinstance(v, str) and _NGAY.match(v)):
        return False
    try:
        _dt.date.fromisoformat(v)
    except ValueError:
        return False
    return True


def _chuoi(v) -> str | None:
    return v if isinstance(v, str) else None


def trang_thai(k: dict) -> str:
    v = k.get("status", "active")
    return v if isinstance(v, str) else "?"


def phai_ky(k: dict) -> bool:
    """Khoá nào phải ký tuyên bố: khoá đang dùng + khoá cũ thôi dùng theo kế hoạch (ký chéo). Khoá nghi lộ thì KHÔNG."""
    return not (trang_thai(k) != "active" and _chuoi(k.get("reason")) in _LY_DO_LO)


def co_khoa_lo(du_lieu: dict) -> bool:
    keys = du_lieu.get("keys")
    return isinstance(keys, list) and any(
        isinstance(k, dict) and trang_thai(k) != "active" and _chuoi(k.get("reason")) in _LY_DO_LO for k in keys)


def _quet_khoa_rieng(obj, duong="") -> list[str]:
    loi = []
    if isinstance(obj, dict):
        for k, v in obj.items():
            if any(x in k.lower() for x in ("private", "secret", "password", "passphrase")):
                loi.append(f"trường '{duong}{k}' có tên như khoá riêng/mật khẩu - cấm trong tuyên bố")
            loi += _quet_khoa_rieng(v, f"{duong}{k}.")
    elif isinstance(obj, list):
        for i, v in enumerate(obj):
            loi += _quet_khoa_rieng(v, f"{duong}{i}.")
    return loi


def kiem_khuon(du_lieu: dict) -> list[str]:
    loi: list[str] = []
    if not isinstance(du_lieu, dict):
        return ["tệp phải là một đối tượng JSON"]
    loi += _quet_khoa_rieng(du_lieu)
    phien_ban = du_lieu.get("v")
    if type(phien_ban) is not int:  # loại True (== 1) và 2.0
        phien_ban = None
    v2 = phien_ban == 2
    thua = set(du_lieu) - (_KHOA_GOC_V2 if v2 else _KHOA_GOC)
    if thua:
        loi.append(f"trường lạ ở gốc: {sorted(thua)}")
    if phien_ban not in (1, 2):
        loi.append("'v' phải là 1 (đổi tên, khoá giữ nguyên) hoặc 2 (đổi tên kèm xoay khoá)")
    if du_lieu.get("type") != "tsumind-key-continuity":
        loi.append("'type' phải là 'tsumind-key-continuity'")
    sp = du_lieu.get("product")
    if not isinstance(sp, str) or not _KEBAB.match(sp):
        loi.append("'product' phải là mã sản phẩm kebab-case")
    if not la_ngay(du_lieu.get("effective_date")):
        loi.append("'effective_date' phải là ngày YYYY-MM-DD")
    rn = du_lieu.get("rename")
    if not isinstance(rn, dict):
        loi.append("'rename' phải là đối tượng")
    else:
        thieu = _KHOA_RENAME - set(rn)
        if thieu:
            loi.append(f"'rename' thiếu {sorted(thieu)}")
        if set(rn) - _KHOA_RENAME:
            loi.append(f"'rename' có trường lạ {sorted(set(rn) - _KHOA_RENAME)}")
        if not isinstance(rn.get("names_from"), list) or not rn.get("names_from"):
            loi.append("'rename.names_from' phải là danh sách khác rỗng")
        for k in ("repo_from", "repo_to"):
            v = rn.get(k)
            if not (isinstance(v, str) and v.startswith("https://github.com/")):
                loi.append(f"'rename.{k}' phải là URL https://github.com/...")
    st = du_lieu.get("statement")
    if not isinstance(st, str) or len(st) < 40:
        loi.append("'statement' phải là câu tuyên bố (>= 40 ký tự)")
    keys = du_lieu.get("keys")
    if not isinstance(keys, list) or not keys:
        loi.append("'keys' phải là danh sách khác rỗng")
        return loi
    ids = set()
    van_tay_da_thay: dict[str, str] = {}
    theo_id: dict[str, dict] = {}
    for i, k in enumerate(keys):
        nhan = f"keys[{i}]"
        if not isinstance(k, dict):
            loi.append(f"{nhan} phải là đối tượng")
            continue
        if set(k) - (_KHOA_KEY_V2 if v2 else _KHOA_KEY):
            loi.append(f"{nhan} có trường lạ {sorted(set(k) - (_KHOA_KEY_V2 if v2 else _KHOA_KEY))}")
        kid = k.get("id")
        if not isinstance(kid, str) or not _KEBAB.match(kid):
            loi.append(f"{nhan}.id phải là kebab-case")
        elif kid in ids:
            loi.append(f"{nhan}.id '{kid}' trùng")
        else:
            ids.add(kid)
            theo_id[kid] = k
        if k.get("alg") not in _ALG:
            loi.append(f"{nhan}.alg phải là {' | '.join(_ALG)}")
        if k.get("purpose") not in _MUC_DICH:
            loi.append(f"{nhan}.purpose phải thuộc {sorted(_MUC_DICH)}")
        if not v2 and k.get("changed") is not False:
            loi.append(f"{nhan}.changed phải là false - đổi tên KHÔNG đổi khoá (D-06); xoay khoá ⇒ khuôn v: 2 (XD-0007)")
        if v2 and not isinstance(k.get("changed"), bool):
            loi.append(f"{nhan}.changed phải là true/false")
        pkv = k.get("public_key")
        if not isinstance(pkv, str) or not pkv.strip():
            loi.append(f"{nhan}.public_key trống")
            continue
        if any(x in pkv for x in _DAU_KHOA_RIENG[:3]):
            loi.append(f"{nhan}.public_key trông như KHOÁ RIÊNG - DỪNG, không công bố (HARD STOP 4b)")
            continue
        if k.get("alg") in _ALG:
            try:
                tinh = van_tay(k["alg"], pkv)
            except LoiKhuon as e:
                loi.append(f"{nhan}: {e}")
                continue
            if k.get("fingerprint") != tinh:
                loi.append(f"{nhan}.fingerprint không khớp khoá công khai (tính được {tinh})")
            if tinh in van_tay_da_thay:
                loi.append(f"{nhan}: trùng khoá công khai với '{van_tay_da_thay[tinh]}' - mỗi khoá chỉ khai một lần, khoá mới phải là"
                           " khoá khác thật (không đổi id khoá cũ)")
            else:
                van_tay_da_thay[tinh] = str(kid)
    if v2:
        loi += _kiem_xoay(du_lieu, keys, theo_id)
    return loi


def _kiem_xoay(du_lieu: dict, keys: list, theo_id: dict[str, dict]) -> list[str]:
    """Luật riêng khuôn v2: trạng thái khoá, cặp thay thế, neo tin cậy khi có khoá nghi lộ."""
    loi: list[str] = []
    co_doi = False
    for i, k in enumerate(keys):
        if not isinstance(k, dict):
            continue
        nhan = f"keys[{i}]"
        tt = trang_thai(k)
        for f in ("replaces", "replaced_by", "reason", "status", "retire_date"):
            if f in k and not isinstance(k[f], str):
                loi.append(f"{nhan}.{f} phải là chuỗi")
        if any(f in k and not isinstance(k[f], str) for f in ("replaces", "replaced_by", "reason", "status")):
            continue
        if tt not in _TRANG_THAI:
            loi.append(f"{nhan}.status phải thuộc {sorted(_TRANG_THAI)}")
            continue
        if k.get("changed") is True:
            co_doi = True
        if tt == "active":
            for f in ("reason", "replaced_by", "retire_date"):
                if f in k:
                    loi.append(f"{nhan}: khoá active không có '{f}'")
            if k.get("changed") is True:
                cu = theo_id.get(k.get("replaces"))  # type: ignore[arg-type]
                if cu is None:
                    loi.append(f"{nhan}: khoá mới (changed: true) phải có 'replaces' trỏ tới id khoá cũ trong tệp")
                elif trang_thai(cu) == "active" or cu.get("replaced_by") != k.get("id"):
                    loi.append(f"{nhan}.replaces: khoá cũ '{k.get('replaces')}' phải retiring/retired với replaced_by = '{k.get('id')}'")
                elif cu.get("purpose") != k.get("purpose"):
                    loi.append(f"{nhan}: khoá mới phải cùng purpose với khoá nó thay")
            elif "replaces" in k:
                loi.append(f"{nhan}: 'replaces' chỉ dùng cho khoá mới (changed: true)")
        else:
            if k.get("changed") is not True:
                loi.append(f"{nhan}: khoá {tt} phải changed: true")
            if "replaces" in k:
                loi.append(f"{nhan}: khoá {tt} không có 'replaces'")
            if k.get("reason") not in _LY_DO:
                loi.append(f"{nhan}.reason phải thuộc {sorted(_LY_DO)}")
            elif k.get("reason") == "compromised" and tt != "retired":
                loi.append(f"{nhan}: khoá đã xác nhận lộ (compromised) phải 'retired' - không ký tiếp bằng khoá đó")
            if not la_ngay(k.get("retire_date")):
                loi.append(f"{nhan}.retire_date phải là ngày YYYY-MM-DD (ngày thôi ký bằng khoá này)")
            moi = theo_id.get(k.get("replaced_by"))  # type: ignore[arg-type]
            if moi is None or trang_thai(moi) != "active" or moi.get("replaces") != k.get("id"):
                loi.append(f"{nhan}.replaced_by phải trỏ tới khoá active trong tệp có replaces = '{k.get('id')}'")
    if not co_doi:
        loi.append("khuôn v: 2 chỉ dùng khi có khoá đổi (changed: true); không xoay khoá ⇒ dùng v: 1")
    st = du_lieu.get("statement")
    if co_doi and isinstance(st, str) and "mọi khoá" in st.casefold() and "giữ nguyên" in st.casefold():
        loi.append("'statement' nói mọi khoá giữ nguyên nhưng tệp có khoá đổi - viết lại câu tuyên bố cho đúng")
    neo = du_lieu.get("trust_anchors")
    if neo is not None or co_khoa_lo(du_lieu):
        rn = du_lieu.get("rename") if isinstance(du_lieu.get("rename"), dict) else {}
        loi += _kiem_neo(neo, du_lieu.get("product"), _chuoi(rn.get("repo_to")) or "", bat_buoc=co_khoa_lo(du_lieu))
    return loi


def _kiem_neo(neo, sp, repo_to: str, bat_buoc: bool) -> list[str]:
    loi: list[str] = []
    if not isinstance(neo, list) or not neo:
        return ["có khoá nghi lộ ⇒ 'trust_anchors' phải là danh sách gồm neo https + sigstore"] if bat_buoc else [
            "'trust_anchors' phải là danh sách khác rỗng"]
    loai: list[str] = []
    for i, n in enumerate(neo):
        nhan = f"trust_anchors[{i}]"
        if not isinstance(n, dict) or _chuoi(n.get("type")) not in _NEO:
            loi.append(f"{nhan}.type phải thuộc {sorted(_NEO)}")
            continue
        t = n["type"]
        loai.append(t)
        if set(n) - _NEO[t]:
            loi.append(f"{nhan} có trường lạ {sorted(set(n) - _NEO[t])}")
        if t == "https" and n.get("url") != _URL_CONG_BO.format(sp=sp):
            loi.append(f"{nhan}.url phải là {_URL_CONG_BO.format(sp=sp)}")
        if t == "sigstore":
            # Ghim repo = tsumind-org/<product> (không tin repo_to tự khai) và CHỈ nhánh main có bảo vệ: thẻ thường không có ruleset,
            # ai đẩy được thẻ ở repo đó sẽ chạy workflow tự viết xin id-token (rà độc lập lần 2).
            repo_ghim = f"https://github.com/tsumind-org/{sp}"
            mau = re.compile("^" + re.escape(repo_ghim) + r"/\.github/workflows/[A-Za-z0-9._-]+\.ya?ml@refs/heads/main$")
            if repo_to != repo_ghim:
                loi.append(f"{nhan}: neo sigstore cần rename.repo_to = {repo_ghim}")
            elif not (isinstance(n.get("identity"), str) and mau.match(n["identity"])):
                loi.append(f"{nhan}.identity phải là {repo_ghim}/.github/workflows/<tệp>.yml@refs/heads/main")
            if n.get("issuer") != _ISSUER_GITHUB:
                loi.append(f"{nhan}.issuer phải là {_ISSUER_GITHUB}")
        if t == "pinned-in-app" and not (isinstance(n.get("apps"), list) and n["apps"]
                                         and all(isinstance(a, str) and _KEBAB.match(a) for a in n["apps"])):
            loi.append(f"{nhan}.apps phải là danh sách mã sản phẩm kebab-case khác rỗng")
        if t == "signed-git-tag":
            if not (isinstance(n.get("repo"), str) and n["repo"].startswith("https://github.com/")):
                loi.append(f"{nhan}.repo phải là URL https://github.com/...")
            if not (isinstance(n.get("tag"), str) and n["tag"].strip()):
                loi.append(f"{nhan}.tag trống")
    if bat_buoc:
        if "https" not in loai:
            loi.append("có khoá nghi lộ ⇒ cần neo 'https' (URL công bố trên tsumind.com)")
        if "sigstore" not in loai:
            loi.append("có khoá nghi lộ ⇒ cần neo 'sigstore' (neo duy nhất cổng kiểm được bằng mật mã; pinned-in-app/signed-git-tag"
                       " chỉ là lời khai bổ sung)")
    return loi


def kiem_chu_ky(tep: Path, du_lieu: dict, nhap: bool) -> tuple[list[str], list[str]]:
    """(lỗi, chữ ký còn thiếu)."""
    msg = tep.read_bytes()
    loi, thieu = [], []
    for k in du_lieu["keys"]:
        sig = tep.with_name(f"{tep.name}.{k['id']}.sig")
        if not phai_ky(k):
            if sig.exists():
                loi.append(f"{sig.name}: khoá '{k['id']}' nghi lộ ({k.get('reason')}) KHÔNG được ký - chữ ký đó không chứng minh"
                           " gì, gỡ tệp .sig (XD-0007)")
            continue
        if not sig.is_file():
            thieu.append(sig.name)
            continue
        noi_dung = sig.read_text(encoding="utf-8")
        alg = k["alg"]
        if alg == "minisign":
            ly_do = minisign_kiem(k["public_key"], msg, noi_dung)
        elif alg == "ed25519":
            try:
                ly_do = None if ed25519_kiem(ed25519_khoa(k["public_key"]), msg, _b64(noi_dung, sig.name)) else (
                    "chữ ký Ed25519 KHÔNG khớp nội dung tệp")
            except LoiKhuon as e:
                ly_do = str(e)
        elif alg == "ecdsa-p256":
            ly_do = ecdsa_p256_kiem(k["public_key"], msg, noi_dung)
        else:
            ly_do = openpgp_kiem(k["public_key"], k["fingerprint"].split(":", 1)[1], msg, noi_dung)
        if ly_do:
            loi.append(f"{sig.name}: {ly_do}")
    if thieu and not nhap:
        loi.append(f"thiếu chữ ký: {', '.join(thieu)}")
    return loi, thieu


def kiem_sigstore(tep: Path, du_lieu: dict, bat_buoc: bool, nhap: bool) -> tuple[list[str], list[str], list[str]]:
    """(lỗi, còn thiếu, lưu ý) cho neo `sigstore`. bat_buoc = có cờ --sigstore (cần cosign)."""
    neo = [n for n in du_lieu.get("trust_anchors") or [] if isinstance(n, dict) and n.get("type") == "sigstore"]
    if not neo:
        return [], [], []
    bo = tep.with_name(f"{tep.name}.sigstore.json")
    if not bo.is_file():
        return ([] if nhap else [f"thiếu bó Sigstore {bo.name} (neo sigstore đã khai)"]), [bo.name], []
    if not bat_buoc:
        if co_khoa_lo(du_lieu):
            ly_do = f"có khoá nghi lộ ⇒ bó {bo.name} PHẢI được kiểm - chạy thêm --sigstore"
            return ([] if nhap else [ly_do]), ([f"{bo.name} (chưa kiểm, cần --sigstore)"] if nhap else []), []
        return [], [], [f"bó {bo.name} có nhưng CHƯA kiểm - CI chạy thêm --sigstore"]
    if not shutil.which("cosign"):
        raise RuntimeError("--sigstore cần cosign trên PATH")
    loi = []
    for n in neo:
        kq = subprocess.run(
            ["cosign", "verify-blob", "--bundle", str(bo), "--certificate-identity", n["identity"],
             "--certificate-oidc-issuer", n["issuer"], str(tep)],
            capture_output=True, timeout=120, check=False,
        )
        if kq.returncode != 0:
            loi.append(f"{bo.name}: cosign verify-blob KHÔNG đạt với danh tính {n['identity']}")
    return loi, [], []


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Kiểm Tuyên bố liên tục khoá ký (DISTRIBUTION_TRUST 2.1).")
    ap.add_argument("tep", nargs="?", help="tệp <ma-san-pham>.json")
    ap.add_argument("--nhap", action="store_true", help="bản nháp: cho phép thiếu chữ ký (thoát 3)")
    ap.add_argument("--sigstore", action="store_true", help="kiểm bó Sigstore của neo sigstore bằng cosign (CI website)")
    ap.add_argument("--van-tay", nargs=2, metavar=("ALG", "TEP_KHOA_CONG_KHAI"), help="in vân tay khoá công khai")
    a = ap.parse_args(argv)

    try:
        if a.van_tay:
            alg, duong = a.van_tay
            noi_dung = Path(duong).read_text(encoding="utf-8")
            if any(x in noi_dung for x in _DAU_KHOA_RIENG[:3]):
                print("LỖI: tệp trông như KHOÁ RIÊNG - không xử lý (HARD STOP 4b).", file=sys.stderr)
                return 1
            print(van_tay(alg, noi_dung))
            return 0
        if not a.tep:
            ap.print_usage(sys.stderr)
            return 2
        tep = Path(a.tep)
        try:
            du_lieu = json.loads(tep.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as e:
            print(f"LỖI: không đọc được {tep}: {e.__class__.__name__}", file=sys.stderr)
            return 1
        loi = kiem_khuon(du_lieu)
        if not loi and du_lieu.get("product") and tep.name != f"{du_lieu['product']}.json":
            loi.append(f"tên tệp phải là {du_lieu['product']}.json")
        thieu: list[str] = []
        luu_y: list[str] = []
        if not loi:
            l2, thieu = kiem_chu_ky(tep, du_lieu, a.nhap)
            loi += l2
            l3, t3, luu_y = kiem_sigstore(tep, du_lieu, a.sigstore, a.nhap)
            loi += l3
            thieu += t3
    except RuntimeError as e:
        print(f"LỖI công cụ: {e}", file=sys.stderr)
        return 2
    except LoiKhuon as e:
        print(f"LỖI: {e}", file=sys.stderr)
        return 1

    if loi:
        for l in loi:
            print(f"✗ {l}")
        return 1
    for l in luu_y:
        print(f"LƯU Ý: {l}")
    so = sum(1 for k in du_lieu["keys"] if phai_ky(k))
    lo = len(du_lieu["keys"]) - so
    them = f"; {lo} khoá nghi lộ không ký (neo: {', '.join(n['type'] for n in du_lieu['trust_anchors'])})" if lo else ""
    if thieu:
        da = so - len([t for t in thieu if not t.endswith(".sigstore.json")])
        print(f"◐ {tep.name}: khuôn + vân tay đạt; chữ ký {da}/{so}, còn thiếu: {', '.join(thieu)}{them}")
        return 3
    print(f"✓ {tep.name}: khuôn đạt, {so}/{so} khoá phải ký đã ký đúng nội dung tệp{them}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
