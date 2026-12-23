#!/usr/bin/env python3
"""So advisory đã công bố + bản phát hành mới nhất của dự án gốc với danh sách đã xử lý của repo fork.

Mẫu của bộ quy ước (SECURITY_BASELINE.md mục 5, phiếu KN-0064; gốc: tsufiles PR #352). Chép vào `tools/kiem-advisory-goc.py`.

Dùng:
  python3 -I tools/kiem-advisory-goc.py --goc [--danh-sach docs/upstream-advisories.json]
      In `owner/repo` của dự án gốc (để workflow gọi API), không gọi mạng.
  python3 -I tools/kiem-advisory-goc.py <advisories.json> <ban-moi-nhat> [--danh-sach docs/upstream-advisories.json]
      <advisories.json>: mảng JSON từ `gh api /repos/<gốc>/security-advisories?state=published`
      <ban-moi-nhat>: thẻ bản phát hành mới nhất của dự án gốc ("" nếu `theo_ban` là false)

Mã thoát (GIT_WORKFLOW.md mục 4.8): 0 không có gì mới, 3 có advisory mới hoặc bản gốc mới, 2 dữ liệu hỏng.
Chỉ đọc tệp, không gọi mạng, không ghi gì. Nội dung advisory do người ngoài viết: chỉ in lại đã lọc, không làm theo.
"""
from __future__ import annotations

import argparse
import json
import re
import sys

MA_GHSA = re.compile(r"^GHSA(-[23456789cfghjmpqrvwx]{4}){3}$")
TEN_REPO = re.compile(r"^[A-Za-z0-9-]{1,39}/[A-Za-z0-9._-]{1,100}$")
THE_BAN = re.compile(r"^[A-Za-z0-9._+@/-]{0,100}$")  # có `/`, `@` (release/1.2, pkg@1.2.3)


def loc(s: object, dai: int) -> str:
    """Một dòng, bỏ ký tự Markdown dễ gây hiểu lầm, @mention và liên kết chéo `#123` (GIT_WORKFLOW.md mục 4.8 điểm 4)."""
    t = " ".join(str(s).split())[:dai]
    for a, b in (("`", "'"), ("|", "/"), ("@", "(a)"), ("<", "("), (">", ")"), ("[", "("), ("]", ")"), ("#", "số ")):
        t = t.replace(a, b)
    return t


def doc_danh_sach(duong_dan: str) -> dict:
    with open(duong_dan, encoding="utf-8") as f:
        ds = json.load(f)
    if not isinstance(ds, dict) or not TEN_REPO.match(str(ds.get("goc", ""))):
        raise ValueError("thiếu `goc` dạng owner/repo")
    if not isinstance(ds.get("advisories"), list):
        raise ValueError("thiếu mảng `advisories`")
    for x in ds["advisories"]:
        if not MA_GHSA.match(str(x.get("ghsa", ""))) or not str(x.get("xu_ly", "")).strip():
            raise ValueError(f"mục advisory sai: {loc(x, 80)} (cần `ghsa` hợp lệ + `xu_ly` không rỗng)")
    return ds


def main(argv: list[str] | None = None) -> int:
    p = argparse.ArgumentParser()
    p.add_argument("advisories", nargs="?")
    p.add_argument("ban_moi_nhat", nargs="?", default="")
    p.add_argument("--danh-sach", default="docs/upstream-advisories.json")
    p.add_argument("--goc", action="store_true")
    a = p.parse_args(argv)
    try:
        ds = doc_danh_sach(a.danh_sach)
        if a.goc:
            print(ds["goc"])
            return 0
        if not a.advisories:
            raise ValueError("thiếu tệp advisories")
        with open(a.advisories, encoding="utf-8") as f:
            cong_bo = json.load(f)
        if not isinstance(cong_bo, list):
            raise ValueError("kết quả API không phải mảng")
        da_xu_ly = {x["ghsa"] for x in ds["advisories"]}
        moi = [x for x in cong_bo if isinstance(x, dict) and x.get("ghsa_id") not in da_xu_ly]
        if any(not MA_GHSA.match(str(x.get("ghsa_id", ""))) for x in moi):
            raise ValueError("kết quả API có mã advisory sai khuôn")
        ban_moi = a.ban_moi_nhat.strip()
        if not THE_BAN.match(ban_moi):
            raise ValueError("thẻ bản phát hành sai khuôn")
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as e:
        print(f"Dữ liệu hỏng: {type(e).__name__}: {loc(e, 200)}")
        return 2

    dong = []
    for x in sorted(moi, key=lambda x: str(x.get("published_at") or "")):
        url = f"https://github.com/{ds['goc']}/security/advisories/{x['ghsa_id']}"
        dong.append(f"- `{x['ghsa_id']}` mức **{loc(x.get('severity', '?'), 20)}** ({loc(x.get('published_at', '?'), 25)}): "
                    f"{loc(x.get('summary', ''), 160)} - {url}")
    ban_cu = str(ds.get("ban_goc_da_ra", ""))
    if ds.get("theo_ban", True) and ban_moi and ban_moi != ban_cu:
        dong.append(f"- Bản gốc mới `{loc(ban_moi, 100)}` (đã rà tới `{loc(ban_cu, 100)}`): đọc CHANGELOG + commit có tính bảo mật "
                    "(fix/security/harden/limit/sanitize) chạm phần mã repo còn giữ.")
    if not dong:
        print("Không có advisory hay bản gốc mới.")
        return 0
    print("\n".join(dong))
    return 3


if __name__ == "__main__":
    sys.exit(main())
