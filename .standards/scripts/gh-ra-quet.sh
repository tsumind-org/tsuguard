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
#
# Không sửa gì, không in giá trị bí mật (secret scanning, gitleaks, tsuguard: CHỈ ĐẾM - báo cáo ghi vào thư mục tạm rồi xoá).
# Một bước lỗi KHÔNG làm dừng cả script. Mã thoát: 0 xong, 1 lỗi dùng/thiếu công cụ, 4 vi phạm ngưỡng (chỉ với --cong).
set -u -o pipefail

GITLEAKS_VERSION_GHIM='8.30.1'
# sha256 của binary `gitleaks` trong gitleaks_8.30.1_linux_x64.tar.gz (tarball sha256 551f6fc8... - khớp .github/workflows/security.yml).
GITLEAKS_BIN_SHA256='88f91962aa2f93ac6ab281d553b9e125f5197bbbce38f9f2437f7299c32e5509'
NGAY_TRAN="${NGAY_TRAN:-7}"

SAU=0; TOM_TAT=0; CONG=0; THU_MUC="$PWD"; R=""
while [ $# -gt 0 ]; do
  case "$1" in
    --sau) SAU=1 ;;
    --tom-tat) TOM_TAT=1 ;;
    --cong) CONG=1 ;;
    --thu-muc) THU_MUC="${2:-}"; shift ;;
    -h|--help) sed -n '2,15p' "$0"; exit 0 ;;
    -*) echo "Tuỳ chọn lạ: $1"; exit 1 ;;
    *) R="$1" ;;
  esac
  shift
done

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

TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
BAY_GIO="$(date -u +%s)"
VI_PHAM=()

# Gọi API, lưu JSON vào $TMP/<nhãn>.json; trả 0 khi có dữ liệu, 1 khi tắt/không quyền (ghi lý do vào $TMP/<nhãn>.err).
lay() { # $1=nhãn  $2=đường dẫn API
  local out
  if out=$(gh api "$2" 2>&1); then
    printf '%s' "$out" > "$TMP/$1.json"; return 0
  fi
  case "$out" in
    *"HTTP 403"*|*"HTTP 404"*) echo "tắt/không quyền" > "$TMP/$1.err" ;;
    *) printf 'lỗi: %s' "$(printf '%s' "$out" | head -1)" > "$TMP/$1.err" ;;
  esac
  return 1
}
dem() { # $1=nhãn $2=jq trả số ⇒ in số, hoặc "-" khi không lấy được
  if [ -f "$TMP/$1.json" ]; then jq -r "$2" "$TMP/$1.json" 2>/dev/null || echo "-"; else echo "-"; fi
}
# jq: số ngày kể từ một mốc ISO-8601.
TUOI='(($now|tonumber) - (sub("\\.[0-9]+Z$";"Z")|fromdateiso8601)) / 86400 | floor'

# ---------- Thu thập (từ xa) ----------
gh run list -R "$R" --branch "$BR" --limit 50 --json workflowName,conclusion,databaseId,status > "$TMP/run.json" 2>/dev/null \
  || echo '[]' > "$TMP/run.json"
lay cs "repos/$R/code-scanning/alerts?state=open&per_page=100"
lay db "repos/$R/dependabot/alerts?state=open&per_page=100"
lay ss "repos/$R/secret-scanning/alerts?state=open&per_page=100"
lay repo "repos/$R"
lay rules "repos/$R/rules/branches/$BR"
lay rulesets "repos/$R/rulesets?includes_parents=true"
gh pr list -R "$R" --state open --limit 100 --json number,title,author,createdAt > "$TMP/pr.json" 2>/dev/null || echo '[]' > "$TMP/pr.json"

DO=$(jq '[group_by(.workflowName)[]|map(select(.status=="completed"))|.[0]|select(.!=null)|select(.conclusion=="failure")]|length' "$TMP/run.json")
CS=$(dem cs 'length'); DB=$(dem db 'length'); SS=$(dem ss 'length')
jqn() { jq -r --arg now "$BAY_GIO" "$2" "$1" 2>/dev/null || echo "-"; }
[ -f "$TMP/cs.json" ] && CS_CAO_CU=$(jqn "$TMP/cs.json" "[.[]|select((.rule.security_severity_level//\"\")|test(\"high|critical\"))|select((.created_at|$TUOI) > $NGAY_TRAN)]|length") || CS_CAO_CU="-"
[ -f "$TMP/db.json" ] && DB_CAO_CU=$(jqn "$TMP/db.json" "[.[]|select(.security_advisory.severity|test(\"high|critical\"))|select((.created_at|$TUOI) > $NGAY_TRAN)]|length") || DB_CAO_CU="-"
PR_BOT=$(jq '[.[]|select(.author.login|test("dependabot"))]|length' "$TMP/pr.json")
PR_BOT_CU=$(jqn "$TMP/pr.json" "[.[]|select(.author.login|test(\"dependabot\"))|select((.createdAt|$TUOI) > $NGAY_TRAN)]|length")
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
cfg() { dem repo ".security_and_analysis.$1.status // \"-\""; }

[ "$DO" != "0" ] && VI_PHAM+=("workflow đỏ trên $BR: $DO")
case "$SS" in -|0) ;; *) VI_PHAM+=("secret scanning mở: $SS (HARD STOP 4(c))") ;; esac
case "$CS_CAO_CU" in -|0) ;; *) VI_PHAM+=("code scanning cao/nghiêm trọng mở > $NGAY_TRAN ngày: $CS_CAO_CU") ;; esac
case "$DB_CAO_CU" in -|0) ;; *) VI_PHAM+=("Dependabot cao/nghiêm trọng mở > $NGAY_TRAN ngày: $DB_CAO_CU") ;; esac
case "$PR_BOT_CU" in -|0) ;; *) VI_PHAM+=("PR Dependabot mở > $NGAY_TRAN ngày: $PR_BOT_CU") ;; esac

# ---------- Quét cục bộ (--sau) ----------
AUDIT="-"; GL="-"; TG="-"
quet_sau() {
  [ -d "$THU_MUC/.git" ] || { echo "(--sau: $THU_MUC không phải bản sao git - bỏ qua)"; return; }
  local tong=0 co=0 n
  # npm/cargo audit thoát khác 0 khi CÓ lỗ hổng: với pipefail, `... | jq ... || echo 0` NỐI thêm "0" (phiếu LO4).
  # Lấy mặc định SAU khi gán và chỉ nhận số nguyên không âm.
  so_nguyen() { local -n _v="$1"; _v="${_v:-0}"; [[ "$_v" =~ ^[0-9]+$ ]] || _v=0; }
  # Tệp khoá ở gốc VÀ thư mục con (vd. website/, ui/, crates/x) - bỏ node_modules, target, .git; sâu tối đa 4 cấp.
  tim_khoa() { find "$THU_MUC" -maxdepth 4 \( -name node_modules -o -name .git -o -name target -o -name vendor \) -prune \
      -o -type f -name "$1" -print 2>/dev/null | LC_ALL=C sort; }
  local f d rel
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    command -v npm >/dev/null || { echo "npm: có $f nhưng máy thiếu npm - bỏ qua"; break; }
    d="$(dirname "$f")"; rel="${d#"$THU_MUC"}"; rel="${rel#/}"; rel="${rel:-.}"
    n=$( (cd "$d" && npm audit --json 2>/dev/null) | jq '.metadata.vulnerabilities.total // 0' 2>/dev/null); so_nguyen n
    echo "npm audit ($rel): $n lỗ hổng"; tong=$((tong + n)); co=1
  done < <(tim_khoa package-lock.json)
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    command -v cargo-audit >/dev/null || { echo "cargo-audit: có $f nhưng máy thiếu cargo-audit - bỏ qua"; break; }
    d="$(dirname "$f")"; rel="${d#"$THU_MUC"}"; rel="${rel#/}"; rel="${rel:-.}"
    n=$( (cd "$d" && cargo audit --json 2>/dev/null) | jq '.vulnerabilities.count // 0' 2>/dev/null); so_nguyen n
    echo "cargo audit ($rel): $n lỗ hổng"; tong=$((tong + n)); co=1
  done < <(tim_khoa Cargo.lock)
  if compgen -G "$THU_MUC/*.sln" >/dev/null || [ -n "$(find "$THU_MUC" -maxdepth 3 -name '*.csproj' -print -quit 2>/dev/null)" ]; then
    if command -v dotnet >/dev/null; then
      n=$( (cd "$THU_MUC" && dotnet list package --vulnerable --include-transitive 2>/dev/null) | grep -c '^ *> ' || true)
      echo "dotnet list package --vulnerable: $n gói"; tong=$((tong + n)); co=1
    else echo "dotnet: có dự án .NET nhưng máy thiếu dotnet - bỏ qua"; fi
  fi
  if [ -f "$THU_MUC/pubspec.lock" ]; then
    if command -v flutter >/dev/null; then
      n=$( (cd "$THU_MUC" && flutter pub outdated --json 2>/dev/null) | jq '[.packages[]?|select(.isDiscontinued==true or (.advisories//[]|length>0))]|length' 2>/dev/null); so_nguyen n
      echo "flutter pub outdated: $n gói ngừng/có cảnh báo"; tong=$((tong + n)); co=1
    else echo "flutter: có pubspec.lock nhưng máy thiếu flutter - bỏ qua"; fi
  fi
  [ "$co" = 1 ] && AUDIT=$tong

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
  case "$GL" in -|0) ;; sai-sha) VI_PHAM+=("gitleaks sai sha256 ghim") ;; *) VI_PHAM+=("gitleaks: $GL phát hiện trong lịch sử (HARD STOP 4(c))") ;; esac
  case "$TG" in -|0) ;; *) VI_PHAM+=("tsuguard: $TG phát hiện trong lịch sử (HARD STOP 4(c))") ;; esac
}

if [ "$TOM_TAT" = 1 ]; then
  [ "$SAU" = 1 ] && quet_sau >/dev/null
  # repo  workflow_do  code_scanning  dependabot  secret  pr_dependabot(cũ)  so_duyet  bypass  audit  gitleaks  tsuguard  vi_pham
  printf '%s\t%s\t%s\t%s\t%s\t%s(%s)\t%s\t%s\t%s\t%s\t%s\t%s\n' "$R" "$DO" "$CS" "$DB" "$SS" "$PR_BOT" "$PR_BOT_CU" "$DUYET" "$BYPASS" \
    "$AUDIT" "$GL" "$TG" "${#VI_PHAM[@]}"
else
  echo "== $R  (nhánh mặc định: $BR, ngưỡng $NGAY_TRAN ngày)"
  echo; echo "-- Workflow ở lượt hoàn tất gần nhất trên $BR (failure = ĐỎ): $DO đỏ"
  jq -r 'group_by(.workflowName)[]|map(select(.status=="completed"))|.[0]|select(.!=null)|"\(.conclusion)\t\(.workflowName)\t\(.databaseId)"' "$TMP/run.json"
  echo; echo "-- Code scanning mở: $CS (cao/nghiêm trọng quá hạn: $CS_CAO_CU)"
  [ -f "$TMP/cs.json" ] && jq -r '.[]|"\(.number) \(.tool.name) \(.rule.security_severity_level // .rule.severity) \(.rule.id) \(.most_recent_instance.location.path):\(.most_recent_instance.location.start_line)"' "$TMP/cs.json" || cat "$TMP/cs.err" 2>/dev/null
  echo; echo "-- Dependabot mở: $DB (cao/nghiêm trọng quá hạn: $DB_CAO_CU)"
  [ -f "$TMP/db.json" ] && jq -r '.[]|"\(.number) \(.security_advisory.severity) \(.dependency.package.name) \(.dependency.manifest_path) \(.security_advisory.ghsa_id)"' "$TMP/db.json" || cat "$TMP/db.err" 2>/dev/null
  echo; echo "-- Secret scanning mở (chỉ đếm, không in giá trị): $SS"
  echo; echo "-- PR mở (Dependabot: $PR_BOT, quá hạn: $PR_BOT_CU)"
  jqn "$TMP/pr.json" ".[]|\"#\(.number)\t\(.author.login)\t\(.createdAt|$TUOI) ngày\t\(.title)\""
  echo; echo "-- Ruleset $BR: số người duyệt bắt buộc = $DUYET (chuẩn RQ1: 1), bypass_actors = $BYPASS (chuẩn: 0, '?' = không đủ quyền đọc)"
  [ -f "$TMP/rules.json" ] && jq -r '.[]|.type' "$TMP/rules.json" | sort -u | tr '\n' ' '; echo
  echo; echo "-- Cấu hình bảo mật"
  for k in secret_scanning secret_scanning_push_protection dependabot_security_updates secret_scanning_non_provider_patterns secret_scanning_validity_checks; do
    printf '%-40s %s\n' "$k" "$(cfg "$k")"
  done
  if [ "$SAU" = 1 ]; then echo; echo "-- Quét cục bộ ($THU_MUC)"; quet_sau; fi
  echo
  if [ "${#VI_PHAM[@]}" -gt 0 ]; then echo "VI PHẠM NGƯỠNG (${#VI_PHAM[@]}):"; printf '  - %s\n' "${VI_PHAM[@]}"
  else echo "Không vi phạm ngưỡng RQ1."; fi
  echo "Xem log workflow đỏ:  gh run view <databaseId> -R $R --log-failed | tail -80"
fi

[ "$CONG" = 1 ] && [ "${#VI_PHAM[@]}" -gt 0 ] && exit 4
exit 0
