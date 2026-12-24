#!/usr/bin/env python3
"""nang-phien-ban.py - tính bản kế `YY.M.DDNN` và nâng số phiên bản trong các tệp đã khai (VERSIONING.md mục 2.8, HD-0252).

Dùng (chạy trong worktree sạch, nhánh tách từ nhánh mặc định mới nhất):
    python3 -I nang-phien-ban.py --xem        chỉ in bản kế và tệp sẽ đổi
    python3 -I nang-phien-ban.py --ghi        sửa tệp; KHÔNG commit, không đẩy, không gắn thẻ

Repo khai trong app-integrity.json:
    "version_files": ["apps/x/pubspec.yaml", "Cargo.toml"]
Trong mỗi tệp, số bản hiện tại (và dạng liền `YYMMDDNN` dùng làm số build nếu có) được thay bằng số bản kế. Tệp khai mà không chứa số
bản hiện tại thì DỪNG, không sửa tệp nào. Tệp .toml, .json, .lock ghi dạng SemVer: ngày 01-09 bỏ số 0 đầu (`27.1.501`). CHANGELOG.md có mục `## [Chưa phát hành]` thì mục đó thành bản kế và thêm mục trống ở trên.

Bản hiện tại = thẻ `v<YY.M.DDNN>` lớn nhất. Ngày tính theo giờ Việt Nam; `NN` = số lớn nhất trong ngày + 1,
tính cả thẻ bản thử `-beta.N`, `-rc.N` để không dùng lại số đã gắn cho mã khác.
Không có commit người dùng thấy kể từ thẻ đó thì không nâng (dùng --bat-buoc để vẫn nâng).

Mã thoát: 0 xong | 1 lỗi dùng/cấu hình | 3 không có gì để phát hành.
Biến thử nghiệm: NPB_HOM_NAY (YYYY-MM-DD).
"""
import argparse
import datetime as dt
import importlib.util
import json
import os
import pathlib
import re
import subprocess
import sys

sys.dont_write_bytecode = True  # chạy từ .standards/scripts thì không để lại __pycache__

THE = re.compile(r"^v(\d{2})\.([1-9]\d?)\.(\d{2})(\d{2})$")
DUOI_THU = re.compile(r"-(beta|rc)\.\d+$")
MUC_CHO = "## [Chưa phát hành]"


class Loi(Exception):
    pass


def git(*a):
    r = subprocess.run(["git", *a], capture_output=True, text=True)
    if r.returncode:
        raise Loi("git %s: %s" % (a[0], r.stderr.strip()))
    return r.stdout


def tach(the):
    """`v26.12.2301` -> (26, 12, 23, 1); None khi không đúng khuôn."""
    m = THE.match(the)
    if not m:
        return None
    v = tuple(int(x) for x in m.groups())
    return v if 1 <= v[1] <= 12 and 1 <= v[2] <= 31 and v[3] >= 1 else None


def ghep(v):
    return "%d.%d.%02d%02d" % v


def ghep_semver(v):
    """Cargo, npm, Tauri đòi SemVer: không số 0 đứng đầu (ngày 01-09)."""
    return "%d.%d.%d%02d" % v


def lien(v):
    return "%02d%02d%02d%02d" % v


def ban_ke(ds, nay):
    """Bản kế của ngày `nay` từ danh sách bản đã có."""
    ngay = (nay.year % 100, nay.month, nay.day)
    if any(v[:3] > ngay for v in ds):
        raise Loi("đã có thẻ của ngày sau %s: kiểm đồng hồ máy" % nay.strftime("%d/%m/%Y"))
    nn = max([v[3] for v in ds if v[:3] == ngay], default=0) + 1
    if nn > 99:
        raise Loi("hết số bản trong ngày (99)")
    return ngay + (nn,)


def nap_phan_loai():
    p = pathlib.Path(__file__).resolve().parent / "check-do-tre-phat-hanh.py"
    if not p.is_file():
        raise Loi("thiếu %s cạnh script này" % p.name)
    spec = importlib.util.spec_from_file_location("do_tre", p)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m.phan_loai


def dang_cho(the, phan_loai):
    """Dòng đầu các commit người dùng thấy kể từ thẻ."""
    ra = []
    for m in git("log", "--first-parent", "--format=%B%x00", "%s..HEAD" % the).split("\0"):
        m = m.strip()
        if m and phan_loai(m)[0]:
            ra.append(m.splitlines()[0])
    return ra


def tim_so(cu):
    """Khớp số bản đứng riêng hoặc có đuôi `.0` (FileVersion bốn phần), không khớp giữa một số khác."""
    return re.compile(r"(?<![\d.])%s(?!\d|\.(?!0(?!\d))\d)" % re.escape(cu))


def tim_lien(cu):
    """Dạng liền làm số build: không nằm trong một chuỗi chữ-số khác (mã băm, mã sản phẩm)."""
    return re.compile(r"(?<![\w.])%s(?!\w)" % re.escape(cu))


def tinh_sua(goc, tep, cu, moi):
    """{đường dẫn: nội dung mới}. Ném Loi trước khi ghi nếu có tệp không hợp lệ."""
    ra = {}
    for t in tep:
        p = (goc / t).resolve()
        if goc not in p.parents:
            raise Loi("version_files ra ngoài repo: %s" % t)
        if not p.is_file():
            raise Loi("version_files không có: %s" % t)
        if p.name.upper().startswith("CHANGELOG"):
            raise Loi("version_files không được khai %s: số bản cũ trong nhật ký sẽ bị sửa" % t)
        s = p.read_bytes().decode("utf-8")
        thu = re.search(r"(?<![\d.])(%s|%s)-(beta|rc)\.\d+" % (re.escape(ghep(cu)), re.escape(ghep_semver(cu))), s)
        if thu:
            raise Loi("%s đang ghi bản thử %s: đổi về bản chính thức trước, script không tự bỏ hậu tố" % (t, thu.group(0)))
        dang = ghep_semver if p.suffix in (".toml", ".json", ".lock") else ghep
        s2, n = tim_so(dang(cu)).subn(dang(moi), s)
        if not n:
            raise Loi("%s không chứa bản hiện tại %s" % (t, dang(cu)))
        s2 = tim_lien(lien(cu)).sub(lien(moi), s2)
        if p.suffix.lower() == ".rc":  # FILEVERSION 26,12,2301,0
            s2 = re.sub(r"(?<![\d,])%d(\s*,\s*)%d(\s*,\s*)0?%s(?!\d)" % (cu[0], cu[1], ghep_semver(cu).split(".")[2]),
                        lambda m: "%d%s%d%s%s" % (moi[0], m.group(1), moi[1], m.group(2), ghep_semver(moi).split(".")[2]), s2)
        # Ngày 01-09: tệp SemVer có thể ghi thêm dạng đủ bốn chữ số để hiển thị; giữ đúng dạng đó.
        if dang(cu) != ghep(cu):
            s2 = tim_so(ghep(cu)).sub(ghep(moi), s2)
        ra[p] = s2
    return ra


def so_build_la(goc, sua, moi):
    """Dòng có `<bản mới>+<số build>` mà số build không theo ngày: script không biết số kế."""
    ra = []
    for p, s in sua.items():
        for m in re.finditer(r"%s\+(\d+)" % re.escape(ghep(moi)), s):
            if m.group(1) != lien(moi):
                ra.append("%s: +%s" % (p.relative_to(goc), m.group(1)))
        for m in re.finditer(r"\bversionCode\b\s*=?\s*(\d+)", s):
            if m.group(1) != lien(moi):
                ra.append("%s: versionCode %s" % (p.relative_to(goc), m.group(1)))
    return ra


def ghi_het(sua):
    """Ghi mọi tệp; hỏng giữa chừng thì trả lại nội dung cũ."""
    cu = {p: p.read_bytes() for p in sua}
    da = []
    try:
        for p, s in sua.items():
            da.append(p)
            p.write_bytes(s.encode("utf-8"))
    except OSError as e:
        for p in da:
            try:
                p.write_bytes(cu[p])
            except OSError:
                pass
        raise Loi("không ghi được %s (%s): đã trả lại các tệp vừa sửa" % (da[-1].name, type(e).__name__))


def sua_nhat_ky(s, moi, nay):
    """CHANGELOG mới; None khi không có mục chờ."""
    nl = "\r\n" if "\r\n" in s else "\n"
    dong = s.split(nl)
    vt = [i for i, d in enumerate(dong) if d.strip() == MUC_CHO]
    if len(vt) != 1:
        return None
    dong[vt[0]:vt[0] + 1] = [MUC_CHO, "", "## [%s] - %s" % (ghep(moi), nay.strftime("%d/%m/%Y"))]
    return nl.join(dong)


def main():
    ap = argparse.ArgumentParser(description="Nâng phiên bản YY.M.DDNN (HD-0252)")
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--xem", action="store_true")
    g.add_argument("--ghi", action="store_true")
    ap.add_argument("--bat-buoc", action="store_true", help="nâng cả khi không có thay đổi người dùng thấy")
    a = ap.parse_args()
    try:
        goc = pathlib.Path(git("rev-parse", "--show-toplevel").strip()).resolve()
        os.chdir(goc)
        if a.ghi and git("status", "--porcelain").strip():
            raise Loi("cây làm việc chưa sạch")
        if git("rev-parse", "--is-shallow-repository").strip() == "true":
            raise Loi("bản sao nông (shallow): git fetch --unshallow --tags trước")
        try:
            tep = json.loads((goc / "app-integrity.json").read_text("utf-8")).get("version_files")
        except (OSError, ValueError, AttributeError) as e:
            raise Loi("không đọc được app-integrity.json (%s)" % type(e).__name__)
        if not isinstance(tep, list) or not tep or not all(isinstance(t, str) and t for t in tep):
            raise Loi('app-integrity.json thiếu "version_files": ["đường/dẫn", ...]')
        the_co = git("tag", "--list", "v*").split()
        ds = [v for v in map(tach, the_co) if v]
        da_dung = [v for v in (tach(DUOI_THU.sub("", t)) for t in the_co) if v]
        if not ds:
            raise Loi("chưa có thẻ v<YY.M.DDNN> nào (thiếu git fetch --tags?)")
        cu = max(ds)
        the = "v" + ghep(cu)
        if subprocess.run(["git", "merge-base", "--is-ancestor", the, "HEAD"], capture_output=True).returncode:
            raise Loi("thẻ %s không nằm trên nhánh này: tách nhánh từ nhánh mặc định mới nhất" % the)
        env = os.environ.get("NPB_HOM_NAY")
        nay = dt.date.fromisoformat(env) if env else dt.datetime.now(dt.timezone(dt.timedelta(hours=7))).date()
        cho = dang_cho(the, nap_phan_loai())
        if not cho and not a.bat_buoc:
            print("Không có thay đổi người dùng thấy kể từ %s: không nâng." % the)
            return 3
        moi = ban_ke(da_dung, nay)
        sua = tinh_sua(goc, tep, cu, moi)
        cl = goc / "CHANGELOG.md"
        if cl.is_file():
            s = sua_nhat_ky(cl.read_bytes().decode("utf-8"), moi, nay)
            if s is not None:
                sua[cl] = s
        print("%s -> %s (%d thay đổi người dùng thấy)" % (ghep(cu), ghep(moi), len(cho)))
        for d in cho[:20]:
            print("  - " + d[:140])
        for p in sua:
            print("  tệp: %s" % p.relative_to(goc))
        if cl not in sua:
            print("LƯU Ý: CHANGELOG.md không có mục `%s`, tự viết mục bản kế." % MUC_CHO)
        for d in so_build_la(goc, sua, moi):
            print("LƯU Ý: số build không theo ngày, tự nâng tay - %s" % d)
        if a.ghi:
            ghi_het(sua)
            print("Đã sửa. Cập nhật tệp khoá nếu repo cần, chạy cổng kiểm, rồi mở PR `chore(release): nâng phiên bản %s`." % ghep(moi))
        return 0
    except (Loi, ValueError) as e:
        print("LỖI: %s" % e, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
