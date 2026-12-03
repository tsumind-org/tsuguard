#!/usr/bin/env bash
# Phase P4b: chạy test của workspace trên Windows gốc từ WSL - dựng chéo `x86_64-pc-windows-msvc` bằng cargo-xwin, chép
# các `.exe` test + `tsuguard.exe` sang %TEMP%\tsuguard-wintest (NTFS) rồi chạy qua interop.
# Chỉ build debug để kiểm thử - không phải bản phát hành (ADR-0010).
#
#   scripts/test-windows.sh                      mọi bộ test
#   scripts/test-windows.sh gate shell           chỉ các bộ có tên (tên target: gate, shell, regression_p6, tsuguard_core...)
#   scripts/test-windows.sh gate -- --nocapture  đối số sau `--` chuyển cho bộ test
#
# Vì sao không `cargo xwin test` thẳng: test chạy từ `\\wsl.localhost\...` thì Git for Windows chặn "dubious ownership".
# Test đọc `CARGO_BIN_EXE_tsuguard` lúc chạy (đường dẫn nhúng lúc dựng chéo là đường dẫn Linux) - xem `tests/gate.rs`.
# Cần: như scripts/tray-windows-dev.sh (cargo-xwin 0.24.2, LLVM, target rustup); Git for Windows ≥ 2.54 cho `gate`.
# Bộ test cần `cargo` trên PATH Windows (`hook_publish_cargo_*`) tự bỏ qua nếu không có.
set -euo pipefail

XWIN_VERSION="0.24.2"
TARGET="x86_64-pc-windows-msvc"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WIN="/mnt/c/Windows/System32"

die() { echo "❌ $*" >&2; exit 1; }

command -v cargo-xwin >/dev/null || die "thiếu cargo-xwin - cài: cargo install cargo-xwin --version $XWIN_VERSION --locked"
[[ "$(cargo xwin --version | awk '{print $2}')" == "$XWIN_VERSION" ]] || die "cần cargo-xwin đúng $XWIN_VERSION (ghim)"
for llvm in /usr/lib/llvm-*/bin; do
  [[ -x "$llvm/llvm-ar" ]] && PATH="$llvm:$PATH"
done
export PATH

names=()
args=()
after=0
for a in "$@"; do
  if [[ $a == -- ]]; then after=1; continue; fi
  if ((after)); then args+=("$a"); else names+=("$a"); fi
done

win_temp="$("$WIN/cmd.exe" /d /c 'echo %TEMP%' 2>/dev/null | tr -d '\r')"
[[ "$win_temp" == [A-Za-z]:\\* ]] || die "không đọc được %TEMP%"
dest_win="$win_temp\\tsuguard-wintest"
dest="$(wslpath -u "$win_temp")/tsuguard-wintest"
mkdir -p "$dest"

# Thư mục tạm của test (`%TEMP%\tsuguard-test`): `remove_dir_all` trên Windows lỗi với tệp chỉ-đọc (object `.git`) nên test
# để sót ⇒ dọn trước và sau mỗi lần chạy (WSL `rm` gỡ được tệp chỉ-đọc trên NTFS).
test_tmp="$(wslpath -u "$win_temp")/tsuguard-test"
rm -rf "$test_tmp"
list="$(mktemp)"
trap 'rm -f "$list"; rm -rf "$test_tmp"' EXIT
(cd "$ROOT" && cargo xwin test --locked --no-run --target "$TARGET" --workspace --message-format=json 2>/dev/null) \
  | python3 -I -c '
import json, sys
for line in sys.stdin:
    try:
        m = json.loads(line)
    except ValueError:
        continue
    if m.get("reason") == "compiler-artifact" and m.get("profile", {}).get("test") and m.get("executable"):
        print(m["target"]["name"] + "\t" + m["executable"])
' >"$list"
[[ -s "$list" ]] || die "dựng chéo test lỗi - chạy: cargo xwin test --no-run --target $TARGET --workspace"
cp -f "$ROOT/target/$TARGET/debug/tsuguard.exe" "$dest/"

rc=0
while IFS=$'\t' read -r name exe; do
  if ((${#names[@]})) && [[ " ${names[*]} " != *" $name "* ]]; then continue; fi
  cp -f "$exe" "$dest/$name-test.exe"
  echo "=== $name"
  # stdin = /dev/null: .exe test không được nuốt danh sách của vòng lặp.
  (cd "$dest" && CARGO_BIN_EXE_tsuguard="$dest_win\\tsuguard.exe" WSLENV="CARGO_BIN_EXE_tsuguard${WSLENV:+:$WSLENV}" \
    "./$name-test.exe" "${args[@]}" </dev/null) || rc=1
done <"$list"
((rc == 0)) && echo "✅ test Windows xanh" || echo "❌ có bộ test Windows đỏ"
exit "$rc"
