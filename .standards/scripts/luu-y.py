#!/usr/bin/env python3
"""luu-y.py - bảng "Lưu ý đang hiệu lực" ở đầu logs/STATE.md (Phase UB2, AGENT_PROTOCOL mục 2).

Đầu phiên agent chỉ cần bảng này, không phải đọc cả STATE. Cách dùng (chạy ở gốc repo):
  luu-y.py              in bảng
  luu-y.py --kiem       kiểm khuôn: tối đa 6 dòng, mỗi dòng 300 ký tự; nhắc khi STATE quá dài
  luu-y.py --tim <chữ>  tìm (không phân biệt hoa thường) trong STATE, STATE_LUU_TRU, PLAN và mọi phiếu
Mã thoát: 0 đạt/có kết quả, 1 sai khuôn/không thấy, 2 không đọc được. STATE chưa có bảng: --kiem trả 0 kèm LƯU Ý.
"""
import glob
import os
import sys

DAU, CUOI = "<!-- LUU-Y:DAU -->", "<!-- LUU-Y:CUOI -->"
MAX_DONG, MAX_KY_TU, MAX_STATE = 6, 300, 60000


def doc_bang(noi_dung):
    """(các dòng lưu ý, lỗi). Không có bảng: (None, None)."""
    n = noi_dung.count(DAU), noi_dung.count(CUOI)
    if n == (0, 0):
        return None, None
    if n != (1, 1) or noi_dung.index(DAU) > noi_dung.index(CUOI):
        return None, f"cần đúng một cặp {DAU} ... {CUOI}"
    than = [d.strip() for d in noi_dung.split(DAU)[1].split(CUOI)[0].splitlines() if d.strip()]
    if any(not d.startswith("- ") for d in than):
        return None, "mỗi lưu ý phải nằm trọn trên một dòng bắt đầu bằng `- `"
    if len(than) > MAX_DONG:
        return None, f"{len(than)} dòng, tối đa {MAX_DONG}"
    dai = [i for i, d in enumerate(than, 1) if len(d) > MAX_KY_TU]
    if dai:
        return None, f"dòng {', '.join(map(str, dai))} dài quá {MAX_KY_TU} ký tự"
    return than, None


def doc(goc, tep="logs/STATE.md"):
    with open(os.path.join(goc, tep), encoding="utf-8", errors="replace") as f:
        return f.read()


def tim(goc, chu):
    ra = []
    for t in ["logs/STATE.md", "logs/STATE_LUU_TRU.md", *sorted(glob.glob("docs/PLAN*.md", root_dir=goc)),
              *sorted(glob.glob("logs/handover/*.md", root_dir=goc), reverse=True)]:
        if os.path.isfile(os.path.join(goc, t)):
            for i, d in enumerate(doc(goc, t).splitlines(), 1):
                k = d.casefold().find(chu.casefold())
                if k >= 0:
                    ra.append(f"{t}:{i}: {d[max(0, k - 80):k + 160].strip()}")
    return ra


def main(ts):
    goc = os.getcwd()
    if ts[:1] == ["--tim"] and len(ts) == 2 and ts[1].strip():
        ra = tim(goc, ts[1])
        print("\n".join(ra[:40]) or "Không thấy.")
        if len(ra) > 40:
            print(f"... còn {len(ra) - 40} dòng, thu hẹp từ khoá.")
        return 0 if ra else 1
    if ts not in ([], ["--kiem"]):
        print(__doc__, file=sys.stderr)
        return 2
    try:
        nd = doc(goc)
    except OSError as e:
        print(f"LỖI: không đọc được logs/STATE.md ({e.strerror})", file=sys.stderr)
        return 2
    bang, loi = doc_bang(nd)
    if loi:
        print(f"LỖI: bảng lưu ý ở logs/STATE.md: {loi}", file=sys.stderr)
        return 1
    if not ts:
        print("\n".join(bang) if bang else "(không có lưu ý đang hiệu lực)")
        return 0
    if bang is None:
        print("LƯU Ý: logs/STATE.md chưa có bảng lưu ý (AGENT_PROTOCOL mục 2)")
    if len(nd.encode()) > MAX_STATE:
        print(f"LƯU Ý: logs/STATE.md {len(nd.encode()) // 1000} KB, quá {MAX_STATE // 1000} KB - chuyển mục cũ sang logs/STATE_LUU_TRU.md")
    print(f"ĐẠT: {len(bang or [])} lưu ý")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
