#!/usr/bin/env python3
"""check-gradle-wrapper.py - wrapper Gradle trong repo phải là bản chính thức và ghim checksum bản phân phối
(SECURITY_BASELINE.md mục 5, phiếu XD-U6WQK).

Mỗi `**/gradle/wrapper/gradle-wrapper.properties` git theo dõi:
  1. `MUST` có `distributionSha256Sum=<64 hex>`: thiếu dòng này thì wrapper tải và chạy bất cứ thứ gì máy chủ trả về.
  2. Có `gradle-wrapper.jar` git theo dõi cạnh nó ⇒ với `--mang`, sha256 của jar `MUST` khớp tệp Gradle công bố
     `https://services.gradle.org/distributions/gradle-<ver>-wrapper.jar.sha256` (jar trong mẫu Flutter từng lệch, 13/12/2026).
     Lấy jar chính thức: `https://raw.githubusercontent.com/gradle/gradle/v<ver>/gradle/wrapper/gradle-wrapper.jar`.

Cách dùng: check-gradle-wrapper.py [--root <repo>] [--mang]
Đầu ra: `TRUOT <tệp>: ...` hoặc `LUU Y <tệp>: ...`. Mã thoát: 0 đạt, 1 có lỗi.
"""
import argparse
import hashlib
import os
import re
import subprocess
import sys
import urllib.request

VER = re.compile(r'distributionUrl=.*gradle-([0-9][0-9A-Za-z.\-]*?)-(?:all|bin)\.zip')
SUM = re.compile(r'^distributionSha256Sum=[0-9a-f]{64}\s*$', re.M)


def tep_git(root: str) -> list:
    r = subprocess.run(['git', '-C', root, 'ls-files', '-z'], capture_output=True)
    if r.returncode != 0:
        return []
    return [p for p in r.stdout.decode('utf-8', 'replace').split('\0') if p]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument('--root', default='.')
    ap.add_argument('--mang', action='store_true')
    a = ap.parse_args()
    files = set(tep_git(a.root))
    loi = 0
    for props in sorted(p for p in files if p.endswith('gradle/wrapper/gradle-wrapper.properties')):
        noi_dung = open(os.path.join(a.root, props), encoding='utf-8', errors='replace').read()
        if not SUM.search(noi_dung):
            print(f'TRUOT {props}: thiếu distributionSha256Sum (lấy từ https://services.gradle.org/distributions/gradle-<ver>-<all|bin>.zip.sha256)')
            loi += 1
        jar = props[: -len('.properties')] + '.jar'
        if jar not in files or not a.mang:
            continue
        m = VER.search(noi_dung)
        if not m:
            print(f'TRUOT {props}: không đọc được phiên bản Gradle từ distributionUrl')
            loi += 1
            continue
        ver = m.group(1)
        url = f'https://services.gradle.org/distributions/gradle-{ver}-wrapper.jar.sha256'
        try:
            with urllib.request.urlopen(url, timeout=20) as r:
                mong = r.read().decode().strip().split()[0]
        except Exception as e:  # mạng lỗi thì không kết luận
            print(f'LUU Y {jar}: không tải được {url} ({e.__class__.__name__}) - chưa đối chiếu jar')
            continue
        thuc = hashlib.sha256(open(os.path.join(a.root, jar), 'rb').read()).hexdigest()
        if thuc != mong:
            print(f'TRUOT {jar}: không phải jar Gradle {ver} chính thức (đang {thuc[:12]}..., công bố {mong[:12]}...)')
            loi += 1
    return 1 if loi else 0


if __name__ == '__main__':
    sys.exit(main())
