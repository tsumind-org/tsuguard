#!/usr/bin/env python3
r"""check-lien-ket-github.py - dò liên kết/địa chỉ tới repo/Org GitHub CỦA HỆ trên bề mặt người dùng thấy (PRODUCT_POLICY.md mục 3.10,
ADR-0036, phiếu HD-0220 - chủ dự án 16/12/2026: gỡ mọi liên kết, nút dẫn tới repo/Org GitHub khỏi sản phẩm; giữ repo Public; giữ URL
lớp máy mà updater/winget/Scoop cần và giữ công khai khối lệnh cài sao chép được).

Cách dùng:
    python3 -I check-lien-ket-github.py [--root THƯ_MỤC] [--chu TÊN]... [--bo-qua GLOB]... [--han YYYYMMDD]

Quét tệp git theo dõi (không có git ⇒ duyệt thư mục). Tệp được xét (bề mặt người dùng thấy hoặc mã sinh ra nó):
  - mã giao diện/web/app: *.html *.htm *.astro *.tsx *.jsx *.ts *.js *.mjs *.cjs *.vue *.svelte *.mdx *.dart *.kt *.java *.cs *.xaml
    *.axaml *.swift *.rs *.cpp *.h *.hpp *.rc; bộ cài: *.iss *.nsi *.nsh *.wxs (`AppSupportURL` hiện trong "Apps & features");
  - chuỗi app: *.arb, *.resx, `res/values*/strings.xml`, *.json dưới thư mục `l10n/ i18n/ locales/ locale/ lang/ messages/`;
  - nội dung website/cửa hàng: *.md *.txt dưới thư mục `content/ pages/ src/ public/ site/ web/ website/ store/ fastlane/ metadata/ data/`;
    dữ liệu *.json *.yaml *.yml *.toml dưới `content/ data/ site/ website/ store/ fastlane/ metadata/ public/` (không dưới `assets/`, `.well-known/`;
    không `appsettings*.json`, `version(s)*.json`); mọi `security.txt`.
Không xét: `docs/`, `logs/`, `packaging/` ở GỐC repo (`website/docs/` vẫn xét); `.github/`, `.standards/`, `migrations/`, `node_modules/`,
`.well-known/tsudev/` ở mọi cấp; tệp dữ liệu dưới `.well-known/` (máy đọc, trừ `security.txt`); README/CONTRIBUTING/SECURITY/AGENTS/CLAUDE
(*.md, *.txt) và CHANGELOG* ở mọi cấp; tệp test; tệp khai lớp máy (`package.json`, `tsconfig*.json`, `tauri*.conf.json`, `app-integrity.json`,
`network-egress.json`, `pubspec.yaml`, `Cargo.toml`, `wrangler.toml`...); *.ps1, *.sh, *.py - đó là lớp máy (ADR-0036 mục 2 điểm 2).
Dòng dài hơn 20.000 ký tự (mã đã nén/base64) chỉ xét mẫu A, B (tuyến tính), cổng in LƯU Ý số dòng.

Mỗi dòng khớp là một VI PHẠM (`<chủ>` = mọi org/tài khoản của hệ, mặc định DS_CHU dưới đây, `--chu` thêm):
  A. URL `github.com/[orgs/|sponsors/|users/]<chủ>`, `gist.github.com/<chủ>`, `raw.githubusercontent.com/<chủ>`, `codeload.github.com/<chủ>`,
     `api.github.com/(repos|orgs|users)/<chủ>`, `<chủ>.github.io`.
  B. Chuỗi `<chủ>/<repo>` đứng riêng trong dấu nháy (vd. `repo: 'tsumind-org/tsucwico'`).
  C. URL ghép (LO-0043): `github.com/${...}`, `github.com/' + x`, `github.com/{x}`; chuỗi gốc `"https://github.com"` đứng riêng; hằng tên chủ
     (`ORG = 'tsumind-org'`, `owner: "TsuGameLabs"` - tên có org/owner/chu/account).
Không tính (tự động):
  - dòng chỉ là chú thích trong mã (`//`, `/*`, `* `, `*/`) - không áp cho *.md, *.txt, *.mdx, *.html, *.arb, *.resx;
  - trên dòng KHÔNG có liên kết bấm được (`href`, `<a`, `<Link`, `<https://`, liên kết markdown `](` trong *.md/*.mdx/*.txt, `window.open`, `open(`,
    `launchUrl*`, `openUrl*`, `Launcher.*`, `Process.Start`, `ShellExecute*`, `shell.open`, `startActivity`): URL git/tên bucket/tap
    (`[github.com/]<chủ>/scoop-bucket`, `<chủ>/homebrew-tap`), và URL TẢI TỆP (`raw.githubusercontent.com`, `/releases/[latest/]download/`,
    đuôi `.ps1`/`.sh` ngoài `github.com`) nằm trong đoạn `irm|iwr|curl|wget ... | iex|sh` (PRODUCT_POLICY 3.10 điểm 3, chủ dự án 16/12/2026). URL khác vẫn xét.
    Nút chép lệnh (`onClick={() => copy('...')}`) không phải liên kết.
Miễn trừ theo dòng (đặt trên chính dòng hoặc dòng ngay trước):
  - `GHLINK-MAY: <URL dùng vào việc gì>` - lớp máy (updater, tải tệp, API build), vĩnh viễn; thiếu lý do (< 8 ký tự) = VI PHẠM; dòng có liên
    kết bấm được = VI PHẠM (lớp máy không có liên kết người dùng bấm), kể cả khi dấu đặt ở dòng trước.
  - `GHLINK-EXCEPTION: <lý do> hạn DD/MM/YYYY` - chưa kịp đổi; BẮT BUỘC có hạn, không xa quá 180 ngày; thiếu hạn, quá hạn, hạn sai mẫu = VI PHẠM.
Miễn trừ theo tệp: `.standards-lien-ket-github-bo-qua` ở gốc repo, mỗi dòng `<glob>[ :: <chuỗi>]  # <lý do>`; lý do bắt đầu `máy:` (lớp máy,
vĩnh viễn - CHỈ cho đường dẫn tệp cụ thể, không ký tự đại diện) hoặc có `hạn DD/MM/YYYY` (tạm, <= 180 ngày). Thiếu cả hai, quá hạn, `máy:` với
glob, glob chỉ gồm ký tự đại diện, chuỗi không chứa tên chủ = VI PHẠM.
Không còn ngoại lệ GitHub Sponsors (ADR-0046 mục 2.1). Trang đang chạy kiểm bằng quet-lien-ket-web.py.
Cổng in LƯU Ý số tệp/dòng được miễn (miễn trừ không bao giờ vô hình).

--han YYYYMMDD: trước ngày này có vi phạm ⇒ mã 3 (LƯU Ý); từ ngày này ⇒ mã 1 (TRƯỢT). Ngày hôm nay chỉ ghi đè được bằng STANDARDS_TODAY
khi STANDARDS_TEST=1 (kiểm thử).

Mã thoát: 0 đạt, 1 có vi phạm (TRƯỢT), 2 lỗi dùng, 3 có vi phạm nhưng chưa tới --han (LƯU Ý).
"""
from __future__ import annotations

import argparse
import fnmatch
import os
import re
import subprocess
import sys
import unicodedata
from datetime import date
from pathlib import Path, PurePosixPath

DS_CHU = ("tsumind-org", "tsudev-org", "tsudev-tsudev", "tsumind-tsudev", "tsumind-dev", "nguyentrangtinhsu", "TsuGameLabs", "TsuTmyLINK")
LENH_CAI = re.compile(
    r"\bwinget\s+(install|upgrade)\b|\bscoop\s+(install|bucket\s+add)\b|\bapt(-get)?\s+install\b|\b(dnf|yum|zypper)\s+install\b"
    r"|\bbrew\s+(install|tap)\b|\bchoco\s+install\b|\b(irm|iwr|Invoke-RestMethod|Invoke-WebRequest)\b[^|\n]{0,300}\|\s*iex\b|\b(curl|wget)\b[^|\n]{0,300}\|\s*(sudo\s+)?(ba)?sh\b",
    re.I,
)
HREF = re.compile(
    r"(?i:\bhref\b|<a\s|<https?://|\bopen_url\b|\bshell\.open\b|\bShellExecute\w*|\bProcess\.Start\b|\bLaunchUriAsync\b)"
    r"|<Link\b|\bwindow\.open\b|(?<![\w.])open\(|\blaunchUrl\w*|\bopenUrl\w*|\bLauncher\.\w+|\bstartActivity\b|\bIntent\.ACTION_VIEW\b"
)
# URL đi ngay sau lệnh tải trong một lệnh cài (`irm <url> | iex`, `curl -fsSL <url> | sh`): chỉ bỏ đúng URL đó.
MD_LINK = re.compile(r"\]\(")
# Đoạn lệnh cài dạng `tải <url> | chạy`; trong đoạn đó chỉ bỏ URL TẢI TỆP (raw, releases/download, đuôi .ps1/.sh) - trang repo vẫn bị bắt.
DOAN_TAI = re.compile(r"\b(?:irm|iwr|Invoke-RestMethod|Invoke-WebRequest|curl|wget)\b[^|\n]{0,300}\|\s*(?:sudo\s+)?(?:iex|(?:ba)?sh)\b", re.I)
URL_TAI = re.compile(
    r"https?://raw\.githubusercontent\.com/[^\s'\"|]{1,400}|https?://(?:www\.)?github\.com/[^\s'\"|]{1,300}?/releases/(?:latest/)?download/[^\s'\"|]{1,300}"
    r"|https?://(?!(?:www\.)?github\.com/)[^\s'\"|]{1,400}?\.(?:ps1|sh)(?=[\s'\"|]|$)",
    re.I,
)
# 11: chuỗi gốc GitHub đứng riêng (dùng để ghép với hằng khác)
GOC_GH = re.compile(r"[\"'`]https?://(?:www\.)?github\.com/?[\"'`]", re.I)
TOI_DA_DONG = 20_000
URL_GHEP = re.compile(r"github\.com/(?:\$\{|\{|['\"`]\s*\+|['\"`]\s*\.\.|['\"`]\s*\.\s)", re.I)
HAN_MIEN = re.compile(r"\bhạn\s{0,20}:?\s{0,20}(\d{1,2})/(\d{1,2})/(\d{4})(?!\d)", re.I)
HAN_SAI = re.compile(r"(?<!giới )(?<!gioi )\bh[ạa]n\b(?!\s{0,3}(?:chế|mức|che|muc)\b)\D{0,20}(?:\d{1,4}[./\-]\d{1,2}|20\d\d)", re.I)
HAN_TOI_DA_NGAY = 180
TACH_LY_DO = re.compile(r"\s+#\s+")
MAY = re.compile(r"GHLINK-MAY\s*:\s*(.*)")
NGOAI_LE = re.compile(r"GHLINK-EXCEPTION\s*:\s*(.*)")

DUOI_MA = {".html", ".htm", ".astro", ".tsx", ".jsx", ".ts", ".js", ".mjs", ".cjs", ".vue", ".svelte", ".mdx", ".dart", ".kt", ".java",
           ".cs", ".xaml", ".axaml", ".swift", ".rs", ".arb", ".resx", ".iss", ".nsi", ".nsh", ".wxs", ".rc", ".cpp", ".h", ".hpp"}
DUOI_DU_LIEU = {".json", ".yaml", ".yml", ".toml"}
TM_DU_LIEU = {"content", "data", "site", "website", "store", "metadata", "fastlane", "public"}
# Tệp khai lớp máy không bao giờ là bề mặt người dùng thấy.
TEN_MAY = re.compile(r"^(package(-lock)?\.json|tsconfig[\w.-]*\.json|app-integrity\.json|network-egress\.json|tauri[\w.-]*\.conf\.json5?"
                     r"|appsettings[\w.-]*\.json|versions?[\w.-]*\.json|pubspec\.ya?ml|Cargo\.toml|wrangler\.toml|netlify\.toml|vercel\.json|renovate\.json|\.?eslintrc[\w.]*)$", re.I)
TM_CHUOI = {"l10n", "i18n", "locales", "locale", "lang", "messages"}
TM_NOI_DUNG = {"content", "pages", "src", "public", "site", "web", "website", "store", "fastlane", "metadata", "data"}
# Thư mục bỏ ở MỌI cấp; thư mục chỉ bỏ ở GỐC repo (`website/docs/` của Starlight/Docusaurus là trang người dùng xem).
BO_THU_MUC = (".github/", ".standards/", "migrations/", "node_modules/", ".git/", ".well-known/tsudev/")
BO_GOC = ("logs/", "docs/", "packaging/")
# Tài liệu nằm trong repo (đã ở trên GitHub) - bỏ ở mọi cấp, kể cả `website/README.md`.
TEN_BO = re.compile(r"^(README|CONTRIBUTING|SECURITY|CODE_OF_CONDUCT|AGENTS|CLAUDE)([._-][^/]*)?\.(md|txt)$|^CHANGELOG", re.I)
TEST_RE = re.compile(r"(^|/)(tests?|__tests__|test_driver|integration_test)/|[._](test|spec)\.[A-Za-z0-9]+$|(^|/)tests?\.rs$|_tests?\.(rs|dart|py)$")
TOI_DA = 2_000_000
# Dòng chỉ là chú thích trong mã (người dùng không thấy). Không áp cho *.md/*.txt/*.mdx (`* ` là gạch đầu dòng hiển thị).
CHU_THICH = re.compile(r"^\s*(//|/\*|\*/|\*(\s|$)|<!--)")
DUOI_CHU_THICH = DUOI_MA - {".mdx", ".arb", ".resx", ".html", ".htm"}
TEP_BO_QUA = ".standards-lien-ket-github-bo-qua"
so_dai = 0


def mau(chu: list[str]) -> dict[str, re.Pattern]:
    c = "|".join(re.escape(x) for x in chu)
    return {
        "A": re.compile(
            rf"(?<![\w.-])(?:www\.)?(?:github\.com/(?:orgs/|sponsors/|users/)?|gist\.github\.com/|raw\.githubusercontent\.com/|codeload\.github\.com/|api\.github\.com/(?:repos|orgs|users)/)(?:{c})(?![\w-])"
            rf"|(?<![\w.-])(?:{c})\.github\.io(?![\w-])",
            re.I,
        ),
        "B": re.compile(rf"([\"'`])(?:{c})/[\w.-]+/?\1", re.I),
        "C": re.compile(rf"\b(?=\w{{0,40}}(?:org|owner|chu|account))\w{{1,60}}[\"']?\s{{0,5}}[:=]\s{{0,5}}([\"'`])(?:{c})\1", re.I),
        "BUCKET": re.compile(rf"(?:github\.com/)?(?:{c})/(?:scoop-bucket|homebrew-tap)(?:\.git)?(?![\w.-])", re.I),
        "CHU": re.compile(rf"(?<![\w-])(?:{c})(?![\w-])", re.I),
    }


def ds_tep(root: Path) -> list[str]:
    try:
        r = subprocess.run(["git", "-C", str(root), "ls-files", "-z"], capture_output=True, check=True)
        return [p for p in r.stdout.decode("utf-8", "replace").split("\0") if p]
    except (OSError, subprocess.CalledProcessError):
        out = []
        for d, dirs, files in os.walk(root):
            dirs[:] = [x for x in dirs if x not in {".git", "node_modules"}]
            for f in files:
                out.append(Path(d, f).relative_to(root).as_posix())
        return out


def duoc_xet(rel: str) -> bool:
    pp = PurePosixPath(rel)
    ten, duoi, cha = pp.name, pp.suffix.lower(), [x.lower() for x in pp.parts[:-1]]
    if TEN_BO.match(ten) and ten.lower() != "security.txt":
        return False
    p = "/" + rel
    if any(("/" + t) in p for t in BO_THU_MUC) or any(rel.startswith(t) for t in BO_GOC):
        return False
    if TEN_MAY.match(ten):
        return False
    if TEST_RE.search(rel):
        return False
    if ten.lower() == "security.txt":
        return True
    if duoi in DUOI_MA:
        return True
    if duoi == ".json" and any(x in TM_CHUOI for x in cha):
        return True
    if duoi in DUOI_DU_LIEU and any(x in TM_DU_LIEU for x in cha) and ".well-known" not in cha and "assets" not in cha:
        return True
    if ten == "strings.xml" and cha and cha[-1].startswith("values"):
        return True
    if duoi in (".md", ".txt") and any(x in TM_NOI_DUNG for x in cha):
        return True
    return False


def hom_nay() -> str:
    st = os.environ.get("STANDARDS_TODAY", "")
    if os.environ.get("STANDARDS_TEST") == "1" and re.fullmatch(r"[0-9]{8}", st):
        return st
    return date.today().strftime("%Y%m%d")


def han_hop_le(ly_do: str) -> str:
    """'' nếu có hạn đúng mẫu và chưa qua; ngược lại trả lời lỗi."""
    ly_do = unicodedata.normalize("NFC", ly_do)
    if HAN_SAI.search(HAN_MIEN.sub(" ", ly_do)):
        return "hạn sai mẫu (viết `hạn DD/MM/YYYY`)"
    ds = HAN_MIEN.findall(ly_do)
    if not ds:
        return "thiếu `hạn DD/MM/YYYY`"
    hn = hom_nay()
    hom = date(int(hn[:4]), int(hn[4:6]), int(hn[6:]))
    for d, m, y in ds:
        try:
            h = date(int(y), int(m), int(d))
        except ValueError:
            return "ngày hạn không tồn tại"
        if h < hom:
            return "đã quá hạn"
        if (h - hom).days > HAN_TOI_DA_NGAY:
            return f"hạn xa quá {HAN_TOI_DA_NGAY} ngày (miễn trừ tạm phải gần)"
    return ""


def xet_dau(dong: str) -> tuple[bool, str]:
    """(được miễn, lỗi của dấu miễn trừ) cho một dòng có thể mang dấu."""
    m = MAY.search(dong)
    if m and HREF.search(dong[: m.start()]):
        return False, "`GHLINK-MAY:` trên dòng có liên kết bấm được - lớp máy không có liên kết người dùng bấm"
    if m:
        ly_do = re.sub(r"(--!?>|\*/|\}|#>)\s*$", "", m.group(1)).strip()  # `--!>` cũng đóng chú thích HTML (LO-0045)
        return (True, "") if len(ly_do) >= 8 else (False, "`GHLINK-MAY:` thiếu lý do (URL dùng vào việc gì)")
    m = NGOAI_LE.search(dong)
    if m:
        loi = han_hop_le(m.group(1))
        return (True, "") if not loi else (False, f"`GHLINK-EXCEPTION:` {loi}")
    return False, ""


def doc_bo_qua(root: Path, m_chu: re.Pattern) -> tuple[list[str], list[str]]:
    f = root / TEP_BO_QUA
    if not f.is_file() or f.is_symlink():
        return [], []
    globs, loi = [], []
    try:
        noi_dung = f.read_text(encoding="utf-8", errors="replace")
    except OSError as e:
        return [], [f"{TEP_BO_QUA}: không đọc được ({e.strerror})"]
    for i, dong in enumerate(noi_dung.splitlines(), 1):
        dong = dong.strip()
        if not dong or dong.startswith("#"):
            continue
        phan = TACH_LY_DO.split(dong, maxsplit=1)
        g, ly_do = phan[0], (phan[1] if len(phan) > 1 else "").strip()
        if not ly_do:
            loi.append(f"{TEP_BO_QUA}:{i}: miễn trừ thiếu lý do (viết `<glob>  # máy: <lý do>` hoặc `# <lý do> hạn DD/MM/YYYY`): {dong[:160]}")
            continue
        la_may = re.match(r"máy\s*:\s*\S{3,}", unicodedata.normalize("NFC", ly_do), re.I)
        if la_may and re.search(r"[*?\[]", g.partition("::")[0]):
            loi.append(f"{TEP_BO_QUA}:{i}: `máy:` chỉ cho đường dẫn tệp cụ thể; glob có ký tự đại diện phải là miễn trừ tạm có hạn: {dong[:160]}")
            continue
        if not la_may:
            l2 = han_hop_le(ly_do)
            if l2:
                loi.append(f"{TEP_BO_QUA}:{i}: miễn trừ tạm {l2} (lớp máy thì viết `# máy: <lý do>`): {dong[:160]}")
                continue
        mau_g, co_chuoi, chuoi = (x.strip() for x in g.partition("::"))
        if co_chuoi and (not mau_g or not m_chu.search(chuoi)):
            loi.append(f"{TEP_BO_QUA}:{i}: chuỗi miễn trừ phải chứa tên chủ GitHub của hệ: {g[:80]}")
            continue
        if not mau_g.strip("*?/.[]"):
            loi.append(f"{TEP_BO_QUA}:{i}: glob quá rộng (tắt cả cổng) - ghi thư mục/tệp cụ thể: {g[:80]}")
            continue
        globs.append(g)
    return globs, loi


MO_TA = {
    "A": "liên kết tới GitHub của hệ",
    "B": "địa chỉ `<chủ>/<repo>` của hệ",
    "C": "URL GitHub ghép từ hằng/tên chủ",
}


def co_lien_ket(dong: str, la_md: bool) -> bool:
    return bool(HREF.search(dong) or (la_md and MD_LINK.search(dong)))


def vi_pham_dong(dong: str, m: dict[str, re.Pattern], la_md: bool = False) -> str | None:
    """Loại vi phạm của một dòng (sau khi bỏ phần được phép), None nếu sạch."""
    con = dong
    if len(dong) > TOI_DA_DONG:
        # dòng rất dài: chỉ mẫu A, B (tuyến tính) - không để dòng dài thành chỗ giấu liên kết
        return next((k for k in ("A", "B") if m[k].search(dong)), None)
    if not co_lien_ket(dong, la_md):
        # Lệnh cài sao chép được (chủ dự án 16/12/2026): chỉ bỏ URL bucket/tap và URL ngay sau lệnh tải; URL khác trên dòng vẫn xét.
        con = m["BUCKET"].sub(" ", con)
        con = DOAN_TAI.sub(lambda x: URL_TAI.sub(" ", x.group(0)), con)
    for k in ("A", "B"):
        if m[k].search(con):
            return k
    if URL_GHEP.search(con) or m["C"].search(con) or GOC_GH.search(con):
        return "C"
    return None


def quet(root: Path, chu: list[str], bo_qua: list[str]) -> tuple[list[str], int, int]:
    m = mau(chu)
    tep_globs, vi_pham = doc_bo_qua(root, m["CHU"])
    bo_qua = list(bo_qua) + tep_globs
    ca_tep = [g for g in bo_qua if "::" not in g]
    theo_chuoi = [tuple(x.strip() for x in g.split("::", 1)) for g in bo_qua if "::" in g]
    so_tep, so_dong = 0, 0
    global so_dai
    so_dai = 0
    for rel in sorted(ds_tep(root)):
        if not duoc_xet(rel):
            continue
        if any(fnmatch.fnmatch(rel, g) for g in ca_tep):
            so_tep += 1
            continue
        f = root / rel
        try:
            if not f.is_file() or f.is_symlink() or f.stat().st_size > TOI_DA:
                continue
            text = f.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        if not re.search(r"github|" + "|".join(re.escape(x) for x in chu), text, re.I):
            continue
        mien = [c for g, c in theo_chuoi if fnmatch.fnmatch(rel, g)]
        dong_ds = text.splitlines()
        bo_chu_thich = PurePosixPath(rel).suffix.lower() in DUOI_CHU_THICH
        la_md = PurePosixPath(rel).suffix.lower() in (".md", ".mdx", ".txt")
        for i, dong in enumerate(dong_ds, 1):
            if len(dong) > TOI_DA_DONG:
                so_dai += 1
            if bo_chu_thich and CHU_THICH.match(dong):
                continue
            con = dong
            for c in mien:
                if c in con:
                    con = con.replace(c, " ")
                    so_dong += 1
            k = vi_pham_dong(con, m, la_md)
            if k is None:
                continue
            duoc, loi = xet_dau(dong)
            if not duoc and not loi and i > 1:
                duoc, loi = xet_dau(dong_ds[i - 2])
                if duoc and co_lien_ket(dong, la_md):
                    duoc, loi = False, "`GHLINK-MAY:` ở dòng trước không miễn được dòng có liên kết bấm được"
            if duoc:
                so_dong += 1
                continue
            vi_pham.append(f"{rel}:{i}: {MO_TA[k]}{' - ' + loi if loi else ''}: {dong.strip()[:160]}")
    return vi_pham, so_tep, so_dong


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description="Dò liên kết GitHub của hệ trên bề mặt người dùng thấy (ADR-0036, HD-0220)")
    ap.add_argument("--root", default=".")
    ap.add_argument("--chu", action="append", default=[])
    ap.add_argument("--bo-qua", action="append", default=[])
    ap.add_argument("--han", default="")
    try:
        a = ap.parse_args(argv)
    except SystemExit:
        return 2
    root = Path(a.root)
    if not root.is_dir():
        print(f"LỖI: --root {a.root} không phải thư mục", file=sys.stderr)
        return 2
    if a.han and not re.fullmatch(r"[0-9]{8}", a.han):
        print(f"LỖI: --han {a.han} phải dạng YYYYMMDD", file=sys.stderr)
        return 2
    if any(not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9-]{0,38}", c) for c in a.chu):
        print("LỖI: --chu phải là tên tài khoản/org GitHub hợp lệ", file=sys.stderr)
        return 2
    vp, so_tep, so_dong = quet(root, list(DS_CHU) + a.chu, a.bo_qua)
    if so_dai:
        print(f"LƯU Ý {so_dai} dòng dài hơn {TOI_DA_DONG} ký tự chỉ xét URL trực tiếp (mẫu A, B), không xét URL ghép")
    if so_tep or so_dong:
        print(f"LƯU Ý miễn trừ: {so_tep} tệp ({TEP_BO_QUA}/--bo-qua), {so_dong} dòng (GHLINK-MAY/GHLINK-EXCEPTION/`:: chuỗi`)")
    for v in vp:
        print(f"VI PHẠM {v}")
    if vp:
        print(f"{len(vp)} dòng còn dẫn tới GitHub của hệ trên bề mặt người dùng thấy (PRODUCT_POLICY.md mục 3.10, ADR-0036, HD-0220)")
        return 3 if a.han and hom_nay() < a.han else 1
    print("ĐẠT không còn liên kết GitHub của hệ trên bề mặt người dùng thấy")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
