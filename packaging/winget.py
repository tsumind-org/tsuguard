#!/usr/bin/env python3
"""Soạn và nộp manifest winget `tsumind.TsuGuard` cho một bản ĐÃ công bố (PACKAGING.md mục 3, 7).

  python3 -I packaging/winget.py soan <phiên bản> --ra <thư mục>   # chỉ đọc mạng: tải SHA256SUMS.txt, ghi ba tệp YAML
  python3 -I packaging/winget.py nop  <phiên bản>                  # CHỦ DỰ ÁN chạy: mở PR công khai vào microsoft/winget-pkgs

`nop` dùng tài khoản nguyentrangtinhsu qua `gh auth token` (không đổi tài khoản active, không in token), hỏi lại trước khi ghi.
"""
import argparse
import base64
import json
import os
import pathlib
import re
import subprocess
import sys
import time
import urllib.request

ID = "tsumind.TsuGuard"
REPO = "tsumind-org/tsuguard"
WEB = "https://guard.tsumind.com"
UP = "microsoft/winget-pkgs"
TAI_KHOAN = "nguyentrangtinhsu"
MV = "1.12.0"
# Dòng gợi ý lược đồ winget khuyến nghị ở đầu manifest; viết nguyên văn để cổng mạng nhận ra (không phải kết nối).
LUOC_DO = {
    "version": "https://aka.ms/winget-manifest.version.1.12.0.schema.json",
    "installer": "https://aka.ms/winget-manifest.installer.1.12.0.schema.json",
    "defaultLocale": "https://aka.ms/winget-manifest.defaultLocale.1.12.0.schema.json",
}


def soan(ban: str, sums: str, ngay: str) -> dict:
    """Trả {tên tệp: nội dung}. `sums` là SHA256SUMS.txt, `ngay` dạng YYYY-MM-DD."""
    if not re.fullmatch(r"\d{2}\.[1-9]\d?\.[0-3]\d{3}", ban):
        raise ValueError(f"phiên bản {ban} lệch khuôn YY.M.DDNN")
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", ngay):
        raise ValueError(f"ngày {ngay} sai khuôn")
    tep = f"tsuguard_{ban}_windows-x64-setup.exe"
    bam = [d.split()[0] for d in sums.splitlines() if d.split()[1:] and d.split()[1].lstrip("*") == tep]
    if len(bam) != 1 or not re.fullmatch(r"[0-9a-f]{64}", bam[0]):
        raise ValueError(f"SHA256SUMS.txt không có đúng một dòng cho {tep}")

    def yaml(loai, dong):
        dau = [f"# yaml-language-server: $schema={LUOC_DO[loai]}", "", f"PackageIdentifier: {ID}", f"PackageVersion: {ban}"]
        return "\n".join(dau + dong + [f"ManifestType: {loai}", f"ManifestVersion: {MV}", ""])

    return {
        f"{ID}.yaml": yaml("version", ["DefaultLocale: vi-VN"]),
        f"{ID}.installer.yaml": yaml("installer", [
            "InstallerType: nullsoft", "Scope: user", "UpgradeBehavior: install", f"ReleaseDate: {ngay}",
            "AppsAndFeaturesEntries:", "- DisplayName: Tsu Guard", "  Publisher: TsuMIND", "  ProductCode: Tsu Guard",
            "Installers:", "- Architecture: x64",
            f"  InstallerUrl: https://github.com/{REPO}/releases/download/v{ban}/{tep}",
            f"  InstallerSha256: {bam[0].upper()}"]),
        f"{ID}.locale.vi-VN.yaml": yaml("defaultLocale", [
            "PackageLocale: vi-VN", "Publisher: TsuMIND", "PublisherUrl: https://tsumind.com",
            f"PublisherSupportUrl: {WEB}/security/", f"PrivacyUrl: {WEB}/privacy/", "PackageName: Tsu Guard", f"PackageUrl: {WEB}",
            "License: AGPL-3.0-only", f"LicenseUrl: {WEB}/terms/",
            "ShortDescription: Chặn khoá API, token và khoá riêng trước khi chúng rời máy qua commit, push, phát hành hay trợ lý AI.",
            "Moniker: tsuguard", "Tags:", "- git", "- secret-scanning", "- security", "- wsl", f"ReleaseNotesUrl: {WEB}/changelog/"]),
    }


def tai_ban(ban: str) -> dict:
    def tai(url):
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "tsuguard-winget"}), timeout=60) as r:
            return r.read().decode()
    sums = tai(f"https://github.com/{REPO}/releases/download/v{ban}/SHA256SUMS.txt")
    ngay = json.loads(tai(f"https://api.github.com/repos/{REPO}/releases/tags/v{ban}"))["published_at"][:10]
    return soan(ban, sums, ngay)


def gh(phuong_thuc, duong, than=None, bo_404=False):
    """Gọi GitHub API bằng gh (token ở biến GH_TOKEN của tiến trình này)."""
    lenh = ["gh", "api", "-X", phuong_thuc, duong] + (["--input", "-"] if than is not None else [])
    r = subprocess.run(lenh, input=json.dumps(than) if than is not None else None, capture_output=True, text=True)
    if r.returncode:
        if bo_404 and "HTTP 404" in r.stderr:
            return None
        raise SystemExit(f"[winget] {phuong_thuc} {duong} lỗi: {r.stderr.strip()[:300]}")
    return json.loads(r.stdout) if r.stdout.strip() else {}


def nop(ban: str):
    tep = tai_ban(ban)
    r = subprocess.run(["gh", "auth", "token", "--user", TAI_KHOAN], capture_output=True, text=True)
    if r.returncode or not r.stdout.strip():
        raise SystemExit(f"[winget] gh chưa đăng nhập tài khoản {TAI_KHOAN}")
    os.environ["GH_TOKEN"] = r.stdout.strip()
    if gh("GET", "user")["login"] != TAI_KHOAN:
        raise SystemExit("[winget] token không phải của tài khoản đóng gói")
    goc = "manifests/t/tsumind/TsuGuard"
    tim = gh("GET", f"search/issues?q=repo:{UP}+is:pr+is:open+in:title+%22{ID}%22")["items"]
    if tim:
        raise SystemExit(f"[winget] đã có PR đang mở: {tim[0]['html_url']}")
    if gh("GET", f"repos/{UP}/contents/{goc}/{ban}", bo_404=True) is not None:
        raise SystemExit(f"[winget] {ban} đã có trong {UP}")
    moi = gh("GET", f"repos/{UP}/contents/{goc}", bo_404=True) is None
    tieu_de = f"{'New package' if moi else 'New version'}: {ID} version {ban}"
    print(f"[winget] Sẽ mở PR CÔNG KHAI vào {UP}: {tieu_de} (tài khoản {TAI_KHOAN})")
    if input("Gõ 'nop' để nộp: ").strip() != "nop":
        raise SystemExit("[winget] đã huỷ, chưa ghi gì")
    fork = f"{TAI_KHOAN}/winget-pkgs"
    if gh("GET", f"repos/{fork}", bo_404=True) is None:
        gh("POST", f"repos/{UP}/forks", {"default_branch_only": True})
        for _ in range(30):
            if gh("GET", f"repos/{fork}/branches/master", bo_404=True):
                break
            time.sleep(10)
    # Dựng trên master hiện có của fork: PR chỉ thêm tệp manifest nên không cần đồng bộ (đồng bộ đòi scope workflow).
    nen = gh("GET", f"repos/{fork}/git/ref/heads/master")["object"]["sha"]
    cay = []
    for ten, nd in tep.items():
        b = gh("POST", f"repos/{fork}/git/blobs", {"content": base64.b64encode(nd.encode()).decode(), "encoding": "base64"})
        cay.append({"path": f"{goc}/{ban}/{ten}", "mode": "100644", "type": "blob", "sha": b["sha"]})
    t = gh("POST", f"repos/{fork}/git/trees", {"base_tree": nen, "tree": cay})
    c = gh("POST", f"repos/{fork}/git/commits", {"message": tieu_de, "tree": t["sha"], "parents": [nen]})
    nhanh = f"{ID}-{ban}"
    if gh("GET", f"repos/{fork}/git/ref/heads/{nhanh}", bo_404=True) is None:
        gh("POST", f"repos/{fork}/git/refs", {"ref": f"refs/heads/{nhanh}", "sha": c["sha"]})
    else:
        raise SystemExit(f"[winget] nhánh {nhanh} đã có ở {fork} mà chưa có PR mở; xem lại nhánh đó trước")
    than = (f"Release: https://github.com/{REPO}/releases/tag/v{ban}\n\nTsu Guard is a per-user NSIS installer (no elevation). "
            "`InstallerSha256` comes from the `SHA256SUMS.txt` published with the release; build provenance is attested by GitHub.")
    pr = gh("POST", f"repos/{UP}/pulls", {"title": tieu_de, "head": f"{TAI_KHOAN}:{nhanh}", "base": "master", "body": than})
    print(f"[winget] xong: {pr['html_url']}")


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("viec", choices=["soan", "nop"])
    p.add_argument("ban")
    p.add_argument("--ra", type=pathlib.Path)
    a = p.parse_args(argv)
    if a.viec == "nop":
        return nop(a.ban)
    if not a.ra:
        p.error("soan cần --ra <thư mục>")
    a.ra.mkdir(parents=True, exist_ok=True)
    for ten, nd in tai_ban(a.ban).items():
        (a.ra / ten).write_text(nd, encoding="utf-8", newline="\n")
        print(a.ra / ten)


if __name__ == "__main__":
    sys.exit(main())
