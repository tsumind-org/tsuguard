#!/usr/bin/env python3
"""nang-ban-ke.py - nâng `latest` của kênh phát hành trên bản kê phiên bản tsumind.com (APP_INTEGRITY.md mục 2.1, 2.1.2, 2.1.3).

Dùng chung mọi repo có app-integrity.json (đồng bộ xuống .standards/scripts/, phiếu KN-0050; gốc: tsudisk raise-latest.mjs).
Chỉ thư viện chuẩn Python 3.9+.

  TSU_VERSIONS_TOKEN=... python3 -I .standards/scripts/nang-ban-ke.py --channel github|scoop|winget|tu-dong \\
    --version YY.M.DDNN|tu-release [--config app-integrity.json] [--retries 3] [--retry-delay 120] [--dry-run]

Cấu hình đọc từ app-integrity.json: "product" (mã sản phẩm trên bản kê), "channels", và "version_raise":
  { "environment": "versions", "workflow": ".github/workflows/kenh-phat-hanh.yml",
    "repo": "tsumind-org/<repo>"          (tuỳ chọn, mặc định $GITHUB_REPOSITORY),
    "winget": "tsumind.<Ten>"             (bắt buộc khi channels có winget),
    "scoop": {"manifest": "<tên>", "asset": "<tệp có {version}>"}   (bắt buộc khi channels có scoop) }

Chốt chặn theo kênh (không nâng khi kênh chưa có bản để tải - người dùng bị khoá mà không có lối ra):
  github: Release v<V> đã xuất bản (không nháp/pre-release); url = releases/tag/v<V> (KHÔNG releases/latest: máy chủ đòi số bản).
  winget: chỉ khi manifests/<x>/<id>/<V> đã gộp vào microsoft/winget-pkgs.
  scoop : chỉ khi bucket/<manifest>.json ở tsumind-org/scoop-bucket có version = V và url = releases/download/v<V>/<asset>.
  kênh cửa hàng (play, msstore, ...): bỏ qua (mã 0) - pipeline của kênh đó tự xác nhận đã duyệt.
Kết quả: 2xx = đã nâng; bản kê công khai đã >= V = bỏ qua (2.1.2 điểm 3); 409 version_not_newer = bản kê đang CAO hơn (không lỗi);
409 download_unverified = thử lại; 3xx = lỗi, KHÔNG theo chuyển hướng (2.1.2 điểm 1). KHÔNG BAO GIỜ in token: mọi dòng qua `che`.
"""
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

ENDPOINT = "https://tsumind.com/api/versions/raise"
MANIFEST_URL = "https://tsumind.com/.well-known/tsudev/versions.json"
VERSION_RE = re.compile(r"[0-9]{2}\.(?:[1-9]|1[0-2])\.[0-3][0-9][0-9]{2}")  # luôn dùng fullmatch (`$` nhận cả "\n" cuối - LO-0030)
RAISE_CHANNELS = ("github", "winget", "scoop")
SCOOP_BUCKET = "tsumind-org/scoop-bucket"
WINGET_REPO = "microsoft/winget-pkgs"
UA = "tsumind-nang-ban-ke"

PRODUCT_RE = re.compile(r"^[a-z0-9][a-z0-9-]{0,62}$")
REPO_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9-]{0,38}/[A-Za-z0-9._-]{1,100}$")
WINGET_ID_RE = re.compile(r"^[A-Za-z0-9]+(\.[A-Za-z0-9]+)+$")
SCOOP_NAME_RE = re.compile(r"^[a-z0-9][a-z0-9._-]{0,62}$")
ASSET_RE = re.compile(r"^[A-Za-z0-9._-]*\{version\}[A-Za-z0-9._-]*$")


class Loi(Exception):
    pass


def load_config(raw, env_repo):
    """Kiểm khuôn cấu hình; trả dict chỉ gồm trường đã kiểm. Ném Loi khi sai."""
    if not isinstance(raw, dict):
        raise Loi("app-integrity.json phải là object")
    product = raw.get("product")
    if not isinstance(product, str) or not PRODUCT_RE.match(product):
        raise Loi('"product" sai khuôn [a-z0-9-]')
    channels = [c for c in raw.get("channels") or [] if isinstance(c, str)] if isinstance(raw.get("channels"), list) else []
    vr = raw.get("version_raise")
    if not isinstance(vr, dict):
        raise Loi('thiếu "version_raise" (APP_INTEGRITY.md mục 2.1.3)')
    if isinstance(vr.get("na"), str):
        raise Loi(f'"version_raise" khai na ({vr["na"]}) - repo này không nâng bản kê bằng CI')
    repo = vr.get("repo", env_repo)
    if not isinstance(repo, str) or not REPO_RE.match(repo):
        raise Loi('thiếu repo: khai "version_raise.repo" hoặc đặt GITHUB_REPOSITORY')
    cfg = {"product": product, "channels": channels, "repo": repo}
    if "winget" in channels:
        if not isinstance(vr.get("winget"), str) or not WINGET_ID_RE.match(vr["winget"]):
            raise Loi('"version_raise.winget" sai khuôn (vd. tsumind.TsuDisk)')
        cfg["winget"] = vr["winget"]
    if "scoop" in channels:
        s = vr.get("scoop")
        if not isinstance(s, dict) or not isinstance(s.get("manifest"), str) or not SCOOP_NAME_RE.match(s["manifest"]):
            raise Loi('"version_raise.scoop.manifest" sai khuôn')
        if not isinstance(s.get("asset"), str) or not ASSET_RE.match(s["asset"]):
            raise Loi('"version_raise.scoop.asset" phải chứa {version}')
        cfg["scoop"] = {"manifest": s["manifest"], "asset": s["asset"]}
    return cfg


def cmp_version(a, b):
    pa, pb = [int(x) for x in a.split(".")], [int(x) for x in b.split(".")]
    return (pa > pb) - (pa < pb)


def assert_allowed_url(url):
    """URL gửi máy chủ chỉ là https://github.com/... và chứa số bản (không releases/latest)."""
    try:
        u = urllib.parse.urlsplit(url)
        port = u.port
    except ValueError:
        raise Loi("url không hợp lệ")
    if u.scheme != "https" or u.hostname != "github.com" or u.username or u.password or port:
        raise Loi(f"url ngoài github.com: {u.scheme}://{u.netloc}")
    if re.search(r"/releases/latest(/|$)", u.path):
        raise Loi("url `releases/latest` bị máy chủ từ chối - dùng releases/tag/v<V>")
    return url


def winget_dir(wid):
    if not WINGET_ID_RE.match(wid or ""):
        raise Loi("mã winget sai khuôn")
    return f"manifests/{wid[0].lower()}/{'/'.join(wid.split('.'))}"


def github_release_url(cfg, v):
    return f"https://github.com/{cfg['repo']}/releases/tag/v{v}"


def scoop_download_url(manifest, cfg, v):
    """URL tải trong manifest Scoop (bỏ `#/tên`), hoặc None nếu manifest không khớp bản/tệp."""
    if not isinstance(manifest, dict) or manifest.get("version") != v:
        return None
    arch = ((manifest.get("architecture") or {}).get("64bit") or {}).get("url") or manifest.get("url")
    urls = arch if isinstance(arch, list) else [arch]
    want = f"https://github.com/{cfg['repo']}/releases/download/v{v}/{cfg['scoop']['asset'].replace('{version}', v)}"
    for u in urls:
        if isinstance(u, str) and u.split("#")[0] == want:
            return want
    return None


def che_bang(secret):
    """Che cả dạng đã thoát (repr, JSON) - lỗi thư viện có thể in `b'...\\n'` thay chuỗi gốc (LO-0030)."""
    if not secret or len(secret) < 8:
        return str
    dang = sorted({secret, repr(secret)[1:-1], json.dumps(secret)[1:-1], repr(secret.encode())[2:-1]}, key=len, reverse=True)

    def che(s):
        s = str(s)
        for d in dang:
            s = s.replace(d, "***")
        return s
    return che


def token_sach(ten):
    """Đọc token từ biến môi trường: bỏ khoảng trắng hai đầu (`gh secret set` từ tệp hay kèm xuống dòng); còn ký tự ngoài ASCII in được
    thì từ chối mà KHÔNG in giá trị (LO-0030)."""
    v = os.environ.get(ten, "").strip()
    if v and not re.fullmatch(r"[\x21-\x7e]+", v):
        raise Loi(f"{ten} có ký tự không in được (dài {len(v)}) - đặt lại secret, không in giá trị")
    return v


class _KhongChuyenHuong(urllib.request.HTTPRedirectHandler):
    # 2.1.2 điểm 1: urllib chép header tự đặt sang Location ⇒ không bao giờ theo chuyển hướng.
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


_OPENER = urllib.request.build_opener(_KhongChuyenHuong)


def http(method, url, headers=None, body=None, timeout=30):
    """Trả (status, text). 3xx trả nguyên mã (không theo). Lỗi mạng ném Loi."""
    req = urllib.request.Request(url, data=body, method=method, headers={"user-agent": UA, **(headers or {})})
    try:
        with _OPENER.open(req, timeout=timeout) as r:
            return r.status, r.read(1_000_000).decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        try:
            t = e.read(1_000_000).decode("utf-8", "replace")
        except Exception:
            t = ""
        return e.code, t
    except (urllib.error.URLError, OSError) as e:
        raise Loi(f"{method} {url} lỗi mạng: {e}")


def _gh_headers(gh_token, accept="application/vnd.github+json"):
    h = {"accept": accept}
    if gh_token:
        h["authorization"] = f"Bearer {gh_token}"
    return h


def _json(text):
    try:
        return json.loads(text) if text else {}
    except ValueError:
        return {}


def latest_release(cfg, gh_token="", http_fn=http):
    st, t = http_fn("GET", f"https://api.github.com/repos/{cfg['repo']}/releases/latest", _gh_headers(gh_token))
    if st != 200:
        raise Loi(f"GET releases/latest {cfg['repo']} -> {st}")
    tag = _json(t).get("tag_name")
    v = tag[1:] if isinstance(tag, str) and tag.startswith("v") else ""
    if not VERSION_RE.fullmatch(v):
        raise Loi(f"Release mới nhất '{tag}' không phải bản chính thức vYY.M.DDNN")
    return v


def current_latest(cfg, channel, http_fn=http):
    """`latest` trên bản kê công khai, hoặc None khi chưa có/đọc lỗi (lỗi ⇒ vẫn gọi API, máy chủ là trọng tài)."""
    try:
        st, t = http_fn("GET", MANIFEST_URL, {})
        if st != 200:
            return None
        cur = ((((_json(t).get("products") or {}).get(cfg["product"]) or {}).get("channels") or {}).get(channel) or {}).get("latest")
        return cur if isinstance(cur, str) and VERSION_RE.fullmatch(cur) else None
    except Exception:
        return None


# Mã máy đọc cho các lý do "bỏ qua" (LO-0031): đổi câu chữ hiển thị không được đổi hành vi.
MA_THIEU_RELEASE = "thieu-release"
MA_RELEASE_NHAP = "release-nhap"
MA_WINGET_CHUA_GOP = "winget-chua-gop"
MA_SCOOP_THIEU = "scoop-thieu-manifest"
MA_SCOOP_LECH = "scoop-lech-ban"


def resolve_channel_url(cfg, channel, version, gh_token="", http_fn=http):
    """Trả {"url": ...} hoặc {"skip": lý do hiển thị, "ma": mã máy đọc (MA_*)}. Luồng điều khiển chỉ so "ma" (LO-0031)."""
    if channel == "github":
        st, t = http_fn("GET", f"https://api.github.com/repos/{cfg['repo']}/releases/tags/v{version}", _gh_headers(gh_token))
        if st == 404:
            return {"skip": f"chưa có Release v{version} đã xuất bản", "ma": MA_THIEU_RELEASE}
        if st != 200:
            raise Loi(f"GET releases/tags/v{version} -> {st}")
        rel = _json(t)
        if rel.get("draft") or rel.get("prerelease"):
            return {"skip": f"Release v{version} còn nháp/pre-release", "ma": MA_RELEASE_NHAP}
        return {"url": github_release_url(cfg, version)}
    if channel == "winget":
        path = f"{winget_dir(cfg['winget'])}/{version}"
        st, _ = http_fn("GET", f"https://api.github.com/repos/{WINGET_REPO}/contents/{path}", _gh_headers(gh_token))
        if st == 404:
            return {"skip": f"winget-pkgs chưa có {path} (PR chưa gộp)", "ma": MA_WINGET_CHUA_GOP}
        if st != 200:
            raise Loi(f"GET winget-pkgs {path} -> {st}")
        return {"url": f"https://github.com/{WINGET_REPO}/tree/master/{path}"}
    if channel == "scoop":
        f = f"bucket/{cfg['scoop']['manifest']}.json"
        st, t = http_fn("GET", f"https://api.github.com/repos/{SCOOP_BUCKET}/contents/{f}", _gh_headers(gh_token, "application/vnd.github.raw+json"))
        if st == 404:
            return {"skip": f"{SCOOP_BUCKET} chưa có {f}", "ma": MA_SCOOP_THIEU}
        if st != 200:
            raise Loi(f"GET {SCOOP_BUCKET} {f} -> {st}")
        m = _json(t)
        url = scoop_download_url(m, cfg, version)
        if not url:
            return {"skip": f"bucket Scoop đang ở {m.get('version', '?')} hoặc url khác tệp mong đợi, chưa phải {version}", "ma": MA_SCOOP_LECH}
        return {"url": url}
    raise Loi(f"kênh không hỗ trợ: {channel}")


def raise_latest(cfg, channel, version, url, token, http_fn=http, retries=3, retry_delay=120.0, log=lambda m: None, sleep=time.sleep):
    """POST nâng. Trả ("raised", None) | ("higher", current). Ném Loi khi thất bại (sau khi hết lượt thử lại)."""
    if not VERSION_RE.fullmatch(version):
        raise Loi(f"phiên bản sai khuôn YY.M.DDNN: {version}")
    if channel not in RAISE_CHANNELS:
        raise Loi(f"kênh không hỗ trợ: {channel}")
    if not token:
        raise Loi("thiếu TSU_VERSIONS_TOKEN (Environment `versions`)")
    safe = assert_allowed_url(url)
    che = che_bang(token)
    ep = f"{ENDPOINT}/{urllib.parse.quote(cfg['product'])}/{channel}"
    body = json.dumps({"latest": version, "url": safe}).encode()
    attempt = 0
    while True:
        try:
            st, t = http_fn("POST", ep, {"x-versions-token": token, "content-type": "application/json"}, body)
        except Loi as e:
            raise Loi(che(str(e)))
        if 300 <= st < 400:
            raise Loi(f"POST {ep} -> {st} chuyển hướng (không theo)")
        if 200 <= st < 300:
            return "raised", None
        b = _json(t)
        if st == 409 and b.get("error") == "version_not_newer":
            return "higher", str(b.get("current", "?"))
        msg = che(f"POST {ep} -> {st} {t[:300]}")
        if st == 409 and b.get("error") == "download_unverified" and attempt < retries:
            attempt += 1
            log(f"{msg} - thử lại sau {int(retry_delay)} giây ({attempt}/{retries})")
            sleep(retry_delay)
            continue
        raise Loi(msg)


def run_channel(cfg, channel, version, token, gh_token="", http_fn=http, dry=False, retries=3, retry_delay=120.0, log=lambda m: None, sleep=time.sleep,
                bat_buoc_release=False):
    """Một kênh trọn vẹn: bỏ qua khi đủ, kiểm chốt chặn, nâng. Trả dòng kết quả."""
    if channel not in RAISE_CHANNELS:
        return f"bỏ qua {channel}: kênh cửa hàng/không hỗ trợ - pipeline của kênh tự xác nhận đã duyệt"
    if channel not in cfg["channels"]:
        raise Loi(f'kênh {channel} không có trong "channels" của app-integrity.json')
    cur = current_latest(cfg, channel, http_fn)
    if cur and cmp_version(cur, version) >= 0:
        return f"bỏ qua {channel}: bản kê đang ở {cur}"
    res = resolve_channel_url(cfg, channel, version, gh_token, http_fn)
    lan = 0
    while bat_buoc_release and res.get("ma") == MA_THIEU_RELEASE and lan < 2:
        lan += 1  # API có thể tạm trả 404 ngay sau sự kiện `release: published` (độ trễ nhất quán)
        log(f"{res['skip']} - thử lại sau {int(retry_delay)} giây ({lan}/2)")
        sleep(retry_delay)
        res = resolve_channel_url(cfg, channel, version, gh_token, http_fn)
    if bat_buoc_release and res.get("ma") == MA_THIEU_RELEASE:
        raise Loi(f"{res['skip']} - kiểm lại số bản")
    if "skip" in res:
        return f"bỏ qua {channel}: {res['skip']}"
    if dry:
        return f"dry-run {channel} {version} url={res['url']} - không gọi máy chủ"
    st, cur = raise_latest(cfg, channel, version, res["url"], token, http_fn, retries, retry_delay, log, sleep)
    return f"đã nâng {channel} -> {version}" if st == "raised" else f"{channel}: bản kê đang ở {cur} (cao hơn {version})"


def _opt(argv, k, default=None):
    return argv[argv.index(f"--{k}") + 1] if f"--{k}" in argv and argv.index(f"--{k}") + 1 < len(argv) else default


def main(argv):
    che = che_bang(os.environ.get("TSU_VERSIONS_TOKEN", ""))
    try:
        token = token_sach("TSU_VERSIONS_TOKEN")
    except Loi as e:
        print(f"[nang-ban-ke] {che(e)}", file=sys.stderr)
        return 1
    che_v = che_bang(token)
    che_g = che_bang(os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN") or "")
    che = lambda m: che_g(che_v(m))
    say = lambda m: print(f"[nang-ban-ke] {che(m)}", flush=True)
    loi = 0
    try:
        cfg = load_config(json.load(open(_opt(argv, "config", "app-integrity.json"), encoding="utf-8")), os.environ.get("GITHUB_REPOSITORY"))
        gh_token = token_sach("GH_TOKEN") or token_sach("GITHUB_TOKEN")
        version = _opt(argv, "version")
        tu_chon = version not in (None, "tu-release")  # số bản gõ tay: thiếu Release là lỗi, không phải "bỏ qua"
        if version == "tu-release":
            version = latest_release(cfg, gh_token)
        if isinstance(version, str) and "-" in version:
            say(f"bỏ qua: {version} là bản thử (pre-release), không nâng bản kê")
            return 0
        if not VERSION_RE.fullmatch(version or ""):
            raise Loi("--version phải là YY.M.DDNN (bản chính thức) hoặc tu-release")
        ch = _opt(argv, "channel")
        if ch == "tu-dong":
            channels = cfg["channels"]
        elif ch in RAISE_CHANNELS:
            channels = [ch]
        else:
            raise Loi(f"--channel phải là một trong: {', '.join(RAISE_CHANNELS)}, tu-dong")
        retries, delay = int(_opt(argv, "retries", "3")), float(_opt(argv, "retry-delay", "120"))
        for c in channels:
            try:
                say(run_channel(cfg, c, version, token, gh_token, dry="--dry-run" in argv, retries=retries, retry_delay=delay, log=say,
                                bat_buoc_release=tu_chon))
            except Loi as e:
                loi += 1
                print(f"[nang-ban-ke] {c}: {che(e)}", file=sys.stderr)
    except (Loi, OSError, ValueError) as e:
        loi += 1
        print(f"[nang-ban-ke] {che(e)}", file=sys.stderr)
    return 1 if loi else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
