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
# Mã thoát: 0 đạt, 1 có vi phạm, 2 tệp khai sai/thiếu (fail-closed).
# Giới hạn: không bắt được URL ghép chuỗi hay mã nhị phân - bổ sung bằng test chế độ máy bay + đo proxy (ADR-0008).
set -euo pipefail

ROOT=""
MANIFEST="network-egress.json"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --root) ROOT="$2"; shift 2 ;;
    --manifest) MANIFEST="$2"; shift 2 ;;
    -h|--help) sed -n '2,19p' "$0"; exit 0 ;;
    *) echo "Tham số không hiểu: $1" >&2; exit 2 ;;
  esac
done
[[ -n "$ROOT" ]] || ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
command -v python3 >/dev/null 2>&1 || { echo "LỖI: cần python3" >&2; exit 2; }

STD_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exec python3 -I - "$ROOT" "$MANIFEST" "$STD_DIR" <<'PY'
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

update_hosts = host_list("update_hosts")
browser_hosts = host_list("allow_open_in_browser")
kind = m.get("kind", "app")  # "library": thư viện/crate/gói dùng chung - không updater, không bản kê (LO2 03/12/2026)
if kind not in ("app", "library", "event-web"):
    die('"kind" phải là "app" (mặc định), "library" hoặc "event-web"')
if kind == "event-web":
    # Chỉ sản phẩm chủ dự án đã duyệt vào loại web sự kiện (bảng mục 4 ADR-0028 của bộ quy ước, phiếu XD-0026) mới được khai đích máy
    # chủ. Bảng đọc từ bộ quy ước cạnh cổng (.standards/ ở repo con - sync --check bắt sửa trộm), không từ tài liệu của repo.
    adrs = glob.glob(os.path.join(std_dir, "docs", "adr", "0028-*.md"))
    if len(adrs) != 1:
        die("không tìm thấy ADR-0028 của bộ quy ước cạnh cổng - không xác nhận được loại event-web")
    with open(adrs[0], encoding="utf-8") as f:
        sec = re.search(r"^## 4\..*?(?=^## )", f.read(), re.S | re.M)
    duyet = set(re.findall(r"^\|[^|\n]*\|\s*`([^`]+)`\s*\|", sec.group(0), re.M)) if sec else set()
    if m["product"] not in duyet:
        die(f'"product" {m["product"]!r} chưa có trong bảng mục 4 ADR-0028 (chủ dự án duyệt) - không được khai "kind": "event-web"')
    adr = m.get("adr")
    root_real = os.path.realpath(root)
    real = os.path.realpath(os.path.join(root, adr)) if isinstance(adr, str) and adr and not os.path.isabs(adr) else ""
    if not real or os.path.commonpath([real, root_real]) != root_real or not os.path.isfile(real):
        die('"kind": "event-web" cần "adr" trỏ tệp có thật trong repo (ADR/ARCHITECTURE nhắc ADR-0028)')
    if os.path.commonpath([real, os.path.join(root_real, ".standards")]) == os.path.join(root_real, ".standards"):
        die('"adr" phải là tài liệu riêng của repo (vd. docs/ARCHITECTURE.md), không phải bản sao bộ quy ước .standards/')
    with open(real, encoding="utf-8", errors="replace") as f:
        if not re.search(r"\bADR-0028\b", f.read()):
            die(f'"adr" ({adr}) phải nhắc ADR-0028 (loại web sự kiện riêng tư có máy chủ)')
server_egress = m.get("server_egress", [])
if not isinstance(server_egress, list):
    die('"server_egress" phải là danh sách')
if server_egress and kind != "event-web":
    die('"server_egress" chỉ hợp lệ với "kind": "event-web" (ADR-0028)')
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
    srv_hosts += hs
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
allowed = set(update_hosts + browser_hosts + exc_hosts + srv_hosts)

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
    return any(h == a or h.endswith("." + a) for a in allowed)

SKIP_DIRS = {".git", "node_modules", "vendor", "build", "dist", "target", ".dart_tool", ".gradle", "Pods", ".standards",
             "third_party", "docs", "logs", ".github", "test", "tests", "__tests__", "testdata", "fixtures", "bin", "obj",
             ".next", ".astro", ".svelte-kit", "coverage", ".venv", "venv"}
CODE_EXT = {".dart", ".kt", ".kts", ".java", ".swift", ".m", ".rs", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".vue",
            ".svelte", ".astro", ".cs", ".xaml", ".py", ".go", ".c", ".cc", ".cpp", ".h", ".hpp", ".html", ".htm"}
GENERATED = re.compile(r"(\.g\.dart|\.freezed\.dart|\.pb\.\w+|frb_generated[^/]*|\.generated\.\w+|\.min\.js)$")
COMMENT_LINE = re.compile(r"^\s*(//|#|\*|/\*|<!--|--|;|')")
XMLNS_BEFORE = re.compile(r"(xmlns(:[\w.-]+)?|[Nn]amespace\w*|_NS|NS_\w*)\s*[=:(,]\s*[\"'@]?$")
TEST_NAME = re.compile(r"(_test\.|\.test\.|\.spec\.|_spec\.|Tests?\.cs$|Test\.kt$|Test\.java$|^tests\.rs$)")
RUST_TEST_ATTR = re.compile(r"^\s*#\[cfg\(test\)\]\s*$")
RUST_TEST_MOD = re.compile(r"^\s*(pub(\([\w:]+\))?\s+)?mod\s+\w+\s*\{")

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
URL_RE = re.compile(r"\b(?:https?|wss?)://(?:[\w.~%!$&()*+,;=:{}-]*@)?(\[[0-9a-fA-F:]+\]|[A-Za-z0-9._-]+)")
INTERP_RE = re.compile(r"\$\{|\{\{?|\$\(|#\{|\$[A-Za-z_]|%[sd]|\{[A-Za-z_]")  # nội suy chuỗi ngay sau phần máy chủ
SDK_RE = {
    "package.json": re.compile(r'"(firebase|@firebase/[^"]+|@sentry/[^"]+|@amplitude/[^"]+|amplitude-js|mixpanel[^"]*|@supabase/[^"]+|'
                               r'posthog[^"]*|@segment/[^"]+|react-ga[^"]*|@vercel/analytics|onesignal[^"]*|appcenter[^"]*|'
                               r'@datadog/[^"]+|logrocket|@bugsnag/[^"]+|bugsnag[^"]*|newrelic|@google-analytics/[^"]+)"\s*:'),
    "pubspec.yaml": re.compile(r"^\s*(firebase_[a-z_]+|sentry[a-z_]*|supabase[a-z_]*|amplitude[a-z_]*|mixpanel[a-z_]*|onesignal[a-z_]*|"
                               r"posthog[a-z_]*|appcenter[a-z_]*|google_mobile_ads|datadog[a-z_]*|bugsnag[a-z_]*)\s*:", re.M),
    "Cargo.toml": re.compile(r"^\s*(sentry[a-z_-]*|posthog[a-z_-]*|opentelemetry-otlp|datadog[a-z_-]*)\s*=", re.M),
    ".csproj": re.compile(r'Include="(Sentry[^"]*|Microsoft\.AppCenter[^"]*|Microsoft\.ApplicationInsights[^"]*|Firebase[^"]*|'
                          r'Mixpanel[^"]*|Segment[^"]*|Bugsnag[^"]*)"'),
    ".gradle": re.compile(r"(com\.google\.firebase|io\.sentry|com\.amplitude|com\.mixpanel|com\.onesignal|com\.microsoft\.appcenter|"
                          r"play-services-ads|com\.bugsnag|com\.datadoghq|com\.google\.gms\.google-services)"),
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
CSP_SRC = re.compile(r"^(?:(?:https?|wss?)://)?(\*\.)?[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+(:\d+|:\*)?(/\S*)?$")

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
            for mt in URL_RE.finditer(ln):
                if XMLNS_BEFORE.search(ln[:mt.start()]):
                    continue
                if NEUTRAL_URL.match(ln, mt.start()):
                    continue
                h = mt.group(1).strip(".")
                if INTERP_RE.match(ln, mt.end()):
                    # https://sub.${DOMAIN}: phần trước nội suy chỉ là tiền tố, KHÔNG phải máy chủ (LES-20261204-2132-0ef3).
                    # Đạt khi có máy chủ đã khai bắt đầu bằng đúng tiền tố đó; còn lại báo - không nới cổng cho máy chủ động.
                    pre = mt.group(1).lower()
                    if pre.endswith(".") and any(a.startswith(pre) for a in allowed):
                        continue
                    viol.append(f"{rel}:{n}: máy chủ động '{mt.group(1)}{ln[mt.end():mt.end() + 12]}...' không xác minh được - "
                                "viết hằng chuỗi đầy đủ của miền đã khai trong network-egress.json")
                    continue
                if not host_ok(h):
                    viol.append(f"{rel}:{n}: máy chủ '{h}' ngoài network-egress.json (E1-E5)")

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
                h = re.sub(r"^(?:https?|wss?)://", "", t).split("/")[0].split(":")[0].lstrip("*.")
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
print(f"check-network-egress: ĐẠT - {m['product']} ({kind}) chỉ dùng đường mạng đã khai{extra}.")
PY
