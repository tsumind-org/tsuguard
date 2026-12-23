#!/usr/bin/env bash
# kiem-tai-khoan-may.sh - đối chiếu tài khoản GitHub đăng nhập trên máy với DANH SÁCH TÀI KHOẢN MÁY (ADR-0004, ADR-0005).
#
# Danh sách (nguồn sự thật, CHỈ siêu dữ liệu - không token): $TAI_KHOAN_MAY hoặc ~/.local/share/tsumind/tai-khoan-may.tsv
# Mẫu: templates/tai-khoan-may.tsv. Cột (TAB): login  nhan_gh  vai_tro  pham_vi  ghi_chu
#   vai_tro: agent          tạo PR + tự gộp PR của máy (ADR-0002/0004) trong pham_vi
#            cam            đăng nhập trên máy nhưng agent KHÔNG BAO GIỜ dùng (vd. tài khoản giữ tên)
#            ngoai-pham-vi  dùng cho hệ khác trên máy (vd. UBND) - không bao giờ dùng cho repo TsuMIND
#            nguoi-duyet    người duyệt code owner/cổng: ĐƯỢC đăng nhập nhưng MUST NOT active; agent chỉ dùng cho
#                           `GH_TOKEN=$(gh auth token --user <nhãn>) gh pr review --approve` trong rào chắn ADR-0005
#
#   ./scripts/kiem-tai-khoan-may.sh              kiểm: thoát 1 nếu có tài khoản lạ hoặc tài khoản active không phải `agent`
#   ./scripts/kiem-tai-khoan-may.sh --vai-tro <login>
#                                                in vai trò của tác giả PR: agent | cam | ngoai-pham-vi | nguoi-duyet |
#                                                bot-dependabot | ngoai (không có trong danh sách => KHÔNG tự xử lý)
#   gh pr diff <số> --name-only | ./scripts/kiem-tai-khoan-may.sh --tep-nhay-cam
#                                                ADR-0005 mục 2.3: thoát 1 nếu PR chạm tệp nhạy cảm (chờ chủ dự án duyệt),
#                                                0 nếu không (VẪN phải đọc toàn diff), 2 nếu đầu vào rỗng (fail-closed)
#   ./scripts/kiem-tai-khoan-may.sh --pr <số> [--repo <o/r>]
#                                                HD3 (AGENT_PROTOCOL 6.3.1): PR có thuộc TÀI KHOẢN MÁY không - tác giả PR vai trò
#                                                `agent` VÀ mọi commit có tác giả + committer thuộc `agent`/`nguoi-duyet` (committer
#                                                `web-flow` và tác giả `dependabot[bot]` khi committer là tài khoản máy - commit gom
#                                                bằng cherry-pick - được chấp nhận). Thoát 0 = PR của máy (vẫn phải đủ rào chắn
#                                                ADR-0005 2.2); 1 = PR NGOÀI MÁY (báo chủ dự án NGAY, không Approve/gộp/deploy);
#                                                2 = không đọc được PR (fail-closed); 3 = PR Dependabot (ADR-0024: duyet-pr.py kiểm commit đã ký của bot).
#                                                Chỉ đọc (gh api GET). Người push không có trong API: ruleset ADR-0011 (bỏ duyệt cũ khi
#                                                push mới, người duyệt khác người push cuối) che phần đó.
#   KIEM_GH_STATUS=<tệp> ...                     (test) đọc output `gh auth status` từ tệp, nhãn = login
#   KIEM_PR_DATA=<tệp> ... --pr <số>             (test) đọc dữ liệu PR từ tệp: dòng `pr <login>` + các dòng
#                                                `commit <sha> <login tác giả|-> <login committer|->`
#
# Không in token: chỉ gọi `GH_TOKEN=$(gh auth token --user <nhãn>) gh api user` để biết login thật của nhãn.
set -euo pipefail

# --tep-nhay-cam không cần danh sách tài khoản (scripts/kiem-lan-a.py và CI gọi được khi máy không có tai-khoan-may.tsv).
# ADR-0005 mục 2.3 - lớp lọc tất định; không thay việc đọc diff.
ly_do_nhay_cam() {
  local p="$1" b="${1##*/}" lb
  lb="${b,,}"
  case "${p,,}" in
    .standards/*) return 1 ;;  # ngoại lệ: đối chiếu MANIFEST với tag (in chú ý ở nơi gọi)
    logs/handover/*.md) return 1 ;;  # phiếu là văn bản, không chạy: tên chứa "release"/"ban-quyen" không phải nhạy cảm (KN-0017)
    .github/workflows/*|.github/actions/*|*/.github/workflows/*|*/.github/actions/*) echo "workflow/cổng kiểm"; return ;;
    .github/rulesets/*|*/.github/rulesets/*) echo "ruleset"; return ;;
    .github/codeql/*|*/.github/codeql/*) echo "cấu hình cổng"; return ;;
    scripts/agent-hooks/*|*/scripts/agent-hooks/*) echo "hook bảo mật agent (SECURITY_BASELINE 12.9)"; return ;;
    .claude/settings*.json|*/.claude/settings*.json|.claude/hooks/*|*/.claude/hooks/*) echo "quyền/hook Claude Code (SECURITY_BASELINE 12.9)"; return ;;
    scripts/check-*|scripts/kiem-*|*/scripts/check-*|*/scripts/kiem-*) echo "script cổng kiểm"; return ;;
    *ban-quyen*) echo "cổng bản quyền"; return ;;
  esac
  case "$lb" in
    codeowners) echo "quyền duyệt (CODEOWNERS)"; return ;;
    # Tên gốc đúng bằng license/notice/... hoặc tệp khoá giấy phép: luôn nhạy cảm dù đuôi gì.
    license.*|notice.*|copying.*|authors.*|*license*key*) echo "bản quyền"; return ;;
    # Mã nguồn tên License*/Notice* (LicenseStore.cs) không phải văn bản bản quyền (LO-0014); `;;&` để vẫn xét các nhóm sau (ký, phát hành).
    license*|notice*|copying*|authors*)
      [[ "$lb" =~ \.(cs|ts|tsx|dart|rs|xaml|kt)$ ]] || { echo "bản quyền"; return; } ;;&
    .gitleaks*|dependabot.yml|dependabot.yaml) echo "cấu hình cổng"; return ;;
    wrangler.toml|wrangler.json|wrangler.jsonc|tauri.conf.json*|forkconfig.h|key.properties) echo "deploy/updater/ký"; return ;;
    *.keystore|*.jks|*.pfx|*.p12|*.snk|*.pem|*.pub|*.asc|*.gpg|*.cer|*.crt|*.key) echo "khoá/chứng thư"; return ;;
    funding.yml|funding.yaml|*ung-ho*|*ungho*|*donat*|*sponsor*) echo "kênh ủng hộ"; return ;;
    *release*|*publish*|*deploy*|*updater*|*signing*|*signature*|*codesign*) echo "phát hành/ký/updater"; return ;;
  esac
  [[ "$lb" =~ (^|[-_.])sign([-_.]|$) ]] && { echo "phát hành/ký/updater"; return; }
  return 1
}

if [[ "${1:-}" == --tep-nhay-cam ]]; then
  n=0; nc=0; std=0
  while IFS= read -r t || [[ -n "$t" ]]; do
    t="${t#./}"; [[ -z "${t// }" ]] && continue
    n=$((n + 1))
    [[ "${t,,}" == .standards/* ]] && std=1
    if ld=$(ly_do_nhay_cam "$t"); then echo "NHẠY CẢM ($ld): $t"; nc=$((nc + 1)); fi
  done
  (( n )) || { echo "kiem-tai-khoan-may: không có tệp nào ở đầu vào (gh pr diff lỗi?) - không duyệt thay." >&2; exit 2; }
  (( std )) && echo "CHÚ Ý: PR chạm .standards/ - chỉ duyệt thay khi MANIFEST.sha256 trùng byte với tag phát hành (ADR-0005 2.3)."
  if (( nc )); then echo "kiem-tai-khoan-may: $nc/$n tệp nhạy cảm - KHÔNG Approve thay, chờ chủ dự án (ADR-0005 2.3)."; exit 1; fi
  echo "kiem-tai-khoan-may: $n tệp, không tệp nhạy cảm theo danh sách - VẪN phải đọc toàn diff (ADR-0005 2.2)."; exit 0
fi

ds="${TAI_KHOAN_MAY:-$HOME/.local/share/tsumind/tai-khoan-may.tsv}"
[[ -f "$ds" ]] || { echo "kiem-tai-khoan-may: thiếu danh sách $ds (mẫu templates/tai-khoan-may.tsv)." >&2; exit 2; }

declare -A vai
while IFS=$'\t' read -r login _nhan v _rest; do
  [[ -z "${login// }" || "$login" == \#* || "$login" == login ]] && continue
  case "$v" in agent|cam|ngoai-pham-vi|nguoi-duyet) ;; *)
    echo "kiem-tai-khoan-may: vai trò không hợp lệ '$v' cho '$login' trong $ds." >&2; exit 2 ;;
  esac
  vai["${login,,}"]="$v"
done < "$ds"

vai_tro() {
  local l="${1,,}"
  case "$l" in dependabot\[bot\]|app/dependabot) echo bot-dependabot; return ;; esac
  echo "${vai[$l]:-ngoai}"
}

if [[ "${1:-}" == --pr ]]; then
  so="${2:-}"; repo=""
  [[ "$so" =~ ^[0-9]+$ ]] || { echo "Cách dùng: $0 --pr <số> [--repo <o/r>]" >&2; exit 2; }
  [[ "${3:-}" == --repo ]] && repo="${4:-}"
  if [[ -n "${KIEM_PR_DATA:-}" ]]; then
    du_lieu=$(cat -- "$KIEM_PR_DATA") || exit 2
  else
    [[ -n "$repo" ]] || repo=$(gh repo view --json nameWithOwner -q .nameWithOwner 2>/dev/null) || repo=""
    [[ -n "$repo" ]] || { echo "kiem-tai-khoan-may: không xác định được repo (thêm --repo <o/r>) - fail-closed." >&2; exit 2; }
    du_lieu=$(gh api "repos/$repo/pulls/$so" --jq '"pr \(.user.login)"' 2>/dev/null &&
      gh api --paginate "repos/$repo/pulls/$so/commits" \
        --jq '.[] | "commit \(.sha[0:12]) \(.author.login // "-") \(.committer.login // "-")"' 2>/dev/null) || {
      echo "kiem-tai-khoan-may: không đọc được PR $repo#$so (gh api lỗi) - fail-closed, KHÔNG Approve/gộp." >&2; exit 2; }
  fi
  tac_gia=$(awk '$1=="pr"{print $2; exit}' <<<"$du_lieu")
  [[ -n "$tac_gia" ]] || { echo "kiem-tai-khoan-may: thiếu tác giả PR - fail-closed." >&2; exit 2; }
  vtg=$(vai_tro "$tac_gia")
  if [[ "$vtg" == bot-dependabot ]]; then
    echo "kiem-tai-khoan-may: PR #$so của Dependabot - ADR-0024: duyet-pr.py tự kiểm mọi commit là commit đã ký của bot rồi mới duyệt + gộp."; exit 3
  fi
  may() { case "$(vai_tro "$1")" in agent|nguoi-duyet) return 0 ;; esac; return 1; }
  ngoai=0; nc=0; email_tron=0
  [[ "$vtg" == agent ]] || { echo "NGOÀI MÁY: tác giả PR '$tac_gia' vai trò '$vtg' (tự duyệt chỉ cho PR tác giả 'agent')"; ngoai=1; }
  while read -r loai sha ta cm _; do
    [[ "$loai" == commit ]] || continue
    nc=$((nc + 1))
    ok_cm=0; { [[ "$cm" == web-flow ]] || may "$cm"; } && ok_cm=1
    ok_ta=0; may "$ta" && ok_ta=1
    [[ $ok_ta == 0 && $(vai_tro "$ta") == bot-dependabot && $ok_cm == 1 && "$cm" != web-flow ]] && ok_ta=1
    [[ "$ta" == - || "$cm" == - ]] && (( ! ok_ta || ! ok_cm )) && email_tron=1
    [[ "$ta" == - ]] && ta="(email không gắn tài khoản GitHub)"
    [[ "$cm" == - ]] && cm="(email không gắn tài khoản GitHub)"
    if (( ! ok_ta || ! ok_cm )); then
      echo "NGOÀI MÁY: commit $sha tác giả '$ta' ($(vai_tro "$ta")) committer '$cm' ($([[ "$cm" == web-flow ]] && echo web-flow || vai_tro "$cm"))"
      ngoai=1
    fi
  done <<<"$du_lieu"
  (( nc )) || { echo "kiem-tai-khoan-may: PR #$so không có commit nào đọc được - fail-closed." >&2; exit 2; }
  if (( email_tron )); then
    echo "GỢI Ý: email commit không gắn tài khoản GitHub - nếu commit do máy tạo, đặt \`git config user.email <id>+<login>@users.noreply.github.com\` của tài khoản nguoi-duyet (ADR-0032) rồi tạo lại commit (LO-0020); KHÔNG nới rào chắn."
  fi
  if (( ngoai )); then
    echo "kiem-tai-khoan-may: PR #$so là PR NGOÀI MÁY - KHÔNG Approve/gộp/deploy, báo chủ dự án NGAY kèm gợi ý (AGENT_PROTOCOL 6.3.1)."
    exit 1
  fi
  echo "kiem-tai-khoan-may: PR #$so của máy (tác giả '$tac_gia', $nc commit) - vẫn phải đủ rào chắn ADR-0005 2.2 trước khi Approve."
  exit 0
fi

if [[ "${1:-}" == --vai-tro ]]; then
  [[ -n "${2:-}" ]] || { echo "Cách dùng: $0 --vai-tro <login>" >&2; exit 2; }
  vai_tro "$2"; exit 0
fi

# Kiểm CẤU HÌNH LƯU (hosts.yml), không phải token môi trường: GH_TOKEN/GITHUB_TOKEN làm gh báo tài khoản môi trường là active,
# che tài khoản active thật (lỗi báo OK giả, 02/12/2026). Dòng "(GH_TOKEN)"/"(GITHUB_TOKEN)" trong output cũng bị bỏ qua.
unset GH_TOKEN GITHUB_TOKEN GH_ENTERPRISE_TOKEN GITHUB_ENTERPRISE_TOKEN
if [[ -n "${KIEM_GH_STATUS:-}" ]]; then status=$(cat -- "$KIEM_GH_STATUS"); else status=$(gh auth status 2>&1 || true); fi
status=$(awk '/Logged in to .* account /{skip=($0 ~ /\((GH|GITHUB)(_ENTERPRISE)?_TOKEN\)/)} !skip' <<<"$status")
mapfile -t nhans < <(sed -n 's/.*Logged in to [^ ]* account \([^ ]*\).*/\1/p' <<<"$status")
(( ${#nhans[@]} )) || { echo "kiem-tai-khoan-may: không đọc được tài khoản nào từ gh auth status." >&2; exit 2; }
# Nhãn active = tài khoản ngay trước dòng "Active account: true" (ADR-0005 mục 2.1).
active=$(awk '/Logged in to .* account /{for(i=1;i<=NF;i++) if($i=="account"){a=$(i+1)}} /Active account: true/{print a; exit}' <<<"$status")
[[ -n "$active" ]] || { echo "kiem-tai-khoan-may: không xác định được tài khoản active từ gh auth status (fail-closed)." >&2; exit 2; }

loi=0
# Tra login thật của mọi nhãn SONG SONG: mỗi `gh api user` có thể mất ~6 giây khi mạng chậm; tuần tự 4 nhãn vượt giới hạn 25 giây
# của hook ghi GitHub (fail-closed chặn mọi thao tác ghi, 05/12/2026).
tmp_login=$(mktemp -d) && chmod 700 "$tmp_login"
trap 'rm -rf -- "$tmp_login"' EXIT
if [[ -z "${KIEM_GH_STATUS:-}" ]]; then
  for i in "${!nhans[@]}"; do
    ( GH_TOKEN=$(gh auth token --user "${nhans[$i]}") gh api user -q .login >"$tmp_login/$i" 2>/dev/null || : >"$tmp_login/$i" ) &
  done
  wait
fi
printf '%-28s %-28s %-14s %s\n' "nhãn gh" "login thật" "vai trò" "active"
for i in "${!nhans[@]}"; do
  n=${nhans[$i]}
  if [[ -n "${KIEM_GH_STATUS:-}" ]]; then login="$n"
  else login=$(<"$tmp_login/$i"); [[ -n "$login" ]] || login="?"; fi
  v=$(vai_tro "$login")
  la=""; [[ "$n" == "$active" ]] && la="ACTIVE"
  printf '%-28s %-28s %-14s %s\n' "$n" "$login" "$v" "$la"
  [[ "$v" == ngoai ]] && { echo "  LỖI: '$login' không có trong danh sách tài khoản máy - thêm (kèm vai trò) hoặc đăng xuất." >&2; loi=1; }
  if [[ -n "$la" && "$v" != agent ]]; then
    echo "  LỖI: tài khoản active '$login' có vai trò '$v' - active MUST là 'agent': gh auth switch --user <nhãn agent>" >&2; loi=1
  fi
done
(( loi == 0 )) && echo "kiem-tai-khoan-may: OK." || echo "kiem-tai-khoan-may: KHÔNG ĐẠT (ADR-0004 2.1 / ADR-0005 2.1)." >&2
exit $loi
