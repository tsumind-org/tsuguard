#!/usr/bin/env python3
"""Gom giấy phép + NOTICE của mọi phụ thuộc nằm trong bản phát hành Windows thành một tệp chữ đi kèm bộ cài.

    python3 -I packaging/giay_phep_ben_thu_ba.py THIRD-PARTY-NOTICES.txt

Nguồn: `cargo metadata` của hai workspace (đích Windows và musl) + gói npm chạy thật của khay (`npm ls --omit=dev`, cần `npm ci`
trước). Gói không kèm tệp giấy phép ⇒ ghi biểu thức SPDX đã khai; không có cả hai ⇒ dừng.
"""
from __future__ import annotations

import json
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
TEN = re.compile(r"^(licen[cs]e|copying|notice|unlicense|copyright)", re.I)
WORKSPACE = [
    ("Cargo.toml", ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-musl"]),
    ("apps/tray/src-tauri/Cargo.toml", ["x86_64-pc-windows-msvc"]),
]


def chay(lenh: list[str], cwd: pathlib.Path) -> dict:
    exe = shutil.which(lenh[0]) or lenh[0]  # npm.cmd trên Windows
    return json.loads(subprocess.run([exe, *lenh[1:]], cwd=cwd, stdout=subprocess.PIPE, check=True).stdout)


def tu_cargo(manifest: str, dich: str) -> dict:
    d = chay(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", dich,
              "--manifest-path", str(ROOT / manifest)], ROOT)
    goi = {p["id"]: p for p in d["packages"]}
    nut = {n["id"]: n for n in d["resolve"]["nodes"]}
    cho, thay = list(d["workspace_members"]), set()
    while cho:
        i = cho.pop()
        if i in thay:
            continue
        thay.add(i)
        # Chỉ phụ thuộc thường (kind null): build/dev không nằm trong bản phát hành.
        cho += [x["pkg"] for x in nut[i]["deps"] if any(k["kind"] is None for k in x["dep_kinds"])]
    return {(goi[i]["name"], goi[i]["version"]): (goi[i]["license"], pathlib.Path(goi[i]["manifest_path"]).parent)
            for i in thay if goi[i]["source"]}


def tu_npm() -> dict:
    tray = ROOT / "apps" / "tray"
    khoa = json.loads((tray / "package-lock.json").read_text(encoding="utf-8"))["packages"]
    return {(k.split("node_modules/")[-1], v["version"]): (v.get("license"), tray / k)
            for k, v in khoa.items() if k and not v.get("dev") and (tray / k).is_dir()}


def main(argv: list[str]) -> int:
    if len(argv) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    tat = tu_npm()
    for m, dich in WORKSPACE:
        for x in dich:
            tat.update(tu_cargo(m, x))
    khoi, theo_chu = [], {}
    for (ten, ban), (spdx, thu_muc) in sorted(tat.items()):
        tep = sorted(f for f in thu_muc.iterdir() if f.is_file() and TEN.match(f.name))
        if not tep and not spdx:
            raise SystemExit(f"{ten} {ban}: không có giấy phép")
        chu = "\n\n".join(f.read_text(encoding="utf-8", errors="replace").strip() for f in tep)
        theo_chu.setdefault(chu or f"Giấy phép khai trong gói: {spdx}", []).append(f"{ten} {ban} ({spdx or 'xem dưới'})")
    for chu, goi in theo_chu.items():
        khoi.append("\n".join(goi) + "\n\n" + chu)
    vach = "\n\n" + "=" * 78 + "\n\n"
    pathlib.Path(argv[0]).write_text(
        "Tsu Guard dùng các thành phần của bên thứ ba dưới đây, mỗi thành phần theo giấy phép riêng của nó."
        + vach + vach.join(khoi) + "\n", encoding="utf-8")
    print(f"{len(tat)} gói, {len(theo_chu)} văn bản giấy phép")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
