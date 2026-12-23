#!/usr/bin/env python3
"""check-dau-vet-ai.py - cổng CI "không dấu vết AI" (AGENT_PROTOCOL.md 6.1, phiếu HD-0017 mục 2.3, Phase DV1).

Lớp 3 trong 3 lớp cưỡng chế (lớp 1: `attribution` rỗng trong cấu hình máy; lớp 2: hook `dau-vet-ai-guard.py`). Bắt cả người, cả
máy không có hook. Kiểm:
  1. Thông điệp commit trong khoảng `<base>..HEAD` (chỉ commit MỚI của nhánh/PR; không viết lại lịch sử, HD-0017 mục 2.5);
  2. Mô tả PR (`--pr <số>`, cần `gh` + token chỉ đọc; không có thì LƯU Ý);
  3. Tệp công khai trong cây làm việc: README*, CHANGELOG*, PRIVACY*, docs/** (trừ docs/adr/**, docs/PLAN.md), website/**, store/**, packaging/**,
     .github/release*. KHÔNG kiểm: AGENTS*.md, CLAUDE*.md, logs/**, .claude/**, scripts/agent-hooks/**, .standards/** (đối tượng là agent).

Mẫu khớp (không phân biệt hoa thường) PHẢI GIỐNG HỆT hook `scripts/agent-hooks/dau-vet-ai-guard.py` (test-check-dau-vet-ai.py kiểm lệch).
Dòng có cờ `dau-vet-ai: tinh-nang-that` (câu trả lời đúng mã về tính năng AI THẬT của app, STORE_SUBMISSION.md 0.1) hoặc
`dau-vet-ai: trich-dan` (tài liệu quy ước trích mẫu để định nghĩa quy tắc) được miễn.

Dùng:  check-dau-vet-ai.py [--root .] [--base origin/main] [--pr N] [--han YYYYMMDD] [--toan-bo]
  --han     tới hết ngày này, vi phạm ở TỆP CÔNG KHAI chỉ là LƯU Ý (cho repo con kịp sửa nội dung cũ); commit/PR luôn VI PHẠM.
  --toan-bo chạy một lần cho phiếu con: tệp công khai luôn VI PHẠM (bỏ --han) và in số commit cũ khớp (chỉ thông tin).
Mã thoát: 0 đạt; 1 có VI PHẠM; 3 chỉ còn LƯU Ý tệp công khai trước hạn; 2 lỗi dùng.
"""
import sys; sys.dont_write_bytecode = True  # noqa: E702
import argparse
import datetime
import os
import re
import subprocess

# Lượng từ có giới hạn {0,120} (không `.*`): chống ReDoS bậc hai trên dòng dài (rà độc lập PR #469).
# GIỐNG HỆT dau-vet-ai-guard.py (test kiểm lệch). Thêm/sửa mẫu ở CẢ HAI chỗ.
MAU = [
    r"co-authored-by:\s*[^\n]{0,120}?(claude|anthropic|openai|copilot|gemini)",
    r"noreply@anthropic\.com",
    r"generated\s+(with|by)\s+[^\n]{0,120}?\b(claude|ai|gpt|copilot)\b",
    "\U0001F916",
    r"claude\.com/claude-code",
    r"(viết|tạo|thực hiện|sinh)\s+(bởi|bằng|do)\s+(ai|claude|agent|trí tuệ nhân tạo)\b",
    r"\bai-generated\b",
    r"written\s+by\s+(ai|claude)\b",
]
CO_MIEN = re.compile(r"dau-vet-ai:\s*(tinh-nang-that|trich-dan)", re.I)
RE_MAU = [re.compile(m, re.I) for m in MAU]

DUOI_BO = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".ico", ".icns", ".pdf", ".zip", ".gz", ".exe", ".dll", ".so", ".woff", ".woff2",
           ".ttf", ".otf", ".mp4", ".webm", ".jar", ".keystore", ".jks", ".bin", ".sig"}
TOI_DA = 2 * 1024 * 1024


def khop_dong(noi_dung):
    """Trả [(số dòng, trích)] các dòng khớp mẫu mà không có cờ miễn."""
    kq = []
    for i, dong in enumerate(noi_dung.splitlines(), 1):
        if CO_MIEN.search(dong):
            continue
        for r in RE_MAU:
            if r.search(dong):
                kq.append((i, dong.strip()[:100]))
                break
    return kq


def la_cong_khai(rel):
    """True nếu đường dẫn (tương đối gốc repo, dấu `/`) thuộc nhóm tệp công khai cần kiểm."""
    p = rel.replace("\\", "/")
    parts = p.split("/")
    ten = parts[-1]
    if parts[0] in (".standards", ".claude", "logs", "node_modules", "vendor", ".git") or p.startswith("scripts/agent-hooks/"):
        return False
    if re.match(r"^(agents|claude)[^/]*\.md$", ten, re.I):
        return False
    if re.match(r"^(readme|changelog|privacy)", ten, re.I):
        return True
    if parts[0] == "docs":
        return not (p.startswith("docs/adr/") or p == "docs/PLAN.md")
    if any(s in ("website", "store", "packaging") for s in parts[:-1]):
        return True
    if p.startswith(".github/") and re.match(r"^release", ten, re.I):
        return True
    return False


def chay(args, cwd, timeout=60):
    """Thiếu công cụ (`gh`/`git`) hoặc quá giờ ⇒ mã 127, nơi gọi chuyển thành LƯU Ý - không chặn nhầm (rà độc lập PR #469)."""
    try:
        return subprocess.run(args, cwd=cwd, capture_output=True, timeout=timeout)
    except (OSError, subprocess.TimeoutExpired):
        return subprocess.CompletedProcess(args, 127, b"", b"")


def tep_cong_khai(root):
    r = chay(["git", "ls-files", "-z"], root)
    if r.returncode == 0 and r.stdout:
        ds = [p.decode("utf-8", "replace") for p in r.stdout.split(b"\0") if p]
    else:
        ds = []
        for d, dn, fn in os.walk(root):
            dn[:] = [x for x in dn if x not in (".git", "node_modules", ".standards")]
            ds += [os.path.relpath(os.path.join(d, f), root) for f in fn]
    return [p for p in ds if la_cong_khai(p) and os.path.splitext(p)[1].lower() not in DUOI_BO]


def doc_van_ban(duong_dan):
    try:
        if os.path.getsize(duong_dan) > TOI_DA or os.path.islink(duong_dan):
            return None
        b = open(duong_dan, "rb").read()
    except OSError:
        return None
    return None if b"\0" in b else b.decode("utf-8", "replace")


def main():
    ap = argparse.ArgumentParser(add_help=True)
    ap.add_argument("--root", default=".")
    ap.add_argument("--base", default=os.environ.get("DAU_VET_AI_BASE", "origin/main"))
    ap.add_argument("--pr", type=int)
    ap.add_argument("--han", default="")
    ap.add_argument("--toan-bo", action="store_true")
    a = ap.parse_args()
    root = os.path.abspath(a.root)
    vp, ln = [], []

    # 1. Commit mới của nhánh
    kt = chay(["git", "rev-parse", "--verify", "-q", a.base + "^{commit}"], root)
    if kt.returncode != 0:
        ln.append("không thấy %s - bỏ qua kiểm thông điệp commit (CI cần fetch-depth đủ để so với nhánh gốc)" % a.base)
    else:
        r = chay(["git", "log", "--format=%H%x1f%B%x1e", "%s..HEAD" % a.base], root)
        for muc in r.stdout.decode("utf-8", "replace").split("\x1e"):
            muc = muc.strip("\n")
            if "\x1f" not in muc:
                continue
            sha, nd = muc.split("\x1f", 1)
            for so, tr in khop_dong(nd):
                vp.append("commit %s dòng %d mang dấu vết AI: %s" % (sha.strip()[:10], so, tr))
        if a.toan_bo:
            r = chay(["git", "log", "--format=%H%x1f%B%x1e", a.base], root, timeout=120)
            n = sum(1 for m in r.stdout.decode("utf-8", "replace").split("\x1e") if "\x1f" in m and khop_dong(m.split("\x1f", 1)[1]))
            print("THÔNG TIN %d commit trong lịch sử %s mang dấu vết AI (KHÔNG viết lại lịch sử - HD-0017 mục 2.5)" % (n, a.base))

    # 2. Mô tả PR
    if a.pr:
        r = chay(["gh", "pr", "view", str(a.pr), "--json", "body,title", "--jq", ".title + \"\\n\" + .body"], root, timeout=60)
        if r.returncode != 0:
            ln.append("không đọc được mô tả PR #%d bằng gh (cần token chỉ đọc) - bỏ qua kiểm mô tả" % a.pr)
        else:
            for so, tr in khop_dong(r.stdout.decode("utf-8", "replace")):
                vp.append("mô tả PR #%d dòng %d mang dấu vết AI: %s" % (a.pr, so, tr))

    # 3. Tệp công khai
    trong_han = False
    if a.han and not a.toan_bo:
        try:
            trong_han = datetime.date.today() <= datetime.datetime.strptime(a.han, "%Y%m%d").date()
        except ValueError:
            print("LỖI --han phải dạng YYYYMMDD")
            return 2
    tep_vp = []
    for rel in tep_cong_khai(root):
        nd = doc_van_ban(os.path.join(root, rel))
        if nd is None:
            continue
        for so, tr in khop_dong(nd):
            tep_vp.append("%s:%d mang dấu vết AI: %s" % (rel, so, tr))
    (ln if trong_han else vp).extend(tep_vp)

    for x in ln:
        print("LƯU Ý " + x)
    for x in vp:
        print("VI PHẠM " + x)
    if vp:
        print("Cách sửa: thay bằng nội dung TsuMIND trung tính (mô tả sản phẩm, không nói công cụ làm ra); commit sai thì làm lại commit "
              "CỦA NHÁNH (chưa gộp) bằng `git commit --amend`/rebase; mô tả PR thì `gh pr edit`. Tính năng AI thật của app: thêm cờ "
              "`dau-vet-ai: tinh-nang-that` trên cùng dòng.")
        return 1
    return 3 if tep_vp and trong_han else 0


if __name__ == "__main__":
    sys.exit(main())
