#!/usr/bin/env bash
# gh-ra-quet.sh - Kiểm kê CHỈ ĐỌC tình trạng bảo mật của một repo GitHub (phiếu RQ1 mục 2.1, kế thừa GH1; mẫu gốc tsudisk).
#
# Dùng:  scripts/gh-ra-quet.sh [tuỳ chọn] [owner/repo]       (mặc định: repo của thư mục hiện tại)
#   --sau            thêm quét cục bộ trong thư mục repo (--thu-muc, mặc định thư mục hiện tại): audit phụ thuộc theo stack
#                    (npm/cargo ở gốc và thư mục con <= 4 cấp, dotnet, flutter), gitleaks toàn lịch sử (binary ghim sha256), tsuguard scan --history --all
#   --thu-muc DIR    thư mục bản sao cục bộ của repo cho --sau
#   --tom-tat        in MỘT dòng TSV (cho logs/RQ1_TRACKER.md, cổng định kỳ) thay vì báo cáo đầy đủ
#   --cong           thoát 4 khi vi phạm ngưỡng RQ1 mục 2.2: cảnh báo cao/nghiêm trọng mở > NGAY_TRAN ngày, PR Dependabot mở
#                    > NGAY_TRAN ngày, workflow nhánh mặc định đỏ, secret scanning mở (bất kỳ). NGAY_TRAN mặc định 7.
#                    Với --sau thêm: lỗ hổng cao/nghiêm trọng CÓ bản vá trong npm audit, mọi lỗ hổng cargo audit (HD-0061 -
#                    audit bắt cái Dependabot không báo). Không --sau: lần rà sâu gần nhất (logs/RA_QUET.md trên nhánh mặc định)
#                    quá NGAY_RQ_TRAN ngày hoặc chưa có (lưới thứ hai của cổng tuần, mặc định 14).
#   --ghi-nhat-ky    (chỉ cùng --sau) ghi một dòng vào logs/RA_QUET.md của --thu-muc: thời điểm, số vi phạm, dòng TSV; giữ 30 dòng
#                    mới nhất. Hook đầu phiên nhắc `[RQ-dinh-ky]` khi dòng mới nhất quá 3 ngày (SECURITY_BASELINE 4.5.1, HD-0061).
#
# Không sửa gì, không in giá trị bí mật (secret scanning, gitleaks, tsuguard: CHỈ ĐẾM - báo cáo ghi vào thư mục tạm rồi xoá).
# Nguồn đáng lẽ đọc được mà hỏng (gh run/pr list; API lỗi mạng hoặc hết hạn mức; npm/cargo/dotnet/flutter không ra kết quả) KHÔNG tính
# là 0: in "-" (audit: "<số>?") và thêm vi phạm "chưa kết luận". API 403/404 (tính năng tắt, không quyền) chỉ in "-".
# Một bước lỗi KHÔNG làm dừng cả script, TRỪ khi không ghi được tệp tạm (đĩa/tmpfs đầy): dừng thoát 1, không ghi nhật ký - số liệu
# thiếu dễ thành "0 cảnh báo" giả. Đặt TMPDIR sang ổ còn chỗ rồi chạy lại. Mã thoát: 0 xong, 1 lỗi dùng/thiếu công cụ, 4 vi phạm ngưỡng (chỉ với --cong).
set -u -o pipefail

GITLEAKS_VERSION_GHIM='8.30.1'
# sha256 của binary `gitleaks` trong gitleaks_8.30.1_linux_x64.tar.gz (tarball sha256 551f6fc8... - khớp .github/workflows/security.yml).
GITLEAKS_BIN_SHA256='88f91962aa2f93ac6ab281d553b9e125f5197bbbce38f9f2437f7299c32e5509'
NGAY_TRAN="${NGAY_TRAN:-7}"
NGAY_RQ_TRAN="${NGAY_RQ_TRAN:-14}"

SAU=0; TOM_TAT=0; CONG=0; GHI=0; THU_MUC="$PWD"; R=""
while [ $# -gt 0 ]; do
  case "$1" in
    --sau) SAU=1 ;;
    --tom-tat) TOM_TAT=1 ;;
    --cong) CONG=1 ;;
    --ghi-nhat-ky) GHI=1 ;;
    --thu-muc) THU_MUC="${2:-}"; shift ;;
    -h|--help) sed -n '2,23p' "$0"; exit 0 ;;
    -*) echo "Tuỳ chọn lạ: $1"; exit 1 ;;
    *) R="$1" ;;
  esac
  shift
done

THU_MUC="$(cd "$THU_MUC" 2>/dev/null && pwd)" || { echo "--thu-muc không tồn tại"; exit 1; }  # tuyệt đối: lệnh sau `cd` dùng đường dẫn này
[ "$GHI" = 1 ] && [ "$SAU" = 0 ] && { echo "--ghi-nhat-ky chỉ dùng cùng --sau (nhật ký ghi lần rà SÂU)"; exit 1; }
command -v gh >/dev/null || { echo "Thiếu 'gh' (https://cli.github.com)"; exit 1; }
command -v jq >/dev/null || { echo "Thiếu 'jq'"; exit 1; }
gh auth status >/dev/null 2>&1 || { echo "Chưa đăng nhập: chạy 'gh auth login'"; exit 1; }

[ -n "$R" ] || R="$(cd "$THU_MUC" 2>/dev/null && gh repo view --json nameWithOwner --jq .nameWithOwner 2>/dev/null)"
case "$R" in
  ?*/?*) ;;
  *) echo "Không xác định được repo. Truyền dạng owner/repo."; exit 1 ;;
esac

BR=$(gh api "repos/$R" --jq .default_branch 2>/dev/null) || {
  echo "Không truy cập được $R (sai tên, hoặc tài khoản gh đang dùng không có quyền)."
  echo "Tài khoản đang dùng: $(gh api user --jq .login 2>/dev/null)."
  exit 1
}

het_dia() {
  echo "Không ghi được tệp tạm (${TMPDIR:-/tmp} đầy?) - DỪNG, kết quả không đáng tin, không ghi nhật ký." >&2
  echo "Chạy lại với thư mục tạm trên ổ còn chỗ: TMPDIR=<thư mục> $0 ..." >&2
  exit 1
}
TMP="$(mktemp -d)" || het_dia
trap 'rm -rf "$TMP"' EXIT
luu() { printf '%s' "$2" > "$TMP/$1" || het_dia; }  # $1=tên tệp $2=nội dung. KHÔNG gọi trong $( ) - exit chỉ thoát tiến trình con.
# Công cụ ngoài tự ghi báo cáo (gitleaks, tsuguard) hết chỗ thì không báo rõ: ghi thử 256 KB để biết đĩa còn chỗ.
thu_dia() { head -c 262144 /dev/zero > "$TMP/thu" 2>/dev/null || het_dia; rm -f "$TMP/thu"; }
thu_dia
BAY_GIO="$(date -u +%s)"
VI_PHAM=()
LOI_DOC=()  # nguồn đáng lẽ đọc được mà hỏng ⇒ vi phạm "chưa kết luận", không phải 0

# Gọi API, lưu JSON vào $TMP/<nhãn>.json; trả 0 khi có dữ liệu, 1 khi tắt/không quyền (ghi lý do vào $TMP/<nhãn>.err).
lay() { # $1=nhãn  $2=đường dẫn API
  local out
  if out=$(gh api "$2" 2>&1); then
    luu "$1.json" "$out"; return 0
  fi
  case "$out" in
    *"rate limit"*) luu "$1.err" "lỗi: hết hạn mức API"$'\n'; LOI_DOC+=("$1") ;;  # GitHub cũng trả 403 cho ca này
    *"HTTP 403"*|*"HTTP 404"*) luu "$1.err" "tắt/không quyền"$'\n' ;;
    *) luu "$1.err" "lỗi: ${out%%$'\n'*}"$'\n'; LOI_DOC+=("$1") ;;
  esac
  return 1
}
lay_ds() { # $1=nhãn, còn lại = lệnh gh trả mảng JSON. Hỏng ⇒ ghi '[]' cho các bước sau chạy tiếp, ghi nhận vào LOI_DOC, trả 1.
  local nhan="$1" out; shift
  if out=$("$@" 2>/dev/null) && jq -e 'type=="array"' <<<"$out" >/dev/null 2>&1; then luu "$nhan.json" "$out"; return 0; fi
  luu "$nhan.json" '[]'; LOI_DOC+=("$nhan"); return 1
}
dem() { # $1=nhãn $2=jq trả số ⇒ in số, hoặc "-" khi không lấy được
  if [ -f "$TMP/$1.json" ]; then jq -r "$2" "$TMP/$1.json" 2>/dev/null || echo "-"; else echo "-"; fi
}
# Đọc nhật ký RA_QUET.md ở stdin ⇒ in số ngày (nguyên) từ dòng `| HH:mm DD/MM/YYYY |` mới nhất, hoặc "chua".
ngay_ra_sau() {
  local moi=0 d t
  while IFS= read -r d; do
    t=$(date -d "${d:12:4}-${d:9:2}-${d:6:2} ${d:0:5}" +%s 2>/dev/null) || continue
    [ "$t" -gt "$moi" ] && moi=$t
  done < <(grep -oE '^\| [0-9]{2}:[0-9]{2} [0-9]{2}/[0-9]{2}/[0-9]{4} \|' | cut -c3-18)
  if [ "$moi" = 0 ]; then echo chua; else echo $(( (BAY_GIO - moi) / 86400 )); fi
}
# jq: số ngày kể từ một mốc ISO-8601.
TUOI='(($now|tonumber) - (sub("\\.[0-9]+Z$";"Z")|fromdateiso8601)) / 86400 | floor'

# ---------- Thu thập (từ xa) ----------
RUN_LOI=0; PR_LOI=0
lay_ds run gh run list -R "$R" --branch "$BR" --limit 50 --json workflowName,conclusion,databaseId,status || RUN_LOI=1
# Mọi nhánh/sự kiện: `startup_failure` (trigger bị chặn, vd. pull_request_target theo chính sách mặc định của GitHub) không để lại log và
# thường không chạy trên nhánh mặc định - KN-0056 (im lặng 10 ngày ở tsufiles).
lay_ds run_all gh run list -R "$R" --limit 100 --json workflowName,conclusion,databaseId,status || RUN_LOI=1
lay cs "repos/$R/code-scanning/alerts?state=open&per_page=100"
lay db "repos/$R/dependabot/alerts?state=open&per_page=100"
lay ss "repos/$R/secret-scanning/alerts?state=open&per_page=100"
lay repo "repos/$R"
lay rules "repos/$R/rules/branches/$BR"
lay rulesets "repos/$R/rulesets?includes_parents=true"
lay nhanh "repos/$R/branches/$BR"
RQ_NGAY="-"  # số ngày từ lần rà sâu gần nhất ghi trong logs/RA_QUET.md trên nhánh mặc định; "chua" = không có tệp/dòng
if [ "$SAU" = 0 ]; then
  if rq=$(gh api "repos/$R/contents/logs/RA_QUET.md?ref=$BR" --jq .content 2>&1); then
    RQ_NGAY=$(printf '%s' "$rq" | base64 -d 2>/dev/null | ngay_ra_sau)
  else
    # Chỉ 404 mới là "chưa có"; rate limit/mạng/quyền ⇒ "-" (không kết luận, không báo nhầm vi phạm).
    case "$rq" in *"HTTP 404"*) RQ_NGAY="chua" ;; *) RQ_NGAY="-" ;; esac
  fi
fi
lay_ds pr gh pr list -R "$R" --state open --limit 100 --json number,title,author,createdAt || PR_LOI=1

DO=$(jq '[group_by(.workflowName)[]|map(select(.status=="completed"))|.[0]|select(.!=null)|select(.conclusion=="failure" or .conclusion=="startup_failure")]|length' "$TMP/run.json")
# Workflow mà lượt hoàn tất gần nhất (mọi nhánh) là startup_failure, chưa tính ở trên ⇒ cộng vào số đỏ.
SF_TEN=$(jq -r --slurpfile m "$TMP/run.json" '($m[0]|group_by(.workflowName)|map(map(select(.status=="completed"))|.[0]|select(.!=null)|select(.conclusion=="failure" or .conclusion=="startup_failure")|.workflowName)) as $da
  | group_by(.workflowName)[]|map(select(.status=="completed"))|.[0]|select(.!=null)|select(.conclusion=="startup_failure")|select(.workflowName as $w|$da|index($w)|not)|"\(.workflowName)\t\(.databaseId)"' "$TMP/run_all.json" 2>/dev/null || true)
SF=$(printf '%s' "$SF_TEN" | grep -c . || true)
DO=$((DO + SF))
[ "$RUN_LOI" = 1 ] && [ "$DO" = 0 ] && DO="-"  # thiếu một trong hai danh sách: giữ số đỏ đã thấy, không kết luận 0
CS=$(dem cs 'length'); DB=$(dem db 'length'); SS=$(dem ss 'length')
jqn() { jq -r --arg now "$BAY_GIO" "$2" "$1" 2>/dev/null || echo "-"; }
[ -f "$TMP/db.json" ] && DB_CAO_CU=$(jqn "$TMP/db.json" "[.[]|select(.security_advisory.severity|test(\"high|critical\"))|select((.created_at|$TUOI) > $NGAY_TRAN)]|length") || DB_CAO_CU="-"
PR_BOT=$(jq '[.[]|select(.author.login|test("dependabot"))]|length' "$TMP/pr.json")
PR_BOT_CU=$(jqn "$TMP/pr.json" "[.[]|select(.author.login|test(\"dependabot\"))|select((.createdAt|$TUOI) > $NGAY_TRAN)]|length")
[ "$PR_LOI" = 1 ] && { PR_BOT="-"; PR_BOT_CU="-"; }
DUYET=$(dem rules '[.[]|select(.type=="pull_request")|.parameters.required_approving_review_count]|max // 0')
# bypass_actors chỉ đọc được với quyền admin; không đọc được ⇒ "?".
BYPASS="-"
if [ -f "$TMP/rulesets.json" ]; then
  BYPASS=0
  for id in $(jq -r '.[]|select(.target=="branch")|.id' "$TMP/rulesets.json"); do
    n=$(gh api "repos/$R/rulesets/$id" --jq 'if has("bypass_actors") then (.bypass_actors|length) else "?" end' 2>/dev/null || echo "?")
    if [ "$n" = "?" ] || [ "$BYPASS" = "?" ]; then BYPASS="?"; else BYPASS=$((BYPASS + n)); fi
  done
fi
# HD-0277: repo có thẻ phát hành `v*` thì thẻ phải được khoá: không ai xoá hay ghi đè, chỉ admin (vai trò 5) tạo. Gộp luật của mọi ruleset thẻ đang bật áp cho `v*`.
# Repo Private gói Free: API ruleset trả 403 (ADR-0006) ⇒ chỉ báo. Repo Public mà không đọc được ruleset ⇒ chưa kết luận.
THE_THIEU=""; THE_BAO=""
if lay_ds the gh api "repos/$R/git/matching-refs/tags/v" \
   && [ "$(dem the '[.[]|select(.ref|test("^refs/tags/v[0-9]"))]|length')" -gt 0 ]; then
  if [ ! -f "$TMP/rulesets.json" ]; then
    if [ "$(dem repo '.private')" = true ]; then THE_BAO="repo Private, không đọc được ruleset: thẻ v* chưa được khoá (ADR-0006), tạo ngay khi chuyển Public"
    else LOI_DOC+=("ruleset-the"); fi
  else
    luat=""
    for id in $(jq -r '.[]|select(.target=="tag" and .enforcement=="active")|.id' "$TMP/rulesets.json"); do
      if x=$(gh api "repos/$R/rulesets/$id" --jq '
          (.conditions.ref_name // {}) as $d
          | (if has("bypass_actors") then (.bypass_actors // []) else [{}] end) as $vuot
          | if ((($d.include // [])|any(. == "refs/tags/v*" or . == "~ALL" or . == "refs/tags/*")) and (($d.exclude // [])|length) == 0) then
              (.rules // [])[].type as $t
              | if $t == "creation" then (if ($vuot|all(.actor_type == "RepositoryRole" and .actor_id == 5)) then $t else empty end)
                elif ($vuot|length) == 0 then $t else empty end
            else empty end' 2>/dev/null); then luat="$luat $x"; else LOI_DOC+=("ruleset-the"); fi
    done
    for l in deletion update creation; do grep -qw -- "$l" <<<"$luat" || THE_THIEU="${THE_THIEU:+$THE_THIEU }$l"; done
  fi
fi
cfg() { dem repo ".security_and_analysis.$1.status // \"-\""; }
# XD-0034: Scorecard `BranchProtectionID` chạm trần thiết kế ADR-0011 (1 người duyệt, không bật "up-to-date") - không sửa được ở repo.
# Chỉ khi ruleset nhánh mặc định ĐẠT RQ1 (>= 1 người duyệt, bypass_actors đọc được và = 0) mới tách nó khỏi vi phạm --cong, vẫn in "chỉ báo".
# `CodeReviewID` KHÔNG miễn: nó đo lịch sử commit thật (đẩy thẳng, gộp không duyệt) - là vi phạm sửa được.
# KN-0041: còn phải ĐỦ luật mẫu ADR-0011 mục 2.1 (`deletion`, `non_fast_forward`, `pull_request`, check bắt buộc trong ruleset HOẶC
# branch protection cổ điển) - ruleset bị nới phần khác (cho force-push/xoá nhánh, bỏ check) thì Scorecard chấm đúng, không miễn.
LUAT_THIEU=$(dem rules '[.[].type] as $t | ["deletion","non_fast_forward","pull_request"] - $t | join(" ")')
[ "$LUAT_THIEU" = "-" ] && LUAT_THIEU="(không đọc được luật)"
# Đếm số CHECK trong luật (không đếm số luật - luật có danh sách rỗng không chặn gì). Cổ điển chỉ nhận khi `enforcement_level`
# là `everyone` (`non_admins` = admin vượt được check, mà BYPASS chỉ đếm bypass của ruleset).
CHECK_BB=$(dem rules '[.[]|select(.type=="required_status_checks")|.parameters.required_status_checks[]?]|length')
case "$CHECK_BB" in ''|*[!0-9]*|0)
  CHECK_BB=$(dem nhanh '.protection.required_status_checks // {} | select(.enforcement_level=="everyone")
    | ((.contexts // []) + (.checks // []))|length') ;;
esac
case "$CHECK_BB" in ''|*[!0-9]*|0) LUAT_THIEU="${LUAT_THIEU:+$LUAT_THIEU }required_status_checks" ;; esac
RQ1_DAT=0
case "$DUYET" in ''|*[!0-9]*) ;; *) [ "$DUYET" -ge 1 ] && [ "$BYPASS" = 0 ] && [ -z "$LUAT_THIEU" ] && RQ1_DAT=1 ;; esac
TRAN_LOC='(((.tool.name//"")=="Scorecard") and ((.rule.id//"")=="BranchProtectionID"))'
CS_TRAN="-"
if [ -f "$TMP/cs.json" ]; then
  if [ "$RQ1_DAT" = 1 ]; then
    CS_CAO_CU=$(jqn "$TMP/cs.json" "[.[]|select((.rule.security_severity_level//\"\")|test(\"high|critical\"))|select((.created_at|$TUOI) > $NGAY_TRAN)|select($TRAN_LOC|not)]|length")
    CS_TRAN=$(jqn "$TMP/cs.json" "[.[]|select($TRAN_LOC)]|length")
  else
    CS_CAO_CU=$(jqn "$TMP/cs.json" "[.[]|select((.rule.security_severity_level//\"\")|test(\"high|critical\"))|select((.created_at|$TUOI) > $NGAY_TRAN)]|length")
  fi
else CS_CAO_CU="-"; fi

# HD-0211: Release chính thức mới nhất cao hơn `latest` kênh github trên bản kê công khai quá 24 giờ = cổng cập nhật không hoạt động
# (bản cũ không bao giờ bị khoá). Chỉ repo có app-integrity.json khai version_raise (không "na") và kênh github.
BK_LECH=""
if ai=$(gh api "repos/$R/contents/app-integrity.json?ref=$BR" --jq .content 2>/dev/null) \
   && ai=$(printf '%s' "$ai" | base64 -d 2>/dev/null); then
  luu ai.json "$ai"
  SP=$(jq -r 'select((.version_raise|type)=="object" and (.version_raise.na==null) and ((.channels//[])|index("github")))
               | .product // empty' "$TMP/ai.json" 2>/dev/null || true)
  if [ -n "$SP" ] && rl=$(gh api "repos/$R/releases/latest" --jq '.tag_name + "\t" + .published_at' 2>/dev/null); then
    RL_V="${rl%%$'\t'*}"; RL_V="${RL_V#v}"; RL_T="${rl#*$'\t'}"
    if [[ "$RL_V" =~ ^[0-9]{2}\.([1-9]|1[0-2])\.[0-3][0-9][0-9]{2}$ ]]; then
      BK_V=$(curl -fsS --max-time 20 -H 'cache-control: no-cache' "https://tsumind.com/.well-known/tsudev/versions.json" 2>/dev/null \
             | jq -r --arg p "$SP" '.products[$p].channels.github.latest // ""' 2>/dev/null) || BK_V="?"
      # Giá trị sai khuôn trên bản kê = như chưa có (app coi là không đọc được); thời điểm xuất bản lạ ⇒ không kết luận.
      [[ "$BK_V" == "?" || "$BK_V" =~ ^[0-9]{2}\.([1-9]|1[0-2])\.[0-3][0-9]{3}$ ]] || BK_V=""
      RL_GIO=-1
      [[ "$RL_T" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T ]] && RL_GIO=$(( (BAY_GIO - $(date -d "$RL_T" +%s 2>/dev/null || echo "$BAY_GIO")) / 3600 ))
      if [ "$BK_V" != "?" ] && { [ -z "$BK_V" ] || [ "$(printf '%s\n%s\n' "$BK_V" "$RL_V" | sort -V | head -1)" != "$RL_V" ]; } \
         && [ "$RL_GIO" -gt 24 ]; then
        BK_LECH="bản kê github của $SP = ${BK_V:-chưa có}, Release chính thức v$RL_V đã $RL_GIO giờ (> 24) - cổng cập nhật không hoạt động (APP_INTEGRITY.md 8.1, HD-0211)"
      fi
    fi
  fi
fi
[ -n "$BK_LECH" ] && VI_PHAM+=("$BK_LECH")
# HD-0252: main bỏ xa bản đã phát hành. Mã 4 = quá trần; mã khác 0 hoặc thiếu tệp = chưa kết luận, không bỏ qua im lặng.
tre_rc=0; TRE=$(python3 -I "$(dirname "$0")/check-do-tre-phat-hanh.py" "$R" 2>/dev/null) || tre_rc=$?
case "$tre_rc" in 0) ;; 4) VI_PHAM+=("$(tr '\n' ' ' <<<"$TRE")") ;; *) LOI_DOC+=("do-tre-phat-hanh") ;; esac
[ -n "$THE_THIEU" ] && VI_PHAM+=("thẻ phát hành v* chưa được ruleset khoá, thiếu luật: $THE_THIEU (ADR-0050 2.1.1) - chạy scripts/cau-hinh-phat-hanh.py --kiem --chi-the $R")
case "$DO" in -|0) ;; *) VI_PHAM+=("workflow đỏ trên $BR hoặc startup_failure: $DO") ;; esac
[ "${#LOI_DOC[@]}" -gt 0 ] && VI_PHAM+=("chưa kết luận: không đọc được ${LOI_DOC[*]} từ GitHub (mạng, hạn mức, quyền) - chạy lại")
case "$SS" in -|0) ;; *) VI_PHAM+=("secret scanning mở: $SS (HARD STOP 4(c))") ;; esac
case "$CS_CAO_CU" in -|0) ;; *) VI_PHAM+=("code scanning cao/nghiêm trọng mở > $NGAY_TRAN ngày: $CS_CAO_CU") ;; esac
case "$DB_CAO_CU" in -|0) ;; *) VI_PHAM+=("Dependabot cao/nghiêm trọng mở > $NGAY_TRAN ngày: $DB_CAO_CU") ;; esac
case "$PR_BOT_CU" in -|0) ;; *) VI_PHAM+=("PR Dependabot mở > $NGAY_TRAN ngày: $PR_BOT_CU") ;; esac
case "$RQ_NGAY" in
  -) ;;
  chua) VI_PHAM+=("chưa có lần rà sâu nào trong logs/RA_QUET.md (HD-0061)") ;;
  *) [ "$RQ_NGAY" -gt "$NGAY_RQ_TRAN" ] && VI_PHAM+=("rà sâu gần nhất cách $RQ_NGAY ngày > $NGAY_RQ_TRAN (HD-0061)") ;;
esac

# ---------- Quét cục bộ (--sau) ----------
AUDIT="-"; AUDIT_CAO=0; GL="-"; TG="-"; PHIEU_CU=0; NHANH_GOP=0
la_ban_sao_git() { # .git của worktree là tệp ⇒ hỏi git; worktree hỏng liên kết hay repo rỗng ⇒ không, vì gitleaks sẽ quét 0 commit và báo sạch giả
  [ -e "$THU_MUC/.git" ] && git -C "$THU_MUC" rev-parse --verify -q HEAD >/dev/null 2>&1
}
quet_sau() {
  la_ban_sao_git || { echo "(--sau: $THU_MUC không phải bản sao git - bỏ qua)"; VI_PHAM+=("rà sâu không chạy được: $THU_MUC không phải bản sao git dùng được"); return; }
  local tong=0 co=0 thieu=0 n m
  local -a hong=() net=()
  # npm/cargo audit thoát khác 0 cả khi CÓ lỗ hổng (phiếu LO4) nên mã thoát không phân biệt được với "hỏng": chỉ nhận khi đầu ra có đúng
  # trường số. Mất mạng/tệp khoá hỏng ⇒ npm trả JSON không có `metadata`, cargo và flutter trả rỗng ⇒ `hong`, KHÔNG tính là 0.
  la_so() { [[ "$1" =~ ^[0-9]+$ ]]; }
  bao_hong() { echo "$1: KHÔNG ra kết quả (mạng, tệp khoá hỏng?) - chưa kết luận"; hong+=("$1"); }
  # Tệp khoá ở gốc VÀ thư mục con (vd. website/, ui/, crates/x) - bỏ node_modules, target, .git; sâu tối đa 4 cấp.
  tim_khoa() { find "$THU_MUC" -maxdepth 4 \( -name node_modules -o -name .git -o -name target -o -name vendor \) -prune \
      -o -type f -name "$1" -print 2>/dev/null | LC_ALL=C sort; }
  local f d rel out
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    command -v npm >/dev/null || { echo "npm: có $f nhưng máy thiếu npm - bỏ qua"; thieu=1; break; }
    d="$(dirname "$f")"; rel="${d#"$THU_MUC"}"; rel="${rel#/}"; rel="${rel:-.}"
    luu npm.json "$(cd "$d" && npm audit --json 2>/dev/null)"
    n=$(jq '.metadata.vulnerabilities.total' "$TMP/npm.json" 2>/dev/null)
    la_so "$n" || { bao_hong "npm audit ($rel)"; continue; }
    # cao/nghiêm trọng CÓ bản vá (fixAvailable khác false) ⇒ vi phạm; không có bản vá ⇒ ghi lý do vào THREAT_MODEL.md (4.5 điểm 3).
    m=$(jq '[.vulnerabilities // {} | .[] | select(.severity=="high" or .severity=="critical") | select(.fixAvailable != false)] | length' \
      "$TMP/npm.json" 2>/dev/null)
    la_so "$m" || { bao_hong "npm audit ($rel)"; continue; }
    echo "npm audit ($rel): $n lỗ hổng ($m cao/nghiêm trọng có bản vá)"; tong=$((tong + n)); AUDIT_CAO=$((AUDIT_CAO + m)); co=1
  done < <(tim_khoa package-lock.json)
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    command -v cargo-audit >/dev/null || { echo "cargo-audit: có $f nhưng máy thiếu cargo-audit - bỏ qua"; thieu=1; break; }
    d="$(dirname "$f")"; rel="${d#"$THU_MUC"}"; rel="${rel#/}"; rel="${rel:-.}"
    n=$( (cd "$d" && cargo audit --json 2>/dev/null) | jq '.vulnerabilities.count' 2>/dev/null)
    la_so "$n" || { bao_hong "cargo audit ($rel)"; continue; }
    echo "cargo audit ($rel): $n lỗ hổng"; tong=$((tong + n)); AUDIT_CAO=$((AUDIT_CAO + n)); co=1
  done < <(tim_khoa Cargo.lock)
  # .NET: solution ở gốc có dự án C#/F#/VB (bỏ solution chỉ C++); không có thì từng .csproj. Luôn truyền đường dẫn: thiếu nó dotnet thoát 1 khi
  # gốc không có hoặc có nhiều solution.
  mapfile -t net < <(grep -lE '\.(cs|fs|vb)proj' "$THU_MUC"/*.sln "$THU_MUC"/*.slnx 2>/dev/null)
  [ "${#net[@]}" -gt 0 ] || mapfile -t net < <(tim_khoa '*.csproj')
  if [ "${#net[@]}" -gt 0 ] && ! command -v dotnet >/dev/null; then
    echo "dotnet: có dự án .NET nhưng máy thiếu dotnet - bỏ qua"; thieu=1
  else
    for f in "${net[@]}"; do
      rel="${f#"$THU_MUC"/}"
      out=$(cd "$THU_MUC" && dotnet list "$f" package --vulnerable --include-transitive 2>/dev/null) || { bao_hong "dotnet list package ($rel)"; continue; }
      n=$(grep -c '^ *> ' <<<"$out" || true)
      echo "dotnet list package --vulnerable ($rel): $n gói"; tong=$((tong + n)); co=1
    done
  fi
  if [ -f "$THU_MUC/pubspec.lock" ]; then
    if command -v flutter >/dev/null; then
      n=$( (cd "$THU_MUC" && flutter pub outdated --json 2>/dev/null) | jq '[.packages[]|select(.isDiscontinued==true or (.advisories//[]|length>0))]|length' 2>/dev/null)
      if la_so "$n"; then echo "flutter pub outdated: $n gói ngừng/có cảnh báo"; tong=$((tong + n)); co=1
      else bao_hong "flutter pub outdated"; fi
    else echo "flutter: có pubspec.lock nhưng máy thiếu flutter - bỏ qua"; thieu=1; fi
  fi
  [ "$co" = 1 ] && AUDIT=$tong
  # "?" = chưa đủ: một audit hỏng hoặc máy thiếu công cụ. Thiếu công cụ chỉ đánh dấu, không vi phạm (máy agent không bắt buộc đủ mọi SDK).
  if [ "$thieu" = 1 ] || [ "${#hong[@]}" -gt 0 ]; then AUDIT="${AUDIT#-}?"; fi
  [ "${#hong[@]}" -gt 0 ] && VI_PHAM+=("chưa kết luận: ${#hong[@]} audit phụ thuộc không ra kết quả ($(IFS=,; echo "${hong[*]}")) - sửa rồi chạy lại")

  local g; g="$(command -v gitleaks || true)"
  if [ -z "$g" ]; then echo "gitleaks: không có trên máy - bỏ qua (cài binary ghim sha256, SECURITY_BASELINE 4.1)"
  elif [ "$(sha256sum "$g" | cut -d' ' -f1)" != "$GITLEAKS_BIN_SHA256" ]; then
    echo "gitleaks: binary $g KHÔNG khớp sha256 ghim (v$GITLEAKS_VERSION_GHIM) - không chạy"
    GL="sai-sha"
  else
    local cfgf=(); [ -f "$THU_MUC/.gitleaks.toml" ] && cfgf=(--config "$THU_MUC/.gitleaks.toml")
    "$g" git "${cfgf[@]}" --redact --no-banner --log-level error --log-opts=--all \
      --report-format json --report-path "$TMP/gl.json" "$THU_MUC" >/dev/null 2>&1
    GL=$(jq 'length' "$TMP/gl.json" 2>/dev/null || echo "-")
    echo "gitleaks (toàn lịch sử, mọi ref): $GL phát hiện (chỉ đếm)"
  fi
  if command -v tsuguard >/dev/null; then
    (cd "$THU_MUC" && tsuguard scan --history --all --json > "$TMP/tg.json" 2>/dev/null)
    TG=$(jq -e '(.report.findings // .findings)|length' "$TMP/tg.json" 2>/dev/null || echo "-")
    echo "tsuguard scan --history --all: $TG phát hiện (chỉ đếm)"
    if [[ "$TG" =~ ^[1-9][0-9]*$ ]]; then
      # KN-0010: chỉ in vị trí (luật, tệp, dòng, commit) - KHÔNG in masked/context/giá trị - để phân biệt dương tính giả
      jq -r '(.report.findings // .findings)[] | "  - \(.rule // .rule_id // "?")  \(.path // .file // "?"):\(.line // "?")  \((.commit // "") | tostring | .[0:12])"' \
        "$TMP/tg.json" 2>/dev/null | head -50
      if [ -f "$THU_MUC/.gitleaks.toml" ] && grep -q '^\[\[allowlists\]\]\|^\[allowlist\]' "$THU_MUC/.gitleaks.toml" && [ ! -f "$THU_MUC/.tsuguard.toml" ]; then
        echo "  GỢI Ý: .gitleaks.toml có allowlist nhưng thiếu .tsuguard.toml tương ứng (SECURITY_BASELINE 4.5 điểm 5, KN-0010) - tsuguard không đọc allowlist gitleaks"
      fi
    fi
  else echo "tsuguard: không có trên máy - bỏ qua"; fi
  # Phiếu MỞ gửi tới repo quá NGAY_TRAN ngày (theo ngày ở đầu tên tệp) - chỉ báo, không tính vi phạm (có phiếu chờ chủ dự án hợp lệ).
  local p ngay
  for p in "$THU_MUC"/logs/handover/*.md; do
    [ -f "$p" ] || continue
    ngay=$(basename "$p" | grep -oE '^[0-9]{8}') || continue
    grep -qE '^- \*\*Trạng thái\*\*: *MỞ' "$p" || continue
    [ $(( (BAY_GIO - $(date -d "$ngay" +%s 2>/dev/null || echo "$BAY_GIO")) / 86400 )) -gt "$NGAY_TRAN" ] || continue
    PHIEU_CU=$((PHIEU_CU + 1)); echo "  phiếu MỞ quá $NGAY_TRAN ngày: ${p#"$THU_MUC"/}"
  done
  echo "phiếu logs/handover MỞ quá $NGAY_TRAN ngày: $PHIEU_CU (chỉ báo)"
  # Nhánh xa đã gộp vào nhánh mặc định mà chưa xoá (theo ref đã fetch, không gọi fetch) - chỉ báo.
  NHANH_GOP=$(git -C "$THU_MUC" for-each-ref --format='%(refname:short)' --merged "refs/remotes/origin/$BR" refs/remotes/origin 2>/dev/null \
    | grep -vxE "origin(/HEAD|/$BR)?" | wc -l)
  echo "nhánh xa đã gộp vào $BR chưa xoá: $NHANH_GOP (chỉ báo; xoá bằng 'git push origin --delete <nhánh>')"
  thu_dia  # đĩa đầy giữa chừng ⇒ báo cáo gitleaks/tsuguard có thể bị cắt
  [ "$AUDIT_CAO" -gt 0 ] && VI_PHAM+=("audit phụ thuộc: $AUDIT_CAO lỗ hổng cao/nghiêm trọng có bản vá hoặc cargo audit (HD-0061)")
  case "$GL" in -|0) ;; sai-sha) VI_PHAM+=("gitleaks sai sha256 ghim") ;; *) VI_PHAM+=("gitleaks: $GL phát hiện trong lịch sử (HARD STOP 4(c))") ;; esac
  case "$TG" in -|0) ;; *) VI_PHAM+=("tsuguard: $TG phát hiện trong lịch sử (HARD STOP 4(c))") ;; esac
  # --ghi-nhat-ky: lần rà thiếu máy quét lịch sử không được ghi là "sạch" - hook nhắc tới khi rà đủ công cụ.
  if [ "$GHI" = 1 ]; then
    # gitleaks luôn bắt buộc (script tự tải binary ghim). tsuguard chỉ bắt buộc khi đã có bản phát hành để cài binary ghim
    # (XD-TR8NK 15/12/2026: tsuguard chưa phát hành ⇒ mọi repo đều "vi phạm" không ai xử được, che vi phạm thật).
    [ "$GL" = - ] && VI_PHAM+=("rà sâu chưa đủ công cụ (gitleaks=-) - rà lại khi tải được binary ghim")
    if [ "$TG" = - ]; then
      # Chỉ miễn khi GitHub trả lời chắc chắn "không có Release" (404); lỗi mạng/token/quyền vẫn tính vi phạm (không mở cổng khi lỗi).
      tg_rel="$(gh release view -R tsumind-org/tsuguard 2>&1 >/dev/null)" && tg_rc=0 || tg_rc=$?
      if [ "$tg_rc" -ne 0 ] && printf '%s' "$tg_rel" | grep -qi 'release not found'; then
        echo "LƯU Ý: tsuguard chưa có bản phát hành - lượt này chỉ gitleaks rà lịch sử (không tính vi phạm, XD-TR8NK)"
      else
        VI_PHAM+=("rà sâu chưa đủ công cụ (tsuguard=-) - cài binary ghim từ Release tsumind-org/tsuguard rồi rà lại")
      fi
    fi
  fi
}

if [ "$TOM_TAT" = 1 ]; then
  [ "$SAU" = 1 ] && quet_sau >/dev/null
  # repo  workflow_do  code_scanning  dependabot  secret  pr_dependabot(cũ)  so_duyet  bypass  audit  gitleaks  tsuguard  vi_pham
  printf '%s\t%s\t%s\t%s\t%s\t%s(%s)\t%s\t%s\t%s\t%s\t%s\t%s\n' "$R" "$DO" "$CS" "$DB" "$SS" "$PR_BOT" "$PR_BOT_CU" "$DUYET" "$BYPASS" \
    "$AUDIT" "$GL" "$TG" "${#VI_PHAM[@]}"
else
  echo "== $R  (nhánh mặc định: $BR, ngưỡng $NGAY_TRAN ngày)"
  echo; echo "-- Workflow ở lượt hoàn tất gần nhất trên $BR (failure/startup_failure = ĐỎ; startup_failure tính cả nhánh khác, cửa sổ 100 lượt): $DO đỏ"
  jq -r 'group_by(.workflowName)[]|map(select(.status=="completed"))|.[0]|select(.!=null)|"\(.conclusion)\t\(.workflowName)\t\(.databaseId)"' "$TMP/run.json"
  [ -n "$SF_TEN" ] && printf '%s\n' "$SF_TEN" | sed 's/^/startup_failure (nhánh khác, KN-0056: đọc annotation trên trang web của run)\t/'
  echo; echo "-- Code scanning mở: $CS (cao/nghiêm trọng quá hạn: $CS_CAO_CU)"
  case "$CS_TRAN" in -|0) ;; *) echo "   chỉ báo (XD-0034): $CS_TRAN cảnh báo Scorecard BranchProtectionID không tính vi phạm - ruleset đạt RQ1, phần còn lại là trần ADR-0011" ;; esac
  [ -f "$TMP/cs.json" ] && jq -r '.[]|"\(.number) \(.tool.name) \(.rule.security_severity_level // .rule.severity) \(.rule.id) \(.most_recent_instance.location.path):\(.most_recent_instance.location.start_line)"' "$TMP/cs.json" || cat "$TMP/cs.err" 2>/dev/null
  echo; echo "-- Dependabot mở: $DB (cao/nghiêm trọng quá hạn: $DB_CAO_CU)"
  [ -f "$TMP/db.json" ] && jq -r '.[]|"\(.number) \(.security_advisory.severity) \(.dependency.package.name) \(.dependency.manifest_path) \(.security_advisory.ghsa_id)"' "$TMP/db.json" || cat "$TMP/db.err" 2>/dev/null
  [ -n "$TRE" ] && { echo; echo "-- $TRE"; }
  echo; echo "-- Secret scanning mở (chỉ đếm, không in giá trị): $SS"
  case "$RQ_NGAY" in -) ;; chua) echo; echo "-- Rà sâu gần nhất (logs/RA_QUET.md trên $BR): chưa có" ;;
    *) echo; echo "-- Rà sâu gần nhất (logs/RA_QUET.md trên $BR): $RQ_NGAY ngày trước (ngưỡng $NGAY_RQ_TRAN)" ;; esac
  echo; echo "-- PR mở (Dependabot: $PR_BOT, quá hạn: $PR_BOT_CU)"
  jqn "$TMP/pr.json" ".[]|\"#\(.number)\t\(.author.login)\t\(.createdAt|$TUOI) ngày\t\(.title)\""
  echo; echo "-- Ruleset $BR: số người duyệt bắt buộc = $DUYET (chuẩn RQ1: 1), bypass_actors = $BYPASS (chuẩn: 0, '?' = không đủ quyền đọc)"
  [ -f "$TMP/rules.json" ] && jq -r '.[]|.type' "$TMP/rules.json" | sort -u | tr '\n' ' '; echo
  [ -n "$LUAT_THIEU" ] && echo "   thiếu luật mẫu ADR-0011 2.1: $LUAT_THIEU (Scorecard BranchProtectionID không được miễn - KN-0041)"
  [ -n "$THE_BAO" ] && echo "   chỉ báo (HD-0277): $THE_BAO"
  echo; echo "-- Cấu hình bảo mật"
  for k in secret_scanning secret_scanning_push_protection dependabot_security_updates secret_scanning_non_provider_patterns secret_scanning_validity_checks; do
    printf '%-40s %s\n' "$k" "$(cfg "$k")"
  done
  if [ -f "$TMP/repo.json" ]; then  # HD-0006: siêu dữ liệu ngoài git, check-naming.sh không thấy
    echo; echo "-- Tên cũ trong mô tả/trang chủ/nhãn repo (NAMING_CONVENTION mục 21; chuẩn: không có)"
    jq -r '[.description, .homepage, (.topics[]?)] | map(select(. != null and test("tsudev"; "i"))) | if length == 0 then "không có" else .[] end' "$TMP/repo.json"
  fi
  if [ "$SAU" = 1 ]; then echo; echo "-- Quét cục bộ ($THU_MUC)"; quet_sau; fi
  echo
  if [ "${#VI_PHAM[@]}" -gt 0 ]; then echo "VI PHẠM NGƯỠNG (${#VI_PHAM[@]}):"; printf '  - %s\n' "${VI_PHAM[@]}"
  else echo "Không vi phạm ngưỡng RQ1."; fi
  echo "Xem log workflow đỏ:  gh run view <databaseId> -R $R --log-failed | tail -80"
fi

# ---------- Nhật ký rà sâu (--ghi-nhat-ky, HD-0061) ----------
if [ "$GHI" = 1 ] && ! la_ban_sao_git; then
  echo "Không ghi nhật ký: $THU_MUC không phải bản sao git (rà sâu không chạy)" >&2
elif [ "$GHI" = 1 ]; then
  NK="$THU_MUC/logs/RA_QUET.md"; mkdir -p "$THU_MUC/logs"
  dong="| $(date +'%H:%M %d/%m/%Y') | ${#VI_PHAM[@]} | \`$R wf=$DO cs=$CS db=$DB ss=$SS prbot=$PR_BOT($PR_BOT_CU) audit=$AUDIT($AUDIT_CAO) gitleaks=$GL tsuguard=$TG phieu_cu=$PHIEU_CU nhanh_gop=$NHANH_GOP\` |"
  # Dựng trong biến rồi mới ghi: ghi thẳng `{ ...; true; } > tệp` nuốt lỗi hết chỗ và đè nhật ký bằng tệp bị cắt.
  nk="$({
    echo "# RA_QUET.md - Nhật ký rà sâu repo (HD-0061)"
    echo
    echo "> Do \`.standards/scripts/gh-ra-quet.sh --sau --cong --ghi-nhat-ky\` ghi - KHÔNG sửa tay. Mới nhất ở trên, giữ 30 dòng."
    echo "> Hook đầu phiên nhắc \`[RQ-dinh-ky]\` khi dòng mới nhất quá 3 ngày; cổng tuần của phiên điều phối báo khi quá 14 ngày."
    echo "> Quy định: \`.standards/docs/SECURITY_BASELINE.md\` mục 4.5.1. Mọi vi phạm sửa trong PR riêng hoặc ghi lý do vào \`docs/THREAT_MODEL.md\`."
    echo
    echo "| Thời điểm | Vi phạm | Tóm tắt |"
    echo "| --- | --- | --- |"
    echo "$dong"
    [ -f "$NK" ] && grep -E '^\| [0-9]{2}:[0-9]{2} [0-9]{2}/[0-9]{2}/[0-9]{4} \|' "$NK" | head -29
    true
  })"
  luu ra_quet.md "$nk"$'\n'
  # Tạm cạnh đích để `mv` là đổi tên nguyên tử (khác ổ thì `mv` là chép, hết chỗ giữa chừng làm hỏng nhật ký).
  cp "$TMP/ra_quet.md" "$NK.tam" && mv "$NK.tam" "$NK" || { rm -f "$NK.tam"; echo "Không ghi được $NK" >&2; exit 1; }
  echo "Đã ghi nhật ký: ${NK#"$THU_MUC"/}" >&2
fi

[ "$CONG" = 1 ] && [ "${#VI_PHAM[@]}" -gt 0 ] && exit 4
exit 0
