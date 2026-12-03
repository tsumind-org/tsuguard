#!/usr/bin/env bash
# Đo mạng Phase PE (ADR-0008 bộ quy ước, ADR-0013): mọi lệnh Tsu Guard KHÔNG ra mạng, trừ `update check|install` chỉ tới
# `UPDATE_HOSTS` (E1/E2); ở "chế độ máy bay" mọi lệnh vẫn chạy như khi có mạng. Không cần admin, không cắt mạng của máy.
#
#   scripts/do-mang.sh linux      Bản Linux/WSL trong namespace mạng riêng (`unshare -rn`): MỌI địa chỉ IP định tuyến về `lo`
#                                 ⇒ đếm gói `lo` trước/sau từng lệnh là phép đo ĐẦY ĐỦ (không phụ thuộc proxy, kể cả DNS);
#                                 bẫy DNS/TCP ghi đích. Không ra được Internet = chế độ máy bay thật.
#   scripts/do-mang.sh windows    `tsuguard.exe` gốc: proxy ghi nhật ký (`chan` = máy bay giả lập, `noi` = chỉ E1/E2) + lấy
#                                 mẫu `Get-NetTCPConnection` của tiến trình (bắt kết nối không đi qua proxy).
#   scripts/do-mang.sh khay [GIÂY] Khay Windows (Tauri/WebView2) đang cài ở %LOCALAPPDATA%\TsuGuard-dev (đặt `tsuguard.exe`
#                                 mới dựng cạnh khay như gói thật), hai proxy: biến môi trường (Rust khay + CLI con, `noi`
#                                 chỉ E1/E2) và `--proxy-server` của WebView2 (`chan`); mỗi pha mặc định 60 giây: pha nền
#                                 (không cửa sổ) rồi pha mở cửa sổ + đóng (ADR-0014, ADR-0015 mục 5); xong mở lại khay như cũ.
#   scripts/do-mang.sh tat-ca
#   scripts/do-mang.sh bao-cao    Dựng lại báo cáo từ nhật ký có sẵn trong `$DO_MANG_OUT` (không chạy gì; dùng để thử tiêu chí).
#
# Kết quả: thư mục `$DO_MANG_OUT` (mặc định tạm) - `*.tsv` + `bao-cao.md`; thoát 0 = đạt, 1 = vi phạm, 2 = lỗi dùng.
# Giới hạn đã biết (ghi trong báo cáo): Windows không đo được gói ở mức nhân khi không có admin; DNS do dịch vụ Dnscache của
# Windows làm hộ nên không gán được cho tiến trình - bù bằng proxy + lấy mẫu TCP + kiểm tĩnh mã nguồn.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
HELPER="$ROOT/scripts/do-mang-helper.py"
BIN="$ROOT/target/debug/tsuguard"
TARGET="x86_64-pc-windows-msvc"
WIN="/mnt/c/Windows/System32"
PS="$WIN/WindowsPowerShell/v1.0/powershell.exe"
OUT="${DO_MANG_OUT:-$(mktemp -d -t tsuguard-do-mang.XXXXXX)}"
mkdir -p "$OUT"
chmod 700 "$OUT"

die() { echo "❌ $*" >&2; exit 2; }

# Máy được phép = UPDATE_HOSTS trong mã (một nguồn sự thật).
cho_phep() {
  sed -n '/pub const UPDATE_HOSTS/,/\];/p' "$ROOT/crates/tsuguard-core/src/update/mod.rs" | grep -o '"[^"]*"' | tr -d '"' | xargs
}
DO_MANG_CHO="$(cho_phep)"
export DO_MANG_CHO
[[ -n "$DO_MANG_CHO" ]] || die "không đọc được UPDATE_HOSTS"

# Đầu vào cố định cho hook (vô hại, không có gì giống bí mật).
dau_vao() {
  printf '%s\n' '{"session_id":"do-mang","hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"ls -la"}}' > "$OUT/claude.json"
  printf 'ls -la\n' > "$OUT/shell.txt"
  printf 'noi dung phat hanh vo hai\n' > "$OUT/goi.txt"
  : > "$OUT/rong.txt"
}

# Danh sách lệnh: ten|stdin|đối số (đối số không chứa dấu cách; @MAU@ @GOI@ thay bằng biến MAU, GOI lúc chạy).
DS_CHUNG='scan|-|scan @MAU@
posture|-|posture --no-record
audit|-|audit --no-write --no-history --root @MAU@
hygiene|-|hygiene --root @MAU@
history|-|history
history-verify|-|history --verify
policy|-|policy explain
hook-claude|claude.json|hook claude
hook-shell|shell.txt|hook shell
hook-publish|-|hook publish -- gh release upload v0 @GOI@
install-dry|-|install --dry-run
update-status|-|update status'
DS_LINUX="$DS_CHUNG
scan-staged|-|scan --staged
scan-history|-|scan --history
hook-git|-|hook git pre-commit
shell-init|-|shell init bash
agent-status|-|agent status
agent-alerts|-|agent alerts --limit 3"
DS_WINDOWS="$DS_CHUNG
shell-init|-|shell init pwsh
wsl-status|-|wsl status"

# chay_ds <ds> <out_tsv> [đếm gói: 1/0] - dùng biến BIN_CHAY (tệp chạy), CWD_CHAY (thư mục chạy), MAU, GOI.
chay_ds() {
  local ds="$1" tsv="$2" dem="${3:-0}" ten vao args rc c0 c1
  : > "$tsv"
  while IFS='|' read -r ten vao args; do
    [[ -n "$ten" ]] || continue
    args="${args//@MAU@/$MAU}"; args="${args//@GOI@/$GOI}"
    [[ "$vao" == "-" ]] && vao="rong.txt"
    c0=0; [[ "$dem" == 1 ]] && c0="$(goi_lo)"
    rc=0
    # shellcheck disable=SC2086 # đối số cố định, tách theo dấu cách là chủ ý
    (cd "$CWD_CHAY" && timeout 300 "$BIN_CHAY" $args <"$OUT/$vao" >"${tsv%.tsv}-$ten.out" 2>&1) || rc=$?
    c1=0; [[ "$dem" == 1 ]] && c1="$(goi_lo)"
    printf '%s\t%s\t%s\n' "$ten" "$rc" "$((c1 - c0))" >> "$tsv"
  done <<< "$ds"
}

# Một lệnh, ghi một dòng tsv: chay_mot <tên> <tsv> <đối số...>
chay_mot() {
  local ten="$1" tsv="$2" rc=0
  shift 2
  (cd "$CWD_CHAY" && timeout 120 "$BIN_CHAY" "$@" </dev/null >"$OUT/$ten.out" 2>&1) || rc=$?
  printf '%s\t%s\t-\n' "$ten" "$rc" >> "$tsv"
}

goi_lo() { awk '$1 == "lo:" { print $11 }' /proc/net/dev; }

# ---------------------------------------------------------------- Linux (trong namespace) --------------------------
trong_ns() {
  ip link set lo up
  ip route add local 0.0.0.0/0 dev lo table local
  ip -6 route add local ::/0 dev lo table local
  python3 -I "$HELPER" bay "$OUT/bay.san-sang" "$OUT/linux-bay.log" & local bay=$!
  for _ in $(seq 50); do [[ -f "$OUT/bay.san-sang" ]] && break; sleep 0.1; done
  [[ -f "$OUT/bay.san-sang" ]] || die "bẫy không khởi động"
  : > "$OUT/linux-bay.log"
  chay_ds "$DS_LINUX" "$OUT/linux-maybay.tsv" 1

  # Daemon (S4 + S8 + thông báo) cô lập bằng TSUGUARD_HOME (không chạm dữ liệu thật, không ghi mốc neo phía Windows),
  # chạy 15 giây; giữa chừng ghi một tệp vô hại để S4 quét. Dừng bằng SIGTERM như systemd (SIGINT bị bash bỏ qua với
  # lệnh nền trong shell không tương tác).
  local d="$OUT/daemon" c0 c1
  mkdir -p "$d/home" "$d/run" "$d/proj/mau"
  chmod 700 "$d" "$d/home" "$d/run"
  git init -q "$d/proj/mau"
  printf '[posture]\nproject_roots = ["%s"]\n' "$d/proj" > "$d/home/config.toml"
  chmod 600 "$d/home/config.toml"
  c0="$(goi_lo)"
  TSUGUARD_HOME="$d/home" XDG_RUNTIME_DIR="$d/run" \
    timeout -s TERM 15 "$BIN" daemon --no-audit >"$OUT/daemon.out" 2>&1 & local dm=$!
  sleep 5
  printf 'tep thuong vo hai\n' > "$d/proj/mau/ghi-chu.txt"  # S4 phải thấy và quét
  wait "$dm" || true
  c1="$(goi_lo)"
  printf 'daemon-15s\t-\t%s\n' "$((c1 - c0))" >> "$OUT/linux-maybay.tsv"

  # update check: chỉ được hỏi DNS các máy trong UPDATE_HOSTS; không có mạng thì báo lỗi, không khoá, không treo.
  : > "$OUT/linux-bay.log"
  chay_mot update-check "$OUT/linux-maybay.tsv" update check
  cp "$OUT/linux-bay.log" "$OUT/linux-update-check.log"
  kill "$bay" 2>/dev/null || true
}

dat_linux() { BIN_CHAY="$BIN"; CWD_CHAY="$ROOT"; MAU="$ROOT/crates/tsuguard-core/src"; GOI="$OUT/goi.txt"; }

linux() {
  command -v unshare >/dev/null && command -v ip >/dev/null || die "cần unshare + ip (util-linux, iproute2)"
  unshare -rn true 2>/dev/null || die "không tạo được namespace người dùng (kernel.unprivileged_userns_clone?)"
  (cd "$ROOT" && cargo build -q --locked -p tsuguard)
  dau_vao
  dat_linux
  echo "▶ Linux: chạy có mạng (mốc mã thoát)"
  chay_ds "$DS_LINUX" "$OUT/linux-comang.tsv" 0
  echo "▶ Linux: chạy trong namespace không mạng (đếm gói lo)"
  DO_MANG_OUT="$OUT" unshare -rn "$0" __trong-ns
}

# ---------------------------------------------------------------- Windows gốc -------------------------------------
win_temp() {
  local p
  p="$("$WIN/cmd.exe" /d /c 'echo %TEMP%' 2>/dev/null | tr -d '\r')"
  [[ "$p" == [A-Za-z]:\\* ]] || die "không đọc được %TEMP%"
  wslpath -u "$p"
}

dung_xwin() {
  command -v cargo-xwin >/dev/null || die "thiếu cargo-xwin (xem scripts/tray-windows-dev.sh)"
  if ! command -v llvm-ar >/dev/null; then
    local llvm
    llvm="$(find /usr/lib -maxdepth 2 -path '/usr/lib/llvm-*/bin' -type d 2>/dev/null | sort -V | tail -1)"
    [[ -n "$llvm" ]] && export PATH="$llvm:$PATH"
  fi
  (cd "$ROOT" && cargo xwin build -q --locked --target "$TARGET" -p tsuguard)
}

# Bộ lấy mẫu TCP: mọi kết nối của tiến trình khớp tên (khay: kèm msedgewebview2 có dòng lệnh chứa "tsuguard") tới
# địa chỉ khác loopback. Dừng khi tệp dừng xuất hiện.
lay_mau_bat() {
  local log_w dung_w
  log_w="$(wslpath -w "$1")"; dung_w="$(wslpath -w "$2")"
  : > "$1"; rm -f "$2"
  "$PS" -NoProfile -NonInteractive -Command "
    \$n = 0; \$wv = @()
    while (-not (Test-Path '$dung_w')) {
      if (\$n % 20 -eq 0) {
        \$wv = @(Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" -EA 0 |
               Where-Object { \$_.CommandLine -match 'tsuguard' } | ForEach-Object { \$_.ProcessId })
      }
      \$ids = @(Get-Process tsuguard, tsuguard-tray -EA 0 | ForEach-Object { \$_.Id }) + \$wv
      if (\$ids.Count) {
        Get-NetTCPConnection -EA 0 | Where-Object {
          \$ids -contains \$_.OwningProcess -and \$_.RemoteAddress -notin @('127.0.0.1','::1','0.0.0.0','::')
        } | ForEach-Object {
          \$p = Get-CimInstance Win32_Process -Filter \"ProcessId=\$(\$_.OwningProcess)\" -EA 0
          \$t = if (\$p.CommandLine -match '--type=(\\S+)') { \$Matches[1] } else { '' }
          \$u = if (\$p.CommandLine -match '--utility-sub-type=(\\S+)') { \$Matches[1] } else { '' }
          \"\$(\$p.Name)\`t\$t \$u\`t\$(\$_.RemoteAddress):\$(\$_.RemotePort)\"
        } | Add-Content -Encoding ASCII '$log_w'
      }
      \$n++; Start-Sleep -Milliseconds 100
    }" </dev/null >/dev/null 2>&1 &
  echo $!
}
lay_mau_tat() { touch "$2"; wait "$1" 2>/dev/null || true; }

# $1 = chế độ (chan|noi), $2 = nhật ký, $3 = tên biến (mặc định PROXY ⇒ đặt PROXY + PROXY_PID). Khay dùng hai proxy
# cùng lúc (PROXY cho biến môi trường, PROXY_WV cho WebView2) để biết yêu cầu đến từ phía nào.
bat_proxy() {
  local ten="${3:-PROXY}" cong pid
  cong="$OUT/$ten.cong"
  rm -f "$cong"
  python3 -I "$HELPER" proxy "$1" "$cong" "$2" & pid=$!
  printf -v "${ten}_PID" '%s' "$pid"
  for _ in $(seq 50); do [[ -s "$cong" ]] && break; sleep 0.1; done
  [[ -s "$cong" ]] || die "proxy $ten không khởi động"
  printf -v "$ten" 'http://127.0.0.1:%s' "$(tr -d '\n' < "$cong")"
}
tat_proxy() {
  local p="${1:-PROXY}_PID"
  kill "${!p}" 2>/dev/null || true; wait "${!p}" 2>/dev/null || true
}

# Chạy với proxy qua biến môi trường (ureq đọc HTTPS_PROXY/ALL_PROXY; win-system-proxy cho cấu hình Windows).
voi_proxy() {
  HTTPS_PROXY="$PROXY" HTTP_PROXY="$PROXY" ALL_PROXY="$PROXY" NO_PROXY="" \
    WSLENV="HTTPS_PROXY:HTTP_PROXY:ALL_PROXY:NO_PROXY${WSLENV:+:$WSLENV}" "$@"
}

windows() {
  [[ -x "$PS" ]] || die "không thấy PowerShell Windows (cần WSL trên Windows)"
  dung_xwin
  dau_vao
  local dest dest_w
  dest="$(win_temp)/tsuguard-do-mang"
  rm -rf -- "$dest"; mkdir -p "$dest"
  cp -f "$ROOT/target/$TARGET/debug/tsuguard.exe" "$dest/"
  cp -r "$ROOT/crates/tsuguard-core/src" "$dest/mau"
  cp -f "$OUT/goi.txt" "$dest/goi.txt"
  dest_w="$(wslpath -w "$dest")"
  # Chạy từ thư mục NTFS (Git for Windows chặn "dubious ownership" ở \\wsl.localhost).
  BIN_CHAY="$dest/tsuguard.exe"; CWD_CHAY="$dest"; MAU="$dest_w\\mau"; GOI="$dest_w\\goi.txt"

  echo "▶ Windows: chạy không proxy (mốc mã thoát)"
  chay_ds "$DS_WINDOWS" "$OUT/windows-comang.tsv" 0

  echo "▶ Windows: proxy CHẶN (máy bay giả lập) + lấy mẫu TCP"
  local mau
  mau="$(lay_mau_bat "$OUT/windows-tcp.log" "$OUT/windows-tcp.dung")"
  sleep 3
  bat_proxy chan "$OUT/windows-proxy-chan.log"
  voi_proxy chay_ds "$DS_WINDOWS" "$OUT/windows-maybay.tsv" 0
  voi_proxy chay_mot update-check "$OUT/windows-maybay.tsv" update check
  tat_proxy

  echo "▶ Windows: proxy NỐI chỉ E1/E2 - update check thật"
  bat_proxy noi "$OUT/windows-proxy-noi.log"
  voi_proxy chay_mot update-check-noi "$OUT/windows-maybay.tsv" update check
  tat_proxy
  sleep 1
  lay_mau_tat "$mau" "$OUT/windows-tcp.dung"
}

# ---------------------------------------------------------------- Khay Windows ------------------------------------
# ADR-0014 (hướng (d)): khay chạy nền KHÔNG có WebView. ADR-0015 mục 5: khay kiểm bản kê bằng tiến trình con
# `tsuguard.exe update check --json` (client mạng duy nhất) lúc khởi động. Đo 2 pha, mỗi pha một lần chạy mới, hai proxy:
# PROXY (biến môi trường, Rust khay + CLI con kế thừa; `noi` = chỉ nối E1/E2) và PROXY_WV (`--proxy-server` của WebView2;
# `chan`). Rust khay không có client mạng (kiểm `cargo tree` trong báo cáo) ⇒ yêu cầu qua PROXY là của CLI.
#   nen  khởi động bình thường (không cửa sổ) - qua PROXY CHỈ CONNECT tới UPDATE_HOSTS:443 và PHẢI có ≥ 1 (khay đã kiểm);
#        0 yêu cầu qua PROXY_WV, 0 kết nối TCP không qua proxy, 0 tiến trình WebView2;
#   mo   `--open` (như người dùng bấm "Mở") - PROXY như trên (không bắt buộc ≥ 1), 0 yêu cầu qua PROXY_WV; kết nối thẳng
#        của tiến trình WebView2 là ngoại lệ đã khai (ADR-0014, ghi riêng); rồi đóng cửa sổ ⇒ WebView2 phải thoát hết
#        (<= 15 s), khay vẫn chạy, 10 s sau 0 kết nối.
dem_wv() {
  "$PS" -NoProfile -NonInteractive -Command "@(Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" -EA 0 |
    Where-Object { \$_.CommandLine -match 'tsuguard' }).Count" </dev/null 2>/dev/null | tr -d '\r\n '
}
khay_con_chay() { "$WIN/tasklist.exe" /FI "IMAGENAME eq tsuguard-tray.exe" 2>/dev/null | grep -qi tsuguard-tray; }
khay_tat() { "$WIN/taskkill.exe" /IM tsuguard-tray.exe /F >/dev/null 2>&1 || true; sleep 2; }
# Gửi WM_CLOSE tới cửa sổ chính (như bấm nút X) - không giết tiến trình. `CloseMainWindow()` có thể không ăn khi cửa sổ
# đang bận ⇒ gửi lại tới khi cửa sổ "Tsu Guard" biến mất (tối đa 10 s); in `dong` hoặc `khong-dong`.
dong_cua_so() {
  "$PS" -NoProfile -NonInteractive -Command "
    for (\$i = 0; \$i -lt 20; \$i++) {
      \$w = @(Get-Process tsuguard-tray -EA 0 | Where-Object { \$_.MainWindowTitle -eq 'Tsu Guard' })
      if (-not \$w.Count) { 'dong'; exit }
      \$w | ForEach-Object { [void]\$_.CloseMainWindow() }
      Start-Sleep -Milliseconds 500
    }
    'khong-dong'" </dev/null 2>/dev/null | tr -d '\r\n '
}
# Chờ tiến trình WebView2 của khay thoát hết (tối đa 15 s); in số còn lại + số giây đã chờ.
cho_wv_thoat() {
  local i n
  for i in $(seq 0 15); do
    n="$(dem_wv)"
    [[ "$n" == 0 ]] && break
    sleep 1
  done
  echo "$n $i"
}

khay_chay() { # $1 = pha, $2.. = tham số khay
  local pha="$1"; shift
  local co
  # Biến môi trường này có thể THAY cờ app tự đặt ⇒ luôn đưa lại đúng `additionalBrowserArgs` của tauri.conf.json
  # (hoặc DO_MANG_WV2_THEM để thử tổ hợp khác) kèm proxy - đo đúng cấu hình phát hành.
  co="${DO_MANG_WV2_THEM-$(python3 -I -c 'import json,sys; w=json.load(open(sys.argv[1]))["app"]["windows"][0]; print(w.get("additionalBrowserArgs",""))' "$ROOT/apps/tray/src-tauri/tauri.conf.json")}"
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--proxy-server=$PROXY_WV $co" \
    WSLENV="WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS${WSLENV:+:$WSLENV}" \
    voi_proxy "$KHAY_EXE" "$@" </dev/null >/dev/null 2>&1 &
}

khay() {
  local giay="${1:-60}" la dang_chay=0 mau
  la="$("$WIN/cmd.exe" /d /c 'echo %LOCALAPPDATA%' 2>/dev/null | tr -d '\r')"
  KHAY_EXE="$(wslpath -u "$la")/TsuGuard-dev/tsuguard-tray.exe"
  [[ -f "$KHAY_EXE" ]] || die "chưa cài khay dev - chạy: scripts/tray-windows-dev.sh install"
  khay_con_chay && dang_chay=1
  khay_tat
  # CLI cạnh tệp khay như gói Windows (ADR-0015 mục 2.1: ứng viên đầu tiên) - dựng từ mã hiện tại để đo đúng bản này.
  dung_xwin
  cp -f "$ROOT/target/$TARGET/debug/tsuguard.exe" "$(dirname "$KHAY_EXE")/tsuguard.exe"
  (cd "$ROOT/apps/tray/src-tauri" && cargo tree -q --locked --target "$TARGET" -e normal --prefix none) \
    | grep -oE '^(ureq|reqwest|hyper|rustls|native-tls|isahc|curl|attohttpc) v' | sort -u > "$OUT/khay-http-crate.txt" || true

  echo "▶ Khay pha nền: $giay giây, không mở cửa sổ, proxy NỐI E1/E2 cho Rust + CLI, CHẶN cho WebView2"
  bat_proxy noi "$OUT/khay-nen-proxy.log"
  bat_proxy chan "$OUT/khay-nen-wv-proxy.log" PROXY_WV
  mau="$(lay_mau_bat "$OUT/khay-nen-tcp.log" "$OUT/khay-nen-tcp.dung")"
  khay_chay nen
  sleep "$giay"
  dem_wv > "$OUT/khay-nen-wv.txt"
  khay_con_chay && echo 1 > "$OUT/khay-nen-song.txt" || echo 0 > "$OUT/khay-nen-song.txt"
  khay_tat
  lay_mau_tat "$mau" "$OUT/khay-nen-tcp.dung"
  tat_proxy; tat_proxy PROXY_WV

  echo "▶ Khay pha mở cửa sổ: $giay giây với --open, rồi đóng cửa sổ + 10 giây"
  bat_proxy noi "$OUT/khay-mo-proxy.log"
  bat_proxy chan "$OUT/khay-mo-wv-proxy.log" PROXY_WV
  mau="$(lay_mau_bat "$OUT/khay-mo-tcp.log" "$OUT/khay-mo-tcp.dung")"
  khay_chay mo --open
  sleep "$giay"
  dem_wv > "$OUT/khay-mo-wv-mo.txt"
  lay_mau_tat "$mau" "$OUT/khay-mo-tcp.dung"
  dong_cua_so > "$OUT/khay-mo-dong.txt"
  cho_wv_thoat > "$OUT/khay-mo-wv-dong.txt"
  mau="$(lay_mau_bat "$OUT/khay-dong-tcp.log" "$OUT/khay-dong-tcp.dung")"
  sleep 10
  khay_con_chay && echo 1 > "$OUT/khay-dong-song.txt" || echo 0 > "$OUT/khay-dong-song.txt"
  lay_mau_tat "$mau" "$OUT/khay-dong-tcp.dung"
  khay_tat
  tat_proxy; tat_proxy PROXY_WV

  if [[ "$dang_chay" == 1 ]]; then
    "$ROOT/scripts/tray-windows-dev.sh" run >/dev/null || true
    echo "  (đã mở lại khay như trước)"
  fi
}

# ---------------------------------------------------------------- Báo cáo -----------------------------------------
dat=1
vi_pham() { echo "❌ $*"; dat=0; }

kiem_linux() {
  [[ -f "$OUT/linux-maybay.tsv" ]] || return 0
  echo "## Linux/WSL (namespace không mạng, đếm gói lo)"
  printf '| Lệnh | Mã có mạng | Mã máy bay | Gói IP |\n|---|---|---|---|\n'
  local ten rc goi rc0
  while IFS=$'\t' read -r ten rc goi; do
    rc0="$(awk -F'\t' -v t="$ten" '$1 == t { print $2 }' "$OUT/linux-comang.tsv")"
    printf '| `%s` | %s | %s | %s |\n' "$ten" "${rc0:--}" "$rc" "$goi"
    case "$ten" in
      update-check) [[ "$rc" != 124 ]] || vi_pham "update check treo khi không mạng" ;;
      *) [[ "$goi" == 0 ]] || vi_pham "$ten gửi $goi gói IP"
         [[ -z "$rc0" || "$rc0" == "$rc" ]] || vi_pham "$ten: mã thoát khác khi không mạng ($rc0 ⇒ $rc)" ;;
    esac
  done < "$OUT/linux-maybay.tsv"
  echo
  echo "update check hỏi DNS: $(cut -f2 "$OUT/linux-update-check.log" | sort -u | xargs)"
  local h
  for h in $(awk -F'\t' '$1 == "dns" { print $2 }' "$OUT/linux-update-check.log" | sort -u); do
    [[ " $DO_MANG_CHO " == *" $h "* ]] || vi_pham "update check hỏi máy ngoài UPDATE_HOSTS: $h"
  done
  awk -F'\t' '$1 == "tcp"' "$OUT/linux-update-check.log" | grep -q . && vi_pham "update check nối TCP thẳng tới IP (không qua DNS)"
  echo
}

kiem_windows() {
  [[ -f "$OUT/windows-maybay.tsv" ]] || return 0
  echo "## Windows gốc (proxy ghi nhật ký + lấy mẫu TCP)"
  printf '| Lệnh | Mã không proxy | Mã máy bay |\n|---|---|---|\n'
  local ten rc goi rc0
  while IFS=$'\t' read -r ten rc goi; do
    rc0="$(awk -F'\t' -v t="$ten" '$1 == t { print $2 }' "$OUT/windows-comang.tsv")"
    printf '| `%s` | %s | %s |\n' "$ten" "${rc0:--}" "$rc"
    case "$ten" in
      update-check) [[ "$rc" != 124 ]] || vi_pham "Windows update check treo khi máy bay" ;;
      update-check-noi) [[ "$rc" == 0 ]] || vi_pham "Windows update check qua proxy E1/E2 lỗi (mã $rc)" ;;
      *) [[ -z "$rc0" || "$rc0" == "$rc" ]] || vi_pham "Windows $ten: mã thoát khác khi máy bay ($rc0 ⇒ $rc)" ;;
    esac
  done < "$OUT/windows-maybay.tsv"
  echo
  local n
  n="$(grep -c . "$OUT/windows-proxy-chan.log" 2>/dev/null || true)"
  echo "Yêu cầu qua proxy (máy bay, mọi lệnh + update check): ${n:-0} - $(cut -f2 "$OUT/windows-proxy-chan.log" 2>/dev/null | sort -u | xargs)"
  echo "Yêu cầu qua proxy (nối E1/E2, update check): $(cut -f2 "$OUT/windows-proxy-noi.log" 2>/dev/null | sort -u | xargs)"
  local d may
  for d in $(cat "$OUT/windows-proxy-chan.log" "$OUT/windows-proxy-noi.log" 2>/dev/null | cut -f2 | sort -u); do
    may="${d%:*}"
    [[ "${d##*:}" == 443 && " $DO_MANG_CHO " == *" $may "* ]] || vi_pham "Windows yêu cầu ngoài E1/E2: $d"
  done
  echo "Kết nối TCP không qua proxy (lấy mẫu): $(sort -u "$OUT/windows-tcp.log" 2>/dev/null | grep -c . || true)"
  grep -q . "$OUT/windows-tcp.log" 2>/dev/null && vi_pham "Windows có kết nối TCP không qua proxy: $(sort -u "$OUT/windows-tcp.log" | xargs)"
  echo
}

# Yêu cầu qua proxy biến môi trường (CLI con) chỉ được là CONNECT tới UPDATE_HOSTS cổng 443. $1 = nhật ký, $2 = tên pha.
kiem_e1_cli() {
  local d may
  for d in $(cut -f2 "$1" | sort -u); do
    may="${d%:*}"
    [[ "${d##*:}" == 443 && " $DO_MANG_CHO " == *" $may "* ]] || vi_pham "khay $2: yêu cầu ngoài E1/E2: $d"
  done
  awk -F'\t' '$1 != "connect"' "$1" | grep -q . && vi_pham "khay $2: yêu cầu không phải CONNECT (HTTP rõ?): $(awk -F'\t' '$1 != "connect" { print $2 }' "$1" | sort -u | xargs)"
  return 0
}

kiem_khay() {
  [[ -f "$OUT/khay-nen-tcp.log" ]] || return 0
  touch "$OUT"/khay-{nen,mo}-proxy.log "$OUT"/khay-{nen,mo}-wv-proxy.log "$OUT"/khay-{nen,mo,dong}-tcp.log "$OUT/khay-http-crate.txt"
  local f n
  echo "## Khay Windows (ADR-0014 + ADR-0015 mục 5: Rust + CLI con qua proxy nối E1/E2, WebView2 qua proxy chặn)"
  echo "Crate client HTTP trong cây phụ thuộc của khay: $(xargs < "$OUT/khay-http-crate.txt" || true)"
  grep -q . "$OUT/khay-http-crate.txt" && vi_pham "khay có client HTTP trong cây phụ thuộc - không gán được yêu cầu cho CLI"
  echo
  echo "### Pha nền (không mở cửa sổ)"
  n="$(grep -c . "$OUT/khay-nen-proxy.log" || true)"
  echo "Yêu cầu của CLI con (E1): ${n:-0} - $(cut -f2 "$OUT/khay-nen-proxy.log" | sort -u | xargs); của WebView2: $(grep -c . "$OUT/khay-nen-wv-proxy.log" || true); kết nối TCP không qua proxy (lấy mẫu): $(sort -u "$OUT/khay-nen-tcp.log" | grep -c . || true); tiến trình WebView2: $(cat "$OUT/khay-nen-wv.txt")"
  [[ "$(cat "$OUT/khay-nen-song.txt")" == 1 ]] || vi_pham "khay pha nền không chạy (tự thoát?)"
  [[ "$(cat "$OUT/khay-nen-wv.txt")" == 0 ]] || vi_pham "khay pha nền có tiến trình WebView2"
  [[ "${n:-0}" -ge 1 ]] || vi_pham "khay pha nền không kiểm bản kê (0 yêu cầu E1 của CLI - không thấy tsuguard.exe cạnh khay?)"
  kiem_e1_cli "$OUT/khay-nen-proxy.log" "pha nền"
  grep -q . "$OUT/khay-nen-wv-proxy.log" && vi_pham "khay pha nền: WebView2 ra mạng: $(cut -f2 "$OUT/khay-nen-wv-proxy.log" | sort -u | xargs)"
  grep -q . "$OUT/khay-nen-tcp.log" && vi_pham "khay pha nền có kết nối TCP: $(sort -u "$OUT/khay-nen-tcp.log" | xargs)"
  echo
  echo "### Pha mở cửa sổ (--open) rồi đóng"
  local wv_con wv_giay
  read -r wv_con wv_giay < "$OUT/khay-mo-wv-dong.txt"
  echo "Tiến trình WebView2 khi mở: $(cat "$OUT/khay-mo-wv-mo.txt"); đóng cửa sổ: $(cat "$OUT/khay-mo-dong.txt"); sau đóng còn $wv_con (chờ ${wv_giay} s); khay còn chạy sau đóng: $(cat "$OUT/khay-dong-song.txt")"
  echo "Yêu cầu của CLI con (E1): $(grep -c . "$OUT/khay-mo-proxy.log" || true) - $(cut -f2 "$OUT/khay-mo-proxy.log" | sort -u | xargs); của WebView2 qua proxy: $(grep -c . "$OUT/khay-mo-wv-proxy.log" || true) - $(cut -f2 "$OUT/khay-mo-wv-proxy.log" | sort -u | xargs)"
  f="$(grep -v '^msedgewebview2' "$OUT/khay-mo-tcp.log" | sort -u || true)"
  echo "Kết nối TCP thẳng của WebView2 khi cửa sổ mở (ngoại lệ ADR-0014, chỉ ghi nhận): $(grep '^msedgewebview2' "$OUT/khay-mo-tcp.log" | sort -u | grep -c . || true) - $(grep '^msedgewebview2' "$OUT/khay-mo-tcp.log" | cut -f3 | sort -u | xargs)"
  echo "Kết nối TCP sau khi đóng (lấy mẫu 10 s): $(sort -u "$OUT/khay-dong-tcp.log" | grep -c . || true)"
  [[ "$(cat "$OUT/khay-mo-wv-mo.txt")" -gt 0 ]] 2>/dev/null || vi_pham "pha mở: không thấy tiến trình WebView2 (cửa sổ không mở?)"
  [[ "$(cat "$OUT/khay-mo-dong.txt")" == dong ]] || vi_pham "không đóng được cửa sổ bằng WM_CLOSE"
  [[ "$wv_con" == 0 ]] || vi_pham "đóng cửa sổ 15 s mà WebView2 chưa thoát ($wv_con tiến trình)"
  [[ "$(cat "$OUT/khay-dong-song.txt")" == 1 ]] || vi_pham "đóng cửa sổ làm thoát cả khay"
  kiem_e1_cli "$OUT/khay-mo-proxy.log" "pha mở"
  grep -q . "$OUT/khay-mo-wv-proxy.log" && vi_pham "khay pha mở: WebView2 ra mạng qua proxy: $(cut -f2 "$OUT/khay-mo-wv-proxy.log" | sort -u | xargs)"
  [[ -z "$f" ]] || vi_pham "pha mở: kết nối TCP không phải của WebView2: $(echo "$f" | xargs)"
  grep -q . "$OUT/khay-dong-tcp.log" && vi_pham "sau khi đóng cửa sổ còn kết nối TCP: $(sort -u "$OUT/khay-dong-tcp.log" | xargs)"
  echo
}

# Ghi báo cáo vào tệp rồi mới in: khối `{ ...; } | tee` chạy trong subshell ⇒ `dat` do `vi_pham` đặt không về shell này và
# mã thoát luôn 0 (lỗi trước PK5).
bao_cao() {
  {
    echo "# Đo mạng Tsu Guard - $(date -u +%Y-%m-%dT%H:%M:%SZ), commit $(git -C "$ROOT" rev-parse --short HEAD)"
    echo
    echo "Máy được phép (UPDATE_HOSTS): $DO_MANG_CHO"
    echo
    kiem_linux; kiem_windows; kiem_khay
    if [[ "$dat" == 1 ]]; then echo "**ĐẠT**"; else echo "**KHÔNG ĐẠT**"; fi
  } > "$OUT/bao-cao.md"
  cat "$OUT/bao-cao.md"
  echo "(nhật ký: $OUT)"
  [[ "$dat" == 1 ]]
}

case "${1:-}" in
  __trong-ns) dat_linux; trong_ns ;;
  linux) linux; bao_cao ;;
  windows) windows; bao_cao ;;
  khay) khay "${2:-60}"; bao_cao ;;
  tat-ca) linux; windows; khay "${2:-60}"; bao_cao ;;
  bao-cao) [[ -n "${DO_MANG_OUT:-}" ]] || die "bao-cao cần DO_MANG_OUT"; bao_cao ;;
  *) echo "cách dùng: $0 linux | windows | khay [GIÂY] | tat-ca [GIÂY] | bao-cao" >&2; exit 2 ;;
esac
