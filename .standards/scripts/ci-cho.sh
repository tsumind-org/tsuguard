#!/usr/bin/env bash
# ci-cho.sh - chờ CI theo SHA tới khi XONG, tự xử lý sự cố GitHub Actions/Webhooks, in kết luận gọn (AGENT_PROTOCOL 4.3.2).
# Gộp: tsulink `scripts/ci-cho.sh` (KN3), tsufiles `tools/kich-lai-ci.sh` (KN2), tsumind `scripts/cho-ci.sh` (KN2) - 03/12/2026.
#
# Chạy MỘT lần trong tiến trình nền (Bash run_in_background) - tiến trình tự báo khi thoát; agent KHÔNG vòng echo/sleep.
#
# Cách dùng:
#   .standards/scripts/ci-cho.sh                 # commit HEAD của nhánh hiện tại
#   .standards/scripts/ci-cho.sh 192 193         # một hoặc nhiều PR
#   .standards/scripts/ci-cho.sh <SHA>           # một commit (không tự dispatch được vì không biết nhánh)
#   .standards/scripts/ci-cho.sh --tat-ca        # mọi PR mở của tài khoản agent (thay `kich-lai-ci.sh`)
#   .standards/scripts/ci-cho.sh --khong-kich 192  # chỉ chờ + chẩn đoán, không dispatch
#
# Mỗi nhịp (NHIP giây, mặc định 60), với từng đích:
#   1. Đọc check-run của app `github-actions` gắn SHA (`commits/<sha>/check-runs`) - KHÔNG dùng `gh pr checks --watch` (đọc bảng check
#      của PR qua webhook, báo "no checks reported" và thoát ngay khi GitHub sự cố) và KHÔNG dùng bộ lọc `actions/runs?head_sha=` (trễ
#      đúng lúc sự cố). Check của ứng dụng ngoài (GitGuardian, CodeQL default) không được tính là "CI đã chạy".
#   2. Chưa có check nào sau TRE giây (mặc định 600) ⇒ tra githubstatus.com, in trạng thái, rồi gọi `gh workflow run <wf> --ref <nhánh>`
#      MỘT lần cho SHA đó với mọi workflow có cả `workflow_dispatch:` và `pull_request` (đo 03/12/2026: dispatch đi qua API,
#      không qua hàng đợi webhook, tạo run ngay cả lúc Actions `major_outage`; run gắn SHA đầu nhánh nên ruleset tính).
#      Đặt CI_CHO_WORKFLOWS="ci.yml security.yml" để chỉ định tay.
#   2b. Có check mà không check nào đang chạy CHƯA đủ để kết luận XANH (phiếu LO-0002 tsulink 04/12/2026: workflow CodeQL xong trong khi
#      workflow CI 10 job chưa tạo check-run nào ⇒ báo XANH sớm). Chỉ kết luận khi ĐỦ: (a) không còn workflow run `queued`/`in_progress`/
#      `pending`/`requested` gắn SHA (`actions/runs?head_sha=` - chỉ dùng để CHẶN, không để xác nhận; API lỗi ⇒ bỏ qua lớp này);
#      (b) xanh ổn định qua 2 nhịp liên tiếp với cùng số check; (c) đích là PR ⇒ đủ check bắt buộc của ruleset nhánh đích, thiếu thì
#      chờ thêm tới TRE giây (workflow xếp hàng chậm) rồi mới kết luận thiếu (mã 5).
#   3. Kết luận theo check-run MỚI NHẤT theo tên (như ruleset xét): chạy lại job trên cùng SHA hay run trùng (dispatch + sự kiện PR tới
#      trễ) không làm đếm đôi, check đỏ cũ đã chạy lại xanh không bị tính (phiếu KN4 03/12/2026).
#   4. Đã dispatch cho SHA đó ⇒ sau khi xanh chờ thêm CI_CHO_SAU_KICH giây (mặc định 300) cho run trễ của sự kiện PR (đo 03/12: trễ
#      8 phút 29 giây); run trễ xuất hiện ⇒ chờ nó xong rồi mới kết luận.
#   5. Mọi đích xong ⇒ in kết luận; đỏ ⇒ in tên job + dòng lỗi/test hỏng (không mở log dài). Đích là PR ⇒ đối chiếu check bắt buộc của
#      ruleset + bảo vệ nhánh cổ điển của nhánh đích: thiếu tên nào ⇒ in ra, thoát 5. Xanh mà PR vẫn `blocked` ⇒ in LƯU Ý (mã 0).
#
# LO-0071: check không bắt buộc của ứng dụng ngoài đỏ (vd. CodeQL có cảnh báo mới), chưa xong sau TRE giây, hoặc còn luồng bình luận mở ⇒ in "CÒN VIỆC"
# thay cho "XANH", mã vẫn 0: mã 0 thì phải đọc dòng kết luận, chỉ "XANH" mới là xong.
# Mã thoát: 0 mọi check github-actions và check bắt buộc xanh · 1 có check đỏ · 2 hết trần HAN_CHO (mặc định 5400 giây) · 3 hết trần, không có run nào VÀ GitHub đang
#           sự cố (chạy lại sau khi githubstatus hết sự cố) · 4 lỗi dùng/công cụ · 5 xanh nhưng thiếu check bắt buộc của ruleset
#           (thường do workflow thiếu `workflow_dispatch` nên không tự kích được - GIT_WORKFLOW 4.6) · 6 PR đã gộp hoặc đã đóng nên thôi chờ.
# LO-0066: check có `conclusion` thì coi là xong dù `status` còn kẹt `in_progress`; `stale` và `startup_failure` là đỏ; workflow hỏng lúc khởi động
# không sinh check-run nên đọc thêm danh sách workflow run; check bắt buộc của ứng dụng ngoài github-actions cũng phải xong và xanh.
# CẤM (script không bao giờ làm, agent cũng không): commit rỗng, đóng/mở PR lặp, `gh pr merge --admin`, thêm `bypass_actors`, tắt check
# bắt buộc, nhờ phiên khác duyệt/gộp hộ.
# Token: GH_TOKEN có sẵn thì dùng; không thì `gh auth token --user $GH_USER` (mặc định tsumind-dev; nhãn `tsudev-tsudev` nay là tài khoản `cam` - ADR-0002, 13.0.1) - không bao giờ in token.
set -euo pipefail

HAN_CHO="${HAN_CHO:-5400}"
NHIP="${NHIP:-60}"
TRE="${TRE:-600}"
SAU_KICH="${CI_CHO_SAU_KICH:-300}"
GH_USER="${GH_USER:-tsumind-dev}"
for _v in HAN_CHO TRE SAU_KICH; do # số học bash chỉ nhận số nguyên: giá trị lẻ làm so sánh trần luôn sai ⇒ treo
  [[ "${!_v}" =~ ^[0-9]+$ ]] || { echo "ci-cho: $_v phải là số giây nguyên (được '${!_v}')" >&2; exit 4; }
done
KICH=1
TAT_CA=0
DICH=()
for a in "$@"; do
  case "$a" in
    --khong-kich) KICH=0 ;;
    --tat-ca) TAT_CA=1 ;;
    -h|--help) sed -n '2,/^set /{/^#/p}' "$0"; exit 0 ;;
    -*) echo "ci-cho: tham số lạ: $a" >&2; exit 4 ;;
    *) DICH+=("$a") ;;
  esac
done
for c in gh git curl python3; do
  command -v "$c" >/dev/null 2>&1 || { echo "ci-cho: thiếu $c" >&2; exit 4; }
done
if [[ -z "${GH_TOKEN:-}" ]]; then
  GH_TOKEN="$(gh auth token --user "$GH_USER" 2>/dev/null || gh auth token 2>/dev/null || true)"
fi
[[ -n "$GH_TOKEN" ]] || { echo "ci-cho: không lấy được token gh" >&2; exit 4; }
export GH_TOKEN
# Repo đích: REPO > remote `origin` > `gh repo view`. KHÔNG dựa vào mặc định của gh trước: ở hard fork có remote `upstream`
# mà chưa `gh repo set-default`, `gh repo view` trả repo upstream (phiếu LO1 tsufiles 03/12/2026).
repo_tu_url() { # git@github.com:o/r.git | https://github.com/o/r(.git) | ssh://git@github.com/o/r ⇒ o/r
  local u="${1%.git}"; u="${u%/}"
  [[ "$u" =~ github\.com[:/]([^/]+)/([^/]+)$ ]] && echo "${BASH_REMATCH[1]}/${BASH_REMATCH[2]}"
  return 0
}
if [[ -z "${REPO:-}" ]]; then
  REPO="$(repo_tu_url "$(git remote get-url origin 2>/dev/null || true)")"
  [[ -n "$REPO" ]] || REPO="$(gh repo view --json nameWithOwner --jq .nameWithOwner 2>/dev/null || true)"
fi
[[ "$REPO" =~ ^[^/[:space:]]+/[^/[:space:]]+$ ]] || { echo "ci-cho: không xác định được REPO (đặt REPO=org/ten)" >&2; exit 4; }

# Đọc API GitHub: chỉ in kết quả khi THÀNH CÔNG (khi lỗi HTTP, `gh api --jq` in thân JSON của lỗi ra stdout - dễ bị hiểu là dữ liệu).
# Mã: 0 đạt · 44 không tồn tại (404) · 43 không được phép (403 không phải giới hạn tần suất) · 1 lỗi tạm thời (mạng, 429, 5xx...).
doc_api() { # doc_api <đường dẫn> <biểu thức jq>
  local out rc=0 tep
  tep=$(mktemp)
  out=$(gh api "$1" --jq "$2" 2>"$tep") || rc=$?
  if (( rc )); then
    if grep -q 'HTTP 404' "$tep"; then rc=44
    elif grep -q 'HTTP 403' "$tep" && ! grep -qi 'rate limit' "$tep" && ! grep -qi 'rate limit' <<<"$out"; then rc=43
    else rc=1; fi
    rm -f "$tep"
    return "$rc"
  fi
  rm -f "$tep"
  [[ -z "$out" ]] || printf '%s\n' "$out"
}
thu_lai() { # thu_lai <hàm> <tham số...>: chạy lại tối đa 5 lần khi lỗi tạm thời (mã 1); mã khác trả ngay
  local i rc out
  for i in 1 2 3 4 5; do
    rc=0; out=$("$@") || rc=$?
    if (( rc != 1 )); then [[ -z "$out" ]] || printf '%s\n' "$out"; return "$rc"; fi
    (( i == 5 )) || sleep "$NHIP"
  done
  return 1
}
loi_api() { echo "ci-cho: $1 lỗi (gh api: mạng, giới hạn tần suất, token hoặc quyền) - thoát 4, KHÔNG phải CI đỏ" >&2; exit 4; }

if (( TAT_CA )); then
  toi=$(thu_lai doc_api user .login) || loi_api "đọc tài khoản"
  ds_pr=$(thu_lai doc_api "repos/$REPO/pulls?state=open&per_page=100" ".[] | select(.user.login == \"$toi\") | .number") || loi_api "đọc danh sách PR mở của $REPO"
  mapfile -t DICH < <([[ -z "$ds_pr" ]] || printf '%s\n' "$ds_pr")
  (( ${#DICH[@]} )) || { echo "ci-cho: $REPO không có PR mở của $toi"; exit 0; }
fi
(( ${#DICH[@]} )) || DICH=(HEAD)

# Workflow dispatch được: có workflow_dispatch và chạy cho PR (tạo check bắt buộc). Đọc từ cây làm việc (cùng nhánh với đích thường gặp).
workflows() {
  if [[ -n "${CI_CHO_WORKFLOWS:-}" ]]; then
    printf '%s\n' $CI_CHO_WORKFLOWS
    return
  fi
  local top; top=$(git rev-parse --show-toplevel 2>/dev/null) || return 0
  local f
  for f in "$top"/.github/workflows/*.yml "$top"/.github/workflows/*.yaml; do
    [[ -f "$f" ]] || continue
    grep -qE '^\s*workflow_dispatch\s*:' "$f" || continue
    grep -qE '^\s*pull_request\s*:|^on:\s*\[?.*\bpull_request\b' "$f" || continue
    basename "$f"
  done
}

su_co_github() { # in một dòng khi có thành phần liên quan không operational hoặc sự cố chưa giải quyết; im lặng khi ổn
  # Giữ phản hồi trong biến rồi mới phân tích: không ống `curl | python` (Scorecard Pinned-Dependencies downloadThenRun, phiếu RQ1).
  local tt
  tt="$(curl -fsS --max-time 15 https://www.githubstatus.com/api/v2/summary.json 2>/dev/null)" || tt=""
  python3 -I -c '
import json, sys
d = json.load(sys.stdin)
quan_trong = {"Actions", "Webhooks", "Pull Requests", "API Requests", "Git Operations"}
loi = ["%s=%s" % (c["name"], c["status"]) for c in d["components"] if c["name"] in quan_trong and c["status"] != "operational"]
su_co = ["sự cố: " + i["name"] for i in d.get("incidents", []) if i.get("status") != "resolved"]
if loi or su_co:
    print("GitHub đang sự cố: " + "; ".join(loi + su_co))
' <<<"$tt" 2>/dev/null || echo "không đọc được githubstatus.com"
}

giai() { # giai <đích> ⇒ "sha nhánh base trạng_thái" (nhánh/base "-" khi không biết; base chỉ có với PR; trạng thái: open|merged|closed|-)
  local d="$1"
  if [[ "$d" =~ ^[0-9]+$ ]]; then
    doc_api "repos/$REPO/pulls/$d" '.head.sha + " " + .head.ref + " " + (.base.ref // "-") + " " + (if .merged_at then "merged" else (.state // "open") end)'
  elif [[ "$d" == HEAD ]]; then
    echo "$(git rev-parse HEAD) $(git rev-parse --abbrev-ref HEAD) - -"
  elif [[ "$d" =~ ^[0-9a-f]{40}$ ]]; then
    echo "$d - - -"
  else # SHA rút gọn, tên nhánh, thẻ: bộ lọc head_sha của GitHub chỉ nhận SHA đủ, thiếu là không thấy workflow run nào
    doc_api "repos/$REPO/commits/$d" '.sha + " - - -"'
  fi
}

# Check-run MỚI NHẤT theo tên (ruleset chỉ xét bản mới nhất): started_at null (đang xếp hàng) coi là mới nhất; hoà thì id lớn hơn.
MOI_NHAT_MOI_APP='[.check_runs[]] | group_by([.name, .app.slug]) | map(max_by([(.started_at // "9999"), .id]))'
MOI_NHAT='group_by(.name) | map(max_by([(.started_at // "9999"), .id]))'
DO='(.conclusion == "failure" or .conclusion == "timed_out" or .conclusion == "cancelled" or .conclusion == "action_required" or .conclusion == "startup_failure" or .conclusion == "stale")'
XONG='(.status == "completed" or .conclusion != null)'

tom_tat() { # tom_tat <sha> ⇒ "tổng chưa_xong đỏ sót" của check-run github-actions mới nhất theo tên; sót = số check ngoài trang đầu (100)
  doc_api "repos/$REPO/commits/$1/check-runs?per_page=100" "
    ((.total_count // 0) - (.check_runs | length) | if . > 0 then . else 0 end) as \$sot | [.check_runs[] | select(.app.slug == \"github-actions\")] | $MOI_NHAT | . as \$r
    | \"\\(\$r | length) \\([\$r[] | select($XONG | not)] | length) \\([\$r[] | select($DO)] | length) \\(\$sot)\"" || echo "0 0 0 0"
}

run_dang_chay() { # run_dang_chay <sha> [id run bỏ qua, cách nhau dấu phẩy] ⇒ số workflow run gắn SHA còn xếp hàng/đang chạy (lỗi API ⇒ 0: lớp này chỉ chặn, không xác nhận)
  local n
  n=$(gh api "repos/$REPO/actions/runs?head_sha=$1&per_page=100" --jq "[.workflow_runs[]
        | select(.status == \"queued\" or .status == \"in_progress\" or .status == \"pending\" or .status == \"requested\")
        | select(.conclusion == null) | select(.id as \$i | [${2:-}] | index(\$i) | not)] | length" 2>/dev/null) || n=0
  [[ "$n" =~ ^[0-9]+$ ]] || n=0
  echo "$n"
}

check_ket() { # check_ket <sha>: "tên<TAB>id run<TAB>id job" của check đã có kết luận mà status chưa `completed` (GitHub quên đóng, LO-0066)
  doc_api "repos/$REPO/commits/$1/check-runs?per_page=100" "
    [.check_runs[] | select(.app.slug == \"github-actions\")] | $MOI_NHAT | .[] | select(.status != \"completed\" and .conclusion != null)
    | \"\\(.name)\t\\(.html_url // \"\" | capture(\"runs/(?<r>[0-9]+)\").r // \"\")\t\\(.id)\"" || true
}

run_hong() { # run_hong <sha>: "tên<TAB>kết luận<TAB>url" của workflow mà run MỚI NHẤT hỏng nhưng không sinh check-run nào (LO-0066)
  # Tệp workflow lỗi cho `startup_failure`, hoặc `failure` với 0 job (đo: tsulink run 47477551976). Có check-run thì tom_tat đã tính, ở đây bỏ qua.
  local co ds rc=0
  ds=$(doc_api "repos/$REPO/actions/runs?head_sha=$1&per_page=100" "
    [.workflow_runs[]] | group_by(.workflow_id // .name) | map(max_by(.id)) | .[] | select($DO)
    | \"\\(.check_suite_id // 0)\t\\(.name)\t\\(.conclusion)\t\\(.html_url // \"\")\"") || rc=$?
  (( rc == 0 )) || return "$rc"
  [[ -n "$ds" ]] || return 0
  co=$(doc_api "repos/$REPO/commits/$1/check-runs?per_page=100" '.check_runs[] | .check_suite.id // empty') || return $?
  awk -F'\t' -v OFS='\t' 'NR == FNR { co[$1] = 1; next } !($1 in co) { print $2, $3, $4 }' <(printf '%s\n' "$co") <(printf '%s\n' "$ds")
}

ngoai_do() { # ngoai_do <sha> <base>: check bắt buộc KHÔNG do github-actions tạo (ứng dụng ngoài, commit status) mà đang đỏ. Mã 1 = không xác định
  local can co x
  can=$(ds_bat_buoc "$2" 2>/dev/null) || return 1
  [[ -n "$can" ]] || return 0
  co=$(doc_api "repos/$REPO/commits/$1/check-runs?per_page=100" "
    [.check_runs[] | select(.app.slug != \"github-actions\")] | $MOI_NHAT | .[] | select($DO) | .name") || return 1
  x=$(doc_api "repos/$REPO/commits/$1/status" '.statuses[] | select(.state == "failure" or .state == "error") | .context') || return 1
  comm -12 <(printf '%s\n' "$can") <(printf '%s\n%s\n' "$co" "$x" | sed '/^$/d' | sort -u)
}

ngoai_moi() { # ngoai_moi <sha> <hong|cho>: tên check ứng dụng ngoài và commit status, kể cả KHÔNG bắt buộc, đang đỏ hoặc chưa xong (LO-0071)
  local co x loc="$DO" tt='.state == "failure" or .state == "error"'
  [[ "$2" == hong ]] || { loc="$XONG | not"; tt='.state == "pending"'; }
  co=$(doc_api "repos/$REPO/commits/$1/check-runs?per_page=100" "$MOI_NHAT_MOI_APP | .[] | select(.app.slug != \"github-actions\") | select($loc) | .name") || return 1
  x=$(doc_api "repos/$REPO/commits/$1/status" ".statuses[] | select($tt) | .context") || return 1
  printf '%s\n%s\n' "$co" "$x" | sed '/^$/d' | sort -u
}

luong_mo() { # luong_mo <số PR> <base> ⇒ rỗng = không còn luồng mở | "chan <n>" = còn n luồng, ruleset đòi (hoặc không đọc được ruleset) | "luu <n>" = còn n luồng, không đòi | "?"
  local doi n rc=0
  doi=$(doc_api "repos/$REPO/rules/branches/$2" '[.[] | select(.type == "pull_request") | .parameters.required_review_thread_resolution] | any') || rc=$?
  (( rc != 1 )) || { echo "?"; return 0; }
  (( rc != 44 )) || doi=false   # 44 = không có luật; 43 = thiếu quyền đọc ruleset (repo Private gói Free): vẫn đọc luồng, còn luồng thì coi như bị đòi
  (( rc != 43 )) || doi=true
  # shellcheck disable=SC2016  # $o, $r, $n là biến của GraphQL
  n=$(gh api graphql -f query='query($o:String!,$r:String!,$n:Int!){repository(owner:$o,name:$r){pullRequest(number:$n){reviewThreads(first:100){pageInfo{hasNextPage} nodes{isResolved}}}}}' \
        -f o="${REPO%%/*}" -f r="${REPO#*/}" -F n="$1" --jq '.data.repository.pullRequest.reviewThreads | if .pageInfo.hasNextPage then "?" else ([.nodes[] | select(.isResolved | not)] | length) end' 2>/dev/null) || n="?"
  if [[ ! "$n" =~ ^[0-9]+$ ]]; then [[ "$doi" != true ]] || echo "?"
  elif (( n > 0 )); then echo "$([[ "$doi" == true ]] && echo chan || echo luu) $n"; fi
}

ds_bat_buoc() { # ds_bat_buoc <base>: tên check bắt buộc của nhánh base. Mã 1 = KHÔNG XÁC ĐỊNH (API lỗi tạm thời)
  local can x rc
  # Hai nguồn: ruleset (rules/branches) + bảo vệ nhánh cổ điển (branches/<base>/protection - cần quyền admin, thiếu quyền thì bỏ qua).
  # 404 = không có luật; 403 = thiếu quyền admin hoặc gói Free với repo riêng tư, không bao giờ đọc được ⇒ bỏ qua nguồn đó.
  rc=0; x=$(doc_api "repos/$REPO/rules/branches/$1" '.[] | select(.type == "required_status_checks")
             | .parameters.required_status_checks[].context') || rc=$?
  (( rc != 1 )) || return 1
  (( rc != 43 )) || echo "  LƯU Ý: không có quyền đọc ruleset nhánh '$1' (repo riêng tư gói Free?) - chưa đối chiếu check bắt buộc của ruleset" >&2
  can="$x"
  rc=0; x=$(doc_api "repos/$REPO/branches/$1/protection/required_status_checks" '.contexts[]') || rc=$?
  (( rc != 1 )) || return 1
  printf '%s\n%s\n' "$can" "$x" | sed '/^$/d' | sort -u
}

thieu_bat_buoc() { # thieu_bat_buoc <sha> <base>: tên check bắt buộc của nhánh base chưa có check-run (mọi app) hay commit status ĐÃ XONG trên SHA
  # Mã 1 = KHÔNG XÁC ĐỊNH (API lỗi tạm thời): nơi gọi phải thử lại, không được coi là "không thiếu gì" (LO-0007).
  local can co x
  can=$(ds_bat_buoc "$2") || return 1
  [[ -n "$can" ]] || return 0
  co=$(doc_api "repos/$REPO/commits/$1/check-runs?per_page=100" "$MOI_NHAT_MOI_APP | .[] | select($XONG) | .name") || return 1
  x=$(doc_api "repos/$REPO/commits/$1/status" '.statuses[] | select(.state != "pending") | .context') || return 1
  co=$(printf '%s\n%s\n' "$co" "$x" | sort -u)
  comm -23 <(printf '%s\n' "$can") <(printf '%s\n' "$co")
}

in_loi() { # in_loi <sha>: tên job đỏ (mới nhất theo tên) + dòng lỗi/test hỏng (đủ để sửa mà không mở log dài)
  local ds run
  ds=$(gh api "repos/$REPO/commits/$1/check-runs?per_page=100" --jq "
    [.check_runs[] | select(.app.slug == \"github-actions\")] | $MOI_NHAT | .[] | select($DO)
    | \"\\(.name)\\t\\(.conclusion)\\t\\(.html_url)\"" 2>/dev/null || true)
  [[ -n "$ds" ]] || return 0
  awk -F'\t' '{ printf "  - %s [%s] %s\n", $1, $2, $3 }' <<<"$ds"
  # Run id lấy từ html_url của check-run (…/actions/runs/<id>/job/<id>) - KHÔNG dùng bộ lọc actions/runs?head_sha= (sót run lúc sự cố,
  # lẫn run đỏ cũ đã chạy lại).
  for run in $(grep -oE '/actions/runs/[0-9]+' <<<"$ds" | grep -oE '[0-9]+$' | sort -u); do
    gh run view "$run" -R "$REPO" --log-failed 2>/dev/null | sed 's/^.*Z //' |
      grep -E '^\s*(FAIL|✕|not ok|Tests:|Test Suites:|error(\[E[0-9]+\])?:|LỖI|TRƯỢT|HỎNG)|● .* › |##\[error\]|panicked at' |
      sort -u | head -25 || true
  done
}

echo "ci-cho: $REPO, đích: ${DICH[*]} (trần ${HAN_CHO}s, tự dispatch sau ${TRE}s: $([[ $KICH == 1 ]] && echo có || echo không))"
declare -A THAY_LUC=() DA_KICH=() DA_DISPATCH=() XANH_LUC=() DA_BAO_TRE=() KQ=() XANH_TONG=() DA_BAO_RUN=() THIEU_LUC=() DA_BAO_THIEU=() LOI_API=() KET_LUC=() LOI_RUN=() DA_BAO_SOT=() NGOAI_LUC=() DA_BAO_NGOAI=()
bat_dau=$SECONDS
da_bao=0
while :; do
  troi=$((SECONDS - bat_dau))
  xong=0
  khong_run=0
  for d in "${DICH[@]}"; do
    sha="" nhanh="" base="" tt_pr=""
    rc=0; dong=$(giai "$d") || rc=$?
    (( rc )) || read -r sha nhanh base tt_pr <<<"$dong" || true
    # Lỗi API tạm thời (mạng, giới hạn tần suất): trước đây `read` gặp dòng rỗng, `set -e` thoát mã 1 không in gì, giống "CI đỏ" (LO-0007).
    if (( rc == 44 )); then
      sha="-" # không tồn tại: báo ở dưới
    elif (( rc )) || [[ -z "$sha" ]]; then
      LOI_API[$d]=$(( ${LOI_API[$d]:-0} + 1 ))
      (( LOI_API[$d] < 5 )) || loi_api "đọc đích $d ở $REPO 5 lần liên tiếp đều"
      echo "ci-cho: đọc đích $d lỗi tạm thời (lần ${LOI_API[$d]}/5) - thử lại nhịp sau"
      continue
    fi
    LOI_API[$d]=0
    # gh api 404 kèm --jq vẫn in "  -" (null + " ") ⇒ sha = "-": trước đây đi tiếp và thoát 1 như "đỏ" (phiếu LO1).
    if [[ ! "${sha:-}" =~ ^[[:alnum:]]{4,64}$ || "$sha" == null ]]; then # đích không tồn tại/không đọc được = lỗi dùng (mã 4)
      if [[ "$d" =~ ^[0-9]+$ ]]; then
        echo "ci-cho: không thấy PR $d ở $REPO (repo fork? đặt REPO=org/ten hoặc \`gh repo set-default\`)" >&2
      else echo "ci-cho: không giải được đích $d" >&2; fi
      exit 4
    fi
    if [[ "$tt_pr" == merged || "$tt_pr" == closed ]]; then # không còn gì để chờ (LO-0066: tsumind #678 chờ 85 phút sau khi đã gộp)
      KQ[$d]="$sha 0 0 $tt_pr"
      xong=$((xong + 1))
      continue
    fi
    read -r tong chua so_do sot < <(tom_tat "$sha")
    if (( sot > 0 )); then # chưa đọc hết thì không được kết luận xanh
      [[ -n "${DA_BAO_SOT[$sha]:-}" ]] || { DA_BAO_SOT[$sha]=1; echo "ci-cho: $d có hơn 100 check-run, $sot check chưa đọc được - không kết luận, tự xem bằng \`gh pr checks\`"; }
      continue
    fi
    rc=0; hong=$(run_hong "$sha") || rc=$?
    if (( rc == 1 )); then # lỗi tạm thời: thử lại, không được coi là "không workflow nào hỏng"
      LOI_RUN[$sha]=$(( ${LOI_RUN[$sha]:-0} + 1 ))
      (( LOI_RUN[$sha] < 5 )) || loi_api "đọc danh sách workflow run của ${sha:0:12} 5 lần liên tiếp đều"
      continue
    fi
    LOI_RUN[$sha]=0
    if (( chua == 0 )) && { (( tong > 0 )) || [[ -n "$hong" ]]; }; then
      ket=$(check_ket "$sha")
      bo=""
      [[ -n "$ket" ]] || KET_LUC[$sha]=""
      if [[ -n "$ket" ]]; then # chỉ bỏ run của check kẹt sau TRE giây: trước đó có thể run còn job sắp chạy
        : "${KET_LUC[$sha]:=$SECONDS}"
        (( SECONDS - KET_LUC[$sha] < TRE )) || bo=$(cut -f2 <<<"$ket" | sed '/^$/d' | sort -u | paste -sd, -)
      fi
      dang=$(run_dang_chay "$sha" "$bo")
      if (( dang > 0 )); then # (a) LO-0002: workflow khác còn xếp hàng/đang chạy, chưa có check-run
        XANH_TONG[$sha]=""
        [[ -n "${DA_BAO_RUN[$sha]:-}" ]] || { DA_BAO_RUN[$sha]=1; echo "ci-cho: $d ($tong check xanh) còn $dang workflow run chưa xong - chờ tiếp"; }
        continue
      fi
      if [[ -n "$hong" ]]; then # workflow hỏng trước khi sinh job: không check nào sẽ tới từ nó
        KQ[$d]="$sha $tong $((so_do + $(wc -l <<<"$hong"))) ${base:--}"
        xong=$((xong + 1))
        continue
      fi
      if [[ "${XANH_TONG[$sha]:-}" != "$tong" ]]; then # (b) xanh phải ổn định 2 nhịp liên tiếp, cùng số check
        XANH_TONG[$sha]=$tong
        continue
      fi
      if [[ -n "${DA_DISPATCH[$sha]:-}" ]]; then # chờ run trễ của sự kiện PR sau dispatch
        : "${XANH_LUC[$sha]:=$SECONDS}"
        if (( SECONDS - XANH_LUC[$sha] < SAU_KICH )); then
          [[ -n "${DA_BAO_TRE[$sha]:-}" ]] || { DA_BAO_TRE[$sha]=1; echo "ci-cho: đã dispatch - chờ thêm ${SAU_KICH}s cho run trễ của sự kiện PR ($d)"; }
          continue
        fi
      fi
      if [[ "${base:--}" != - ]]; then # (c) PR: check bắt buộc của ruleset chưa có ⇒ chờ thêm tới TRE giây
        thieu=$(thu_lai thieu_bat_buoc "$sha" "$base") || loi_api "đọc check bắt buộc của nhánh $base"
        if [[ -n "$thieu" ]]; then
          : "${THIEU_LUC[$sha]:=$SECONDS}"
          if (( SECONDS - THIEU_LUC[$sha] < TRE )); then
            [[ -n "${DA_BAO_THIEU[$sha]:-}" ]] || { DA_BAO_THIEU[$sha]=1; echo "ci-cho: $d xanh $tong check nhưng ruleset '$base' còn đòi: $(paste -sd, <<<"$thieu") - chờ thêm ${TRE}s"; }
            continue
          fi
        fi
      fi
      if (( so_do == 0 )); then # (d) LO-0071: check ngoài còn chạy có thể đỏ ngay sau đó ⇒ chờ thêm tới TRE giây
        cho=$(thu_lai ngoai_moi "$sha" cho) || loi_api "đọc check của ứng dụng ngoài"
        if [[ -n "$cho" ]]; then
          : "${NGOAI_LUC[$sha]:=$SECONDS}"
          if (( SECONDS - NGOAI_LUC[$sha] < TRE )); then
            [[ -n "${DA_BAO_NGOAI[$sha]:-}" ]] || { DA_BAO_NGOAI[$sha]=1; echo "ci-cho: $d xanh $tong check nhưng ứng dụng ngoài chưa xong: $(paste -sd, <<<"$cho") - chờ thêm tới ${TRE}s"; }
            continue
          fi
        fi
      fi
      KQ[$d]="$sha $tong $so_do ${base:--}"
      xong=$((xong + 1))
      continue
    fi
    if (( tong == 0 )); then
      khong_run=$((khong_run + 1))
      : "${THAY_LUC[$sha]:=$SECONDS}"
      if (( SECONDS - THAY_LUC[$sha] >= TRE )) && [[ -z "${DA_KICH[$sha]:-}" ]]; then
        DA_KICH[$sha]=1
        tin=$(su_co_github)
        echo "ci-cho: $d (${sha:0:12}) chưa có check github-actions sau ${TRE}s. ${tin:-GitHub không báo sự cố ⇒ xem 'on:'/paths-ignore/quyền Actions.}"
        if (( KICH )) && [[ "$nhanh" != - ]]; then
          mapfile -t wfs < <(workflows)
          (( ${#wfs[@]} )) || echo "ci-cho: không có workflow nào khai workflow_dispatch ⇒ không tự kích được (thêm 'workflow_dispatch:' - GIT_WORKFLOW 4.6)."
          for wf in "${wfs[@]}"; do
            if gh workflow run "$wf" -R "$REPO" --ref "$nhanh" >/dev/null 2>&1; then
              DA_DISPATCH[$sha]=1
              echo "ci-cho: đã dispatch $wf --ref $nhanh"
            else
              echo "ci-cho: KHÔNG dispatch được $wf --ref $nhanh (nhánh thiếu workflow_dispatch hoặc API lỗi)"
            fi
          done
        fi
      fi
    fi
  done
  (( xong == ${#DICH[@]} )) && break
  if (( troi >= HAN_CHO )); then
    tin=$(su_co_github)
    if (( khong_run > 0 )) && [[ -n "$tin" && "$tin" != "không đọc được githubstatus.com" ]]; then
      echo "ci-cho: HẾT TRẦN ${HAN_CHO}s, $khong_run đích không có run. $tin"
      exit 3
    fi
    echo "ci-cho: HẾT TRẦN ${HAN_CHO}s - xong $xong/${#DICH[@]} đích"
    exit 2
  fi
  if (( troi >= TRE * 2 && da_bao == 0 )); then
    da_bao=1
    echo "ci-cho: $(date +%H:%M) đang chờ, xong $xong/${#DICH[@]} đích. $(su_co_github)"
  fi
  sleep "$NHIP"
done

ma=0
for d in "${DICH[@]}"; do
  read -r sha tong so_do base <<<"${KQ[$d]}"
  if [[ "$base" == merged || "$base" == closed ]] && [[ "$d" =~ ^[0-9]+$ ]] && (( tong == 0 && so_do == 0 )); then
    echo "ci-cho: DỪNG $d (${sha:0:12}) - PR đã $([[ "$base" == merged ]] && echo gộp || echo đóng), không kết luận CI"
    (( ma )) || ma=6
    continue
  fi
  ngoai=""
  [[ "$base" == - ]] || ngoai=$(thu_lai ngoai_do "$sha" "$base") || loi_api "đọc check bắt buộc của ứng dụng ngoài"
  if [[ -n "$ngoai" ]]; then
    echo "ci-cho: ĐỎ $d (${sha:0:12}) - check bắt buộc của ứng dụng ngoài bị đỏ:"
    sed 's/^/  - /' <<<"$ngoai"
    ma=1
    (( so_do )) || continue
  fi
  if (( so_do == 0 )); then
    thieu=""
    [[ "$base" == - ]] || thieu=$(thu_lai thieu_bat_buoc "$sha" "$base") || loi_api "đọc check bắt buộc của nhánh $base"
    if [[ -n "$thieu" ]]; then
      echo "ci-cho: THIẾU CHECK BẮT BUỘC $d (${sha:0:12}) - $tong check github-actions xanh nhưng ruleset '$base' còn đòi:"
      sed 's/^/  - /' <<<"$thieu"
      echo "  ⇒ workflow tạo check đó chưa chạy (thiếu workflow_dispatch? paths-ignore?) - GIT_WORKFLOW 4.6"
      (( ma == 1 )) || ma=5
    else
      canh=$(thu_lai ngoai_moi "$sha" hong) || loi_api "đọc check của ứng dụng ngoài"
      cho=$(thu_lai ngoai_moi "$sha" cho) || loi_api "đọc check của ứng dụng ngoài"
      luong="" chua_xet=""
      if [[ "$base" != - && "$d" =~ ^[0-9]+$ ]]; then luong=$(luong_mo "$d" "$base"); else chua_xet=" (chưa xét luồng bình luận: đưa số PR để kiểm)"; fi
      if [[ -z "$canh$cho" && ( -z "$luong" || "$luong" == luu* ) ]]; then
        echo "ci-cho: XANH $d (${sha:0:12}) - $tong check github-actions$chua_xet"
        [[ -z "$luong" ]] || echo "  LƯU Ý: còn ${luong#luu } luồng bình luận chưa giải quyết (ruleset không đòi)"
      else # LO-0071: không gọi là XANH để agent không báo nhầm là xong
        echo "ci-cho: CÒN VIỆC $d (${sha:0:12}) - $tong check github-actions đạt, nhưng CHƯA coi là xong:"
        [[ -z "$canh" ]] || sed 's/^/  - check đỏ (không bắt buộc): /' <<<"$canh"
        [[ -z "$cho" ]] || sed 's/^/  - check chưa xong: /' <<<"$cho"
        case "$luong" in
          chan*) echo "  - ${luong#chan } luồng bình luận chưa giải quyết, có thể bị chặn gộp" ;;
          "?") echo "  - không đọc đủ luồng bình luận: tự xem trên PR trước khi báo xong" ;;
        esac
      fi
      while IFS=$'\t' read -r ten _ job; do
        [[ -z "$ten" ]] || echo "  LƯU Ý: check '$ten' đã có kết luận nhưng GitHub còn để in_progress, có thể chặn gộp ⇒ gh run rerun -R $REPO --job $job"
      done <<<"$(check_ket "$sha")"
      if [[ "$d" =~ ^[0-9]+$ ]]; then # đo 03/12 (#192): check xanh đủ mà PR vẫn BLOCKED vì bảng check phía PR chưa cập nhật lúc sự cố
        ms=$(gh api "repos/$REPO/pulls/$d" --jq '.mergeable_state // ""' 2>/dev/null || true)
        [[ "$ms" != blocked ]] || echo "  LƯU Ý: GitHub vẫn chặn gộp #$d (mergeable_state=blocked): thiếu duyệt bắt buộc, hoặc bảng check phía PR chưa cập nhật (sự cố) ⇒ KHÔNG --admin; chờ/kiểm lại sau."
      fi
    fi
  else
    echo "ci-cho: ĐỎ $d (${sha:0:12}) - $so_do/$tong check hỏng:"
    in_loi "$sha"
    run_hong "$sha" | awk -F'\t' '{ printf "  - workflow %s [%s] không sinh job nào: %s\n", $1, $2, $3 }' || true
    ma=1
  fi
done
exit "$ma"
