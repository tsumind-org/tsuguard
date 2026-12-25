#!/usr/bin/env bash
# check-phieu.sh - cổng 5k (ADR-0017, NAMING_CONVENTION.md mục 19): mã phiếu cấp phát toàn hệ.
#
# Vỏ .sh gọi `tsu-phieu.py kiem` nằm cùng thư mục - vỏ .sh đi qua mọi bản sync-standards.sh từ v12.1.1 (bài học phiếu LO5);
# tsu-phieu.py tới repo con từ bản sync >= 13.10.1. Thiếu tsu-phieu.py ⇒ thoát 2 (không kiểm được).
# Mã thoát giữ nguyên bản Python: 0 đạt, 1 TRƯỢT, 2 không kiểm được, 3 chỉ LƯU Ý.
# Chạy: bash scripts/check-phieu.sh [--root DIR]
set -u
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
command -v python3 >/dev/null 2>&1 || { echo "LƯU Ý: thiếu python3 - bỏ qua cổng 5k"; exit 2; }
[[ -f "$here/tsu-phieu.py" ]] || { echo "LƯU Ý: thiếu $here/tsu-phieu.py - chạy lại ./scripts/sync-standards.sh"; exit 2; }
exec python3 -I -X utf8 "$here/tsu-phieu.py" kiem "$@"
