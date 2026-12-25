#!/usr/bin/env bash
# check-kien-truc-phu.sh - cổng 5j (ADR-0009 mục 2.2.1): kiến trúc phụ trong CI chỉ chạy tay. Logic Python nhúng bên dưới.
#
# Vì sao vỏ .sh (phiếu 20261203-LO5): bản sync-standards.sh v12.1.1-v13.10.0 đang nằm ở repo con chỉ chép tên `*.sh` trong
# scripts/sync-scripts.list, và sync KHÔNG tự cập nhật chính nó ⇒ cổng dạng .py không bao giờ tới repo con. Vỏ .sh đi qua được
# mọi bản sync từ v12.1.1 ngay lần đồng bộ đầu. Mã thoát giữ nguyên bản Python (0 đạt, 1 TRƯỢT, 2 không kiểm được, 3 chỉ LƯU Ý).
# Chạy: bash scripts/check-kien-truc-phu.sh [--root DIR]
set -u
command -v python3 >/dev/null 2>&1 || { echo "LƯU Ý: thiếu python3 - bỏ qua cổng 5j"; exit 2; }
exec python3 -I -X utf8 - "$@" <<'PY'
"""check-kien-truc-phu.sh - cổng 5j: kiến trúc phụ trong CI chỉ chạy tay (ADR-0009 mục 2.2.1, phiếu KN5 03/12/2026).

Job dựng/chạy trên kiến trúc phụ (runner ARM: `windows-11-arm`, `*-arm`, `*-arm64`; đích Windows ARM64: `win-arm64`,
`aarch64-pc-windows-msvc`, `/p:Platform=ARM64`, `-A ARM64`) mà tự chạy theo sự kiện (push, pull_request, schedule, tag...)
⇒ TRƯỢT, trừ khi `docs/ARCHITECTURE.md` khai ngoại lệ:

    Ngoại lệ ARM64: (b) shell extension Explorer - docs/adr/0011-ban-arm64-cho-shell-extension.md

với (a) driver nhân/máy in, (b) thành phần nạp vào tiến trình ARM64 gốc, (c) tải nặng có số đo; tệp ADR phải có thật.

Job được coi là CHẠY TAY khi:
  - workflow chỉ có `workflow_dispatch`; hoặc
  - `if:` của job mà MỌI vế `||` cấp ngoài cùng đều nhắc `github.event_name == 'workflow_dispatch'`, hoặc dùng `inputs.<x>`
    dạng dương (không `!=`, không `!inputs`) - lúc push/PR `inputs` rỗng nên vế đó sai; hoặc
  - job `needs` một job chạy tay và `if:` không có `always()`/`failure()`/`cancelled()`;
  - dấu hiệu ARM chỉ nằm trong biểu thức `${{ ... }}` có nhắc `inputs.`/`workflow_dispatch` (ma trận động theo input).

Runner ARM không phải Windows (vd. `ubuntu-24.04-arm` của sản phẩm Linux được phép như Lotus Share) chỉ LƯU Ý.

Mã thoát: 0 đạt, 1 có job Windows ARM vi phạm, 2 không kiểm được (thiếu PyYAML / YAML hỏng), 3 chỉ có LƯU Ý
(runner ARM không phải Windows) - check-standards.sh coi 2 và 3 là LƯU Ý.
Chạy: python3 -I scripts/check-kien-truc-phu.sh [--root DIR]
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import re
import sys

ARM_RUNNER = re.compile(r"(?:^|[-_ .])arm(?:64)?(?:$|[-_ .])", re.I)
ARM_DICH = re.compile(
    r"win(?:10)?-arm64|aarch64-pc-windows-(?:msvc|gnullvm)|arm64-pc-windows|windows-11-arm"
    r"|/p:Platform=ARM64|-A\s+ARM64\b|--arch\s+arm64\b",
    re.I,
)
BIEU_THUC = re.compile(r"\$\{\{(.*?)\}\}", re.S)
DONG_NGOAI_LE = re.compile(r"Ngoại lệ ARM64:\s*\(?([abc])\)?.*?(docs/adr/[0-9]{4}-[A-Za-z0-9._-]+\.md)")
CHAY_TAY_SU_KIEN = re.compile(r"github\.event_name\s*==\s*['\"]workflow_dispatch['\"]")
INPUTS = re.compile(r"(?:github\.event\.)?inputs\.[A-Za-z_]")


def su_kien(on) -> set[str]:
    if isinstance(on, str):
        return {on}
    if isinstance(on, list):
        return {str(x) for x in on}
    if isinstance(on, dict):
        return {str(k) for k in on}
    return set()


def tach_hoac(expr: str) -> list[str]:
    """Tách biểu thức theo `||` ở cấp ngoặc ngoài cùng (bỏ qua chuỗi trong nháy)."""
    phan, sau, buf, q, i = [], 0, [], None, 0
    while i < len(expr):
        c = expr[i]
        if q:
            buf.append(c)
            if c == q:
                q = None
        elif c in "'\"":
            q = c
            buf.append(c)
        elif c == "(":
            sau += 1
            buf.append(c)
        elif c == ")":
            sau -= 1
            buf.append(c)
        elif c == "|" and expr[i:i + 2] == "||" and sau == 0:
            phan.append("".join(buf))
            buf = []
            i += 1
        else:
            buf.append(c)
        i += 1
    phan.append("".join(buf))
    return [p.strip() for p in phan if p.strip()]


def ve_chay_tay(ve: str) -> bool:
    if CHAY_TAY_SU_KIEN.search(ve):
        return True
    return bool(INPUTS.search(ve)) and "!=" not in ve and not re.search(r"!\s*(?:github\.event\.)?inputs\.", ve)


def if_chay_tay(cond) -> bool:
    if not isinstance(cond, str) or not cond.strip():
        return False
    s = cond.strip()
    m = re.fullmatch(r"\$\{\{(.*)\}\}", s, re.S)
    if m:
        s = m.group(1)
    ves = tach_hoac(s)
    return bool(ves) and all(ve_chay_tay(v) for v in ves)


def bo_bieu_thuc_chay_tay(text: str) -> str:
    return BIEU_THUC.sub(lambda m: "" if ("inputs." in m.group(1) or "workflow_dispatch" in m.group(1)) else m.group(0), text)


def gia_tri_ma_tran(job: dict, khoa: str) -> list[str]:
    strat = job.get("strategy") if isinstance(job.get("strategy"), dict) else {}
    mt = strat.get("matrix") if isinstance(strat.get("matrix"), dict) else {}
    out = []
    v = mt.get(khoa)
    if isinstance(v, list):
        out += [json.dumps(x, ensure_ascii=False) if not isinstance(x, str) else x for x in v]
    for it in mt.get("include", []) if isinstance(mt.get("include"), list) else []:
        if isinstance(it, dict) and khoa in it:
            x = it[khoa]
            out.append(x if isinstance(x, str) else json.dumps(x, ensure_ascii=False))
    return out


def runner_arm(job: dict) -> str | None:
    """'win' khi runner ARM của Windows, 'khac' khi runner ARM khác (Linux, self-hosted), None khi không ARM."""
    ro = job.get("runs-on")
    vals: list[str] = []
    if isinstance(ro, str):
        vals = [ro]
    elif isinstance(ro, list):
        vals = [" ".join(str(x) for x in ro)]
    elif isinstance(ro, dict):
        vals = [json.dumps(ro, ensure_ascii=False)]
    mo_rong: list[str] = []
    for v in vals:
        for k in re.findall(r"\$\{\{\s*matrix\.([A-Za-z0-9_-]+)\s*\}\}", v):
            mo_rong += gia_tri_ma_tran(job, k)
        mo_rong.append(BIEU_THUC.sub("", bo_bieu_thuc_chay_tay(v)))
    loai = None
    for v in mo_rong:
        if any(ARM_RUNNER.search(t) for t in re.split(r"[\s,\[\]\"']+", v) if t) or ARM_DICH.search(v):
            if "windows" in v.lower():
                return "win"
            loai = "khac"
    return loai


def job_arm(job: dict) -> tuple[str, str] | None:
    """(mức, lý do): mức 'win' ⇒ TRƯỢT, 'khac' ⇒ LƯU Ý."""
    text = bo_bieu_thuc_chay_tay(json.dumps(job, ensure_ascii=False))
    m = ARM_DICH.search(text)
    if m:
        return "win", f"đích Windows ARM64 ({m.group(0)})"
    r = runner_arm(job)
    if r == "win":
        return "win", "runner Windows ARM"
    if r == "khac":
        return "khac", "runner ARM không phải Windows"
    return None


def ngoai_le(root: str) -> tuple[str, str] | None:
    p = os.path.join(root, "docs", "ARCHITECTURE.md")
    try:
        text = open(p, encoding="utf-8", errors="replace").read()
    except OSError:
        return None
    for m in DONG_NGOAI_LE.finditer(text):
        if os.path.isfile(os.path.join(root, m.group(2))):
            return m.group(1), m.group(2)
    return None


def kiem(root: str) -> int:
    try:
        import yaml  # PyYAML có sẵn trên ubuntu-latest và máy agent
    except ImportError:
        print("LƯU Ý: thiếu PyYAML - không kiểm được cổng 5j")
        return 2
    tep = sorted(glob.glob(os.path.join(root, ".github", "workflows", "*.yml"))
                 + glob.glob(os.path.join(root, ".github", "workflows", "*.yaml")))
    vi_pham: list[str] = []
    luu_y: list[str] = []
    hong = False
    for f in tep:
        rel = os.path.relpath(f, root)
        try:
            d = yaml.load(open(f, encoding="utf-8", errors="replace").read(), Loader=yaml.BaseLoader)
        except yaml.YAMLError as e:
            print(f"LƯU Ý: {rel} không đọc được YAML ({str(e).splitlines()[0]})")
            hong = True
            continue
        if not isinstance(d, dict):
            continue
        tu_chay = su_kien(d.get("on", d.get(True))) - {"workflow_dispatch"}
        if not tu_chay:
            continue
        jobs = d.get("jobs") if isinstance(d.get("jobs"), dict) else {}
        tay: set[str] = set()
        # needs có thể trỏ job khai sau ⇒ lặp tới khi tập job chạy tay ổn định
        doi = True
        while doi:
            doi = False
            for ten, job in jobs.items():
                if ten in tay or not isinstance(job, dict):
                    continue
                cond = job.get("if")
                needs = job.get("needs")
                needs = [needs] if isinstance(needs, str) else (needs if isinstance(needs, list) else [])
                theo_needs = any(n in tay for n in needs) and not re.search(
                    r"always\(\)|failure\(\)|cancelled\(\)", str(cond or ""))
                if if_chay_tay(cond) or theo_needs:
                    tay.add(ten)
                    doi = True
        for ten, job in jobs.items():
            if not isinstance(job, dict) or ten in tay:
                continue
            kq = job_arm(job)
            if kq:
                dong = f"{rel} job `{ten}`: {kq[1]}, tự chạy theo {', '.join(sorted(tu_chay))}"
                (vi_pham if kq[0] == "win" else luu_y).append(dong)
    for v in luu_y:
        print(f"LƯU Ý: {v} - chỉ giữ khi nền tảng đó đang làm (ADR-0009 2.4); không thì chuyển sang chạy tay")
    if vi_pham:
        nl = ngoai_le(root)
        if nl:
            for v in vi_pham:
                print(f"ngoại lệ ({nl[0]}) {nl[1]}: {v}")
        else:
            for v in vi_pham:
                print(f"TRƯỢT: {v}")
            print("Sửa: chuyển job kiến trúc phụ sang `workflow_dispatch` có ô chọn (vd. `if: inputs.arm64`), hoặc khai "
                  "`Ngoại lệ ARM64: (a|b|c) ... docs/adr/NNNN-....md` trong docs/ARCHITECTURE.md (ADR-0009 mục 2.2.1)")
            return 1
    if hong:
        return 2
    return 3 if luu_y else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=".")
    a = ap.parse_args()
    return kiem(os.path.abspath(a.root))


if __name__ == "__main__":
    sys.exit(main())
PY
