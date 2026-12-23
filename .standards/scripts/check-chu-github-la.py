#!/usr/bin/env python3
r"""check-chu-github-la.py - chặn dùng `tsumind/` làm CHỦ trên GitHub (PACKAGING.md mục 8, HD-0249).

Tài khoản GitHub `Tsumind` thuộc người khác: lệnh cài, `uses:` hay image trỏ tới đó là chạy mã của họ. Đúng là `tsumind-org/`.
Không bắt: nhãn Scoop cục bộ `scoop install tsumind/<gói>`, gói npm `@tsumind/*`, `tsumind-org/...`, `tsumind-dev/...`, miền `tsumind.com`.
Miễn trừ: chỉ trong *.md, khi `MUST NOT` hoặc `KHÔNG BAO GIỜ` đứng TRƯỚC địa chỉ trong cùng một câu; in LƯU Ý số dòng được miễn.
Quét tệp git theo dõi, trừ `.standards/`, `logs/`, chính tệp này và bài thử.

Dùng: python3 -I check-chu-github-la.py [--root THƯ_MỤC]. Mã thoát: 0 đạt, 1 vi phạm, 2 lỗi dùng.
"""
import argparse
import re
import subprocess
import sys
from pathlib import Path

LA = re.compile(
    r"(?:github(?:usercontent)?\.com[/:](?:(?:repos|orgs|users)/)?|\bghcr\.io/|\bgithub:)tsumind/"
    r"|(?<![\w@./-])tsumind/(?:homebrew-)?tap\b"
    r"|\b(?:uses|repository):\s*[\"']?tsumind/"
    r"|\bgh\s+repo\s+(?:clone|fork|view)\s+[\"']?tsumind/"
    r"|\bbrew\s+(?:tap|install|upgrade|reinstall|uninstall)(?:\s+-[\w-]+)*\s+[\"']?tsumind/",
    re.I,
)
CAM = re.compile(r"MUST NOT|KHÔNG BAO GIỜ")
HET_CAU = re.compile(r"[.!?;]\s+(?=[`*\"'(]*[A-ZÀÁÂÃÈÉÊÌÍÒÓÔÕÙÚÝĂĐĨŨƠƯẠ-Ỹ])")
BO_QUA = {"scripts/check-chu-github-la.py", "scripts/test-check-chu-github-la.py"}


def xet(dong, md):
    """'sach' | 'mien' | 'vi-pham' cho một dòng."""
    if not LA.search(dong):
        return "sach"
    if not md:
        return "vi-pham"
    for cau in HET_CAU.split(dong):
        m = LA.search(cau)
        if m and not CAM.search(cau, 0, m.start()):
            return "vi-pham"
    return "mien"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".")
    goc = Path(ap.parse_args().root)
    r = subprocess.run(["git", "-C", str(goc), "grep", "-zlIiF", "tsumind/", "--", ".", ":!.standards", ":!logs"], capture_output=True, text=True)
    if r.returncode > 1:
        print(f"lỗi git grep: {r.stderr.strip()[:200]}")
        return 2
    vp = mien = 0
    for ten in filter(None, r.stdout.split("\0")):
        p = goc / ten
        if ten in BO_QUA or not p.is_file():
            continue
        for i, d in enumerate(p.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
            kq = xet(d, ten.lower().endswith((".md", ".mdx")))
            mien += kq == "mien"
            if kq == "vi-pham":
                vp += 1
                print(f"VI PHẠM {ten}:{i}: {d.strip()[:120]}")
    if mien:
        print(f"LƯU Ý {mien} dòng câu cấm trong tài liệu được miễn")
    return 1 if vp else 0


if __name__ == "__main__":
    sys.exit(main())
