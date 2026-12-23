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
# Tệp ⇒ biểu thức; luôn lấy lần khớp ĐẦU (phiên bản của chính gói, đứng trước mọi phụ thuộc).
NOI = {
    "Cargo.toml": TOML,
    "apps/tray/src-tauri/Cargo.toml": TOML,
    "apps/tray/src-tauri/tauri.conf.json": JSON,
    "apps/tray/package.json": JSON,
    "apps/tray/package-lock.json": JSON,
}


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
    for ten, mau in NOI.items():
        tep = ROOT / ten
        chu = tep.read_text(encoding="utf-8")
        m = re.search(mau, chu)
        if not m:
            raise SystemExit(f"{ten}: không thấy dòng phiên bản")
        if m[2] == muon:
            continue
        lech += 1
        if kiem:
            print(f"::error::{ten}: phiên bản {m[2]}, thẻ cần {muon}", file=sys.stderr)
        else:
            tep.write_text(chu[: m.start(2)] + muon + chu[m.end(2):], encoding="utf-8")
            print(f"{ten}: {m[2]} -> {muon}")
    if kiem:
        return 1 if lech else 0
    print("Chạy tiếp: cargo update --workspace (gốc và apps/tray/src-tauri) để khoá phiên bản mới vào Cargo.lock.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
