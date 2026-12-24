#!/usr/bin/env python3
"""kiem-deploy.py - website đang chạy có đúng là bản vừa dựng không (TESTING_QUALITY.md mục 6.2, KN-0067, Phase UB4).

Mã 200 chỉ chứng minh CÓ một bản đang chạy, không chứng minh đó là bản mới. Script tải MỌI tệp trong thư mục dựng và so từng byte.
`_headers`, `_redirects` và mã Worker không tải về được: ghi SHA commit vào `<dist>/version.json` trước khi deploy, tệp này đổi ở mỗi lần
deploy nên bản cũ luôn lộ ra. Thiếu version.json thì script báo LƯU Ý.

Dùng (sau bước deploy, trên đúng thư mục vừa deploy):
    python3 -I kiem-deploy.py --dist website/dist --url https://disk.tsumind.com [--cho 90] [--bo-qua robots.txt ...] [--bat-buoc-dau]

Thử lại tới hết --cho giây vì mạng phân phối cần thời gian. Chỉ đọc, chỉ gọi GET, không theo chuyển hướng sang host khác.
Mã thoát: 0 mọi trang khớp | 1 có trang khác, thiếu hoặc lỗi | 2 lỗi dùng.
"""
import argparse
import concurrent.futures
import http.client
import pathlib
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

TRAN = 10 * 1024 * 1024
MAY_NHA = ("127.0.0.1", "localhost")
BO_QUA = ("404.html", "_headers", "_redirects", ".assetsignore")  # không có đường dẫn riêng


class CungHost(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        cu, moi = urllib.parse.urlsplit(req.full_url), urllib.parse.urlsplit(newurl)
        if (cu.scheme, cu.netloc) != (moi.scheme, moi.netloc):
            raise urllib.error.HTTPError(req.full_url, code, "chuyển hướng ra ngoài: %s" % moi.netloc, headers, fp)
        return super().redirect_request(req, fp, code, msg, headers, newurl)


MO = urllib.request.build_opener(CungHost)


def duong_dan(tuong_doi):
    """dist/a/index.html -> /a/ ; dist/a.html -> /a ; tệp khác giữ nguyên"""
    p = tuong_doi.as_posix()
    if p == "index.html":
        return "/"
    if p.endswith("/index.html"):
        return "/" + p[:-len("index.html")]
    return "/" + (p[:-len(".html")] if p.endswith(".html") else p)


# Cloudflare "Email Address Obfuscation" đổi địa chỉ thư và chèn một script; hoàn nguyên để không báo nhầm bản cũ.
CF_LIEN_KET = re.compile(rb'/cdn-cgi/l/email-protection#([0-9a-f]+)')
CF_CHU = re.compile(rb'<(span|a)\b[^>]*class="__cf_email__"[^>]*data-cfemail="([0-9a-f]+)"[^>]*>\[email&#160;protected\]</\1>')
CF_SCRIPT = re.compile(rb'<script data-cfasync="false" src="/cdn-cgi/scripts/[^"]+/email-decode\.min\.js"></script>')


def giai_ma(m):
    b = bytes.fromhex(m.decode())
    return bytes(x ^ b[0] for x in b[1:])


def bo_che_email(than):
    than = CF_LIEN_KET.sub(lambda m: b"mailto:" + giai_ma(m.group(1)), than)
    return CF_SCRIPT.sub(b"", CF_CHU.sub(lambda m: giai_ma(m.group(2)), than))


def kiem(goc, trang, che):
    """None khi khớp, chuỗi lý do khi không. Trang bị Cloudflare che email thì ghi đường dẫn vào `che`."""
    tep, dd = trang
    yc = urllib.request.Request(goc + urllib.parse.quote(dd), headers={"User-Agent": "kiem-deploy", "Cache-Control": "no-cache"})
    try:
        with MO.open(yc, timeout=15) as r:
            than = r.read(TRAN + 1)
    except urllib.error.HTTPError as e:
        return "HTTP %s %s" % (e.code, e.reason)
    except (OSError, ValueError, http.client.HTTPException) as e:
        return "không tải được (%s)" % type(e).__name__
    goc_dung = tep.read_bytes()
    if than == goc_dung:
        return None
    try:
        if bo_che_email(than) == goc_dung:
            che.add(dd)
            return None
    except (ValueError, IndexError):
        pass
    return "nội dung khác bản vừa dựng"


def main():
    ap = argparse.ArgumentParser(description="So website đang chạy với bản vừa dựng (UB4)")
    ap.add_argument("--dist", required=True, type=pathlib.Path)
    ap.add_argument("--url", required=True)
    ap.add_argument("--cho", type=int, default=90, help="số giây tối đa chờ bản mới lan tới (mặc định 90)")
    ap.add_argument("--bo-qua", nargs="*", default=[], help="tệp bỏ qua thêm, đường dẫn tính từ --dist")
    ap.add_argument("--bat-buoc-dau", action="store_true", help="thiếu version.json thì coi là lỗi (dùng trong workflow deploy)")
    a = ap.parse_args()
    u = urllib.parse.urlsplit(a.url)
    if u.path not in ("", "/") or u.query or not (u.scheme == "https" or (u.scheme == "http" and u.hostname in MAY_NHA)):
        print("LỖI: --url phải là gốc website dạng https://<tên miền>", file=sys.stderr)
        return 2
    goc = "%s://%s" % (u.scheme, u.netloc)
    con = [(p, duong_dan(p.relative_to(a.dist))) for p in sorted(a.dist.rglob("*"))
           if p.is_file() and p.relative_to(a.dist).as_posix() not in (*BO_QUA, *a.bo_qua)]
    if not any(p.suffix == ".html" for p, _ in con):
        print("LỖI: %s không có trang HTML nào (chưa dựng?)" % a.dist, file=sys.stderr)
        return 2
    if not (a.dist / "version.json").is_file():
        if a.bat_buoc_dau:
            print("LỖI: %s/version.json không có: ghi SHA commit vào đó trước bước deploy" % a.dist, file=sys.stderr)
            return 2
        print("  LƯU Ý  không có version.json: đổi _headers, _redirects hay mã Worker mà không đổi tệp nào khác thì không phát hiện được.")
    che, tat_ca = set(), con
    tong, het, nghi = len(con), time.monotonic() + a.cho, 2
    with concurrent.futures.ThreadPoolExecutor(8) as ex:
        while True:
            loi = [(t, k) for t, k in zip(con, ex.map(lambda t: kiem(goc, t, che), con)) if k]
            if not loi:
                if con is tat_ca:
                    break
                con = tat_ca  # tệp khớp ở lượt trước có thể do một điểm mạng khác trả lời: kiểm lại toàn bộ,
                # kể cả khi đã hết giờ
                continue
            if time.monotonic() + nghi > het:
                break
            con = [t for t, _ in loi]
            time.sleep(nghi)
            nghi = min(nghi * 2, 15)
    for (_, dd), k in loi:
        print("  TRƯỢT  %s%s: %s" % (goc, dd, k))
    if che:
        print("  LƯU Ý  Cloudflare che địa chỉ email ở %s: người tắt JavaScript không đọc được. Tắt Email Address Obfuscation của zone." % ", ".join(sorted(che)))
    print("%s: %d/%d tệp khớp bản vừa dựng" % (goc, tong - len(loi), tong))
    return 1 if loi else 0


if __name__ == "__main__":
    sys.exit(main())
