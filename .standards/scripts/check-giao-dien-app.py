#!/usr/bin/env python3
"""check-giao-dien-app.py - cổng tĩnh giao diện app/website (DESIGN_SYSTEM.md mục 1.1, v5.2.0; phiếu XD-0061, chủ dự án 13/12/2026).

Cách dùng:
    python3 -I check-giao-dien-app.py [--bo-qua MẪU]... ĐƯỜNG_DẪN...

ĐƯỜNG_DẪN là tệp hoặc thư mục mã giao diện + tệp chuỗi (lib/, src/, app/src/main/res/, l10n/...). Quét đệ quy; bỏ node_modules, .git,
.standards, build, target, .dart_tool, thư mục test, bộ đệm build, tệp > 4 MiB.

Luật A - tương phản biểu tượng/menu với nền thật (mỗi ca là một LỖI):
  A1 Dart `NavigationBarThemeData(...)` có `indicatorColor:` mà thiếu `iconTheme:`.
  A2 Dart `NavigationRailThemeData(...)` / `NavigationRail(...)` có `indicatorColor:` mà thiếu `selectedIconTheme:`.
  A3 Dart `NavigationBar(...)` tự đặt `indicatorColor:` (widget không có tham số màu biểu tượng ⇒ đặt ở NavigationBarThemeData kèm iconTheme).
  A4 Dart `TabBar(...)` / `TabBarTheme(...)` / `TabBarThemeData(...)` có `indicator:` (viên chỉ báo nằm SAU chữ/biểu tượng) mà thiếu
     `labelColor:`.
  A5 Android XML `BottomNavigationView` / `NavigationRailView` / `NavigationBarView` có `itemActiveIndicatorStyle` mà thiếu `itemIconTint`.
Luật B - bộ chọn chế độ giao diện đúng thứ tự "Sáng / Tối / Hệ thống", nhãn đúng "Hệ thống":
  B1 Bộ ba nhãn chuỗi (trong nháy hoặc giữa thẻ) Sáng, Tối, Hệ thống/Theo hệ thống... đứng gần nhau (<= 600 ký tự) sai thứ tự hoặc nhãn
     thứ ba khác "Hệ thống". Ở TỆP CHUỖI (.arb, .json, .resx, .po, .rc, tệp trong thư mục i18n/l10n/locales/lang, app_localizations*.dart)
     thứ tự là thứ tự khoá, không phải thứ tự hiển thị ⇒ chỉ kiểm nhãn.
  B2 Danh sách Dart `[...]` chứa đủ ThemeMode.light/.dark/.system sai thứ tự.
  B3 Dart dựng giao diện từ `ThemeMode.values` (`ThemeMode.values.map(` hoặc `in ThemeMode.values`) - thứ tự enum là system, light, dark.
  B4 Tệp chuỗi .arb/.json: khoá có "theme"/"mode"/"giaoDien"/"cheDo" + "system"/"heThong" mà giá trị khác "Hệ thống".
Luật C - hành vi widget dễ sai (CẢNH BÁO, không tính vi phạm, không làm đỏ CI):
  C1 Dart `SnackBar(...)` có `action:` mà thiếu `persist:` - từ Flutter 3.47 `persist` mặc định = `action != null` ⇒ SnackBar có nút
     KHÔNG tự ẩn, nằm mãi qua mọi màn (KN-0060). Đặt tường minh, vd. `persist: MediaQuery.accessibleNavigationOf(context)` + `duration`.

Giới hạn (cổng tĩnh, dò theo mẫu chữ): không hiểu chuỗi Dart ba nháy (nhiều dòng) và chuỗi raw; không bắt nhãn viết hoa toàn bộ
(SÁNG/TỐI), `navigationBarTheme.copyWith(indicatorColor: ...)`, danh sách ThemeMode dài > 800 ký tự; lời gọi không đóng ngoặc chỉ xét 2 000
ký tự sau nó. Có thể báo nhầm khi "Hệ thống" (mục menu) đứng gần "Sáng"/"Tối" (buổi) trong 600 ký tự. Phần cổng không thấy do test đo thật bắt.
Ngoại lệ ⇒ --bo-qua <glob> (so với đường dẫn như đã truyền) kèm một dòng lý do trong README/ARCHITECTURE; cổng in LƯU Ý số tệp bỏ qua.
Cổng tĩnh không thay test đo thật: mẫu templates/app-ui/flutter/tuong_phan_dieu_huong_test.dart, templates/app-ui/web/tuong-phan-dieu-huong.spec.ts.

Mã thoát: 0 đạt, 1 có vi phạm, 2 lỗi dùng.
"""
from __future__ import annotations

import argparse
import fnmatch
import json
import os
import re
import stat
import sys
import unicodedata
from pathlib import Path, PurePosixPath

DUOI = {".dart", ".arb", ".json", ".xml", ".html", ".htm", ".astro", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".vue", ".svelte",
        ".cs", ".xaml", ".axaml", ".kt", ".java", ".rs", ".resx", ".rc", ".po", ".qml", ".py", ".slint"}
THU_MUC_BO = {"node_modules", ".git", ".standards", "build", "target", ".dart_tool", "__pycache__", ".next", "logs", ".github",
              ".open-next", ".vercel", ".wrangler", ".astro", ".svelte-kit", ".turbo", "coverage", "test", "tests", "__tests__",
              "integration_test", "dist", "bin", "obj", ".gradle"}
MAU_BO_MAC_DINH = ["*.test.*", "*.spec.*", "*_test.dart", "package-lock.json", "*.lock", "*.min.js", "*.g.dart", "*.freezed.dart"]
TOI_DA_BYTE = 4 * 1024 * 1024
CUA_SO = 600

SANG, TOI, HE = "S", "T", "H"
NHAN = r"(Sáng|Tối|Hệ\s+thống|Theo\s+hệ\s+thống|Mặc\s+định\s+(?:của\s+)?hệ\s+thống|Giống\s+hệ\s+thống|Tự\s+động\s+theo\s+hệ\s+thống)"
MAU_NHAN = re.compile(r"""(?:["'`>])\s*""" + NHAN + r"""\s*(?=["'`<])""")
MAU_THEME_MODE_DS = re.compile(r"\[([^\[\]]{0,800})\]", re.S)
MAU_THEME_MODE = re.compile(r"ThemeMode\.(light|dark|system)\b")
MAU_VALUES = re.compile(r"ThemeMode\.values\s*\.\s*map\s*[(<]|\bin\s+ThemeMode\.values\b")
MAU_KHOA_HE = re.compile(r"(theme|mode|giaodien|chedo|appearance).*(system|hethong)|(system|hethong).*(theme|mode|giaodien|chedo)", re.I)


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


def bo_chu_thich_dart(s: str) -> str:
    """Thay chú thích // và /* */ bằng khoảng trắng (giữ vị trí dòng); bỏ qua bên trong chuỗi."""
    ra, i, n = [], 0, len(s)
    while i < n:
        c = s[i]
        if c in "'\"":
            j = i + 1
            while j < n and s[j] != c and s[j] != "\n":
                j += 2 if s[j] == "\\" else 1
            ra.append(s[i:j + 1])
            i = j + 1
        elif s.startswith("//", i):
            j = s.find("\n", i)
            j = n if j < 0 else j
            ra.append(" " * (j - i))
            i = j
        elif s.startswith("/*", i):
            j = s.find("*/", i + 2)
            j = n if j < 0 else j + 2
            ra.append(re.sub(r"[^\n]", " ", s[i:j]))
            i = j
        else:
            ra.append(c)
            i += 1
    return "".join(ra)


def ghep_ngoac(s: str) -> dict[int, int]:
    """Ghép '(' với ')' khớp trong một lượt (tuyến tính), bỏ qua ngoặc nằm trong chuỗi một dòng."""
    cap, ngan, i, n = {}, [], 0, len(s)
    while i < n:
        c = s[i]
        if c in "'\"":
            j = i + 1
            while j < n and s[j] != c and s[j] != "\n":
                j += 2 if s[j] == "\\" else 1
            i = j + 1
            continue
        if c == "(":
            ngan.append(i)
        elif c == ")" and ngan:
            cap[ngan.pop()] = i
        i += 1
    return cap


def doi_so(s: str, mo: int, cap: dict[int, int]) -> str:
    """Phần đối số giữa '(' tại vị trí mo và ')' khớp; không khớp thì 2 000 ký tự sau nó."""
    return s[mo + 1:cap[mo]] if mo in cap else s[mo + 1:mo + 2000]


def co_tham_so(doi: str, ten: str) -> bool:
    return re.search(rf"(?<![\w.]){ten}\s*:", doi) is not None


def dong(s: str, vt: int) -> int:
    return s.count("\n", 0, vt) + 1


def kiem_dart(van_ban: str) -> list[tuple[int, str]]:
    s = bo_chu_thich_dart(van_ban)
    cap = ghep_ngoac(s)
    loi = []
    for m in re.finditer(r"(?<![\w.])(NavigationBarThemeData|NavigationRailThemeData|NavigationRail|NavigationBar|TabBarThemeData|"
                         r"TabBarTheme|TabBar)\s*(?:<[^>()]*>)?\s*\(", s):
        ten, d = m.group(1), doi_so(s, m.end() - 1, cap)
        so = dong(s, m.start())
        if ten == "NavigationBarThemeData" and co_tham_so(d, "indicatorColor") and not co_tham_so(d, "iconTheme"):
            loi.append((so, "A1 NavigationBarThemeData có indicatorColor mà thiếu iconTheme (biểu tượng đang chọn sẽ lấy màu mặc định "
                            "Material 3, dễ trắng trên viên nhạt)"))
        elif ten in ("NavigationRailThemeData", "NavigationRail") and co_tham_so(d, "indicatorColor") \
                and not co_tham_so(d, "selectedIconTheme"):
            loi.append((so, f"A2 {ten} có indicatorColor mà thiếu selectedIconTheme"))
        elif ten == "NavigationBar" and co_tham_so(d, "indicatorColor"):
            loi.append((so, "A3 NavigationBar tự đặt indicatorColor - đặt trong NavigationBarThemeData kèm iconTheme"))
        elif ten in ("TabBar", "TabBarTheme", "TabBarThemeData") and co_tham_so(d, "indicator") and not co_tham_so(d, "labelColor"):
            loi.append((so, f"A4 {ten} có indicator (viên sau chữ/biểu tượng) mà thiếu labelColor"))
    for m in MAU_THEME_MODE_DS.finditer(s):
        gia_tri = MAU_THEME_MODE.findall(m.group(1))
        if sorted(gia_tri) == ["dark", "light", "system"] and gia_tri != ["light", "dark", "system"]:
            loi.append((dong(s, m.start()), f"B2 danh sách ThemeMode theo thứ tự {', '.join(gia_tri)} - cần light, dark, system "
                                             "(Sáng / Tối / Hệ thống)"))
    for m in MAU_VALUES.finditer(s):
        loi.append((dong(s, m.start()), "B3 dựng bộ chọn từ ThemeMode.values (thứ tự enum system, light, dark) - liệt kê "
                                         "[ThemeMode.light, ThemeMode.dark, ThemeMode.system]"))
    return loi


def kiem_xml(van_ban: str) -> list[tuple[int, str]]:
    loi = []
    s = re.sub(r"<!--.*?-->", lambda m: re.sub(r"[^\n]", " ", m.group(0)), van_ban, flags=re.S)
    for m in re.finditer(r"<([\w.]*(?:BottomNavigationView|NavigationRailView|NavigationBarView))\b([^>]*)>", s, re.S):
        if "itemActiveIndicatorStyle" in m.group(2) and "itemIconTint" not in m.group(2):
            loi.append((dong(s, m.start()), f"A5 {m.group(1).rsplit('.', 1)[-1]} có itemActiveIndicatorStyle mà thiếu itemIconTint"))
    return loi


def loai_nhan(t: str) -> str:
    t = " ".join(t.split()).lower()
    return SANG if t == "sáng" else TOI if t == "tối" else HE


THU_MUC_CHUOI = {"i18n", "l10n", "locales", "locale", "lang", "langs", "translations"}


def la_tep_chuoi(p: Path) -> bool:
    return p.suffix.lower() in {".arb", ".json", ".resx", ".po", ".rc"} or p.name.startswith("app_localizations") \
        or any(t.lower() in THU_MUC_CHUOI for t in p.parts[:-1])


def kiem_nhan(van_ban: str, chi_nhan: bool = False) -> list[tuple[int, str]]:
    loi, ds = [], [(loai_nhan(m.group(1)), m.start(), " ".join(m.group(1).split())) for m in MAU_NHAN.finditer(van_ban)]
    i = 0
    while i + 2 < len(ds):
        bo = ds[i:i + 3]
        if {b[0] for b in bo} == {SANG, TOI, HE} and bo[2][1] - bo[0][1] <= CUA_SO:
            thu_tu = [b[0] for b in bo]
            nhan_he = next(b[2] for b in bo if b[0] == HE)
            # "Theo hệ thống" của bộ chọn NGÔN NGỮ cạnh "Hệ thống" của chế độ: bỏ nhãn ngôn ngữ rồi xét lại bộ ba.
            if nhan_he != "Hệ thống" and i + 3 < len(ds) and ds[i + 3][0] == HE and ds[i + 3][2] == "Hệ thống" \
                    and ds[i + 3][1] - bo[0][1] <= CUA_SO:
                del ds[next(k for k in range(i, i + 3) if ds[k][0] == HE)]
                continue
            if thu_tu != [SANG, TOI, HE] and not chi_nhan:
                loi.append((dong(van_ban, bo[0][1]), "B1 bộ chọn chế độ theo thứ tự " + " / ".join(b[2] for b in bo)
                            + " - cần Sáng / Tối / Hệ thống"))
            elif nhan_he != "Hệ thống":
                loi.append((dong(van_ban, bo[2][1]), f'B1 nhãn "{nhan_he}" - cần đúng "Hệ thống"'))
            i += 3
        else:
            i += 1
    return loi


def kiem_chuoi_json(van_ban: str) -> list[tuple[int, str]]:
    try:
        du_lieu = json.loads(van_ban)
    except (ValueError, RecursionError):
        return []
    loi = []

    def duyet(o, tien_to=""):
        if isinstance(o, dict):
            for k, v in o.items():
                if k.startswith("@"):
                    continue
                duong = f"{tien_to}.{k}" if tien_to else k
                if isinstance(v, str):
                    khoa = re.sub(r"[_\-.\s]", "", duong)
                    if MAU_KHOA_HE.search(khoa) and " ".join(v.split()) != "Hệ thống" and re.search(r"hệ\s*thống", v, re.I):
                        vt = van_ban.find(f'"{k}"')
                        loi.append((dong(van_ban, max(vt, 0)), f'B4 khoá {duong} = "{v}" - nhãn chế độ cần đúng "Hệ thống"'))
                else:
                    duyet(v, duong)
    duyet(du_lieu)
    return loi


def kiem_dart_canh_bao(van_ban: str) -> list[tuple[int, str]]:
    """Luật C (cảnh báo): SnackBar có action mà thiếu persist (KN-0060)."""
    s = bo_chu_thich_dart(van_ban)
    cap = ghep_ngoac(s)
    ra = []
    for m in re.finditer(r"(?<![\w.])SnackBar\s*\(", s):
        d = doi_so(s, m.end() - 1, cap)
        if co_tham_so(d, "action") and not co_tham_so(d, "persist"):
            ra.append((dong(s, m.start()), "C1 SnackBar có action mà thiếu persist - Flutter 3.47+ không tự ẩn (đặt persist tường minh, "
                                           "TESTING_QUALITY.md mục 5, KN-0060)"))
    return ra


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Cổng tĩnh tương phản điều hướng + bộ chọn chế độ giao diện (DESIGN_SYSTEM.md 1.1).")
    ap.add_argument("duong_dan", nargs="+")
    ap.add_argument("--bo-qua", action="append", default=[], metavar="MẪU")
    a = ap.parse_args(argv)
    try:
        tep = gom_tep(a.duong_dan)
    except FileNotFoundError as e:
        print(f"LỖI: không có tệp/thư mục {e}", file=sys.stderr)
        return 2
    vi_pham = bo = da_kiem = canh_bao = 0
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
            ma_hoa = "utf-16" if du_lieu[:2] in (b"\xff\xfe", b"\xfe\xff") else "utf-8-sig"
            van_ban = unicodedata.normalize("NFC", du_lieu.decode(ma_hoa, errors="replace"))
        except OSError as e:
            print(f"LỖI {p}: không đọc được - {e}", file=sys.stderr)
            return 2
        da_kiem += 1
        duoi = p.suffix.lower()
        loi = kiem_nhan(bo_chu_thich_dart(van_ban) if duoi == ".dart" else van_ban, chi_nhan=la_tep_chuoi(p))
        if duoi == ".dart":
            loi += kiem_dart(van_ban)
        elif duoi == ".xml":
            loi += kiem_xml(van_ban)
        elif duoi in (".arb", ".json"):
            if not any(l.startswith("B1") for _, l in loi):  # B1 đã báo nhãn thì không báo trùng B4
                loi += kiem_chuoi_json(van_ban)
        for so, ly_do in sorted(loi):
            print(f"LỖI {p}:{so}: {ly_do}")
            vi_pham += 1
        if duoi == ".dart":
            for so, ly_do in kiem_dart_canh_bao(van_ban):
                print(f"CẢNH BÁO {p}:{so}: {ly_do}")
                canh_bao += 1
    if bo:
        print(f"LƯU Ý: bỏ qua {bo} tệp (test, mã sinh, tệp > 4 MiB hoặc khớp --bo-qua).")
    print(f"Đã kiểm {da_kiem} tệp: {vi_pham} vi phạm (DESIGN_SYSTEM.md mục 1.1 - tương phản điều hướng, Sáng / Tối / Hệ thống; XD-0061)"
          + (f", {canh_bao} cảnh báo luật C." if canh_bao else "."))
    return 1 if vi_pham else 0


if __name__ == "__main__":
    sys.exit(main())
