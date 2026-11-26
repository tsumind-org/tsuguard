#!/usr/bin/env python3
"""Bộ chấm điểm Tsu Guard: độ phủ/báo nhầm trên bộ dữ liệu giả (chỉ in số đếm, không in giá trị).

Dùng: python3 -I evaluate.py <truth.json> tsuguard=<tg.json> gitleaks=<gl.json> [--gate]
--gate: mã thoát 1 nếu tsuguard dưới ngưỡng ADR-0004 mục 6 (độ phủ >= 98 %, 0 báo nhầm âm tính).
"""
import json
import sys
from collections import defaultdict


def load(kind, path):
    data = json.load(open(path))
    out = set()
    if kind == "tsuguard":
        for f in data["report"]["findings"]:
            out.add((f["path"], f["line"]))
    elif kind == "b":
        for f in data:
            out.add((f["file"], f["line"]))
    elif kind == "gitleaks":
        for f in data:
            out.add((f["File"].lstrip("./"), f["StartLine"]))
    elif kind == "kingfisher":
        for f in data.get("findings", []):
            v = f["finding"].get("validation", {}).get("status", "")
            if v not in ("", "Not Attempted", "Skipped"):
                print(f"  CẢNH BÁO kingfisher có xác minh mạng: {v}", file=sys.stderr)
            out.add((f["finding"]["path"].lstrip("./"), f["finding"]["line"]))
    return out


def main():
    truth = json.load(open(sys.argv[1]))
    planted = truth["planted"]
    truth_set = {(p["file"], p["line"]) for p in planted}
    types = sorted({p["type"] for p in planted})
    engines = {}
    gate = "--gate" in sys.argv
    for arg in [a for a in sys.argv[2:] if a != "--gate"]:
        name, path = arg.split("=", 1)
        engines[name] = load(name, path)
    header = f"{'loại':<22}" + "".join(f"{n:>12}" for n in engines)
    print(header)
    totals = defaultdict(int)
    for t in types:
        items = [p for p in planted if p["type"] == t]
        row = f"{t:<22}"
        for n, found in engines.items():
            hit = sum(1 for p in items if (p["file"], p["line"]) in found)
            totals[n] += hit
            row += f"{hit:>7}/{len(items):<4}"
        print(row)
    print("-" * len(header))
    print(f"{'ĐỘ PHỦ (recall)':<22}" + "".join(f"{totals[n] / len(planted):>12.1%}" for n in engines))
    for n, found in engines.items():
        fp_neg = sum(1 for f, _ in found if f.startswith("negative/"))
        fp_planted = sum(1 for k in found if k[0].startswith("planted/") and k not in truth_set)
        tp = totals[n]
        precision = tp / max(1, tp + fp_neg + fp_planted)
        print(
            f"{n}: báo nhầm dòng âm tính {fp_neg}/{truth['negative_lines']}, "
            f"báo nhầm dòng khác trong tệp có mẫu {fp_planted}, độ chính xác {precision:.1%}"
        )
        if gate and n == "tsuguard":
            recall = tp / len(planted)
            if recall < 0.98 or fp_neg > 0:
                print(f"KHÔNG ĐẠT ngưỡng ADR-0004: độ phủ {recall:.1%} (cần >= 98 %), báo nhầm {fp_neg} (cần 0)")
                sys.exit(1)
            print(f"ĐẠT ngưỡng ADR-0004: độ phủ {recall:.1%}, báo nhầm 0")


if __name__ == "__main__":
    main()
