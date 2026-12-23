#!/usr/bin/env python3
"""quet-lien-ket-web.py - tải HTML thật của website và dò liên kết/địa chỉ tới GitHub CỦA HỆ (ADR-0046 mục 2.2, HD-0248).

Bổ sung cho check-lien-ket-github.py: cổng đó chỉ đọc mã nguồn nên không thấy URL lấy từ dữ liệu lúc build hay từ cơ sở dữ liệu.

Cách dùng:  python3 -I quet-lien-ket-web.py [--toi-da N] [--bo-qua '<địa chỉ>=<lý do>']... <tên miền> [<tên miền> ...]

Đi từ trang chủ, sitemap và security.txt theo liên kết cùng tên miền, tối đa N trang mỗi miền (mặc định 80, chạm trần thì in LƯU Ý).
Liên kết nội bộ chuyển hướng sang GitHub của hệ cũng là vi phạm, trừ tải tệp (`/releases/[latest/]download/`). Script không đi theo chuyển hướng ra miền khác.
--bo-qua: chỉ cho dòng chỉ nguồn mà giấy phép bắt buộc hoặc khai báo kết nối mạng ở trang quyền riêng tư; so ĐÚNG cả địa chỉ, in LƯU Ý;
mục không khớp gì cũng in LƯU Ý. Áp cho mọi miền trong lượt chạy, nên khi dùng thì quét từng miền.
Địa chỉ kho gói (scoop-bucket, homebrew-tap) dạng chữ chỉ là LƯU Ý: lệnh cài cũ được giữ tới khi tsumind.com/git đã thử bằng Scoop thật trên Windows.
Chỉ xem HTML máy chủ trả về, không chạy JavaScript: nội dung do script dựng ở trình duyệt phải kiểm bằng tay.

Mã thoát: 0 đạt, 1 còn liên kết, 2 lỗi dùng hoặc có trang, sitemap, security.txt không đọc được (lỗi mạng, vòng lặp chuyển hướng, 401/403/429/5xx, trang quá lớn) - KHÔNG coi là đạt.
"""
from __future__ import annotations

import argparse
import html
import http.client
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

CHU = r"(?:tsumind-org|tsudev-org|tsudev-tsudev|tsumind-tsudev|tsumind-dev|nguyentrangtinhsu|TsuGameLabs|TsuTmyLINK)"
GH = re.compile(rf"(?<![\w.-])(?:[\w-]{{1,63}}\.){{0,4}}github(?:usercontent)?\.com/(?:orgs/|sponsors/|users/|repos/)?{CHU}(?![\w-])[\w./%-]*|(?<![\w-]){CHU}\.github\.io", re.I)
# `<chủ>/<repo>` trần; `@chủ/gói` là tên gói npm, `<chủ>/tap` là tên tap Homebrew bắt buộc (ADR-0046 mục 2.1 điểm 2).
# `TsuTmyLINK` cũng là tên sản phẩm nên chỉ tính khi theo sau là đúng tên repo.
TRAN = re.compile(rf"(?<![\w./@-])(?!TsuTmyLINK/(?!tsutmylink(?![\w-]))){CHU}/(?!tap(?![\w-]))[\w.-]+", re.I)
TAI_TEP = re.compile(r"/releases/(?:latest/)?download/")
KHO_GOI = re.compile(rf"github\.com/{CHU}/(?:scoop-bucket|homebrew-tap)(?:\.git)?/?$", re.I)
TRUOC_HREF = re.compile(r"""href\s*=\s*["']?\s*(?:https?:)?(?://)?$""", re.I)
HREF = re.compile(r"""href\s*=\s*(?:["']([^"'#]+)|([^\s"'#>]+))""", re.I)
KHONG_PHAI_TRANG = re.compile(r"\.(?!html?$)[a-z0-9]{2,12}$", re.I)
TEN_MIEN = re.compile(r"(?=.{4,253}$)[a-z0-9-]+(\.[a-z0-9-]+)*\.[a-z]{2,}", re.I)
TOI_DA_BYTE = 3_000_000


def tim(noi_dung: str) -> list[tuple[str, str]]:
    """[(loại, địa chỉ)]: `bam` = bấm được, `chu` = dạng chữ, `kho` = địa chỉ kho gói trong lệnh cài."""
    t = re.sub(r"\\u002f", "/", html.unescape(noi_dung), flags=re.I).replace("\\/", "/")
    kq = []
    for m in GH.finditer(t):
        url = m.group(0).rstrip(".")
        if TRUOC_HREF.search(t[max(0, m.start() - 40):m.start()]):
            kq.append(("bam", url))
        else:
            kq.append(("kho" if KHO_GOI.search(url) else "chu", url))
    return kq + [("chu", m.group(0).rstrip(".")) for m in TRAN.finditer(t)]


class CungMien(urllib.request.HTTPRedirectHandler):
    """Chỉ đi theo chuyển hướng https trong cùng tên miền; ra ngoài thì trả 3xx cho nơi gọi."""

    def redirect_request(self, req, fp, code, msg, headers, newurl):
        p = urllib.parse.urlsplit(newurl)
        if p.scheme != "https" or p.hostname != urllib.parse.urlsplit(req.full_url).hostname:
            return None
        return super().redirect_request(req, fp, code, msg, headers, newurl)


MO = urllib.request.build_opener(CungMien)


def tai(url: str) -> tuple[int, str]:
    """(mã HTTP, nội dung). Mã 3xx: nội dung là địa chỉ đích ở miền khác. Mã -1: lỗi mạng. Mã -2: trang quá lớn."""
    url = urllib.parse.quote(url, safe="%/:=&?~+!$,;'@()*[]")
    yc = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 (compatible; link-audit)"})
    for lan in (1, 2):
        try:
            with MO.open(yc, timeout=12) as r:
                b = r.read(TOI_DA_BYTE + 1)
                return (-2, "") if len(b) > TOI_DA_BYTE else (r.status, b.decode("utf-8", "replace"))
        except urllib.error.HTTPError as e:
            return e.code, (e.headers.get("Location") or "") if 300 <= e.code < 400 else ""
        except (OSError, ValueError, http.client.HTTPException):
            if lan == 2:
                return -1, ""
    return -1, ""


def quet_mien(mien: str, toi_da: int, bo_qua: frozenset[str] = frozenset()) -> tuple[int, list[str]]:
    goc = f"https://{mien}"
    ma, trang_chu = tai(goc + "/")
    if ma != 200:
        return 2, [f"LỖI {mien}: trang chủ trả {ma}"]
    noi_dung = {goc + "/": trang_chu}
    da_thay, cho, loi, chuyen, mat = {goc + "/"}, [], [], [], []

    def them(url: str) -> None:
        url = url.split("#")[0].split("?")[0]
        try:
            p = urllib.parse.urlsplit(url)
        except ValueError:  # URL hỏng (vd. `https://[x/a`) thì trình duyệt cũng không mở được
            return
        if p.scheme == "https" and p.hostname == mien and url not in da_thay and not KHONG_PHAI_TRANG.search(p.path):
            da_thay.add(url)
            cho.append(url)

    def lay_lien_ket(url: str, t: str) -> None:
        for h in (a or b for a, b in HREF.findall(t)):
            try:
                them(urllib.parse.urljoin(url, html.unescape(h.strip())))
            except ValueError:
                continue

    def doc_duoc(u: str, m2: int, t: str) -> bool:
        """Phân loại một phản hồi, dùng chung cho trang, sitemap và security.txt. Chỉ 404/410 được phép thiếu."""
        if m2 == 200:
            return True
        if 300 <= m2 < 400:
            try:
                dich = urllib.parse.urlsplit(urllib.parse.urljoin(u, t)).hostname
            except ValueError:
                dich = mien
            if not t or dich == mien:  # xuống http:// hoặc vòng lặp: chưa đọc được trang
                loi.append(f"{u} ({m2})")
            elif not TAI_TEP.search(t):
                chuyen.extend((u[len(goc):], d) for _, d in tim(t))
        elif m2 in (404, 410):
            mat.append(u)
        else:
            loi.append(f"{u} ({m2})")
        return False

    with ThreadPoolExecutor(8) as ex:
        ban_do = [goc + x for x in ("/sitemap.xml", "/sitemap-index.xml", "/sitemap-0.xml")]
        for _ in range(2):  # sitemap chỉ mục rồi tới sitemap con
            con = []
            for sm, (m1, t) in zip(ban_do, ex.map(tai, ban_do)):
                for u in re.findall(r"<loc>\s*([^<\s]+)", t if doc_duoc(sm, m1, t) else ""):
                    u = html.unescape(u)
                    if u.startswith(goc + "/") and u.endswith(".xml") and u not in ban_do:
                        con.append(u)
                    else:
                        them(u)
            ban_do = list(dict.fromkeys(con))[:50]
        mat.clear()  # website không có sitemap là bình thường
        lay_lien_ket(goc + "/", trang_chu)
        st = goc + "/.well-known/security.txt"
        m2, t = tai(st)
        if doc_duoc(st, m2, t):
            noi_dung[st] = t
        mat.clear()
        while cho and len(noi_dung) < toi_da:
            lo = [cho.pop(0) for _ in range(min(len(cho), toi_da - len(noi_dung), 24))]
            for u, (m2, t) in zip(lo, ex.map(tai, lo)):
                noi_dung[u] = ""
                if doc_duoc(u, m2, t):
                    noi_dung[u] = t
                    lay_lien_ket(u, t)

    gop: dict[tuple[str, str], list[str]] = {}
    for u, t in noi_dung.items():
        for k in set(tim(t)):
            gop.setdefault(k, []).append(u[len(goc):])
    for u, d in chuyen:
        gop.setdefault(("kho" if KHO_GOI.search(d) else "chuyen", d), []).append(u)
    ra, vi_pham = [], 0
    for (loai, dia_chi), ds in sorted(gop.items()):
        if dia_chi in bo_qua:
            ra.append(f"LƯU Ý được miễn: {mien}{ds[0]}: {dia_chi}")
            continue
        nhan = {"bam": "VI PHẠM liên kết bấm được", "chuyen": "VI PHẠM chuyển hướng tới GitHub", "chu": "VI PHẠM địa chỉ dạng chữ", "kho": "LƯU Ý lệnh cài còn địa chỉ GitHub"}[loai]
        vi_pham += loai != "kho"
        ra.append(f"{nhan}: {mien}{ds[0]} ({len(ds)} trang): {dia_chi}")
    for d in sorted(bo_qua - {x for _, x in gop}):
        ra.append(f"LƯU Ý {mien}: --bo-qua không khớp địa chỉ nào: {d}")
    if cho:
        ra.append(f"LƯU Ý {mien}: chạm trần {toi_da} trang, còn {len(cho)} trang chưa quét")
    if mat:
        ra.append(f"LƯU Ý {mien}: {len(mat)} liên kết nội bộ hỏng, vd. {mat[0]}")
    if loi:
        ra.append(f"LỖI {mien}: {len(loi)} trang không đọc được, vd. {loi[0]}")
    ra.append(f"{'TRƯỢT' if vi_pham else 'LỖI' if loi else 'ĐẠT'} {mien}: {len(noi_dung)} trang, {vi_pham} địa chỉ vi phạm")
    return (1 if vi_pham else 2 if loi else 0), ra


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description="Dò liên kết GitHub của hệ trên website đang chạy (ADR-0046)")
    ap.add_argument("--toi-da", type=int, default=80)
    ap.add_argument("--bo-qua", action="append", default=[])
    ap.add_argument("mien", nargs="+")
    try:
        a = ap.parse_args(argv)
    except SystemExit as e:
        return 0 if e.code == 0 else 2
    ds = [re.sub(r"^https?://|/.*$", "", m).lower() for m in a.mien]
    sai = [m for m in ds if not TEN_MIEN.fullmatch(m)]
    if sai or a.toi_da < 1:
        print(f"LỖI: tham số không hợp lệ {sai}", file=sys.stderr)
        return 2
    mien_tru = [x.partition("=") for x in a.bo_qua]
    if any(not re.search(CHU, d, re.I) or len(ly_do.strip()) < 8 for d, _, ly_do in mien_tru):
        print("LỖI: --bo-qua phải dạng '<địa chỉ GitHub của hệ>=<lý do>'", file=sys.stderr)
        return 2
    with ThreadPoolExecutor(6) as ex:
        kq = list(ex.map(lambda m: quet_mien(m, a.toi_da, frozenset(d for d, _, _ in mien_tru)), ds))
    for _, dong in kq:
        print("\n".join(dong))
    ma = [m for m, _ in kq]
    return 1 if 1 in ma else 2 if 2 in ma else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
