#!/usr/bin/env bash
# Phase P4b-dev: dựng chéo khay Tsu Guard bản DEV cho Windows từ WSL và đặt vào %LOCALAPPDATA%\TsuGuard-dev\.
# Bản debug, KHÔNG ký, KHÔNG phân phối - không phải bản phát hành (ADR-0010 chỉ cấm khoá ký/build phát hành trên máy).
#
#   scripts/tray-windows-dev.sh build      dựng .exe (cargo-xwin, x86_64-pc-windows-msvc)
#   scripts/tray-windows-dev.sh install    dựng + chép vào %LOCALAPPDATA%\TsuGuard-dev\ (+ --startup: lối tắt Startup)
#   scripts/tray-windows-dev.sh uninstall  dừng khay, xoá thư mục + lối tắt Startup
#
# Cần: cargo-xwin 0.24.2 (`cargo install cargo-xwin --version 0.24.2 --locked`; lần đầu tải CRT/SDK MSVC về
# ~/.cache/cargo-xwin), clang-cl/llvm-lib (LLVM), target rustup x86_64-pc-windows-msvc, WebView2 (có sẵn trên Windows 11).
set -euo pipefail

XWIN_VERSION="0.24.2"
TARGET="x86_64-pc-windows-msvc"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TRAY="$ROOT/apps/tray"
EXE="$TRAY/src-tauri/target/$TARGET/debug/tsuguard-tray.exe"
WIN="/mnt/c/Windows/System32"

die() { echo "❌ $*" >&2; exit 1; }

win_localappdata() {
  local p
  p="$("$WIN/cmd.exe" /d /c 'echo %LOCALAPPDATA%' 2>/dev/null | tr -d '\r')"
  [[ "$p" == [A-Za-z]:\\* ]] || die "không đọc được %LOCALAPPDATA%"
  wslpath -u "$p"
}

win_startup() {
  local p
  p="$("$WIN/cmd.exe" /d /c 'echo %APPDATA%' 2>/dev/null | tr -d '\r')"
  [[ "$p" == [A-Za-z]:\\* ]] || die "không đọc được %APPDATA%"
  echo "$(wslpath -u "$p")/Microsoft/Windows/Start Menu/Programs/Startup"
}

stop_tray() {
  "$WIN/taskkill.exe" /IM tsuguard-tray.exe /F >/dev/null 2>&1 || true
}

build() {
  command -v cargo-xwin >/dev/null || die "thiếu cargo-xwin - cài: cargo install cargo-xwin --version $XWIN_VERSION --locked"
  local have
  have="$(cargo xwin --version | awk '{print $2}')"
  [[ "$have" == "$XWIN_VERSION" ]] || die "cargo-xwin $have, cần đúng $XWIN_VERSION (ghim)"
  rustup target list --installed | grep -qx "$TARGET" || die "thiếu target: rustup target add $TARGET"
  # Ubuntu chỉ đặt clang/clang-cl lên PATH; llvm-ar/llvm-lib/llvm-rc nằm trong /usr/lib/llvm-<N>/bin (cc-rs cần).
  if ! command -v llvm-ar >/dev/null; then
    local llvm
    llvm="$(find /usr/lib -maxdepth 2 -path '/usr/lib/llvm-*/bin' -type d 2>/dev/null | sort -V | tail -1)"
    [[ -n "$llvm" && -x "$llvm/llvm-ar" ]] || die "thiếu llvm-ar (gói llvm)"
    export PATH="$llvm:$PATH"
  fi
  # Vỏ giao diện dựng trước (tsc + vite) rồi nhúng vào .exe qua custom-protocol - không cần máy chủ dev.
  (cd "$TRAY" && npm run build >/dev/null)
  (cd "$TRAY/src-tauri" && cargo xwin build --locked --target "$TARGET" --features tauri/custom-protocol)
  [[ -f "$EXE" ]] || die "không thấy $EXE"
  # CLI dựng cùng lúc: khay tìm `tsuguard.exe` CẠNH tệp khay trước tiên (ADR-0015 mục 2.1, như gói Windows).
  (cd "$ROOT" && cargo xwin build -q --locked --target "$TARGET" -p tsuguard)
  echo "✅ Dựng xong: $EXE ($(du -h "$EXE" | cut -f1))"
}

install() {
  build
  local dest
  dest="$(win_localappdata)/TsuGuard-dev"
  stop_tray
  mkdir -p "$dest"
  cp -f "$EXE" "$dest/tsuguard-tray.exe"
  cp -f "$ROOT/target/$TARGET/debug/tsuguard.exe" "$dest/tsuguard.exe"
  (cd "$dest" && sha256sum tsuguard-tray.exe tsuguard.exe) > "$dest/SHA256SUMS"
  if [[ "${1:-}" == "--startup" ]]; then
    # Lối tắt .cmd tối giản (không cần COM/PowerShell): chạy .exe rồi thoát.
    printf '@start "" "%s\\tsuguard-tray.exe"\r\n' "$(wslpath -w "$dest")" > "$(win_startup)/TsuGuard-dev.cmd"
    echo "✅ Đã thêm lối tắt Startup"
  fi
  echo "✅ Đã đặt: $(wslpath -w "$dest")\\tsuguard-tray.exe"
  echo "   Chạy: \"$(wslpath -w "$dest")\\tsuguard-tray.exe\" (hoặc: $0 run)"
}

run() {
  local exe
  exe="$(win_localappdata)/TsuGuard-dev/tsuguard-tray.exe"
  [[ -f "$exe" ]] || die "chưa cài - chạy: $0 install"
  # Mở qua explorer.exe: khay không kế thừa ống stdout của WSL (cmd.exe start làm lệnh này treo tới khi khay thoát).
  "/mnt/c/Windows/explorer.exe" "$(wslpath -w "$exe")" </dev/null >/dev/null 2>&1 || true
  echo "✅ Đã mở khay (biểu tượng ở khay hệ thống Windows)"
}

uninstall() {
  stop_tray
  local dest startup
  dest="$(win_localappdata)/TsuGuard-dev"
  startup="$(win_startup)/TsuGuard-dev.cmd"
  rm -f "$startup"
  [[ -d "$dest" ]] && rm -rf -- "$dest"
  echo "✅ Đã gỡ bản dev (thư mục + lối tắt Startup)"
}

case "${1:-}" in
  build) build ;;
  install) shift; install "${1:-}" ;;
  run) run ;;
  uninstall) uninstall ;;
  *) echo "cách dùng: $0 build | install [--startup] | run | uninstall" >&2; exit 2 ;;
esac
