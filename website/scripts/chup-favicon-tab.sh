#!/usr/bin/env bash
# Chụp favicon trên tab Edge (Sáng/Tối) cho nghiệm thu PB7 - chạy trong WSL của máy Windows.
# Dựng website, chạy bản xem trước, gọi chup-favicon-tab.ps1 (hồ sơ Edge tạm, chỉ chụp cửa sổ đó), ghi
# docs/anh-nghiem-thu/website/favicon-tab-{sang,toi}.png, rồi tắt bản xem trước.
set -euo pipefail
cd "$(dirname "$0")/.."
PS=/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe
[ -x "$PS" ] || { echo "cần chạy trong WSL của máy Windows" >&2; exit 2; }
CONG=4329
npm run -s build >/dev/null
npx astro preview --host 127.0.0.1 --port "$CONG" >/dev/null 2>&1 &
trap 'npx astro preview stop >/dev/null 2>&1 || true' EXIT
for _ in $(seq 60); do curl -sf -o /dev/null "http://127.0.0.1:$CONG/" && break; sleep 0.5; done
TAM_WIN=$(cd /mnt/c && ./Windows/System32/cmd.exe /c 'echo %TEMP%' | tr -d '\r')
[ -n "$TAM_WIN" ] || { echo 'không đọc được %TEMP% của Windows' >&2; exit 2; }
RA=../docs/anh-nghiem-thu/website
for m in sang toi; do
  # Trang chưa vẽ kịp (máy tải cao) ⇒ script PowerShell thoát khác 0, không ghi ảnh ⇒ thử lại tối đa 3 lần.
  for lan in 1 2 3; do
    if "$PS" -NoProfile -ExecutionPolicy Bypass -File "$(wslpath -w scripts/chup-favicon-tab.ps1)" \
      -Url "http://127.0.0.1:$CONG/" -CheDo "$m" -Ra "$TAM_WIN\\favicon-tab-$m.png" | tr -d '\r'; then break; fi
    [ "$lan" = 3 ] && { echo "chụp $m thất bại 3 lần" >&2; exit 1; }
    echo "thử lại $m (lần $((lan + 1)))" >&2
  done
  mv "$(wslpath "$TAM_WIN")/favicon-tab-$m.png" "$RA/favicon-tab-$m.png"
  chmod 644 "$RA/favicon-tab-$m.png"
done
