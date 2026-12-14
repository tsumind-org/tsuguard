#!/usr/bin/env bash
# mau-giao-dien.sh - dua tep HTML mau giao dien vao thu muc Downloads va mo bang trinh duyet mac dinh.
# Quy uoc: docs/AGENT_PROTOCOL.md muc 6.5 diem 4a (hoi chu du an ve giao dien => mot tep HTML chua MOI mau).
#
# Cach dung:
#   mau-giao-dien.sh <tep.html> [ten-chu-de]   chep vao Downloads (ten tsumind-mau-<repo>-<chu-de>-YYYYMMDD-HHmm.html) roi mo
#   mau-giao-dien.sh --khung <tep.html>        tao tep moi tu khung templates/mau-giao-dien/khung.html de agent dien mau
#   mau-giao-dien.sh --don [repo]              xoa cac tep mau cua repo (mac dinh: repo hien tai) trong Downloads
#   mau-giao-dien.sh --thu-muc                 in thu muc Downloads se dung
# Bien moi truong: TSU_MAU_KHONG_MO=1 chi chep, khong mo trinh duyet (CI, kiem thu).
# Thoat: 0 dat, 2 sai tham so, 3 tep khong hop le (khong phai HTML hoac co tai nguyen mang).
set -euo pipefail

goc_bo_quy_uoc="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

loi() { printf 'mau-giao-dien: %s\n' "$*" >&2; }

thu_muc_downloads() {
  local p=""
  if command -v powershell.exe >/dev/null 2>&1 && command -v wslpath >/dev/null 2>&1; then
    # Thu muc Downloads that cua Windows (co the da doi vi tri), du phong %USERPROFILE%\Downloads.
    p="$(powershell.exe -NoProfile -NonInteractive -Command \
      "\$d=(New-Object -ComObject Shell.Application).NameSpace('shell:Downloads').Self.Path; if(-not \$d){\$d=Join-Path \$env:USERPROFILE 'Downloads'}; [Console]::Out.Write(\$d)" \
      2>/dev/null | tr -d '\r')" || p=""
    if [ -n "$p" ]; then
      p="$(wslpath -u "$p" 2>/dev/null)" || p=""
    fi
  fi
  if [ -z "$p" ] || [ ! -d "$p" ]; then
    if command -v xdg-user-dir >/dev/null 2>&1; then p="$(xdg-user-dir DOWNLOAD 2>/dev/null || true)"; fi
    [ -n "$p" ] && [ -d "$p" ] || p="$HOME/Downloads"
    mkdir -p "$p"
  fi
  printf '%s' "$p"
}

ten_repo() {
  local r
  r="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
  basename "$r" | tr '[:upper:]' '[:lower:]' | sed 's/[^a-z0-9-]/-/g'
}

mo_tep() {
  local f="$1"
  [ "${TSU_MAU_KHONG_MO:-0}" = "1" ] && return 0
  if command -v wslpath >/dev/null 2>&1 && command -v explorer.exe >/dev/null 2>&1; then
    # explorer.exe luon tra ma 1 du da mo thanh cong - bo qua ma thoat.
    (cd "$(dirname "$f")" && explorer.exe "$(wslpath -w "$f")") >/dev/null 2>&1 || true
  elif command -v wslview >/dev/null 2>&1; then
    wslview "$f" >/dev/null 2>&1 || true
  elif command -v xdg-open >/dev/null 2>&1; then
    xdg-open "$f" >/dev/null 2>&1 &
  else
    loi "khong tim thay cach mo trinh duyet - mo tay: $f"
  fi
}

kiem_tep() {
  local f="$1"
  [ -f "$f" ] || { loi "khong co tep: $f"; exit 3; }
  grep -qi '<html' "$f" || { loi "khong phai tep HTML: $f"; exit 3; }
  # Mau phai tu chua, chay offline: cam tai nguyen mang (CDN, phong web, anh ngoai, fetch).
  if grep -nEi '(src|href)[[:space:]]*=[[:space:]]*["'"'"']?(https?:)?//|@import[[:space:]]+url\([[:space:]]*["'"'"']?(https?:)?//|fetch\(|XMLHttpRequest|WebSocket|sendBeacon|<form[^>]*action' "$f" >&2; then
    loi "tep mau co tai nguyen/goi mang (dong tren) - mau phai tu chua, khong mang"
    exit 3
  fi
}

case "${1:-}" in
  ""|-h|--help)
    sed -n '2,11p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
    [ -n "${1:-}" ] && exit 0 || exit 2
    ;;
  --thu-muc)
    thu_muc_downloads; echo
    ;;
  --khung)
    [ -n "${2:-}" ] || { loi "thieu duong dan tep moi"; exit 2; }
    [ -e "$2" ] && { loi "tep da ton tai: $2"; exit 2; }
    cp "$goc_bo_quy_uoc/templates/mau-giao-dien/khung.html" "$2"
    echo "$2"
    ;;
  --don)
    repo="${2:-$(ten_repo)}"
    dl="$(thu_muc_downloads)"
    n=0
    for f in "$dl"/tsumind-mau-"$repo"-*.html; do
      [ -e "$f" ] || continue
      rm -f -- "$f"; n=$((n + 1))
    done
    echo "da xoa $n tep mau cua $repo trong $dl"
    ;;
  -*)
    loi "tham so khong ro: $1"; exit 2
    ;;
  *)
    nguon="$1"
    kiem_tep "$nguon"
    chu_de="${2:-$(basename "$nguon" .html)}"
    chu_de="$(printf '%s' "$chu_de" | tr '[:upper:]' '[:lower:]' | sed 's/[^a-z0-9-]/-/g; s/--*/-/g; s/^-//; s/-$//')"
    [ -n "$chu_de" ] || chu_de="giao-dien"
    dl="$(thu_muc_downloads)"
    dich="$dl/tsumind-mau-$(ten_repo)-$chu_de-$(date +%Y%m%d-%H%M).html"
    cp -- "$nguon" "$dich"
    chmod 644 "$dich" 2>/dev/null || true
    mo_tep "$dich"
    echo "$dich"
    ;;
esac
