#!/usr/bin/env python3
"""nang-ban-ke.py - nâng `latest` của kênh phát hành trên bản kê phiên bản tsumind.com (APP_INTEGRITY.md mục 2.1, 2.1.2, 2.1.3).

Dùng chung mọi repo có app-integrity.json (đồng bộ xuống .standards/scripts/, phiếu KN-0050; gốc: tsudisk raise-latest.mjs).
Chỉ thư viện chuẩn Python 3.9+.

  TSU_VERSIONS_TOKEN=... python3 -I .standards/scripts/nang-ban-ke.py --channel github|scoop|winget|tu-dong \\
    --version YY.M.DDNN|YY.M.DDNN-beta.N|tu-release [--pre] [--config app-integrity.json] [--retries 3] [--retry-delay 120] [--dry-run]
  python3 -I .standards/scripts/nang-ban-ke.py --kiem-da-noi --version <V> [--config app-integrity.json]
  python3 -I .standards/scripts/nang-ban-ke.py --kiem-sau --version <V> [--config app-integrity.json] [--retries 5] [--retry-delay 60]

--kiem-da-noi (HD-0211, APP_INTEGRITY.md 8.1 "cổng đã nối", chạy TRƯỚC khi ký/xuất bản, không cần token): TRƯỢT khi repo đã có Release
  chính thức mà bản kê công khai thiếu `latest` kênh `github` của sản phẩm, hay `latest` đó thấp hơn Release chính thức mới nhất (bản trước
  chưa từng nâng ⇒ cổng cập nhật chưa bao giờ hoạt động), hoặc không đọc được bản kê. Bản chính thức đầu tiên: LƯU Ý (job nang-latest +
  --kiem-sau bắt lỗi sau xuất bản). Kênh scoop/winget thiếu mục chỉ LƯU Ý (phụ thuộc duyệt bên ngoài).
--kiem-sau (HD-0211, mục 2.1.3 điểm 6, sau job nâng): bản kê công khai có `latest` kênh `github` >= V, thử lại khi CDN chưa kịp làm mới.
Bản thử (HD-0212, APP_INTEGRITY.md 2.1.4, máy chủ hỗ trợ từ 15/12/2026): `--version YY.M.DDNN-beta.N` (N 1-999, không số 0 đầu) nâng
  `latest_pre` CHỈ kênh `github` (kênh khác bị từ chối trước khi gọi máy chủ; `tu-dong` chỉ chạy github), Release phải đã xuất bản VÀ
  `prerelease=true`; thân chỉ có `latest_pre` + `url` (không kèm `latest`). `-rc.N` đúng VERSIONING.md nhưng máy chủ không nhận ⇒ bỏ qua, mã 0.
  `--version tu-release`: Release chính thức mới nhất; repo chỉ có pre-release (hoặc thêm `--pre`) ⇒ pre-release `-beta.N` mới nhất đã xuất bản.
  `--kiem-sau` với bản thử kiểm `latest_pre` >= V.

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
PRE_RE = re.compile(VERSION_RE.pattern + r"-beta\.([1-9][0-9]{0,2})")  # bản thử máy chủ nhận (HD-0212), luôn fullmatch
RC_RE = re.compile(VERSION_RE.pattern + r"-(?:rc|beta)\.[0-9]+")  # khuôn VERSIONING.md cho phép; ngoài PRE_RE ⇒ máy chủ không nhận, bỏ qua
PRE_CHANNEL = "github"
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


def cmp_pre(a, b):
    """So hai bản thử YY.M.DDNN-beta.N: theo phần chính thức rồi theo N (số nguyên, không theo chữ)."""
    (ba, na), (bb, nb) = a.split("-beta."), b.split("-beta.")
    c = cmp_version(ba, bb)
    return c if c else (int(na) > int(nb)) - (int(na) < int(nb))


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
    if st == 404:
        # 404 cũng là "không thấy repo" (repo riêng thiếu/sai token, gõ sai version_raise.repo, đổi tên) ⇒ chỉ coi là "chưa có Release
        # chính thức" (LO-0037) khi chính repo đọc được; còn lại là lỗi (đóng an toàn, rà độc lập PR #425).
        st2, _ = http_fn("GET", f"https://api.github.com/repos/{cfg['repo']}", _gh_headers(gh_token))
        if st2 == 200:
            return None
        raise Loi(f"GET releases/latest {cfg['repo']} -> 404 và GET repos/{cfg['repo']} -> {st2} - repo không đọc được (token/tên repo)")
    if st != 200:
        raise Loi(f"GET releases/latest {cfg['repo']} -> {st}")
    tag = _json(t).get("tag_name")
    v = tag[1:] if isinstance(tag, str) and tag.startswith("v") else ""
    if not VERSION_RE.fullmatch(v):
        raise Loi(f"Release mới nhất '{tag}' không phải bản chính thức vYY.M.DDNN")
    return v


def ban_ke_cong_khai(http_fn=http):
    """Bản kê công khai (dict) hoặc ném Loi - dùng cho cổng, nên KHÔNG nuốt lỗi như current_latest."""
    st, t = http_fn("GET", MANIFEST_URL, {"cache-control": "no-cache"})
    if st != 200:
        raise Loi(f"GET {MANIFEST_URL} -> {st}")
    d = _json(t)
    if not isinstance(d, dict) or not isinstance(d.get("products"), dict):
        raise Loi("bản kê công khai không đúng khuôn (thiếu products)")
    return d


def truong_tren_ban_ke(ban_ke, cfg, channel, field="latest"):
    """`latest` (khuôn chính thức) hoặc `latest_pre` (khuôn -beta.N) của kênh; None khi thiếu/sai khuôn. Kênh chỉ có `latest_pre`
    (sản phẩm chưa có bản chính thức) là hợp lệ: `latest` trả None, không phải lỗi khuôn (HD-0212)."""
    k = ((((ban_ke.get("products") or {}).get(cfg["product"]) or {}).get("channels") or {}).get(channel) or {})
    cur = k.get(field) if isinstance(k, dict) else None
    khuon = PRE_RE if field == "latest_pre" else VERSION_RE
    return cur if isinstance(cur, str) and khuon.fullmatch(cur) else None


def latest_tren_ban_ke(ban_ke, cfg, channel):
    return truong_tren_ban_ke(ban_ke, cfg, channel, "latest")


def kiem_da_noi(cfg, version, gh_token="", http_fn=http):
    """Cổng "đã nối" trước khi xuất bản (HD-0211). Trả (lỗi[], lưu ý[])."""
    loi, luu_y = [], []
    try:
        truoc = latest_release(cfg, gh_token, http_fn)
    except Loi as e:
        if "không phải bản chính thức" in str(e):
            luu_y.append(f"{e} - coi như chưa có bản chính thức theo khuôn vYY.M.DDNN")
            truoc = None
        else:
            loi.append(str(e))
            return loi, luu_y
    if truoc is None:
        luu_y.append("bản chính thức đầu tiên: chưa có gì để đối chiếu; sau khi xuất bản, job nang-latest + --kiem-sau phải đạt "
                     "(`dat-versions-env.sh --kiem` ĐẠT trước)")
        return loi, luu_y
    if truoc == version:
        luu_y.append(f"chạy lại cùng phiên bản v{version} (đã xuất bản) - không đối chiếu bản kê; --kiem-sau và rà 24 giờ kiểm bản này")
        return loi, luu_y
    try:
        bk = ban_ke_cong_khai(http_fn)
    except Loi as e:
        loi.append(f"{e} - không đọc được bản kê thì không xác nhận được cổng (đóng an toàn, chạy lại sau)")
        return loi, luu_y
    for c in [c for c in cfg["channels"] if c in RAISE_CHANNELS]:
        cur = latest_tren_ban_ke(bk, cfg, c)
        if c != "github":
            if cur is None:
                luu_y.append(f"kênh {c}: bản kê chưa có mục `{cfg['product']}` (chờ duyệt bucket/winget-pkgs rồi `Kenh phat hanh` tự nâng)")
            continue
        if cur is None:
            loi.append(f"bản kê công khai chưa có products.{cfg['product']}.channels.github.latest dù đã có Release v{truoc} - "
                       "cổng cập nhật CHƯA BAO GIỜ hoạt động; kiểm Environment `versions`, phiếu cấp kênh cho tsumind, lượt `Kenh phat hanh`")
        elif cmp_version(cur, truoc) < 0:
            loi.append(f"bản kê github đang ở {cur}, thấp hơn Release chính thức mới nhất v{truoc} - bản trước chưa được nâng")
    return loi, luu_y


def kiem_sau(cfg, version, http_fn=http, retries=5, retry_delay=60.0, log=lambda m: None, sleep=time.sleep):
    """Sau khi nâng (HD-0211): bản kê công khai có latest github >= version (bản thử: latest_pre). Ném Loi khi hết lượt."""
    pre = bool(PRE_RE.fullmatch(version))
    field, cmp = ("latest_pre", cmp_pre) if pre else ("latest", cmp_version)
    lan = 0
    while True:
        try:
            cur = truong_tren_ban_ke(ban_ke_cong_khai(http_fn), cfg, "github", field)
        except Loi as e:
            cur, ly_do = None, str(e)
        else:
            if cur and cmp(cur, version) >= 0:
                return f"bản kê công khai: github {field} = {cur} (>= {version})"
            ly_do = f"github {field} = {cur or 'chưa có'}"
        if lan >= retries:
            raise Loi(f"sau phát hành, bản kê công khai chưa thấy {version}: {ly_do}")
        lan += 1
        log(f"{ly_do} - thử lại sau {int(retry_delay)} giây ({lan}/{retries})")
        sleep(retry_delay)


def current_latest(cfg, channel, http_fn=http, field="latest"):
    """`latest`/`latest_pre` trên bản kê công khai, hoặc None khi chưa có/đọc lỗi (lỗi ⇒ vẫn gọi API, máy chủ là trọng tài)."""
    try:
        st, t = http_fn("GET", MANIFEST_URL, {})
        if st != 200:
            return None
        d = _json(t)
        return truong_tren_ban_ke(d, cfg, channel, field) if isinstance(d, dict) else None
    except Exception:
        return None


def latest_prerelease(cfg, gh_token="", http_fn=http):
    """Pre-release `-beta.N` mới nhất ĐÃ XUẤT BẢN (không nháp), hoặc None. So theo số bản, không theo thứ tự API trả về."""
    st, t = http_fn("GET", f"https://api.github.com/repos/{cfg['repo']}/releases?per_page=50", _gh_headers(gh_token))
    if st != 200:
        raise Loi(f"GET releases {cfg['repo']} -> {st}")
    try:
        ds = json.loads(t) if t else []
    except ValueError:
        ds = None
    if not isinstance(ds, list):
        raise Loi(f"GET releases {cfg['repo']}: kết quả không phải danh sách")
    best = None
    for r in ds:
        if not isinstance(r, dict) or r.get("draft") or r.get("prerelease") is not True:
            continue
        tag = r.get("tag_name")
        v = tag[1:] if isinstance(tag, str) and tag.startswith("v") else ""
        if PRE_RE.fullmatch(v) and (best is None or cmp_pre(v, best) > 0):
            best = v
    return best


# Mã máy đọc cho các lý do "bỏ qua" (LO-0031): đổi câu chữ hiển thị không được đổi hành vi.
MA_THIEU_RELEASE = "thieu-release"
MA_RELEASE_NHAP = "release-nhap"
MA_WINGET_CHUA_GOP = "winget-chua-gop"
MA_SCOOP_THIEU = "scoop-thieu-manifest"
MA_SCOOP_LECH = "scoop-lech-ban"
MA_KHONG_PHAI_THU = "release-khong-phai-thu"


def resolve_channel_url(cfg, channel, version, gh_token="", http_fn=http):
    """Trả {"url": ...} hoặc {"skip": lý do hiển thị, "ma": mã máy đọc (MA_*)}. Luồng điều khiển chỉ so "ma" (LO-0031)."""
    if channel == "github":
        pre = bool(PRE_RE.fullmatch(version))
        st, t = http_fn("GET", f"https://api.github.com/repos/{cfg['repo']}/releases/tags/v{version}", _gh_headers(gh_token))
        if st == 404:
            return {"skip": f"chưa có Release v{version} đã xuất bản", "ma": MA_THIEU_RELEASE}
        if st != 200:
            raise Loi(f"GET releases/tags/v{version} -> {st}")
        rel = _json(t)
        if rel.get("draft"):
            return {"skip": f"Release v{version} còn nháp", "ma": MA_RELEASE_NHAP}
        if pre and rel.get("prerelease") is not True:
            return {"skip": f"Release v{version} không đánh dấu pre-release (máy chủ đòi prerelease=true)", "ma": MA_KHONG_PHAI_THU}
        if not pre and rel.get("prerelease"):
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
    """POST nâng. Trả ("raised", None) | ("higher", current). Ném Loi khi thất bại (sau khi hết lượt thử lại).
    Bản thử (-beta.N) gửi `latest_pre` (KHÔNG kèm `latest` - máy chủ trả 400 ambiguous_version), chỉ kênh github."""
    pre = bool(PRE_RE.fullmatch(version or ""))
    if not pre and not VERSION_RE.fullmatch(version or ""):
        raise Loi(f"phiên bản sai khuôn YY.M.DDNN hoặc YY.M.DDNN-beta.N (N 1-999, không số 0 đầu): {version}")
    if channel not in RAISE_CHANNELS:
        raise Loi(f"kênh không hỗ trợ: {channel}")
    if pre and channel != PRE_CHANNEL:
        raise Loi(f"bản thử chỉ nâng kênh {PRE_CHANNEL} (máy chủ trả 400 pre_channel_unsupported cho {channel})")
    if not token:
        raise Loi("thiếu TSU_VERSIONS_TOKEN (Environment `versions`)")
    safe = assert_allowed_url(url)
    che = che_bang(token)
    ep = f"{ENDPOINT}/{urllib.parse.quote(cfg['product'])}/{channel}"
    body = json.dumps({("latest_pre" if pre else "latest"): version, "url": safe}).encode()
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
    pre = bool(PRE_RE.fullmatch(version))
    if pre and channel != PRE_CHANNEL:
        raise Loi(f"bản thử {version} chỉ nâng kênh {PRE_CHANNEL}, không gọi máy chủ cho {channel}")
    cur = current_latest(cfg, channel, http_fn, "latest_pre" if pre else "latest")
    if cur and (cmp_pre if pre else cmp_version)(cur, version) >= 0:
        return f"bỏ qua {channel}: bản kê {'latest_pre ' if pre else ''}đang ở {cur}"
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
    ten = "latest_pre " if pre else ""
    return f"đã nâng {channel} {ten}-> {version}" if st == "raised" else f"{channel}: bản kê {ten}đang ở {cur} (cao hơn {version})"


def _opt(argv, k, default=None):
    return argv[argv.index(f"--{k}") + 1] if f"--{k}" in argv and argv.index(f"--{k}") + 1 < len(argv) else default


def main_kiem(argv):
    """--kiem-da-noi / --kiem-sau: không cần TSU_VERSIONS_TOKEN."""
    che_a, che_b = che_bang(os.environ.get("GH_TOKEN", "")), che_bang(os.environ.get("GITHUB_TOKEN", ""))
    che = lambda m: che_b(che_a(m))
    say = lambda m: print(f"[nang-ban-ke] {che(m)}", flush=True)
    try:
        cfg = load_config(json.load(open(_opt(argv, "config", "app-integrity.json"), encoding="utf-8")), os.environ.get("GITHUB_REPOSITORY"))
        version = _opt(argv, "version")
        if not isinstance(version, str) or not re.fullmatch(VERSION_RE.pattern + r"(?:-[0-9A-Za-z.]+)?", version):
            raise Loi("--version phải là YY.M.DDNN hoặc YY.M.DDNN-<thử nghiệm>")
        if "--kiem-sau" in argv:
            if "-" in version and not PRE_RE.fullmatch(version):
                say(f"bỏ qua: {version} không phải khuôn -beta.N (máy chủ chỉ nhận -beta.N cho latest_pre)")
                return 0
            say(kiem_sau(cfg, version, retries=int(_opt(argv, "retries", "5")), retry_delay=float(_opt(argv, "retry-delay", "60")), log=say))
            return 0
        gh_token = token_sach("GH_TOKEN") or token_sach("GITHUB_TOKEN")
        loi, luu_y = kiem_da_noi(cfg, version.split("-")[0], gh_token)
        for m in luu_y:
            say(f"LƯU Ý {m}")
        for m in loi:
            print(f"[nang-ban-ke] TRƯỢT {che(m)}", file=sys.stderr)
        if loi:
            return 1
        say("ĐẠT cổng đã nối (APP_INTEGRITY.md 8.1)")
        return 0
    except (Loi, OSError, ValueError) as e:
        print(f"[nang-ban-ke] {che(e)}", file=sys.stderr)
        return 1


def main(argv):
    if "--kiem-da-noi" in argv or "--kiem-sau" in argv:
        return main_kiem(argv)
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
        chi_thu = "--pre" in argv
        if version == "tu-release":
            chinh_thuc = latest_release(cfg, gh_token)
            version = None if chi_thu else chinh_thuc
            if version is None:
                version = latest_prerelease(cfg, gh_token)
                if version is None:
                    say("bỏ qua: repo chưa có Release chính thức hay pre-release -beta.N đã xuất bản, không có gì để nâng")
                    return 0
                if chinh_thuc and cmp_version(version.split("-")[0], chinh_thuc) <= 0:
                    say(f"bỏ qua: pre-release mới nhất v{version} không mới hơn bản chính thức v{chinh_thuc} - không nâng latest_pre")
                    return 0
                say(f"chọn pre-release mới nhất đã xuất bản: v{version} (nâng latest_pre)")
        if isinstance(version, str) and RC_RE.fullmatch(version) and not PRE_RE.fullmatch(version):
            say(f"bỏ qua: {version} - máy chủ chỉ nhận latest_pre dạng -beta.N (N 1-999, không số 0 đầu), không có -rc.N (HD-0212)")
            return 0
        pre = bool(PRE_RE.fullmatch(version or ""))
        if not pre and not VERSION_RE.fullmatch(version or ""):
            raise Loi("--version phải là YY.M.DDNN (chính thức), YY.M.DDNN-beta.N (N 1-999, không số 0 đầu) hoặc tu-release")
        if chi_thu and not pre:
            raise Loi(f"--pre nhưng {version} không phải bản thử -beta.N")
        ch = _opt(argv, "channel")
        if ch == "tu-dong":
            channels = cfg["channels"]
            if pre:
                if PRE_CHANNEL not in channels:
                    raise Loi(f'bản thử chỉ nâng kênh {PRE_CHANNEL}, mà "channels" không có {PRE_CHANNEL}')
                for c in channels:
                    if c != PRE_CHANNEL:
                        say(f"bỏ qua {c}: bản thử chỉ nâng kênh {PRE_CHANNEL}")
                channels = [PRE_CHANNEL]
        elif ch in RAISE_CHANNELS:
            if pre and ch != PRE_CHANNEL:
                raise Loi(f"bản thử chỉ nâng kênh {PRE_CHANNEL} (máy chủ từ chối {ch}) - không gọi máy chủ")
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
    # Windows mặc định cp1252, `-I` bỏ qua PYTHONUTF8: tự đặt để in được tiếng Việt.
    for luong in (sys.stdout, sys.stderr):
        luong.reconfigure(encoding="utf-8", errors="replace")
    sys.exit(main(sys.argv[1:]))
