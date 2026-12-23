#!/usr/bin/env python3
"""Cổng mức chuẩn công cụ (ADR-0041): đối chiếu bản công cụ repo ghim với toolchains.json của bộ quy ước.

Đọc: rust-toolchain.toml / rust-toolchain, .nvmrc / .node-version, flutter-version + java-version trong
.github/workflows, .fvmrc. Ngoại lệ có hạn: .tsu/toolchain-ngoai-le.json.

In mỗi dòng một kết quả: "DAT ...", "LUU Y ...", "TRUOT ...". Mã thoát: 0 không có TRUOT, 1 có TRUOT, 2 lỗi đầu vào.
Lệch hoặc ghim trôi: LUU Y tới hết ngày liền trước hạn chót (nang_ngay + han_ngay), TRUOT từ đúng ngày hạn chót.
--mau <thư mục>: quét mọi tệp .yml/.yaml trong thư mục mẫu; lệch là TRUOT ngay, không hạn chờ, không ngoại lệ
(LO-0064: repo con chép nguyên văn mẫu, mẫu lệch thì mọi repo con lệch theo).
Chỉ đọc tệp, không gọi mạng.
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import sys
from pathlib import Path

TROI_RUST = {"stable", "beta", "nightly"}


def so(v: str) -> tuple[int, ...]:
    return tuple(int(x) for x in re.findall(r"\d+", v))


def doc_workflow(goc: Path, tep: list[Path]) -> list[tuple[str, str, str]]:
    """Trả [(công cụ, bản, tệp:dòng)] từ các tệp workflow, đường dẫn tính từ `goc`."""
    ra: list[tuple[str, str, str]] = []
    for p in sorted(tep):
        for so_dong, dong in enumerate(p.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
            if dong.lstrip().startswith("#"):
                continue
            for cc, khoa in (("flutter", "flutter-version"), ("flutter", "FLUTTER_VERSION"), ("jdk", "java-version"),
                             ("jdk", "JAVA_VERSION"), ("node", "node-version"), ("node", "NODE_VERSION"),
                             ("rust", "toolchain")):
                # `khoa: giá trị` hoặc `KHOA=giá trị`; KHÔNG khớp `==` (biểu thức if), `$(`/`$VAR`/`${{` (giá trị động)
                m = re.search(rf"(?<![\w.-]){khoa}\s*(?::|=(?!=))\s*['\"]?([A-Za-z0-9][^'\"\s#]*)", dong)
                if m:
                    ra.append((cc, m.group(1).removeprefix("v") if cc == "node" else m.group(1),
                               f"{p.relative_to(goc)}:{so_dong}"))
    return ra


def doc_ghim(root: Path) -> list[tuple[str, str, str]]:
    """Trả [(công cụ, bản, nơi ghim)]."""
    ra: list[tuple[str, str, str]] = []
    for ten in ("rust-toolchain.toml", "rust-toolchain"):
        p = root / ten
        if p.is_file():
            t = p.read_text(encoding="utf-8", errors="replace")
            m = re.search(r'^\s*channel\s*=\s*"([^"]+)"', t, re.M)
            if m:
                ra.append(("rust", m.group(1).strip(), ten))
            elif ten == "rust-toolchain" and t.strip() and "[" not in t:
                ra.append(("rust", t.strip().splitlines()[0].strip(), ten))
            break
    for ten in (".nvmrc", ".node-version"):
        p = root / ten
        if p.is_file():
            dong = p.read_text(encoding="utf-8", errors="replace").strip().splitlines()
            if dong:
                ra.append(("node", dong[0].strip().removeprefix("v"), ten))
            break
    fvm = root / ".fvmrc"
    if fvm.is_file():
        try:
            v = json.loads(fvm.read_text(encoding="utf-8")).get("flutter")
            if v:
                ra.append(("flutter", str(v), ".fvmrc"))
        except (ValueError, AttributeError):
            pass
    wf = root / ".github" / "workflows"
    if wf.is_dir():
        ra += doc_workflow(root, list(wf.glob("*.yml")) + list(wf.glob("*.yaml")))
    return ra


def troi(cc: str, v: str) -> bool:
    if cc == "rust":
        return v in TROI_RUST
    if cc == "node":
        return v.startswith("lts") or v in {"node", "latest", "current"} or re.fullmatch(r"\d+", v) is not None
    if cc == "flutter":
        return not re.fullmatch(r"\d+\.\d+\.\d+", v)
    return False


def khop(cc: str, v: str, chuan: str | None) -> bool:
    if not chuan:
        return False
    if cc == "jdk":
        return so(v)[:1] == so(chuan)[:1]
    return v == chuan


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".")
    ap.add_argument("--chuan", required=True, help="đường dẫn toolchains.json")
    ap.add_argument("--mau", help="quét thư mục mẫu workflow thay cho repo, không hạn chờ")
    ap.add_argument("--hom-nay", help="YYYY-MM-DD, chỉ để thử")
    a = ap.parse_args()
    root = Path(a.root).resolve()
    try:
        cfg = json.loads(Path(a.chuan).read_text(encoding="utf-8"))
        bang = cfg["cong_cu"]
        han = int(cfg.get("han_ngay", 30))
    except (OSError, ValueError, KeyError) as e:
        print(f"LOI doc {a.chuan}: {e}")
        return 2
    nay = dt.date.fromisoformat(a.hom_nay) if a.hom_nay else dt.date.today()

    nl: list[dict] = []
    p_nl = root / ".tsu" / "toolchain-ngoai-le.json"
    if p_nl.is_file() and not a.mau:
        try:
            nl = json.loads(p_nl.read_text(encoding="utf-8"))
            assert isinstance(nl, list)
        except (ValueError, AssertionError):
            print(f"TRUOT {p_nl.relative_to(root)} không phải mảng JSON hợp lệ")
            return 1

    truot = False
    if a.mau:
        mau = Path(a.mau).resolve()
        if not mau.is_dir():
            print(f"LOI không có thư mục mẫu {a.mau}")
            return 2
        ghim = doc_workflow(mau, [p for p in mau.rglob("*") if p.suffix in {".yml", ".yaml"} and p.is_file()])
        if not ghim:
            print(f"LOI không đọc được dòng ghim công cụ nào trong {a.mau} - sai thư mục hoặc bộ đọc hỏng")
            return 2
    else:
        ghim = doc_ghim(root)
    if not ghim:
        print("DAT repo không ghim công cụ nào thuộc toolchains.json")
        return 0
    for cc, v, noi in ghim:
        mc = bang.get(cc)
        if not mc:
            continue
        min_bm = mc.get("toi_thieu_bao_mat")
        han_chot = dt.date.fromisoformat(mc["nang_ngay"]) + dt.timedelta(days=han)
        nhan = f"{cc} {v} ({noi})"
        do_dai = 1 if cc == "jdk" else None
        if min_bm and not troi(cc, v) and so(v)[:do_dai] < so(min_bm)[:do_dai]:
            print(f"TRUOT {nhan} dưới mức tối thiểu bảo mật {min_bm} - nâng ngay, không có hạn chờ")
            truot = True
            continue
        if not troi(cc, v) and (khop(cc, v, mc.get("chuan")) or khop(cc, v, mc.get("truoc"))):
            print(f"DAT {nhan}")
            continue
        mien = [x for x in nl if x.get("cong_cu") == cc and str(x.get("ban")) == v
                and x.get("ly_do") and dt.date.fromisoformat(str(x.get("het_han", "1970-01-01"))) >= nay]
        if mien:
            print(f"LUU Y {nhan} ngoại lệ tới {mien[0]['het_han']}: {mien[0]['ly_do']}")
            continue
        ly = "ghim trôi (phải ghim bản chính xác)" if troi(cc, v) else f"lệch mức chuẩn {mc.get('chuan')} (cho phép {mc.get('truoc')})"
        if a.mau:
            print(f"TRUOT {nhan} {ly} - mẫu không có hạn chờ")
            truot = True
        elif nay < han_chot:
            print(f"LUU Y {nhan} {ly} - TRƯỢT từ {han_chot.strftime('%d/%m/%Y')}")
        else:
            print(f"TRUOT {nhan} {ly} - hết hạn chờ, TRƯỢT từ {han_chot.strftime('%d/%m/%Y')}")
            truot = True
    return 1 if truot else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as e:  # noqa: BLE001 - mọi lỗi đầu vào bất ngờ phải lộ ra thành "cổng lỗi", không trôi im lặng
        print(f"LOI {type(e).__name__}: {e}")
        sys.exit(2)
