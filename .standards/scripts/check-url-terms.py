#!/usr/bin/env python3
"""check-url-terms.py - kiểm đường dẫn trang website và nhãn giao diện (docs/URL_AND_UI_TERMS.md, ADR-0045).

Cách dùng:
    python3 -I check-url-terms.py [--trang THƯ_MỤC]... [--chuoi TỆP]... [--bo-qua MẪU]...

--trang : thư mục trang kiểu Astro (website/src/pages). Mỗi phần đường dẫn phải là kebab-case chữ thường và không trùng tên cũ.
--chuoi : tệp chuỗi tiếng Việt .json, .arb, .resx, .resw, .xml (Android). Nhãn đúng bằng một nhãn bị cấm là LỖI. Mã nguồn không đọc được.
--bo-qua: glob so với đường dẫn, hoặc với <đường dẫn>:<khoá> để miễn một nhãn.

Mã thoát: 0 đạt, 1 có vi phạm, 2 lỗi dùng (thiếu thư mục, tệp, không đọc được, hoặc không kiểm được gì).
"""
from __future__ import annotations

import argparse
import fnmatch
import json
import re
import sys
import unicodedata
import xml.etree.ElementTree as ET
from pathlib import Path

DUOI_JSON = {".json", ".arb"}
DUOI_XML = {".resx", ".resw", ".xml"}
DUOI_TRANG = {".astro", ".md", ".mdx", ".html", ".ts", ".js"}
TEN_CU = {
    "tai-ve": "download", "huong-dan": "docs", "nhat-ky": "changelog", "bao-mat": "security", "an-toan": "security",
    "kien-truc": "architecture", "quyen-rieng-tu": "privacy", "dieu-khoan": "terms", "ban-quyen": "license",
    "chinh-sach-ky-ma": "code-signing-policy", "dinh-dang": "formats", "thu-cong": "manual", "trien-khai": "deployment",
    "bao-cao-mau": "sample-report", "luat-phat-hien": "detection-rules", "co-so-du-lieu": "database", "tinh-chinh": "tuning", "dong-lenh": "cli", "gop-y": "feedback", "ung-ho": "/ (trang ủng hộ đã bỏ, ADR-0047)",
}
KHUON = re.compile(r"[a-z0-9]+(-[a-z0-9]+)*")
BANG = Path(__file__).resolve().parent.parent / "templates" / "ui-terms.vi.json"


def bo_qua(p: Path, mau: list[str]) -> bool:
    return any(fnmatch.fnmatch(p.as_posix(), m) for m in mau)


def kiem_trang(goc: Path, mau: list[str]) -> tuple[int, list[str]]:
    dem, loi = 0, []
    for p in sorted(goc.rglob("*")):
        if not p.is_file() or p.suffix not in DUOI_TRANG or bo_qua(p, mau):
            continue
        phan = list(p.relative_to(goc).parts)
        if phan[0] == ".well-known" or any(x.startswith("_") for x in phan):  # RFC 8615; Astro bỏ qua tên bắt đầu bằng _
            continue
        dem += 1
        phan[-1] = phan[-1][: -len(p.suffix)]
        if p.suffix in {".ts", ".js"} and "." in phan[-1]:  # sitemap.xml.ts: tên tệp công bố giữ nguyên, chỉ kiểm phần gốc
            phan[-1] = phan[-1].split(".")[0]
        for x in phan:
            if x.startswith("["):  # tham số động
                continue
            if x in TEN_CU:
                loi.append(f"{p}: '{x}' là tên cũ, dùng '{TEN_CU[x]}' và chuyển 301")
            elif not KHUON.fullmatch(x):
                loi.append(f"{p}: '{x}' không phải kebab-case chữ thường ASCII")
    return dem, loi


def bang_cam() -> dict[str, str]:
    du_lieu = json.loads(BANG.read_text(encoding="utf-8"))
    return {unicodedata.normalize("NFC", s).casefold(): t["label"] for t in du_lieu["terms"].values() for s in t["avoid"]}


def nhan_json(nut, vet: str = "") -> list[tuple[str, str]]:
    if isinstance(nut, dict):
        # @khoá của ARB và khoá $... là siêu dữ liệu, không phải nhãn
        return [x for k, v in nut.items() if not str(k).startswith(("@", "$")) for x in nhan_json(v, f"{vet}.{k}" if vet else str(k))]
    if isinstance(nut, list):
        return [x for n, v in enumerate(nut) for x in nhan_json(v, f"{vet}[{n}]")]
    return [(vet, nut)] if isinstance(nut, str) else []


def nhan_xml(tho: bytes) -> list[tuple[str, str]]:
    gon = tho.replace(b"\x00", b"")  # UTF-16: bỏ byte 0 để dò được chuỗi ASCII
    if b"<!DOCTYPE" in gon or b"<!ENTITY" in gon:
        raise ValueError("tệp chuỗi không được có DOCTYPE/ENTITY")
    ra = []
    for nut in ET.fromstring(tho).iter():
        if nut.tag == "data" and nut.get("type", "System.String").startswith("System.String") and nut.get("mimetype") is None:  # .resx, .resw
            ra += [(nut.get("name", "?"), v.text or "") for v in nut.findall("value")]
        elif nut.tag == "string":  # Android
            ra.append((nut.get("name", "?"), "".join(nut.itertext())))
        elif nut.tag in {"string-array", "plurals"}:
            ra += [(f"{nut.get('name', '?')}[{n}]", "".join(v.itertext())) for n, v in enumerate(nut.findall("item"))]
    return ra


def kiem_chuoi(p: Path, cam: dict[str, str]) -> tuple[int, list[tuple[str, str]]]:
    """Trả (số nhãn đã đọc, [(khoá, vi phạm)]). Ném ValueError/ET.ParseError khi không đọc được: không đoán."""
    tho = p.read_bytes()
    nhan = nhan_json(json.loads(tho.decode("utf-8-sig"))) if p.suffix in DUOI_JSON else nhan_xml(tho)
    loi = []
    for khoa, v in nhan:
        s = unicodedata.normalize("NFC", v).strip()
        if s.casefold() in cam:
            loi.append((khoa, f"{p}: khoá '{khoa}' có nhãn '{s}' - dùng '{cam[s.casefold()]}'"))
    return len(nhan), loi


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Kiểm đường dẫn trang và nhãn giao diện (URL_AND_UI_TERMS.md).")
    ap.add_argument("--trang", action="append", default=[], metavar="THƯ_MỤC")
    ap.add_argument("--chuoi", action="append", default=[], metavar="TỆP")
    ap.add_argument("--bo-qua", action="append", default=[], metavar="MẪU")
    a = ap.parse_args(argv)
    if not a.trang and not a.chuoi:
        ap.error("cần --trang hoặc --chuoi")
    loi: list[str] = []
    dem_trang = dem_chuoi = 0
    for t in a.trang:
        if not Path(t).is_dir():
            print(f"LỖI: không có thư mục {t}", file=sys.stderr)
            return 2
        n, l = kiem_trang(Path(t), a.bo_qua)
        if not n:
            print(f"LỖI: không thấy trang nào trong {t}", file=sys.stderr)
            return 2
        dem_trang += n
        loi += l
    try:
        cam = bang_cam() if a.chuoi else {}
    except (OSError, ValueError, KeyError) as e:
        print(f"LỖI: không đọc được bảng thuật ngữ {BANG}: {e}", file=sys.stderr)
        return 2
    for c in a.chuoi:
        p = Path(c)
        if not p.is_file():
            print(f"LỖI: không có tệp {c}", file=sys.stderr)
            return 2
        if bo_qua(p, a.bo_qua):
            print(f"LƯU Ý: bỏ qua {c} (--bo-qua)")
            continue
        if p.suffix not in DUOI_JSON | DUOI_XML:
            print(f"LỖI: không hỗ trợ đuôi tệp chuỗi {c}", file=sys.stderr)
            return 2
        try:
            n, l = kiem_chuoi(p, cam)
        except (OSError, ValueError, RecursionError, ET.ParseError) as e:
            print(f"LỖI: không đọc được {c}: {e}", file=sys.stderr)
            return 2
        if not n:
            print(f"LỖI: không thấy nhãn nào trong {c}", file=sys.stderr)
            return 2
        dem_chuoi += 1
        for khoa, x in l:
            ten = f"{p.as_posix()}:{khoa}"
            if not any(ten == m or fnmatch.fnmatchcase(ten, m) for m in a.bo_qua):
                loi.append(x)
    if a.chuoi and not dem_chuoi:
        print("LỖI: mọi tệp chuỗi đều bị bỏ qua", file=sys.stderr)
        return 2
    for x in loi:
        print(f"LỖI {x}")
    print(f"Đã kiểm {dem_trang} trang, {dem_chuoi} tệp chuỗi: {len(loi)} vi phạm (URL_AND_UI_TERMS.md).")
    return 1 if loi else 0


if __name__ == "__main__":
    sys.exit(main())
