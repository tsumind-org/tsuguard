#!/usr/bin/env python3
"""Gom giấy phép + NOTICE của mọi phụ thuộc nằm trong bản phát hành Windows thành một tệp chữ đi kèm bộ cài.

    python3 -I packaging/giay_phep_ben_thu_ba.py THIRD-PARTY-NOTICES.txt

Nguồn: `cargo metadata` của hai workspace (đích Windows và musl) + gói npm chạy thật của khay (`npm ls --omit=dev`, cần `npm ci`
trước) + musl (liên kết tĩnh vào ELF cho WSL). Gói không kèm tệp giấy phép ⇒ ghi tác giả + văn bản chuẩn của SPDX đã khai; không
tìm được văn bản ⇒ dừng. Thông báo của thư viện chuẩn Rust chép nguyên tệp ra `RUST-LIBRARY-NOTICES.html` cạnh tệp đích.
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


def tep_giay_phep(thu_muc: pathlib.Path) -> list[pathlib.Path]:
    return sorted(f for f in thu_muc.iterdir() if f.is_file() and TEN.match(f.name))


def thu_muc_goi(p: dict) -> pathlib.Path:
    """Gói lấy từ git nằm trong workspace của repo nguồn: giấy phép có thể ở thư mục cha, tới gốc bản checkout."""
    d = goc = pathlib.Path(p["manifest_path"]).parent
    while p["source"].startswith("git+") and not tep_giay_phep(d):
        if (d / ".git").exists() or d.parent == d:
            return goc
        d = d.parent
    return d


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
    return {(goi[i]["name"], goi[i]["version"]): (goi[i]["license"], thu_muc_goi(goi[i]), goi[i]["authors"] or [goi[i]["repository"] or "không khai"])
            for i in thay if goi[i]["source"]}


def tu_npm() -> dict:
    tray = ROOT / "apps" / "tray"
    khoa = json.loads((tray / "package-lock.json").read_text(encoding="utf-8"))["packages"]
    return {(k.split("node_modules/")[-1], v["version"]): (v.get("license"), tray / k, [])
            for k, v in khoa.items() if k and not v.get("dev") and (tray / k).is_dir()}


def van_ban_chuan(spdx: str, sysroot: pathlib.Path, tat: dict) -> str:
    """Văn bản của giấy phép đầu tiên trong biểu thức: bản kèm bộ công cụ Rust, hoặc của gói khác khai đúng giấy phép đó."""
    ma = re.split(r"\s+OR\s+|/", spdx.strip("()"))[0].strip()
    tep = sysroot / "share" / "doc" / "rust" / "licenses" / f"{ma}.txt"
    if tep.is_file():
        return tep.read_text(encoding="utf-8")
    for khai, thu_muc, _ in tat.values():
        if khai == ma and (f := tep_giay_phep(thu_muc)):
            return f[0].read_text(encoding="utf-8", errors="replace")
    raise SystemExit(f"không có văn bản cho giấy phép {ma}")


def bo_dong_ban_quyen(chu: str) -> str:
    """Văn bản mượn của gói khác: bỏ dòng bản quyền của họ và chỗ trống mẫu, tránh ghi sai chủ sở hữu."""
    return "\n".join(d for d in chu.splitlines() if not re.match(r"\s*copyright\s*(\(c\)|©|<|\d)", d, re.I)).strip()


def main(argv: list[str]) -> int:
    if len(argv) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    sys.stdout.reconfigure(encoding="utf-8")  # stdout của runner Windows có thể là cp1252
    dich_tep = pathlib.Path(argv[0]).resolve()
    sysroot = pathlib.Path(subprocess.run(["rustc", "--print", "sysroot"], cwd=ROOT, stdout=subprocess.PIPE, check=True,
                                          encoding="utf-8").stdout.strip())
    shutil.copyfile(sysroot / "share" / "doc" / "rust" / "COPYRIGHT-library.html", dich_tep.parent / "RUST-LIBRARY-NOTICES.html")
    tat = tu_npm()
    for m, dich in WORKSPACE:
        for x in dich:
            tat.update(tu_cargo(m, x))
    khoi, theo_chu = [], {}
    for (ten, ban), (spdx, thu_muc, tac_gia) in sorted(tat.items()):
        tep = tep_giay_phep(thu_muc)
        if not tep and not spdx:
            raise SystemExit(f"{ten} {ban}: không có giấy phép")
        chu = "\n\n".join(f.read_text(encoding="utf-8", errors="replace").strip() for f in tep)
        if not chu:
            chu = (f"Gói không kèm tệp giấy phép. Tác giả hoặc nguồn: {', '.join(tac_gia) or 'không khai'}. Văn bản chuẩn của giấy phép đã khai:"
                   f"\n\n{bo_dong_ban_quyen(van_ban_chuan(spdx, sysroot, tat))}")
        theo_chu.setdefault(chu, []).append(f"{ten} {ban} ({spdx or 'xem dưới'})")
    for chu, goi in theo_chu.items():
        khoi.append("\n".join(goi) + "\n\n" + chu)
    khoi.append("musl libc (trong ELF cho WSL)\n\n" + (ROOT / "packaging" / "musl-COPYRIGHT.txt").read_text(encoding="utf-8").strip())
    vach = "\n\n" + "=" * 78 + "\n\n"
    dich_tep.write_text(
        "Tsu Guard dùng các thành phần của bên thứ ba dưới đây, mỗi thành phần theo giấy phép riêng của nó. "
        "Thư viện chuẩn Rust: xem RUST-LIBRARY-NOTICES.html."
        + vach + vach.join(khoi) + "\n", encoding="utf-8")
    print(f"{len(tat)} gói, {len(theo_chu)} văn bản giấy phép")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
