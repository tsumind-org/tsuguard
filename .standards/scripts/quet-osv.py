#!/usr/bin/env python3
"""quet-osv.py - liệt kê toàn cây phụ thuộc từ tệp khoá, xuất SBOM CycloneDX, đối chiếu lỗ hổng ở OSV (Phase UB3).

Dependabot chỉ báo gói nó theo dõi được; script này đọc MỌI tệp khoá git đang theo dõi, gồm cả gói gián tiếp:
npm (package-lock.json), Cargo.lock, pubspec.lock, NuGet (packages.lock.json), pip (requirements*.txt ghim ==).

Dùng (đứng trong repo, chỉ cần Python >= 3.11, không cài gì):
  python3 quet-osv.py                       # báo cáo; mã 0 kể cả khi có lỗ hổng
  python3 quet-osv.py --chan                # mã 1 khi có gói độc hại, lỗ hổng mức HIGH/CRITICAL hoặc chưa rõ mức
  python3 quet-osv.py --sbom sbom.cdx.json  # ghi thêm SBOM CycloneDX 1.6
  python3 quet-osv.py --khong-mang --sbom F # chỉ ghi SBOM

Gói và tệp không quét được luôn in ở dòng LƯU Ý.

Mã thoát: 0 đạt, 1 bị chặn (--chan), 2 sai cách dùng, tệp hỏng hoặc lỗi của script, 3 không hỏi được OSV (KHÔNG có nghĩa là sạch).

Quyền riêng tư: chỉ gửi hệ gói + tên + phiên bản của gói lấy từ kho công khai tới api.osv.dev; không gửi tên repo, đường dẫn hay gói nội bộ.

Miễn trừ: tệp `.osv-mien-tru.tsv` ở gốc repo, mỗi dòng `<mã><TAB><tên gói><TAB><hạn YYYY-MM-DD><TAB><lý do>`, hạn không quá 180 ngày.
Quá hạn, thiếu lý do thì không còn tác dụng. Gói độc hại (MAL-) không miễn được. Cảnh báo gộp nhiều CVE hoặc nhiều GHSA thì phải miễn đủ từng mã.
"""
import sys; sys.dont_write_bytecode = True  # noqa: E702
import argparse
import datetime as dt
import http.client
import json
import os
import re
import subprocess
import time
import traceback
import urllib.error
import urllib.parse
import urllib.request

if sys.version_info < (3, 11):
    print("quet-osv: cần Python >= 3.11", file=sys.stderr)
    sys.exit(2)
import tomllib  # noqa: E402

API = "https://api.osv.dev/v1/"
KHOI = 1000  # giới hạn của querybatch
PURL = {"npm": "npm", "crates.io": "cargo", "Pub": "pub", "NuGet": "nuget", "PyPI": "pypi"}
CHUA_DOC = re.compile(r"(^|/)(pnpm-lock\.yaml|yarn\.lock|uv\.lock|poetry\.lock|pdm\.lock|Pipfile\.lock|pylock[\w.-]*\.toml|go\.sum|Gemfile\.lock"
                      r"|gradle\.lockfile|bun\.lockb?|composer\.lock|deno\.lock|Podfile\.lock|Package\.resolved|packages\.config)$")
BO = "BO"  # nhãn gói không quét được
KHO_NPM = ("https://registry.npmjs.org/", "https://registry.yarnpkg.com/", "https://registry.npmmirror.com/")
KHO_PUB = ("https://pub.dev", "https://pub.dartlang.org", "https://pub.flutter-io.cn")
MIEN_TOI_DA = 180  # ngày
CHAN = {"DOC HAI", "CRITICAL", "HIGH", "CHUA RO"}
THU_TU = ["DOC HAI", "CRITICAL", "HIGH", "CHUA RO", "MODERATE", "LOW"]


class LoiKhoa(Exception):
    pass


def doc_npm(nd):
    d = json.loads(nd)
    if "packages" not in d:
        raise ValueError("lockfileVersion 1 không có mục packages")
    for k, v in d["packages"].items():
        if "node_modules/" not in k or v.get("link"):
            continue  # gốc và workspace nội bộ
        ten = v.get("name") or k.rsplit("node_modules/", 1)[1]
        nguon = v.get("resolved", "")
        if not v.get("version"):
            yield BO, ten, "thiếu phiên bản"
        elif nguon and not nguon.startswith(KHO_NPM):
            yield BO, ten, "nguồn ngoài kho npm công khai"
        else:  # thiếu `resolved` vẫn hỏi: npm bỏ trường này ở vài gói công khai
            yield "npm", ten, v["version"]


def doc_cargo(nd):
    for p in tomllib.loads(nd).get("package", []):
        nguon = p.get("source")
        if nguon in ("registry+https://github.com/rust-lang/crates.io-index", "sparse+https://index.crates.io/"):
            yield "crates.io", p["name"], p["version"]
        elif nguon:
            yield BO, p["name"], "nguồn ngoài crates.io"


def doc_pub(nd):
    # pubspec.lock do công cụ sinh, khuôn cố định: không cần thư viện YAML
    if not re.search(r"^packages:", nd, re.M):
        raise ValueError("không có mục packages")
    for m in re.finditer(r"^  ([\w\"'-]+):[ \t]*\n((?:    .*\n?)+)", nd, re.M):
        ten, than = m.group(1).strip("\"'"), m.group(2)

        def lay(khoa, thut):
            x = re.search(r"^ {%d}%s:[ \t]*(.+?)[ \t]*$" % (thut, khoa), than, re.M)
            return x.group(1).strip("\"'") if x else ""
        if lay("source", 4) in ("path", "sdk"):
            continue  # gói nội bộ, gói của Flutter SDK
        if lay("source", 4) == "hosted" and lay("url", 6).rstrip("/") in KHO_PUB and lay("version", 4):
            yield "Pub", ten, lay("version", 4)
        else:
            yield BO, ten, "nguồn ngoài pub.dev"


def doc_nuget(nd):
    for nhom in (json.loads(nd).get("dependencies") or {}).values():
        for ten, v in nhom.items():
            if v.get("type") == "Project":
                continue
            if v.get("resolved"):
                yield "NuGet", ten, v["resolved"]
            else:
                yield BO, ten, "thiếu phiên bản"


def doc_pip(nd):
    nd = re.sub(r"\\\r?\n", " ", nd)
    rieng = any(not u.startswith("https://pypi.org/") for u in re.findall(r"^\s*(?:-i|--index-url|--extra-index-url|-f|--find-links)[ =]*(\S+)", nd, re.M))
    for d in nd.splitlines():
        d = re.split(r"(?:^|\s)#", d, maxsplit=1)[0].split(";", 1)[0].strip()
        m = re.match(r"(?:-e|--editable)[ =]*(.+)", d)
        if m and not m.group(1).startswith((".", "/")):
            yield BO, m.group(1)[:60], "cài thẳng từ nguồn"
        if not d or d.startswith("-"):
            continue
        d = re.split(r"\s--", d, maxsplit=1)[0].strip()
        m = re.match(r"([A-Za-z0-9][\w.-]*)\s*(?:\[[^\]]*\])?\s*(.*)$", d)
        ten = re.sub(r"[-_.]+", "-", m.group(1)).lower() if m else d[:40]
        g = re.fullmatch(r"\(?\s*={2,3}\s*([\w.!+-]+)\s*\)?", m.group(2)) if m else None
        if rieng:
            yield BO, ten, "tệp dùng kho gói riêng"
        elif g:
            yield "PyPI", ten, g.group(1)
        else:
            yield BO, ten, "không ghim đúng một phiên bản bằng =="


BO_DOC = [(re.compile(r"(^|/)(package-lock|npm-shrinkwrap)\.json$"), doc_npm), (re.compile(r"(^|/)Cargo\.lock$"), doc_cargo),
          (re.compile(r"(^|/)pubspec\.lock$"), doc_pub), (re.compile(r"(^|/)packages\.lock\.json$"), doc_nuget),
          (re.compile(r"(^|/)([\w.-]*requirements[\w.-]*|constraints[\w.-]*|requirements/[\w.-]+)\.txt$"), doc_pip)]
# Tệp khai báo cần tệp khoá: (mẫu tệp, dấu hiệu có phụ thuộc, các tệp khoá chấp nhận)
KHAI_BAO = [(re.compile(r"(^|/)package\.json$"), r'"(?:dev|optional)?dependencies"\s*:\s*\{\s*"',
             ("package-lock.json", "npm-shrinkwrap.json", "pnpm-lock.yaml", "yarn.lock", "bun.lock", "bun.lockb")),
            (re.compile(r"(^|/)Cargo\.toml$"), r"^\s*\[.*dependencies(?:\.|\])", ("Cargo.lock",)),
            (re.compile(r"(^|/)pubspec\.yaml$"), r"^(?:dev_)?dependencies:", ("pubspec.lock",)),
            (re.compile(r"(\.(cs|fs|vb)proj|(^|/)Directory\.(Build|Packages)\.props)$"), r"<(?:Global)?PackageReference", ("packages.lock.json",)),
            (re.compile(r"(^|/)build\.gradle(\.kts)?$"),
             r"(?:implementation|api|classpath|kapt|ksp|compileOnly|runtimeOnly|annotationProcessor)[ \t]*\(?[ \t]*"
             r"(?:[\"']|libs\.|platform[ \t]*\(|enforcedPlatform|group[ \t]*[:=])", ("gradle.lockfile",)),
            (re.compile(r"(^|/)pyproject\.toml$"), r"^\s*(?:dependencies|requires)\s*=\s*\[\s*[\"']|^\[tool\.poetry\.dependencies",
             ("uv.lock", "poetry.lock", "pdm.lock", "pylock.toml")),
            (re.compile(r"(^|/)go\.mod$"), r"^\s*require\b", ("go.sum",)), (re.compile(r"(^|/)Gemfile$"), r"^\s*gem\s", ("Gemfile.lock",))]


def trong_khoa_cha(goc, khoa, thu_muc, noi_dung):
    """Tệp khoá ở thư mục cha có thật sự khoá gói con này không (gói con ngoài workspace thì không)."""
    ten = os.path.basename(khoa)
    try:
        with open(os.path.join(goc, khoa), encoding="utf-8-sig") as f:
            nd = f.read()
        if ten in ("package-lock.json", "npm-shrinkwrap.json"):
            return os.path.relpath(thu_muc, os.path.dirname(khoa) or ".") in (json.loads(nd).get("packages") or {})
        if ten == "Cargo.lock":
            goi = tomllib.loads(noi_dung).get("package", {}).get("name")
            return any(p["name"] == goi and not p.get("source") for p in tomllib.loads(nd).get("package", []))
        if ten == "pubspec.lock":
            return bool(re.search(r"^resolution:[ \t]*workspace", noi_dung, re.M))  # pub workspace: một khoá chung ở gốc
    except (OSError, ValueError, KeyError, AttributeError, TypeError):
        return False
    return ten in ("pnpm-lock.yaml", "yarn.lock", "bun.lock", "bun.lockb", "uv.lock")  # đã có LƯU Ý riêng vì chưa đọc được


def thieu_khoa(goc, ds):
    """Tệp khai báo có phụ thuộc mà không tệp khoá nào khoá cho nó."""
    co, ra = set(ds), []
    for t in ds:
        for mau, dau, khoa in KHAI_BAO:
            if not mau.search(t):
                continue
            with open(os.path.join(goc, t), encoding="utf-8-sig", errors="replace") as f:
                nd = f.read()
            if not re.search(dau, nd, re.M | re.I):
                continue
            goc_con = os.path.dirname(t)
            thu_muc, thay = goc_con, any(os.path.join(goc_con, k) in co for k in khoa)
            while not thay and thu_muc:
                thu_muc = os.path.dirname(thu_muc)
                thay = any(os.path.join(thu_muc, k) in co and trong_khoa_cha(goc, os.path.join(thu_muc, k), goc_con, nd) for k in khoa)
            if not thay:
                ra.append(t)
    return ra


def nguon_nuget(nd):
    """Địa chỉ kho trong mục packageSources của nuget.config (kể cả thư mục, ổ mạng)."""
    muc_nguon = "".join(re.findall(r"<packageSources>.*?</packageSources>", nd, re.S | re.I))
    return re.findall(r"""<add\s[^>]*value\s*=\s*["']([^"']+)["']""", muc_nguon)


def thu_thap(goc, ds):
    """({(hệ, tên, phiên bản): {tệp khoá}}, [lưu ý]). Gói hay tệp không quét được đều phải thành một lưu ý, không bỏ trong im lặng."""
    goi, luu_y = {}, []
    nuget_rieng = False
    for t in ds:
        if os.path.basename(t).lower() == "nuget.config":
            with open(os.path.join(goc, t), encoding="utf-8-sig", errors="replace") as f:
                nuget_rieng |= any(not u.startswith("https://api.nuget.org/") for u in nguon_nuget(f.read()))
    for t in ds:
        if CHUA_DOC.search(t):
            luu_y.append(f"{t}: chưa hỗ trợ loại tệp khoá này, KHÔNG được quét")
        for mau, doc in BO_DOC:
            if not mau.search(t):
                continue
            bo = {}
            try:
                with open(os.path.join(goc, t), encoding="utf-8-sig") as f:
                    for g in doc(f.read()):
                        if g[0] == "NuGet" and nuget_rieng:
                            g = (BO, g[1], "nuget.config có kho gói riêng")
                        if g[0] == BO:
                            bo.setdefault(g[2], set()).add(g[1])
                        else:
                            goi.setdefault(g, set()).add(t)
            except (OSError, ValueError, KeyError, AttributeError, TypeError) as e:
                raise LoiKhoa(f"{t}: {type(e).__name__} {e}") from e
            for ly_do, ten in sorted(bo.items()):
                luu_y.append(f"{t}: {len(ten)} gói KHÔNG được quét, {ly_do}: {', '.join(sorted(ten)[:5])}{'...' if len(ten) > 5 else ''}")
            break
    thieu = thieu_khoa(goc, ds)
    if thieu:
        luu_y.append(f"{len(thieu)} tệp khai báo phụ thuộc không có tệp khoá, KHÔNG được quét: {', '.join(thieu[:5])}{'...' if len(thieu) > 5 else ''}")
    return goi, luu_y


def goi_mang(duong, than=None):
    yc = urllib.request.Request(API + duong, data=json.dumps(than).encode() if than is not None else None,
                                headers={"Content-Type": "application/json", "User-Agent": "quet-osv"})
    for cho in (1, 3, None):
        try:
            with urllib.request.urlopen(yc, timeout=30) as r:
                return json.load(r)
        except urllib.error.HTTPError as e:
            if (e.code < 500 and e.code != 429) or cho is None:
                raise
        except OSError:
            if cho is None:
                raise
        time.sleep(cho)


def hoi(goi, goi_api):
    """{gói: {mã}} - đi hết các trang."""
    kq = {}
    cho = [(g, None) for g in goi]
    while cho:
        dot, cho = cho[:KHOI], cho[KHOI:]
        truy = []
        for (h, t, p), trang in dot:
            q = {"package": {"ecosystem": h, "name": t}, "version": p}
            if trang:
                q["page_token"] = trang
            truy.append(q)
        tra = goi_api("querybatch", {"queries": truy})["results"]
        if len(tra) != len(dot):
            raise ValueError("OSV trả thiếu kết quả")
        for (g, _), r in zip(dot, tra):
            r = r or {}
            for v in r.get("vulns") or []:
                kq.setdefault(g, set()).add(v["id"])
            if r.get("next_page_token"):
                cho.append((g, r["next_page_token"]))
    return kq


def muc(ma, goi_api, dem):
    """(mức, tóm tắt, bí danh); None khi cảnh báo đã rút."""
    if ma not in dem:
        dem[ma] = goi_api("vulns/" + urllib.parse.quote(ma), None)
    v = dem[ma]
    if v.get("withdrawn"):
        return None
    bi_danh = set(v.get("aliases") or [])
    tom = (v.get("summary") or (v.get("details") or "").split("\n")[0])[:110]
    if ma.startswith("MAL-"):
        return "DOC HAI", tom, bi_danh
    m = str((v.get("database_specific") or {}).get("severity") or "").upper()
    if m == "MEDIUM":
        m = "MODERATE"
    if m not in THU_TU:
        m = ""
        if not ma.startswith("GHSA-"):  # RustSec, PyPA thường không ghi mức: lấy ở bản GitHub cùng lỗ hổng
            for b in sorted(x for x in bi_danh if x.startswith("GHSA-")):
                con = muc(b, goi_api, dem)
                if con and con[0] != "CHUA RO":
                    m = con[0]
                    break
    if not m and v.get("affected") and all((a.get("database_specific") or {}).get("informational") for a in v["affected"]):
        m = "LOW"  # RustSec: gói ngừng bảo trì hay ghi chú
    return m or "CHUA RO", tom, bi_danh


def mien_tru(goc, hom_nay):
    """({(mã, tên gói)}, [mã không còn tác dụng])"""
    con, het = set(), []
    try:
        with open(os.path.join(goc, ".osv-mien-tru.tsv"), encoding="utf-8") as f:
            for d in f:
                if not d.strip() or d.startswith("#"):
                    continue
                o = [x.strip() for x in d.rstrip("\n").split("\t")]
                try:
                    if len(o) >= 4 and o[1] and o[3] and 0 <= (dt.date.fromisoformat(o[2]) - hom_nay).days <= MIEN_TOI_DA:
                        con.add((o[0], o[1]))
                        continue
                except ValueError:
                    pass
                het.append(o[0])
    except FileNotFoundError:
        pass
    return con, het


def duoc_mien(ten, goi, con):
    da = {m for m, g in con if g == goi} & ten
    if not da or any(x.startswith("MAL-") for x in ten):
        return False
    for loai in ("CVE-", "GHSA-"):
        cung = {x for x in ten if x.startswith(loai)}
        if len(cung) > 1 and not cung <= da:
            return False
    return True


def purl(g):
    h, t, p = g
    ten = "/".join(urllib.parse.quote(x, safe="") for x in t.split("/"))
    return f"pkg:{PURL[h]}/{ten}@{urllib.parse.quote(p, safe='')}"


def sbom(goi, ten, luc):
    return {"bomFormat": "CycloneDX", "specVersion": "1.6", "version": 1,
            "metadata": {"timestamp": luc, "component": {"type": "application", "name": ten, "bom-ref": "goc"}},
            "components": [{"type": "library", "bom-ref": purl(g), "name": g[1], "version": g[2], "purl": purl(g)} for g in sorted(goi)]}


def quet(goi, goi_api, con_mien):
    """Danh sách (mức, gói, mã, tóm tắt, được miễn), gộp mã trùng bí danh trong cùng một gói."""
    ra, dem = [], {}
    for g, ds in hoi(goi, goi_api).items():
        nhom = []
        for ma in sorted(ds):
            r = muc(ma, goi_api, dem)
            if not r:
                continue
            m, tom, bd = r
            ten = {ma} | bd
            for n in nhom:
                if n["ten"] & ten:
                    n["ten"] |= ten
                    if m != "CHUA RO" and (n["muc"] == "CHUA RO" or THU_TU.index(m) < THU_TU.index(n["muc"])):
                        n["muc"] = m
                    break
            else:
                nhom.append({"ma": ma, "ten": ten, "muc": m, "tom": tom})
        for n in nhom:
            if any(x.startswith("MAL-") for x in n["ten"]):
                n["muc"] = "DOC HAI"
            khac = sorted(n["ten"] - {n["ma"]})
            ra.append((n["muc"], g, n["ma"] + (f" ({', '.join(khac)})" if khac else ""), n["tom"], duoc_mien(n["ten"], g[1], con_mien)))
    return sorted(ra, key=lambda x: (THU_TU.index(x[0]), x[1], x[2]))


def main(argv=None, goi_api=goi_mang):
    ap = argparse.ArgumentParser(description="Liệt kê phụ thuộc, xuất SBOM, đối chiếu OSV")
    ap.add_argument("--chan", action="store_true", help="mã 1 khi có cảnh báo thuộc diện chặn")
    ap.add_argument("--sbom", metavar="TEP", help="ghi SBOM CycloneDX")
    ap.add_argument("--khong-mang", action="store_true", help="không hỏi OSV")
    a = ap.parse_args(argv)
    if a.chan and a.khong_mang:
        ap.error("--chan cần hỏi OSV, không dùng cùng --khong-mang")
    r = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True)
    if r.returncode:
        print("quet-osv: phải đứng trong một repo git", file=sys.stderr)
        return 2
    goc = r.stdout.strip()
    ds = subprocess.run(["git", "-C", goc, "ls-files", "-z"], capture_output=True, text=True, check=True).stdout.split("\0")
    try:
        goi, luu_y = thu_thap(goc, [t for t in ds if t and not t.startswith(".standards/")])
    except LoiKhoa as e:
        print(f"quet-osv: tệp khoá hỏng, chưa quét gì: {e}", file=sys.stderr)
        return 2
    he = {}
    for g in goi:
        he[g[0]] = he.get(g[0], 0) + 1
    print("Gói từ kho công khai: %d (%s)" % (len(goi), ", ".join(f"{k} {v}" for k, v in sorted(he.items())) or "không có"))
    for x in luu_y:
        print("LƯU Ý  " + x)
    if a.sbom:
        with open(a.sbom, "w", encoding="utf-8") as f:
            json.dump(sbom(goi, os.path.basename(goc), dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")), f, ensure_ascii=False, indent=1)
            f.write("\n")
        print(f"Đã ghi SBOM CycloneDX: {a.sbom}")
    if a.khong_mang:
        return 0
    try:
        con, het = mien_tru(goc, dt.date.today())
    except (OSError, UnicodeDecodeError) as e:
        print(f"quet-osv: không đọc được .osv-mien-tru.tsv ({type(e).__name__})", file=sys.stderr)
        return 2
    for m in het:
        print(f"LƯU Ý  miễn trừ {m} quá hạn, quá {MIEN_TOI_DA} ngày, sai khuôn hoặc thiếu lý do: không còn tác dụng")
    try:
        kq = quet(goi, goi_api, con)
    except (OSError, ValueError, KeyError, TypeError, AttributeError, http.client.HTTPException) as e:
        print(f"quet-osv: KHÔNG hỏi được OSV ({type(e).__name__}): chưa biết sạch hay không", file=sys.stderr)
        return 3
    chan = 0
    for m, g, ma, tom, mien in kq:
        chan += m in CHAN and not mien
        print(f"{'MIEN' if mien else m:<9} {g[0]} {g[1]} {g[2]}  {ma}  {tom}\n          ở {', '.join(sorted(goi[g]))}")
    print(f"KẾT QUẢ: {len(kq)} cảnh báo, {chan} thuộc diện chặn, {len(luu_y)} chỗ không quét được.")
    return 1 if a.chan and chan else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception:  # traceback mặc định trả mã 1, trùng với "có lỗ hổng"
        traceback.print_exc()
        sys.exit(2)
