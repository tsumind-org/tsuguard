#!/usr/bin/env python3
"""check-logo-nen.py - dò logo giao diện còn nền màu, chữ thừa, bị cắt mất nét (BRAND_ASSETS.md mục 15.1-15.2,
phiếu HD-0092, HD-0137).

Cách dùng:
    python3 -I check-logo-nen.py [--min-px 512] [--bo-qua MẪU]... [--css ĐƯỜNG_DẪN]... [ĐƯỜNG_DẪN...]

ĐƯỜNG_DẪN là tệp hoặc thư mục (quét đệ quy *.png, *.svg, *.webp, *.avif; bỏ node_modules, .git, build, dist).

Luật (mỗi luật vi phạm là một dòng LỖI):
  - Raster: 4 góc đều đục (alpha = 255) và cùng màu (lệch mỗi kênh <= 8) ⇒ còn nền.
  - Raster: vòng viền thụt 8% cạnh ngắn >= 90% điểm đục và gần cùng màu (lệch <= 32) ⇒ còn ô nền bo góc/khung
    (ca TsuScan 10/12/2026: góc trong suốt nhưng ô nền tối chiếm 92% ảnh).
  - Raster: cạnh ngắn < --min-px (mặc định 512) ⇒ ảnh nguồn quá nhỏ, phóng to sẽ vỡ.
  - Raster: có điểm đục (alpha >= 128) trong lề ngoài cùng (0,5% cạnh ngắn, tối thiểu 2 px) ⇒ logo chạm mép, dấu hiệu
    của ô cắt phóng vào hình (ca TsuTramon 10/12/2026: mất tai cú) - chừa lề trong suốt (mục 15.2 điểm 1).
  - SVG: có <text>/<tspan>/<textPath> ⇒ chữ nằm trong logo (tên đặt bằng chữ giao diện cạnh logo).
  - SVG: hình đầu tiên là <rect> hoặc <path> chỉ đoạn thẳng, tô đục, phủ >= 95% viewBox ⇒ còn nền.
  - SVG: nhúng ảnh raster (<image>) ⇒ không phải vector.
  Chữ vẽ sẵn trong ảnh raster KHÔNG dò được bằng máy - soát bằng mắt (mục 15.1 điểm 1).

Vùng an toàn của icon có mặt nạ hệ điều hành (mục 15.2 điểm 3; áp CẢ cho tệp thuộc ngoại lệ mặc định, chỉ --bo-qua bỏ được):
  - *maskable* (PWA): 4 góc phải đục (phủ kín nền); nội dung khác nền ngoài vòng tròn bán kính 40% cạnh ⇒ LỖI.
  - ic_launcher_foreground* / ic_launcher_monochrome* / *adaptive*foreground* / *adaptive*monochrome* (Android adaptive,
    nền trong suốt): điểm alpha >= 32 ngoài vòng tròn bán kính 33/108 cạnh (vùng an toàn 66dp của 108dp) ⇒ LỖI.
  Chỉ raster; maskable/adaptive dạng SVG hoặc XML vector drawable soát bằng mắt.

--css (mục 15.2 điểm 2): quét *.css, *.scss, *.less và khối <style> trong *.html, *.astro, *.vue, *.svelte. Luật nhắm bộ
chọn logo (chứa logo/brand/thuong-hieu/bieu-tuong/mark): clip-path, mask, object-fit: cover ⇒ LỖI; border-radius khác 0 ⇒
LỖI khi phần cuối bộ chọn là img/svg/picture, hoặc là lớp *logo/*mark có overflow: hidden/clip trong cùng khối.
Từ khoá khớp theo TỪ trong tên lớp/id (.site-logo, .brand img - không khớp .markdown-body, .logout, .bookmark). Bắt cả longhand
border-*-radius, clip, overflow-x/y. Lớp tiện ích (vd. Tailwind rounded-full), style nội dòng, bộ chọn lồng của SCSS và :is()/:where()
có dấu phẩy không dò được - soát bằng mắt. Quét tuyến tính (không regex lười) để tệp CSS xấu không treo CI.

Ngoại lệ mặc định (icon hệ điều hành/cửa hàng, nền đặc theo yêu cầu nền tảng - mục 15.1 điểm 1): tên tệp khớp
apple-touch-icon*, *maskable*, og-image*, ic_launcher*, *app-icon*, *store*, *splash*, *-tile*,
đầu ra huy hiệu cập nhật của ghep-huy-hieu.mjs (*-warning[-hc]-<n>, *-critical[-hc]-<n>; chỉ quét nguồn SVG), hoặc nằm trong
thư mục mipmap-*, *.iconset, *.appiconset, Assets.xcassets. Thêm bằng --bo-qua (glob theo đường dẫn tương đối).
Mỗi lần chạy in LƯU Ý số tệp được bỏ qua để ngoại lệ không vô hình.

PNG đọc bằng thư viện chuẩn. WebP/AVIF và PNG xen kẽ cần Pillow; không có Pillow thì báo lỗi (mã 2), không bỏ qua
im lặng.

Đầu vào không tin cậy: bỏ qua symlink và tệp không phải tệp thường; tệp > 32 MiB, ảnh > 16 triệu điểm ảnh, IDAT nở quá
kích thước khai, SVG có DOCTYPE ⇒ không đọc được (mã 2), không traceback.

Giới hạn đã biết (không kết luận ⇒ không báo): SVG có biến đổi (transform), <svg> lồng nhau, màu tô lấy từ class/<style>;
path nền chỉ nhận đoạn thẳng (M/L/H/V/Z, tuyệt đối hoặc tương đối); SVG bị cắt bằng viewBox (luật chạm mép chỉ cho raster).
Maskable có nền chuyển sắc xuyên tâm/hoạ tiết lệch > 40 giữa vùng an toàn và mép có thể bị báo nhầm ⇒ --bo-qua kèm lý do.
Giải mã PNG bằng Python thuần - ảnh 2048 px mất vài giây.

Mã thoát: 0 đạt, 1 có vi phạm, 2 lỗi dùng hoặc không đọc được tệp.
"""
from __future__ import annotations

import argparse
import fnmatch
import math
import os
import re
import struct
import sys
import stat
import xml.etree.ElementTree as ET
from xml.parsers import expat
import zlib
from pathlib import Path, PurePosixPath

DUOI = {".png", ".svg", ".webp", ".avif"}
THU_MUC_BO = {"node_modules", ".git", "build", "dist", ".dart_tool", "target", "__pycache__", ".next", "out"}
MAU_NGOAI_LE = [
    "apple-touch-icon*", "*maskable*", "og-image*", "ic_launcher*", "*app-icon*", "*store*", "*splash*", "*-tile*",
    "favicon*", "android-chrome-*", "mstile-*",
    # đầu ra của templates/update-badge/ghep-huy-hieu.mjs (APP_INTEGRITY 2.6): huy hiệu cố ý sát góc, cỡ đích đã thu nhỏ (XD-0052)
    "*-warning-[0-9]*.png", "*-warning-hc-[0-9]*.png", "*-critical-[0-9]*.png", "*-critical-hc-[0-9]*.png",
]
THU_MUC_NGOAI_LE = ["mipmap-*", "*.iconset", "*.appiconset", "Assets.xcassets"]
LECH_MAU = 8
TOI_DA_BYTE = 32 * 1024 * 1024
TOI_DA_PX = 16_000_000
VIEN_THUT = 0.08   # vòng viền thụt vào 8% cạnh ngắn: nằm trong ô nền bo góc (bán kính tới ~25%), ngoài nét logo thường
VIEN_LECH = 32     # ô nền có thể chuyển sắc nhẹ
VIEN_TI_LE = 0.90
PHU_NEN = 0.95
LE_MEP = 0.005     # lề ngoài cùng phải trong suốt: 0,5% cạnh ngắn (tối thiểu 2 px) - đủ cho bộ lọc thu nhỏ
MEP_ALPHA = 128
MAU_MASKABLE = ["*maskable*"]
MAU_ADAPTIVE = ["ic_launcher_foreground*", "ic_launcher_monochrome*", "*adaptive*foreground*", "*adaptive*monochrome*"]
BAN_KINH_MASKABLE = 0.40          # W3C: vòng tròn bán kính 40% cạnh
BAN_KINH_ADAPTIVE = 33 / 108      # Android: vùng an toàn 66dp trong 108dp
NEN_LECH = 40
ADAPTIVE_ALPHA = 32
DUOI_CSS = {".css", ".scss", ".less"}
DUOI_STYLE = {".html", ".htm", ".astro", ".vue", ".svelte"}


class KhongDocDuoc(Exception):
    pass


# ---------------------------------------------------------------- PNG (thư viện chuẩn)

def _paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    return b if pb <= pc else c


def doc_png(du_lieu: bytes):
    """Trả (rộng, cao, hàm lấy RGBA tại (x, y)). Chỉ PNG không xen kẽ; xen kẽ ⇒ KhongDocDuoc."""
    if du_lieu[:8] != b"\x89PNG\r\n\x1a\n":
        raise KhongDocDuoc("không phải PNG")
    vt = 8
    ihdr = None
    plte = b""
    trns = b""
    idat = bytearray()
    while vt + 8 <= len(du_lieu):
        (dai,) = struct.unpack(">I", du_lieu[vt:vt + 4])
        loai = du_lieu[vt + 4:vt + 8]
        noi_dung = du_lieu[vt + 8:vt + 8 + dai]
        if len(noi_dung) != dai:
            raise KhongDocDuoc("PNG cụt")
        vt += 12 + dai
        if loai == b"IHDR":
            if dai != 13:
                raise KhongDocDuoc("IHDR sai độ dài")
            ihdr = struct.unpack(">IIBBBBB", noi_dung)
        elif loai == b"PLTE":
            plte = noi_dung
        elif loai == b"tRNS":
            trns = noi_dung
        elif loai == b"IDAT":
            idat += noi_dung
        elif loai == b"IEND":
            break
    if ihdr is None:
        raise KhongDocDuoc("PNG thiếu IHDR")
    rong, cao, sau, kieu, _nen, _loc, xen = ihdr
    if xen != 0:
        raise KhongDocDuoc("PNG xen kẽ (cần Pillow)")
    kenh = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}.get(kieu)
    if kenh is None or sau not in (1, 2, 4, 8, 16):
        raise KhongDocDuoc(f"PNG kiểu màu {kieu}/độ sâu {sau} không hỗ trợ")
    if rong == 0 or cao == 0 or rong * cao > TOI_DA_PX:
        raise KhongDocDuoc("kích thước PNG bất thường")
    bit_px = kenh * sau
    bpp = max(1, bit_px // 8)
    dong = (rong * bit_px + 7) // 8
    can_byte = cao * (dong + 1)
    try:
        bo_giai = zlib.decompressobj()
        tho = bo_giai.decompress(bytes(idat), can_byte)
    except zlib.error as e:
        raise KhongDocDuoc(f"IDAT hỏng: {e}") from None
    if bo_giai.unconsumed_tail:
        raise KhongDocDuoc("IDAT nở quá kích thước khai (nghi bom nén)")
    if len(tho) < cao * (dong + 1):
        raise KhongDocDuoc("IDAT thiếu dữ liệu")
    truoc = bytearray(dong)
    hang: list[bytes] = []
    for y in range(cao):
        loc = tho[y * (dong + 1)]
        cur = bytearray(tho[y * (dong + 1) + 1:(y + 1) * (dong + 1)])
        if loc == 1:
            for i in range(bpp, dong):
                cur[i] = (cur[i] + cur[i - bpp]) & 0xFF
        elif loc == 2:
            for i in range(dong):
                cur[i] = (cur[i] + truoc[i]) & 0xFF
        elif loc == 3:
            for i in range(dong):
                trai = cur[i - bpp] if i >= bpp else 0
                cur[i] = (cur[i] + ((trai + truoc[i]) >> 1)) & 0xFF
        elif loc == 4:
            for i in range(dong):
                trai = cur[i - bpp] if i >= bpp else 0
                tren_trai = truoc[i - bpp] if i >= bpp else 0
                cur[i] = (cur[i] + _paeth(trai, truoc[i], tren_trai)) & 0xFF
        elif loc != 0:
            raise KhongDocDuoc(f"bộ lọc PNG lạ {loc}")
        hang.append(bytes(cur))
        truoc = cur

    toi_da = (1 << sau) - 1

    def mau(x: int, y: int):
        r = hang[y]
        mau_mau = []
        for k in range(kenh):
            if sau >= 8:
                b = sau // 8
                i = (x * kenh + k) * b
                v = int.from_bytes(r[i:i + b], "big")
            else:
                bit = (x * kenh + k) * sau
                v = (r[bit // 8] >> (8 - sau - bit % 8)) & toi_da
            mau_mau.append(v)
        if kieu == 3:
            i = mau_mau[0]
            if 3 * i + 3 > len(plte):
                raise KhongDocDuoc("chỉ số bảng màu ngoài PLTE")
            rgb = tuple(plte[3 * i:3 * i + 3])
            a = trns[i] if i < len(trns) else 255
            return (*rgb, a)
        doi = (lambda v: v * 255 // toi_da)
        if kieu in (0, 4):
            g = mau_mau[0]
            a = doi(mau_mau[1]) if kieu == 4 else 255
            if kieu == 0 and len(trns) >= 2 and g == struct.unpack(">H", trns[:2])[0]:
                a = 0
            return (doi(g), doi(g), doi(g), a)
        r_, g_, b_ = mau_mau[:3]
        a = doi(mau_mau[3]) if kieu == 6 else 255
        if kieu == 2 and len(trns) >= 6 and (r_, g_, b_) == struct.unpack(">HHH", trns[:6]):
            a = 0
        return (doi(r_), doi(g_), doi(b_), a)

    return rong, cao, mau


def doc_tep(p: Path) -> bytes:
    if p.stat().st_size > TOI_DA_BYTE:
        raise KhongDocDuoc(f"tệp lớn hơn {TOI_DA_BYTE // (1024 * 1024)} MiB")
    return p.read_bytes()


def doc_raster(p: Path):
    du_lieu = doc_tep(p)
    if p.suffix.lower() == ".png":
        try:
            return doc_png(du_lieu)
        except KhongDocDuoc as e:
            if "xen kẽ" not in str(e):
                raise
    try:
        from PIL import Image  # noqa: PLC0415 - chỉ cần cho WebP/AVIF/PNG xen kẽ
        Image.MAX_IMAGE_PIXELS = TOI_DA_PX
    except ImportError:
        raise KhongDocDuoc("cần Pillow để đọc tệp này (pip install pillow)") from None
    try:
        with Image.open(p) as im:
            if im.size[0] * im.size[1] > TOI_DA_PX:
                raise KhongDocDuoc("ảnh quá lớn")
            im = im.convert("RGBA")
            rong, cao = im.size
            px = im.load()
    except KhongDocDuoc:
        raise
    except Exception as e:  # noqa: BLE001 - mọi lỗi giải mã đều là không đọc được
        raise KhongDocDuoc(f"Pillow không đọc được: {e}") from None
    return rong, cao, (lambda x, y: px[x, y])


def kiem_raster(p: Path, min_px: int) -> list[str]:
    rong, cao, mau = doc_raster(p)
    loi = []
    goc = [mau(0, 0), mau(rong - 1, 0), mau(0, cao - 1), mau(rong - 1, cao - 1)]
    if all(g[3] == 255 for g in goc) and all(
        max(abs(g[k] - goc[0][k]) for k in range(3)) <= LECH_MAU for g in goc
    ):
        r, g, b = goc[0][:3]
        loi.append(f"còn nền màu #{r:02x}{g:02x}{b:02x} (4 góc đục cùng màu) - tách nền ở kích thước gốc hoặc vẽ lại SVG")
    elif min(rong, cao) >= 16:
        k = max(1, round(min(rong, cao) * VIEN_THUT))
        x0, y0, x1, y1 = k, k, rong - 1 - k, cao - 1 - k
        n = 100
        diem = []
        for i in range(n):
            t = i / n
            xa, ya = x0 + round(t * (x1 - x0)), y0 + round(t * (y1 - y0))
            diem += [(xa, y0), (xa, y1), (x0, ya), (x1, ya)]
        mau_vien = [mau(x, y) for x, y in diem]
        duc = [m for m in mau_vien if m[3] >= 250]
        if len(duc) >= VIEN_TI_LE * len(mau_vien):
            giua = [sorted(m[k2] for m in duc)[len(duc) // 2] for k2 in range(3)]
            gan = sum(1 for m in duc if max(abs(m[k2] - giua[k2]) for k2 in range(3)) <= VIEN_LECH)
            if gan >= VIEN_TI_LE * len(mau_vien):
                r, g, b = giua
                loi.append(f"còn ô nền/khung màu #{r:02x}{g:02x}{b:02x} (vòng viền thụt {k} px đục cùng màu) - "
                           "tách nền ở kích thước gốc hoặc vẽ lại SVG")
    if not loi:
        le = max(2, round(min(rong, cao) * LE_MEP))
        if _cham_mep(rong, cao, mau, le):
            loi.append(f"có điểm đục trong lề {le} px sát mép - logo chạm mép/bị cắt mất nét; dùng nguyên hình, chừa lề "
                       "trong suốt (mục 15.2 điểm 1)")
    if min(rong, cao) < min_px:
        loi.append(f"ảnh nguồn {rong}x{cao} nhỏ hơn {min_px} px - xin bản SVG hoặc raster >= {min_px} px, không phóng to")
    return loi


def _cham_mep(rong: int, cao: int, mau, le: int) -> bool:
    for y in range(cao):
        if y < le or y >= cao - le:
            cot = range(rong)
        else:
            cot = [*range(min(le, rong)), *range(max(le, rong - le), rong)]
        for x in cot:
            if mau(x, y)[3] >= MEP_ALPHA:
                return True
    return False


def kiem_vung_an_toan(p: Path, kieu: str) -> list[str]:
    """Icon có mặt nạ hệ điều hành: nội dung phải nằm trong vòng tròn an toàn (mục 15.2 điểm 3)."""
    rong, cao, mau = doc_raster(p)
    canh = min(rong, cao)
    cx, cy = (rong - 1) / 2, (cao - 1) / 2
    buoc = max(1, canh // 160)
    if kieu == "maskable":
        goc = [mau(0, 0), mau(rong - 1, 0), mau(0, cao - 1), mau(rong - 1, cao - 1)]
        if any(g[3] < 250 for g in goc):
            return ["maskable phải phủ kín nền đặc tới mép (góc đang trong suốt) - hệ điều hành cắt theo mặt nạ riêng"]
        gioi_han = BAN_KINH_MASKABLE
    else:
        gioi_han = BAN_KINH_ADAPTIVE
    xa_nhat = 0.0
    for y in range(0, cao, buoc):
        for x in range(0, rong, buoc):
            dx, dy = x - cx, y - cy
            r = math.hypot(dx, dy)
            if r <= gioi_han * canh or r / canh <= xa_nhat:
                continue
            m = mau(x, y)
            if kieu == "maskable":
                # so với điểm mép ảnh trên cùng tia từ tâm: chịu được nền chuyển sắc mịn
                t = min((cx / abs(dx)) if dx else math.inf, (cy / abs(dy)) if dy else math.inf)
                bx = min(rong - 1, max(0, round(cx + dx * t)))
                by = min(cao - 1, max(0, round(cy + dy * t)))
                n = mau(bx, by)
                noi_dung = m[3] < 250 or max(abs(m[k] - n[k]) for k in range(3)) > NEN_LECH
            else:
                noi_dung = m[3] >= ADAPTIVE_ALPHA
            if noi_dung:
                xa_nhat = r / canh
    dung_sai = 0.005 + 1.5 * buoc / canh
    if xa_nhat > gioi_han + dung_sai:
        ten = "maskable" if kieu == "maskable" else "Android adaptive"
        return [f"nội dung {ten} ra tới bán kính {xa_nhat:.0%} cạnh, vượt vùng an toàn {gioi_han:.1%} - hệ điều hành "
                "sẽ cắt mất; thu nhỏ hình vào vùng an toàn (mục 15.2 điểm 3)"]
    return []


# ---------------------------------------------------------------- CSS bo/cắt logo

# Khớp theo TỪ trong tên lớp/id (tách bởi - hoặc _): .site-logo, .brand img, .thuong-hieu img; không khớp .markdown-body,
# .logout, .bookmark, .watermark (rà opus PR #383).
KHOA_LOGO = re.compile(r"(?<![a-z0-9])(?:logo|brand|mark|thuong-hieu|bieu-tuong)(?![a-z0-9])")
PHAN_TU_ANH = re.compile(r"(?:^|[^\w-])(?:img|svg|picture)(?![\w-])")
LOP_LOGO = re.compile(r"[.#](?:[\w-]*[-_])?(?:logo|mark)(?![\w-])")
TOI_DA_BO_CHON = 4096
GIA_TRI_RONG = ("none", "initial", "unset", "inherit", "revert", "")


def _khac_0(gia_tri: str) -> bool:
    for t in re.split(r"[\s/]+", gia_tri.split("!")[0].strip()):
        if not t:
            continue
        m = re.fullmatch(r"([-+]?\d*\.?\d+)[a-z%]*", t)
        if m:
            if float(m.group(1)) != 0:
                return True
        elif t not in GIA_TRI_RONG:
            return True  # var(), calc() ... - coi như khác 0
    return False


def _khoi_style(van_ban: str) -> str:
    """Nội dung các khối <style>...</style>; quét tuyến tính bằng str.find (không regex lười - chặn ReDoS)."""
    thap = van_ban.lower()
    phan = []
    i = 0
    while True:
        a = thap.find("<style", i)
        if a < 0:
            break
        b = thap.find(">", a)
        if b < 0:
            break
        c = thap.find("</style", b)
        if c < 0:
            phan.append(van_ban[b + 1:])
            break
        phan.append(van_ban[b + 1:c])
        i = c + 7
    return "\n".join(phan)


def _bo_chu_thich(van_ban: str) -> str:
    phan = []
    i = 0
    while True:
        a = van_ban.find("/*", i)
        if a < 0:
            phan.append(van_ban[i:])
            break
        phan.append(van_ban[i:a])
        b = van_ban.find("*/", a + 2)
        if b < 0:
            break  # chú thích không đóng: bỏ tới hết tệp
        i = b + 2
    return "".join(phan)


def _cac_khoi_css(van_ban: str):
    """(bộ chọn, thân) của mỗi khối không lồng - tương đương ([^{};]+){([^{}]*)} nhưng tuyến tính theo độ dài tệp."""
    bat_dau = 0
    mo = -1
    bo_chon = ""
    for m in re.finditer(r"[{};]", van_ban):
        k, vt = m.group(), m.start()
        if k == "{":
            bo_chon = van_ban[bat_dau:vt]
            mo = vt
            bat_dau = vt + 1
        elif k == ";":
            bat_dau = vt + 1
        else:
            if mo >= 0 and bo_chon.strip():
                yield bo_chon[-TOI_DA_BO_CHON:], van_ban[mo + 1:vt]
            mo = -1
            bat_dau = vt + 1


def kiem_css(p: Path) -> list[str]:
    van_ban = doc_tep(p).decode("utf-8", "replace")
    if p.suffix.lower() in DUOI_STYLE:
        van_ban = _khoi_style(van_ban)
    van_ban = _bo_chu_thich(van_ban)
    loi = []
    for bo_chon, khoi in _cac_khoi_css(van_ban):
        kb: dict[str, str] = {}
        for phan in khoi.split(";"):
            if ":" in phan:
                k, v = phan.split(":", 1)
                kb[k.strip().lower()] = v.strip().lower()
        if not kb:
            continue
        for sel in bo_chon.split(","):
            sel = " ".join(sel.lower().split())
            if not sel or sel.startswith("@") or not KHOA_LOGO.search(sel):
                continue
            cuoi = re.split(r"\s*[\s>+~]\s*", sel)[-1]
            la_anh = bool(PHAN_TU_ANH.search(cuoi))
            la_lop = bool(LOP_LOGO.search(cuoi))
            if not (la_anh or la_lop):
                continue
            vi_pham = []
            for k in ("clip-path", "mask", "mask-image", "-webkit-mask", "-webkit-mask-image"):
                if k in kb and kb[k].split("!")[0].strip() not in GIA_TRI_RONG:
                    vi_pham.append(k)
            if kb.get("clip", "auto").split("!")[0].strip() not in ("auto", *GIA_TRI_RONG):
                vi_pham.append("clip")
            if kb.get("object-fit", "").startswith("cover"):
                vi_pham.append("object-fit: cover")
            tran = " ".join(kb.get(k, "") for k in ("overflow", "overflow-x", "overflow-y"))
            bo_goc = [k for k, v in kb.items() if k.endswith("radius") and k.startswith("border") and _khac_0(v)]
            if bo_goc and (la_anh or re.search(r"\b(hidden|clip)\b", tran)):
                vi_pham.append(bo_goc[0])
            if vi_pham:
                loi.append(f"bộ chọn '{sel}' đặt {', '.join(vi_pham)} lên logo - cắt mất góc/nét logo trong suốt "
                           "(mục 15.2 điểm 2)")
    return loi


# ---------------------------------------------------------------- SVG

def _ten(the: str) -> str:
    return the.rsplit("}", 1)[-1]


def _so(v: str | None, mac_dinh: float | None = None) -> float | None:
    if v is None:
        return mac_dinh
    m = re.match(r"\s*([-+]?\d*\.?\d+(?:[eE][-+]?\d+)?)\s*(px)?\s*$", v)
    return float(m.group(1)) if m else mac_dinh


def _style(el) -> dict[str, str]:
    kq = {}
    for phan in (el.get("style") or "").split(";"):
        if ":" in phan:
            k, v = phan.split(":", 1)
            kq[k.strip()] = v.strip()
    return kq


def _an(el) -> bool:
    """Phần tử (hoặc nhóm) vô hình/bán trong suốt - nội dung bên trong không thể là nền đục."""
    st = _style(el)
    v = _so(st.get("opacity", el.get("opacity")), 1.0)
    if v is not None and v < 0.999:
        return True
    return st.get("display") == "none" or el.get("display") == "none" or \
        st.get("visibility") == "hidden" or el.get("visibility") == "hidden"


def _to_duc(el, ke_thua: str | None = None) -> bool:
    st = _style(el)
    fill = st.get("fill", el.get("fill"))
    if fill is None:
        if el.get("class"):
            return False  # màu từ class/<style> - không kết luận
        fill = ke_thua or "black"
    fill = fill.strip().lower()
    if fill in ("none", "transparent") or re.fullmatch(r"rgba\(.*,\s*0(\.0*)?\s*\)", fill):
        return False
    for k in ("opacity", "fill-opacity"):
        v = _so(st.get(k, el.get(k)), 1.0)
        if v is not None and v < 0.999:
            return False
    if st.get("display") == "none" or el.get("display") == "none" or el.get("visibility") == "hidden":
        return False
    return True


def _hop_path(d: str):
    """Hộp bao của path chỉ gồm đoạn thẳng M/L/H/V/Z (tuyệt đối/tương đối); lệnh khác ⇒ None (không kết luận)."""
    if re.search(r"[^MLHVZmlhvz0-9eE.,+\-\s]", d):
        return None
    xs, ys = [], []
    x = y = 0.0
    dau_x = dau_y = 0.0
    for lenh, so in re.findall(r"([MLHVZmlhvz])([^MLHVZmlhvz]*)", d):
        n = [float(t) for t in re.findall(r"[-+]?\d*\.?\d+(?:[eE][-+]?\d+)?", so)]
        tuong_doi = lenh.islower()
        L = lenh.upper()
        if L == "Z":
            x, y = dau_x, dau_y  # đóng đường con: điểm hiện tại về đầu đường con
        elif L in "ML":
            for i in range(0, len(n) - 1, 2):
                x, y = (x + n[i], y + n[i + 1]) if tuong_doi else (n[i], n[i + 1])
                if L == "M" and i == 0:
                    dau_x, dau_y = x, y
                xs.append(x)
                ys.append(y)
        elif L == "H":
            for v in n:
                x = x + v if tuong_doi else v
                xs.append(x)
                ys.append(y)
        elif L == "V":
            for v in n:
                y = y + v if tuong_doi else v
                xs.append(x)
                ys.append(y)
    if not xs:
        return None
    return min(xs), min(ys), max(xs), max(ys)


def kiem_svg(p: Path) -> list[str]:
    noi_dung = doc_tep(p)
    soat = expat.ParserCreate()

    def _cam_doctype(*_a):
        raise KhongDocDuoc("SVG có DOCTYPE - từ chối phân tích (chặn thực thể/XXE)")

    soat.StartDoctypeDeclHandler = _cam_doctype
    soat.EntityDeclHandler = _cam_doctype
    try:
        soat.Parse(noi_dung, True)
    except expat.ExpatError as e:
        raise KhongDocDuoc(f"SVG hỏng: {e}") from None
    try:
        goc = ET.fromstring(noi_dung)
    except ET.ParseError as e:
        raise KhongDocDuoc(f"SVG hỏng: {e}") from None
    loi = []
    tat_ca = list(goc.iter())
    if any(_ten(e.tag) in ("text", "tspan", "textPath") for e in tat_ca):
        loi.append("có chữ (<text>) trong logo - đặt tên sản phẩm bằng chữ giao diện cạnh logo")
    if any(_ten(e.tag) == "image" for e in tat_ca):
        loi.append("nhúng ảnh raster (<image>) - logo giao diện phải là vector")

    vb = (goc.get("viewBox") or "").replace(",", " ").split()
    if len(vb) == 4:
        try:
            vx, vy, vw, vh = (float(t) for t in vb)
        except ValueError:
            raise KhongDocDuoc("viewBox không phải số") from None
    else:
        vx = vy = 0.0
        vw = _so(goc.get("width")) or 0.0
        vh = _so(goc.get("height")) or 0.0
    if vw > 0 and vh > 0:
        bo_qua = {"defs", "clipPath", "mask", "symbol", "pattern", "linearGradient", "radialGradient", "filter",
                  "style", "title", "desc", "metadata"}

        def hinh_dau(el, ke_thua, sau):
            if sau > 32:
                return None  # lồng quá sâu - không kết luận
            for con in el:
                t = _ten(con.tag)
                if t in bo_qua:
                    continue
                if t == "g":
                    if con.get("transform") or _an(con):
                        return None  # biến đổi/nhóm vô hình - không kết luận
                    # fill của <g> (kể cả "none" kiểu Sketch/Figma) chỉ là giá trị kế thừa; con tự có fill thì dùng của con
                    kq = hinh_dau(con, _style(con).get("fill", con.get("fill", ke_thua)), sau + 1)
                    if kq is not False:
                        return kq
                    continue
                if t == "svg":
                    return None  # <svg> lồng - không kết luận
                if t in ("rect", "path", "circle", "ellipse", "polygon", "polyline", "line", "use"):
                    return (con, ke_thua)
            return False

        kq = hinh_dau(goc, goc.get("fill"), 0)
        el, ke = kq if isinstance(kq, tuple) else (None, None)
        if el is not None and _to_duc(el, ke) and not el.get("transform"):
            t = _ten(el.tag)
            hop = None
            if t == "rect":
                x0, y0 = _so(el.get("x"), 0.0), _so(el.get("y"), 0.0)
                w = el.get("width", "")
                h = el.get("height", "")
                ww = vw if w.strip() == "100%" else _so(w)
                hh = vh if h.strip() == "100%" else _so(h)
                if None not in (x0, y0, ww, hh):
                    hop = (x0, y0, x0 + ww, y0 + hh)
            elif t == "path":
                hop = _hop_path(el.get("d") or "")
            if hop:
                phu_x = max(0.0, min(hop[2], vx + vw) - max(hop[0], vx)) / vw
                phu_y = max(0.0, min(hop[3], vy + vh) - max(hop[1], vy)) / vh
                if phu_x * phu_y >= PHU_NEN:
                    loi.append("hình đầu tiên là khối tô đục phủ cả khung - còn nền, xoá lớp nền")
    return loi


# ---------------------------------------------------------------- chạy

def la_ngoai_le(rel: PurePosixPath, them: list[str]) -> bool:
    ten = rel.name.lower()
    if any(fnmatch.fnmatch(ten, m) for m in MAU_NGOAI_LE):
        return True
    if any(fnmatch.fnmatch(phan, m) for phan in rel.parts[:-1] for m in THU_MUC_NGOAI_LE):
        return True
    return khop_bo_qua(rel, them)


def khop_bo_qua(rel: PurePosixPath, them: list[str]) -> bool:
    return any(fnmatch.fnmatch(str(rel), m) for m in them)


def loai_vung_an_toan(rel: PurePosixPath) -> str | None:
    """Icon raster có mặt nạ hệ điều hành (mục 15.2 điểm 3); SVG/XML không kiểm bằng máy."""
    ten = rel.name.lower()
    if rel.suffix.lower() == ".svg":
        return None
    if any(fnmatch.fnmatch(ten, m) for m in MAU_MASKABLE):
        return "maskable"
    if any(fnmatch.fnmatch(ten, m) for m in MAU_ADAPTIVE):
        return "adaptive"
    return None


def gom_tep(duong_dan: list[str], duoi: set[str] = DUOI) -> tuple[list[Path], int]:
    tep = []
    lien_ket = 0
    for d in duong_dan:
        p = Path(d)
        if p.is_symlink():
            lien_ket += 1
            continue
        if p.is_file():
            tep.append(p)
        elif p.is_dir():
            for goc, thu_muc, ten in os.walk(p):
                thu_muc[:] = sorted(t for t in thu_muc if t not in THU_MUC_BO)
                for t in sorted(ten):
                    q = Path(goc) / t
                    if q.suffix.lower() not in duoi:
                        continue
                    if stat.S_ISREG(os.lstat(q).st_mode):
                        tep.append(q)
                    else:
                        lien_ket += 1
        else:
            raise SystemExit(f"LỖI: không có tệp/thư mục {d}")
    return tep, lien_ket


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(
        description="Dò logo giao diện còn nền màu, chữ thừa, bị cắt mất nét (BRAND_ASSETS.md mục 15.1-15.2).")
    ap.add_argument("duong_dan", nargs="*")
    ap.add_argument("--min-px", type=int, default=512)
    ap.add_argument("--bo-qua", action="append", default=[], metavar="MẪU")
    ap.add_argument("--css", action="append", default=[], metavar="ĐƯỜNG_DẪN",
                    help="tệp/thư mục CSS (và khối <style>) để dò bo góc/cắt logo")
    a = ap.parse_args(argv)
    if a.min_px < 1:
        ap.error("--min-px phải >= 1")
    if not a.duong_dan and not a.css:
        ap.error("cần ít nhất một ĐƯỜNG_DẪN hoặc --css")
    try:
        tep, lien_ket = gom_tep(a.duong_dan)
        tep_css, lien_ket_css = gom_tep(a.css, DUOI_CSS | DUOI_STYLE)
    except SystemExit as e:
        print(e, file=sys.stderr)
        return 2
    lien_ket += lien_ket_css
    vi_pham = khong_doc = bo = da_kiem = vung = css_da_kiem = 0
    viec = [(p, "css") for p in tep_css] + [(p, "anh") for p in tep]
    for p, loai in viec:
        rel = PurePosixPath(p.as_posix().removeprefix("./") or p.name)
        if khop_bo_qua(rel, a.bo_qua):
            bo += 1
            continue
        kieu_vung = loai_vung_an_toan(rel) if loai == "anh" else None
        if loai == "anh" and not kieu_vung and la_ngoai_le(rel, a.bo_qua):
            bo += 1
            continue
        try:
            if loai == "css":
                loi = kiem_css(p)
                css_da_kiem += 1
            elif kieu_vung:
                loi = kiem_vung_an_toan(p, kieu_vung)
                vung += 1
            else:
                loi = kiem_svg(p) if p.suffix.lower() == ".svg" else kiem_raster(p, a.min_px)
        except (KhongDocDuoc, OSError, struct.error, ValueError, RecursionError, MemoryError, zlib.error) as e:
            print(f"LỖI {p}: không đọc được - {e}")
            khong_doc += 1
            continue
        da_kiem += 1
        for dong in loi:
            print(f"LỖI {p}: {dong}")
        vi_pham += bool(loi)
    if lien_ket:
        print(f"LƯU Ý: bỏ qua {lien_ket} symlink/tệp không phải tệp thường (không đọc theo liên kết).")
    if bo:
        print(f"LƯU Ý: bỏ qua {bo} tệp (icon hệ điều hành/cửa hàng theo mục 15.1 điểm 1, hoặc khớp --bo-qua).")
    n_css = css_da_kiem
    kem = f" (gồm {vung} icon có mặt nạ)" if vung else ""
    css = f" + {n_css} tệp CSS" if n_css else ""
    print(f"Đã kiểm {da_kiem - n_css} logo{kem}{css}: {vi_pham} vi phạm, {khong_doc} không đọc được "
          "(BRAND_ASSETS.md mục 15.1-15.2).")
    if khong_doc:
        return 2
    return 1 if vi_pham else 0


if __name__ == "__main__":
    sys.exit(main())
