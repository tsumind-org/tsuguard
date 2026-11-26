#!/usr/bin/env bash
# Bộ chấm điểm Tsu Guard (ADR-0004 mục 6). Không in giá trị secret; bộ dữ liệu giả sinh NGOÀI repo.
#
#   tests/bench/run.sh [thư-mục-làm-việc]      # mặc định: thư mục tạm mới
#   SPEED_DIR=<thư mục lớn> tests/bench/run.sh  # đo tốc độ (mặc định ~/.cargo/registry/src)
#
# Mã thoát 1 nếu không đạt ngưỡng độ phủ/báo nhầm.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
WORK="${1:-$(mktemp -d)}"
SPEED_DIR="${SPEED_DIR:-$HOME/.cargo/registry/src}"
BIN="$ROOT/target/release/tsuguard"
export TSUGUARD_HOME="$WORK/home"   # khoá vân tay riêng cho lần đo

(cd "$ROOT" && cargo build -q --release -p tsuguard)
echo "== Kích thước CLI: $(stat -c %s "$BIN") byte (ngưỡng 10 MB)"

rm -rf "$WORK/corpus"
python3 -I "$ROOT/tests/bench/gen_corpus.py" "$WORK/corpus" 40
"$BIN" scan "$WORK/corpus" --json --min-severity info > "$WORK/tg.json" || true
ARGS=("tsuguard=$WORK/tg.json")
if command -v gitleaks >/dev/null; then
  (cd "$WORK/corpus" && gitleaks dir . --no-banner --redact --report-format json \
    --report-path "$WORK/gl.json" --exit-code 0 >/dev/null 2>&1)
  ARGS+=("gitleaks=$WORK/gl.json")
fi
python3 -I "$ROOT/tests/bench/evaluate.py" "$WORK/corpus-truth.json" "${ARGS[@]}" --gate

# Hook pre-commit: mã thật (crate regex-automata trong cache cargo) + tài liệu, mã của repo; 30 lần mỗi cỡ.
SRC="$(ls -d "$HOME"/.cargo/registry/src/*/regex-automata-0.4.* 2>/dev/null | head -1)"
hook_latency() {  # $1 = nhãn, các tham số sau = thư mục chép vào repo staged
  local label="$1"; shift
  local repo="$WORK/staged-${label%% *}"; rm -rf "$repo"; mkdir -p "$repo"; git -C "$repo" init -q
  local n=0; for d in "$@"; do n=$((n + 1)); cp -r "$d" "$repo/d$n"; done
  git -C "$repo" add -A
  echo "== Hook pre-commit $label: staged $(git -C "$repo" diff --cached | wc -c) byte, 30 lần"
  python3 -I - "$BIN" "$repo" <<'PY'
import subprocess, sys, time
bin_, repo = sys.argv[1], sys.argv[2]
ts = []
for _ in range(30):
    t = time.perf_counter()
    subprocess.run([bin_, "scan", "--staged", "--json"], cwd=repo, stdout=subprocess.DEVNULL)
    ts.append((time.perf_counter() - t) * 1000)
ts.sort()
print(f"   p50 {ts[14]:.0f} ms, p95 {ts[28]:.0f} ms, max {ts[-1]:.0f} ms")
PY
}
hook_latency "1MB (ngưỡng p95 <= 300 ms)" "$SRC/src/util" "$ROOT/docs" "$ROOT/crates"
hook_latency "3MB (tham khảo)" "$SRC/src" "$ROOT/docs" "$ROOT/crates"

if [[ -d "$SPEED_DIR" ]]; then
  echo "== Tốc độ trên $SPEED_DIR (lần 1 làm nóng cache, đo lần 2)"
  "$BIN" scan "$SPEED_DIR" --json --min-severity info > /dev/null || true
  /usr/bin/time -f "%e s, RAM đỉnh %M KB" "$BIN" scan "$SPEED_DIR" --json --min-severity info \
    > "$WORK/speed.json" 2> "$WORK/time.txt" || true
  python3 -I - "$WORK/speed.json" "$WORK/time.txt" <<'PY'
import json, sys
r = json.load(open(sys.argv[1]))
s = r["report"]["stats"]
el = r["elapsed_s"]
print(f"{s['files']} tệp, {s['bytes']/1e6:.0f} MB văn bản, quét {el:.2f} s => {s['bytes']/1e6/el:.0f} MB/s "
      f"(ngưỡng 100); {len(r['report']['findings'])} phát hiện; {open(sys.argv[2]).read().strip().splitlines()[-1]}")
PY
fi
echo "== Kết quả trong $WORK"
