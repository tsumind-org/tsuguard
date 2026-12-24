#!/usr/bin/env python3
"""thu-muc-tam.py - thư mục tạm của phiên agent: kiểm cấu hình máy, cài một lần, liệt kê (DISK_AND_WSL_SAFETY.md mục 6.5, KN-0073).

    python3 -I thu-muc-tam.py --kiem        chỉ đọc: máy đã cấu hình theo mục 6.5 chưa. Đủ thì in một dòng, thoát 0; thiếu thì thoát 1
    python3 -I thu-muc-tam.py --liet-ke     chỉ đọc: thư mục tạm của từng phiên, dung lượng, lần ghi cuối, có tiến trình đang dùng không
    python3 -I thu-muc-tam.py --cai         tạo thư mục 0700, tam-phien.conf, bật timer, thêm hai dòng ~/.bashrc; chạy lại không nhân đôi

"Không thấy tiến trình" chưa chứng minh phiên đã đóng: phiên đang mở có thể không giữ tệp nào.
Script không tự xoá gì; timer mà --cai bật sẽ xoá tệp không dùng quá 10 ngày trong hai thư mục đó. Thư mục của phiên khác có thể còn kết quả chưa lưu: xem nội dung và hỏi trước khi xoá.
--kiem và --cai mở một `bash -i` để đọc giá trị thật, nên mọi lệnh trong ~/.bashrc chạy thêm một lần.
Biến thử nghiệm: HOME, TMT_GOC_TAM (thay /tmp), TMT_KHONG_SYSTEMD=1.
"""
import os
import pathlib
import re
import signal
import subprocess
import sys
import time

NHA = pathlib.Path(os.environ["HOME"])
GOC_TAM = pathlib.Path(os.environ.get("TMT_GOC_TAM", "/tmp"))
MUC = (("CLAUDE_CODE_TMPDIR", "claude-tmp"), ("TMPDIR", "tmp-phien"))
CONF = NHA / ".config/user-tmpfiles.d/tam-phien.conf"
CONF_ND = "# DISK_AND_WSL_SAFETY.md mục 6.5: thư mục tạm của phiên, tự xoá tệp không dùng quá 10 ngày.\n" + "".join(
    "d %%h/.cache/%s 0700 - - 10d\n" % t for _, t in MUC)
TIMER = "systemd-tmpfiles-clean.timer"
BASHRC = NHA / ".bashrc"


def lenh(*a):
    try:
        r = subprocess.run(a, capture_output=True, text=True, timeout=20)
        return r.returncode, r.stdout.strip()
    except (OSError, subprocess.TimeoutExpired):
        return 127, ""


def doc(p):
    try:
        return p.read_text("utf-8", "replace")
    except OSError:
        return ""


def nhac_toi(bien):
    """~/.bashrc có dòng không phải chú thích nhắc tới biến: người dùng đã tự đặt, không được chen thêm."""
    return any(re.search(r"(?<!\w)%s\b" % bien, d) for d in doc(BASHRC).splitlines() if not d.lstrip().startswith("#"))


def gia_tri_that():
    """{biến: giá trị} mà một terminal mới thực sự nhận được; None khi không đo được.

    Hai giá trị đi qua ống riêng nên không lẫn với chữ .bashrc in ra và không phải chờ tiến trình nền của .bashrc.
    """
    env = {k: v for k, v in os.environ.items() if k not in dict(MUC)}
    env["HISTFILE"] = "/dev/null"  # bash -i thoát thì cắt ngắn ~/.bash_history
    r, w = os.pipe()
    try:
        p = subprocess.Popen(["bash", "-ic", 'printf "%%s\\n%%s\\n" "$CLAUDE_CODE_TMPDIR" "$TMPDIR" >&%d' % w], env=env, pass_fds=(w,), start_new_session=True,
                             stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            p.wait(20)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
            p.wait()
            return None
        os.set_blocking(r, False)
        gt = os.read(r, 65536).decode("utf-8", "replace").split("\n")
    except OSError:  # không có bash, hoặc .bashrc thoát trước khi in
        return None
    finally:
        os.close(r)
        os.close(w)
    return dict(zip((b for b, _ in MUC), gt)) if len(gt) == 3 else None


def duoc_don():
    """Thư mục có dòng dọn theo tuổi trong tam-phien.conf."""
    ra = set()
    for d in doc(CONF).splitlines():
        c = d.split()
        if len(c) >= 6 and c[0] in ("d", "D", "e") and c[5] != "-":
            ra.add(os.path.normpath(c[1].replace("%h", str(NHA))))
    return ra


def la_ram(p):
    while not p.exists():
        p = p.parent
    return lenh("findmnt", "-T", str(p), "-no", "FSTYPE")[1] in ("tmpfs", "ramfs")


def thieu():
    ra, that, don = [], gia_tri_that(), duoc_don()
    if that is None:
        ra.append("không đo được biến của terminal mới: ~/.bashrc chạy quá 20 giây hoặc tự thoát")
    for bien, ten in MUC if that is not None else ():
        v = that.get(bien, "")
        if not v.startswith("/"):
            ra.append("terminal mới không có %s (nên là ~/.cache/%s)" % (bien, ten))
            continue
        d = pathlib.Path(v)
        if not d.is_dir():
            ra.append("chưa có thư mục %s" % v)
            continue
        if d.stat().st_mode & 0o077 or d.stat().st_uid != os.getuid():
            ra.append("%s phải là thư mục riêng, quyền 0700" % v)
        if la_ram(d):
            ra.append("%s nằm trên ổ RAM" % v)
        if os.path.normpath(v) not in don:
            ra.append("%s không có dòng dọn %s" % (CONF.name, v))
    if os.environ.get("TMT_KHONG_SYSTEMD") != "1" and lenh("systemctl", "--user", "is-active", TIMER)[1] != "active":
        ra.append("timer dọn %s chưa chạy" % TIMER)
    return ra


def kiem():
    ra = thieu()
    if ra:
        print("[6.5] Thư mục tạm của phiên chưa cấu hình đủ: %s. Cài: python3 -I scripts/thu-muc-tam.py --cai" % "; ".join(ra))
        return 1
    chua = [b for b, _ in MUC if not os.environ.get(b)]
    print("[6.5] Thư mục tạm của phiên: đã cấu hình" + ("; phiên này mở trước khi đặt nên vẫn ghi vào %s" % GOC_TAM if chua else ""))
    return 0


def cai():
    for _, ten in MUC:
        d = NHA / ".cache" / ten
        d.mkdir(parents=True, exist_ok=True)
        d.chmod(0o700)
    if CONF.is_file() and doc(CONF) != CONF_ND:
        print("GIỮ  %s đã có và khác mẫu: tự so lại với mục 6.5" % CONF)
    else:
        CONF.parent.mkdir(parents=True, exist_ok=True)
        CONF.write_text(CONF_ND, "utf-8")
    # Đo giá trị thật: biến có thể đặt trong tệp mà .bashrc nạp vào (~/.bash_aliases).
    that = gia_tri_that()
    if that is None:
        print("LỖI: không đo được biến của terminal mới (~/.bashrc chạy quá 20 giây hoặc tự thoát): chưa sửa ~/.bashrc, sửa nó rồi chạy lại --cai", file=sys.stderr)
        return 1
    da_co = {b for b, _ in MUC if that.get(b) or nhac_toi(b)}
    them = ['export %s="$HOME/.cache/%s"' % (b, t) for b, t in MUC if b not in da_co]
    for b, _ in MUC:
        if b in da_co and 'export %s="$HOME/.cache/%s"' % (b, dict(MUC)[b]) not in doc(BASHRC).splitlines():
            print("GIỮ  %s đã được đặt sẵn: không thêm dòng nào cho biến này" % b)
    if them:
        cu = doc(BASHRC)
        with BASHRC.open("a", encoding="utf-8") as f:
            f.write(("" if not cu or cu.endswith("\n") else "\n") + "# Thư mục tạm của phiên (DISK_AND_WSL_SAFETY.md mục 6.5)\n" + "\n".join(them) + "\n")
        print("Đã thêm %d dòng vào ~/.bashrc; chỉ có tác dụng với terminal mở sau lúc này." % len(them))
    if os.environ.get("TMT_KHONG_SYSTEMD") != "1":
        ma, _ = lenh("systemctl", "--user", "enable", "--now", TIMER)
        if ma:
            print("LƯU Ý: không bật được %s (systemd của người dùng chưa chạy?)" % TIMER)
    return kiem()


def dang_dung():
    """Đường dẫn cwd và tệp đang mở của mọi tiến trình đọc được."""
    ra = set()
    for p in pathlib.Path("/proc").glob("[0-9]*"):
        try:
            can = ["cwd"] + ["fd/" + f for f in os.listdir(p / "fd")]
        except OSError:
            continue
        for c in can:
            try:
                ra.add(os.readlink(p / c))
            except OSError:  # tệp vừa đóng: bỏ riêng tệp đó
                continue
    return ra


def do(d):
    """(KB trên đĩa, lần ghi cuối) của cây thư mục, không theo symlink."""
    kb, cuoi = 0, d.lstat().st_mtime
    for g, _, tep in os.walk(d):
        for t in tep:
            try:
                s = os.lstat(os.path.join(g, t))
            except OSError:
                continue
            kb += s.st_blocks // 2
            cuoi = max(cuoi, s.st_mtime)
    return kb, cuoi


def liet_ke():
    goc = {GOC_TAM / ("claude-%d" % os.getuid())}
    goc |= {NHA / ".cache" / MUC[0][1] / ("claude-%d" % os.getuid())}
    phien = [c for g in goc if g.is_dir() for n in g.iterdir() if n.is_dir() and not n.is_symlink() for c in n.iterdir() if c.is_dir() and not c.is_symlink()]
    dung, bay, tong = dang_dung(), time.time(), 0
    dong = []
    for d in phien:
        kb, cuoi = do(d)
        tong += kb
        s = str(d)
        song = any(x == s or x.startswith(s + "/") for x in dung)
        dong.append((kb, "%7.2f GB  ghi cuối %4d giờ trước  %s  %s" % (kb / 1048576, (bay - cuoi) / 3600, "ĐANG DÙNG" if song else "VỪA GHI" if bay - cuoi < 7200 else "không thấy tiến trình", s)))
    dong.sort(reverse=True)
    for kb, s in dong[:20]:
        if kb >= 102400:
            print(s)
    print("Tổng %.2f GB ở %d thư mục phiên (chỉ in thư mục từ 0,1 GB). Chỉ xoá thư mục của phiên mình; của phiên khác thì xem nội dung và hỏi trước." % (tong / 1048576, len(phien)))
    return 0


def main():
    che_do = {"--kiem": kiem, "--liet-ke": liet_ke, "--cai": cai}
    if len(sys.argv) != 2 or sys.argv[1] not in che_do:
        print("Dùng: %s --kiem | --liet-ke | --cai" % pathlib.Path(sys.argv[0]).name, file=sys.stderr)
        return 2
    return che_do[sys.argv[1]]()


if __name__ == "__main__":
    sys.exit(main())
