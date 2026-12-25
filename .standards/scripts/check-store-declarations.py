#!/usr/bin/env python3
r"""check-store-declarations.py - hồ sơ cửa hàng docs/store/*.md khớp mã và đủ để gửi (STORE_SUBMISSION.md mục 3.1, phiếu HD-0271).

Mặc định (chạy trong check-standards.sh, không mạng):
  - applicationId trong Gradle có mặt ở google-play.md và IDENTITY.md;
  - tên ứng dụng <= 30, mô tả ngắn <= 80, mô tả đầy đủ <= 4000 ký tự;
  - mọi quyền app xin ở src/main/AndroidManifest.xml (trừ dòng tools:node="remove") được KHAI trong hồ sơ. Nhắc ở vế phủ định ("đã gỡ", "không có",
    "không xin"...) hoặc ở dòng bảng có ô "Không" thì không tính là khai.
  - Không trích được tên gói hoặc không thấy manifest nào thì TRƯỢT, không coi là đạt.
Thêm --truoc-khi-gui (chạy ngay trước lần gửi, có mạng; BẮT BUỘC kèm --manifest):
  - có IDENTITY.md; google-play.md có bảng đúng mẫu mục 2 (cột "Giá trị" và "Ngày đối chiếu chính sách"), không ô giá trị trống hay "chưa có";
  - ngày đối chiếu không quá --so-ngay (mặc định 7) và không ở tương lai;
  - có địa chỉ chính sách quyền riêng tư, mọi địa chỉ đó là https và trả 200;
  - --manifest <tệp>: manifest ĐÃ GỘP dạng XML của đúng gói sắp gửi; mọi quyền trong đó phải có trong hồ sơ, tên gói phải khớp.
Cổng này bắt chỗ lệch máy thấy được. Nó KHÔNG chứng minh tờ khai đúng: từng câu khai vẫn phải có nguồn (mục 3.1).

Dùng: python3 -I check-store-declarations.py [--root THƯ_MỤC] [--truoc-khi-gui --manifest TỆP] [--so-ngay N]
Mã thoát: 0 đạt hoặc repo không có hồ sơ Google Play; 1 lệch; 2 lỗi dùng.
"""
from __future__ import annotations

import argparse
import re
import subprocess
import sys
import urllib.error
import urllib.request
import xml.etree.ElementTree as ET
from datetime import date, datetime
from pathlib import Path

NS = "{http://schemas.android.com/apk/res/android}"
TOOLS = "{http://schemas.android.com/tools}"
APP_ID = re.compile(r"""^\s*applicationId\s*(?:=\s*)?["']([A-Za-z0-9_.]+)["']""", re.M)
NGAY = re.compile(r"\b(\d{2})/(\d{2})/(\d{4})\b")
GIOI_HAN = ((re.compile(r"^tên (ứng dụng|sản phẩm|app|hiển thị)\b", re.I), 30), (re.compile(r"^mô tả ngắn\b", re.I), 80))


def o_bang(dong: str) -> list[str]:
    return [x.strip().replace("\\|", "|") for x in re.split(r"(?<!\\)\|", dong.strip().strip("|"))]


def bang(s: str):
    """Sinh (tiêu đề, dòng dữ liệu, số dòng) của mọi bảng Markdown, bỏ qua khối mã."""
    dau, ma = None, False
    ds = s.splitlines()
    for n, d in enumerate(ds, 1):
        if d.lstrip().startswith("```"):
            ma = not ma
        if ma or not d.lstrip().startswith("|"):
            dau = None
            continue
        if dau is None:
            dau = [x.lower() for x in o_bang(d)]
        elif not re.fullmatch(r"[\s|:-]+", d):
            yield dau, o_bang(d), n


PHU_DINH = re.compile(r"\b(không|must not|đã gỡ|gỡ|đã bỏ|bỏ|chưa)\b", re.I)
TRONG = re.compile(r"(?i)^[\s*`_-]*(chưa có|chưa điền|todo|tbd|\.{3}|…)?[\s*`_-]*$")


def gia_tri(o: str) -> str:
    """Chữ trong `...` hoặc **...**; không có dấu bao thì cả ô, bỏ phần ngoặc ghi chú ở cuối."""
    m = re.search(r"`([^`]+)`", o) or re.search(r"\*\*([^*]+)\*\*", o)
    return m[1].strip() if m else re.sub(r"(\s*\([^()]*\))+\s*$", "", o).strip()


def doan(s: str):
    """Từng dòng bảng, và từng đoạn văn hay gạch đầu dòng đã nối các dòng ngắt."""
    gop: list[str] = []
    for d in [*s.splitlines(), ""]:
        t = re.sub(r"^[\s>]+", "", d)
        if not t or t.startswith(("|", "#", "```")) or re.match(r"([-*+]|\d+\.)\s", t):
            if gop:
                yield " ".join(gop)
            gop = []
        if t.startswith("|"):
            yield t
        elif t:
            gop.append(t)


def da_khai(q: str, s: str) -> bool:
    """Có ít nhất một chỗ nêu quyền mà không nằm sau chữ phủ định trong cùng vế, và dòng bảng đó không trả lời "Không"."""
    ten = re.compile(rf"(?<!\w){re.escape(q.rsplit('.', 1)[-1])}(?!\w)")
    for d in doan(s):
        for m in ten.finditer(d):
            truoc = d[:m.start()]
            while (bot := re.sub(r"\([^()]*\)", "", truoc)) != truoc:
                truoc = bot
            if PHU_DINH.search(re.split(r"[;|)]|\.\s", truoc)[-1]):
                continue
            sau = o_bang(d[m.end():])[1:] if d.startswith("|") else []
            if not any(re.match(r"[*\s]*không[*\s.]*(\(|$)", x, re.I) for x in sau):
                return True
    return False


def quyen(tep: Path) -> tuple[str, set[str]]:
    goc = ET.parse(tep).getroot()
    if goc.tag != "manifest":
        raise ValueError(f"thẻ gốc là <{goc.tag}>, không phải <manifest>")
    q = set()
    for the in ("uses-permission", "uses-permission-sdk-23"):
        for x in goc.iter(the):
            if x.get(TOOLS + "node") != "remove" and x.get(NS + "name"):
                q.add(x.get(NS + "name"))
    return goc.get("package") or "", q


def tep_git(goc: Path) -> list[str]:
    r = subprocess.run(["git", "-C", str(goc), "ls-files", "-z"], capture_output=True, text=True)
    if r.returncode:
        print("LỖI: không đọc được danh sách tệp git")
        sys.exit(2)
    return [x for x in r.stdout.split("\0") if x and not x.startswith((".standards/", "logs/"))]


def ma_http(url: str) -> int:
    rq = urllib.request.Request(url, headers={"User-Agent": "check-store-declarations"})
    try:
        with urllib.request.urlopen(rq, timeout=15) as r:
            return r.status
    except urllib.error.HTTPError as e:
        return e.code
    except (urllib.error.URLError, TimeoutError, OSError):
        return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="Kiểm hồ sơ cửa hàng khớp mã")
    ap.add_argument("--root", default=".")
    ap.add_argument("--truoc-khi-gui", action="store_true")
    ap.add_argument("--manifest")
    ap.add_argument("--so-ngay", type=int, default=7)
    a = ap.parse_args()
    if a.truoc_khi_gui and not a.manifest:
        print("LỖI: --truoc-khi-gui cần --manifest <manifest đã gộp của gói sắp gửi, dạng XML>")
        return 2
    goc = Path(a.root).resolve()
    if not goc.is_dir():
        print(f"LỖI: không có thư mục {goc}")
        return 2
    play = goc / "docs/store/google-play.md"
    if not play.is_file():
        if a.truoc_khi_gui:
            print("LỖI: chưa có docs/store/google-play.md")
            return 1
        print("không có hồ sơ Google Play")
        return 0
    hs = {p.name: p.read_text(encoding="utf-8") for p in (play, goc / "docs/store/IDENTITY.md") if p.is_file()}
    gop = "\n".join(hs.values())
    loi: list[str] = []

    ds = tep_git(goc)
    vendor = re.compile(r"(^|/)(rust_builder|vendor|third_party|node_modules|example)/")
    ma_app: set[str] = set()
    for f in ds:
        if re.search(r"(^|/)build\.gradle(\.kts)?$", f) and not vendor.search(f):
            ma_app |= set(APP_ID.findall((goc / f).read_text(encoding="utf-8", errors="replace")))
    if not ma_app:
        loi.append("không trích được applicationId nào từ build.gradle (viết thẳng chuỗi, không qua biến)")
    for m in sorted(ma_app):
        for ten, s in hs.items():
            if not re.search(rf"(?<![\w.]){re.escape(m)}(?![\w.])", s):
                loi.append(f"{ten}: không nhắc tên gói `{m}` đang khai trong Gradle")

    for ten, s in hs.items():
        for dau, o, n in bang(s):
            for i, x in enumerate(o[:2]):
                nhan = x.replace("*", "")
                for mau, han in GIOI_HAN:
                    if mau.search(nhan) and i + 1 < len(o):
                        v = gia_tri(o[i + 1])
                        if len(v) > han:
                            loi.append(f"{ten}:{n}: {nhan} dài {len(v)} ký tự, giới hạn {han}")
        for m in re.finditer(r"\*\*Mô tả ngắn\*\*[^\n]*\n+- vi: `([^`]+)`", s):
            if len(m[1]) > 80:
                loi.append(f"{ten}: mô tả ngắn dài {len(m[1])} ký tự, giới hạn 80")
        for m in re.finditer(r"(?is)mô tả đầy đủ[^\n|]*\n\s*```\w*\n(.*?)\n```", s):
            if len(m[1]) > 4000:
                loi.append(f"{ten}: mô tả đầy đủ dài {len(m[1])} ký tự, giới hạn 4000")

    xin: dict[str, str] = {}
    thay = 0
    for f in ds:
        if f.endswith("src/main/AndroidManifest.xml") and not vendor.search(f):
            thay += 1
            try:
                for q in quyen(goc / f)[1]:
                    xin.setdefault(q, f)
            except (OSError, ValueError, ET.ParseError) as e:
                loi.append(f"{f}: không đọc được ({e})")
    if not thay:
        loi.append("không thấy src/main/AndroidManifest.xml nào được git theo dõi")
    if a.manifest:
        try:
            goi, q = quyen(Path(a.manifest))
        except (OSError, ValueError, ET.ParseError) as e:
            print(f"LỖI: --manifest không đọc được: {e}")
            return 2
        if not goi:
            loi.append("manifest của gói thiếu tên gói (cần manifest ĐÃ GỘP)")
        elif not re.search(rf"(?<![\w.]){re.escape(goi)}(?![\w.])", gop):
            loi.append(f"hồ sơ không nhắc tên gói `{goi}` của gói sắp gửi")
        xin = {x: "gói sắp gửi" for x in q}  # gói thật thắng tệp nguồn
    for q, f in sorted(xin.items()):
        if any(q.startswith(m + ".") for m in ma_app):
            continue  # quyền tự khai của chính app, AndroidX thêm vào
        if not da_khai(q, gop):
            loi.append(f"hồ sơ không khai quyền `{q}` ({f})")

    if a.truoc_khi_gui:
        s = hs[play.name]
        if "IDENTITY.md" not in hs:
            loi.append("chưa có docs/store/IDENTITY.md (STORE_SUBMISSION.md mục 1.1)")
        nay, co_cot = date.today(), False

        def xet_ngay(chu: str, cho: str) -> None:
            tim = NGAY.findall(chu)
            if not tim:
                loi.append(f"{cho}: chưa ghi ngày đối chiếu chính sách")
                return
            try:
                moi = max(datetime(int(y), int(t), int(d)).date() for d, t, y in tim)
            except ValueError:
                loi.append(f"{cho}: ngày không hợp lệ")
                return
            if moi > nay:
                loi.append(f"{cho}: ngày đối chiếu ở tương lai")
            elif (nay - moi).days > a.so_ngay:
                loi.append(f"{cho}: đối chiếu chính sách đã {(nay - moi).days} ngày, tối đa {a.so_ngay}")

        for dau, o, n in bang(s):
            cot = next((i for i, x in enumerate(dau) if "ngày đối chiếu" in x), None)
            if cot is None:
                continue
            gt = next((i for i, x in enumerate(dau) if x.startswith("giá trị")), None)
            if gt is None:
                continue
            co_cot = True
            if gt >= len(o) or TRONG.match(o[gt]):
                loi.append(f"google-play.md:{n}: ô giá trị trống hoặc chưa có")
            xet_ngay(o[cot] if cot < len(o) else "", f"google-play.md:{n}")
        if not co_cot:
            loi.append('google-play.md: không có bảng đúng mẫu mục 2 (cột "Giá trị" và "Ngày đối chiếu chính sách")')
        url = set()
        for ten, t in hs.items():
            for _, o, _ in bang(t):
                if any("quyền riêng tư" in x.lower() for x in o[:2]):
                    m = next((re.search(r"https?://[^\s`)>|\"]+", x) for x in o[1:] if "http" in x), None)
                    if m:
                        url.add(m[0].rstrip(".,"))
        if not url:
            loi.append("hồ sơ không có địa chỉ chính sách quyền riêng tư")
        for u in sorted(url):
            c = ma_http(u) if u.startswith("https://") else -1
            if c != 200:
                loi.append(f"chính sách quyền riêng tư {u}: " + ("không phải https" if c < 0 else f"trả {c or 'lỗi kết nối'}"))

    for x in loi:
        print("LỆCH:", x)
    if not loi:
        print("hồ sơ cửa hàng khớp mã" + (", đủ điều kiện máy kiểm để gửi" if a.truoc_khi_gui else ""))
    return 1 if loi else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, UnicodeDecodeError) as e:
        print(f"LỖI: không đọc được tệp: {e}")
        sys.exit(2)
