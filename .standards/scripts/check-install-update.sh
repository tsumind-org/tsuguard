#!/usr/bin/env bash
#
# check-install-update.sh - cổng CHẶN PHÁT HÀNH: cài theo người dùng vào thư mục TsuMIND + cập nhật một chạm.
#
# Chuẩn: docs/INSTALL_LOCATIONS.md mục 1-3, 7 và docs/APP_INTEGRITY.md mục 2.7, 8.1 (chỉ đạo chủ dự án 09/12/2026, phiếu KN-0049).
# Workflow phát hành của repo con `MUST` chạy cổng này TRƯỚC khi tạo Release/đẩy lên cửa hàng; mã thoát khác 0 = không phát hành.
# check-standards.sh mục 5e cũng gọi cổng này (LƯU Ý tới hạn, sau hạn TRƯỢT).
#
#   .standards/scripts/check-install-update.sh [--root <thư mục repo>]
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
#   E. Tauri: tauri.conf.json gộp đè tauri.windows.conf.json (JSON Merge Patch như Tauri) rồi mới kiểm: không gói "msi"/"all",
#      nsis.installMode "currentUser" (bỏ trống = mặc định), nsis.startMenuFolder "TsuMIND", plugins.updater.windows.installMode "quiet".
#      Định dạng JSON5/TOML chưa đọc được ⇒ TRƯỢT (fail-closed).
# Ngoài phạm vi đọc (electron-builder, Velopack, MSIX, bộ cài tự viết khác): tự rà theo INSTALL_LOCATIONS.md mục 3.
# Macro (#define X "..."/#define X = "..." của Inno, !define X "..."/!define X giá_trị của NSIS) được thế trước khi kiểm.
set -euo pipefail

ROOT="."
while [[ $# -gt 0 ]]; do
  case "$1" in
    --root) ROOT="$2"; shift 2 ;;
    -h|--help) sed -n '2,22p' "$0"; exit 0 ;;
    *) echo "tham số lạ: $1" >&2; exit 2 ;;
  esac
done
cd "$ROOT"

exec python3 -I - <<'PY'
import json, os, re, subprocess, sys

loi, ok = [], []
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
    return any(g.startswith(x.lower() + "\\tsumind\\") or g == x.lower() + "\\tsumind" for x in goc_hop_le)

# ---------- A. app-integrity.json ----------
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
        if sc not in ("per-user", "sandbox"):
            loi.append(f'app-integrity.json: "install_scope" = {sc!r} - phải "per-user" (máy tính) hoặc "sandbox" (INSTALL_LOCATIONS.md mục 1)')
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
    elif d is not None:
        loi.append("app-integrity.json: phải là object JSON")
    if len(loi) == l0:
        ok.append("app-integrity.json: install_scope + silent_update hợp lệ")
elif rel_wf or BO_CAI:
    loi.append(f"thiếu app-integrity.json mà có {'workflow phát hành ' + rel_wf[0] if rel_wf else 'bộ cài ' + BO_CAI[0]} (APP_INTEGRITY.md mục 8.1)")

def trong_repo(p):
    rp = os.path.realpath(p)
    return (rp == GOC or rp.startswith(GOC + os.sep)) and os.path.isfile(rp) and not os.path.islink(p)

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
    if setup.get("privilegesrequired", "").lower() != "lowest":
        loi.append(f"{p}: PrivilegesRequired phải là lowest (đang: {setup.get('privilegesrequired', 'không khai = admin')}) - cài theo người dùng, không UAC")
    if "privilegesrequiredoverridesallowed" in setup:
        loi.append(f"{p}: bỏ PrivilegesRequiredOverridesAllowed={setup['privilegesrequiredoverridesallowed']} - cho người dùng chọn cài theo máy (cần UAC)")
    dd = setup.get("defaultdirname", "")
    if not bat_buoc_tsumind(dd, ["{userpf}", "{autopf}", "{localappdata}\\Programs"]):
        loi.append(f"{p}: DefaultDirName={dd or '(trống)'} - phải là {{userpf}}\\TsuMIND\\<Sp> (INSTALL_LOCATIONS.md mục 2)")
    nhom = setup.get("defaultgroupname", "")
    for ic in icons:
        icl = ic.lower()
        if icl.startswith(("{commonprograms}", "{commondesktop}", "{commonstartmenu}", "{commonstartup}")):
            loi.append(f"{p}: lối tắt {ic} nằm ở vùng mọi người dùng - dùng {{autoprograms}}/{{autodesktop}}")
        elif icl.startswith(("{autostartmenu}", "{userstartmenu}")):
            loi.append(f"{p}: lối tắt {ic} ở gốc Start Menu - dùng {{autoprograms}}\\TsuMIND\\")
        elif icl.startswith(("{autoprograms}", "{userprograms}")):
            if not re.match(r"(?i)^\{(auto|user)programs\}\\TsuMIND\\", ic):
                loi.append(f"{p}: lối tắt {ic} - phải nằm trong nhóm Start Menu {{autoprograms}}\\TsuMIND\\ (INSTALL_LOCATIONS.md mục 2)")
        elif icl.startswith("{group}") and not re.match(r"(?i)^TsuMIND(\\|$)", nhom):
            loi.append(f"{p}: lối tắt {ic} dùng {{group}} nhưng DefaultGroupName={nhom or '(trống)'} - phải là TsuMIND")
    if len(loi) == l0:
        ok.append(f"{p}: cài theo người dùng vào TsuMIND")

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
    if any(not re.match(r"(?i)^RequestExecutionLevel\s+user\s*$", d) for d in rel) or (chinh and not rel):
        loi.append(f"{p}: phải có RequestExecutionLevel user (đang: {rel[0] if rel else 'không khai = admin'})")
    idir = [d for d in dong if re.match(r"(?i)^InstallDir\s", d)]
    for d in idir or (["InstallDir (trống)"] if chinh else []):
        v = bo_ngoac(d.split(None, 1)[1]) if len(d.split(None, 1)) > 1 else ""
        if not bat_buoc_tsumind(v, ["$LOCALAPPDATA\\Programs"]):
            loi.append(f"{p}: {d} - phải là $LOCALAPPDATA\\Programs\\TsuMIND\\<Sp> (INSTALL_LOCATIONS.md mục 2)")
    if any(re.match(r"(?i)^SetShellVarContext\s+all\b", d) for d in dong):
        loi.append(f"{p}: SetShellVarContext all - cài/lối tắt cho mọi người dùng bị cấm")
    for d in dong:
        m = re.match(r'(?i)^CreateShortCut\s+(?:/\w+\s+)*"?(\$SMPROGRAMS[^"\s]*)', d)
        if m and not bat_buoc_tsumind(m.group(1).rsplit("\\", 1)[0], ["$SMPROGRAMS"]):
            loi.append(f"{p}: lối tắt {m.group(1)} - phải nằm trong $SMPROGRAMS\\TsuMIND\\")
    if len(loi) == l0 and chinh:
        ok.append(f"{p}: cài theo người dùng vào TsuMIND")

# ---------- D. WiX ----------
for p in [x for x in TEP if x.endswith(".wxs")]:
    raw = re.sub(r"<!--.*?-->", " ", doc(p), flags=re.S)
    l0 = len(loi)
    if re.search(r"<Product\b", raw):
        if not re.search(r'<Package\b[^>]*\bInstallScope\s*=\s*"perUser"', raw):
            loi.append(f'{p}: WiX v3 phải khai <Package InstallScope="perUser"> (mặc định theo máy)')
    elif re.search(r"<Package\b", raw):
        if not re.search(r'<Package\b[^>]*\bScope\s*=\s*"perUser"', raw):
            loi.append(f'{p}: WiX v4+ phải khai <Package Scope="perUser"> (bỏ trống = perMachine)')
    if re.search(r'(?i)InstallPrivileges\s*=\s*"elevated"', raw):
        loi.append(f'{p}: InstallPrivileges="elevated" - cài theo người dùng không cần quyền quản trị')
    if re.search(r"ProgramFiles(6432|64)?Folder", raw):
        loi.append(f"{p}: cài vào ProgramFiles*Folder - phải LocalAppDataFolder\\Programs\\TsuMIND\\<Sp>")
    if re.search(r"<(Package|Product)\b", raw) and not re.search(r'<Directory\b[^>]*\bName\s*=\s*"TsuMIND"', raw):
        loi.append(f'{p}: thiếu thư mục <Directory Name="TsuMIND"> dưới LocalAppDataFolder\\Programs (INSTALL_LOCATIONS.md mục 2)')
    if len(loi) == l0:
        ok.append(f"{p}: WiX cài theo người dùng vào TsuMIND")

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
        if im != "currentUser":
            loi.append(f'{nhan}: bundle.windows.nsis.installMode = "{im}" - phải "currentUser"')
        if nsis.get("startMenuFolder") != "TsuMIND":
            loi.append(f'{nhan}: bundle.windows.nsis.startMenuFolder = {nsis.get("startMenuFolder")!r} - phải "TsuMIND" (lối tắt ...\\Programs\\TsuMIND\\)')
    up = la_dict(d.get("plugins") if isinstance(d, dict) else None).get("updater")
    if isinstance(up, dict):
        wm = la_dict(up.get("windows")).get("installMode", "passive")
        if wm != "quiet":
            loi.append(f'{nhan}: plugins.updater.windows.installMode = "{wm}" - phải "quiet" (không cửa sổ trình cài, APP_INTEGRITY.md mục 2.7)')
    if len(loi) == l0:
        ok.append(f"{nhan}: Tauri cài theo người dùng, Start Menu TsuMIND")

for m in ok:
    print(f"  ĐẠT  {m}")
for m in loi:
    print(f"  TRƯỢT {m}")
if not ok and not loi:
    print("  ĐẠT  không có bộ cài/app-integrity.json - không áp dụng")
sys.exit(1 if loi else 0)
PY
