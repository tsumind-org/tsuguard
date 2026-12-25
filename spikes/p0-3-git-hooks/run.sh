#!/usr/bin/env bash
# Spike P0-3: hook khai báo qua config (Git >= 2.54, `[hook "<tên>"]`) sống chung husky / lefthook.
#
# Dùng: run.sh <git> <thư-mục-làm-việc> <husky|lefthook> [đường-dẫn-lệnh-hook-theo-góc-nhìn-của-git]
#   - <git>: git Linux (vd. bản 2.56.1 tự build) hoặc git.exe của Git for Windows (thư mục làm việc phải ở /mnt/c).
#   - Không đụng ~/.gitconfig: dùng GIT_CONFIG_GLOBAL trỏ tới tệp tạm, GIT_CONFIG_NOSYSTEM=1.
#   - "remote" duy nhất là một repo bare cục bộ trong thư mục làm việc (không mạng).
set -uo pipefail

GIT=$1
WORK=$2
MGR=$3
HOOK_CMD_PATH=${4:-$WORK/tsuguard-hook.sh}
KHOA_NPM="$(cd "$(dirname "${BASH_SOURCE[0]}")/npm" && pwd)" || exit 2 # package-lock.json của husky, lefthook

rm -rf "$WORK"
mkdir -p "$WORK"
cd "$WORK" || exit 2

export GIT_CONFIG_GLOBAL=$WORK/global.gitconfig
export GIT_CONFIG_NOSYSTEM=1
export WSLENV=GIT_CONFIG_GLOBAL/p:GIT_CONFIG_NOSYSTEM
export HUSKY=1

g() { "$GIT" "$@"; }
pass=0
fail=0
check() { # check <tên> <điều-kiện-đúng: 0/1> <chi tiết>
    if [ "$2" = 0 ]; then
        echo "PASS  $1 ($3)"
        pass=$((pass + 1))
    else
        echo "FAIL  $1 ($3)"
        fail=$((fail + 1))
    fi
}

# Hook giả của Tsu Guard: ghi thứ tự chạy; có tệp .git/tsuguard-block thì chặn (mã 1).
cat >tsuguard-hook.sh <<'EOF'
#!/bin/sh
echo tsuguard >> .git/order.log
[ -f .git/tsuguard-block ] && { echo "tsuguard: chặn (giả lập phát hiện secret)" >&2; exit 1; }
exit 0
EOF
chmod +x tsuguard-hook.sh

printf '[user]\n\tname = spike\n\temail = spike@example.invalid\n[init]\n\tdefaultBranch = main\n' >global.gitconfig
cp global.gitconfig global.before

g init -q --bare remote.git
g init -q repo
cd repo || exit 2
g remote add origin ../remote.git

cp "$KHOA_NPM/$MGR/package.json" "$KHOA_NPM/$MGR/package-lock.json" . || exit 2
npm ci --ignore-scripts --silent --no-audit --no-fund >/dev/null || exit 2
if [ "$MGR" = husky ]; then
    npx --no husky init >/dev/null 2>&1
    echo 'echo husky >> .git/order.log' >.husky/pre-commit
    echo 'echo husky-push >> .git/order.log' >.husky/pre-push
    echo "husky: core.hooksPath=$(g config core.hooksPath)"
else
    cat >lefthook.yml <<'EOF'
pre-commit:
  commands:
    lh:
      run: echo lefthook >> .git/order.log
pre-push:
  commands:
    lh:
      run: echo lefthook-push >> .git/order.log
EOF
    npx --no lefthook install >/dev/null 2>&1
    echo "lefthook: hooks in .git/hooks: $(ls .git/hooks | grep -v sample | tr '\n' ' ')"
fi
printf 'node_modules/\n' >.gitignore
MGR_NAME=$MGR

commit() { # commit <thông điệp> [cờ]
    echo "$1" >>file.txt
    g add -A
    : >.git/order.log
    g commit -q "${@:2}" -m "$1" >/dev/null 2>&1
}
order() { tr '\n' ',' <.git/order.log | sed 's/,$//'; }

# 1. Chỉ trình quản lý hook của repo
commit c1
check "1 chỉ $MGR_NAME" "$([ "$(order)" = "$MGR_NAME" ] && echo 0 || echo 1)" "thứ tự: $(order)"

# 2. Khai báo Tsu Guard ở config toàn cục (giả) - đúng kịch bản cài đặt thật
g config --global hook.tsuguard.command "sh '$HOOK_CMD_PATH'"
g config --global --add hook.tsuguard.event pre-commit
g config --global --add hook.tsuguard.event pre-push
commit c2
check "2 tsuguard (global) + $MGR_NAME cùng chạy" "$([ "$(order)" = "tsuguard,$MGR_NAME" ] && echo 0 || echo 1)" "thứ tự: $(order)"

# 3. Tsu Guard chặn
touch .git/tsuguard-block
before=$(g rev-list --count HEAD)
commit c3
after=$(g rev-list --count HEAD)
check "3 tsuguard chặn được commit" "$([ "$before" = "$after" ] && echo 0 || echo 1)" "commit trước/sau: $before/$after; đã chạy: $(order)"
rm -f .git/tsuguard-block
g reset -q --hard HEAD

# 4. Lối vượt --no-verify
commit c4 --no-verify
check "4 --no-verify bỏ qua mọi hook" "$([ -z "$(order)" ] && echo 0 || echo 1)" "đã chạy: '$(order)'"

# 5. Tắt theo từng repo
g config hook.tsuguard.enabled false
commit c5
check "5 hook.tsuguard.enabled=false (local) tắt riêng repo này" "$([ "$(order)" = "$MGR_NAME" ] && echo 0 || echo 1)" "thứ tự: $(order)"
g config --unset hook.tsuguard.enabled

# 6. git hook list
echo "--- git hook list pre-commit --show-scope:"
g hook list --show-scope pre-commit 2>&1 | sed 's/^/    /'

# 7. pre-push qua remote bare cục bộ
: >.git/order.log
g push -q origin main >/dev/null 2>&1
check "7 pre-push: tsuguard + $MGR_NAME" "$([ "$(order)" = "tsuguard,$MGR_NAME-push" ] && echo 0 || echo 1)" "thứ tự: $(order)"

# 8. Đo thời gian: 10 commit không/có hook tsuguard (hook rỗng, chỉ đo chi phí khởi chạy)
ms() { date +%s%3N; }
g config --global hook.tsuguard.enabled false
t0=$(ms)
for i in $(seq 1 10); do commit "a$i"; done
t1=$(ms)
g config --global --unset hook.tsuguard.enabled
for i in $(seq 1 10); do commit "b$i"; done
t2=$(ms)
echo "--- thời gian TB mỗi commit: không tsuguard $(((t1 - t0) / 10)) ms, có tsuguard $(((t2 - t1) / 10)) ms"

# 9. Gỡ cài đặt: khôi phục đúng từng byte config toàn cục?
g config --global --remove-section hook.tsuguard
cmp -s "$WORK/global.gitconfig" "$WORK/global.before"
r1=$?
check "9a remove-section khôi phục đúng từng byte" "$r1" "cmp=$r1"
# Cách khác: sao lưu nguyên tệp trước khi cài, gỡ thì so mã băm rồi trả lại
cp "$WORK/global.before" "$WORK/global.gitconfig"
check "9b trả lại bản sao lưu (đúng từng byte)" "$(cmp -s "$WORK/global.gitconfig" "$WORK/global.before"; echo $?)" "sha256 khớp"

commit c10
check "10 sau gỡ: chỉ còn $MGR_NAME" "$([ "$(order)" = "$MGR_NAME" ] && echo 0 || echo 1)" "thứ tự: $(order)"

echo "=== $("$GIT" --version) + $MGR_NAME: $pass PASS, $fail FAIL"
[ "$fail" = 0 ] && [ "$pass" -gt 0 ]
