#!/usr/bin/env python3
"""kiem-lan-a.py - phân làn tệp nhạy cảm của một PR theo NỘI DUNG thay đổi (ADR-0013, sửa ADR-0005 mục 2.3).

Lớp lọc tên tệp (`kiem-tai-khoan-may.sh --tep-nhay-cam`) chọn ra tệp nhạy cảm; script này so bản base với bản head của
TỪNG tệp đó và xếp:
  LÀN A  - tự duyệt có điều kiện (người duyệt trên máy Approve sau khi đủ rào chắn ADR-0013 mục 2.4)
  LÀN B  - giữ nguyên: chờ chủ dự án tự duyệt

Làn A chỉ gồm ba nhóm (mọi thứ khác là làn B):
  1. `.github/workflows/*.yml|yaml` SỬA (không thêm mới) mà chỉ đổi phần hiệu năng: ma trận, `needs`, `concurrency`,
     `timeout-minutes`, cache, `paths`, chia mảnh job... KHÔNG đổi `permissions`, `environment`, `secrets`, `on` (trừ
     `paths`/`paths-ignore`), `env`/`defaults` cấp tệp, `container`/`services`, job gọi workflow khác; không thêm action/SHA
     mới; không tăng số lần xuất hiện chuỗi nguy hiểm (secrets, token, sự kiện đặc quyền, lệnh đẩy/ký/phát hành, biểu thức
     chèn dữ liệu PR). Xoá cả tệp/job chỉ khi tên chứa nền tảng đã dừng (macos/ios/darwin/apple - ADR-0009).
     `actionlint` + `zizmor` phải có trên PATH và đạt trên bản head.
  2. `*.md` dưới `docs/` khớp danh sách CHỈ vì từ khoá phát hành/ký/updater trong tên (không thực thi).
  3. `.gitleaksignore` CHỈ THÊM dòng `<sha40>:<tệp>:<luật>:<dòng>`, luật thuộc nhóm chung (`generic-*`,
     `tsuguard-generic-*`), `<sha>` có trong lịch sử git của thư mục làm việc.

Cách dùng:
  ./scripts/kiem-lan-a.py --pr <số> [--repo <o/r>]        đọc PR qua `gh` (chỉ GET), chạy trong bản clone của repo
  ./scripts/kiem-lan-a.py --base <thư-mục> --head <thư-mục> < danh-sách-tệp   (test / CI đã checkout hai bản)

Thoát: 0 = mọi tệp nhạy cảm thuộc làn A (VẪN phải đủ rào chắn ADR-0013 2.4); 1 = có tệp làn B (chờ chủ dự án);
       2 = không quyết được (thiếu dữ liệu/công cụ, YAML hỏng...) - fail-closed, coi như làn B.
Không in nội dung tệp, không đọc token.
"""
from __future__ import annotations

import argparse
import difflib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
KIEM = HERE / "kiem-tai-khoan-may.sh"

PAUSED = re.compile(r"macos|ios|darwin|apple", re.I)
WORKFLOW = re.compile(r"^(?:.*/)?\.github/workflows/[^/]+\.ya?ml$")
DOC_MD = re.compile(r"^(?:.*/)?docs/.+\.md$", re.I)
SHA40 = re.compile(r"^[0-9a-f]{40}$")
LEAK_LINE = re.compile(r"^([0-9a-f]{40}):(.+):([A-Za-z0-9_-]+):([0-9]+)$")
LEAK_RULE_OK = re.compile(r"^(generic-[a-z0-9-]+|tsuguard-generic-[a-z0-9-]+)$")

# Chuỗi nguy hiểm: số lần xuất hiện ở bản head KHÔNG được lớn hơn bản base (so cả tệp, không phân biệt hoa thường).
DANGER = {
    "secrets": r"secrets\s*[.\[]|secrets\s*:\s*inherit",
    "token": r"github\.token|GITHUB_TOKEN|ACTIONS_RUNTIME_TOKEN|ACTIONS_ID_TOKEN|id-token",
    "permissions": r"(^|\s)permissions\s*:",
    "environment": r"(^|\s)environment\s*:",
    "su-kien-dac-quyen": r"pull_request_target|workflow_run|issue_comment|repository_dispatch",
    "lenh-day-ky-phat-hanh": r"git\s+push|gh\s+release|gh\s+api|gh\s+pr\s+merge|wrangler|signtool|minisign|signpath"
    r"|npm\s+publish|cargo\s+publish|docker\s+push|twine\s+upload|dotnet\s+nuget\s+push|azuresigntool",
    "ghi-mang": r"curl[^\n]*\s-X\s*(POST|PUT|PATCH|DELETE)|curl[^\n]*\s(--data|-d|--upload-file|-T)\s",
    "chen-du-lieu-pr": r"github\.event\.|github\.head_ref|inputs\.",
    "ghi-ngoai": r"GITHUB_ENV|GITHUB_PATH|persist-credentials\s*:\s*true",
}
JOB_FIXED = ("permissions", "environment", "secrets", "uses", "container", "services")
TOP_FIXED = ("permissions", "env", "defaults")
ON_FREE = ("paths", "paths-ignore")


class KhongQuyetDuoc(Exception):
    pass


def nhay_cam(paths: list[str]) -> dict[str, str]:
    """Gọi lớp lọc tên tệp gốc để không nhân đôi danh sách ADR-0005 2.3."""
    if not paths:
        return {}
    r = subprocess.run(["bash", str(KIEM), "--tep-nhay-cam"], input="\n".join(paths) + "\n",
                       capture_output=True, text=True)
    if r.returncode not in (0, 1):
        raise KhongQuyetDuoc(f"kiem-tai-khoan-may.sh --tep-nhay-cam thoát {r.returncode}")
    out = {}
    for line in r.stdout.splitlines():
        m = re.match(r"^NHẠY CẢM \((.+?)\): (.+)$", line)
        if m:
            out[m.group(2)] = m.group(1)
    return out


def doc(root: Path | None, rel: str) -> str | None:
    if root is None:
        return None
    p = root / rel
    return p.read_text(encoding="utf-8") if p.is_file() else None


def dem(text: str) -> dict[str, int]:
    return {k: len(re.findall(v, text, re.I | re.M)) for k, v in DANGER.items()}


def tai_yaml(text: str, rel: str):
    try:
        import yaml  # PyYAML có sẵn trên ubuntu-latest và máy agent
    except ImportError as e:
        raise KhongQuyetDuoc("thiếu PyYAML") from e
    try:
        d = yaml.load(text, Loader=yaml.BaseLoader)  # BaseLoader: giữ `on` là chuỗi, không đổi thành True
    except yaml.YAMLError as e:
        raise KhongQuyetDuoc(f"{rel}: YAML hỏng ({e.__class__.__name__})") from e
    if not isinstance(d, dict):
        raise KhongQuyetDuoc(f"{rel}: YAML không phải ánh xạ")
    return d


def cac_uses(node) -> list[str]:
    out = []
    if isinstance(node, dict):
        for k, v in node.items():
            if k == "uses" and isinstance(v, str):
                out.append(v.strip())
            else:
                out.extend(cac_uses(v))
    elif isinstance(node, list):
        for v in node:
            out.extend(cac_uses(v))
    return out


def chuan_on(on):
    if isinstance(on, str):
        return {on: {}}
    if isinstance(on, list):
        return {k: {} for k in on}
    return on if isinstance(on, dict) else {}


def lint(head_root: Path, rel: str) -> str | None:
    for tool, args in (("actionlint", ["-no-color"]), ("zizmor", ["--offline", "--no-progress"])):
        exe = shutil.which(tool)
        if not exe:
            raise KhongQuyetDuoc(f"thiếu {tool} trên PATH (bản ghim sha256, ADR-0013 2.2) - không xếp làn A khi chưa lint")
        r = subprocess.run([exe, *args, str(head_root / rel)], capture_output=True, text=True, cwd=head_root)
        if r.returncode != 0:
            return f"{tool} không đạt"
    return None


def xep_workflow(rel: str, base: str | None, head: str | None, head_root: Path | None) -> str | None:
    """Trả None = làn A; chuỗi = lý do làn B."""
    ten = Path(rel).name
    if base is None:
        return "workflow MỚI (thêm tệp) - làn B"
    if head is None:
        return None if PAUSED.search(ten) else "xoá workflow không thuộc nền tảng đã dừng (ADR-0009)"
    b, h = tai_yaml(base, rel), tai_yaml(head, rel)
    for k in TOP_FIXED:
        if b.get(k) != h.get(k):
            return f"đổi `{k}` cấp tệp"
    ob, oh = chuan_on(b.get("on")), chuan_on(h.get("on"))
    if set(ob) != set(oh):
        return "đổi sự kiện kích hoạt `on`"
    for ev in ob:
        vb = {k: v for k, v in (ob[ev] or {}).items() if k not in ON_FREE} if isinstance(ob[ev], dict) else ob[ev]
        vh = {k: v for k, v in (oh[ev] or {}).items() if k not in ON_FREE} if isinstance(oh[ev], dict) else oh[ev]
        if vb != vh:
            return f"đổi bộ lọc `on.{ev}` ngoài paths/paths-ignore"
    jb, jh = b.get("jobs") or {}, h.get("jobs") or {}
    if not isinstance(jb, dict) or not isinstance(jh, dict):
        raise KhongQuyetDuoc(f"{rel}: `jobs` không phải ánh xạ")
    for jid, job in jb.items():
        if jid not in jh:
            if not isinstance(job, dict) or "environment" in job or not PAUSED.search(jid + str(job.get("name", ""))):
                return f"xoá job `{jid}` (chỉ được xoá job nền tảng đã dừng, không có environment)"
    for jid, job in jh.items():
        if not isinstance(job, dict):
            raise KhongQuyetDuoc(f"{rel}: job `{jid}` không phải ánh xạ")
        old = jb.get(jid)
        if old is None:
            for k in JOB_FIXED:
                if k in job:
                    return f"job MỚI `{jid}` khai `{k}`"
        else:
            if "environment" in old or "environment" in job:
                if old != job:
                    return f"sửa job có `environment` (`{jid}` - phát hành/deploy)"
            for k in JOB_FIXED:
                if old.get(k) != job.get(k):
                    return f"job `{jid}` đổi `{k}`"
    uses_b = set(cac_uses(b))
    for u in cac_uses(h):
        if u.startswith("./"):
            if u not in uses_b:
                return f"thêm action cục bộ mới `{u}`"
            continue
        ref = u.rsplit("@", 1)[-1] if "@" in u else ""
        if not SHA40.match(ref):
            return f"action không ghim SHA: `{u}`"
        if u not in uses_b:
            return f"thêm action/đổi SHA `{u}` (Dependabot đi ADR-0004)"
    cb, ch = dem(base), dem(head)
    for k in DANGER:
        if ch[k] > cb[k]:
            return f"tăng chuỗi nguy hiểm `{k}` ({cb[k]} ⇒ {ch[k]})"
    if head_root is None:
        raise KhongQuyetDuoc("không có bản head để lint")
    return lint(head_root, rel)


def xep_gitleaksignore(base: str | None, head: str | None, git_dir: Path) -> str | None:
    if head is None:
        return "xoá .gitleaksignore"
    lb = (base or "").splitlines()
    lh = head.splitlines()
    them, xoa = [], []
    for op in difflib.ndiff(lb, lh):
        if op.startswith("+ "):
            them.append(op[2:])
        elif op.startswith("- "):
            xoa.append(op[2:])
    if xoa:
        return f"xoá/sửa {len(xoa)} dòng cũ"
    for line in them:
        s = line.strip()
        if not s or s.startswith("#"):
            continue
        m = LEAK_LINE.match(s)
        if not m:
            return "dòng mới sai dạng <sha40>:<tệp>:<luật>:<dòng>"
        if not LEAK_RULE_OK.match(m.group(3)):
            return f"luật `{m.group(3)}` không thuộc nhóm chung - làn B + phiếu XK nếu là khoá thật"
        r = subprocess.run(["git", "-C", str(git_dir), "cat-file", "-e", f"{m.group(1)}^{{commit}}"],
                           capture_output=True)
        if r.returncode != 0:
            return f"commit {m.group(1)[:12]} không có trong lịch sử (fetch-depth 0?)"
    return None


def xep(rel: str, ly_do: str, base_root: Path | None, head_root: Path | None, git_dir: Path) -> str | None:
    base, head = doc(base_root, rel), doc(head_root, rel)
    if WORKFLOW.match(rel) and ly_do == "workflow/cổng kiểm":
        return xep_workflow(rel, base, head, head_root)
    if DOC_MD.match(rel) and ly_do == "phát hành/ký/updater" and not rel.startswith(".standards/"):
        return None if head is not None else "xoá tài liệu phát hành"
    if Path(rel).name == ".gitleaksignore" and ly_do == "cấu hình cổng":
        return xep_gitleaksignore(base, head, git_dir)
    return f"{ly_do} - luôn làn B"


def lay_pr(so: str, repo: str | None, tmp: Path) -> tuple[list[str], Path, Path]:
    repo_args = ["--repo", repo] if repo else []
    r = subprocess.run(["gh", "pr", "view", so, *repo_args, "--json", "files,baseRefOid,headRefOid,headRepository,"
                        "headRepositoryOwner"], capture_output=True, text=True)
    if r.returncode != 0:
        raise KhongQuyetDuoc("không đọc được PR")
    d = json.loads(r.stdout)
    if not repo:
        r2 = subprocess.run(["gh", "repo", "view", "--json", "nameWithOwner", "-q", ".nameWithOwner"],
                            capture_output=True, text=True)
        repo = r2.stdout.strip()
    files = [f["path"] for f in d.get("files", [])]
    base_root, head_root = tmp / "base", tmp / "head"
    for rel in nhay_cam(files):
        if ".." in Path(rel).parts or rel.startswith("/"):
            raise KhongQuyetDuoc("đường dẫn tệp có `..` hoặc tuyệt đối")
        for root, ref in ((base_root, d["baseRefOid"]), (head_root, d["headRefOid"])):
            r3 = subprocess.run(["gh", "api", "-H", "Accept: application/vnd.github.raw",
                                 f"repos/{repo}/contents/{rel}?ref={ref}"], capture_output=True)
            if r3.returncode == 0:
                p = root / rel
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_bytes(r3.stdout)
            elif b"Not Found" not in r3.stdout + r3.stderr:
                raise KhongQuyetDuoc(f"không tải được {rel}@{ref[:12]}")
    return files, base_root, head_root


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--pr")
    ap.add_argument("--repo")
    ap.add_argument("--base", type=Path)
    ap.add_argument("--head", type=Path)
    ap.add_argument("--git", type=Path, default=Path.cwd(), help="thư mục git để đối chiếu sha (.gitleaksignore)")
    a = ap.parse_args()
    try:
        with tempfile.TemporaryDirectory() as t:
            if a.pr:
                if not re.fullmatch(r"[0-9]+", a.pr):
                    raise KhongQuyetDuoc("--pr phải là số")
                files, base_root, head_root = lay_pr(a.pr, a.repo, Path(t))
            elif a.base and a.head:
                files = [l.strip().removeprefix("./") for l in sys.stdin if l.strip()]
                base_root, head_root = a.base, a.head
            else:
                ap.error("cần --pr <số> hoặc --base + --head")
            if not files:
                raise KhongQuyetDuoc("không có tệp nào ở đầu vào")
            if any(".." in Path(f).parts or f.startswith("/") for f in files):
                raise KhongQuyetDuoc("đường dẫn tệp có `..` hoặc tuyệt đối")
            nc = nhay_cam(files)
            if not nc:
                print(f"kiem-lan-a: {len(files)} tệp, không tệp nhạy cảm - luồng ADR-0005 2.2 thường.")
                return 0
            b = 0
            for rel, ly_do in nc.items():
                why = xep(rel, ly_do, base_root, head_root, a.git)
                if why is None:
                    print(f"LÀN A ({ly_do}): {rel}")
                else:
                    print(f"LÀN B ({why}): {rel}")
                    b += 1
    except KhongQuyetDuoc as e:
        print(f"kiem-lan-a: KHÔNG QUYẾT ĐƯỢC - {e} - coi như làn B (fail-closed).", file=sys.stderr)
        return 2
    if b:
        print(f"kiem-lan-a: {b}/{len(nc)} tệp nhạy cảm thuộc làn B - chờ chủ dự án (ADR-0005 2.3).")
        return 1
    print(f"kiem-lan-a: {len(nc)} tệp nhạy cảm đều làn A - được Approve thay khi đủ rào chắn ADR-0013 2.4 "
          "(đọc toàn diff + rà độc lập + bình luận PR + hậu kiểm).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
