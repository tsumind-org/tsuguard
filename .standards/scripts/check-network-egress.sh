#!/usr/bin/env bash
# check-network-egress.sh - CỔNG "DỮ LIỆU TUYỆT ĐỐI Ở THIẾT BỊ" (ADR-0008 mục 2.6).
#
# Repo sản phẩm khai đường mạng được phép trong network-egress.json (mẫu: templates/network-egress.json của bộ
# quy ước). Cổng quét tĩnh:
#   1. URL http(s)/ws(s) trong mã nguồn có máy chủ ngoài danh sách (E1/E2 + liên kết mở trình duyệt + E5).
#   2. SDK/thư viện mạng bên thứ ba đã biết trong tệp phụ thuộc (Firebase, Sentry, Supabase, Amplitude...).
#   3. CSP connect-src của web: chỉ 'self' + miền đã khai; cấm *, https:, http:, wss: trần.
#   4. AndroidManifest: allowBackup phải "false"; cấm usesCleartextTraffic="true"; quyền Wi-Fi nội bộ chỉ khi khai E4.
#   5. Thành phần HĐH (ADR-0008 mục 2.7): repo dùng WebView2 (Tauri, wry, Microsoft.Web.WebView2, webview_windows) phải khai
#      "os_components" có "webview2"; Tauri phải có cờ --disable-background-networking (additionalBrowserArgs).
#
# Cách dùng:
#   ./scripts/check-network-egress.sh [--root DIR] [--manifest network-egress.json]
# "kind": "library" (thư viện, không updater) cho phép "update_hosts" rỗng; mặc định "app".
# "kind": "event-web" (web sự kiện riêng tư có máy chủ, ADR-0028, phiếu XD-0026): bắt buộc "adr" trỏ tệp của repo có nhắc ADR-0028;
#   đích máy chủ/trình duyệt khai ở "server_egress": [{"hosts": [...], "from": "server|browser|server+browser", "purpose": "..."}];
#   "update_hosts" (nguồn chính của trang) được rỗng. "server_egress" bị từ chối ở mọi kind khác.
# "kind": "hub-web" (website chính, ADR-0054, phiếu XD-0094): "server_egress" như event-web, nhưng từng máy chủ và "from" phải khớp bảng mục 4
#   ADR-0054 (so đúng tên, không tính tên miền con); "update_hosts" chỉ tsumind.com/tsudev.com; mọi danh sách mở khác rỗng; "scan_exclude" chỉ công cụ dựng; mục có api.telegram.org phải có "redaction_test": tệp kiểm thử.
# "org_identity" (app công vụ dùng định danh đơn vị chủ quản, ADR-0035, phiếu XD-0068; chỉ "kind": "app"): {"adr": tệp của repo nhắc
#   ADR-0035, "issuer": máy chủ OIDC, "egress": [{"hosts": [...], "purpose": "..."}]}; product + miền đơn vị phải có ở bảng mục 4 ADR-0035.
# "signed_feed" (dữ liệu dùng chung có chữ ký, sửa từ trang quản trị riêng, ADR-0037, phiếu XD-0075; chỉ "kind": "app"): {"adr": tệp
#   của repo nhắc ADR-0037, "hosts": [máy chủ phát], "purpose": "..."}; product + máy chủ phải có ở bảng mục 4 ADR-0037.
# "org_workspace" (hệ thống làm việc nhóm của tổ chức, ADR-0044, phiếu XD-0088; chỉ "kind": "app"): {"adr": tệp của repo nhắc ADR-0044,
#   "hosts": [máy chủ API], "purpose": "...", "push_wake": {"provider": "fcm", "purpose": "..."}}; product + máy chủ phải có ở bảng mục 4 ADR-0044.
# Mã thoát: 0 đạt, 1 có vi phạm, 2 tệp khai sai/thiếu (fail-closed).
# Giới hạn: không bắt được URL ghép chuỗi hay mã nhị phân - bổ sung bằng test chế độ máy bay + đo proxy (ADR-0008).
set -euo pipefail

ROOT=""
MANIFEST="network-egress.json"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --root) ROOT="$2"; shift 2 ;;
    --manifest) MANIFEST="$2"; shift 2 ;;
    -h|--help) sed -n '2,/^set -euo/p' "$0" | sed '$d'; exit 0 ;;
    *) echo "Tham số không hiểu: $1" >&2; exit 2 ;;
  esac
done
[[ -n "$ROOT" ]] || ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
command -v python3 >/dev/null 2>&1 || { echo "LỖI: cần python3" >&2; exit 2; }

STD_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exec python3 -I -X utf8 - "$ROOT" "$MANIFEST" "$STD_DIR" <<'PY'
import fnmatch, glob, json, os, re, subprocess, sys

root, manifest_name, std_dir = sys.argv[1], sys.argv[2], sys.argv[3]
mpath = manifest_name if os.path.isabs(manifest_name) else os.path.join(root, manifest_name)

def die(msg):
    print(f"LỖI tệp khai: {msg}", file=sys.stderr)
    sys.exit(2)

try:
    with open(mpath, encoding="utf-8") as f:
        m = json.load(f)
except FileNotFoundError:
    die(f"không có {manifest_name} (ADR-0008 mục 2.6)")
except Exception as e:  # JSON hỏng ⇒ fail-closed
    die(f"{manifest_name} không phải JSON hợp lệ: {e}")

if not isinstance(m, dict) or m.get("v") != 1:
    die('"v" phải là 1')
if not isinstance(m.get("product"), str) or not m["product"]:
    die('thiếu "product"')

# Tên miền đủ điều kiện: ít nhất hai nhãn. Chặn khai "com"/"io" (host_ok so theo hậu tố ⇒ mở cả vùng), dấu cách, '@', '*', cổng.
DOMAIN_RE = re.compile(r"(?=.{1,253}$)(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z0-9-]{2,63}")

def norm_hosts(v):
    """Danh sách tên miền đã chuẩn hoá, hoặc None nếu có phần tử sai khuôn."""
    if not isinstance(v, list) or not all(isinstance(x, str) for x in v):
        return None
    out = [x.lower().lstrip(".").rstrip(".") for x in v]
    return out if all(DOMAIN_RE.fullmatch(x) for x in out) else None

def host_list(key):
    v = norm_hosts(m.get(key, []))
    if v is None:
        die(f'"{key}" phải là danh sách tên miền đủ điều kiện (>= 2 nhãn, không scheme/cổng/đường dẫn/ký tự đại diện)')
    return v

def bang_duyet(so, nhan):
    """Nội dung mục 4 (bảng chủ dự án duyệt) của ADR-<so> trong BỘ QUY ƯỚC cạnh cổng (.standards/ ở repo con - sync --check bắt sửa
    trộm), không đọc từ tài liệu của repo."""
    adrs = glob.glob(os.path.join(std_dir, "docs", "adr", f"{so}-*.md"))
    if len(adrs) != 1:
        die(f"không tìm thấy ADR-{so} của bộ quy ước cạnh cổng - không xác nhận được {nhan}")
    with open(adrs[0], encoding="utf-8") as f:
        txt = f.read()
    # Bỏ khối mã và chú thích HTML trước khi dò: dòng ví dụ trong đó không phải dòng duyệt (rà PR #430).
    txt = re.sub(r"^(```|~~~).*?^\1[^\n]*$", "", txt, flags=re.S | re.M)
    txt = re.sub(r"<!--.*?-->", "", txt, flags=re.S)
    sec = re.findall(r"^## 4\..*?(?=^## )", txt, re.S | re.M)
    if len(sec) != 1:
        die(f"ADR-{so} của bộ quy ước phải có đúng một mục 4 - không xác nhận được {nhan}")
    if re.search(r"```|~~~|<!--|<pre|^(?: {4}|\t)\s*\|", sec[0], re.M | re.I):  # khối không đóng/lồng: không phân biệt được ví dụ với dòng duyệt
        die(f"mục 4 ADR-{so} của bộ quy ước còn khối mã/chú thích chưa đóng hoặc bảng thụt lề - không xác nhận được {nhan}")
    return sec[0]

def kiem_adr_rieng(adr, so, nhan):
    """"adr" phải là tài liệu RIÊNG của repo (không .standards/, không symlink ra ngoài) có nhắc ADR-<so>."""
    root_real = os.path.realpath(root)
    if isinstance(adr, str) and "\0" in adr:
        die('"adr" có ký tự không hợp lệ')
    real = os.path.realpath(os.path.join(root, adr)) if isinstance(adr, str) and adr and not os.path.isabs(adr) else ""
    if not real or os.path.commonpath([real, root_real]) != root_real or not os.path.isfile(real):
        die(f'{nhan} cần "adr" trỏ tệp có thật trong repo (ADR/ARCHITECTURE nhắc ADR-{so})')
    if os.path.commonpath([real, os.path.join(root_real, ".standards")]) == os.path.join(root_real, ".standards"):
        die('"adr" phải là tài liệu riêng của repo (vd. docs/ARCHITECTURE.md), không phải bản sao bộ quy ước .standards/')
    with open(real, encoding="utf-8", errors="replace") as f:
        if not re.search(rf"\bADR-{so}\b", f.read()):
            die(f'"adr" ({adr}) phải nhắc ADR-{so} ({nhan})')

update_hosts = host_list("update_hosts")
browser_hosts = host_list("allow_open_in_browser")
kind = m.get("kind", "app")  # "library": thư viện/crate/gói dùng chung - không updater, không bản kê (LO2 03/12/2026)
if kind not in ("app", "library", "event-web", "hub-web"):
    die('"kind" phải là "app" (mặc định), "library", "event-web" hoặc "hub-web"')
if kind == "event-web":
    # Chỉ sản phẩm chủ dự án đã duyệt (bảng mục 4 ADR-0028, phiếu XD-0026) mới được khai đích máy chủ.
    duyet = set(re.findall(r"^\|[^|\n]*\|\s*`([^`]+)`\s*\|", bang_duyet("0028", "loại event-web"), re.M))
    if m["product"] not in duyet:
        die(f'"product" {m["product"]!r} chưa có trong bảng mục 4 ADR-0028 (chủ dự án duyệt) - không được khai "kind": "event-web"')
    kiem_adr_rieng(m.get("adr"), "0028", '"kind": "event-web"')
hub_duyet = {}  # máy chủ -> "from" đã duyệt
if kind == "hub-web":
    for sp, h, tu in re.findall(r"^\|[^|\n]*\|\s*`([^`]+)`\s*\|\s*`([^`]+)`\s*\|\s*([a-z+]+)\s*\|", bang_duyet("0054", "loại hub-web"), re.M):
        if sp == m["product"]:
            hub_duyet[h.lower()] = tu
    if not hub_duyet:
        die(f'"product" {m["product"]!r} chưa có trong bảng mục 4 ADR-0054 (chủ dự án duyệt) - không được khai "kind": "hub-web"')
    kiem_adr_rieng(m.get("adr"), "0054", '"kind": "hub-web"')
    for h in update_hosts:
        if not any(h == d or h.endswith("." + d) for d in ("tsumind.com", "tsudev.com")):
            die(f'"update_hosts" của hub-web chỉ nhận tsumind.com, tsudev.com và tên miền con: {h!r} (ADR-0054 mục 2)')
    for ten in ("exceptions", "allow_open_in_browser", "neutral_hosts", "local_network"):  # mọi cửa khác đều vòng qua bảng duyệt
        if m.get(ten):
            die(f'hub-web không dùng "{ten}" - đích mới phải có dòng ở bảng mục 4 ADR-0054')
    # fnmatch: '*' khớp cả '/'. Chỉ nhận mẫu bắt đầu bằng đúng thư mục công cụ dựng, không phải mã chạy ở production.
    for g in m.get("scan_exclude") or []:
        if not isinstance(g, str) or not g.startswith(("scripts/", "packages/brand/build-", "packages/ui/.storybook/")):
            die(f'"scan_exclude" của hub-web chỉ nhận scripts/, packages/brand/build-*, packages/ui/.storybook/: {g!r} (ADR-0054 mục 2)')

def kiem_tep_test(p, nhan):
    root_real = os.path.realpath(root)
    real = os.path.realpath(os.path.join(root, p)) if isinstance(p, str) and p and "\0" not in p and not os.path.isabs(p) else ""
    if not real or os.path.commonpath([real, root_real]) != root_real or not os.path.isfile(real) or not TEST_FILE.search(os.path.basename(real)):
        die(f'{nhan} phải trỏ tệp kiểm thử có thật trong repo (ADR-0054 mục 2 điểm 3)')
    if ".standards" in os.path.relpath(real, root_real).split(os.sep):
        die(f'{nhan} phải là kiểm thử của repo, không phải bản sao bộ quy ước')
    with open(real, encoding="utf-8", errors="replace") as f:
        if not re.search(r"(?i)telegram", f.read()):
            die(f'{nhan} phải kiểm chính lượt gửi Telegram (tệp không nhắc Telegram)')

TEST_FILE = re.compile(r"(?i)(?:^|[._-])(?:test|spec)[._-](?:.*\.)?(?:[cm]?[jt]sx?|py|sh)$")
server_egress = m.get("server_egress", [])
if not isinstance(server_egress, list):
    die('"server_egress" phải là danh sách')
if server_egress and kind not in ("event-web", "hub-web"):
    die('"server_egress" chỉ hợp lệ với "kind": "event-web" (ADR-0028) hoặc "hub-web" (ADR-0054)')
srv_hosts = []
for i, e in enumerate(server_egress):
    if not isinstance(e, dict):
        die(f"server_egress[{i}] phải là đối tượng")
    hs = norm_hosts(e.get("hosts"))
    if not hs:
        die(f'server_egress[{i}].hosts phải là danh sách tên miền đủ điều kiện khác rỗng (không scheme/cổng/đường dẫn/ký tự đại diện)')
    if e.get("from") not in ("server", "browser", "server+browser"):
        die(f'server_egress[{i}].from phải là "server", "browser" hoặc "server+browser"')
    if not isinstance(e.get("purpose"), str) or not e["purpose"].strip():
        die(f'server_egress[{i}].purpose phải ghi mục đích')
    if kind == "hub-web":
        for h in hs:
            if hub_duyet.get(h) != e["from"]:
                die(f'server_egress[{i}]: {h!r} với from {e["from"]!r} không khớp dòng nào ở bảng mục 4 ADR-0054 (chủ dự án duyệt từng máy chủ)')
        if "api.telegram.org" in hs:
            kiem_tep_test(e.get("redaction_test"), f'server_egress[{i}].redaction_test')
    srv_hosts += hs
# App công vụ dùng định danh đơn vị chủ quản (ADR-0035, phiếu XD-0068): product VÀ miền đơn vị do chủ dự án duyệt trong bộ quy ước.
org_hosts = []
HANG_0035 = re.compile(r"^\|[^|\n]*\|\s*`([^`]+)`\s*\|\s*`([^`]+)`\s*\|", re.M)
if "org_identity" in m:
    oi = m["org_identity"]
    if not isinstance(oi, dict):
        die('"org_identity" phải là đối tượng')
    if kind != "app":
        die('"org_identity" chỉ hợp lệ với "kind": "app" (ADR-0035)')
    la = sorted(set(oi) - {"adr", "issuer", "egress"})
    if la:
        die(f'"org_identity" có trường lạ: {", ".join(la)}')
    mien = {d.lower() for sp, d in HANG_0035.findall(bang_duyet("0035", "ngoại lệ org_identity")) if sp == m["product"]}
    if not mien:
        die(f'"product" {m["product"]!r} chưa có trong bảng mục 4 ADR-0035 (chủ dự án duyệt) - không được khai "org_identity"')
    kiem_adr_rieng(oi.get("adr"), "0035", '"org_identity"')
    eg = oi.get("egress")
    if not isinstance(eg, list) or not eg:
        die('"org_identity.egress" phải là danh sách khác rỗng')
    for i, e in enumerate(eg):
        hs = norm_hosts(e.get("hosts")) if isinstance(e, dict) else None
        if isinstance(e, dict) and set(e) - {"hosts", "purpose"}:
            die(f'org_identity.egress[{i}] chỉ nhận "hosts" và "purpose"')
        if not hs:
            die(f'org_identity.egress[{i}].hosts phải là danh sách tên miền đủ điều kiện khác rỗng')
        for h in hs:
            if not any(h.endswith("." + d) for d in mien):
                die(f'org_identity.egress[{i}]: {h!r} không phải tên miền con cụ thể của miền đã duyệt ({", ".join(sorted(mien))}, ADR-0035 mục 4)')
        if not isinstance(e.get("purpose"), str) or not e["purpose"].strip():
            die(f'org_identity.egress[{i}].purpose phải ghi mục đích')
        org_hosts += hs
    iss = norm_hosts([oi.get("issuer")])
    if not iss or iss[0] not in org_hosts:
        die('"org_identity.issuer" phải là tên miền máy chủ định danh và có trong "egress"')
if not update_hosts and kind == "app":
    die('"update_hosts" rỗng - tối thiểu phải có máy chủ bản kê phiên bản (E1); thư viện khai "kind": "library"')
local_network = m.get("local_network", False)
if not isinstance(local_network, bool):
    die('"local_network" phải là true/false')
exc_hosts = []
exceptions = m.get("exceptions", [])
if not isinstance(exceptions, list):
    die('"exceptions" phải là danh sách')
for i, e in enumerate(exceptions):
    if not isinstance(e, dict):
        die(f"exceptions[{i}] phải là đối tượng")
    adr = e.get("adr")
    if not isinstance(adr, str) or not os.path.isfile(os.path.join(root, adr)):
        die(f'exceptions[{i}].adr phải trỏ tới ADR có thật của repo (E5)')
    meth = e.get("methods")
    if not isinstance(meth, list) or not meth or not set(meth) <= {"HEAD", "GET"}:
        die(f'exceptions[{i}].methods chỉ gồm HEAD/GET')
    hs = e.get("hosts")
    if hs == "user-provided":
        continue
    hs = norm_hosts(hs)
    if hs is None:
        die(f'exceptions[{i}].hosts phải là "user-provided" hoặc danh sách tên miền đủ điều kiện')
    exc_hosts += hs
# Miền đơn vị (mọi dòng bảng ADR-0035) CHỈ đi qua org_identity: khai ở danh sách khác là lách điều kiện của ngoại lệ. Riêng mở trình
# duyệt: sản phẩm được duyệt khai tên miền con cụ thể. Bộ quy ước cũ chưa có ADR-0035 ⇒ chưa có miền nào để kiểm.
# Miền đơn vị từng được duyệt rồi gỡ (ADR-0035 mục 4): không còn trong bảng nhưng vẫn cấm khai ở mọi danh sách, mọi sản phẩm.
MIEN_DV_DA_GO = ("xanuicam.vn",)
mien_dv = set()
if glob.glob(os.path.join(std_dir, "docs", "adr", "0035-*.md")):
    hang_dv = HANG_0035.findall(bang_duyet("0035", "miền đơn vị"))
    hang_dv += [("", d) for d in MIEN_DV_DA_GO if d not in {x.lower() for _, x in hang_dv}]
    for sp, d in hang_dv:
        d = d.lower()
        mien_dv.add(d)
        for ten, ds in (("update_hosts", update_hosts), ("exceptions", exc_hosts), ("server_egress", srv_hosts),
                        ("neutral_hosts", host_list("neutral_hosts")), ("allow_open_in_browser", browser_hosts)):
            for h in ds:
                if h != d and not h.endswith("." + d) and not d.endswith("." + h):  # cả miền cha: host_ok so theo hậu tố
                    continue
                if ten == "allow_open_in_browser" and h.endswith("." + d) and org_hosts and sp == m["product"]:
                    continue
                die(f'"{ten}" có {h!r}: miền đơn vị {d} chỉ được khai trong "org_identity" của sản phẩm đã duyệt (ADR-0035 mục 3)')
# Dữ liệu dùng chung có chữ ký (ADR-0037, phiếu XD-0075): app chỉ tải từ máy chủ phát; máy chủ quản trị chỉ được nhắc trong admin/.
HANG_0037 = re.compile(r"^\|[^|\n]*\|\s*`([^`]+)`\s*\|\s*`([^`]+)`\s*\|\s*`([^`]+)`\s*\|", re.M)
feed_hosts = []
admin_hosts = []  # đích của máy chủ quản trị, CHỈ áp cho mã trong admin/
may_phat, may_qt = {}, {}  # máy chủ -> product, mọi dòng bảng
if "signed_feed" in m or glob.glob(os.path.join(std_dir, "docs", "adr", "0037-*.md")):
    muc4 = bang_duyet("0037", "ngoại lệ signed_feed")
    for dong in re.findall(r"^[ \t]*\|.*$", muc4, re.M)[2:]:  # bỏ dòng tiêu đề + dòng kẻ
        if not HANG_0037.match(dong):
            die("mục 4 ADR-0037 của bộ quy ước có dòng bảng sai khuôn - không xác nhận được ngoại lệ signed_feed")
    for sp, phat, qt in HANG_0037.findall(muc4):
        may_phat[phat.lower()] = sp
        may_qt[qt.lower()] = sp

# Hệ thống làm việc nhóm của tổ chức (ADR-0044, phiếu XD-0088): máy chủ API chỉ sản phẩm có tên được gọi.
HANG_0044 = re.compile(r"^\|[^|\n]*\|\s*`([^`]+)`\s*\|\s*`([^`]+)`\s*\|\s*`([^`]+)`\s*\|\s*`(fcm|khong)`\s*\|", re.M)
api_hosts, push_fcm = [], False
may_api, day_duyet = {}, {}  # máy chủ API (chính + thử) -> product; product -> cách đẩy được duyệt
if "org_workspace" in m or glob.glob(os.path.join(std_dir, "docs", "adr", "0044-*.md")):
    muc4_ws = bang_duyet("0044", "ngoại lệ org_workspace")
    for dong in re.findall(r"^[ \t]*\|.*$", muc4_ws, re.M)[2:]:
        if not HANG_0044.match(dong):
            die("mục 4 ADR-0044 của bộ quy ước có dòng bảng sai khuôn - không xác nhận được ngoại lệ org_workspace")
    for sp, chinh, thu, day in HANG_0044.findall(muc4_ws):
        may_api[chinh.lower()] = may_api[thu.lower()] = sp
        day_duyet[sp] = day

def thuoc(h, ds):
    h = h.lower().strip(".")
    return any(h == d or h.endswith("." + d) for d in ds)

if "signed_feed" in m:
    sf = m["signed_feed"]
    if not isinstance(sf, dict):
        die('"signed_feed" phải là đối tượng')
    if kind != "app":
        die('"signed_feed" chỉ hợp lệ với "kind": "app" (ADR-0037)')
    la = sorted(set(sf) - {"adr", "hosts", "purpose", "admin_egress"})
    if la:
        die(f'"signed_feed" có trường lạ: {", ".join(la)}')
    duyet_phat = {h for h, sp in may_phat.items() if sp == m["product"]}
    if not duyet_phat:
        die(f'"product" {m["product"]!r} chưa có trong bảng mục 4 ADR-0037 (chủ dự án duyệt) - không được khai "signed_feed"')
    kiem_adr_rieng(sf.get("adr"), "0037", '"signed_feed"')
    feed_hosts = norm_hosts(sf.get("hosts"))
    if not feed_hosts:
        die('"signed_feed.hosts" phải là danh sách tên miền đủ điều kiện khác rỗng')
    for h in feed_hosts:
        if h not in duyet_phat:
            die(f'"signed_feed.hosts": {h!r} không phải máy chủ phát đã duyệt ({", ".join(sorted(duyet_phat))}, ADR-0037 mục 4)')
    if not isinstance(sf.get("purpose"), str) or not sf["purpose"].strip():
        die('"signed_feed.purpose" phải ghi mục đích')
    ae = sf.get("admin_egress", [])
    if not isinstance(ae, list):
        die('"signed_feed.admin_egress" phải là danh sách')
    for i, e in enumerate(ae):
        if not isinstance(e, dict) or set(e) - {"hosts", "purpose"}:
            die(f'signed_feed.admin_egress[{i}] phải là đối tượng chỉ có "hosts" và "purpose"')
        hs = norm_hosts(e.get("hosts"))
        if not hs:
            die(f'signed_feed.admin_egress[{i}].hosts phải là danh sách tên miền đủ điều kiện khác rỗng')
        if not isinstance(e.get("purpose"), str) or not e["purpose"].strip():
            die(f'signed_feed.admin_egress[{i}].purpose phải ghi mục đích')
        for h in hs:
            if thuoc(h, mien_dv) or thuoc(h, may_phat) or thuoc(h, may_qt):
                die(f'signed_feed.admin_egress[{i}]: {h!r} là miền đơn vị hoặc máy chủ phát/quản trị, không khai ở đây (ADR-0037 mục 3)')
        admin_hosts += hs
if "org_workspace" in m:
    ow = m["org_workspace"]
    if not isinstance(ow, dict):
        die('"org_workspace" phải là đối tượng')
    if kind != "app":
        die('"org_workspace" chỉ hợp lệ với "kind": "app" (ADR-0044)')
    la = sorted(set(ow) - {"adr", "hosts", "purpose", "push_wake"})
    if la:
        die(f'"org_workspace" có trường lạ: {", ".join(la)}')
    duyet_api = {h for h, sp in may_api.items() if sp == m["product"]}
    if not duyet_api:
        die(f'"product" {m["product"]!r} chưa có trong bảng mục 4 ADR-0044 (chủ dự án duyệt) - không được khai "org_workspace"')
    kiem_adr_rieng(ow.get("adr"), "0044", '"org_workspace"')
    api_hosts = norm_hosts(ow.get("hosts"))
    if not api_hosts:
        die('"org_workspace.hosts" phải là danh sách tên miền đủ điều kiện khác rỗng')
    for h in api_hosts:
        if h not in duyet_api:
            die(f'"org_workspace.hosts": {h!r} không phải máy chủ API đã duyệt ({", ".join(sorted(duyet_api))}, ADR-0044 mục 4)')
    if not isinstance(ow.get("purpose"), str) or not ow["purpose"].strip():
        die('"org_workspace.purpose" phải ghi mục đích')
    if "push_wake" in ow:
        pw = ow["push_wake"]
        if not isinstance(pw, dict) or set(pw) != {"provider", "purpose"} or pw["provider"] != "fcm":
            die('"org_workspace.push_wake" phải là {"provider": "fcm", "purpose": "..."}')
        if not isinstance(pw["purpose"], str) or not pw["purpose"].strip():
            die('"org_workspace.push_wake.purpose" phải ghi mục đích')
        if day_duyet.get(m["product"]) != "fcm":
            die('"org_workspace.push_wake": sản phẩm chưa được duyệt đẩy qua FCM (ADR-0044 mục 4)')
        push_fcm = True
for ten, ds in (("update_hosts", update_hosts), ("exceptions", exc_hosts), ("server_egress", srv_hosts), ("org_identity", org_hosts),
                ("signed_feed.admin_egress", admin_hosts), ("neutral_hosts", host_list("neutral_hosts")), ("allow_open_in_browser", browser_hosts)):
    for h in ds:
        if thuoc(h, may_api):
            die(f'"{ten}" có {h!r}: máy chủ API của tổ chức chỉ khai ở "org_workspace" (ADR-0044 mục 3)')
        if h == "fcm.googleapis.com" or "fcm.googleapis.com".endswith("." + h):  # cả miền cha: host_ok so theo hậu tố
            die(f'"{ten}" có {h!r}: máy chủ FCM chỉ mở qua "org_workspace.push_wake", chỉ cho mã trong server/ (ADR-0044 mục 2.2)')
for ten, ds in (("update_hosts", update_hosts), ("exceptions", exc_hosts), ("server_egress", srv_hosts), ("org_identity", org_hosts),
                ("neutral_hosts", host_list("neutral_hosts")), ("allow_open_in_browser", browser_hosts)):
    for h in ds:
        if thuoc(h, may_phat) or thuoc(h, may_qt):
            die(f'"{ten}" có {h!r}: máy chủ phát chỉ khai ở "signed_feed", máy chủ quản trị không khai ở đâu (ADR-0037 mục 3)')

# Nhắc tên máy chủ ở bất kỳ dạng nào (URL hay Uri.https("máy chủ", ...)): miền cha tsumind.com đã khai không che được.
def re_ten(ds):
    if not ds:
        return None
    return re.compile(r"(?i)(?<![\w-])(?:" + "|".join(re.escape(d) for d in sorted(ds)) + r")(?![\w-]|\.\w)")
RE_PHAT, RE_QT = re_ten(may_phat), re_ten(may_qt)
RE_API = re_ten(may_api)
RE_API_CON = re.compile(r"(?i)[\w}*-]\.(?:" + "|".join(re.escape(d) for d in sorted(may_api)) + r")(?![\w-]|\.\w)") if may_api else None
FCM_HOSTS = {"fcm.googleapis.com", "oauth2.googleapis.com"}  # chỉ máy chủ của tổ chức gọi, chỉ khi đã khai push_wake
RE_FCM = re_ten(FCM_HOSTS)
RE_PHAT_CON = re.compile(r"(?i)[\w-]\.(?:" + "|".join(re.escape(d) for d in sorted(may_phat)) + r")(?![\w-]|\.\w)") if may_phat else None
DART_HTTP = re.compile(r"\bUri\.http\s*\(|\bscheme\s*[:=]\s*[\"'](?:http|ws)[\"']")

def loi_0037(rel, s):
    """Vi phạm ADR-0037 mục 3 trong đoạn mã s, hoặc None."""
    if RE_QT and RE_QT.search(s) and not (feed_hosts and rel.startswith("admin/")):
        return "nhắc máy chủ quản trị ngoài admin/ của sản phẩm đã khai signed_feed (ADR-0037 mục 3)"
    if RE_PHAT and any(x.group(0).lower() not in feed_hosts for x in RE_PHAT.finditer(s)):
        return "nhắc máy chủ phát dữ liệu mà chưa khai signed_feed (ADR-0037 mục 3)"
    if RE_PHAT_CON and RE_PHAT_CON.search(s):
        return "nhắc miền con của máy chủ phát dữ liệu - chỉ đúng máy chủ đã duyệt (ADR-0037 mục 4)"
    if RE_API and any(x.group(0).lower() not in api_hosts for x in RE_API.finditer(s)):
        return "nhắc máy chủ API của tổ chức mà chưa khai org_workspace (ADR-0044 mục 3)"
    if RE_API_CON and RE_API_CON.search(s):
        return "nhắc miền con của máy chủ API - chỉ đúng máy chủ đã duyệt (ADR-0044 mục 4)"
    if DART_HTTP.search(s) and RE_API and RE_API.search(s):
        return "lối không mã hoá (Uri.http, scheme http) tới máy chủ API của tổ chức - phải https (ADR-0044 mục 3)"
    if RE_FCM.search(s) and ("fcm.googleapis.com" in s.lower() or api_hosts) and not (push_fcm and rel.startswith("server/")):
        return "nhắc máy chủ gửi FCM ngoài server/ của sản phẩm đã khai push_wake (ADR-0044 mục 3)"
    if DART_HTTP.search(s) and (RE_PHAT and RE_PHAT.search(s) or RE_QT and RE_QT.search(s)):
        return "Uri.http không mã hoá tới máy chủ phát/quản trị - phải https (ADR-0037 mục 3)"
    return None

scan_exclude = m.get("scan_exclude", [])
if not isinstance(scan_exclude, list) or not all(isinstance(x, str) for x in scan_exclude):
    die('"scan_exclude" phải là danh sách mẫu glob')

# Thành phần hệ điều hành (ADR-0008 mục 2.7, v13.4.0): kết nối của WebView2... không phải đường E1-E5 của sản phẩm.
OS_NAMES = {"webview2", "android-webview", "wkwebview", "webkitgtk"}
os_components = m.get("os_components", [])
if not isinstance(os_components, list):
    die('"os_components" phải là danh sách')
os_declared = set()
for i, c in enumerate(os_components):
    if not isinstance(c, dict):
        die(f"os_components[{i}] phải là đối tượng")
    if c.get("name") not in OS_NAMES:
        die(f'os_components[{i}].name phải là một trong {sorted(OS_NAMES)}')
    if c.get("when") not in ("window-open", "background"):
        die(f'os_components[{i}].when phải là "window-open" hoặc "background"')
    for key in ("adr", "disclosed_in"):
        v = c.get(key)
        if not isinstance(v, str) or not v or os.path.isabs(v) or not os.path.isfile(os.path.join(root, v)):
            die(f'os_components[{i}].{key} phải trỏ tới tệp có thật của repo (ADR đo mạng / trang quyền riêng tư)')
    os_declared.add(c["name"])

neutral_extra = host_list("neutral_hosts")  # không gian tên XML/định dạng tệp riêng của repo - không phải đường mạng
allowed = set(update_hosts + browser_hosts + exc_hosts + srv_hosts + org_hosts + feed_hosts + api_hosts)

# Máy chủ không phải đường mạng: không gian tên XML/lược đồ, giấy phép, tên miền dành riêng cho ví dụ/test (RFC 2606/6761).
NEUTRAL = {
    "www.w3.org", "w3.org", "schemas.android.com", "schemas.microsoft.com", "schemas.openxmlformats.org",
    "json-schema.org", "ns.adobe.com", "purl.org", "xmlns.com", "www.apache.org", "apache.org", "opensource.org",
    "www.gnu.org", "gnu.org", "spdx.org", "www.mozilla.org", "creativecommons.org", "schema.org",
    "localhost", "127.0.0.1", "0.0.0.0", "[::1]",
}
# URL lược đồ trên máy chủ chuyển hướng CHUNG: miễn theo URL đầy đủ, KHÔNG miễn cả máy chủ (phiếu KN-0004 - dòng
# `# yaml-language-server: $schema=...` đầu manifest winget tự sinh; `aka.ms/<khác>` vẫn trượt).
NEUTRAL_URL = re.compile(r"https://aka\.ms/winget-manifest\.[A-Za-z]+\.\d+(?:\.\d+){0,3}\.schema\.json(?![\w./?#-])")
NEUTRAL_SUFFIX = ("example", "invalid", "test", "localhost", "example.com", "example.org", "example.net")  # so theo nhãn, không theo chuỗi

def is_private_ip(h):
    if re.fullmatch(r"10\.\d+\.\d+\.\d+|192\.168\.\d+\.\d+|169\.254\.\d+\.\d+", h):
        return True
    mm = re.fullmatch(r"172\.(\d+)\.\d+\.\d+", h)
    return bool(mm and 16 <= int(mm.group(1)) <= 31)

def host_ok(h):
    h = h.lower().rstrip(".")
    if h in NEUTRAL or h in neutral_extra or any(h == x or h.endswith("." + x) for x in NEUTRAL_SUFFIX) or h.endswith(".local") and local_network:
        return True
    if is_private_ip(h):
        return local_network
    if kind == "hub-web" and h in srv_hosts:
        return True
    return any(h == a or h.endswith("." + a) for a in (update_hosts if kind == "hub-web" else allowed))

SKIP_DIRS = {".git", "node_modules", "vendor", "build", "dist", "target", ".dart_tool", ".gradle", "Pods", ".standards",
             "third_party", "docs", "logs", ".github", "test", "tests", "__tests__", "testdata", "fixtures", "bin", "obj",
             ".next", ".astro", ".svelte-kit", "coverage", ".venv", "venv"}
CODE_EXT = {".dart", ".kt", ".kts", ".java", ".swift", ".m", ".rs", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".vue",
            ".svelte", ".astro", ".cs", ".xaml", ".py", ".go", ".c", ".cc", ".cpp", ".h", ".hpp", ".html", ".htm"}
GENERATED = re.compile(r"(\.g\.dart|\.freezed\.dart|\.pb\.\w+|frb_generated[^/]*|\.generated\.\w+|\.min\.js)$")
COMMENT_LINE = re.compile(r"^\s*(//|#|\*|/\*|<!--|--|;)")  # không có dấu nháy đơn: đó là chuỗi Dart/JS xuống dòng, không phải chú thích
XMLNS_BEFORE = re.compile(r"(xmlns(:[\w.-]+)?|[Nn]amespace\w*|_NS|NS_\w*)\s*[=:(,]\s*[\"'@]?$")
TEST_NAME = re.compile(r"(_test\.|\.test\.|\.spec\.|_spec\.|Tests?\.cs$|Test\.kt$|Test\.java$|^tests\.rs$)")
RUST_TEST_ATTR = re.compile(r"^\s*#\[cfg\(test\)\]\s*$")
RUST_TEST_MOD = re.compile(r"^\s*(pub(\([\w:]+\))?\s+)?mod\s+\w+\s*\{")

KHONG_MA_HOA = re.compile(r"(?i)(?:http|ws)://")

def la_don_vi(h):
    """Máy chủ bắt buộc mã hoá: miền đơn vị (bảng ADR-0035), máy chủ phát + quản trị (bảng ADR-0037)."""
    return thuoc(h, mien_dv) or thuoc(h, may_phat) or thuoc(h, may_qt) or thuoc(h, may_api)

# Gói nhắn tin FCM và lõi nó cần: chỉ khi khai push_wake (ADR-0044 mục 2.2). Mọi gói Firebase khác vẫn là vi phạm.
FCM_PUB = {"firebase_core", "firebase_messaging"}
FCM_GRADLE = re.compile(r"com\.google\.gms(?:\.|:)google-services(?![\w-])|com\.google\.firebase:firebase-(?:messaging|bom)(?![\w-])")

def goi_fcm_duoc_phep(rel, mt, text):
    if not push_fcm:
        return False
    if os.path.basename(rel) == "pubspec.yaml":
        return mt.group(1) in FCM_PUB
    return rel.endswith((".gradle", ".gradle.kts")) and bool(FCM_GRADLE.match(text, mt.start(1)))

def excluded(rel):
    return any(fnmatch.fnmatch(rel, g) for g in scan_exclude)

def files():
    try:
        out = subprocess.run(["git", "-C", root, "ls-files", "-co", "--exclude-standard"], capture_output=True,
                             text=True, check=True).stdout.splitlines()
    except Exception:
        out = []
        for d, dirs, fs in os.walk(root):
            dirs[:] = [x for x in dirs if x not in SKIP_DIRS]
            out += [os.path.relpath(os.path.join(d, f), root) for f in fs]
    for rel in sorted(set(out)):
        parts = rel.split("/")
        if any(p in SKIP_DIRS for p in parts[:-1]) or excluded(rel):
            continue
        yield rel

# phần userinfo@ (https://user:tok@host, https://x:${TOKEN}@host) bỏ qua trước khi tách host - RFC 3986 3.2.1
URL_RE = re.compile(r"(?i)\b(?:https?|wss?)://(?:[\w.~%!$&()*+,;=:{}-]*@)?(\[[0-9a-fA-F:]+\]|[A-Za-z0-9._-]+)")
INTERP_RE = re.compile(r"\$\{|\{\{?|\$\(|#\{|\$[A-Za-z_]|%[sd]|\{[A-Za-z_]")  # nội suy chuỗi ngay sau phần máy chủ
SDK_RE = {
    "package.json": re.compile(r'"(firebase|firebase-admin|@firebase/[^"]+|@sentry/[^"]+|@amplitude/[^"]+|amplitude-js|mixpanel[^"]*|@supabase/[^"]+|'
                               r'posthog[^"]*|@segment/[^"]+|react-ga[^"]*|@vercel/analytics|onesignal[^"]*|appcenter[^"]*|'
                               r'@datadog/[^"]+|logrocket|@bugsnag/[^"]+|bugsnag[^"]*|newrelic|@google-analytics/[^"]+)"\s*:'),
    "pubspec.yaml": re.compile(r"^\s*['\"]?(firebase_[a-z_]+|sentry[a-z_]*|supabase[a-z_]*|amplitude[a-z_]*|mixpanel[a-z_]*|onesignal[a-z_]*|"
                               r"posthog[a-z_]*|appcenter[a-z_]*|google_mobile_ads|datadog[a-z_]*|bugsnag[a-z_]*)['\"]?\s*:", re.M),
    "Cargo.toml": re.compile(r"^\s*(sentry[a-z_-]*|posthog[a-z_-]*|opentelemetry-otlp|datadog[a-z_-]*)\s*=", re.M),
    ".csproj": re.compile(r'Include="(Sentry[^"]*|Microsoft\.AppCenter[^"]*|Microsoft\.ApplicationInsights[^"]*|(?:Xamarin\.)?Firebase[^"]*|'
                          r'Mixpanel[^"]*|Segment[^"]*|Bugsnag[^"]*)"'),
    ".gradle": re.compile(r"(com\.google\.firebase|io\.sentry|com\.amplitude|com\.mixpanel|com\.onesignal|com\.microsoft\.appcenter|"
                          r"play-services-ads|play-services-measurement|com\.google\.gms:google-services|com\.bugsnag|com\.datadoghq|com\.google\.gms\.google-services)"),
}

def sdk_rule(rel):
    base = os.path.basename(rel)
    if base in ("package.json", "pubspec.yaml", "Cargo.toml"):
        return SDK_RE[base]
    if base.endswith(".csproj"):
        return SDK_RE[".csproj"]
    if base.endswith((".gradle", ".gradle.kts")) or base == "libs.versions.toml":
        return SDK_RE[".gradle"]
    return None

viol = []
webview2_src = []   # tệp cho thấy repo dùng WebView2
tauri_confs = []    # tauri.conf.json*/Tauri.toml
hardened = False    # đã thấy cờ --disable-background-networking (cấu hình Tauri hoặc mã Rust)
WV2_DEP = {
    "Cargo.toml": re.compile(r"^\s*(tauri|wry)\s*=", re.M),
    "pubspec.yaml": re.compile(r"^\s*webview_windows\s*:", re.M),
    ".csproj": re.compile(r'Include="Microsoft\.Web\.WebView2"'),
}
CSP_BARE = {"*", "https:", "http:", "wss:", "ws:"}
CSP_SRC = re.compile(r"(?i)^(?:(?:https?|wss?)://)?(\*\.)?[A-Za-z0-9_-]+(\.[A-Za-z0-9_-]+)+\.?(:\d+|:\*)?(/\S*)?$")

for rel in files():
    path = os.path.join(root, rel)
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            text = f.read()
    except (IsADirectoryError, FileNotFoundError, PermissionError):
        continue
    base = os.path.basename(rel)
    ext = os.path.splitext(base)[1].lower()

    if base in ("tauri.conf.json", "tauri.conf.json5", "Tauri.toml") or re.fullmatch(r"tauri\.\w+\.conf\.json5?", base):
        tauri_confs.append(rel)
        webview2_src.append(rel)
    wv = WV2_DEP.get(".csproj" if base.endswith(".csproj") else base)
    if wv and wv.search(text):
        webview2_src.append(rel)
    if "--disable-background-networking" in text and (rel in tauri_confs or ext == ".rs"):
        hardened = True

    rule = sdk_rule(rel)
    if rule:
        for mt in rule.finditer(text):
            if goi_fcm_duoc_phep(rel, mt, text):
                continue
            line = text.count("\n", 0, mt.start()) + 1
            viol.append(f"{rel}:{line}: SDK mạng bên thứ ba '{mt.group(1)}' (ADR-0008 2.2)")

    if ext in CODE_EXT and not TEST_NAME.search(base) and not GENERATED.search(base) and "/generated/" not in "/" + rel:
        rs_pending, rs_depth = False, 0  # khối #[cfg(test)] mod x { ... } nội tuyến của Rust: đếm ngoặc, bỏ qua
        for n, ln in enumerate(text.splitlines(), 1):
            if ext == ".rs":
                if rs_depth > 0:
                    rs_depth += ln.count("{") - ln.count("}")
                    continue
                if RUST_TEST_ATTR.match(ln):
                    rs_pending = True
                    continue
                if rs_pending and ln.strip() and not ln.lstrip().startswith(("#[", "//")):
                    rs_pending = False
                    if RUST_TEST_MOD.match(ln):
                        rs_depth = ln.count("{") - ln.count("}")
                        if rs_depth > 0:
                            continue
            if COMMENT_LINE.match(ln):  # liên kết tài liệu trong chú thích không phải lượt gọi mạng
                continue
            loi = loi_0037(rel, ln)
            if loi:
                viol.append(f"{rel}:{n}: {loi}")
                continue
            for mt in URL_RE.finditer(ln):
                if XMLNS_BEFORE.search(ln[:mt.start()]):
                    continue
                if NEUTRAL_URL.match(ln, mt.start()):
                    continue
                h = mt.group(1).strip(".")
                # Nội suy ngay sau phần máy chủ: so tiền tố với mọi máy chủ đơn vị đã khai (http://id.${D}).
                dong_dv = INTERP_RE.match(ln, mt.end()) and mt.group(1).endswith(".") and any(
                    a.startswith(mt.group(1).lower()) and la_don_vi(a) for a in allowed)
                if KHONG_MA_HOA.match(mt.group(0)) and (la_don_vi(h) or dong_dv or rel.startswith("admin/") and thuoc(h, admin_hosts)):
                    viol.append(f"{rel}:{n}: '{mt.group(0)}' không mã hoá tới máy chủ duyệt riêng - phải https/wss (ADR-0035 mục 2, ADR-0037 mục 3, ADR-0044 mục 3)")
                    continue
                if INTERP_RE.match(ln, mt.end()):
                    # https://sub.${DOMAIN}: phần trước nội suy chỉ là tiền tố, KHÔNG phải máy chủ (LES-20261204-2132-0ef3).
                    # Đạt khi có máy chủ đã khai bắt đầu bằng đúng tiền tố đó; còn lại báo - không nới cổng cho máy chủ động.
                    pre = mt.group(1).lower()
                    if kind != "hub-web" and pre.endswith(".") and any(a.startswith(pre) for a in allowed):  # hub-web: so đúng tên
                        continue
                    viol.append(f"{rel}:{n}: máy chủ động '{mt.group(1)}{ln[mt.end():mt.end() + 12]}...' không xác minh được - "
                                "viết hằng chuỗi đầy đủ của miền đã khai trong network-egress.json")
                    continue
                if rel.startswith("admin/") and (thuoc(h, may_qt) or thuoc(h, admin_hosts)):  # loi_0037 đã kiểm: sản phẩm khai signed_feed
                    continue
                if push_fcm and rel.startswith("server/") and h.lower() in FCM_HOSTS and not KHONG_MA_HOA.match(mt.group(0)):
                    continue
                if kind == "hub-web" and h.lower() in srv_hosts and KHONG_MA_HOA.match(mt.group(0)):
                    viol.append(f"{rel}:{n}: '{mt.group(0)}' không mã hoá - phải https/wss (ADR-0054)")
                    continue
                if not host_ok(h):
                    viol.append(f"{rel}:{n}: máy chủ '{h}' ngoài network-egress.json (E1-E5)")

    elif ext not in (".md", ".sigstore") and not TEST_NAME.search(base) and rel != os.path.relpath(mpath, root):
        for n, ln in enumerate(text.splitlines(), 1):  # .arb, .json, .yaml, .xml, _redirects, _headers, .env... và mã sinh tự động
            loi = loi_0037(rel, ln)
            if not loi and any(KHONG_MA_HOA.match(x.group(0)) and (thuoc(x.group(1), may_phat) or thuoc(x.group(1), may_qt) or thuoc(x.group(1), may_api))
                               for x in URL_RE.finditer(ln)):
                loi = "không mã hoá tới máy chủ phát/quản trị/API - phải https (ADR-0037, ADR-0044 mục 3)"
            if loi:
                viol.append(f"{rel}:{n}: {loi}")

    if "connect-src" in text and (ext in {".html", ".htm", ".astro", ".ts", ".js", ".mjs", ".toml", ".json"} or base == "_headers"):
        for mt in re.finditer(r"connect-src([^;\"'\n]*(?:'[^']*'[^;\"'\n]*)*)", text):
            line = text.count("\n", 0, mt.start()) + 1
            for tok in mt.group(1).split():
                t = tok.strip()
                if t.startswith("'") or t in ("data:", "blob:", "mediastream:", "filesystem:"):
                    continue  # từ khoá CSP / nguồn cục bộ
                if t not in CSP_BARE and not CSP_SRC.match(t):
                    continue  # không phải nguồn CSP (mã JS quanh chuỗi connect-src)
                if t in CSP_BARE:
                    viol.append(f"{rel}:{line}: CSP connect-src có nguồn trần '{t}'")
                    continue
                h = re.sub(r"(?i)^(?:https?|wss?)://", "", t).split("/")[0].split(":")[0].lstrip("*.")
                if KHONG_MA_HOA.match(t) and (la_don_vi(h) or rel.startswith("admin/") and thuoc(h, admin_hosts)):
                    viol.append(f"{rel}:{line}: CSP connect-src '{t}' không mã hoá tới máy chủ duyệt riêng - phải https/wss (ADR-0035 mục 2, ADR-0037 mục 3, ADR-0044 mục 3)")
                    continue
                if thuoc(h, may_api) and h in api_hosts:
                    viol.append(f"{rel}:{line}: CSP connect-src trỏ máy chủ API của tổ chức - chưa cho trang web nào gọi API (ADR-0044 mục 3)")
                    continue
                if api_hosts and "*." in t and any(d.endswith("." + h) for d in may_api):
                    viol.append(f"{rel}:{line}: CSP connect-src '{t}' phủ cả máy chủ API của tổ chức - liệt kê đúng máy chủ cần (ADR-0044 mục 3)")
                    continue
                if thuoc(h, may_qt) or rel.startswith("admin/") and thuoc(h, admin_hosts):  # máy chủ quản trị: loi_0037 đã báo theo dòng
                    continue
                if kind == "hub-web" and h.lower() in srv_hosts and ("*." in t or KHONG_MA_HOA.match(t)):
                    viol.append(f"{rel}:{line}: CSP connect-src '{t}' rộng hơn máy chủ đã duyệt - viết đúng tên, https/wss (ADR-0054)")
                    continue
                if h and not host_ok(h):
                    viol.append(f"{rel}:{line}: CSP connect-src '{t}' ngoài network-egress.json")

    if base == "AndroidManifest.xml" and "/debug/" not in "/" + rel and "/androidTest/" not in "/" + rel:
        has_app = re.search(r"<application\b", text)
        if has_app:
            if not re.search(r'android:allowBackup\s*=\s*"false"', text):
                viol.append(f"{rel}: <application> thiếu android:allowBackup=\"false\" (sao lưu đám mây HĐH, ADR-0008 2.2)")
        if re.search(r'android:usesCleartextTraffic\s*=\s*"true"', text):
            viol.append(f"{rel}: android:usesCleartextTraffic=\"true\"")
        if not local_network:
            for p in ("ACCESS_WIFI_STATE", "CHANGE_WIFI_MULTICAST_STATE", "NEARBY_WIFI_DEVICES"):
                if f"android.permission.{p}" in text:
                    viol.append(f"{rel}: quyền {p} mà network-egress.json không khai local_network (E4)")

if webview2_src and "webview2" not in os_declared:
    viol.append(f"{webview2_src[0]}: dùng WebView2 mà network-egress.json không khai os_components \"webview2\" (ADR-0008 2.7)")
if tauri_confs and not hardened:
    viol.append(f"{tauri_confs[0]}: Tauri thiếu cờ làm cứng WebView2 --disable-background-networking (additionalBrowserArgs, ADR-0008 2.7)")

if viol:
    for v in viol:
        print(f"  TRƯỢT {v}", file=sys.stderr)
    print(f"check-network-egress: {len(viol)} vi phạm (ADR-0008).", file=sys.stderr)
    sys.exit(1)
extra = f"; thành phần HĐH đã khai: {', '.join(sorted(os_declared))}" if os_declared else ""
if srv_hosts:
    extra += f"; {len(set(srv_hosts))} đích server_egress đã khai mục đích"
    print("LƯU Ý: đích lấy từ biến môi trường (DB, cache, lưu trữ) cổng không thấy trong mã - server_egress phải liệt kê cả chúng (XD-0026).")
if org_hosts:
    extra += f"; định danh đơn vị ADR-0035: {', '.join(sorted(set(org_hosts)))}"
    print("LƯU Ý: org_identity - cổng tĩnh không kiểm được PKCE, nơi cất token, quyền ở máy chủ: cần test của repo + rà độc lập (ADR-0035 mục 2).")
if feed_hosts:
    extra += f"; dữ liệu có chữ ký ADR-0037: {', '.join(sorted(set(feed_hosts)))}"
    print("LƯU Ý: signed_feed - cổng tĩnh không kiểm được app chỉ GET, không gửi định danh, chữ ký, chống bản cũ, Access, quyền ở máy chủ: cần test của repo + rà độc lập (ADR-0037 mục 2.4).")
if api_hosts:
    extra += f"; hệ thống tổ chức ADR-0044: {', '.join(sorted(set(api_hosts)))}{' + FCM đánh thức' if push_fcm else ''}"
    print("LƯU Ý: org_workspace - cổng tĩnh không kiểm được quyền ở máy chủ, cách ly tổ chức, nội dung tin đẩy, chặn văn bản mật: cần test của repo + rà độc lập (ADR-0044 mục 2).")
print(f"check-network-egress: ĐẠT - {m['product']} ({kind}) chỉ dùng đường mạng đã khai{extra}.")
PY
