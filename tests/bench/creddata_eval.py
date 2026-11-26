#!/usr/bin/env python3
"""Chấm điểm trên CredData: precision/recall/F1 theo dòng metadata (chỉ in số đếm, không in giá trị).

Đơn vị là một dòng metadata (tệp, LineStart..LineEnd, nhãn). Nhãn T = secret thật; F và X = không phải secret.
Một dòng metadata coi là "bị báo" nếu công cụ báo ít nhất một dòng trong khoảng LineStart..LineEnd của tệp đó.

- TP: dòng T bị báo. FN: dòng T không bị báo. FP (có nhãn): dòng F/X bị báo.
- "nghiêm" cộng thêm vào FP mọi dòng công cụ báo mà metadata không đánh dấu (giống cách bộ benchmark của CredData coi
  phát hiện ngoài metadata là báo nhầm). "có nhãn" chỉ xét các dòng có trong metadata.

Dùng: python3 -I creddata_eval.py <thư mục meta đã lọc> tsuguard=<tg.json> gitleaks=<gl.json>
Đường dẫn trong báo cáo công cụ tương đối với thư mục `data` (đã quét).
"""
import csv
import glob
import json
import sys
from collections import defaultdict


def load_meta(meta_dir):
    rows = []
    for p in sorted(glob.glob(f"{meta_dir}/*.csv")):
        for r in csv.DictReader(open(p, encoding="utf-8")):
            path = r["FilePath"].split("/", 1)[1]  # bỏ tiền tố data/
            rows.append((path, int(r["LineStart"]), int(r["LineEnd"]), r["GroundTruth"] == "T", r["Category"]))
    return rows


def load_tool(kind, path):
    data = json.load(open(path, encoding="utf-8"))
    out = set()
    if kind == "tsuguard":
        for f in data["report"]["findings"]:
            if f["line"] > 0:
                out.add((f["path"], f["line"]))
    elif kind == "gitleaks":
        for f in data:
            out.add((f["File"].removeprefix("./"), f["StartLine"]))
    return out


def score(rows, found):
    by_file = defaultdict(set)
    for p, line in found:
        by_file[p].add(line)
    tp = fn = fp_marked = 0
    covered = set()
    miss_by_cat = defaultdict(int)
    for path, a, b, is_true, cat in rows:
        lines = by_file.get(path, ())
        hit = any(a <= ln <= b for ln in lines)
        for ln in range(a, b + 1):
            covered.add((path, ln))
        if is_true:
            if hit:
                tp += 1
            else:
                fn += 1
                miss_by_cat[cat] += 1
        elif hit:
            fp_marked += 1
    unmarked = sum(1 for k in found if k not in covered)
    return tp, fn, fp_marked, unmarked, miss_by_cat


def f1(tp, fp, fn):
    p = tp / (tp + fp) if tp + fp else 0.0
    r = tp / (tp + fn) if tp + fn else 0.0
    return p, r, (2 * p * r / (p + r) if p + r else 0.0)


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    rows = load_meta(sys.argv[1])
    n_true = sum(1 for r in rows if r[3])
    print(f"metadata: {len(rows)} dòng ({n_true} T, {len(rows) - n_true} F/X), {len({r[0] for r in rows})} tệp")
    print(f"{'công cụ':<10} {'TP':>6} {'FN':>6} {'FP nhãn':>8} {'FP ngoài':>9}  "
          f"{'P/R/F1 có nhãn':>22}  {'P/R/F1 nghiêm':>22}")
    results = {}
    for arg in sys.argv[2:]:
        name, path = arg.split("=", 1)
        tp, fn, fpm, unm, miss = score(rows, load_tool(name, path))
        m = f1(tp, fpm, fn)
        s = f1(tp, fpm + unm, fn)
        results[name] = {"tp": tp, "fn": fn, "fp_marked": fpm, "fp_unmarked": unm,
                         "f1_marked": m[2], "f1_strict": s[2]}
        print(f"{name:<10} {tp:>6} {fn:>6} {fpm:>8} {unm:>9}  "
              f"{m[0]:>6.1%} {m[1]:>6.1%} {m[2]:>6.1%}  {s[0]:>6.1%} {s[1]:>6.1%} {s[2]:>6.1%}")
        top = sorted(miss.items(), key=lambda kv: -kv[1])[:6]
        print(f"{'':<10} bỏ sót nhiều nhất: " + ", ".join(f"{k} {v}" for k, v in top))
    print(json.dumps(results))
    return 0


if __name__ == "__main__":
    sys.exit(main())
