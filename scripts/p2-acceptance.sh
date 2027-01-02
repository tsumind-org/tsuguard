#!/usr/bin/env bash
# Nghiệm thu Phase P2 (PLAN mục 6): husky THẬT của bản sao `tsumind` vẫn chạy cùng cổng Tsu Guard; R1-kiểu (khoá riêng)
# bị chặn ở pre-push sang remote giả lập public; gỡ cài đặt trả gitconfig đúng từng byte.
#
# An toàn (ADR-0002): mọi thứ trong thư mục tạm; GIT_CONFIG_GLOBAL/HOME/TSUGUARD_HOME tạm; remote là repo bare cục bộ;
# KHÔNG push đi đâu, KHÔNG sửa repo tsumind gốc (clone nông qua file://, node_modules chỉ symlink để đọc).
#
# Dùng: scripts/p2-acceptance.sh [thư-mục-chứa-git>=2.54] [đường-dẫn-tsumind]
set -uo pipefail

GIT_DIR_BIN=${1:-$HOME/.local/opt/git-2.56.1/bin}
REPO_HUSKY=${2:-$HOME/projects/tsumind-org/tsumind}
REPO=$(cd "$(dirname "$0")/.." && pwd)
TG="$REPO/target/debug/tsuguard"

(cd "$REPO" && cargo build -q -p tsuguard) || { echo "build lỗi"; exit 2; }
[ -x "$GIT_DIR_BIN/git" ] || { echo "thiếu Git ≥ 2.54 ở $GIT_DIR_BIN"; exit 2; }
[ -d "$REPO_HUSKY/.husky/_" ] || { echo "thiếu $REPO_HUSKY/.husky/_ (husky chưa cài trong tsumind)"; exit 2; }

WORK=$(mktemp -d "${TMPDIR:-/tmp}/tsuguard-p2-XXXXXX")
trap 'rm -rf "$WORK"' EXIT
export PATH="$GIT_DIR_BIN:$PATH"
export HOME="$WORK/home" GIT_CONFIG_GLOBAL="$WORK/home/.gitconfig" GIT_CONFIG_NOSYSTEM=1
export TSUGUARD_HOME="$WORK/tg" CLAUDE_CONFIG_DIR="$WORK/home/.claude"
mkdir -p "$HOME"
printf '[user]\n\tname = p2\n\temail = p2@example.invalid\n[commit]\n\tgpgsign = false\n' >"$GIT_CONFIG_GLOBAL"
cp "$GIT_CONFIG_GLOBAL" "$WORK/gitconfig.before"

pass=0
fail=0
check() { # check <tên> <0=đạt> <chi tiết>
    if [ "$2" = 0 ]; then echo "PASS  $1"; pass=$((pass + 1)); else echo "FAIL  $1 ($3)"; fail=$((fail + 1)); fi
}

git --version
git clone -q --depth 1 "file://$REPO_HUSKY" "$WORK/tsumind" || exit 2
cd "$WORK/tsumind" || exit 2
cp -r "$REPO_HUSKY/.husky/_" .husky/_
ln -s "$REPO_HUSKY/node_modules" node_modules
git config core.hooksPath .husky/_
# Đánh dấu husky đã chạy (chỉ trong bản sao; không add tệp này).
printf '\necho husky-pre-commit >> "$(git rev-parse --git-dir)/p2.log"\n' >>.husky/pre-commit
sed -i '2i echo husky-pre-push >> "$(git rev-parse --git-dir)/p2.log"' .husky/pre-push
git init -q --bare "$WORK/remote.git"
git remote set-url origin "$WORK/remote.git"
mkdir -p "$TSUGUARD_HOME"
printf '[[policy.destination]]\npattern = "%s"\nvisibility = "public"\n' "$WORK/remote.git" >"$TSUGUARD_HOME/config.toml"

"$TG" install --git
check "1 cài cổng Git" $? ""
git hook list --show-scope pre-commit | tee "$WORK/list.txt"
check "2 git hook list: tsuguard (global) + husky (hookdir)" \
    "$(grep -q 'global.*tsuguard' "$WORK/list.txt" && grep -qi 'hookdir' "$WORK/list.txt"; echo $?)" "$(tr '\n' ' ' <"$WORK/list.txt")"

git switch -q -c p2-thu
echo "p2" >p2-sach.md
git add p2-sach.md
git commit -qm "p2 sạch" 2>"$WORK/c1.err"
rc=$?
check "3 commit sạch qua được (husky lint-staged + tsuguard)" "$rc" "$(tail -3 "$WORK/c1.err")"
check "4 husky pre-commit của tsumind vẫn chạy" "$(grep -q husky-pre-commit .git/p2.log; echo $?)" "không thấy dấu husky"

mkdir -p keys && echo "khoá giả - không phải khoá thật" >keys/id_ed25519
git add -f keys/id_ed25519  # .gitignore của tsumind chặn sẵn; giả lập lỡ ép thêm
git commit -qm "lỡ thêm khoá" 2>"$WORK/c2.err"
rc=$?
check "5 pre-commit chỉ cảnh báo (fail-open), commit vẫn tạo" "$rc" ""
check "6 cảnh báo của Tsu Guard hiện khi commit" "$(grep -q 'Tsu Guard \[pre-commit\]' "$WORK/c2.err"; echo $?)" "$(head -3 "$WORK/c2.err")"

git push -q origin p2-thu 2>"$WORK/p.err"
rc=$?
check "7 pre-push sang remote public bị CHẶN" "$([ $rc -ne 0 ] && grep -q 'ĐÃ CHẶN' "$WORK/p.err"; echo $?)" "rc=$rc"
check "8 remote không nhận nhánh" "$(git --git-dir="$WORK/remote.git" rev-parse -q --verify refs/heads/p2-thu >/dev/null; [ $? -ne 0 ]; echo $?)" ""
check "9 husky pre-push vẫn chạy cùng" "$(grep -q husky-pre-push .git/p2.log; echo $?)" ""

"$TG" uninstall --git
cmp -s "$GIT_CONFIG_GLOBAL" "$WORK/gitconfig.before"
check "10 gỡ cài đặt: gitconfig đúng từng byte" $? "$(diff "$WORK/gitconfig.before" "$GIT_CONFIG_GLOBAL")"
git hook list pre-commit >"$WORK/list2.txt" 2>&1
check "11 sau gỡ chỉ còn hook của husky" "$(! grep -q tsuguard "$WORK/list2.txt"; echo $?)" ""
[ -z "$(git -C "$REPO_HUSKY" status --porcelain -- .husky)" ]
check "12 repo tsumind gốc không bị đụng (.husky sạch)" $? ""

echo "Tổng: $pass PASS, $fail FAIL"
[ "$fail" = 0 ]
