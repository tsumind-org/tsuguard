#!/usr/bin/env python3
"""check-do-tre-phat-hanh.py - nhánh mặc định có bỏ xa bản đã phát hành không (VERSIONING.md mục 2.7, HD-0252). CHỈ ĐỌC qua `gh api`.

Dùng: python3 -I check-do-tre-phat-hanh.py [owner/repo]      (mặc định: repo của thư mục hiện tại)

So nhánh mặc định với Release mới nhất (chưa có bản chính thức thì lấy Pre-release mới nhất), tính tuổi thay đổi CŨ NHẤT chưa phát hành
kể từ lúc GỘP vào nhánh mặc định:
  - người dùng thấy (feat, fix, perf, security, revert, nâng phụ thuộc chạy cùng sản phẩm): trần NGAY_TRE ngày (mặc định 7);
  - vá bảo mật (loại `security`/`sec`; có mã CVE/GHSA/RUSTSEC ở bất kỳ đâu trong thông điệp, dù loại commit là gì; hoặc `fix`/phụ thuộc có chữ
    "bảo mật", "lỗ hổng", "security" ở dòng đầu): trần GIO_TRE_BM giờ (mặc định 24).
Bỏ qua phạm vi không nằm trong tệp cài (NGOAI). Commit không theo khuôn được đếm và in ra, không bỏ qua im lặng.
Repo mà Release không có tệp cài (thư viện, bộ quy ước): không áp dụng.
Đóng băng: app-integrity.json có "release_freeze": {"reason": "<từ 15 ký tự>", "until": "YYYY-MM-DD"}, hạn không quá 90 ngày.

Mã thoát: 0 trong trần, đang đóng băng hoặc không áp dụng | 1 lỗi dùng hoặc CHƯA KẾT LUẬN | 4 quá trần. Không chặn gộp PR: chặn gộp thì
không vá được gì. Biến thử nghiệm: TRE_BAY (epoch "bây giờ").
"""
import base64
import datetime as dt
import json
import os
import re
import subprocess
import sys
import time
import urllib.parse

NGOAI = re.compile(r"^(ci|cd|deploy|ios|macos|apple|docs?|readme|tests?|e2e|lint|build|dev|deps-dev|handover|bg|state|plan|standards|quy-uoc"
                   r"|website|site|scripts?|tools?|release|packaging|brand)$")
NGOAI_BM = re.compile(r"^(ci|docs?|tests?|e2e|deps-dev|handover|state|plan|bg|website|site)$")  # có mã lỗ hổng vẫn không chạm tệp cài
TEP_CAI = re.compile(r"\.(exe|msi|msix|msixbundle|appx|apk|aab|deb|rpm|appimage|flatpak|snap|dmg|pkg|zip|tar\.gz)$", re.I)
KHUON = re.compile(r"^([a-z]+) ?(?:\(([^)]*)\))?!?:", re.I)
MA_LO = re.compile(r"CVE-\d|GHSA-\w|RUSTSEC-\d", re.I)
CHU_BM = re.compile(r"bảo mật|lỗ hổng|\bbao mat\b|\blo hong\b|\bsecurity\b(?!\.)", re.I)
THAN_BM = re.compile(r"^[*-] (fix ?\((security|bao-mat)\)|security(\([^)]*\))?)!?:", re.I | re.M)  # commit squash gộp nhiều việc
LOAI_BIET = {"feat", "fix", "perf", "security", "revert", "chore", "build", "docs", "ci", "test", "tests", "refactor", "style", "release"}
DEPS_NGOAI = re.compile(r"actions(-[a-z]+)* group|website group| in /(website|site)\b|(của|cua) website|bump [\w.-]+/[\w.-]*action|bump (actions|github)/", re.I)
DEPS_DEV = re.compile(r"phụ thuộc phát triển|requirements-dev|dev[- ]dependenc", re.I)
GOP_VIEC = re.compile(r"[,;+]| và ")
TRANG_TOI_DA = 50


class ChuaRo(Exception):
    pass


def doc(duong):
    """JSON của một đường API; None khi 404; lỗi khác thì ChuaRo."""
    try:
        r = subprocess.run(["gh", "api", duong], capture_output=True, text=True, timeout=60)
    except (OSError, subprocess.TimeoutExpired) as e:
        raise ChuaRo("không gọi được gh (%s)" % type(e).__name__)
    if r.returncode:
        if "HTTP 404" in r.stderr + r.stdout:
            return None
        raise ChuaRo("GitHub trả lỗi khi đọc %s" % duong.split("?")[0])
    try:
        return json.loads(r.stdout)
    except ValueError:
        raise ChuaRo("GitHub trả dữ liệu lạ")


def giay(s):
    return dt.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


def phan_loai(m):
    """(người dùng thấy, vá bảo mật, không theo khuôn)."""
    dau = m.split("\n", 1)[0].strip()
    k = KHUON.match(dau)
    if k:
        loai, pv = k.group(1).lower(), (k.group(2) or "").strip().lower()
    elif re.match(r'revert "', dau, re.I):
        loai, pv = "revert", ""
    elif re.match(r"bump ", dau, re.I):
        loai, pv = "build", "deps"
    elif dau.startswith("Merge "):
        return False, bool(MA_LO.search(m)), False
    else:
        loai, pv = "?", ""
    loai = {"hotfix": "fix", "bugfix": "fix", "feature": "feat", "sec": "security"}.get(loai, loai)
    if loai == "deps":  # `deps(pub): ...` là nâng phụ thuộc
        loai, pv = "build", "deps"
    lo = bool(MA_LO.search(m))
    la_deps = pv == "deps" or pv.startswith("deps-") and pv != "deps-dev"
    ngoai = la_deps and (DEPS_NGOAI.search(dau) or DEPS_DEV.search(dau))
    if ngoai and not (lo and GOP_VIEC.search(dau)):  # nâng phụ thuộc của website, CI, phần phát triển; gộp nhiều việc có mã lỗ hổng thì vẫn xét
        return False, False, False
    bm = (lo or loai == "security" or pv in ("security", "bao-mat") and loai != "feat" or bool(THAN_BM.search(m))
          or (loai == "fix" or la_deps) and bool(CHU_BM.search(dau)))
    bm = bm and loai not in ("docs", "ci", "test") and not NGOAI_BM.match(pv)
    thay = loai in ("feat", "fix", "perf", "security", "revert") and not NGOAI.match(pv) or loai in ("chore", "build") and la_deps
    return thay or bm, bm, loai not in LOAI_BIET


def luc_gop(cs):
    """sha -> thời điểm vào nhánh mặc định: commit nằm trong nhánh con lấy giờ của commit gộp trên đường chính."""
    theo = {c["sha"]: c for c in cs}
    cha = {s: [p["sha"] for p in c.get("parents") or []] for s, c in theo.items()}
    chinh, s = [], cs[-1]["sha"]
    while s in theo and s not in chinh[-1:]:
        chinh.append(s)
        s = cha[s][0] if cha[s] else ""
    luc = {}
    for m in reversed(chinh):
        t, cho = giay(theo[m]["commit"]["committer"]["date"]), [m]
        while cho:
            x = cho.pop()
            if x in theo and x not in luc:
                luc[x] = t
                cho += cha[x]
    return {s: luc.get(s, giay(c["commit"]["committer"]["date"])) for s, c in theo.items()}


def co_tep_cai(rel):
    return any(TEP_CAI.search(a.get("name") or "") for a in rel.get("assets") or [])


def dong_bang(repo, br, bay):
    """(câu đóng băng còn hiệu lực hoặc "", câu lỗi hoặc "")."""
    ai = doc("repos/%s/contents/app-integrity.json?ref=%s" % (repo, br))
    if ai is None:
        return "", ""
    try:
        d = json.loads(base64.b64decode(ai.get("content") or ""))
    except ValueError:
        return "", ""
    b = d.get("release_freeze") if isinstance(d, dict) else None
    if b is None:
        return "", ""
    ly = re.sub(r"[\x00-\x1f\x7f]", " ", str(b.get("reason") or "")).strip() if isinstance(b, dict) else ""
    den = str(b.get("until") or "") if isinstance(b, dict) else ""
    try:
        het = dt.datetime.strptime(den, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() + 86399
    except ValueError:
        het = 0
    if len(ly) < 15 or not het:
        return "", "release_freeze khai sai khuôn (cần reason từ 15 ký tự, until YYYY-MM-DD) nên không có hiệu lực"
    if het > bay + 91 * 86400:
        return "", "release_freeze có hạn quá 90 ngày nên không có hiệu lực"
    if het < bay:
        return "", "release_freeze đã hết hạn %s: phát hành hoặc xin chủ dự án hạn mới" % den
    return "tới %s (%s)" % (den, ly[:120]), ""


def kiem(repo, bay, ngay_tre, gio_bm):
    goc = "độ trễ phát hành %s: " % repo
    r = doc("repos/" + repo)
    if not r or not r.get("default_branch"):
        raise ChuaRo("không đọc được repo")
    br = urllib.parse.quote(r["default_branch"], safe="")
    rel, loai = doc("repos/%s/releases/latest" % repo), ""
    if rel is None:
        ds = [x for x in doc("repos/%s/releases?per_page=20" % repo) or [] if not x.get("draft")]
        if not ds:
            return 0, goc + "chưa có Release, không áp dụng"
        rel, loai = ds[0], " (Pre-release)"
    the = rel.get("tag_name") or ""
    if not the:
        raise ChuaRo("Release mới nhất không có thẻ")
    if not co_tep_cai(rel):
        if any(co_tep_cai(x) for x in doc("repos/%s/releases?per_page=20" % repo) or []):
            raise ChuaRo("Release %s không có tệp cài trong khi bản trước có (tải lên hỏng?)" % the)
        return 0, goc + "Release %s không có tệp cài, không áp dụng" % the
    cs, tong, sau = [], 0, 0
    for trang in range(1, TRANG_TOI_DA + 1):
        d = doc("repos/%s/compare/%s...%s?per_page=100&page=%d" % (repo, urllib.parse.quote(the, safe=""), br, trang))
        if d is None:
            raise ChuaRo("không so được thẻ %s với nhánh mặc định (thẻ đã xoá?)" % the)
        moi, tong, sau = d.get("commits") or [], d.get("total_commits") or 0, d.get("behind_by") or 0
        cs += moi
        if not moi or len(cs) >= tong:
            break
    if len(cs) < tong:
        raise ChuaRo("mới đọc được %d/%d commit sau %s" % (len(cs), tong, the))
    luc = luc_gop(cs) if cs else {}
    thay, bm, la = [], [], 0
    for c in cs:
        m = c["commit"]["message"]
        t, b, khong_khuon = phan_loai(m)
        muc = (luc[c["sha"]], c["sha"][:9] + " " + re.sub(r"[\x00-\x1f\x7f]", " ", m.split("\n", 1)[0])[:100])
        la += khong_khuon
        if t:
            thay.append(muc)
        if b:
            bm.append(muc)
    loi = []
    if thay and bay - min(thay)[0] > ngay_tre * 86400:
        loi.append("%d thay đổi người dùng thấy chưa phát hành, cũ nhất %d ngày (trần %d): %s"
                   % (len(thay), (bay - min(thay)[0]) // 86400, ngay_tre, min(thay)[1]))
    if bm and bay - min(bm)[0] > gio_bm * 3600:
        loi.append("%d bản vá bảo mật chưa phát hành, cũ nhất %d giờ (trần %d): %s"
                   % (len(bm), (bay - min(bm)[0]) // 3600, gio_bm, min(bm)[1]))
    them = "; %d commit không theo khuôn, tự xem" % la if la else ""
    them += "; thẻ %s không nằm trên nhánh mặc định, có thể đếm thừa" % the if sau else ""
    if not loi:
        return 0, goc + "ĐẠT - sau %s%s có %d commit, %d người dùng thấy%s" % (the, loai, tong, len(thay), them)
    bang, sai = dong_bang(repo, br, bay)
    if bang:
        nhac = "; có %d BẢN VÁ BẢO MẬT đang chờ, phải báo chủ dự án" % len(bm) if bm else ""
        return 0, goc + "ĐANG ĐÓNG BĂNG %s - %d thay đổi đang chờ%s" % (bang, len(thay), nhac)
    if sai:
        loi.append(sai)
    return 4, "\n  - ".join([goc + "QUÁ TRẦN (sau %s%s%s)" % (the, loai, them)] + loi)


def main():
    a = sys.argv[1:]
    if a and a[0] in ("-h", "--help"):
        print(__doc__)
        return 0
    repo = a[0] if a else ""
    if not repo:
        r = subprocess.run(["gh", "repo", "view", "--json", "nameWithOwner", "--jq", ".nameWithOwner"], capture_output=True, text=True)
        repo = r.stdout.strip()
    if len(a) > 1 or not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repo):
        print("Không xác định được repo. Truyền dạng owner/repo.", file=sys.stderr)
        return 1
    try:
        ma, cau = kiem(repo, float(os.environ.get("TRE_BAY") or time.time()), int(os.environ.get("NGAY_TRE") or 7), int(os.environ.get("GIO_TRE_BM") or 24))
    except (ChuaRo, KeyError, TypeError, ValueError, AttributeError) as e:
        ma, cau = 1, "độ trễ phát hành %s: CHƯA KẾT LUẬN - %s" % (repo, e if isinstance(e, ChuaRo) else "GitHub trả dữ liệu lạ")
    print(cau)
    return ma


if __name__ == "__main__":
    sys.exit(main())
