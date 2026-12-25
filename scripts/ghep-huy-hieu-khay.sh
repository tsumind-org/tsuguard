#!/usr/bin/env bash
# Sinh lại biểu tượng khay có huy hiệu "bản cũ" (APP_INTEGRITY.md 2.6, ADR-0015 mục 2.2) bằng công cụ CHUNG của bộ quy ước
# (.standards/templates/update-badge/ghep-huy-hieu.mjs). Tái lập: cùng biểu tượng gốc + cùng sharp ⇒ cùng byte.
# Đầu ra commit vào apps/tray/src-tauri/badges/ (khay đổi biểu tượng lúc chạy, KHÔNG ghép lúc chạy).
#
# Cách dùng: scripts/ghep-huy-hieu-khay.sh [--kiem]
#   --kiem   sinh vào thư mục tạm rồi so từng byte với bản đã commit (thoát 1 nếu lệch)
set -euo pipefail

GOC="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ICON="$GOC/assets/brand/app/icon-1024.png"
CONG_CU="$GOC/.standards/templates/update-badge/ghep-huy-hieu.mjs"
DICH="$GOC/apps/tray/src-tauri/badges"
KHOA_SHARP="$GOC/tools/huy-hieu-khay"   # khoá sharp 0.35.5, đúng phiên bản README của bộ biểu tượng chung

[ -f "$ICON" ] || { echo "thiếu biểu tượng gốc: $ICON" >&2; exit 2; }
[ -f "$CONG_CU" ] || { echo "thiếu công cụ ghép (sync bộ quy ước >= 13.14.0): $CONG_CU" >&2; exit 2; }

TAM="$(mktemp -d)"
trap 'rm -rf "$TAM"' EXIT
# sharp cài vào thư mục tạm riêng: công cụ nạp sharp theo package.json của thư mục hiện hành.
cp "$KHOA_SHARP/package.json" "$KHOA_SHARP/package-lock.json" "$TAM/"
(cd "$TAM" && npm ci --ignore-scripts --no-audit --no-fund --silent >/dev/null)

RA="$TAM/ra"
(cd "$TAM" && node "$CONG_CU" --icon "$ICON" --ra "$RA" --ten tray --hc >/dev/null)

# Khay chỉ cần PNG các cỡ khay (16-64) - bỏ ICO/PNG lớn để repo gọn.
GIU=()
for muc in warning critical warning-hc critical-hc; do
  for n in 16 20 24 32 48 64; do GIU+=("tray-$muc-$n.png"); done
done

if [ "${1:-}" = "--kiem" ]; then
  loi=0
  for f in "${GIU[@]}"; do
    if ! cmp -s "$RA/$f" "$DICH/$f"; then echo "LỆCH: $f" >&2; loi=1; fi
  done
  [ "$loi" = 0 ] && echo "Biểu tượng huy hiệu khay khớp từng byte (${#GIU[@]} tệp)."
  exit "$loi"
fi

mkdir -p "$DICH"
rm -f "$DICH"/tray-*.png
for f in "${GIU[@]}"; do
  [ -f "$RA/$f" ] || { echo "công cụ không sinh $f (đổi tên đầu ra?)" >&2; exit 3; }
  cp "$RA/$f" "$DICH/$f"
done
echo "Đã ghi ${#GIU[@]} tệp vào ${DICH#"$GOC"/}"
