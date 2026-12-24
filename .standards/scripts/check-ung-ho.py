#!/usr/bin/env python3
r"""check-ung-ho.py - chặn lời kêu gọi, liên kết, cấu hình donate/ủng hộ/đồng hành trong sản phẩm (PRODUCT_POLICY.md mục 3.7, ADR-0047).

Bắt: tệp FUNDING.yml; "ủng hộ"; "Đồng hành" viết hoa, "trang/kênh/nút/mời đồng hành"; đường dẫn và định danh `ung-ho`, `UngHo`, `ung_ho`,
`dong-hanh`; "mời tác giả ... cà phê"; donate, donation; Buy Me a Coffee, Ko-fi, Patreon, Open Collective, PayPal.me, GitHub Sponsors;
`TsuSupportDialog`, `TsuSupportButton`; "tài trợ", "hỗ trợ tác giả"; tệp hay thư mục mang tên ung-ho.
Không bắt: VietQR/PayPal đứng riêng (chức năng quét mã), "ứng dụng đồng hành" (companion app), tên mẫu cũ UNG_HO_VA_MO_NGOAI_APP.

Bỏ qua: `.standards/`, `logs/`, `docs/` ở gốc repo (trừ `docs/store/`), migration, CHANGELOG*, LICENSE*, NOTICE*, THIRD-PARTY*, AGENTS/CLAUDE.md, tệp khoá
phụ thuộc, tệp nhị phân, `.github/workflows/`, tệp kiểm thử, dòng chỉ là chú thích trong mã. Repo trung tâm không quét chính mình (nơi định nghĩa quy tắc).
Miễn trừ, đều BẮT BUỘC có lý do:
  - theo dòng: `UNGHO-MAY: <lý do>` (chuyển hướng địa chỉ cũ, ca test chứng minh đã gỡ);
  - theo tệp: `.standards-ung-ho-bo-qua` ở gốc repo, mỗi dòng `<glob>[ :: <chuỗi có trong dòng>]  # <lý do>`.

Dùng: python3 -I check-ung-ho.py [--root THƯ_MỤC] [--han YYYYMMDD]
Mã thoát: 0 đạt; 1 vi phạm; 2 lỗi dùng hoặc tệp miễn trừ sai; 3 có vi phạm nhưng chưa tới hạn.
"""
from __future__ import annotations

import argparse
import fnmatch
import os
import re
import subprocess
import sys
import unicodedata
from datetime import date, datetime
from pathlib import Path

MAU = re.compile(
    r"(?i:ủng hộ)|\bĐồng hành\b|(?i:\b(?:trang|kênh|nút|mời|xin)\s+đồng hành\b)|(?i:mời\s+(?:tác giả|tôi|mình)\b.{0,20}cà phê)"
    r"|(?i:(?<![a-z])(?:ung[-_]ho|dong[-_]hanh)(?![a-z]))|(?<![A-Za-z])ungHo(?![a-z])|UngHo(?![a-z])|\bTsuSupport(?:Dialog|Button)\b"
    r"|(?i:(?<![a-z])donat(?:e|es|ed|ing|ion|ions|or|ors)(?![a-z]))|Donat(?:e|ion|or)(?![a-z])"
    r"|(?i:\btài trợ\b|\bhỗ trợ (?:tác giả|nhà phát triển)\b|\bsupport the (?:author|developer)s?\b)"
    r"|(?i:buy\s?me\s?a\s?coffee|\bko-fi\b|\bpatreon\b|\bopen\s?collective\b|\bpaypal\.me\b|github\.com/sponsors|github sponsors)"
)
TEN_TEP = re.compile(r"(?i)(?<![a-z])(?:ung[-_]?ho|dong[-_]?hanh|donat(?:e|ion))(?![a-z])")
KHONG = re.compile(r"(?i:ứng dụng đồng hành)|UNG_HO_VA_MO_NGOAI_APP(?:\.md)?")
MAY = re.compile(r"UNGHO-MAY\s*:\s*(\S.*)?")
TEP_MIEN = ".standards-ung-ho-bo-qua"
BO_GOC = (".standards/", "logs/", "docs/")
VAN_QUET = ("docs/store/",)  # nội dung nộp cửa hàng: người dùng thấy
BO_MOI_CAP = re.compile(
    r"(^|/)(migrations?|node_modules|third_party|vendor|tests?|__tests__|e2e|integration_test|test_driver)/|^\.github/workflows/"
    r"|[._](test|spec)\.[A-Za-z0-9]+$|(^|/)tests?\.rs$|_tests?\.(rs|dart|py)$|(^|/)bao-ve-ban-quyen\.mjs$", re.I)
DUOI_MA = {".astro", ".tsx", ".jsx", ".ts", ".js", ".mjs", ".cjs", ".vue", ".svelte", ".dart", ".kt", ".java", ".cs", ".xaml", ".axaml", ".xml", ".swift",
           ".rs", ".iss", ".nsi", ".nsh", ".wxs", ".cpp", ".h", ".hpp", ".css", ".scss", ".gradle", ".kts"}
BO_TEN = re.compile(
    r"(^|/)(CHANGELOG[^/]*|(?:LICENSE|LICENCE|COPYING|NOTICE|THIRD[-_]PARTY)[^/]*|(?:AGENTS|CLAUDE)\.md|package-lock\.json|npm-shrinkwrap\.json"
    r"|pnpm-lock\.yaml|yarn\.lock|composer\.lock|Cargo\.lock|pubspec\.lock|check-ung-ho\.py|\.standards-ung-ho-bo-qua)$", re.I)
GOC_MA = {"src", "app", "apps", "lib", "ui", "web", "website", "site", "packages", "crates", "public"}  # miễn cả gốc mã là tắt cổng
FUNDING = re.compile(r"(^|/)FUNDING\.ya?ml$", re.I)


def la_chu_thich(dong: str) -> bool:
    """Cả dòng là chú thích trong mã. Chú thích XML chỉ tính khi đóng ở cuối dòng, để không bỏ sót chữ đứng sau nó."""
    d = dong.strip()
    if d.startswith("{/*") and d.endswith("*/}"):
        return True
    return d.startswith(("//", "/*", "*/", "* ")) or d == "*" or (d.startswith("<!--") and d.endswith("--" + ">") and d.count("<!--") == 1)


def la_ban_sao_quy_uoc(goc: Path, ten: str) -> bool:
    """Bản sao cổng kiểm ở repo con nêu chữ bị cấm để định nghĩa quy tắc: chỉ bỏ qua đúng tệp này, khi trùng từng byte bản trong .standards/."""
    if ten != "scripts/check-standards.sh":
        return False
    goc_qu = goc / ".standards" / ten
    if any(d.is_symlink() for d in (goc / ".standards", goc_qu.parent, goc_qu)):
        return False
    return goc_qu.is_file() and goc_qu.read_bytes() == (goc / ten).read_bytes()


def vi_pham(dong: str) -> bool:
    return bool(MAU.search(KHONG.sub(" ", unicodedata.normalize("NFC", dong))))


def doc_mien(goc: Path) -> list[tuple[str, str]]:
    p = goc / TEP_MIEN
    kq = []
    if not p.is_file():
        return kq
    for i, d in enumerate(p.read_text(encoding="utf-8").splitlines(), 1):
        if not d.strip() or d.lstrip().startswith("#"):
            continue
        ve, dau, ly_do = d.partition(" # ")
        mau, _, chuoi = ve.strip().partition(" :: ")
        # Bỏ ký tự đại diện, dấu nhóm và phần đuôi: phải còn lại tên thư mục hoặc tên tệp thật.
        cu_the = re.sub(r"\[[^\]]*\]|[*?]", "", re.sub(r"\.[A-Za-z0-9]+$", "", mau.strip()))
        rong = mau.strip().rstrip("*").rstrip("/") in GOC_MA or not re.search(r"[A-Za-z0-9]{2}", cu_the)
        if not dau or len(ly_do.strip()) < 5 or rong:
            raise ValueError(f"{TEP_MIEN}:{i}: cần `<glob cụ thể>[ :: <chuỗi>]  # <lý do>`")
        kq.append((mau.strip(), unicodedata.normalize("NFC", chuoi.strip())))
    return kq


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".")
    ap.add_argument("--han", help="YYYYMMDD: trước ngày này vi phạm chỉ thoát 3")
    a = ap.parse_args()
    goc = Path(a.root)
    try:
        han = datetime.strptime(a.han, "%Y%m%d").date() if a.han else None
        mien = doc_mien(goc)
    except ValueError as e:
        print(f"lỗi: {e}")
        return 2
    r = subprocess.run(["git", "-C", str(goc), "ls-files", "-z"], capture_output=True)
    if r.returncode:
        print(f"lỗi git: {r.stderr.decode(errors='replace').strip()[:200]}")
        return 2
    vp = 0
    so_mien: dict[str, int] = {}
    for tho in filter(None, r.stdout.split(b"\0")):
        p = goc / os.fsdecode(tho)
        ten = tho.decode("utf-8", errors="replace")
        if (ten.startswith(BO_GOC) and not ten.startswith(VAN_QUET)) or BO_MOI_CAP.search(ten) or BO_TEN.search(ten) or p.is_symlink() or not p.is_file() or la_ban_sao_quy_uoc(goc, ten):
            continue
        cua_tep = [c for m, c in mien if fnmatch.fnmatchcase(ten, m)]
        if FUNDING.search(ten):
            if "" in cua_tep:
                so_mien[ten] = so_mien.get(ten, 0) + 1
            else:
                vp += 1
                print(f"VI PHẠM {ten}: xoá tệp này (hệ không nhận tiền ủng hộ)")
            continue
        if TEN_TEP.search(ten.rsplit("/", 2)[-1] if ten.count("/") < 1 else "/".join(ten.rsplit("/", 2)[-2:])):
            if "" in cua_tep:
                so_mien[ten] = so_mien.get(ten, 0) + 1
            else:
                vp += 1
                print(f"VI PHẠM {ten}: tên tệp hoặc thư mục là trang/ảnh ủng hộ")
        raw = p.read_bytes()
        if b"\0" in raw[:8192]:
            continue
        for i, d in enumerate(raw.decode("utf-8", errors="replace").splitlines(), 1):
            if not vi_pham(d) or (p.suffix.lower() in DUOI_MA and la_chu_thich(d)):
                continue
            m = MAY.search(d)
            if (m and m.group(1) and len(m.group(1).strip()) >= 5) or any(c in unicodedata.normalize("NFC", d) for c in cua_tep):
                so_mien[ten] = so_mien.get(ten, 0) + 1
                continue
            vp += 1
            print(f"VI PHẠM {ten}:{i}: {d.strip()[:120]}")
    if so_mien:
        ds = ", ".join(f"{t} ({n})" for t, n in sorted(so_mien.items(), key=lambda x: -x[1])[:8])
        print(f"LƯU Ý {sum(so_mien.values())} dòng được miễn ở {len(so_mien)} tệp: {ds}")
    if not vp:
        return 0
    return 3 if han and date.today() < han else 1


if __name__ == "__main__":
    sys.exit(main())
