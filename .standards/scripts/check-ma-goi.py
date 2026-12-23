#!/usr/bin/env python3
r"""check-ma-goi.py - dò mã gói/định danh `tsudev` ở nơi người dùng thấy khi cài (NAMING_CONVENTION.md mục 21.4, phiếu HD-0217 -
chủ dự án 15/12/2026: mọi mã gói `tsudev` đổi thành `tsumind`, định danh hiện có đổi ở bản phát hành kế của repo).

Cách dùng:
    python3 -I check-ma-goi.py [--root THƯ_MỤC] [--bo-qua GLOB]... [--han YYYYMMDD]

Quét tệp git theo dõi (không có git ⇒ duyệt thư mục). Mỗi dòng khớp là một VI PHẠM:
  A. Manifest winget (*.yaml/*.yml có `PackageIdentifier:`): mọi dòng chứa `tsudev`.
  B. Manifest Scoop (*.json trong thư mục `bucket/`, `scoop/` hoặc có cả "version" lẫn "url"/"architecture" ở gốc): mọi dòng chứa `tsudev`.
  C. Gói APT/RPM: tệp `control` (Debian) và `*.spec` (RPM): dòng chứa `tsudev`, TRỪ dòng `Provides:`, `Replaces:`, `Conflicts:`,
     `Breaks:`, `Obsoletes:` (gói chuyển tiếp hợp lệ - mục 21.4 bảng cách đổi).
  D. `app-integrity.json`, `network-egress.json`: mọi dòng chứa `tsudev`.
  E. Lệnh cài trong README/tài liệu/website (*.md, *.mdx, *.html, *.astro, *.ts, *.tsx, *.js, *.jsx, *.mjs, *.vue, *.svelte, *.ps1, *.sh):
     dòng có lệnh cài (`winget install|upgrade`, `scoop install|bucket add`, `apt(-get) install`, `dnf|yum|zypper install`,
     `brew install|tap`, `choco install`, `irm|iwr|Invoke-RestMethod|Invoke-WebRequest ... | iex`, `curl|wget ... | sh|bash`) mà chứa
     `tsudev`; hoặc mã gói nằm riêng trong hằng/trường (LO-0043): tên có từ winget/scoop/apt/rpm/dnf/brew/choco/pkg, giá trị là chuỗi
     `tsudev.<Ten>`/`tsudev-<ten>` (vd. `WINGET_ID = 'tsudev.X'`, `pkg: "tsudev-x"`; có `/` là tên repo, không tính). Xét từng dòng và từng hằng đơn:
     mảng, biểu thức (`x ? 'tsudev.X' : null`, `winget={'tsudev.X'}`) và lệnh nối dòng (`\`, backtick PowerShell) có mã gói ở dòng sau thì không bắt (chấp nhận bỏ sót).
  F. Tệp khai đóng gói (v13.98.1): `packaging/package.json` và cấu hình Tauri (`tauri.conf.json`, `tauri.<nền tảng>.conf.json`): mọi giá
     trị chuỗi chứa `tsudev`, báo theo đường khoá (vd. `linux.command`). `package.json` TRỪ khoá giữ tên cũ hợp lệ hoặc chỉ là lời ghi:
     `formerNames`, `legacyTagPrefix`, `tagRegex`, `rule`, `note`, `plannedNote`, `licenseNote`. JSON hỏng ⇒ xét từng dòng, không bỏ qua.
     Khoá giữ tên cũ chỉ được bỏ khi giá trị là chuỗi/danh sách chuỗi; đối tượng lồng bên trong vẫn xét.
  G. Tệp đóng gói theo dòng (v13.98.1): Homebrew `Casks/*.rb`, `Formula/*.rb`; MSIX `AppxManifest.xml`, `*.appxmanifest`; `*.desktop`;
     `packaging/deb|rpm/make_config.yaml`: mọi dòng chứa `tsudev`, trừ dòng chuyển tiếp như luật C.
Không quét `.iss`/`.nsh` (chủ yếu là mã gỡ bản cũ, buộc giữ tên cũ) và định danh nội bộ (Cargo.toml, Gradle, pubspec): việc đổi theo TSUMIND_MIGRATION.md mục 0.5, rà bằng `git grep -i tsudev`.
Nhận dạng Scoop rộng có chủ ý: mọi *.json dưới thư mục tên `bucket/` hoặc `scoop/` ở bất kỳ cấp nào. Thư mục bỏ qua (logs/...) cũng
khớp ở mọi cấp (vd. `src/logs/`).
Không tính: đường `/.well-known/tsudev/` (hợp đồng vĩnh viễn, APP_INTEGRITY.md 2.1, XD-0062); dòng có `TMNC-EXCEPTION` (kèm lý do);
CHANGELOG*, thư mục logs/, docs/adr/, .standards/, migrations/, node_modules/, .git/ (lịch sử giữ nguyên văn); luật E bỏ tệp test
(thư mục test/, tests/, __tests__/, tệp *.test.*, *.spec.<đuôi mã> - dữ liệu thử, không phải lệnh người dùng thấy).
Miễn trừ theo tệp (cho JSON, `control`, nơi không đặt được chú thích cùng dòng): tệp `.standards-ma-goi-bo-qua` ở gốc repo, mỗi dòng
`<glob>  # <lý do>` (BẮT BUỘC có lý do; dấu `#` phải có khoảng trắng hai bên; thiếu lý do hoặc glob chỉ gồm ký tự đại diện như `*`, `**/*` = VI PHẠM), dòng trống/chỉ chú thích bỏ qua. `--bo-qua GLOB` cộng thêm (dùng tay).
Hẹp hơn, NÊN dùng trước: `<glob> :: <chuỗi>  # <lý do>` chỉ miễn đúng chuỗi đó (phân biệt hoa thường, phải chứa `tsudev` và dài hơn chính nó);
chỗ khác trong tệp vẫn bị bắt.
Glob so với đường dẫn tương đối (vd. `bucket/tsucwico.json`); cổng in LƯU Ý số tệp được miễn và từng glob.

Hạn miễn trừ (LO-0043): lý do có `hạn DD/MM/YYYY` (sau `TMNC-EXCEPTION` hoặc trong tệp miễn trừ) thì chỉ có hiệu lực tới hết ngày đó; quá hạn,
ngày sai hoặc hạn viết khác mẫu (`hạn 31-01-2027`, `hạn tới 31/01/2027`) ⇒ hết miễn, không im lặng thành vĩnh viễn. Không ghi hạn ⇒ không thời hạn (chỉ cho định danh vĩnh viễn).

--han YYYYMMDD: trước ngày này có vi phạm ⇒ mã 3 (LƯU Ý); từ ngày này ⇒ mã 1 (TRƯỢT). Ngày hôm nay chỉ ghi đè được bằng
STANDARDS_TODAY khi STANDARDS_TEST=1 (kiểm thử), không dùng để né hạn.

Mã thoát: 0 đạt, 1 có vi phạm (TRƯỢT), 2 lỗi dùng, 3 có vi phạm nhưng chưa tới --han (LƯU Ý).
"""
from __future__ import annotations

import argparse
import fnmatch
import json
import os
import re
import subprocess
import sys
import unicodedata
from datetime import date
from pathlib import Path, PurePosixPath

TSUDEV = re.compile(r"tsudev", re.I)
WELL_KNOWN = re.compile(r"/\.well-known/tsudev/", re.I)
CHUYEN_TIEP = re.compile(r"^\s*(Provides|Replaces|Conflicts|Breaks|Obsoletes)\s*:", re.I)
LENH_CAI = re.compile(
    r"\bwinget\s+(install|upgrade)\b|\bscoop\s+(install|bucket\s+add)\b|\bapt(-get)?\s+install\b|\b(dnf|yum|zypper)\s+install\b"
    r"|\bbrew\s+(install|tap)\b|\bchoco\s+install\b|\b(irm|iwr|Invoke-RestMethod|Invoke-WebRequest)\b.*\|\s*iex\b|\b(curl|wget)\b.*\|\s*(sudo\s+)?(ba)?sh\b",
    re.I,
)
TAURI = re.compile(r"^tauri(\.[A-Za-z0-9_-]+)?\.conf\.json5?$")
DONG_GOI = re.compile(
    r"(^|/)(Casks|Formula)/(.+/)?[^/]+\.rb$|(^|/)AppxManifest\.xml$|\.appxmanifest$|\.desktop$|(^|/)packaging/(deb|rpm)/make_config\.ya?ml$",
    re.I,
)
TACH_LY_DO = re.compile(r"\s+#\s+")
KHOA_CU = {"formerNames", "legacyTagPrefix", "tagRegex", "rule", "note", "plannedNote", "licenseNote"}
# Mã gói nằm riêng trong hằng/trường: tên kênh là một từ trọn trong wingetId, WINGET_X, aptPkg (không khớp caption, chapter).
_KENH = ("winget", "scoop", "apt", "rpm", "dnf", "brew", "choco", "pkg")
HANG_GOI = re.compile(
    r"(?:(?<![A-Za-z])(?:%s)(?![a-z])|(?:%s)(?![a-z])|(?<![A-Z])(?:%s)(?![A-Za-z]))[\w$]{0,40}[\"']?\s{0,20}(?::\s{0,20}\w{1,40}\s{0,20})?[:=]\s{0,20}"
    r"([\"'`])(?i:tsudev)[.\-][\w.\-]{1,100}\1"
    % ("|".join(_KENH), "|".join(k.capitalize() for k in _KENH), "|".join(k.upper() for k in _KENH))
)
HAN_MIEN = re.compile(r"\bhạn\s{0,20}:?\s{0,20}(\d{1,2})/(\d{1,2})/(\d{4})(?!\d)", re.I)
# Có từ hạn đi với thứ giống ngày nhưng không đúng mẫu HAN_MIEN (giới hạn 10/20 không phải hạn ngày).
HAN_SAI = re.compile(r"(?<!giới )(?<!gioi )\bh[ạa]n\b\D{0,20}(?:\d{1,4}[./\-]\d{1,2}|20\d\d)", re.I)
DUOI_E = {".md", ".mdx", ".html", ".htm", ".astro", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".vue", ".svelte", ".ps1", ".sh"}
BO_THU_MUC = ("logs/", "docs/adr/", ".standards/", "migrations/", "node_modules/", ".git/")
TOI_DA = 2_000_000
TEP_BO_QUA = ".standards-ma-goi-bo-qua"
TEST_RE = re.compile(r"(^|/)(tests?|__tests__)/|\.(test|spec)\.[A-Za-z0-9]+$")


def ds_tep(root: Path) -> list[str]:
    try:
        r = subprocess.run(["git", "-C", str(root), "ls-files", "-z"], capture_output=True, check=True)
        return [p for p in r.stdout.decode("utf-8", "replace").split("\0") if p]
    except (OSError, subprocess.CalledProcessError):
        out = []
        for d, dirs, files in os.walk(root):
            dirs[:] = [x for x in dirs if x not in {".git", "node_modules"}]
            for f in files:
                out.append(str(PurePosixPath(Path(d, f).relative_to(root).as_posix())))
        return out


def bi_bo(rel: str) -> bool:
    ten = PurePosixPath(rel).name
    if ten.upper().startswith("CHANGELOG"):
        return True
    p = "/" + rel
    return any(p.startswith("/" + t) or ("/" + t) in p for t in BO_THU_MUC)


def la_scoop(rel: str, text: str) -> bool:
    parts = PurePosixPath(rel).parts
    if any(x in ("bucket", "scoop") for x in parts[:-1]):
        return True
    try:
        d = json.loads(text)
    except ValueError:
        return False
    return isinstance(d, dict) and "version" in d and ("url" in d or "architecture" in d) and ("bin" in d or "homepage" in d)


def loai(rel: str, text: str) -> str | None:
    ten = PurePosixPath(rel).name
    duoi = PurePosixPath(rel).suffix.lower()
    if ten in ("app-integrity.json", "network-egress.json"):
        return "D"
    if PurePosixPath(rel).parts[-2:] == ("packaging", "package.json") or TAURI.match(ten):
        return "F"
    if DONG_GOI.search(rel):
        return "G"
    if duoi in (".yaml", ".yml") and re.search(r"^\s*PackageIdentifier\s*:", text, re.M):
        return "A"
    if duoi == ".json" and la_scoop(rel, text):
        return "B"
    if ten == "control" or duoi == ".spec":
        return "C"
    if duoi in DUOI_E and not TEST_RE.search(rel):
        return "E"
    return None


MO_TA = {
    "A": "manifest winget có `tsudev` - nộp ID mới `tsumind.<SanPham>`",
    "B": "manifest Scoop có `tsudev` - đổi tên/URL sang tsumind",
    "C": "gói APT/RPM có `tsudev` - gói mới `tsumind-<ten>` (Provides/Replaces/Conflicts/Obsoletes gói cũ được phép)",
    "D": "tệp khai có `tsudev`",
    "G": "tệp đóng gói có `tsudev` - đổi theo bảng mục 21.4",
    "F": "tệp khai đóng gói có `tsudev` - đổi theo bảng mục 21.4",
    "E": "lệnh cài/mã gói có `tsudev` - đổi sang mã gói/tên miền tsumind",
}


def hom_nay() -> str:
    """YYYYMMDD; STANDARDS_TODAY chỉ nhận khi STANDARDS_TEST=1 (kiểm thử)."""
    st = os.environ.get("STANDARDS_TODAY", "")
    if os.environ.get("STANDARDS_TEST") == "1" and re.fullmatch(r"[0-9]{8}", st):
        return st
    return date.today().strftime("%Y%m%d")


def qua_han(ly_do: str) -> bool:
    """Lý do miễn trừ có `hạn DD/MM/YYYY` đã qua, ngày không tồn tại hoặc hạn viết sai mẫu ⇒ True; nhiều hạn ⇒ lấy hạn sớm nhất."""
    ly_do = unicodedata.normalize("NFC", ly_do)
    if HAN_SAI.search(HAN_MIEN.sub(" ", ly_do)):
        return True
    for d, m, y in HAN_MIEN.findall(ly_do):
        try:
            if date(int(y), int(m), int(d)).strftime("%Y%m%d") < hom_nay():
                return True
        except ValueError:
            return True
    return False


def gia_tri_json(o, duong: str, bo_khoa: set[str]):
    """Sinh (đường khoá, chuỗi) cho mọi khoá và giá trị chuỗi, bỏ nhánh có khoá trong bo_khoa."""
    if isinstance(o, dict):
        for k, v in o.items():
            if k in bo_khoa and (isinstance(v, str) or (isinstance(v, list) and all(isinstance(x, str) for x in v))):
                continue
            con = f"{duong}.{k}" if duong else k
            if TSUDEV.search(k):
                yield con, k
            yield from gia_tri_json(v, con, bo_khoa)
    elif isinstance(o, list):
        for i, v in enumerate(o):
            yield from gia_tri_json(v, f"{duong}[{i}]", bo_khoa)
    elif isinstance(o, str):
        yield duong, o


def don_vi(rel: str, k: str, text: str) -> list[tuple[str, str]]:
    """Đơn vị xét: (vị trí, nội dung) - theo khoá JSON với loại F, theo dòng với loại khác."""
    if k == "F":
        try:
            d = json.loads(text.lstrip("\ufeff"))
            return list(gia_tri_json(d, "", set() if TAURI.match(PurePosixPath(rel).name) else KHOA_CU))
        except (ValueError, RecursionError):
            pass
    return [(str(i), dong) for i, dong in enumerate(text.splitlines(), 1)]


def doc_bo_qua(root: Path) -> tuple[list[str], list[str]]:
    """Đọc TEP_BO_QUA: trả (danh sách luật `glob` hoặc `glob :: chuỗi`, vi phạm do dòng sai)."""
    f = root / TEP_BO_QUA
    if not f.is_file() or f.is_symlink():
        return [], []
    globs, loi = [], []
    try:
        noi_dung = f.read_text(encoding="utf-8", errors="replace")
    except OSError as e:
        return [], [f"{TEP_BO_QUA}: không đọc được ({e.strerror})"]
    for i, dong in enumerate(noi_dung.splitlines(), 1):
        dong = dong.strip()
        if not dong or dong.startswith("#"):
            continue
        # tách ở ` # ` đầu tiên: `#` dính chữ là một phần của chuỗi (URL Scoop dạng ...exe#/ten.exe)
        phan = TACH_LY_DO.split(dong, maxsplit=1)
        g, ly_do = phan[0], phan[1] if len(phan) > 1 else ""
        if not ly_do.strip():
            loi.append(f"{TEP_BO_QUA}:{i}: miễn trừ thiếu lý do (viết `<glob>  # <lý do>`): {dong.strip()[:160]}")
            continue
        if qua_han(ly_do):
            loi.append(f"{TEP_BO_QUA}:{i}: miễn trừ đã quá hạn hoặc hạn sai mẫu (viết `hạn DD/MM/YYYY`): {dong.strip()[:160]}")
            continue
        mau, co_chuoi, chuoi = (x.strip() for x in g.partition("::"))
        if co_chuoi and (not mau or not TSUDEV.search(chuoi) or len(chuoi) <= len("tsudev")):
            loi.append(f"{TEP_BO_QUA}:{i}: chuỗi miễn trừ phải chứa `tsudev` và cụ thể hơn chính từ đó: {g[:80]}")
            continue
        if not mau.strip("*?/.[]"):
            loi.append(f"{TEP_BO_QUA}:{i}: glob quá rộng (tắt cả cổng) - ghi thư mục/tệp cụ thể: {g[:80]}")
            continue
        globs.append(g)
    return globs, loi


def quet(root: Path, bo_qua: list[str], tep: tuple[list[str], list[str]] | None = None) -> tuple[list[str], int]:
    tep_globs, vi_pham = tep if tep is not None else doc_bo_qua(root)
    vi_pham = list(vi_pham)
    bo_qua = list(bo_qua) + tep_globs
    ca_tep = [g for g in bo_qua if "::" not in g]
    theo_chuoi = [tuple(x.strip() for x in g.split("::", 1)) for g in bo_qua if "::" in g]
    so_bo = 0
    for rel in sorted(ds_tep(root)):
        if bi_bo(rel):
            continue
        if any(fnmatch.fnmatch(rel, g) for g in ca_tep):
            so_bo += 1
            continue
        f = root / rel
        try:
            if not f.is_file() or f.is_symlink() or f.stat().st_size > TOI_DA:
                continue
            text = f.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        if not TSUDEV.search(text):
            continue
        k = loai(rel, text)
        if k is None:
            continue
        mien = [c for g, c in theo_chuoi if fnmatch.fnmatch(rel, g)]
        co_mien = False
        for i, dong in don_vi(rel, k, text):
            if "TMNC-EXCEPTION" in dong and not qua_han(dong.split("TMNC-EXCEPTION", 1)[1]):
                continue
            con = WELL_KNOWN.sub("", dong)
            if not TSUDEV.search(con):
                continue
            if k == "E" and not (LENH_CAI.search(con) or HANG_GOI.search(con)):
                continue
            for c in mien:
                co_mien = co_mien or c in con
                con = con.replace(c, "")
            if not TSUDEV.search(con):
                continue
            if k in ("C", "G") and CHUYEN_TIEP.match(dong):
                continue
            vi_pham.append(f"{rel}:{i}: {MO_TA[k]}: {dong.strip()[:160]}")
        so_bo += co_mien
    return vi_pham, so_bo


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description="Dò mã gói tsudev (HD-0217)")
    ap.add_argument("--root", default=".")
    ap.add_argument("--bo-qua", action="append", default=[])
    ap.add_argument("--han", default="")
    try:
        a = ap.parse_args(argv)
    except SystemExit:
        return 2
    root = Path(a.root)
    if not root.is_dir():
        print(f"LỖI: --root {a.root} không phải thư mục", file=sys.stderr)
        return 2
    if a.han and not re.fullmatch(r"[0-9]{8}", a.han):
        print(f"LỖI: --han {a.han} phải dạng YYYYMMDD", file=sys.stderr)
        return 2
    tep = doc_bo_qua(root)
    vp, so_bo = quet(root, a.bo_qua, tep)
    if so_bo:
        globs = tep[0] + a.bo_qua
        print(f"LƯU Ý {so_bo} tệp được miễn toàn phần/một phần ({TEP_BO_QUA}/--bo-qua): {', '.join(globs)[:300]}")
    for v in vp:
        print(f"VI PHẠM {v}")
    if vp:
        print(f"{len(vp)} dòng còn mã gói/định danh tsudev (NAMING_CONVENTION.md mục 21.4, HD-0217)")
        return 3 if a.han and hom_nay() < a.han else 1
    print("ĐẠT không còn mã gói tsudev ở manifest, tệp khai, lệnh cài")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
