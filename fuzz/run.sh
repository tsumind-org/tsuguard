#!/usr/bin/env bash
# Chạy các target fuzz song song, mỗi target $1 giây (mặc định 3600). Log ở fuzz/logs/.
set -u
cd "$(dirname "$0")"
T=${1:-3600}
# Phase PN thêm 4 target: ipc_request, history_line, repo_config, key_header (mã mới đọc dữ liệu không tin cậy).
# Phase P7 thêm 4 target: bộ đọc phần cập nhật (update_*) và JSON hook Claude; hạt giống ở fuzz/seeds/<target>/ (có trong git).
# Phase PD thêm archive_list (mục lục ZIP/tar trên ổ rời). Phase PK1 thêm 3 target `.tsubak` (từ KN-0005: crate `tsubak` của tsulink ghim commit).
TARGETS=${TARGETS:-"scan_bytes rules_toml parse_patch ipc_request history_line repo_config key_header archive_list tsubak_open tsubak_inner tsubak_payload update_jws update_manifest update_release claude_hook"}
mkdir -p logs
declare -A PID
for t in $TARGETS; do
  mkdir -p "corpus/$t"
  # Thư mục đầu nhận đầu vào mới, thư mục hạt giống chỉ được đọc.
  nguon=("corpus/$t")
  if [ -d "seeds/$t" ]; then nguon+=("seeds/$t"); fi
  cargo "+${RUST_NIGHTLY:-nightly}" fuzz run -O -a "$t" "${nguon[@]}" -- -max_total_time="$T" -max_len=65536 -timeout=10 -rss_limit_mb=2048 \
    > "logs/$t.log" 2>&1 &
  PID[$t]=$!
done
hong=0
for t in $TARGETS; do
  ma=0
  wait "${PID[$t]}" || ma=$?
  printf '%s: ' "$t"
  grep -E 'Done [0-9]+ runs|ERROR|crash-|deadly signal|timeout' "logs/$t.log" | tail -1 || true
  # Chỉ đạt khi chạy hết giờ và không có báo lỗi: build hỏng hay crash đều không có dòng "Done".
  if [ "$ma" != 0 ] || ! grep -qE 'Done [0-9]+ runs' "logs/$t.log" || grep -qE 'ERROR: |deadly signal' "logs/$t.log"; then
    echo "  KHÔNG ĐẠT (mã thoát $ma)"
    hong=1
  fi
done
exit "$hong"
