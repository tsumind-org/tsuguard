#!/usr/bin/env bash
#
# check-install-update.sh - cổng CHẶN PHÁT HÀNH: cài theo người dùng vào thư mục TsuMIND + cập nhật một chạm.
#
# Chuẩn: docs/INSTALL_LOCATIONS.md mục 1-3, 7 và docs/APP_INTEGRITY.md mục 2.7, 8.1 (chỉ đạo chủ dự án 09/12/2026, phiếu KN-0049).
# Workflow phát hành của repo con `MUST` chạy cổng này TRƯỚC khi tạo Release/đẩy lên cửa hàng; mã thoát khác 0 = không phát hành.
# check-standards.sh mục 5e cũng gọi cổng này (LƯU Ý tới hạn, sau hạn TRƯỢT).
#
#   .standards/scripts/check-install-update.sh [--root <thư mục repo>] [--phat-hanh]
#   --phat-hanh: lượt này sẽ xuất bản dù không chạy theo thẻ (workflow_dispatch có ô nhập phiên bản hoặc "publish") ⇒ áp luật J như thẻ.
#
# Kiểm (chỉ đọc, không mạng):
#   A. app-integrity.json: có (khi repo có workflow phát hành hoặc bộ cài), "install_scope" + "silent_update" hợp lệ,
#      "silent_update": true ⇒ "update_gate.silent_test" trỏ tệp có thật (test 6 ca của APP_INTEGRITY.md mục 2.7).
#   B. Inno Setup (*.iss có [Setup], theo #include trong repo): PrivilegesRequired=lowest, không PrivilegesRequiredOverridesAllowed,
#      DefaultDirName dưới {userpf}|{autopf}\TsuMIND\, lối tắt dưới {autoprograms}\TsuMIND\ (hoặc {group} với DefaultGroupName=TsuMIND),
#      không {common*}, không gốc Start Menu ({autostartmenu}/{userstartmenu}).
#   C. NSIS tự viết (*.nsi; *.nsh kiểm các lệnh cấm): RequestExecutionLevel user, InstallDir dưới $LOCALAPPDATA\Programs\TsuMIND\,
#      không SetShellVarContext all, CreateShortCut $SMPROGRAMS chỉ dưới $SMPROGRAMS\TsuMIND\.
#   D. WiX (*.wxs có <Package>/<Product>): Scope="perUser" (v4+) / InstallScope="perUser" (v3), không InstallPrivileges="elevated",
#      không ProgramFiles*Folder, có thư mục Name="TsuMIND" khi dùng LocalAppDataFolder.
#   Ngoại lệ (INSTALL_LOCATIONS.md mục 1A, XD-0059, XD-0066): "install_scope": "per-machine" + "admin_required" {reason, manifest có
#      requireAdministrator} hoặc {reason, elevation: "runas-theo-yeu-cau", source: tệp mã có lời gọi runas}, trong repo, chỉ Windows
#      ⇒ đảo B/C/D: admin, Program Files\TsuMIND\<Sp>; Tauri: nsis.installMode "perMachine" + plugins.updater.requireSignedVersion true,
#      mã không gọi Update::install()/download_and_install()/downloadAndInstall() (TOCTOU %TEMP%, INSTALL_LOCATIONS.md 1A.5).
#   E. Tauri: tauri.conf.json gộp đè tauri.windows.conf.json (JSON Merge Patch như Tauri) rồi mới kiểm: không gói "msi"/"all",
#      nsis.installMode "currentUser" (bỏ trống = mặc định), nsis.startMenuFolder "TsuMIND", plugins.updater.windows.installMode "quiet".
#      Định dạng JSON5/TOML chưa đọc được ⇒ TRƯỢT (fail-closed).
#   F. (HD-0211) app-integrity.json có version_raise (không "na") + workflow phát hành ⇒ .github/ gọi `nang-ban-ke.py --kiem-da-noi`
#      (cổng "đã nối": bản kê thật có mục sản phẩm, latest không thấp hơn Release chính thức) TRƯỚC khi ký/xuất bản.
#   G. (HD-0211) "platforms" có android/windows ⇒ "update_gate.unofficial_test" trỏ test có thật của modal "Phiên bản không chính thức"
#      (APP_INTEGRITY.md 2.3), hoặc {"na": lý do} khi nền tảng chưa có cơ chế cục bộ (vd. bản Windows chưa ký Authenticode).
#   H. (HD-0214) "silent_update": true ⇒ "update_gate.relaunch" = {"test": tệp có thật, "device_check": ngày + máy thử thật} hoặc
#      {"na": lý do} - app tự mở lại sau cập nhật (APP_INTEGRITY.md 2.7.2).
#      Thiếu hẳn trường ⇒ LƯU Ý theo hạn; ĐÃ khai mà sai (relaunch.test không có thật) ⇒ TRƯỢT ngay (khai thì phải đúng).
#   I. (HD-0261) "update_gate.no_skip_test" = {"test": tệp test có thật, "case": tên ca} - ca "có bản mới, chưa dưới mức tối thiểu ⇒ khoá,
#      không có nút bỏ qua" (APP_INTEGRITY.md I2, 2.2). Tên ca đầy đủ trong nháy hoặc tên hàm, ngoài chú thích, không bị tắt; hoặc {"na": lý do} khi không có giao diện.
#      LƯU Ý tới hết 28/02/2027, TRƯỢT từ 01/03/2027.
#   J. "update_gate.test" (test "bản cũ thấy yêu cầu cập nhật") trỏ tệp có thật. Ở PR: LƯU Ý, để repo chưa làm cổng vẫn đồng bộ được.
#      Khi chạy theo thẻ phát hành (GITHUB_REF = refs/tags/...) hoặc có cờ --phat-hanh: TRƯỢT ngay - app chưa có cổng cập nhật thì không phát hành (8.1).
#   F, G, H: LƯU Ý tới hết 31/01/2027, TRƯỢT từ 01/02/2027 (STANDARDS_TODAY chỉ nhận khi STANDARDS_TEST=1).
# Ngoài phạm vi đọc (electron-builder, Velopack, MSIX, bộ cài tự viết khác): tự rà theo INSTALL_LOCATIONS.md mục 3.
# Macro (#define X "..."/#define X = "..." của Inno, !define X "..."/!define X giá_trị của NSIS) được thế trước khi kiểm.
set -euo pipefail

ROOT="."
PHAT_HANH=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --root) ROOT="$2"; shift 2 ;;
    --phat-hanh) PHAT_HANH=1; shift ;;
    -h|--help) sed -n '2,/^set -euo/p' "$0" | sed '$d'; exit 0 ;;
    *) echo "tham số lạ: $1" >&2; exit 2 ;;
  esac
done
cd "$ROOT"
export PHAT_HANH

# -X utf8: máy Windows mặc định cp1252, in tiếng Việt là hỏng; `-I` bỏ qua PYTHONUTF8 nên phải truyền cờ.
exec python3 -I -X utf8 - <<'PY'
import json, os, re, subprocess, sys

loi, ok, luu = [], [], []
import datetime
HOM_NAY = datetime.date.today().strftime("%Y%m%d")
if os.environ.get("STANDARDS_TEST") == "1" and re.fullmatch(r"[0-9]{8}", os.environ.get("STANDARDS_TODAY", "")):
    HOM_NAY = os.environ["STANDARDS_TODAY"]

def bao_han(m, han="20270201"):
    """Luật mới có hạn: LƯU Ý trước hạn, TRƯỢT từ hạn."""
    if HOM_NAY >= han:
        loi.append(m)
    else:
        luu.append(f"{m} (hạn {han[6:]}/{han[4:6]}/{han[:4]}, sau hạn chặn gộp và phát hành)")
BO_QUA_GIT = {".standards", "node_modules", "vendor", "third_party"}
BO_QUA_WALK = BO_QUA_GIT | {".git", "target", "build", "dist", "out", "bin", "obj", ".dart_tool"}

def tep_theo_doi():
    try:
        r = subprocess.run(["git", "ls-files", "-z"], capture_output=True, check=True)
        ds = [p for p in r.stdout.decode("utf-8", "replace").split("\0") if p]
        if ds:
            return ds, BO_QUA_GIT
    except Exception:
        pass
    ds = []
    for g, dirs, files in os.walk("."):
        dirs[:] = [d for d in dirs if d not in BO_QUA_WALK]
        ds += [os.path.relpath(os.path.join(g, f)) for f in files]
    return ds, BO_QUA_WALK

_ds, _bq = tep_theo_doi()
# Bỏ liên kết tượng trưng: không đọc tệp ngoài repo qua symlink.
TEP = [p for p in _ds if not any(part in _bq for part in p.split("/")[:-1]) and os.path.isfile(p) and not os.path.islink(p)]
GOC = os.path.realpath(".")

def doc(p):
    with open(p, encoding="utf-8-sig", errors="replace") as f:
        return f.read()

def the_macro(s, macro, mau):
    for _ in range(5):
        moi = re.sub(mau, lambda m: macro.get(m.group(1), m.group(0)), s)
        if moi == s:
            break
        s = moi
    return s

def bo_ngoac(v):
    v = v.strip()
    return v[1:-1] if len(v) >= 2 and v[0] == v[-1] == '"' else v

def la_dict(x):
    return x if isinstance(x, dict) else {}

def bat_buoc_tsumind(gia_tri, goc_hop_le):
    g = gia_tri.replace("/", "\\").lower()
    if ".." in g.split("\\"):
        return False
    return any(g.startswith(x.lower() + "\\tsumind\\") or g == x.lower() + "\\tsumind" for x in goc_hop_le)

def trong_repo(p):
    rp = os.path.realpath(p)
    return (rp == GOC or rp.startswith(GOC + os.sep)) and os.path.isfile(rp) and not os.path.islink(p)

def manifest_dong_quan_tri(mf):
    """Đúng đường trustInfo/security/requestedPrivileges/requestedExecutionLevel, level=requireAdministrator, và KHÔNG thẻ nào khác."""
    import xml.etree.ElementTree as ET
    try:
        goc = ET.fromstring(doc(mf).encode("utf-8"))
    except Exception:
        return False
    ten = lambda e: e.tag.rsplit("}", 1)[-1]
    moi = [e for e in goc.iter() if ten(e) == "requestedExecutionLevel"]
    dung = []
    for t in goc.iter():
        if ten(t) != "trustInfo": continue
        for sec in t:
            if ten(sec) != "security": continue
            for rp in sec:
                if ten(rp) != "requestedPrivileges": continue
                dung += [e for e in rp if ten(e) == "requestedExecutionLevel"]
    return len(moi) == 1 and len(dung) == 1 and dung[0].get("level") == "requireAdministrator"

RUNAS_RE = re.compile(r'(?i)(?:ShellExecute(?:Ex)?W?\b[^;]{0,300}?["\']runas["\']|lpVerb[^;]{0,80}?runas|Verb\s*=\s*@?"runas"|'
                      r'-Verb\s+["\']?RunAs\b|open_path\s*\([^;]{0,200}?Some\s*\(\s*"runas"|w!\s*\(\s*"runas"\s*\))')

def bo_chu_thich_ma(q, txt):
    """Bỏ chú thích theo loại tệp: /* */ + // (C-like), # (PowerShell/Python/shell), :: và REM (bat/cmd)."""
    duoi = os.path.splitext(q)[1].lower()
    if duoi in (".bat", ".cmd"):
        return "\n".join("" if re.match(r"(?i)^\s*(::|rem\b)", d) else d for d in txt.splitlines())
    if duoi in (".ps1", ".psm1", ".py", ".sh"):
        txt = re.sub(r"<#.*?#>", " ", txt, flags=re.S) if duoi.startswith(".ps") else txt
        return "\n".join(re.sub(r"(^|\s)#.*$", " ", d) for d in txt.splitlines())
    txt = re.sub(r"/\*.*?\*/", " ", txt, flags=re.S)
    return "\n".join(re.sub(r"(^|[^:])//.*$", r"\1", d) for d in txt.splitlines())

DUOI_TEST = (".dart", ".kt", ".java", ".cs", ".fs", ".vb", ".rs", ".go", ".swift", ".py", ".sh", ".ps1", ".c", ".cc", ".cpp",
             ".js", ".mjs", ".cjs", ".ts", ".mts", ".cts", ".jsx", ".tsx")
SKIP_RE = re.compile(r"(?i)\b(skip|xit|xtest|xdescribe|todo|fixme|ignore|disabled)\b(?!\s*[:=]\s*(false|null)\b)")

def ca_test(q, ten):
    """Ca test tên `ten` trong tệp q: "co", "bo-qua" (có mà bị tắt) hoặc "khong". Tên phải là chuỗi trong nháy hoặc tên hàm được khai báo, ngoài chú thích."""
    e = re.escape(ten)
    mau = re.compile(r"[\"'`]" + e + r"[\"'`]" + (r"|\b(?:fn|def|fun|func|function|void|Task)\s+" + e + r"\b" if re.fullmatch(r"\w+", ten) else ""))
    ds = [x for x in bo_chu_thich_ma(q, doc(q)).splitlines() if x.strip()]
    kq = "khong"
    for i, x in enumerate(ds):
        if not mau.search(x):
            continue
        # Dấu tắt ca nằm cùng dòng, hoặc ở các dòng thuộc tính ngay trên ([Fact(Skip=...)], #[ignore], @Disabled).
        xet = [mau.sub("", x)]
        j = i - 1
        while j >= 0 and re.match(r"\s*(@|\[|#\[)", ds[j]):
            xet.append(ds[j]); j -= 1
        if not any(SKIP_RE.search(y) for y in xet):
            return "co"
        kq = "bo-qua"
    return kq

def co_loi_goi_runas(src):
    """Tệp mã có lời gọi nâng quyền runas thật (ngoài chú thích). Bằng chứng tĩnh - người duyệt vẫn đọc tệp source (đích runas)."""
    return RUNAS_RE.search(bo_chu_thich_ma(src, doc(src))) is not None

def bo_chu_thich_dung(q, txt):
    txt = re.sub(r"<!--.*?-->|/\*.*?\*/", " ", txt, flags=re.S)
    if not q.endswith((".csproj", ".vcxproj", ".fsproj", ".props", ".targets")):
        txt = re.sub(r"(?m)(^|\s)(//|#).*$", " ", txt)
    return txt.replace("\\", "/").lower()

def manifest_duoc_nhung(mf):
    import posixpath
    for q in TEP:
        if q == os.path.normpath(mf) or q == "app-integrity.json":
            continue
        if not q.endswith((".csproj", ".vcxproj", ".fsproj", ".props", ".targets", ".rc", ".rs", ".toml", ".cmake", "CMakeLists.txt")):
            continue
        kim = posixpath.relpath(mf.replace("\\", "/"), posixpath.dirname(q.replace("\\", "/")) or ".").lower()
        if re.search(r"(?<![\w.\-/])" + re.escape(kim), bo_chu_thich_dung(q, doc(q))):
            return True
    return False

# ---------- A. app-integrity.json ----------
PER_MACHINE = False
LA_PROG = "LocalAppDataFolder\\Programs"
LA_NSIS = "$LOCALAPPDATA\\Programs"
REL_RE = re.compile(r"gh release create|action-gh-release|tauri-apps/tauri-action|upload-google-play|goreleaser|electron-builder[^#]*--publish")
rel_wf = [p for p in TEP if re.match(r"\.github/workflows/[^/]+\.ya?ml$", p) and REL_RE.search(doc(p))]
TAURI_TEN = ("tauri.conf.json", "tauri.windows.conf.json")
TAURI_KHAC = ("tauri.conf.json5", "tauri.windows.conf.json5", "Tauri.toml", "Tauri.windows.toml")
BO_CAI = [p for p in TEP if p.endswith((".iss", ".nsi", ".wxs")) or os.path.basename(p) in TAURI_TEN + TAURI_KHAC]

if os.path.isfile("app-integrity.json"):
    l0 = len(loi)
    try:
        d = json.loads(doc("app-integrity.json"))
    except Exception as e:
        loi.append(f"app-integrity.json: không đọc được JSON ({e})")
        d = None
    if isinstance(d, dict):
        pf = d.get("platforms") if isinstance(d.get("platforms"), list) else []
        may_tinh = bool(set(x for x in pf if isinstance(x, str)) & {"windows", "linux", "macos"})
        sc = d.get("install_scope")
        if sc == "per-machine":
            # Ngoại lệ có điều kiện (INSTALL_LOCATIONS.md mục 1A, XD-0059): tệp chạy tự đòi quyền quản trị.
            ar = d.get("admin_required")
            mf = ar.get("manifest") if isinstance(ar, dict) else None
            ly = ar.get("reason") if isinstance(ar, dict) else None
            el = ar.get("elevation") if isinstance(ar, dict) else None
            src = ar.get("source") if isinstance(ar, dict) else None
            if not (isinstance(ly, str) and ly.strip()):
                loi.append('app-integrity.json: "install_scope" = "per-machine" phải kèm "admin_required": {"reason": <lý do>, "manifest": <đường dẫn>} hoặc {"reason", "elevation": "runas-theo-yeu-cau", "source"} (INSTALL_LOCATIONS.md mục 1A)')
            elif el is not None or src is not None:
                # Dạng (a2), XD-0066: tự mở lại bằng runas theo yêu cầu (không manifest).
                if el != "runas-theo-yeu-cau" or mf is not None:
                    loi.append('app-integrity.json: "admin_required.elevation" phải đúng "runas-theo-yeu-cau" và không khai kèm "manifest" (chọn MỘT dạng, INSTALL_LOCATIONS.md 1A.1)')
                elif not (isinstance(src, str) and trong_repo(src) and os.path.normpath(src) in TEP):
                    loi.append(f'app-integrity.json: "admin_required.source" = {src!r} - phải là tệp mã có thật, do git theo dõi (không thuộc .standards/vendor)')
                elif not co_loi_goi_runas(src):
                    loi.append(f'app-integrity.json: "admin_required.source" = {src} - không thấy lời gọi nâng quyền runas (ShellExecute/Verb="runas"/-Verb RunAs) ngoài chú thích')
                elif set(x for x in pf if isinstance(x, str)) != {"windows"}:
                    loi.append('app-integrity.json: "install_scope" = "per-machine" chỉ cho "platforms" = ["windows"]')
                else:
                    PER_MACHINE = True
            elif not (isinstance(mf, str) and trong_repo(mf)):
                loi.append(f'app-integrity.json: "admin_required.manifest" = {mf!r} - phải là tệp có thật trong repo (bằng chứng requireAdministrator)')
            elif not (mf.endswith(".manifest") and os.path.normpath(mf) in TEP):
                loi.append(f'app-integrity.json: "admin_required.manifest" = {mf} - phải là tệp *.manifest do git theo dõi (không thuộc .standards/vendor)')
            elif not manifest_dong_quan_tri(mf):
                loi.append(f'app-integrity.json: "admin_required.manifest" = {mf} - cần đúng các thẻ requestedExecutionLevel đều level="requireAdministrator" (bỏ chú thích XML) - không đủ điều kiện cài theo máy')
            elif not manifest_duoc_nhung(mf):
                loi.append(f'app-integrity.json: "admin_required.manifest" = {mf} - không tệp dựng nào (csproj/props/rc/build.rs/Cargo.toml/CMake) tham chiếu tới manifest này; chưa chứng minh nó được nhúng vào tệp chạy')
            elif set(x for x in pf if isinstance(x, str)) != {"windows"}:
                loi.append('app-integrity.json: "install_scope" = "per-machine" chỉ cho "platforms" = ["windows"]')
            else:
                PER_MACHINE = True
        elif sc not in ("per-user", "sandbox"):
            loi.append(f'app-integrity.json: "install_scope" = {sc!r} - phải "per-user" (máy tính), "sandbox", hoặc "per-machine" kèm admin_required (INSTALL_LOCATIONS.md mục 1, 1A)')
        elif sc == "sandbox" and may_tinh:
            loi.append('app-integrity.json: "install_scope" = "sandbox" nhưng "platforms" có máy tính - phải "per-user"')
        su = d.get("silent_update")
        g = la_dict(d.get("update_gate"))
        if su is True:
            st = g.get("silent_test")
            if not isinstance(st, str) or not st:
                loi.append('app-integrity.json: "silent_update": true mà thiếu "update_gate.silent_test" (test 6 ca, APP_INTEGRITY.md mục 2.7)')
            elif not os.path.exists(st):
                loi.append(f'app-integrity.json: "update_gate.silent_test" trỏ tới {st} - không tồn tại')
        elif not (isinstance(su, dict) and isinstance(su.get("na"), str) and su["na"].strip()):
            loi.append('app-integrity.json: "silent_update" phải là true hoặc {"na": lý do} (cập nhật một chạm, APP_INTEGRITY.md mục 2.7)')
        # H. tự mở lại sau cập nhật (HD-0214)
        if su is True:
            rl = g.get("relaunch")
            if isinstance(rl, dict) and isinstance(rl.get("na"), str) and rl["na"].strip():
                pass
            elif not isinstance(rl, dict):
                bao_han('app-integrity.json: "silent_update": true mà thiếu "update_gate.relaunch" {"test", "device_check"} - app phải tự mở lại sau cập nhật (APP_INTEGRITY.md 2.7.2, HD-0214)')
            elif not (isinstance(rl.get("test"), str) and rl["test"] and trong_repo(rl["test"])):
                loi.append(f'app-integrity.json: "update_gate.relaunch.test" = {rl.get("test")!r} - phải là tệp test có thật trong repo')
            elif not (isinstance(rl.get("device_check"), str) and re.search(r"[0-9]{2}/[0-9]{2}/[0-9]{4}", rl["device_check"])):
                bao_han('app-integrity.json: "update_gate.relaunch.device_check" phải ghi ngày DD/MM/YYYY + máy đã thử thật cập nhật từ bản N-1 (APP_INTEGRITY.md 2.7.2)')
        # J. chưa có cổng cập nhật thì không phát hành (8.1): PR chỉ nhắc, thẻ phát hành thì chặn.
        ut = g.get("test")
        if not (isinstance(ut, str) and ut and trong_repo(ut)):
            m = f'app-integrity.json: "update_gate.test" = {ut!a} - phải là tệp test có thật "bản cũ thấy yêu cầu cập nhật" (APP_INTEGRITY.md mục 6, 8.1)'
            if os.environ.get("PHAT_HANH") == "1" or os.environ.get("GITHUB_REF", "").startswith("refs/tags/"):
                loi.append(m + "; chưa có cổng cập nhật thì không phát hành")
            else:
                luu.append(m + " (thẻ phát hành sẽ bị chặn)")
        # I. có bản mới thì khoá, không có nút bỏ qua (HD-0261)
        ns = g.get("no_skip_test")
        if isinstance(ns, dict) and isinstance(ns.get("na"), str) and ns["na"].strip():
            pass
        elif ns is None:
            bao_han('app-integrity.json: thiếu "update_gate.no_skip_test" {"test", "case"} - ca "có bản mới, chưa dưới mức tối thiểu: khoá, không có nút bỏ qua" (APP_INTEGRITY.md I2, HD-0261)', "20270301")
        elif not isinstance(ns, dict):
            loi.append('app-integrity.json: "update_gate.no_skip_test" phải là {"test": <tệp>, "case": <tên ca>} hoặc {"na": lý do}')
        elif not (isinstance(ns.get("test"), str) and ns["test"].isprintable() and ns["test"].endswith(DUOI_TEST) and trong_repo(ns["test"]) and os.path.normpath(ns["test"]) in TEP):
            loi.append(f'app-integrity.json: "update_gate.no_skip_test.test" = {ns.get("test")!a} - phải là tệp mã test có thật, do git theo dõi')
        elif not (isinstance(ns.get("case"), str) and ns["case"].isprintable() and len(ns["case"].strip()) >= 10):
            loi.append('app-integrity.json: "update_gate.no_skip_test.case" phải là tên ca test (từ 10 ký tự)')
        else:
            kq = ca_test(ns["test"], ns["case"])
            if kq == "khong":
                loi.append(f'app-integrity.json: không thấy ca "{ns["case"]}" trong {ns["test"]} (tên đầy đủ, trong nháy trên một dòng hoặc là tên hàm, ngoài chú thích)')
            elif kq == "bo-qua":
                loi.append(f'app-integrity.json: ca "{ns["case"]}" trong {ns["test"]} đang bị tắt (skip/ignore)')
        # F. cổng "đã nối" trong workflow phát hành (HD-0211)
        vr = d.get("version_raise")
        if rel_wf and isinstance(vr, dict) and not isinstance(vr.get("na"), str):
            goi = False
            for q in TEP:
                if q.startswith(".github/") and q.endswith((".yml", ".yaml")):
                    # Nối dòng tiếp `\` của shell; bỏ dòng chú thích; lời gọi kèm `|| true`/`|| :` trên cùng lệnh không tính (nuốt lỗi).
                    txt = re.sub(r"\\\s*\n\s*", " ", doc(q))
                    for dong in txt.splitlines():
                        if re.search(r"^[^#]*nang-ban-ke\.py[^#]*--kiem-da-noi", dong) and not re.search(r"\|\|\s*(true|:)\b|\|\|\s*:\s*$", dong):
                            goi = True
            if not goi:
                bao_han(f"workflow phát hành ({rel_wf[0]}) chưa chạy `nang-ban-ke.py --kiem-da-noi` trước khi ký/xuất bản - cổng cập nhật có thể chưa bao giờ hoạt động (APP_INTEGRITY.md 8.1, HD-0211)")
        # G. modal "Phiên bản không chính thức" có test (HD-0211)
        if set(x for x in pf if isinstance(x, str)) & {"android", "windows"}:
            ut = g.get("unofficial_test")
            if isinstance(ut, dict) and isinstance(ut.get("na"), str) and ut["na"].strip():
                pass
            elif not isinstance(ut, str) or not ut:
                bao_han('app-integrity.json: thiếu "update_gate.unofficial_test" - test modal "Phiên bản không chính thức" (chữ ký gói khác khoá ghim, APP_INTEGRITY.md 2.3) hoặc {"na": lý do}')
            elif not trong_repo(ut) or not os.path.exists(ut):
                loi.append(f'app-integrity.json: "update_gate.unofficial_test" trỏ tới {ut} - không tồn tại trong repo')
    elif d is not None:
        loi.append("app-integrity.json: phải là object JSON")
    if len(loi) == l0:
        ok.append("app-integrity.json: install_scope + silent_update hợp lệ")
elif rel_wf or BO_CAI:
    loi.append(f"thiếu app-integrity.json mà có {'workflow phát hành ' + rel_wf[0] if rel_wf else 'bộ cài ' + BO_CAI[0]} (APP_INTEGRITY.md mục 8.1)")

# ---------- B. Inno Setup ----------
def iss_mo_rong(p, sau=0, da=None):
    """Nội dung .iss với #include (trong repo, sâu tối đa 5) chèn tại chỗ; trả (text, tập tệp đã dùng)."""
    da = set() if da is None else da
    da.add(os.path.normpath(p))
    ra = []
    for dong in doc(p).splitlines():
        m = re.match(r'(?i)^\s*#include\s+"([^"]+)"', dong)
        if m and sau < 5:
            con = os.path.normpath(os.path.join(os.path.dirname(p), m.group(1).replace("\\", "/")))
            if trong_repo(con) and con not in da:
                ra.append(iss_mo_rong(con, sau + 1, da)[0])
                continue
        ra.append(dong)
    return "\n".join(ra), da

ISS = [x for x in TEP if x.endswith(".iss")]
ISS_CON = set()
iss_chinh = []
for p in ISS:
    txt, dung = iss_mo_rong(p)
    if re.search(r"(?im)^\s*\[Setup\]\s*$", txt):
        iss_chinh.append((p, txt))
        ISS_CON |= {x for x in dung if x != os.path.normpath(p)}
for p, raw in iss_chinh:
    if os.path.normpath(p) in ISS_CON:
        continue
    macro = {m.group(1): m.group(2) for m in re.finditer(r'(?im)^\s*#define\s+(\w+)\s*=?\s*"([^"]*)"', raw)}
    phan, setup, icons = None, {}, []
    for dong in raw.splitlines():
        s = dong.strip()
        if not s or s.startswith(";") or s.startswith("//") or s.startswith("#"):
            continue
        m = re.match(r"^\[(\w+)\]$", s)
        if m:
            phan = m.group(1).lower(); continue
        s = the_macro(s, macro, r"\{#(\w+)\}")
        if phan == "setup" and "=" in s:
            k, v = s.split("=", 1); setup[k.strip().lower()] = bo_ngoac(v)
        elif phan == "icons":
            m = re.search(r'(?i)\bName:\s*(?:"([^"]*)"|([^;]+))', s)
            if m: icons.append((m.group(1) if m.group(1) is not None else m.group(2)).strip())
    l0 = len(loi)
    if PER_MACHINE:
        if setup.get("privilegesrequired", "").lower() != "admin":
            loi.append(f"{p}: install_scope per-machine ⇒ PrivilegesRequired phải là admin (đang: {setup.get('privilegesrequired', 'không khai')})")
    elif setup.get("privilegesrequired", "").lower() != "lowest":
        loi.append(f"{p}: PrivilegesRequired phải là lowest (đang: {setup.get('privilegesrequired', 'không khai = admin')}) - cài theo người dùng, không UAC")
    if "privilegesrequiredoverridesallowed" in setup:
        loi.append(f"{p}: bỏ PrivilegesRequiredOverridesAllowed={setup['privilegesrequiredoverridesallowed']} - cho người dùng chọn cài theo máy (cần UAC)")
    dd = setup.get("defaultdirname", "")
    if PER_MACHINE:
        if not bat_buoc_tsumind(dd, ["{autopf}", "{commonpf64}"]):
            loi.append(f"{p}: DefaultDirName={dd or '(trống)'} - per-machine phải là {{autopf}}\\TsuMIND\\<Sp> (Program Files, INSTALL_LOCATIONS.md mục 1A)")
    elif not bat_buoc_tsumind(dd, ["{userpf}", "{autopf}", "{localappdata}\\Programs"]):
        loi.append(f"{p}: DefaultDirName={dd or '(trống)'} - phải là {{userpf}}\\TsuMIND\\<Sp> (INSTALL_LOCATIONS.md mục 2)")
    nhom = setup.get("defaultgroupname", "")
    if PER_MACHINE:
        mo = the_macro(raw, macro, r"\{#(\w+)\}")
        if re.search(r"(?im)^\s*(?!;).*\bPermissions:\s*[^;\n]*\b(users|everyone|authusers|guests|powerusers|interactive)-(modify|full)\b", mo):
            loi.append(f"{p}: per-machine cấm Permissions: users/everyone/authusers/powerusers/interactive-modify|full (không nới ACL thư mục chương trình, INSTALL_LOCATIONS.md mục 1A)")
        if re.search(r"(?im)^\s*(?!;).*\b(icacls|cacls|Set-Acl|takeown|SetACL)\b", mo):
            loi.append(f"{p}: per-machine cấm lệnh đổi ACL (icacls/cacls/Set-Acl/takeown/SetACL) trong [Run]/[Code] (INSTALL_LOCATIONS.md mục 1A)")
        if re.search(r"(?im)^\s*(?!;).*\b(DestDir|Name):\s*\"?\{(commonappdata|localappdata|userappdata|tmp|userdocs|commondocs)\}", mo):
            loi.append(f"{p}: per-machine cấm cài tệp vào {{commonappdata}}/{{localappdata}}/{{userappdata}}/{{tmp}}/{{userdocs}} (thư mục người dùng ghi được, INSTALL_LOCATIONS.md mục 1A)")
    for ic in icons:
        icl = ic.lower()
        if PER_MACHINE and icl.startswith("{commonprograms}"):
            if not re.match(r"(?i)^\{commonprograms\}\\TsuMIND\\", ic):
                loi.append(f"{p}: lối tắt {ic} - phải nằm trong {{commonprograms}}\\TsuMIND\\")
        elif icl.startswith(("{commonprograms}", "{commondesktop}", "{commonstartmenu}", "{commonstartup}")):
            loi.append(f"{p}: lối tắt {ic} nằm ở vùng mọi người dùng - dùng {{autoprograms}}/{{autodesktop}}")
        elif icl.startswith(("{autostartmenu}", "{userstartmenu}")):
            loi.append(f"{p}: lối tắt {ic} ở gốc Start Menu - dùng {{autoprograms}}\\TsuMIND\\")
        elif icl.startswith(("{autoprograms}", "{userprograms}")):
            if not re.match(r"(?i)^\{(auto|user)programs\}\\TsuMIND\\", ic):
                loi.append(f"{p}: lối tắt {ic} - phải nằm trong nhóm Start Menu {{autoprograms}}\\TsuMIND\\ (INSTALL_LOCATIONS.md mục 2)")
        elif icl.startswith("{group}") and not re.match(r"(?i)^TsuMIND(\\|$)", nhom):
            loi.append(f"{p}: lối tắt {ic} dùng {{group}} nhưng DefaultGroupName={nhom or '(trống)'} - phải là TsuMIND")
    if len(loi) == l0:
        ok.append(f"{p}: cài {'theo máy (Program Files)' if PER_MACHINE else 'theo người dùng'} vào TsuMIND")

# ---------- C. NSIS ----------
def nsis_dong(raw):
    """Bỏ /* */, nối dòng tiếp nối '\\', cắt chú thích ; hoặc # ngoài chuỗi."""
    raw = re.sub(r"/\*.*?\*/", " ", raw, flags=re.S)
    raw = re.sub(r"\\\r?\n", " ", raw)
    ra = []
    for d in raw.splitlines():
        out, q = [], None
        for ch in d:
            if q:
                out.append(ch)
                if ch == q: q = None
            elif ch in "\"'`":
                q = ch; out.append(ch)
            elif ch in ";#":
                break
            else:
                out.append(ch)
        ra.append("".join(out).strip())
    return ra

NS = [x for x in TEP if x.endswith((".nsi", ".nsh"))]
NS_MACRO = {}
for p in NS:
    for m in re.finditer(r'(?im)^\s*!define\s+(?:/\w+\s+)*(\w+)\s+(?:"([^"]*)"|(\S+))', doc(p)):
        NS_MACRO.setdefault(m.group(1), m.group(2) if m.group(2) is not None else m.group(3))
for p in NS:
    chinh = p.endswith(".nsi")
    dong = [the_macro(d, NS_MACRO, r"\$\{(\w+)\}") for d in nsis_dong(doc(p))]
    l0 = len(loi)
    rel = [d for d in dong if re.match(r"(?i)^RequestExecutionLevel\s", d)]
    nivo = "admin" if PER_MACHINE else "user"
    if any(not re.match(rf"(?i)^RequestExecutionLevel\s+{nivo}\s*$", d) for d in rel) or (chinh and not rel):
        loi.append(f"{p}: phải có RequestExecutionLevel {nivo} (đang: {rel[0] if rel else 'không khai - phải khai tường minh'})")
    idir = [d for d in dong if re.match(r"(?i)^InstallDir\s", d)]
    for d in idir or (["InstallDir (trống)"] if chinh else []):
        v = bo_ngoac(d.split(None, 1)[1]) if len(d.split(None, 1)) > 1 else ""
        if not bat_buoc_tsumind(v, ["$PROGRAMFILES64"] if PER_MACHINE else ["$LOCALAPPDATA\\Programs"]):
            loi.append(f"{p}: {d} - phải là {'$PROGRAMFILES64' if PER_MACHINE else LA_NSIS}\\TsuMIND\\<Sp> (INSTALL_LOCATIONS.md mục {'1A' if PER_MACHINE else '2'})")
    if PER_MACHINE and any(re.search(r"(?i)\bAccessControl::|\bicacls\b|\bcacls\b|\bGrantOnFile\b|\bSet-Acl\b|\btakeown\b|\bSetACL\b", d) for d in dong):
        loi.append(f"{p}: per-machine cấm nới ACL thư mục chương trình (AccessControl::/icacls/cacls, INSTALL_LOCATIONS.md mục 1A)")
    if not PER_MACHINE and any(re.match(r"(?i)^SetShellVarContext\s+all\b", d) for d in dong):
        loi.append(f"{p}: SetShellVarContext all - cài/lối tắt cho mọi người dùng bị cấm")
    for d in dong:
        m = re.match(r'(?i)^CreateShortCut\s+(?:/\w+\s+)*"?(\$SMPROGRAMS[^"\s]*)', d)
        if m and not bat_buoc_tsumind(m.group(1).rsplit("\\", 1)[0], ["$SMPROGRAMS"]):
            loi.append(f"{p}: lối tắt {m.group(1)} - phải nằm trong $SMPROGRAMS\\TsuMIND\\")
    if len(loi) == l0 and chinh:
        ok.append(f"{p}: cài {'theo máy (Program Files)' if PER_MACHINE else 'theo người dùng'} vào TsuMIND")

# ---------- D. WiX ----------
for p in [x for x in TEP if x.endswith(".wxs")]:
    raw = re.sub(r"<!--.*?-->", " ", doc(p), flags=re.S)
    l0 = len(loi)
    if re.search(r"<Product\b", raw):
        if not re.search(r'<Package\b[^>]*\bInstallScope\s*=\s*"%s"' % ("perMachine" if PER_MACHINE else "perUser"), raw):
            loi.append(f'{p}: WiX v3 phải khai <Package InstallScope="{"perMachine" if PER_MACHINE else "perUser"}">')
    elif re.search(r"<Package\b", raw):
        if not re.search(r'<Package\b[^>]*\bScope\s*=\s*"%s"' % ("perMachine" if PER_MACHINE else "perUser"), raw):
            loi.append(f'{p}: WiX v4+ phải khai <Package Scope="{"perMachine" if PER_MACHINE else "perUser"}">')
    if not PER_MACHINE and re.search(r'(?i)InstallPrivileges\s*=\s*"elevated"', raw):
        loi.append(f'{p}: InstallPrivileges="elevated" - cài theo người dùng không cần quyền quản trị')
    if not PER_MACHINE and re.search(r"ProgramFiles(6432|64)?Folder", raw):
        loi.append(f"{p}: cài vào ProgramFiles*Folder - phải LocalAppDataFolder\\Programs\\TsuMIND\\<Sp>")
    if PER_MACHINE and not re.search(r"ProgramFiles64Folder", raw):
        loi.append(f"{p}: per-machine phải cài dưới ProgramFiles64Folder\\TsuMIND\\<Sp>")
    if PER_MACHINE and re.search(r"(?i)\b(LocalAppDataFolder|AppDataFolder|TempFolder|CommonAppDataFolder|ProgramFilesFolder|ProgramFiles6432Folder)\b", raw):
        loi.append(f"{p}: per-machine không dùng thư mục người dùng ghi được/32-bit (LocalAppData/AppData/Temp/CommonAppData/ProgramFilesFolder/6432) - chỉ ProgramFiles64Folder")
    if PER_MACHINE:
        for pm_ in re.finditer(r"(?is)<(?:\w+:)?Permission(?:Ex)?\b[^>]*>", raw):
            t = pm_.group(0)
            nhom = re.search(r"(?i)Users|Everyone|Authenticated|INTERACTIVE|S-1-5-32-545|S-1-1-0|S-1-5-11|S-1-5-4|WIX_ACCOUNT_(USERS|EVERYONE)", t)
            co_quyen = [a for a in re.findall(r"(?i)\b(\w+)\s*=\s*[\"']yes[\"']", t) if a.lower() not in ("read", "genericread", "genericexecute", "execute", "synchronize", "readpermission", "readattributes", "readextendedattributes", "traverse", "listfolder")]
            if re.search(r"(?i)\bSddl\s*=", t) or (nhom and co_quyen):
                loi.append(f"{p}: per-machine cấm cấp quyền ghi cho Users/Everyone/Authenticated/INTERACTIVE hoặc đặt SDDL lên thư mục chương trình (Permission/PermissionEx)")
        if re.search(r"(?i)\b(icacls|cacls|Set-Acl|takeown|SetACL)\b", raw):
            loi.append(f"{p}: per-machine cấm lệnh đổi ACL (icacls/cacls/Set-Acl/takeown/SetACL) trong CustomAction")
    if re.search(r"<(Package|Product)\b", raw) and not re.search(r'<Directory\b[^>]*\bName\s*=\s*"TsuMIND"', raw):
        loi.append(f'{p}: thiếu thư mục <Directory Name="TsuMIND"> dưới {"ProgramFiles64Folder" if PER_MACHINE else LA_PROG} (INSTALL_LOCATIONS.md mục {"1A" if PER_MACHINE else "2"})')
    if len(loi) == l0:
        ok.append(f"{p}: WiX cài {'theo máy (Program Files)' if PER_MACHINE else 'theo người dùng'} vào TsuMIND")

# ---------- E. Tauri ----------
def merge_patch(goc, de):
    if not isinstance(de, dict):
        return de
    goc = dict(goc) if isinstance(goc, dict) else {}
    for k, v in de.items():
        if v is None: goc.pop(k, None)
        else: goc[k] = merge_patch(goc.get(k), v)
    return goc

for p in [x for x in TEP if os.path.basename(x) in TAURI_KHAC]:
    loi.append(f"{p}: định dạng cấu hình Tauri chưa được cổng đọc - dùng tauri.conf.json/tauri.windows.conf.json (fail-closed)")
thu_muc = sorted({os.path.dirname(x) for x in TEP if os.path.basename(x) in TAURI_TEN})
TAURI_THEO_MAY = False
for td in thu_muc:
    pg, pw = os.path.join(td, "tauri.conf.json"), os.path.join(td, "tauri.windows.conf.json")
    nhan = pg if os.path.isfile(pg) else pw
    d, hong = {}, False
    for p in (pg, pw):
        if not (p in TEP or os.path.normpath(p) in TEP):
            continue
        try:
            d = merge_patch(d, json.loads(doc(p)))
        except Exception as e:
            loi.append(f"{p}: không đọc được JSON ({e})"); hong = True
    if hong:
        continue
    l0 = len(loi)
    b = la_dict(d.get("bundle") if isinstance(d, dict) else None)
    tg = b.get("targets", "all")
    tg = [tg] if isinstance(tg, str) else (tg if isinstance(tg, list) else [])
    if "msi" in tg or "all" in tg:
        loi.append(f'{nhan}: bundle.targets có {"msi" if "msi" in tg else "all (gồm msi)"} - gói MSI của Tauri cài theo máy; chỉ dùng "nsis" cho Windows')
    nsis = la_dict(la_dict(b.get("windows")).get("nsis"))
    if "nsis" in tg or "all" in tg or nsis:
        im = nsis.get("installMode", "currentUser")
        can = "perMachine" if PER_MACHINE else "currentUser"
        if im != can:
            loi.append(f'{nhan}: bundle.windows.nsis.installMode = "{im}" - phải "{can}"' + (" (ngoại lệ INSTALL_LOCATIONS.md 1A)" if PER_MACHINE else ""))
        if nsis.get("startMenuFolder") != "TsuMIND":
            loi.append(f'{nhan}: bundle.windows.nsis.startMenuFolder = {nsis.get("startMenuFolder")!r} - phải "TsuMIND" (lối tắt ...\\Programs\\TsuMIND\\)')
    up = la_dict(d.get("plugins") if isinstance(d, dict) else None).get("updater")
    if isinstance(up, dict):
        wm = la_dict(up.get("windows")).get("installMode", "passive")
        if wm != "quiet":
            loi.append(f'{nhan}: plugins.updater.windows.installMode = "{wm}" - phải "quiet" (không cửa sổ trình cài, APP_INTEGRITY.md mục 2.7)')
    if PER_MACHINE:
        # INSTALL_LOCATIONS.md 1A.5 (XD-0066-BS1): plugin ghi gói ra %TEMP% rồi ShellExecuteW("open") ⇒ UAC cho tệp người dùng thay được.
        if not (isinstance(up, dict) and up.get("requireSignedVersion") is True):
            loi.append(f'{nhan}: Tauri cài theo máy phải đặt plugins.updater.requireSignedVersion = true (INSTALL_LOCATIONS.md 1A.5)')
        TAURI_THEO_MAY = True
    if len(loi) == l0:
        ok.append(f"{nhan}: Tauri cài {'theo máy (Program Files, mẫu cập nhật 1A.5)' if PER_MACHINE else 'theo người dùng'}, Start Menu TsuMIND")

for m in ok:
    print(f"  ĐẠT  {m}")
# Quét MỘT lần (không theo từng thư mục Tauri): Tauri cài theo máy cấm Update::install()/download_and_install()/downloadAndInstall().
# Tệp có import updater ⇒ mọi `.install(` (kể cả `?.install(`, `!.install(`) bị coi là lời gọi cài của plugin (rà độc lập PR #426).
if TAURI_THEO_MAY:
    CAM_LUON = re.compile(r"\b(?:download_and_install|downloadAndInstall)\s*\(")
    CAM_CAI = re.compile(r"[?!]?\.\s*install\s*\(")
    for q in TEP:
        if not q.endswith((".rs", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".svelte", ".vue")):
            continue
        txt = bo_chu_thich_ma(q, doc(q))
        co_updater = re.search(r"tauri_plugin_updater|@tauri-apps/plugin-updater", txt) is not None
        for i, dg in enumerate(txt.splitlines(), 1):
            if CAM_LUON.search(dg) or (co_updater and CAM_CAI.search(dg)):
                loi.append(f"{q}:{i}: Tauri cài theo máy không được gọi Update::install()/download_and_install()/downloadAndInstall() - "
                           "gói bị ghi ra %TEMP% rồi chạy với UAC (TOCTOU); dùng download() + mẫu 1A.5")
                break

for m in luu:
    print(f"  LƯU Ý {m}")
for m in loi:
    print(f"  TRƯỢT {m}")
if not ok and not loi and not luu:
    print("  ĐẠT  không có bộ cài/app-integrity.json - không áp dụng")
sys.exit(1 if loi else 0)
PY
