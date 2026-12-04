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
  openpgp   khoá OpenPGP bọc ASCII; chữ ký tách bọc ASCII; vân tay = 40 ký tự hex của khoá chính.

Cách dùng:
  ./scripts/kiem-lien-tuc-khoa.py <tệp.json>              kiểm khuôn + đủ chữ ký hợp lệ
  ./scripts/kiem-lien-tuc-khoa.py --nhap <tệp.json>       bản nháp: kiểm khuôn + vân tay, chữ ký nào có thì kiểm
  ./scripts/kiem-lien-tuc-khoa.py --van-tay <alg> <tệp>   in vân tay của một khoá công khai (để điền tuyên bố)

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
    raise LoiKhuon(f"alg không hỗ trợ: {alg}")


# ---------------------------------------------------------------------------------------------------------------------
# Khuôn tuyên bố
# ---------------------------------------------------------------------------------------------------------------------
_KEBAB = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
_MUC_DICH = {"updater", "versions", "package-repo", "release", "manifest"}
_KHOA_GOC = {"v", "type", "product", "effective_date", "rename", "keys", "statement"}
_KHOA_RENAME = {"brand_from", "brand_to", "names_from", "name_to", "repo_from", "repo_to"}
_KHOA_KEY = {"id", "alg", "purpose", "public_key", "fingerprint", "changed", "note"}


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
    thua = set(du_lieu) - _KHOA_GOC
    if thua:
        loi.append(f"trường lạ ở gốc: {sorted(thua)}")
    if du_lieu.get("v") != 1:
        loi.append("'v' phải là 1")
    if du_lieu.get("type") != "tsumind-key-continuity":
        loi.append("'type' phải là 'tsumind-key-continuity'")
    sp = du_lieu.get("product")
    if not isinstance(sp, str) or not _KEBAB.match(sp):
        loi.append("'product' phải là mã sản phẩm kebab-case")
    ngay = du_lieu.get("effective_date")
    try:
        _dt.date.fromisoformat(ngay)  # type: ignore[arg-type]
    except (TypeError, ValueError):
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
    for i, k in enumerate(keys):
        nhan = f"keys[{i}]"
        if not isinstance(k, dict):
            loi.append(f"{nhan} phải là đối tượng")
            continue
        if set(k) - _KHOA_KEY:
            loi.append(f"{nhan} có trường lạ {sorted(set(k) - _KHOA_KEY)}")
        kid = k.get("id")
        if not isinstance(kid, str) or not _KEBAB.match(kid):
            loi.append(f"{nhan}.id phải là kebab-case")
        elif kid in ids:
            loi.append(f"{nhan}.id '{kid}' trùng")
        else:
            ids.add(kid)
        if k.get("alg") not in ("minisign", "ed25519", "openpgp"):
            loi.append(f"{nhan}.alg phải là minisign | ed25519 | openpgp")
        if k.get("purpose") not in _MUC_DICH:
            loi.append(f"{nhan}.purpose phải thuộc {sorted(_MUC_DICH)}")
        if k.get("changed") is not False:
            loi.append(f"{nhan}.changed phải là false - đổi tên KHÔNG đổi khoá (D-06); xoay khoá dùng runbook ký chéo P7-T08")
        pkv = k.get("public_key")
        if not isinstance(pkv, str) or not pkv.strip():
            loi.append(f"{nhan}.public_key trống")
            continue
        if any(x in pkv for x in _DAU_KHOA_RIENG[:3]):
            loi.append(f"{nhan}.public_key trông như KHOÁ RIÊNG - DỪNG, không công bố (HARD STOP 4b)")
            continue
        if k.get("alg") in ("minisign", "ed25519", "openpgp"):
            try:
                tinh = van_tay(k["alg"], pkv)
            except LoiKhuon as e:
                loi.append(f"{nhan}: {e}")
                continue
            if k.get("fingerprint") != tinh:
                loi.append(f"{nhan}.fingerprint không khớp khoá công khai (tính được {tinh})")
    return loi


def kiem_chu_ky(tep: Path, du_lieu: dict, nhap: bool) -> tuple[list[str], list[str]]:
    """(lỗi, chữ ký còn thiếu)."""
    msg = tep.read_bytes()
    loi, thieu = [], []
    for k in du_lieu["keys"]:
        sig = tep.with_name(f"{tep.name}.{k['id']}.sig")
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
        else:
            ly_do = openpgp_kiem(k["public_key"], k["fingerprint"].split(":", 1)[1], msg, noi_dung)
        if ly_do:
            loi.append(f"{sig.name}: {ly_do}")
    if thieu and not nhap:
        loi.append(f"thiếu chữ ký: {', '.join(thieu)}")
    return loi, thieu


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Kiểm Tuyên bố liên tục khoá ký (DISTRIBUTION_TRUST 2.1).")
    ap.add_argument("tep", nargs="?", help="tệp <ma-san-pham>.json")
    ap.add_argument("--nhap", action="store_true", help="bản nháp: cho phép thiếu chữ ký (thoát 3)")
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
        if not loi:
            l2, thieu = kiem_chu_ky(tep, du_lieu, a.nhap)
            loi += l2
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
    so = len(du_lieu["keys"])
    if thieu:
        print(f"◐ {tep.name}: khuôn + vân tay đạt; chữ ký {so - len(thieu)}/{so}, còn thiếu: {', '.join(thieu)}")
        return 3
    print(f"✓ {tep.name}: khuôn đạt, {so}/{so} khoá đã ký đúng nội dung tệp")
    return 0


if __name__ == "__main__":
    sys.exit(main())
