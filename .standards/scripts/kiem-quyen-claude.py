#!/usr/bin/env python3
"""kiem-quyen-claude.py - kiểm (và khi CHỦ DỰ ÁN chạy `--sua` thì dọn) quy tắc quyền Claude Code.

Bắt lỗi khiến quy tắc vô hiệu hoặc gây xung đột (sự cố 04/12/2026: một dòng `GH_TOKEN=$(gh auth token ...)` nhập
qua `/permissions` không có dạng `Tool(...)` nên không khớp lệnh nào):

  SAI-KHUON   không có dạng `Tool` hoặc `Tool(chỉ định)`; tên công cụ không biết; ngoặc lệch; chỉ định rỗng; `:*` không ở cuối
  TRUNG       một quy tắc lặp lại trong cùng danh sách (allow/ask/deny)
  CHET        quy tắc `allow`/`ask` trùng hệt một quy tắc `deny` (deny thắng ⇒ allow/ask vô tác dụng)
  MO-HO       cùng quy tắc ở cả `allow` và `ask`
  QUA-RONG    `allow` cho trọn một công cụ có tác dụng (`Bash`, `Bash(*)`, `Bash(:*)`, `Edit`, `Write(**)`...) - HD-0002

Chỉ đọc và sửa khoá `permissions`; không bao giờ in hay đổi khoá khác (env, hook...).

  python3 scripts/kiem-quyen-claude.py              kiểm mọi tệp mặc định; thoát 1 khi có lỗi
  python3 scripts/kiem-quyen-claude.py --sua        (chủ dự án) sao lưu <tệp>.bak-<giờ> rồi gỡ SAI-KHUON, TRUNG, CHET, QUA-RONG
  python3 scripts/kiem-quyen-claude.py --tep A B    chỉ kiểm các tệp chỉ định
  python3 scripts/kiem-quyen-claude.py --quy-tac "Bash(git push *)"   kiểm một quy tắc trước khi thêm (thoát 1 nếu sai)

Tệp mặc định: ~/.claude/settings.json, ~/.claude/settings.local.json và `.claude/settings.json`,
`.claude/settings.local.json` ở thư mục hiện tại cùng mọi thư mục cha tới $HOME.
Agent KHÔNG chạy `--sua` (SECURITY_BASELINE 12.9: agent không sửa cấu hình quyền của máy).
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import sys
import time

CONG_CU = {
    "Bash", "Read", "Edit", "Write", "MultiEdit", "NotebookEdit", "NotebookRead", "WebFetch", "WebSearch", "Glob",
    "Grep", "LS", "Agent", "Task", "Skill", "TodoWrite", "ExitPlanMode", "EnterPlanMode", "SlashCommand",
}
MCP_RE = re.compile(r"^mcp__[A-Za-z0-9_-]+(__[A-Za-z0-9_*-]+)?$")
QUY_TAC_RE = re.compile(r"^(?P<ten>[A-Za-z_][A-Za-z0-9_-]*)(?:\((?P<chi>.*)\))?$", re.S)
DANH_SACH = ("allow", "ask", "deny")
# Công cụ có tác dụng: `allow` trọn công cụ (không chỉ định, hoặc chỉ định toàn ký tự đại diện) mở mọi lệnh/tệp ⇒ QUA-RONG.
CONG_CU_TAC_DUNG = {"Bash", "Edit", "Write", "MultiEdit", "NotebookEdit", "Agent", "Task", "Skill"}
DAI_DIEN_RE = re.compile(r"^[\s*:/.~]*$")


def qua_rong(r: object) -> bool:
    """True khi quy tắc (đã đúng khuôn) cho trọn một công cụ có tác dụng."""
    if not isinstance(r, str):
        return False
    m = QUY_TAC_RE.match(r)
    if not m or m.group("ten") not in CONG_CU_TAC_DUNG:
        return False
    chi = m.group("chi")
    return chi is None or bool(DAI_DIEN_RE.match(chi))


def loi_quy_tac(r: object) -> str | None:
    """Trả về mô tả lỗi khuôn, hoặc None nếu quy tắc hợp lệ."""
    if not isinstance(r, str):
        return "không phải chuỗi"
    if r != r.strip():
        return "có khoảng trắng đầu/cuối"
    if not r:
        return "rỗng"
    m = QUY_TAC_RE.match(r)
    if not m:
        return "không có dạng Tool hoặc Tool(chỉ định)"
    ten, chi = m.group("ten"), m.group("chi")
    if ten not in CONG_CU and not MCP_RE.match(ten):
        return f"tên công cụ không biết: {ten!r} (quy tắc Bash phải viết Bash(<lệnh>))"
    if chi is None:
        return None
    if not chi.strip():
        return "chỉ định rỗng ()"
    if chi.count("(") != chi.count(")"):
        return "ngoặc trong chỉ định lệch"
    if ":*" in chi and not chi.endswith(":*"):
        return "':*' chỉ được ở cuối chỉ định"
    return None


def kiem_perm(perm: dict) -> list[tuple[str, str, str]]:
    """Trả danh sách (mã lỗi, danh sách, quy tắc)."""
    out = []
    lists = {k: perm.get(k, []) if isinstance(perm.get(k, []), list) else [] for k in DANH_SACH}
    for k, v in lists.items():
        seen = set()
        for r in v:
            e = loi_quy_tac(r)
            if e:
                out.append(("SAI-KHUON", k, f"{r!r} - {e}"))
                continue
            if r in seen:
                out.append(("TRUNG", k, r))
            seen.add(r)
    deny = set(lists["deny"])
    for k in ("allow", "ask"):
        for r in dict.fromkeys(lists[k]):
            if r in deny:
                out.append(("CHET", k, r))
    for r in dict.fromkeys(lists["allow"]):
        if r in set(lists["ask"]):
            out.append(("MO-HO", "allow+ask", r))
        if not loi_quy_tac(r) and qua_rong(r):
            out.append(("QUA-RONG", "allow", r))
    return out


def sua_perm(perm: dict) -> int:
    """Gỡ SAI-KHUON, TRUNG, CHET và `allow` QUA-RONG; trả về số mục đã gỡ."""
    n = 0
    deny = {r for r in perm.get("deny", []) if isinstance(r, str) and not loi_quy_tac(r)}
    for k in DANH_SACH:
        v = perm.get(k)
        if not isinstance(v, list):
            continue
        moi, seen = [], set()
        for r in v:
            if loi_quy_tac(r) or r in seen or (k != "deny" and r in deny) or (k == "allow" and qua_rong(r)):
                n += 1
                continue
            seen.add(r)
            moi.append(r)
        perm[k] = moi
    return n


def tep_mac_dinh() -> list[str]:
    home = os.path.expanduser("~")
    tep = [os.path.join(home, ".claude", "settings.json"), os.path.join(home, ".claude", "settings.local.json")]
    d = os.path.abspath(os.getcwd())
    while True:
        for ten in ("settings.json", "settings.local.json"):
            p = os.path.join(d, ".claude", ten)
            if p not in tep:
                tep.append(p)
        if d == home or os.path.dirname(d) == d:
            break
        d = os.path.dirname(d)
    return [p for p in tep if os.path.isfile(p)]


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--sua", action="store_true", help="(chủ dự án) sao lưu rồi gỡ quy tắc lỗi")
    ap.add_argument("--tep", nargs="+", help="tệp cần kiểm")
    ap.add_argument("--quy-tac", help="kiểm một quy tắc")
    a = ap.parse_args()

    if a.quy_tac is not None:
        e = loi_quy_tac(a.quy_tac)
        if not e and qua_rong(a.quy_tac):
            e = "QUA-RONG: allow trọn một công cụ có tác dụng - thu hẹp chỉ định"
            print(e)
            return 1
        print(f"SAI-KHUON: {e}" if e else "OK: quy tắc đúng khuôn")
        return 1 if e else 0

    tong = 0
    for p in a.tep or tep_mac_dinh():
        try:
            cfg = json.load(open(p, encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as ex:
            print(f"{p}: KHÔNG ĐỌC ĐƯỢC ({ex.__class__.__name__})")
            tong += 1
            continue
        perm = cfg.get("permissions", {}) if isinstance(cfg, dict) else {}
        loi = kiem_perm(perm if isinstance(perm, dict) else {})
        print(f"{p}: {len(loi)} vấn đề")
        for ma, k, r in loi:
            print(f"  {ma:9} [{k}] {r}")
        tong += len(loi)
        if a.sua and loi:
            bak = f"{p}.bak-{time.strftime('%Y%m%d-%H%M%S')}"
            shutil.copy2(p, bak)
            n = sua_perm(perm)
            tmp = p + ".tmp"
            with open(tmp, "w", encoding="utf-8") as f:
                json.dump(cfg, f, ensure_ascii=False, indent=2)
                f.write("\n")
            os.replace(tmp, p)
            print(f"  ĐÃ SỬA: gỡ {n} mục (MO-HO giữ nguyên để người quyết), sao lưu {bak}")
    if tong == 0:
        print("OK: mọi quy tắc quyền đúng khuôn, không trùng, không xung đột.")
        return 0
    return 0 if a.sua else 1


if __name__ == "__main__":
    sys.exit(main())
