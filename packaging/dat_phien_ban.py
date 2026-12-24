#!/usr/bin/env python3
"""Đặt hoặc kiểm phiên bản `YY.M.DDNN` ở mọi nơi khai phiên bản (VERSIONING.md 2.2).

    python3 -I packaging/dat_phien_ban.py 26.12.2401          # ghi, rồi commit qua PR trước khi tạo thẻ
    python3 -I packaging/dat_phien_ban.py --kiem 26.12.2401   # chỉ đọc; lệch ⇒ thoát 1 (release.yml dùng)

Cargo và Tauri dùng semver nên số 0 đầu của DDNN bị bỏ: `26.12.0401` ghi thành `26.12.401` (update/version.rs đọc lại đúng).
"""
from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
KHUON = re.compile(r"^([0-9]{2})\.([1-9]|1[0-2])\.(0[1-9]|[12][0-9]|3[01])([0-9]{2})$")
TOML = r'(?m)^(version = ")([^"]+)(")'
JSON = r'(?m)^(  "version": ")([^"]+)(")'
# Phụ thuộc nội bộ của workspace khai kèm phiên bản: bỏ sót thì cargo không giải được (gặp ở bản đầu 24/12/2026).
NOI_BO = r'(?m)^(tsuguard-[a-z]+ = \{ version = ")([^"]+)(")'
KHOA_NPM = r'(?m)^(      "name": "tsuguard-tray",\n      "version": ")([^"]+)(")'
# Tệp ⇒ biểu thức; luôn lấy lần khớp ĐẦU (phiên bản của chính gói, đứng trước mọi phụ thuộc).
NOI = {
    "Cargo.toml": TOML,
    "apps/tray/src-tauri/Cargo.toml": TOML,
    "apps/tray/src-tauri/tauri.conf.json": JSON,
    "apps/tray/package.json": JSON,
    "apps/tray/package-lock.json": JSON,
}
# Tệp ⇒ biểu thức; đổi MỌI lần khớp.
NOI_MOI_LAN = {
    "crates/tsuguard-agent/Cargo.toml": NOI_BO,
    "crates/tsuguard-cli/Cargo.toml": NOI_BO,
    "apps/tray/package-lock.json": KHOA_NPM,
}


def cac_noi(goc: pathlib.Path = ROOT):
    """Từng (tệp, biểu thức, số lần khớp tối đa; 0 = mọi lần)."""
    for ten, mau in NOI.items():
        yield goc / ten, mau, 1
    for ten, mau in NOI_MOI_LAN.items():
        yield goc / ten, mau, 0


def khoa_cargo_lech(muon: str, goc: pathlib.Path = ROOT):
    """Gói `tsuguard*` trong các Cargo.lock không ở phiên bản `muon` (bỏ `tsuguard-fuzz`, gói thử có phiên bản riêng)."""
    for ten in ("Cargo.lock", "apps/tray/src-tauri/Cargo.lock", "fuzz/Cargo.lock"):
        for goi, ban in re.findall(r'(?m)^name = "(tsuguard[a-z-]*)"\nversion = "([^"]+)"', (goc / ten).read_text(encoding="utf-8")):
            if goi != "tsuguard-fuzz" and ban != muon:
                yield ten, f"{goi} {ban}"


def semver(v: str) -> str:
    m = KHUON.match(v)
    if not m or m[4] == "00":
        raise SystemExit(f"phiên bản sai khuôn YY.M.DDNN: {v}")
    return f"{int(m[1])}.{int(m[2])}.{int(m[3] + m[4])}"


def main(argv: list[str]) -> int:
    kiem = argv[:1] == ["--kiem"]
    doi_so = argv[1:] if kiem else argv
    if len(doi_so) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    muon = semver(doi_so[0])
    lech = 0
    for tep, mau, toi_da in cac_noi():
        ten = tep.relative_to(ROOT)
        chu = tep.read_text(encoding="utf-8")
        cu = [m[2] for m in re.finditer(mau, chu)][: toi_da or None]
        if not cu:
            raise SystemExit(f"{ten}: không thấy dòng phiên bản")
        sai = sorted({v for v in cu if v != muon})
        if not sai:
            continue
        lech += 1
        if kiem:
            print(f"::error::{ten}: phiên bản {', '.join(sai)}, thẻ cần {muon}", file=sys.stderr)
        else:
            tep.write_text(re.sub(mau, lambda m: m[1] + muon + m[3], chu, count=toi_da), encoding="utf-8")
            print(f"{ten}: {', '.join(sai)} -> {muon}")
    if kiem:
        # Cargo.lock lệch chỉ lộ ở `--locked` của job sau, khi thẻ đã đẩy ⇒ bắt ngay tại đây.
        for ten, sai in khoa_cargo_lech(muon):
            lech += 1
            print(f"::error::{ten}: {sai}, thẻ cần {muon}", file=sys.stderr)
        return 1 if lech else 0
    print("Chạy tiếp: cargo update --workspace (gốc, apps/tray/src-tauri, fuzz) để khoá phiên bản mới vào Cargo.lock.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
