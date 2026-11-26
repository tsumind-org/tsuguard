#!/usr/bin/env bash
# Chạy 3 target fuzz song song, mỗi target $1 giây (mặc định 3600). Log ở fuzz/logs/.
set -u
cd "$(dirname "$0")"
T=${1:-3600}
for t in scan_bytes rules_toml parse_patch; do
  cargo +nightly fuzz run -O "$t" -- -max_total_time="$T" -max_len=65536 -timeout=10 -rss_limit_mb=2048 \
    > "logs/$t.log" 2>&1 &
done
wait
for t in scan_bytes rules_toml parse_patch; do
  printf '%s: ' "$t"; grep -E 'Done [0-9]+ runs|ERROR|crash-|deadly signal|timeout' "logs/$t.log" | tail -1
done
