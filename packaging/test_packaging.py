#!/usr/bin/env python3
"""Test công cụ đóng gói: `python3 -I packaging/test_packaging.py`. Khoá sinh tại chỗ, chỉ trong bộ nhớ, dùng cho test."""
import base64
import importlib.util
import json
import pathlib
import re
import subprocess
import tempfile
import unittest

DAY = pathlib.Path(__file__).resolve().parent


def nap(ten):
    spec = importlib.util.spec_from_file_location(ten, DAY / f"{ten}.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


mo_ta_goi = nap("mo_ta_goi")
dat_phien_ban = nap("dat_phien_ban")
giay_phep = nap("giay_phep_ben_thu_ba")
winget = nap("winget")


def khoa():
    return subprocess.run(["openssl", "genpkey", "-algorithm", "ed25519"], stdout=subprocess.PIPE, check=True).stdout


class GiayPhep(unittest.TestCase):
    def test_goi_git_tim_giay_phep_o_goc_repo_va_muon_van_ban_chuan(self):
        with tempfile.TemporaryDirectory() as t:
            goc = pathlib.Path(t) / "repo"
            goi = goc / "crates" / "a"
            goi.mkdir(parents=True)
            (goc / ".git").mkdir()
            (goc / "LICENSE").write_text("van ban MPL", encoding="utf-8")
            p = {"source": "git+file:///repo", "manifest_path": str(goi / "Cargo.toml")}
            self.assertEqual(giay_phep.thu_muc_goi(p), goc)
            p["source"] = "registry+file:///kho"
            self.assertEqual(giay_phep.thu_muc_goi(p), goi)
            tat = {("a", "1"): ("MPL-2.0", goc, [])}
            self.assertEqual(giay_phep.van_ban_chuan("MPL-2.0", goc, tat), "van ban MPL")
            self.assertEqual(
                giay_phep.bo_dong_ban_quyen("Copyright (c) 2016 A\nCopyright <year> <holders>\nThe above copyright notice"),
                "The above copyright notice")
            with self.assertRaises(SystemExit):
                giay_phep.van_ban_chuan("La-1.0", goc, tat)


class MoTaGoi(unittest.TestCase):
    def test_ky_dung_khuon_va_tu_choi_khoa_chua_ghim(self):
        with tempfile.TemporaryDirectory() as t:
            dist = pathlib.Path(t)
            (dist / "tsuguard_26.12.2401_windows-x64-setup.exe").write_bytes(b"bo-cai-gia-NOT-REAL")
            body = mo_ta_goi.mo_ta("26.12.2401", dist)
        d = json.loads(body)
        self.assertEqual(list(d), ["v", "product", "platform", "arch", "version", "asset", "size", "sha256"])
        self.assertEqual((d["platform"], d["arch"], d["size"]), ("windows", "x64", 19))
        k = khoa()
        ghim = {"keys": [{"crv": "Ed25519", "kid": "thu", "x": mo_ta_goi.b64u(mo_ta_goi.cong_khai(k))}]}
        h, giua, sig = mo_ta_goi.ky(body, k, ghim).decode().strip().split(".")
        self.assertEqual(giua, "")
        self.assertEqual(json.loads(base64.urlsafe_b64decode(h + "==")), {"alg": "EdDSA", "kid": "thu"})
        self.assertEqual(len(base64.urlsafe_b64decode(sig + "==")), 64)
        with self.assertRaises(mo_ta_goi.Loi):
            mo_ta_goi.ky(body, khoa(), ghim)

    def test_thieu_goi_hoac_phien_ban_sai(self):
        with tempfile.TemporaryDirectory() as t:
            for v in ("26.12.2401", "26.12.2401-beta.1", "../26.12.2401"):
                with self.assertRaises(mo_ta_goi.Loi):
                    mo_ta_goi.mo_ta(v, pathlib.Path(t))


class PhienBan(unittest.TestCase):
    def test_semver_bo_so_0_dau(self):
        self.assertEqual(dat_phien_ban.semver("26.12.0401"), "26.12.401")
        self.assertEqual(dat_phien_ban.semver("27.1.3102"), "27.1.3102")
        for sai in ("26.12.2400", "26.13.0101", "26.1.3201", "0.1.0", "v26.12.2401"):
            with self.assertRaises(SystemExit):
                dat_phien_ban.semver(sai)

    def test_moi_noi_khai_cung_mot_phien_ban(self):
        import re
        ban = {}
        for tep, mau, toi_da in dat_phien_ban.cac_noi():
            thay = [m[2] for m in re.finditer(mau, tep.read_text(encoding="utf-8"))][: toi_da or None]
            self.assertTrue(thay, tep)
            ban[f"{tep.name}:{mau}"] = sorted(set(thay))
        self.assertEqual(len({v for ds in ban.values() for v in ds}), 1, ban)

    def test_cargo_lock_khop_phien_ban(self):
        import re
        ban = re.search(dat_phien_ban.TOML, (dat_phien_ban.ROOT / "Cargo.toml").read_text(encoding="utf-8"))[2]
        self.assertEqual(list(dat_phien_ban.khoa_cargo_lech(ban)), [])
        self.assertTrue(list(dat_phien_ban.khoa_cargo_lech("1.2.3")))

    def test_khong_sot_phu_thuoc_noi_bo_nao(self):
        import re
        co = {str(t.relative_to(dat_phien_ban.ROOT)) for t in (dat_phien_ban.ROOT / "crates").glob("*/Cargo.toml")
              if re.search(dat_phien_ban.NOI_BO, t.read_text(encoding="utf-8"))}
        self.assertEqual(co, {t for t, m in dat_phien_ban.NOI_MOI_LAN.items() if m == dat_phien_ban.NOI_BO})



class Winget(unittest.TestCase):
    TEP = "tsuguard_26.12.2401_windows-x64-setup.exe"

    def test_ghim_dung_bam_va_du_ba_tep(self):
        ra = winget.soan("26.12.2401", f"{'b' * 64}  khac.json\n{'a' * 64}  {self.TEP}\n", "2026-12-24")
        self.assertEqual(len(ra), 3)
        self.assertIn(f"InstallerSha256: {'A' * 64}\n", ra["tsumind.TsuGuard.installer.yaml"])
        for nd in ra.values():
            self.assertIn("PackageVersion: 26.12.2401\n", nd)
        # Trường hiển thị cho người dùng trỏ website, không trỏ kho mã (PRODUCT_POLICY 3.10).
        self.assertNotIn("github.com", ra["tsumind.TsuGuard.locale.vi-VN.yaml"])

    def test_tu_choi_thieu_bam_va_phien_ban_la(self):
        for ban, sums, ngay in (("26.12.2401", "", "2026-12-24"), ("26.12.2401", f"zz  {self.TEP}\n", "2026-12-24"),
                                ("0.1.0", "", "2026-12-24"), ("26.12.2401", f"{'a' * 64}  {self.TEP}\n", "24/12/2026")):
            with self.assertRaises(ValueError):
                winget.soan(ban, sums, ngay)


class ChuBoCaiWindows(unittest.TestCase):
    """Bộ cài Windows chỉ dùng tiếng Việt."""

    def test_chi_tieng_viet(self):
        goc = DAY.parent / "apps/tray/src-tauri"
        nsis = json.loads((goc / "tauri.conf.json").read_text(encoding="utf-8"))["bundle"]["windows"]["nsis"]
        self.assertEqual(nsis["languages"], ["Vietnamese"])
        self.assertIs(nsis["displayLanguageSelector"], False)
        chu = (goc / nsis["customLanguageFiles"]["Vietnamese"]).read_text(encoding="utf-8")
        chuoi = re.findall(r'^LangString (\w+) \$\{LANG_VIETNAMESE\} "(.*)"$', chu, re.M)
        self.assertEqual(len(chuoi), chu.count("\nLangString "))
        self.assertGreaterEqual(len(chuoi), 28)
        for khoa, gia_tri in chuoi:
            self.assertNotRegex(gia_tri, r"\b(Next|Back|Cancel|Install|Uninstall|Finish|Close)\b", khoa)


if __name__ == "__main__":
    unittest.main()
