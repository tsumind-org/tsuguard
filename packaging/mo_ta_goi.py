#!/usr/bin/env python3
"""Sinh + ký mô tả gói cập nhật một chạm (ADR-0013 mục 5, APP_INTEGRITY.md mục 2.7.1).

    python3 -I packaging/mo_ta_goi.py --version 26.12.2401 --dist dist --out mo-ta

Khoá riêng (PEM PKCS#8 Ed25519) CHỈ đọc từ biến môi trường `TSUGUARD_UPDATER_KEY` và đưa cho `openssl` qua stdin: không ghi đĩa, không
in, không nằm trong tham số dòng lệnh. Khoá công khai suy ra từ nó PHẢI có trong `data/updater/jwks.json` (cũng là khoá ghim ở
`keys::RELEASE`, test `keys.rs` giữ hai nơi khớp nhau): lệch thì dừng trước khi ký.

Kết quả trong `--out`: `tsuguard_<V>_update-windows-x64.json` và `.json.sig` (JWS tách `<header>..<chữ ký>`, như bản kê phiên bản).
Chỉ dùng thư viện chuẩn + `openssl` >= 3.0 (có sẵn trên runner ubuntu).
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
JWKS = ROOT / "data" / "updater" / "jwks.json"
PRODUCT = "tsuguard"
ENV_KEY = "TSUGUARD_UPDATER_KEY"
VERSION_RE = re.compile(r"^[0-9]{2}\.[1-9][0-9]?\.[0-3][0-9]{3}$")
MAX_PACKAGE = 256 * 1024 * 1024  # trần của app (release.rs MAX_INSTALLER_BYTES)
# Đích ⇒ (platform, arch, tên gói) - khớp `installer_name`/`descriptor_name` của crates/tsuguard-core/src/update/release.rs.
DICH = {"windows-x64": ("windows", "x64", "{p}_{v}_windows-x64-setup.exe")}
SPKI = bytes.fromhex("302a300506032b6570032100")  # tiền tố DER SubjectPublicKeyInfo của Ed25519


class Loi(Exception):
    """Lỗi dừng phát hành; thông báo không bao giờ chứa dữ liệu khoá."""


def b64u(b: bytes) -> str:
    return base64.urlsafe_b64encode(b).rstrip(b"=").decode()


def openssl(args: list[str], stdin: bytes | None = None) -> bytes:
    r = subprocess.run(["openssl", *args], input=stdin, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, check=False)
    if r.returncode != 0:
        raise Loi(f"openssl {args[0]} lỗi (mã {r.returncode})")  # bỏ stderr: không để lọt nội dung khoá vào log
    return r.stdout


def cong_khai(key: bytes) -> bytes:
    der = openssl(["pkey", "-in", "/dev/stdin", "-pubout", "-outform", "DER"], key)
    if len(der) != 44 or not der.startswith(SPKI):
        raise Loi(f"{ENV_KEY} không phải khoá Ed25519")
    return der[len(SPKI):]


def kid_da_ghim(jwks: dict, pub: bytes) -> str:
    for k in jwks["keys"]:
        if k.get("crv") == "Ed25519" and k.get("x") == b64u(pub):
            return k["kid"]
    raise Loi("khoá công khai của TSUGUARD_UPDATER_KEY không có trong data/updater/jwks.json (chưa ghim hoặc sai khoá)")


def mo_ta(version: str, dist: pathlib.Path, dich: str = "windows-x64") -> bytes:
    if not VERSION_RE.match(version):
        raise Loi(f"phiên bản sai khuôn: {version}")
    if dich not in DICH:
        raise Loi(f"đích lạ: {dich}")
    platform, arch, mau = DICH[dich]
    goi = dist / mau.format(p=PRODUCT, v=version)
    if not goi.is_file():
        raise Loi(f"thiếu gói {goi.name}")
    size = goi.stat().st_size
    if not 0 < size <= MAX_PACKAGE:
        raise Loi(f"cỡ gói ngoài khoảng cho phép: {size}")
    with goi.open("rb") as f:
        sha = hashlib.file_digest(f, "sha256").hexdigest()
    d = {"v": 1, "product": PRODUCT, "platform": platform, "arch": arch, "version": version,
         "asset": goi.name, "size": size, "sha256": sha}
    return (json.dumps(d, separators=(",", ":")) + "\n").encode()


def ky(body: bytes, key: bytes, jwks: dict) -> bytes:
    pub = cong_khai(key)
    h = b64u(json.dumps({"alg": "EdDSA", "kid": kid_da_ghim(jwks, pub)}, separators=(",", ":")).encode())
    with tempfile.TemporaryDirectory() as t:
        d = pathlib.Path(t)
        (d / "vao").write_bytes(f"{h}.{b64u(body)}".encode())
        (d / "cong-khai.der").write_bytes(SPKI + pub)
        sig = openssl(["pkeyutl", "-sign", "-rawin", "-inkey", "/dev/stdin", "-in", str(d / "vao")], key)
        (d / "sig").write_bytes(sig)
        openssl(["pkeyutl", "-verify", "-rawin", "-pubin", "-keyform", "DER", "-inkey", str(d / "cong-khai.der"),
                 "-in", str(d / "vao"), "-sigfile", str(d / "sig")])
    return f"{h}..{b64u(sig)}\n".encode()


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description="Sinh + ký mô tả gói cập nhật")
    ap.add_argument("--version", required=True)
    ap.add_argument("--dist", type=pathlib.Path, required=True)
    ap.add_argument("--out", type=pathlib.Path, required=True)
    ap.add_argument("--dich", default="windows-x64", help="danh sách đích cách nhau bằng dấu phẩy")
    a = ap.parse_args(argv)
    dich = [x for x in a.dich.split(",") if x]
    try:
        key = os.environ.pop(ENV_KEY, "").encode()
        if not key.strip():
            raise Loi(f"thiếu {ENV_KEY} - chủ dự án chưa nạp vào Environment `release` (ADR-0013 mục 5)")
        if not dich or len(set(dich)) != len(dich):
            raise Loi("--dich rỗng hoặc trùng")
        ghim = json.loads(JWKS.read_text(encoding="utf-8"))
        ra = []
        for x in dich:
            body = mo_ta(a.version, a.dist, x)
            ra.append((x, body, ky(body, key, ghim)))
    except Loi as e:
        print(f"::error::{e}", file=sys.stderr)
        return 1
    a.out.mkdir(parents=True, exist_ok=True)
    for x, body, sig in ra:
        ten = f"{PRODUCT}_{a.version}_update-{x}.json"
        (a.out / ten).write_bytes(body)
        (a.out / f"{ten}.sig").write_bytes(sig)
        print(body.decode(), end="")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
