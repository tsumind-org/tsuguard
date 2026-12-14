#!/usr/bin/env python3
"""check-nen-tang-dung.py - dò nội dung nền tảng đã dừng phát triển trên giao diện (PRODUCT_POLICY.md mục 5.1 điểm 4a, ADR-0009
mục 2.4 điểm 2, phiếu HD-0151 - chủ dự án yêu cầu 10/12/2026).

Cách dùng:
    python3 -I check-nen-tang-dung.py [--cho-phep NỀN_TẢNG]... [--bo-qua MẪU]... ĐƯỜNG_DẪN...

ĐƯỜNG_DẪN là tệp hoặc thư mục giao diện (mã website, bản dựng `dist/`, tệp chuỗi app, README). Quét đệ quy tệp văn bản
(*.astro, *.html, *.ts, *.tsx, *.js, *.jsx, *.mjs, *.vue, *.svelte, *.md, *.mdx, *.json, *.arb, *.dart, *.xml, *.resx, *.rc,
*.yml, *.yaml); bỏ node_modules, .git, .standards, build, target, bộ đệm build (.open-next, .astro, .wrangler...), thư mục và tệp test
(test/, tests/, *.test.*, *.spec.*), CHANGELOG*.

Luật (mỗi dòng khớp là một LỖI):
  - "tạm dừng phát triển", "ngừng phát triển", "tạm ngưng phát triển" (không phân biệt hoa thường).
  - Tên nền tảng đã dừng (Linux, macOS, iOS, iPadOS) cùng dòng với "tạm dừng", "sắp có", "coming soon", "paused" trong vòng 60 ký tự.
Quét MÃ NGUỒN giao diện (không quét docs/, ADR - ghi lịch sử quyết định; bản dựng minified dễ báo nhầm). --bo-qua so với đường dẫn
như đã truyền vào ⇒ viết glob bắt đầu bằng *. Ghi chú phát hành mới nằm trong CHANGELOG* không được quét - rà tay.
--cho-phep linux: nền tảng đang phát triển ở repo này (vd. Lotus Share làm Linux song song - ADR-0009 mục 2.4 điểm 1) không bị báo.

Không dò: khoá `paused` của bản kê phiên bản (`versions*.json`, `latest.json`, `manifest*.json` - dữ liệu máy đọc, APP_INTEGRITY.md
2.1.1), nhật ký phiên bản (CHANGELOG*, thư mục changelog/, UpdateLog/ - lịch sử giữ nguyên văn). Ngoại lệ khác ⇒ --bo-qua <glob> kèm
lý do trong README/ARCHITECTURE của repo; cổng in LƯU Ý số tệp bỏ qua.

Mã thoát: 0 đạt, 1 có vi phạm, 2 lỗi dùng.
"""
from __future__ import annotations

import argparse
import fnmatch
import os
import re
import stat
import sys
import unicodedata
from pathlib import Path, PurePosixPath

DUOI = {".astro", ".html", ".htm", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".vue", ".svelte", ".md", ".mdx", ".json",
        ".arb", ".dart", ".xml", ".resx", ".rc", ".yml", ".yaml", ".txt",
        ".cs", ".xaml", ".rs", ".kt", ".webmanifest", ".toml", ".po"}
THU_MUC_BO = {"node_modules", ".git", ".standards", "build", "target", ".dart_tool", "__pycache__", ".next", "logs", "changelog",
              "UpdateLog", ".github", ".open-next", ".vercel", ".wrangler", ".astro", ".svelte-kit", ".turbo", "coverage",
              "test", "tests", "__tests__"}
MAU_BO_MAC_DINH = ["changelog*", "versions*.json", "latest*.json", "manifest*.json", "*.lock", "package-lock.json", "*.test.*",
                   "*.spec.*", "*_test.dart"]
TOI_DA_BYTE = 4 * 1024 * 1024
NEN_TANG = {"linux": r"linux", "macos": r"mac\s?os|os\s?x|máy\s+mac", "ios": r"ipados|ios|iphone|ipad"}
CUM_DUNG = re.compile(r"(tạm\s+dừng|tạm\s+ngưng|ngừng)\s+phát\s+triển", re.I)
TRANG_THAI = r"(tạm\s+dừng|tạm\s+ngưng|đang\s+dừng|tạm\s+hoãn|chưa\s+hỗ\s+trợ|sắp\s+có|coming\s+soon|paused)"
# khoảng giữa tên nền tảng và trạng thái không được vượt qua Android/Windows (trạng thái khi đó thuộc nền tảng đang làm)
GIUA = r"(?:(?!android|windows).){0,60}?"


def mau_nen_tang(cho_phep: set[str]) -> re.Pattern | None:
    con = [v for k, v in NEN_TANG.items() if k not in cho_phep]
    if not con:
        return None
    ten = r"\b(?:" + "|".join(con) + r")\b"
    return re.compile(rf"{ten}{GIUA}{TRANG_THAI}|{TRANG_THAI}{GIUA}{ten}", re.I)


def gom_tep(duong_dan: list[str]) -> list[Path]:
    tep = []
    for d in duong_dan:
        p = Path(d)
        if p.is_symlink():
            continue
        if p.is_file():
            tep.append(p)
        elif p.is_dir():
            for goc, thu_muc, ten in os.walk(p):
                thu_muc[:] = sorted(t for t in thu_muc if t not in THU_MUC_BO)
                for t in sorted(ten):
                    q = Path(goc) / t
                    if q.suffix.lower() in DUOI and stat.S_ISREG(os.lstat(q).st_mode):
                        tep.append(q)
        else:
            raise FileNotFoundError(d)
    return tep


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Dò nội dung nền tảng đã dừng phát triển trên giao diện (PRODUCT_POLICY.md 5.1).")
    ap.add_argument("duong_dan", nargs="+")
    ap.add_argument("--cho-phep", action="append", default=[], choices=sorted(NEN_TANG), metavar="NỀN_TẢNG")
    ap.add_argument("--bo-qua", action="append", default=[], metavar="MẪU")
    a = ap.parse_args(argv)
    try:
        tep = gom_tep(a.duong_dan)
    except FileNotFoundError as e:
        print(f"LỖI: không có tệp/thư mục {e}", file=sys.stderr)
        return 2
    mau = mau_nen_tang(set(a.cho_phep))
    vi_pham = bo = da_kiem = 0
    for p in tep:
        rel = PurePosixPath(p.as_posix().removeprefix("./"))
        if any(fnmatch.fnmatch(rel.name.lower(), m) for m in MAU_BO_MAC_DINH) or \
                any(fnmatch.fnmatch(str(rel), m) for m in a.bo_qua):
            bo += 1
            continue
        try:
            if p.stat().st_size > TOI_DA_BYTE:
                bo += 1
                continue
            du_lieu = p.read_bytes()
            ma_hoa = "utf-16" if du_lieu[:2] in (b"\xff\xfe", b"\xfe\xff") else "utf-8-sig"  # .rc/.resx Windows
            van_ban = unicodedata.normalize("NFC", du_lieu.decode(ma_hoa, errors="replace"))
        except OSError as e:
            print(f"LỖI {p}: không đọc được - {e}", file=sys.stderr)
            return 2
        da_kiem += 1
        for so, dong in enumerate(van_ban.splitlines(), 1):
            if CUM_DUNG.search(dong) or (mau and mau.search(dong)):
                trich = dong.strip()
                trich = trich if len(trich) <= 120 else trich[:117] + "..."
                print(f"LỖI {p}:{so}: nội dung nền tảng đã dừng - {trich}")
                vi_pham += 1
    if bo:
        print(f"LƯU Ý: bỏ qua {bo} tệp (bản kê phiên bản, nhật ký phiên bản, tệp > 4 MiB hoặc khớp --bo-qua).")
    print(f"Đã kiểm {da_kiem} tệp: {vi_pham} dòng vi phạm (PRODUCT_POLICY.md mục 5.1 điểm 4a, HD-0151).")
    return 1 if vi_pham else 0


if __name__ == "__main__":
    sys.exit(main())
