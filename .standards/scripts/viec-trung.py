#!/usr/bin/env python3
"""viec-trung.py - trước khi nhận việc, xem PR đang mở nào chạm cùng vùng tệp (ADR-0048 mục 2.1 điểm 4 và 12, Phase UB1).

  viec-trung.py <tệp hoặc thư mục>...     đường dẫn tính từ thư mục đang đứng; chỉ đọc, gọi `gh`
Mã thoát: 0 không trùng, 1 có PR trùng (in lý do), 2 không kiểm được. PR của chính nhánh đang đứng thì bỏ qua.
Các tệp mọi PR đều sửa (VERSION, CHANGELOG.md, MANIFEST.sha256, logs/, docs/PLAN.md) chỉ tính khi được nêu đích danh.
"""
import json
import os
import subprocess
import sys

CHUNG = ("VERSION", "CHANGELOG.md", "MANIFEST.sha256", "docs/PLAN.md")


def chuan(p, tien_to=""):
    p = p.replace("\\", "/")
    p = p if p.startswith("/") else os.path.normpath(os.path.join(tien_to, p))
    if p.startswith(("/", "..")):
        raise ValueError(f"đường dẫn phải nằm trong repo: {p}")
    return "" if p == "." else p


def cham(tep, vung):
    if not vung:
        return tep not in CHUNG and not tep.startswith("logs/")
    return tep == vung or tep.startswith(vung + "/")


def tim_trung(prs, vung, nhanh):
    """[(pr, các tệp trùng, lý do danh sách tệp có thể thiếu)]"""
    ra = []
    for pr in prs:
        if pr["headRefName"] == nhanh and not pr["isCrossRepository"]:
            continue
        tep = [f["path"] for f in pr["files"]]
        trung = sorted({t for t in tep for v in vung if cham(t, v)})
        thieu = ""
        if pr["changedFiles"] > len(tep):
            thieu = "PR quá lớn, GitHub không trả đủ danh sách tệp"
        elif any(f.get("changeType") not in ("ADDED", "MODIFIED", "DELETED") for f in pr["files"]):
            thieu = "PR có tệp đổi tên hoặc dời chỗ, không biết đường dẫn cũ"
        if trung or thieu:
            ra.append((pr, trung, thieu))
    return ra


def git(*ts):
    r = subprocess.run(["git", *ts], capture_output=True, text=True, timeout=10)
    if r.returncode:
        raise RuntimeError("không đứng trong repo git")
    return r.stdout.strip()


def main(ts):
    if not ts or ts[0].startswith("-"):
        print(__doc__, file=sys.stderr)
        return 2
    try:
        tien_to = git("rev-parse", "--show-prefix")
        vung = [chuan(t, tien_to) for t in ts]
        nhanh = git("branch", "--show-current")
        r = subprocess.run(["gh", "pr", "list", "--state", "open", "--limit", "200", "--json",
                            "number,title,headRefName,isCrossRepository,isDraft,changedFiles,files"], capture_output=True, text=True, timeout=60)
        if r.returncode:
            raise RuntimeError(r.stderr.strip()[:200] or "gh lỗi")
        prs = json.loads(r.stdout)
        ra = tim_trung(prs, vung, nhanh)
    except (OSError, ValueError, KeyError, TypeError, RuntimeError, subprocess.SubprocessError) as e:
        print(f"LỖI: không kiểm được: {e}", file=sys.stderr)
        return 2
    if len(prs) >= 200:
        print("LỖI: repo có từ 200 PR mở, danh sách có thể thiếu", file=sys.stderr)
        return 2
    for pr, trung, thieu in ra:
        print(f"TRÙNG #{pr['number']}{' (nháp)' if pr['isDraft'] else ''} {pr['headRefName']}: {pr['title']}")
        for t in trung[:10]:
            print(f"      {t}")
        if len(trung) > 10:
            print(f"      ... và {len(trung) - 10} tệp nữa")
        if thieu:
            print(f"      {thieu}: tự xem trước khi nhận việc")
    print("Không nhận phần trùng; làm việc khác hoặc hỏi phiên giữ PR đó." if ra else f"Không trùng ({len(prs)} PR đang mở).")
    return 1 if ra else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
