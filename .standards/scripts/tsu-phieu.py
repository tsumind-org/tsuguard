#!/usr/bin/env python3
"""tsu-phieu - sổ đăng ký mã phiếu toàn hệ TsuMIND (ADR-0017, NAMING_CONVENTION.md mục 19).

Mã phiếu: `<LOAI>-<NNNN>` (vd. `HD-0042`), số tuần tự TOÀN HỆ theo từng LOAI, không reset theo ngày/repo. Phiếu con gửi
từng repo: `<LOAI>-<NNNN>.<repo>`. Tệp: `logs/handover/YYYYMMDD_<MÃ>_<chu-de>.md`. Phiên không có sổ (máy khác, đám mây):
mã tạm `<LOAI>-T<4 ký tự Crockford base32>`, đổi sang số chính bằng `chinh-thuc` khi về máy agent.

Mỗi máy một dãy số riêng (XD-0100): số chia 4 dư 1 = vp, 2 = dell, 3 = lm. Hai máy cấp cùng lúc không trùng. Nhãn máy:
`git config --global tsumind.may <nhãn>` (ADR-0055).

Cấp mã luôn `git fetch` mọi repo của máy trước (ADR-0055, HD-0263). Repo nhận không fetch được: `moi` cấp mã tạm, lệnh khác dừng (mã 2).

Lệnh:
  moi <LOAI> <chu-de> [--repo DIR|TÊN] [--con repo1,repo2] [--tao] [--mau TỆP] [--xem-truoc]
                               cấp số dưới khoá flock, đối chiếu ~/projects + AKB; --tao ghi tệp phiếu (mẫu nếu có);
                               --repo nhận thư mục work tree git HOẶC tên repo (tra theo `origin` trong ~/projects, kể cả
                               thư mục máy còn tên cũ); --xem-truoc in mã kế + đường dẫn, KHÔNG ghi sổ (phiếu LO-0001)
  tam <LOAI>                   in mã tạm (không cần sổ)
  chinh-thuc <tệp> [--loai L]  cấp số chính cho phiếu mã tạm/khuôn cũ: đổi tên tệp, sửa dòng "Mã phiếu", ghi bí danh
  bi-danh <mã-cũ> --repo DIR [--sua TỆP] [--loai L]
                               cấp mã mới cho phiếu cũ trùng mã (khuôn cũ vd. LO1), ghi bí danh; --sua ghi mã mới đầu phiếu
  tra <mã>                     tìm mã trong sổ (cấp/bí danh/đã dọn - kèm lệnh `git show` đọc lại)
  kiem [--root DIR]            CỔNG 5k: khuôn tên phiếu mới, mã đầu phiếu = tên tệp, không trùng, chủ đề an toàn
  don --kiem|--xoa [--root DIR] [--ngay 30]
                               liệt kê (--kiem) / xoá khỏi cây (--xoa) phiếu ĐÓNG cũ không còn được tham chiếu
  prj                          mã dự án PRJ-NNNN kế tiếp (đọc .tsu/project.json mọi repo + bản đồ máy), không ghi gì
  adr-so [--root DIR]          số ADR kế tiếp, tính trên MỌI nhánh local + remote (tránh hai nhánh cùng số)
  ra [--goc DIR]               rà toàn ~/projects: mã ngắn cũ trùng chủ đề, phiếu khuôn mới trùng

Môi trường (cho test/máy khác): TSU_SO_PHIEU (đường dẫn sổ), TSU_PHIEU_QUET (các gốc đối chiếu, cách bằng ':'),
TSU_PHIEU_MAY (nhãn máy, rỗng = không nhãn), TSU_PROJECTS_MAP (bản đồ dự án).
Mã thoát: 0 đạt, 1 TRƯỢT/lỗi dùng, 2 không kiểm được, 3 chỉ có LƯU Ý (kiem).
"""
from __future__ import annotations

import argparse
import collections
import concurrent.futures
import datetime as dt
import fcntl
import os
import re
import secrets
import socket
import subprocess
import sys
import time
from pathlib import Path

LOAI = {
    "BG": "bàn giao giữa các phiên của cùng repo (thay khuôn cũ YYYYMMDD-NN)",
    "DP": "điều phối: giao việc/quy ước mới cho nhiều repo (phiếu cha + phiếu con)",
    "HD": "đổi hợp đồng dùng chung (AGENT_PROTOCOL 7.2)",
    "KN": "kinh nghiệm dùng lại được (AGENT_PROTOCOL 7.2)",
    "LO": "lỗi phát hiện ở repo khác (AGENT_PROTOCOL 7.2)",
    "NM": "PR/deploy/push từ tài khoản ngoài máy (AGENT_PROTOCOL 6.3.1 điểm 5)",
    "RS": "rà soát: bảo mật, đăng nhập, tin cậy phân phối",
    "WEB": "website sản phẩm ⇒ website chính (AGENT_PROTOCOL 7.2)",
    "XD": "xung đột giữa phiên/repo (AGENT_PROTOCOL 7.2)",
    "XK": "xoay khoá/bí mật (SECURITY_BASELINE 12.3)",
}
HIEU_LUC = "20261204"  # phiếu đặt ngày >= ngày này PHẢI theo khuôn mới
CROCKFORD = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"
REPO_RE = r"[a-z0-9]+(?:-[a-z0-9]+)*"
MA_RE = re.compile(rf"^(?P<loai>[A-Z]{{2,4}})-(?P<so>\d{{4,}}|T[{CROCKFORD}]{{4}})(?:\.(?P<con>{REPO_RE}))?$")
TEN_MOI_RE = re.compile(r"^(?P<ngay>\d{8})_(?P<ma>[A-Z]{2,4}-(?:\d{4,}|T[0-9A-Z]{4})(?:\.[a-z0-9-]+)?)_(?P<chude>[^/]+)\.md$")
TEN_CU_RE = re.compile(r"^(?P<ngay>\d{8})-(?P<ma>[A-Za-z0-9]+?)(?:[_-](?P<chude>.*))?\.md$")
DONG_MA_RE = re.compile(r"^\s*[-*]?\s*\*\*Mã phiếu\*\*\s*:\s*`?(?P<ma>[^`\s(]+)`?", re.M)
DONG_TT_RE = re.compile(r"\*\*Trạng thái\*\*\s*:\s*(?P<tt>[^\n]+)")
CHU_DE_RE = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
TU_CAM = re.compile(
    r"(?:^|-)(token|secret|secrets|password|passwd|pass|apikey|api-key|private-key|privkey|mat-khau|credential|credentials"
    r"|cookie|session-key|seed|mnemonic)(?:-|$)"
)
DONG = ("HOÀN THÀNH", "ĐÃ XỬ LÝ", "ĐÓNG", "KHÔNG LÀM", "XONG")
MO = ("MỞ", "ĐANG XỬ LÝ")
BO_QUA_DIR = {".git", "node_modules", "target", ".venv", "dist", "build", ".standards", "__pycache__"}


def loi(msg: str, rc: int = 1) -> "NoReturn":  # noqa: F821
    print(f"LỖI: {msg}", file=sys.stderr)
    sys.exit(rc)


def so_path() -> Path:
    return Path(os.environ.get("TSU_SO_PHIEU") or Path.home() / ".local/share/tsumind/so-phieu.tsv")


def goc_quet() -> list[Path]:
    v = os.environ.get("TSU_PHIEU_QUET")
    if v is not None:
        return [Path(x) for x in v.split(":") if x]
    return [Path.home() / "projects", Path.home() / "agent-kb"]


# ---------------------------------------------------------------- an toàn tên

def kiem_chu_de(cd: str) -> list[str]:
    """Trả về danh sách lý do chủ đề KHÔNG an toàn (rỗng = đạt). Repo public ⇒ tên phiếu là thông tin công khai."""
    ly_do = []
    if not CHU_DE_RE.match(cd):
        ly_do.append("chủ đề chỉ được [a-z0-9] nối bằng '-' (không dấu, không hoa, không '/', '..', ký tự điều khiển)")
    if len(cd) > 60:
        ly_do.append(f"chủ đề dài {len(cd)} > 60 ký tự")
    m = TU_CAM.search(cd)
    if m:
        ly_do.append(f"chủ đề nhắc tên loại bí mật '{m.group(1)}' - ghi nền tảng/việc, không ghi tên bí mật")
    for phan in cd.split("-"):
        if len(phan) >= 20 or (len(phan) >= 12 and re.fullmatch(r"[0-9a-f]+", phan) and re.search(r"\d", phan)):
            ly_do.append(f"phần '{phan[:6]}…' giống chuỗi ngẫu nhiên/khoá - không đưa giá trị vào tên")
            break
    if re.search(r"(?:^|-)\d{1,3}-\d{1,3}-\d{1,3}-\d{1,3}(?:-|$)", cd):
        ly_do.append("chủ đề giống địa chỉ IP")
    host = socket.gethostname().split(".")[0].lower()
    if len(host) >= 4 and "tsumind" not in host and host in cd:
        ly_do.append("chủ đề chứa tên máy")
    return ly_do


def kiem_ma(ma: str) -> re.Match:
    m = MA_RE.match(ma)
    if not m:
        loi(f"mã '{ma}' sai khuôn <LOAI>-<NNNN>[.<repo>] hoặc <LOAI>-T<XXXX>")
    if m.group("loai") not in LOAI:
        loi(f"LOAI '{m.group('loai')}' chưa đăng ký; dùng: {', '.join(sorted(LOAI))}")
    return m


def sach_tsv(*vals: str) -> list[str]:
    out = []
    for v in vals:
        v = str(v)
        if any(c in v for c in "\t\r\n") or any(ord(c) < 32 for c in v):
            loi("trường sổ chứa tab/xuống dòng/ký tự điều khiển")
        out.append(v)
    return out


# ---------------------------------------------------------------- sổ + khoá

class So:
    """Sổ TSV: kieu  ma  ngay  repo  duong_dan  chu_de  sha  ghi_chu. Mọi thao tác ghi nằm trong khoá flock."""

    COT = ["kieu", "ma", "ngay", "repo", "duong_dan", "chu_de", "sha", "ghi_chu"]

    def __init__(self) -> None:
        self.p = so_path()

    def __enter__(self) -> "So":
        self.p.parent.mkdir(parents=True, exist_ok=True)
        fd = os.open(str(self.p) + ".lock", os.O_RDWR | os.O_CREAT, 0o600)
        self.lock = os.fdopen(fd, "r+")
        fcntl.flock(self.lock, fcntl.LOCK_EX)
        if not self.p.exists():
            self.p.write_text("\t".join(self.COT) + "\n", encoding="utf-8")
            os.chmod(self.p, 0o600)
        return self

    def __exit__(self, *a) -> None:
        fcntl.flock(self.lock, fcntl.LOCK_UN)
        self.lock.close()

    def dong(self) -> list[dict]:
        rows = []
        if not self.p.exists():
            return rows
        for ln in self.p.read_text(encoding="utf-8").splitlines()[1:]:
            parts = ln.split("\t")
            if len(parts) >= 2:
                rows.append(dict(zip(self.COT, parts + [""] * (len(self.COT) - len(parts)))))
        return rows

    def ghi(self, **kw: str) -> None:
        vals = sach_tsv(*(kw.get(c, "") for c in self.COT))
        with open(self.p, "a", encoding="utf-8") as f:
            f.write("\t".join(vals) + "\n")
            f.flush()
            os.fsync(f.fileno())


def so_lon_nhat_quet(loai: str) -> int:
    """Số lớn nhất của LOAI thấy được trên đĩa: tên tệp ở mọi logs/handover + nhắc trong AKB."""
    rx = re.compile(rf"(?<![A-Za-z0-9]){re.escape(loai)}-(\d{{4,}})(?![0-9])")
    best = 0
    for goc in goc_quet():
        if not goc.is_dir():
            continue
        akb = goc.name == "agent-kb"
        for d, dirs, files in os.walk(goc):
            dirs[:] = [x for x in dirs if x not in BO_QUA_DIR]
            in_ho = "/logs/handover/" in d.replace(os.sep, "/") + "/"
            for fn in files:
                if not fn.endswith(".md"):
                    continue
                if in_ho:
                    for m in rx.finditer(fn):
                        best = max(best, int(m.group(1)))
                if akb:
                    try:
                        txt = Path(d, fn).read_text(encoding="utf-8", errors="replace")
                    except OSError:
                        continue
                    for m in rx.finditer(txt):
                        best = max(best, int(m.group(1)))
    return best


def so_lon_nhat_git(root: Path, loai: str) -> int:
    """LO-0019: tệp phiếu chỉ nằm ở nhánh khác (chưa có trong cây làm việc) - quét tên tệp `logs/handover` trên MỌI ref của repo nhận."""
    rx = re.compile(rf"(?<![A-Za-z0-9]){re.escape(loai)}-(\d{{4,}})(?![0-9])")
    out = git(root, "log", "--all", "--format=", "--name-only", "--", "logs/handover")
    return max((int(m.group(1)) for d in out.splitlines() for m in rx.finditer(os.path.basename(d))), default=0)


def cac_repo_may() -> list[Path]:
    """Mọi work tree git thấy được dưới các gốc quét (sâu 3 tầng)."""
    ra: dict[Path, None] = {}
    for g in goc_quet():
        if g.is_dir():
            for d in [g, *sorted(g.glob("*")), *sorted(g.glob("*/*")), *sorted(g.glob("*/*/*"))]:
                if (d / ".git").exists():
                    ra[d.resolve()] = None
    return list(ra)


def lay_moi(root: Path) -> bool:
    """`git fetch` ngay trước khi cấp mã (HD-0263): chỉ cập nhật ref theo dõi. Repo không có origin ⇒ không có gì để lấy."""
    if not git(root, "remote", "get-url", "origin").strip():
        return True
    env = {**os.environ, "GIT_TERMINAL_PROMPT": "0",
           "GIT_SSH_COMMAND": os.environ.get("GIT_SSH_COMMAND", "ssh -o BatchMode=yes -o ConnectTimeout=5")}
    for lan in (1, 2):  # phiên khác cùng máy có thể đang fetch kho này (`cannot lock ref`): thử lại một lần
        try:
            r = subprocess.run(["git", "-C", str(root), "fetch", "--quiet", "origin"], capture_output=True, stdin=subprocess.DEVNULL,
                               env={**env, "LC_ALL": "C"}, timeout=20)
        except (subprocess.TimeoutExpired, OSError):
            return False
        if r.returncode == 0:
            return True
        if lan == 2 or b"lock" not in r.stderr:
            return False
        time.sleep(1)
    return False


def kho_git(r: Path) -> str:
    """Thư mục .git chung: worktree và bản clone chính là MỘT kho, fetch song song sẽ tranh khoá ref của nhau."""
    d = git(r, "rev-parse", "--git-common-dir").strip()
    return str((r / d).resolve()) if d else str(r)


def so_tren_github(root: Path, loai: str) -> tuple[int, bool]:
    """(số lớn nhất của LOAI trên mọi ref của MỌI repo ở máy sau khi fetch, repo nhận đã fetch được chưa). Mã duy nhất toàn hệ nên phiếu
    máy khác đẩy ở repo khác cũng phải thấy. Repo khác không fetch được thì chỉ cảnh báo."""
    root = root.resolve()
    theo_kho: dict[str, Path] = {}
    for r in [root, *cac_repo_may()]:
        theo_kho.setdefault(kho_git(r), r)
    ds = list(theo_kho.values())
    with concurrent.futures.ThreadPoolExecutor(8) as nhom:
        kq = list(nhom.map(lambda r: (lay_moi(r), so_lon_nhat_git(r, loai)), ds))
    dat = {r: ok for r, (ok, _) in zip(ds, kq)}
    so = max(n for _, n in kq)
    hong = [ten_repo(r) for r, ok in dat.items() if not ok and r != root]
    if hong and dat[root]:
        print(f"LƯU Ý: chưa lấy được bản mới của {len(hong)} repo khác ({', '.join(hong[:5])}{', ...' if len(hong) > 5 else ''})"
              " - mã máy khác vừa cấp ở đó có thể chưa thấy.", file=sys.stderr)
    return so, dat[root]


def so_hoac_dung(root: Path, loai: str) -> int:
    so, moi = so_tren_github(root, loai)
    if not moi:
        loi(f"không lấy được bản mới của {ten_repo(root)} từ GitHub nên không cấp mã chính thức - thử lại khi có mạng", 2)
    return so


DU_MAY = {"vp": 1, "dell": 2, "lm": 3}  # số dư khi chia 4; dư 0 để dành cho máy thứ tư. MUST NOT đổi số của máy đã có
MAY_THEO_TEN = {"tsumind-dev": "vp"}  # giữ khớp agent-hooks/kiem-mot-may.py


def nhan_may() -> str:
    v = os.environ.get("TSU_PHIEU_MAY")
    if v is None:
        v = subprocess.run(["git", "config", "--global", "--get", "tsumind.may"], capture_output=True, text=True).stdout
        v = v.strip() or MAY_THEO_TEN.get(socket.gethostname().split(".")[0].lower(), "")
    return v.strip().lower()


def so_ke(best: int) -> int:
    """Số kế tiếp thuộc dãy của máy này (XD-0100)."""
    may = nhan_may()
    n = best + 1
    if may not in DU_MAY:
        print("LƯU Ý: máy chưa khai nhãn nên số có thể trùng máy khác - chạy `git config --global tsumind.may dell|lm|vp`.", file=sys.stderr)
        return n
    return n + (DU_MAY[may] - n) % 4


def cap_so(so: So, loai: str, root: Path | None = None, best: int = 0) -> str:
    best = max(best, so_lon_nhat_git(root, loai) if root else 0)
    for r in so.dong():
        m = MA_RE.match(r["ma"]) if r["kieu"] in ("cap", "bidanh") else None
        if m and m.group("loai") == loai and m.group("so").isdigit():
            best = max(best, int(m.group("so")))
    best = max(best, so_lon_nhat_quet(loai))
    return f"{loai}-{so_ke(best):04d}"


def ma_tam(loai: str) -> str:
    return f"{loai}-T" + "".join(secrets.choice(CROCKFORD) for _ in range(4))


# ---------------------------------------------------------------- git + repo

def git(root: Path, *a: str, check: bool = False) -> str:
    r = subprocess.run(["git", "-C", str(root), *a], capture_output=True, text=True)
    if check and r.returncode != 0:
        loi(f"git {' '.join(a)}: {r.stderr.strip()}")
    return r.stdout


def ten_repo(root: Path) -> str:
    url = git(root, "remote", "get-url", "origin").strip()
    ten = re.sub(r"\.git$", "", url.rstrip("/").split("/")[-1]) if url else root.resolve().name
    ten = ten.lower()
    return ten if re.fullmatch(REPO_RE, ten) else re.sub(r"[^a-z0-9]+", "-", ten).strip("-")


def goc_repo(p: str | None) -> Path:
    base = Path(p or ".").resolve()
    top = git(base, "rev-parse", "--show-toplevel").strip()
    return Path(top) if top else base


def goc_repo_nhan(p: str | None) -> Path:
    """Gốc work tree của repo NHẬN phiếu (phiếu LO-0001). Nhận thư mục hoặc tên repo; không bao giờ trả thư mục ngoài git."""
    if p is None or os.sep in p or p.startswith((".", "~")) or Path(p).exists():
        base = Path(p or ".").expanduser().resolve()
        top = git(base, "rev-parse", "--show-toplevel").strip() if base.is_dir() else ""
        if not top:
            loi(f"'{p or '.'}' không nằm trong work tree git - truyền thư mục repo nhận hoặc tên repo")
        return Path(top)
    ten = p.lower()
    if not re.fullmatch(REPO_RE, ten):
        loi(f"tên repo '{p}' sai khuôn [a-z0-9-]")
    thay = []
    for g in goc_quet():
        if not g.is_dir():
            continue
        for d in sorted(g.glob("*")) + sorted(g.glob("*/*")) + sorted(g.glob("*/*/*")):
            if (d / ".git").exists() and ten_repo(d) == ten:
                thay.append(d.resolve())
    thay = list(dict.fromkeys(thay))
    if len(thay) != 1:
        loi(f"không xác định được repo '{ten}' theo origin ({len(thay)} kết quả: {', '.join(map(str, thay)) or 'không có'}) - truyền thư mục")
    return thay[0]


def thu_muc_phieu(root: Path) -> Path:
    return root / "logs" / "handover"


def cac_phieu(root: Path) -> list[Path]:
    h = thu_muc_phieu(root)
    if not h.is_dir():
        return []
    return sorted(f for f in h.rglob("*.md") if f.name.upper() != "README.MD")


def trang_thai(txt: str) -> str:
    m = DONG_TT_RE.search(txt)
    if not m:
        return ""
    tt = m.group("tt").replace("*", "").replace("`", "").strip().upper()
    if "|" in tt:  # còn nguyên dòng mẫu "MỞ | ĐANG XỬ LÝ | ..." ⇒ không xác định
        return ""
    dau = tt[:25]
    if any(x in dau for x in MO):
        return "MO"
    if "PHẦN" in dau or "CHỜ" in dau or "CHƯA" in tt[:40]:  # "ĐÓNG phần...", "ĐÃ XỬ LÝ (chờ ...)", "XONG, CHƯA PHÁT HÀNH" ⇒ chưa đóng hẳn
        return ""
    if any(x in dau for x in DONG):
        return "DONG"
    if any(x in dau for x in MO):
        return "MO"
    return ""


# ---------------------------------------------------------------- lệnh

def lenh_moi(a: argparse.Namespace) -> int:
    loai = a.loai.upper()
    if loai not in LOAI:
        loi(f"LOAI '{loai}' chưa đăng ký; dùng: {', '.join(sorted(LOAI))}")
    ly_do = kiem_chu_de(a.chu_de)
    if ly_do:
        loi("; ".join(ly_do))
    root = goc_repo_nhan(a.repo)
    con = [c.strip() for c in (a.con or "").split(",") if c.strip()]
    for c in con:
        if not re.fullmatch(REPO_RE, c):
            loi(f"tên repo phiếu con '{c}' sai khuôn [a-z0-9-]")
    ngay = dt.date.today().strftime("%Y%m%d")
    xa, moi = so_tren_github(root, loai)
    if not moi:
        print(f"LƯU Ý: không lấy được bản mới của {ten_repo(root)} từ GitHub.", file=sys.stderr)
    if a.xem_truoc:
        with So() as so:
            ma = cap_so(so, loai, root, xa)
        print(ma)
        print(f"{root}/logs/handover/{ngay}_{ma}_{a.chu_de}.md")
        print("XEM TRƯỚC - chưa ghi sổ; " + ("mã có thể đổi nếu phiên khác cấp trước." if moi else "chạy thật lúc này sẽ nhận MÃ TẠM."),
              file=sys.stderr)
        return 0
    with So() as so:
        ma = cap_so(so, loai, root, xa) if moi else ma_tam(loai)
        ten = f"{ngay}_{ma}_{a.chu_de}.md"
        so.ghi(kieu="cap", ma=ma, ngay=dt.date.today().isoformat(), repo=ten_repo(root),
               duong_dan=f"logs/handover/{ten}", chu_de=a.chu_de)
        for c in con:
            so.ghi(kieu="cap", ma=f"{ma}.{c}", ngay=dt.date.today().isoformat(), repo=c,
                   duong_dan=f"logs/handover/{ngay}_{ma}.{c}_{a.chu_de}.md", chu_de=a.chu_de, ghi_chu=f"con của {ma}")
    print(ma)
    # In đường dẫn tuyệt đối (như --xem-truoc): bên gọi chạy ở repo khác không ghi nhầm vào thư mục hiện tại (HD-0090).
    print(thu_muc_phieu(root) / ten)
    for c in con:
        print(f"{c}: logs/handover/{ngay}_{ma}.{c}_{a.chu_de}.md")
    if not a.tao:
        print(f"LƯU Ý: đã GHI SỔ {ma} nhưng chưa tạo tệp - tạo đúng tên trên ở {thu_muc_phieu(root)} (lần sau dùng --tao,"
              " hoặc --xem-truoc để chỉ xem).", file=sys.stderr)
    if a.tao:
        dich = thu_muc_phieu(root) / ten
        dich.parent.mkdir(parents=True, exist_ok=True)
        if dich.exists():
            loi(f"đã có {dich}")
        mau = Path(a.mau) if a.mau else None
        noi_dung = mau.read_text(encoding="utf-8") if mau and mau.is_file() else f"# PHIẾU {ma} - {a.chu_de}\n\n- **Mã phiếu**: {ma}\n- **Trạng thái**: MỞ\n"
        noi_dung = dat_dong_ma(noi_dung, ma)
        dich.write_text(noi_dung, encoding="utf-8")
        print(f"đã tạo {dich}")
    if not moi:
        print(f"MÃ TẠM {ma}: có mạng thì chạy `tsu-phieu chinh-thuc <tệp>` để nhận số chính.", file=sys.stderr)
    print("ĐẨY NGAY phiếu này lên GitHub (nhánh riêng, chỉ gồm tệp phiếu) để máy khác không cấp trùng mã (ADR-0055).", file=sys.stderr)
    return 0


def dat_dong_ma(txt: str, ma: str) -> str:
    if DONG_MA_RE.search(txt):  # thay CẢ dòng (dòng mẫu còn chú thích khuôn/hướng dẫn)
        return re.sub(r"(?m)^(\s*[-*]?\s*\*\*Mã phiếu\*\*\s*:).*$", lambda m: f"{m.group(1)} {ma}", txt, count=1)
    lines = txt.splitlines(keepends=True)
    i = 1 if lines and lines[0].startswith("#") else 0
    lines.insert(i, f"\n- **Mã phiếu**: {ma}\n")
    return "".join(lines)


def lenh_tam(a: argparse.Namespace) -> int:
    loai = a.loai.upper()
    if loai not in LOAI:
        loi(f"LOAI '{loai}' chưa đăng ký; dùng: {', '.join(sorted(LOAI))}")
    print(ma_tam(loai))
    return 0


def doi_ten(root: Path, cu: Path, moi: Path) -> None:
    tracked = git(root, "ls-files", "--error-unmatch", str(cu.relative_to(root))).strip()
    if tracked:
        git(root, "mv", str(cu.relative_to(root)), str(moi.relative_to(root)), check=True)
    else:
        cu.rename(moi)


def ma_ho_hang(so: So, cu_ma: str) -> str:
    """Mã tạm cấp cho phiếu cha và phiếu con (`HD-T36Q6`, `HD-T36Q6.repo`): bên nào đổi sau thì dùng lại số bên đổi trước đã nhận."""
    goc = cu_ma.split(".", 1)[0]
    if not re.fullmatch(rf"[A-Z]{{2,4}}-T[{CROCKFORD}]{{4}}", goc):
        return ""
    for r in so.dong():
        if r["kieu"] == "bidanh" and r["ghi_chu"].startswith("thay ") and r["ghi_chu"][5:].split(".", 1)[0] == goc and r["ghi_chu"][5:] != cu_ma:
            return r["ma"].split(".", 1)[0]
    return ""


def lenh_chinh_thuc(a: argparse.Namespace) -> int:
    f = Path(a.tep).resolve()
    if not f.is_file():
        loi(f"không thấy {f}")
    root = goc_repo(str(f.parent))
    m = TEN_MOI_RE.match(f.name)
    if m:
        mm = MA_RE.match(m.group("ma"))
        if mm and mm.group("so").isdigit():
            print(f"{f.name} đã là mã chính thức - không đổi")
            return 0
        loai, cd, con, cu_ma = mm.group("loai"), m.group("chude"), mm.group("con"), m.group("ma")
    else:
        mc = TEN_CU_RE.match(f.name)
        if not mc:
            loi(f"{f.name} không theo khuôn nào đã biết; đổi tên tay theo YYYYMMDD_<LOAI>-<NNNN>_<chu-de>.md")
        cu_ma = mc.group("ma")
        loai = (a.loai or re.sub(r"\d.*$", "", cu_ma)).upper()
        cd = re.sub(r"[^a-z0-9]+", "-", (mc.group("chude") or "phieu").lower()).strip("-")[:60].strip("-") or "phieu"
        con = None
    if loai not in LOAI:
        loi(f"không suy được LOAI từ '{cu_ma}' - chỉ rõ --loai ({', '.join(sorted(LOAI))})")
    ly_do = kiem_chu_de(cd)
    if ly_do:
        loi(f"chủ đề '{cd}': " + "; ".join(ly_do))
    ngay = dt.date.today().strftime("%Y%m%d")
    xa = so_hoac_dung(root, loai)
    with So() as so:
        goc = ma_ho_hang(so, cu_ma) or cap_so(so, loai, root, xa)
        ma = goc + (f".{con}" if con else "")
        moi = f.with_name(f"{ngay}_{ma}_{cd}.md")
        so.ghi(kieu="cap", ma=ma, ngay=dt.date.today().isoformat(), repo=ten_repo(root),
               duong_dan=str(moi.relative_to(root)), chu_de=cd)
        so.ghi(kieu="bidanh", ma=ma, ngay=dt.date.today().isoformat(), repo=ten_repo(root),
               duong_dan=str(moi.relative_to(root)), ghi_chu=f"thay {cu_ma}")
    f.write_text(dat_dong_ma(f.read_text(encoding="utf-8"), ma), encoding="utf-8")
    doi_ten(root, f, moi)
    print(f"{cu_ma} ⇒ {ma}: {moi.relative_to(root)}")
    return 0


def bi_danh_trung(a: argparse.Namespace, root: Path, cu: str, loai: str) -> int:
    """LO-0019: mã khuôn mới bị trùng trong một repo ⇒ phiếu ĐẾN SAU (`--sua <tệp>`) nhận mã mới: đổi tên tệp, dòng **Mã phiếu**,
    thêm dòng ghi chú, ghi sổ `bidanh`. Phiếu đến trước (thường đã ĐÓNG, đã được tham chiếu) giữ mã."""
    if not a.sua:
        loi(f"mã khuôn mới trùng: chỉ rõ tệp phiếu ĐẾN SAU bằng --sua <tệp> (tệp đó đổi mã; phiếu đến trước giữ {cu})")
    f = Path(a.sua).resolve()
    if not f.is_file() or f"_{cu}_" not in f.name or f.parent != thu_muc_phieu(root).resolve():
        loi(f"--sua phải là tệp `*_{cu}_*.md` trong {thu_muc_phieu(root)}")
    if sum(1 for p in cac_phieu(root) if f"_{cu}_" in p.name) < 2:
        loi(f"{cu} không trùng trong {thu_muc_phieu(root)} - không cần đổi mã")
    xa = so_hoac_dung(root, loai)
    with So() as so:
        ma = cap_so(so, loai, root, xa)
        moi = f.with_name(f.name.replace(f"_{cu}_", f"_{ma}_", 1))
        so.ghi(kieu="bidanh", ma=ma, ngay=dt.date.today().isoformat(), repo=ten_repo(root),
               duong_dan=str(moi.relative_to(root.resolve())), ghi_chu=f"thay {cu} (trùng)")
    txt = dat_dong_ma(f.read_text(encoding="utf-8"), ma)
    lines = txt.splitlines(keepends=True)
    i = 1 if lines and lines[0].startswith("#") else 0
    lines.insert(i, f"\n> **Mã mới (ADR-0017, LO-0019)**: {ma} - thay mã trùng `{cu}`; gọi phiếu này bằng {ma}.\n")
    f.write_text("".join(lines), encoding="utf-8")
    doi_ten(root.resolve(), f, moi)
    print(f"{cu} ⇒ {ma}: {moi.name}")
    return 0


def lenh_bi_danh(a: argparse.Namespace) -> int:
    root = goc_repo(a.repo)
    cu = a.ma_cu
    m_moi = MA_RE.match(cu)
    if m_moi and m_moi.group("so").isdigit() and not m_moi.group("con"):
        return bi_danh_trung(a, root, cu, m_moi.group("loai"))
    if not re.fullmatch(r"[A-Za-z0-9]+(?:@\d{8})?", cu):
        loi("mã cũ phải dạng khuôn cũ, vd. LO1 hoặc LO1@20261203 (kèm ngày khi trùng)")
    loai = (a.loai or re.sub(r"\d.*$", "", cu)).upper()
    if loai not in LOAI:
        loi(f"không suy được LOAI từ '{cu}' - chỉ rõ --loai ({', '.join(sorted(LOAI))})")
    xa = so_hoac_dung(root, loai)
    with So() as so:
        for r in so.dong():
            if r["kieu"] == "bidanh" and r["ghi_chu"] == f"thay {cu}" and r["repo"] == ten_repo(root):
                print(f"{cu} đã có bí danh {r['ma']}")
                return 0
        ma = cap_so(so, loai, root, xa)
        so.ghi(kieu="bidanh", ma=ma, ngay=dt.date.today().isoformat(), repo=ten_repo(root),
               duong_dan=a.sua or "", ghi_chu=f"thay {cu}")
    if a.sua:
        f = Path(a.sua)
        txt = f.read_text(encoding="utf-8")
        lines = txt.splitlines(keepends=True)
        i = 1 if lines and lines[0].startswith("#") else 0
        lines.insert(i, f"\n> **Mã mới (ADR-0017)**: {ma} - thay mã cũ trùng `{cu}`; gọi phiếu này bằng {ma}.\n")
        f.write_text("".join(lines), encoding="utf-8")
    print(f"{cu} ⇒ {ma}")
    return 0


def lenh_tra(a: argparse.Namespace) -> int:
    q = a.ma
    p = so_path()
    if not p.exists():
        loi(f"chưa có sổ {p}", 2)
    with So() as so:
        rows = so.dong()
    hit = [r for r in rows if r["ma"] == q or r["ma"].startswith(q + ".") or r["ghi_chu"] == f"thay {q}"
           or (len(q) >= 6 and q in r["duong_dan"])]
    if not hit:
        print(f"không có '{q}' trong sổ")
        return 1
    for r in hit:
        extra = f"  ⇒ đọc lại: git -C <{r['repo']}> show {r['sha']}:{r['duong_dan']}" if r["kieu"] == "don" and r["sha"] else ""
        print(f"{r['kieu']:7} {r['ma']:22} {r['ngay']} {r['repo']} {r['duong_dan']} {r['ghi_chu']}{extra}")
    return 0


def lenh_kiem(a: argparse.Namespace) -> int:
    root = goc_repo(a.root)
    phieu = cac_phieu(root)
    truot: list[str] = []
    luu_y: list[str] = []
    ma_tep: dict[str, list[str]] = collections.defaultdict(list)
    cu_mo: dict[str, list[str]] = collections.defaultdict(list)
    repo = ten_repo(root)
    for f in phieu:
        rel = f.relative_to(root).as_posix()
        if any(ord(c) < 32 for c in f.name) or ".." in f.name:
            truot.append(f"{rel}: tên tệp có ký tự điều khiển hoặc '..'")
            continue
        m = TEN_MOI_RE.match(f.name)
        mc = None if m else TEN_CU_RE.match(f.name)
        ngay = (m or mc).group("ngay") if (m or mc) else ""
        if m:
            ma = m.group("ma")
            mm = MA_RE.match(ma)
            if not mm:
                truot.append(f"{rel}: mã '{ma}' sai khuôn <LOAI>-<NNNN>[.<repo>]")
                continue
            if mm.group("loai") not in LOAI:
                truot.append(f"{rel}: LOAI '{mm.group('loai')}' chưa đăng ký (ADR-0017): {', '.join(sorted(LOAI))}")
            if mm.group("so").startswith("T"):
                luu_y.append(f"{rel}: mã tạm {ma} - chạy `tsu-phieu chinh-thuc {rel}` trên máy agent để cấp số chính")
            con = mm.group("con")
            # Repo `<org>/.github` có tên bắt đầu bằng dấu chấm nên hậu tố phiếu là `dotgithub` (KN-0015).
            if con and con != repo and not (con == "dotgithub" and repo in (".github", "github")):
                luu_y.append(f"{rel}: phiếu con '.{con}' nằm ở repo '{repo}' - kiểm lại repo nhận")
            for ld in kiem_chu_de(m.group("chude")):
                truot.append(f"{rel}: {ld}")
            ma_tep[ma].append(rel)
            try:
                txt = f.read_text(encoding="utf-8", errors="replace")
            except OSError:
                txt = ""
            dm = DONG_MA_RE.search(txt)
            if not dm:
                truot.append(f"{rel}: thiếu dòng '- **Mã phiếu**: {ma}' đầu phiếu")
            elif dm.group("ma").strip("`") != ma:
                truot.append(f"{rel}: dòng Mã phiếu ghi '{dm.group('ma')}' khác tên tệp '{ma}'")
        elif ngay and ngay >= HIEU_LUC:
            truot.append(f"{rel}: phiếu từ {HIEU_LUC} phải theo khuôn YYYYMMDD_<LOAI>-<NNNN>_<chu-de>.md - chạy `tsu-phieu chinh-thuc {rel}`")
        elif mc:
            code = mc.group("ma")
            if not code.isdigit():
                try:
                    tt = trang_thai(f.read_text(encoding="utf-8", errors="replace"))
                except OSError:
                    tt = ""
                if tt == "MO":
                    cu_mo[code].append(rel)
        else:
            luu_y.append(f"{rel}: tên phiếu không theo khuôn nào (cũ hoặc mới)")
    for ma, ds in ma_tep.items():
        if len(ds) > 1:
            truot.append(f"mã {ma} dùng cho {len(ds)} tệp: {', '.join(ds)}")
    for code, ds in cu_mo.items():
        if len(ds) > 1:
            luu_y.append(f"phiếu cũ còn MỞ trùng mã {code}: {', '.join(ds)} - cấp mã mới: `tsu-phieu bi-danh {code}@<ngày> --repo . --sua <tệp>`")
    # Phase trùng id trong PLAN (LƯU Ý - NAMING_CONVENTION 19.3)
    plan = root / "docs" / "PLAN.md"
    if plan.is_file():
        ids = re.findall(r"^##+ Phase (\S+) ", plan.read_text(encoding="utf-8", errors="replace"), re.M)
        dup = sorted(k for k, v in collections.Counter(ids).items() if v > 1)
        if dup:
            luu_y.append(f"docs/PLAN.md: id Phase trùng {', '.join(dup)} - mỗi Phase một id duy nhất trong repo")
    # ADR trùng số trong cây
    adr = root / "docs" / "adr"
    if adr.is_dir():
        nums = collections.Counter(m.group(1) for f in adr.glob("*.md") if (m := re.match(r"(\d{4})-", f.name)))
        for n, c in nums.items():
            if c > 1:
                truot.append(f"docs/adr: số ADR {n} dùng cho {c} tệp - đánh lại số (`tsu-phieu adr-so`)")
    # tên nhánh của PR trong CI (LƯU Ý)
    nhanh = os.environ.get("GITHUB_HEAD_REF", "")
    if nhanh and not re.fullmatch(r"(feat|fix|docs|chore|refactor|test|ci|release|perf|sec)/[a-z0-9][a-z0-9.-]*", nhanh) \
            and not nhanh.startswith("dependabot/"):
        luu_y.append(f"nhánh '{nhanh}' lệch khuôn <loại>/<mô-tả> (NAMING_CONVENTION 10.2, 19.1)")
    for x in truot:
        print(f"TRƯỢT: {x}")
    for x in luu_y:
        print(f"LƯU Ý: {x}")
    so_moi = sum(len(v) for v in ma_tep.values())
    if truot:
        return 1
    if luu_y:
        return 3
    print(f"ĐẠT: {len(phieu)} phiếu ({so_moi} khuôn mới), không trùng mã, chủ đề an toàn")
    return 0


def tham_chieu_hien_hanh(root: Path, phieu: list[Path]) -> str:
    """Văn bản 'đang sống': phiếu MỞ, 60 dòng đầu STATE, các Phase PLAN còn mục chưa xong."""
    parts = []
    st = root / "logs" / "STATE.md"
    if st.is_file():
        parts.append("\n".join(st.read_text(encoding="utf-8", errors="replace").splitlines()[:60]))
    plan = root / "docs" / "PLAN.md"
    if plan.is_file():
        for sec in re.split(r"(?m)^(?=##+ Phase )", plan.read_text(encoding="utf-8", errors="replace")):
            if "- [ ]" in sec:
                parts.append(sec)
    for f in phieu:
        try:
            t = f.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        if trang_thai(t) != "DONG":
            parts.append(t)
    return "\n".join(parts)


def lenh_don(a: argparse.Namespace) -> int:
    root = goc_repo(a.root)
    phieu = cac_phieu(root)
    song = tham_chieu_hien_hanh(root, phieu)
    han = dt.datetime.now().timestamp() - a.ngay * 86400
    chon = []
    for f in phieu:
        rel = f.relative_to(root).as_posix()
        try:
            t = f.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        if trang_thai(t) != "DONG":
            continue
        ct = git(root, "log", "-1", "--format=%ct", "--", rel).strip()
        if not ct or int(ct) > han:
            continue
        m = TEN_MOI_RE.match(f.name) or TEN_CU_RE.match(f.name)
        # khuôn cũ: mã ngắn ("01", "LO1") chỉ có nghĩa khi kèm ngày ⇒ ghi "<ngày>-<mã>"
        ma = (m.group("ma") if TEN_MOI_RE.match(f.name) else f"{m.group('ngay')}-{m.group('ma')}") if m else f.stem
        stem = f.stem
        # tham chiếu bằng tên tệp, hoặc bằng mã đứng riêng (mã cũ ngắn như "LO1" chỉ tính khi đi kèm ngày)
        keys = [stem, f.name, ma]  # ma đã là "<ngày>-<mã>" với khuôn cũ
        if any(k in song for k in keys):
            continue
        sha = git(root, "log", "-1", "--format=%H", "--", rel).strip()
        chon.append((rel, ma, sha))
    if not chon:
        print("không có phiếu nào đủ điều kiện dọn")
        return 0
    for rel, ma, sha in chon:
        print(f"{'XOÁ' if a.xoa else 'SẼ XOÁ'}: {rel}  (sha {sha[:12]})")
    print(f"{len(chon)} phiếu ĐÓNG > {a.ngay} ngày, không còn được tham chiếu")
    if not a.xoa:
        print("Chạy thử - chưa xoá gì. Xoá thật: tsu-phieu don --xoa")
        return 0
    if git(root, "status", "--porcelain", "--", "logs/handover").strip():
        loi("logs/handover có thay đổi chưa commit - commit trước rồi dọn", 2)
    repo = ten_repo(root)
    idx = thu_muc_phieu(root) / "DA-DON.tsv"
    moi = not idx.exists()
    with open(idx, "a", encoding="utf-8") as fo, So() as so:
        if moi:
            fo.write("ma\tduong_dan\tsha\tngay_don\n")
        for rel, ma, sha in chon:
            fo.write("\t".join(sach_tsv(ma, rel, sha, dt.date.today().isoformat())) + "\n")
            so.ghi(kieu="don", ma=ma, ngay=dt.date.today().isoformat(), repo=repo, duong_dan=rel, sha=sha)
    git(root, "rm", "-q", "--", *[r for r, _, _ in chon], check=True)
    git(root, "add", "--", idx.relative_to(root).as_posix(), check=True)
    print(f"đã git rm {len(chon)} phiếu; chỉ mục {idx.relative_to(root)} (đọc lại: git show <sha>:<đường dẫn>). Commit để hoàn tất.")
    return 0


def lenh_prj(a: argparse.Namespace) -> int:
    rx = re.compile(r"PRJ-(\d{4,})")
    ban_do = os.environ.get("TSU_PROJECTS_MAP") or Path.home() / ".local/share/tsumind/projects-map.tsv"
    best = 0
    for f in [Path(ban_do), *(r / ".tsu" / "project.json" for r in cac_repo_may())]:
        try:
            best = max([best, *(int(x) for x in rx.findall(f.read_text(encoding="utf-8")))])
        except OSError:
            continue
    print(f"PRJ-{so_ke(best):04d}")
    return 0


def lenh_adr_so(a: argparse.Namespace) -> int:
    root = goc_repo(a.root)
    if not lay_moi(root):
        print("LƯU Ý: không lấy được bản mới từ GitHub, số này có thể đã có ADR khác dùng.", file=sys.stderr)
    best = 0
    refs = [r for r in git(root, "for-each-ref", "--format=%(refname)", "refs/heads", "refs/remotes").split()
            if not r.endswith("/HEAD")]
    for ref in refs + ["HEAD"]:
        for p in git(root, "ls-tree", "--name-only", ref, "docs/adr/").split():
            m = re.match(r"docs/adr/(\d{4})-", p)
            if m:
                best = max(best, int(m.group(1)))
    adr = root / "docs" / "adr"
    if adr.is_dir():
        for f in adr.glob("*.md"):
            m = re.match(r"(\d{4})-", f.name)
            if m:
                best = max(best, int(m.group(1)))
    print(f"{best + 1:04d}")
    return 0


def lenh_ra(a: argparse.Namespace) -> int:
    goc = Path(a.goc or Path.home() / "projects")
    seen, rows = set(), []
    for h in goc.glob("**/logs/handover"):
        if any(x in BO_QUA_DIR for x in h.parts):
            continue
        rp = os.path.realpath(h)
        if rp in seen:
            continue
        seen.add(rp)
        for f in h.rglob("*.md"):
            if f.name.upper() != "README.MD":
                rows.append((h, f))
    moi = collections.defaultdict(list)
    cu = collections.defaultdict(set)
    for h, f in rows:
        m = TEN_MOI_RE.match(f.name)
        if m:
            moi[m.group("ma")].append(str(f))
            continue
        mc = TEN_CU_RE.match(f.name)
        if mc and not mc.group("ma").isdigit():
            w = [x for x in re.sub(r"[^a-z0-9]+", "-", (mc.group("chude") or "").lower()).split("-")
                 if x and x not in ("repo", "phieu", "con", "gui", "tu", "den", "cho")]
            cu[mc.group("ma")].add(" ".join(w[:2]))
    print(f"{len(seen)} thư mục logs/handover, {len(rows)} tệp phiếu")
    print(f"khuôn mới: {sum(len(v) for v in moi.values())} tệp, mã trùng: "
          f"{sum(1 for v in moi.values() if len(v) > 1)}")
    dup = {k: v for k, v in cu.items() if len(v) > 1}
    print(f"khuôn cũ: {len(cu)} mã ngắn, {len(dup)} mã dùng cho > 1 chủ đề")
    for k in sorted(dup)[:40]:
        print(f"  {k}: {' | '.join(sorted(dup[k])[:4])}")
    return 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="tsu-phieu", description=__doc__.split("\n")[0])
    sp = ap.add_subparsers(dest="lenh", required=True)
    p = sp.add_parser("moi"); p.add_argument("loai"); p.add_argument("chu_de"); p.add_argument("--repo")
    p.add_argument("--con"); p.add_argument("--tao", action="store_true"); p.add_argument("--mau")
    p.add_argument("--xem-truoc", action="store_true")
    p.set_defaults(fn=lenh_moi)
    p = sp.add_parser("tam"); p.add_argument("loai"); p.set_defaults(fn=lenh_tam)
    p = sp.add_parser("chinh-thuc"); p.add_argument("tep"); p.add_argument("--loai"); p.set_defaults(fn=lenh_chinh_thuc)
    p = sp.add_parser("bi-danh"); p.add_argument("ma_cu"); p.add_argument("--repo"); p.add_argument("--sua")
    p.add_argument("--loai"); p.set_defaults(fn=lenh_bi_danh)
    p = sp.add_parser("tra"); p.add_argument("ma"); p.set_defaults(fn=lenh_tra)
    p = sp.add_parser("kiem"); p.add_argument("--root"); p.set_defaults(fn=lenh_kiem)
    p = sp.add_parser("don"); g = p.add_mutually_exclusive_group(required=True)
    g.add_argument("--kiem", action="store_true"); g.add_argument("--xoa", action="store_true")
    p.add_argument("--root"); p.add_argument("--ngay", type=int, default=30); p.set_defaults(fn=lenh_don)
    p = sp.add_parser("prj"); p.set_defaults(fn=lenh_prj)
    p = sp.add_parser("adr-so"); p.add_argument("--root"); p.set_defaults(fn=lenh_adr_so)
    p = sp.add_parser("ra"); p.add_argument("--goc"); p.set_defaults(fn=lenh_ra)
    a = ap.parse_args(argv)
    if getattr(a, "ngay", 30) < 30 and a.lenh == "don":
        loi("--ngay tối thiểu 30 (ADR-0017 mục 2.4)")
    return a.fn(a)


if __name__ == "__main__":
    sys.exit(main())
