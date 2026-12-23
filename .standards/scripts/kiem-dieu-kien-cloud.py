#!/usr/bin/env python3
"""Kiểm một repo có đủ điều kiện gắn phiên Claude Code cloud không (ADR-0034 mục 3.2).

Chỉ đọc: gọi `gh api` (REST, GET) bằng GH_TOKEN của môi trường, không ghi gì lên GitHub, không in giá trị bí mật
(chỉ in tên secret khi cần chỉ chỗ).

Dùng:
    GH_TOKEN=$(gh auth token --user tsumind-dev) python3 scripts/kiem-dieu-kien-cloud.py <owner>/<repo> [--json]

Mã thoát: 0 không mục nào TRƯỢT (mục CẦN XEM vẫn phải đọc tay trước khi cài App), 1 có mục TRƯỢT, 2 lỗi gọi API.
Mục không đo trọn được bằng API (chính sách tin cậy OIDC ở nhà cung cấp, bản xem trước Pages/Vercel/Render) in CẦN XEM.
"""
from __future__ import annotations

import base64
import json
import re
import subprocess
import sys
from dataclasses import dataclass, field
from typing import Callable, Optional

DAT, TRUOT, CAN_XEM = "ĐẠT", "TRƯỢT", "CẦN XEM"

# Chỉ các đường này được trả None khi 404: không có trang, không có tệp, không có branch protection cổ điển, chưa bật
# immutable releases (U1 vẫn TRƯỢT). Mọi 404 khác (secret, Environment, quyền Actions, runner...) thường là token thiếu
# quyền ⇒ lỗi, không được hiểu là "không có".
CHO_404 = re.compile(r"/(pages|protection|immutable-releases)$|/contents/")

# Tệp trong Release mà trình cập nhật của app đã cài đọc.
TEP_UPDATER = re.compile(r"(latest\.json|\.sig$|version.*\.(xml|json|info)$)")


class LoiApi(Exception):
    pass


def lay_gh(duong_dan: str):
    """Gọi `gh api` (GET). Đường có `per_page=` thì lấy mọi trang. Trả JSON; None chỉ khi 404 ở đường cho phép."""
    phan_trang = "per_page=" in duong_dan
    lenh = ["gh", "api", "-H", "Accept: application/vnd.github+json", duong_dan]
    if phan_trang:
        lenh[2:2] = ["--paginate", "--slurp"]
    kq = subprocess.run(lenh, capture_output=True, text=True)
    if kq.returncode != 0:
        if ("HTTP 404" in kq.stderr or "Not Found" in kq.stderr) and CHO_404.search(duong_dan.split("?")[0]):
            return None
        raise LoiApi(f"{duong_dan}: {kq.stderr.strip()[:200]}")
    if not kq.stdout.strip():
        return None
    d = json.loads(kq.stdout)
    if not phan_trang:
        return d
    if all(isinstance(t, list) for t in d):
        return [x for t in d for x in t]
    gop: dict = {}
    for t in d:
        for k, v in t.items():
            if isinstance(v, list):
                gop.setdefault(k, []).extend(v)
            else:
                gop.setdefault(k, v)
    return gop


@dataclass
class KetQua:
    ma: str
    ten: str
    muc: str
    chi_tiet: list[str] = field(default_factory=list)


def _mau_regex(mau: str) -> re.Pattern:
    """Cú pháp fnmatch của GitHub ruleset: `*` không qua `/`, `**` qua mọi thứ, `?` một ký tự khác `/`."""
    out, i = [], 0
    while i < len(mau):
        if mau.startswith("**", i):
            out.append(".*")
            i += 2
        elif mau[i] == "*":
            out.append("[^/]*")
            i += 1
        elif mau[i] == "?":
            out.append("[^/]")
            i += 1
        elif mau[i] == "[" and "]" in mau[i + 2:]:
            # Lớp ký tự kiểu `[0-9]`, `[!a]`/`[^a]` (phủ định); `]` ngay sau `[` là ký tự thường.
            j = mau.index("]", i + 2)
            trong = mau[i + 1:j]
            phu_dinh = trong[:1] in ("!", "^")
            if phu_dinh:
                trong = trong[1:]
            noi = "".join("\\" + c if c in "\\]^" else c for c in trong)
            out.append(f"[{'^/' if phu_dinh else ''}{noi}]")
            i = j + 1
        else:
            out.append(re.escape(mau[i]))
            i += 1
    return re.compile("".join(out) + r"\Z")


def _ref_khop(mau: str, ref: str, mac_dinh: str) -> bool:
    if mau == "~ALL":
        return True
    if mau == "~DEFAULT_BRANCH":
        return ref == f"refs/heads/{mac_dinh}"
    return bool(_mau_regex(mau).match(ref))


def _ruleset_ap(rs: dict, ref: str, mac_dinh: str) -> bool:
    dk = (rs.get("conditions") or {}).get("ref_name") or {}
    inc = dk.get("include") or []
    exc = dk.get("exclude") or []
    return any(_ref_khop(m, ref, mac_dinh) for m in inc) and not any(_ref_khop(m, ref, mac_dinh) for m in exc)


def _luat(rs: dict) -> dict:
    return {r.get("type"): (r.get("parameters") or {}) for r in rs.get("rules") or []}


def _loi_ruleset_nhanh(rs: dict) -> list[str]:
    """Lỗi của MỘT ruleset nhánh so với ADR-0011 mục 2.1 (trừ check bắt buộc, xét riêng)."""
    loi = []
    luat = _luat(rs)
    if not {"deletion", "non_fast_forward"} <= luat.keys() or "pull_request" not in luat:
        loi.append("thiếu `deletion`/`non_fast_forward`/`pull_request`")
    else:
        pr = luat["pull_request"]
        if int(pr.get("required_approving_review_count", 0)) < 1:
            loi.append("`required_approving_review_count` < 1")
        for k in ("dismiss_stale_reviews_on_push", "require_last_push_approval", "required_review_thread_resolution"):
            if not pr.get(k):
                loi.append(f"`{k}` chưa bật")
    return loi


def _loi_bypass(rs: dict) -> Optional[str]:
    if "bypass_actors" not in rs:
        return f"ruleset `{rs.get('name')}`: không đọc được `bypass_actors` (token thiếu quyền quản trị)"
    if rs["bypass_actors"]:
        return f"ruleset `{rs.get('name')}` có `bypass_actors` ({len(rs['bypass_actors'])})"
    return None


def _bo_chu_thich(yaml: str) -> str:
    return "\n".join(re.sub(r"(^|\s)#.*$", "", dong) for dong in yaml.splitlines())


class Kiem:
    def __init__(self, repo: str, lay: Callable[[str], object] = lay_gh):
        self.repo = repo
        self.lay = lay
        self.kq: list[KetQua] = []
        self.env_khong_duyet: list[str] = []
        self.env_cho_the: list[str] = []
        self.tai_san_updater: list[str] = []
        self._rulesets: Optional[list[dict]] = None

    # ---- tiện ích ----
    def them(self, ma, ten, muc, *chi_tiet):
        self.kq.append(KetQua(ma, ten, muc, [c for c in chi_tiet if c]))

    def rulesets(self) -> list[dict]:
        if self._rulesets is None:
            ds = self.lay(f"repos/{self.repo}/rulesets?includes_parents=true&per_page=100") or []
            self._rulesets = [self.lay(f"repos/{self.repo}/rulesets/{r['id']}") or r for r in ds]
        return self._rulesets

    def rulesets_ap(self, ref: str, md: str, dich: str = "branch") -> list[dict]:
        return [r for r in self.rulesets() if r.get("target", "branch") == dich
                and r.get("enforcement") == "active" and _ruleset_ap(r, ref, md)]

    def tep(self, duong_dan: str, ref: str) -> Optional[str]:
        d = self.lay(f"repos/{self.repo}/contents/{duong_dan}?ref={ref}")
        if not isinstance(d, dict) or d.get("encoding") != "base64":
            return None
        return base64.b64decode(d.get("content", "")).decode("utf-8", "replace")

    # ---- các mục ----
    def chay(self) -> list[KetQua]:
        info = self.lay(f"repos/{self.repo}")
        if not info:
            raise LoiApi(f"không thấy repo {self.repo}")
        md = info["default_branch"]
        self.k_hien_thi(info)
        self.k_ruleset_mac_dinh(md)
        self.k_nhanh_phat_hanh(md)
        self.k_secret()
        oidc = self.k_workflow(md)
        self.k_environment(md)
        self.k_quyen_actions()
        self.k_the(md)
        self.k_runner()
        self.k_tep_repo(md)
        self.k_ban_xem_truoc(md)
        self.k_app(info)
        # Phiên cloud tự thêm `id-token: write` vào workflow được ⇒ luôn phải đọc chính sách tin cậy phía nhà cung cấp.
        self.them("A2", "Chính sách tin cậy OIDC ở nhà cung cấp ghim `environment:production`/`ref:refs/heads/main`", CAN_XEM,
                  ("workflow đang xin `id-token: write`: " + ", ".join(oidc)) if oidc
                  else "chưa workflow nào xin OIDC; mọi nhà cung cấp tin GitHub OIDC của repo vẫn phải ghim nhánh/Environment")
        return self.kq

    def k_hien_thi(self, info):
        if info.get("private") and not self.rulesets():
            self.them("R0", "Repo Private gói Free không có ruleset", TRUOT, "ADR-0006 - chưa gắn")
        else:
            self.them("R0", "Hiển thị repo", DAT, info.get("visibility", ""))

    def k_ruleset_mac_dinh(self, md):
        ten = f"Ruleset nhánh mặc định `{md}` (ADR-0011 2.1)"
        ung = self.rulesets_ap(f"refs/heads/{md}", md)
        if not ung:
            self.them("R1", ten, TRUOT, "không có ruleset active áp nhánh này")
            return
        loi: list[str] = []
        if not any(not _loi_ruleset_nhanh(r) for r in ung):
            loi.extend(_loi_ruleset_nhanh(ung[0]))
        if not any("required_status_checks" in _luat(r) for r in ung):
            bp = self.lay(f"repos/{self.repo}/branches/{md}/protection")
            if not (bp and bp.get("required_status_checks")):
                loi.append("không có check bắt buộc (ruleset hay branch protection)")
        loi.extend(x for x in (_loi_bypass(r) for r in ung) if x)
        self.them("R1", ten, TRUOT if loi else DAT, *(loi or [", ".join(r.get("name", "?") for r in ung)]))

    def k_nhanh_phat_hanh(self, md):
        ten = "Nhánh phát hành/deploy có ruleset như nhánh mặc định"
        nhanh: set[str] = set()
        pages = self.lay(f"repos/{self.repo}/pages")
        if isinstance(pages, dict) and pages.get("build_type") == "legacy":
            b = (pages.get("source") or {}).get("branch")
            if b and b != md:
                nhanh.add(b)
        for b in self.lay(f"repos/{self.repo}/branches?per_page=100") or []:
            if b["name"] == "gh-pages" or b["name"].startswith("release/"):
                nhanh.add(b["name"])
        if not nhanh:
            self.them("R2", ten, DAT, "không có nhánh phát hành riêng")
            return
        loi = []
        for n in sorted(nhanh):
            ung = self.rulesets_ap(f"refs/heads/{n}", md)
            if not ung or not any(not _loi_ruleset_nhanh(r) for r in ung):
                loi.append(f"`{n}`: không có ruleset đủ ADR-0011 2.1")
            loi.extend(f"`{n}`: {x}" for x in (_loi_bypass(r) for r in ung) if x)
        self.them("R2", ten, TRUOT if loi else DAT, *(loi or [", ".join(sorted(nhanh))]))

    def k_secret(self):
        rp = self.lay(f"repos/{self.repo}/actions/secrets?per_page=100") or {}
        org = self.lay(f"repos/{self.repo}/actions/organization-secrets?per_page=100") or {}
        ten_rp = [s["name"] for s in rp.get("secrets", [])]
        ten_org = [s["name"] for s in org.get("secrets", [])]
        ten = "Không secret Actions cấp repo (secret ghi chỉ trong Environment `main`)"
        self.them("S1", ten, TRUOT if ten_rp else DAT, ("secret cấp repo: " + ", ".join(ten_rp)) if ten_rp else "")
        if ten_org:
            self.them("S2", "Secret cấp org mà repo đọc được chỉ là quyền đọc", CAN_XEM, ", ".join(ten_org))
        else:
            self.them("S2", "Không secret cấp org vào repo", DAT)

    def k_workflow(self, md) -> list[str]:
        ds = self.lay(f"repos/{self.repo}/contents/.github/workflows?ref={md}") or []
        nguy, oidc = [], []
        for t in ds if isinstance(ds, list) else []:
            if not t.get("name", "").endswith((".yml", ".yaml")):
                continue
            nd = _bo_chu_thich(self.tep(t["path"], md) or "")
            if re.search(r"\b(pull_request_target|workflow_run)\b", nd):
                nguy.append(t["name"])
            if re.search(r"id-token\s*:\s*write", nd):
                oidc.append(t["name"] + (" (có scorecard)" if "ossf/scorecard-action" in nd else ""))
        self.them("W1", "Không workflow `pull_request_target`/`workflow_run` dùng quyền ghi trên mã PR",
                  CAN_XEM if nguy else DAT, ("đọc tay: " + ", ".join(nguy)) if nguy else "")
        return oidc

    def k_environment(self, md):
        ten = "Environment có secret/OIDC chỉ cho nhánh `main`"
        d = self.lay(f"repos/{self.repo}/environments?per_page=100") or {}
        envs = d.get("environments", []) if isinstance(d, dict) else []
        if not envs:
            self.them("E1", ten, DAT, "không có Environment")
            return
        loi, xem = [], []
        for e in envs:
            te = e["name"]
            if not any(r.get("type") == "required_reviewers" and r.get("reviewers")
                       for r in e.get("protection_rules") or []):
                self.env_khong_duyet.append(te)
            pol = e.get("deployment_branch_policy")
            if pol is None:
                loi.append(f"`{te}`: mọi nhánh triển khai được")
                continue
            if pol.get("custom_branch_policies"):
                bp = self.lay(f"repos/{self.repo}/environments/{te}/deployment-branch-policies?per_page=100") or {}
                for p in bp.get("branch_policies", []):
                    if p.get("type") == "tag":
                        self.env_cho_the.append(f"`{te}` ← thẻ `{p['name']}`")
                    elif p["name"] != md:
                        loi.append(f"`{te}`: cho nhánh `{p['name']}`")
            elif pol.get("protected_branches"):
                xem.append(f"`{te}`: 'protected branches' - nên siết về đúng `{md}` (một ruleset mới có thể mở thêm nhánh)")
        if self.env_cho_the:
            xem.append("Environment nhận thẻ (phải có ruleset thẻ, mục T1): " + ", ".join(self.env_cho_the))
        muc = TRUOT if loi else (CAN_XEM if xem else DAT)
        self.them("E1", ten, muc, *(loi + xem or [", ".join(e["name"] for e in envs)]))

    def k_quyen_actions(self):
        p = self.lay(f"repos/{self.repo}/actions/permissions/workflow") or {}
        self.them("P1", "Tắt 'Allow GitHub Actions to create and approve pull requests'",
                  TRUOT if p.get("can_approve_pull_request_reviews") else DAT)
        doc = p.get("default_workflow_permissions") == "read"
        self.them("P2", "`GITHUB_TOKEN` mặc định chỉ đọc", DAT if doc else CAN_XEM,
                  "" if doc else f"đang `{p.get('default_workflow_permissions')}` - nên `read`")

    def k_the(self, md):
        ten = "Phát hành: ruleset thẻ phủ `refs/tags/*`, chỉ App phát hành vượt"
        rel = self.lay(f"repos/{self.repo}/releases?per_page=100") or []
        the = self.lay(f"repos/{self.repo}/tags?per_page=100") or []
        rel_updater = [x for x in rel if any(TEP_UPDATER.search(a["name"]) for a in x.get("assets", []))]
        self.tai_san_updater = sorted({a["name"] for x in rel_updater for a in x["assets"] if TEP_UPDATER.search(a["name"])})
        if not rel and not the and not self.env_cho_the:
            self.them("T1", ten, DAT, "repo không có thẻ/Release, không Environment nhận thẻ")
            return
        ok, loi = False, []
        for r in self.rulesets():
            if r.get("target") != "tag" or r.get("enforcement") != "active":
                continue
            dk = (r.get("conditions") or {}).get("ref_name") or {}
            if not (set(dk.get("include") or []) & {"~ALL", "refs/tags/*", "refs/tags/**"}) or dk.get("exclude"):
                loi.append(f"`{r.get('name')}` không phủ mọi thẻ (cần `~ALL`/`refs/tags/*`, không exclude)")
                continue
            vuot = r.get("bypass_actors")
            if not {"creation", "deletion", "update"} <= _luat(r).keys():
                loi.append(f"`{r.get('name')}` thiếu creation/deletion/update")
            elif vuot is None:
                loi.append(f"`{r.get('name')}`: không đọc được `bypass_actors`")
            elif len(vuot) != 1 or vuot[0].get("actor_type") != "Integration":
                loi.append(f"`{r.get('name')}`: bên vượt phải đúng một GitHub App phát hành")
            else:
                ok = True
        self.them("T1", ten, DAT if ok else TRUOT,
                  *([] if ok else (loi or ["không có ruleset thẻ (`refs/tags/*`)"])),
                  f"{len(rel)} Release, {len(the)} thẻ")
        # ADR-0034 3.2 điểm 2 (bổ sung 18/12/2026): App cloud luôn có `contents: write` (để đẩy) ⇒ xoá/tải lên tệp của Release
        # đã có qua REST được, ruleset thẻ không chặn. Repo có updater ⇒ chưa gắn, trừ khi bật immutable releases.
        if rel_updater:
            self.k_immutable(rel)

    def k_immutable(self, rel):
        ten = "Tệp updater trong Release không thay được (immutable releases)"
        tep = "tệp kiểu updater: " + ", ".join(self.tai_san_updater[:5])
        bat = (self.lay(f"repos/{self.repo}/immutable-releases") or {}).get("enabled") is True
        # Bật cờ chỉ khoá Release tạo SAU đó; Release cũ chưa khoá, kể cả chưa có tệp
        # updater, thì App tải `latest.json` lên rồi đặt lại làm `latest` được ⇒ xét MỌI Release, cả bản nháp.
        ho = [x.get("tag_name", "?") for x in rel if x.get("immutable") is not True]
        loi = [] if bat else ["immutable releases chưa bật - App cloud có `contents: write` ⇒ thay được tệp Release"]
        if ho:
            loi.append(f"{len(ho)} Release còn sửa được: " + ", ".join(ho[:5]))
        if loi:
            self.them("U1", ten, TRUOT, tep, *loi)
        else:
            self.them("U1", ten, CAN_XEM, tep, "mọi Release đã khoá; còn phải xem tay: App vẫn xoá được Release (`latest` lùi "
                      "về bản cũ) và tạo được Release mới trên thẻ chưa có Release, hay thay tệp của bản nháp trước khi công bố - updater phải kiểm chữ ký và chặn hạ phiên bản")

    def k_runner(self):
        d = self.lay(f"repos/{self.repo}/actions/runners?per_page=100") or {}
        n = d.get("total_count", len(d.get("runners", [])))
        self.them("N1", "Không runner tự host", TRUOT if n else DAT, f"{n} runner" if n else "")

    def k_tep_repo(self, md):
        co_hd = any(self.tep(t, md) is not None for t in ("AGENTS.md", "CLAUDE.md"))
        self.them("F1", "Có `AGENTS.md`/`CLAUDE.md` nêu lệnh cài, build, test", DAT if co_hd else TRUOT,
                  "" if co_hd else "thiếu cả hai")
        ten = "Cấu hình Claude đã commit tắt chữ ký AI (ADR-0034 3.1.6)"
        nd = self.tep(".claude/settings.json", md)
        if nd is None:
            self.them("F2", ten, TRUOT, "thiếu `.claude/settings.json` - mẫu `templates/cloud/claude-settings.json`")
            return
        try:
            att = json.loads(nd).get("attribution") or {}
        except (json.JSONDecodeError, AttributeError):
            self.them("F2", ten, TRUOT, "JSON hỏng")
            return
        dung = att.get("commit") == "" and att.get("pr") == "" and att.get("sessionUrl") is False
        self.them("F2", ten, DAT if dung else TRUOT,
                  "" if dung else "`attribution` phải là {commit: \"\", pr: \"\", sessionUrl: false}")

    def k_ban_xem_truoc(self, md):
        ten = "Bản xem trước từ nhánh `claude/*` không nhận biến bí mật"
        co = [t for t in ("vercel.json", "render.yaml", "wrangler.toml", "wrangler.jsonc", "netlify.toml")
              if self.tep(t, md) is not None]
        self.them("V1", ten, CAN_XEM if co else DAT,
                  ("có " + ", ".join(co) + " - kiểm cấu hình preview trên nền tảng") if co
                  else "không thấy cấu hình nền tảng preview")

    def k_app(self, info):
        ten = "Claude GitHub App: chọn từng repo, không `workflows`/`actions` khi có deploy không người duyệt"
        owner = info["owner"]["login"]
        if info["owner"].get("type") != "Organization":
            self.them("A1", ten, CAN_XEM, "repo cá nhân - xem quyền App ở Settings > Applications")
            return
        try:
            d = self.lay(f"orgs/{owner}/installations?per_page=100") or {}
        except LoiApi as e:
            self.them("A1", ten, CAN_XEM, f"không đọc được App của org ({str(e)[:80]})")
            return
        app = [i for i in d.get("installations", []) if re.search(r"claude", i.get("app_slug", ""), re.I)]
        if not app:
            self.them("A1", ten, CAN_XEM, f"App chưa cài trong `{owner}` - cài rồi chạy lại")
            return
        i = app[0]
        quyen = i.get("permissions") or {}
        loi = []
        if i.get("repository_selection") != "selected":
            loi.append("App cài cho MỌI repo - phải chọn từng repo (ADR-0034 3.1 điểm 4)")
        # `workflows` sửa được workflow; `actions: write` gọi được `workflow_dispatch` trên `main` - cả hai đều tới Environment.
        nang = [q for q in ("workflows", "actions") if quyen.get(q) == "write" or (q == "workflows" and q in quyen)]
        if nang and self.env_khong_duyet:
            loi.append(f"App có {'/'.join(nang)} và Environment không bắt buộc người duyệt: " + ", ".join(self.env_khong_duyet))
        if quyen.get("administration") == "write":
            loi.append("App có `administration:write` - sửa được ruleset/cấu hình repo")
        if quyen.get("repository_creation") == "write":
            loi.append("App có `repository_creation:write` - tạo được repo trùng tên cũ, gãy chuyển hướng (ADR-0034 3.8)")
        if quyen.get("repository_hooks") == "write":
            loi.append("App có `repository_hooks:write` - thêm được webhook gửi dữ liệu repo ra ngoài")
        self.them("A1", ten, TRUOT if loi else DAT, *loi, ", ".join(f"{k}:{v}" for k, v in sorted(quyen.items())))


def ket_luan(kq: list[KetQua]) -> str:
    t = sum(k.muc == TRUOT for k in kq)
    x = sum(k.muc == CAN_XEM for k in kq)
    if t:
        return f"CHƯA GẮN - {t} trượt, {x} cần xem tay."
    if x:
        return f"CẦN XEM TAY {x} mục trước khi gắn - 0 trượt."
    return "ĐỦ ĐIỀU KIỆN - 0 trượt, 0 cần xem tay."


def in_bang(repo: str, kq: list[KetQua]) -> None:
    print(f"Điều kiện gắn cloud (ADR-0034 mục 3.2) - {repo}")
    for k in kq:
        print(f"  {k.muc:8} {k.ma}  {k.ten}")
        for c in k.chi_tiet:
            print(f"             - {c}")
    print("KẾT LUẬN: " + ket_luan(kq))


def main(argv: list[str]) -> int:
    args = [a for a in argv if not a.startswith("--")]
    if len(args) != 1 or "/" not in args[0]:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        kq = Kiem(args[0]).chay()
    except LoiApi as e:
        print(f"LỖI: {e}", file=sys.stderr)
        return 2
    if "--json" in argv:
        print(json.dumps([k.__dict__ for k in kq], ensure_ascii=False, indent=2))
    else:
        in_bang(args[0], kq)
    return 1 if any(k.muc == TRUOT for k in kq) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
