#!/usr/bin/env python3
"""Spike P0-2: chấm điểm báo cáo của các engine trên bộ dữ liệu giả (chỉ in số đếm, không in giá trị).

Dùng: python3 -I evaluate.py <truth.json> b=<b.json> gitleaks=<gl.json> kingfisher=<kf.json>
"""
import json
import sys
from collections import defaultdict


def load(kind, path):
    data = json.load(open(path))
    out = set()
    if kind == "b":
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
    for arg in sys.argv[2:]:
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


if __name__ == "__main__":
    main()
