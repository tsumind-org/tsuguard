#!/usr/bin/env bash
#
# check-standards.sh - CỔNG KIỂM QUY ƯỚC.
#
# Chạy được ở hai nơi:
#   - Trong chính repo tsudev-standards (kiểm cả token và MANIFEST).
#   - Trong repo con đã đồng bộ (tự tìm bộ quy ước ở ./.standards).
#
# Cách dùng:
#   ./scripts/check-standards.sh
#   ./scripts/check-standards.sh --standards-dir .standards
#
# Mã thoát khác 0 = có vi phạm. CI PHẢI chặn merge khi script này thất bại.
set -uo pipefail

STD_DIR=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --standards-dir) STD_DIR="$2"; shift 2 ;;
    -h|--help) sed -n '2,15p' "$0"; exit 0 ;;
    *) echo "Tham số không hiểu: $1" >&2; exit 2 ;;
  esac
done

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 1

# Tự nhận diện: đang ở repo trung tâm, hay ở repo con?
IS_CENTRAL=0
if [[ -f "templates/gitignore/base.gitignore" && -f "tokens/design-tokens.json" ]]; then
  IS_CENTRAL=1
  STD_DIR="."
elif [[ -z "$STD_DIR" ]]; then
  STD_DIR=".standards"
fi

FAIL=0
WARN=0
pass() { printf '  ĐẠT   %s\n' "$1"; }
fail() { printf '  TRƯỢT %s\n' "$1" >&2; FAIL=$((FAIL + 1)); }
warn() { printf '  LƯU Ý %s\n' "$1" >&2; WARN=$((WARN + 1)); }

echo "Cổng kiểm quy ước TsuMIND - $( [[ $IS_CENTRAL == 1 ]] && echo 'repo trung tâm' || echo 'repo con' )"
echo

# ------------------------------------------------------------------
echo "1. Bộ quy ước"
# ------------------------------------------------------------------
if [[ $IS_CENTRAL == 0 ]]; then
  if [[ ! -d "$STD_DIR" ]]; then
    fail "không tìm thấy $STD_DIR - chạy ./scripts/sync-standards.sh"
  else
    pass "có bản sao quy ước tại $STD_DIR (v$(cat "$STD_DIR/VERSION" 2>/dev/null || echo '?'))"
    if [[ -f .standards-version ]]; then
      pass "có .standards-version ghi nguồn đồng bộ"
    else
      fail "thiếu .standards-version - bản sao quy ước không truy nguyên được"
    fi
  fi
else
  pass "đây là nguồn chân lý (v$(cat VERSION))"
fi

# ------------------------------------------------------------------
echo
echo "2. .gitignore"
# ------------------------------------------------------------------
BASE="$STD_DIR/templates/gitignore/base.gitignore"
if [[ ! -f .gitignore ]]; then
  fail "repo không có .gitignore"
elif [[ ! -f "$BASE" ]]; then
  warn "không đối chiếu được với bản chuẩn (thiếu $BASE)"
else
  missing=0
  while IFS= read -r line; do
    [[ -z "$line" || "$line" == \#* ]] && continue
    if ! grep -qxF -- "$line" .gitignore; then
      # Dạng neo gốc cũ (trước 13.114.0, XD-U6WQK) không với tới wrapper của monorepo (apps/<app>/android/) - LƯU Ý, chưa TRƯỢT.
      if [[ "$line" == '!**/gradle/wrapper/gradle-wrapper.jar' ]] && grep -qxF -- '!gradle/wrapper/gradle-wrapper.jar' .gitignore; then
        warn ".gitignore còn dạng cũ '!gradle/wrapper/gradle-wrapper.jar' - đổi thành '$line' (khớp cả wrapper trong apps/<app>/android/)"
        continue
      fi
      fail ".gitignore thiếu dòng chuẩn: $line"
      missing=$((missing + 1))
      [[ $missing -ge 10 ]] && { echo "  ... (còn nữa, dừng liệt kê)" >&2; break; }
    fi
  done < "$BASE"
  [[ $missing == 0 ]] && pass ".gitignore chứa đủ bản chuẩn"
fi

# ------------------------------------------------------------------
echo
echo "3. File nhạy cảm đang bị git theo dõi"
# ------------------------------------------------------------------
if git rev-parse --git-dir >/dev/null 2>&1; then
  # Mẫu bắt các file KHÔNG BAO GIỜ được nằm trong repo.
  LEAK_RE='(^|/)\.env$|(^|/)\.env\..*(?<!\.example)(?<!\.sample)$|\.pem$|\.pfx$|\.p12$|\.jks$|\.keystore$|(^|/)id_rsa|(^|/)id_ed25519|(^|/)\.npmrc$|(^|/)\.netrc$|(^|/)secrets\.(json|ya?ml)$|service-account.*\.json$|\.tfstate$|\.kdbx$|\.har$'
  leaked="$(git ls-files | grep -PI "$LEAK_RE" || true)"
  if [[ -n "$leaked" ]]; then
    blocked=0
    while IFS= read -r f; do
      # Miễn trừ có ghi chép: .standards-allow, mỗi dòng
      #   <đường dẫn> | <lý do> | <hết hiệu lực DD/MM/YYYY hoặc điều kiện>
      # Một lần awk duy nhất: tách cột rồi in "lý do<TAB>hạn".
      # KHÔNG được gsub lên $1 rồi print $0 - awk sẽ dựng lại $0 bằng OFS và
      # xóa mất chính dấu | đang dùng để phân cột.
      allow_info=""
      if [[ -f .standards-allow ]]; then
        allow_info="$(awk -F'|' -v p="$f" '
          /^[[:space:]]*#/ { next }
          NF >= 1 {
            k = $1; gsub(/^[[:space:]]+|[[:space:]]+$/, "", k)
            if (k != p) next
            r = (NF >= 2) ? $2 : ""; gsub(/^[[:space:]]+|[[:space:]]+$/, "", r)
            e = (NF >= 3) ? $3 : ""; gsub(/^[[:space:]]+|[[:space:]]+$/, "", e)
            print r "\t" e
            exit
          }' .standards-allow)"
      fi
      if [[ -n "$allow_info" ]]; then
        reason="${allow_info%%$'\t'*}"
        expiry="${allow_info#*$'\t'}"
        if [[ -z "$reason" || -z "$expiry" ]]; then
          fail "miễn trừ cho $f thiếu lý do hoặc hạn - .standards-allow cần đủ 3 cột"
          blocked=$((blocked + 1))
        else
          warn "$f được miễn trừ có chủ đích: $reason (hạn: $expiry)"
        fi
      else
        fail "file nhạy cảm đang được theo dõi: $f"
        blocked=$((blocked + 1))
      fi
    done <<< "$leaked"
    if [[ $blocked -gt 0 ]]; then
      echo "        Xử lý: git rm --cached <file>, rồi THU HỒI KHÓA theo" >&2
      echo "        docs/SECURITY_BASELINE.md mục 9.2 - khóa đã lộ là đã lộ." >&2
      echo "        Nếu file THẬT SỰ không chứa secret: khai vào .standards-allow" >&2
      echo "        kèm lý do và hạn (docs/GITIGNORE_POLICY.md mục 7)." >&2
    fi
  else
    pass "không có file nhạy cảm nào trong chỉ mục git"
  fi
else
  warn "không phải kho git - bỏ qua kiểm tra file bị theo dõi"
fi

# ------------------------------------------------------------------
echo
echo "3b. File BẮT BUỘC phải được commit"
# ------------------------------------------------------------------
# Quy tắc .gitignore riêng của repo có thể nuốt mất chính những file mà bộ quy
# ước bắt buộc phải commit - và nuốt hoàn toàn im lặng. Hay gặp nhất: repo có
# sẵn dòng `logs/` cho nhật ký chạy của ứng dụng, dòng đó chặn luôn thư mục
# điều phối phiên mà AGENT_PROTOCOL.md dựa vào.
if git rev-parse --git-dir >/dev/null 2>&1; then
  REQUIRED=(logs/STATE.md logs/LOCKS.md)
  [[ $IS_CENTRAL == 0 ]] && REQUIRED+=("$STD_DIR/AGENTS.md" "$STD_DIR/VERSION")
  req_ok=1
  for f in "${REQUIRED[@]}"; do
    if [[ ! -e "$f" ]]; then
      fail "thiếu file bắt buộc: $f"
      req_ok=0
    elif ! git ls-files --error-unmatch "$f" >/dev/null 2>&1; then
      why="$(git check-ignore -v "$f" 2>/dev/null || true)"
      if [[ -n "$why" ]]; then
        fail "$f TỒN TẠI nhưng bị .gitignore chặn nên không được commit"
        echo "        Quy tắc chặn: $why" >&2
        echo "        Sửa quy tắc đó cho hẹp lại (ví dụ logs/*.log thay vì logs/)." >&2
      else
        fail "$f chưa được thêm vào git"
      fi
      req_ok=0
    fi
  done
  # Toàn bộ bản sao quy ước cũng phải commit được, không được khuyết file nào.
  if [[ $IS_CENTRAL == 0 && -d "$STD_DIR" ]]; then
    swallowed="$(find "$STD_DIR" -type f -print0 2>/dev/null \
      | xargs -0 -r git check-ignore 2>/dev/null || true)"
    if [[ -n "$swallowed" ]]; then
      n="$(printf '%s\n' "$swallowed" | grep -c . || true)"
      fail "$n file trong $STD_DIR bị .gitignore chặn - bản sao quy ước sẽ khuyết"
      printf '%s\n' "$swallowed" | head -5 | sed 's/^/        /' >&2
      req_ok=0
    fi
  fi
  [[ $req_ok == 1 ]] && pass "mọi file bắt buộc đều được commit"
fi

# ------------------------------------------------------------------
echo
echo "3c. Mã nguồn bị .gitignore giấu (GI1)"
# ------------------------------------------------------------------
# Mẫu theo TÊN ở base.gitignore (*secret*, .npmrc...) từng nuốt src/secret.rs của tsuguard: build cục bộ xanh, git add -A im
# lặng, chỉ CI (clone sạch) mới đỏ. Chỉ LƯU Ý (chưa TRƯỢT) để không đỏ hàng loạt; chỉ xét TÊN tệp, không đọc nội dung.
if git rev-parse --git-dir >/dev/null 2>&1; then
  SRC_RE='(^|/)(src|lib|crates|app|apps|packages|tools|scripts|workers|cmd|internal)/'
  EXT_RE='\.(rs|ts|tsx|mts|cts|js|mjs|cjs|dart|cs|go|py|kt|kts|swift|java|sh|ps1|toml|ya?ml)$'
  SKIP_RE='(^|/)(node_modules|target|build|dist|out|obj|bin|\.next|\.open-next|\.dart_tool|\.venv|venv|__pycache__|\.wrangler|\.gradle|ephemeral|Pods|\.svelte-kit|\.astro|coverage)/|\.g\.dart$|\.freezed\.dart$|(^|/)generated_plugin'
  an="$(git ls-files --others --ignored --exclude-standard 2>/dev/null | grep -E "$SRC_RE" | grep -E "$EXT_RE" | grep -vE "$SKIP_RE" | head -20 || true)"
  # Chỉ luật ở .gitignore GỐC (nơi chép mẫu bộ quy ước); .gitignore con do công cụ sinh (Flutter, Gradle) ignore tệp sinh có chủ đích.
  co=0
  while IFS= read -r f; do
    [[ -z "$f" ]] && continue
    luat="$(git check-ignore -v -- "$f" 2>/dev/null | cut -f1)"
    [[ "$luat" == .gitignore:* ]] || continue
    co=1
    warn "mã nguồn bị ignore: $f ($luat) - đổi tên tệp, hoặc ngoại lệ hẹp '!$f' SAU mẫu chặn (GITIGNORE_POLICY.md mục 8)"
  done <<< "$an"
  [[ $co == 0 ]] && pass "không có tệp mã nguồn bị .gitignore gốc giấu"
fi

# ------------------------------------------------------------------
echo
echo "4. Quy ước gạch ngang (AGENTS.md mục 7.1)"
# ------------------------------------------------------------------
if git rev-parse --git-dir >/dev/null 2>&1; then
  # Dựng ký tự em-dash và en-dash từ mã byte thay vì viết literal, để chính
  # script này không vi phạm quy tắc mà nó đang canh.
  EM_DASH="$(printf '\xe2\x80\x94')"   # U+2014
  EN_DASH="$(printf '\xe2\x80\x93')"   # U+2013

  # Phạm vi quét: MỌI đuôi file văn bản và mã nguồn của hệ sinh thái, không chỉ
  # riêng web. Bản trước chỉ quét 10 đuôi nên em-dash lọt tự do vào .py, .cs,
  # .html, .sql, .toml - đúng những nơi tsuswico và tsucwico sống.
  DASH_GLOBS=(
    '*.md' '*.mdx' '*.txt' '*.rst' '*.adoc'
    '*.json' '*.jsonc' '*.yml' '*.yaml' '*.toml' '*.ini' '*.cfg' '*.conf' '*.env.example'
    '*.css' '*.scss' '*.sass' '*.less' '*.html' '*.htm' '*.xml' '*.svg'
    '*.js' '*.mjs' '*.cjs' '*.jsx' '*.ts' '*.tsx' '*.vue' '*.svelte'
    '*.py' '*.rb' '*.php' '*.go' '*.rs' '*.java' '*.kt' '*.kts' '*.swift'
    '*.cs' '*.c' '*.h' '*.cpp' '*.hpp' '*.cc'
    '*.sh' '*.bash' '*.zsh' '*.ps1' '*.bat'
    '*.sql' '*.graphql' '*.proto' '*.gradle' '*.tf'
  )
  # Miễn trừ theo AGENTS.md mục 7.1:
  #   1. migrations/ - file đã áp dụng là bất biến (lệch checksum).
  #   2. dòng trích dẫn chính ký tự này để định nghĩa quy tắc, nhận diện bằng
  #      mã điểm "U+2014" hoặc "U+2013" ghi trên cùng dòng.
  #   4. (13.44.1, XD-0011) bó Sigstore `*.sigstore.json` do cosign sinh: checkpoint Rekor là "signed note" có dòng chữ ký
  #      bắt đầu bằng U+2014, thuộc dữ liệu đã ký - sửa là bó hỏng. Miễn theo ĐUÔI + nội dung: tệp phải mang mediaType
  #      `application/vnd.dev.sigstore.bundle`, nên đổi tên tệp thường thành .sigstore.json không lách được.
  DASH_SKIP='^(migrations/|.*/migrations/|assets/brand/)'

  # Ngoại lệ 3 (v3.3.0) - dòng kế thừa NGUYÊN VĂN từ upstream ở repo fork.
  # Repo con khai `.standards-upstream` (repo=<owner>/<tên>, ref=<SHA 40 ký tự>). Một dòng có gạch dài chỉ được
  # miễn khi dòng đó (bỏ khoảng trắng đầu/cuối) có nguyên văn ở commit upstream `ref`. Chống lạm dụng:
  #   - `ref` phải là SHA đầy đủ, có trong repo và là TỔ TIÊN của HEAD (đã gộp thật, không trỏ bừa).
  #   - STANDARDS_VERIFY_UPSTREAM=1 (nên bật ở CI): tải `ref` từ chính https://github.com/<repo> - commit
  #     không thuộc upstream đã khai thì trượt, nên fork không tự tạo commit rồi khai làm "upstream" được.
  #   - Em-dash do fork tự thêm (dòng mới, hay sửa một dòng kế thừa) vẫn TRƯỢT như thường.
  UP_SET=""
  UP_EXEMPT_FILE="$(mktemp)"
  SIG_EXEMPT_FILE="$(mktemp)"
  # Bó hợp lệ = JSON đúng, .mediaType bắt đầu bằng application/vnd.dev.sigstore.bundle, và sau khi bỏ các chuỗi
  # verificationMaterial.tlogEntries[*].inclusionProof.checkpoint.envelope thì không còn gạch dài nào. Thiếu python3
  # ⇒ không miễn (đóng an toàn).
  is_sigstore_bundle() {
    [[ "$1" == *.sigstore.json ]] || return 1
    command -v python3 >/dev/null 2>&1 || return 1
    python3 -I -X utf8 - "$1" <<'PYEOF' 2>/dev/null
import json, sys
try:
    b = json.load(open(sys.argv[1], encoding="utf-8"))
    if not str(b.get("mediaType", "")).startswith("application/vnd.dev.sigstore.bundle"):
        sys.exit(1)
    for e in b.get("verificationMaterial", {}).get("tlogEntries", []) or []:
        cp = (e.get("inclusionProof") or {}).get("checkpoint")
        if isinstance(cp, dict) and "envelope" in cp:
            cp["envelope"] = ""
    rest = json.dumps(b, ensure_ascii=False)
    sys.exit(1 if ("\u2014" in rest or "\u2013" in rest) else 0)
except Exception:
    sys.exit(1)
PYEOF
  }
  if [[ $IS_CENTRAL == 0 && -f .standards-upstream ]]; then
    up_repo="$(sed -n 's/^repo=\([A-Za-z0-9_.-]*\/[A-Za-z0-9_.-]*\)[[:space:]]*$/\1/p' .standards-upstream | head -1)"
    up_ref="$(sed -n 's/^ref=\([0-9a-f]\{40\}\)[[:space:]]*$/\1/p' .standards-upstream | head -1)"
    if [[ -z "$up_repo" || -z "$up_ref" ]]; then
      fail ".standards-upstream sai định dạng: cần 'repo=<owner>/<tên>' và 'ref=<SHA đủ 40 ký tự thường>'"
    elif ! git cat-file -e "${up_ref}^{commit}" 2>/dev/null; then
      fail ".standards-upstream: commit $up_ref không có trong repo (chưa gộp upstream, hoặc clone nông)"
    elif ! git merge-base --is-ancestor "$up_ref" HEAD 2>/dev/null; then
      fail ".standards-upstream: $up_ref không phải tổ tiên của HEAD - chỉ khai commit upstream đã gộp"
    elif [[ "${STANDARDS_VERIFY_UPSTREAM:-0}" == 1 ]] \
      && ! git fetch --quiet --no-tags --depth=1 "https://github.com/${up_repo}.git" "$up_ref" 2>/dev/null; then
      fail ".standards-upstream: không tải được $up_ref từ github.com/$up_repo - commit không thuộc upstream đã khai"
    else
      UP_SET="$(mktemp)"
      git grep -h -I -F -e "$(printf '\xe2\x80\x94')" -e "$(printf '\xe2\x80\x93')" "$up_ref" -- 2>/dev/null \
        | tr -d '\r' | sed 's/^[[:space:]]*//; s/[[:space:]]*$//' | grep -v '^$' | sort -u > "$UP_SET" || true
      [[ "${STANDARDS_VERIFY_UPSTREAM:-0}" == 1 ]] && up_how="đã xác minh với github.com/$up_repo" \
        || up_how="chưa xác minh trực tuyến (bật STANDARDS_VERIFY_UPSTREAM=1 ở CI)"
      pass "ngoại lệ upstream: $up_repo@${up_ref:0:12}, $(wc -l < "$UP_SET" | tr -d ' ') dòng gốc - $up_how"
    fi
  fi

  scan_dash() {
    # $1 = ký tự cần bắt, $2 = mã điểm dùng làm dấu miễn trừ
    local ch="$1" code="$2" hits kept f lines rest
    hits="$(git ls-files -- "${DASH_GLOBS[@]}" 2>/dev/null \
      | grep -Ev "$DASH_SKIP" \
      | xargs -r grep -lF -- "$ch" 2>/dev/null || true)"
    [[ -z "$hits" ]] && return 0
    kept=""
    while IFS= read -r f; do
      [[ -z "$f" ]] && continue
      if is_sigstore_bundle "$f"; then printf '%s\n' "$f" >> "$SIG_EXEMPT_FILE"; continue; fi
      lines="$(grep -F -- "$ch" "$f" | grep -vF "$code" || true)"
      [[ -z "$lines" ]] && continue
      if [[ -n "$UP_SET" ]]; then
        rest="$(printf '%s\n' "$lines" | tr -d '\r' | sed 's/^[[:space:]]*//; s/[[:space:]]*$//' \
          | grep -vxF -f "$UP_SET" || true)"
        printf '%s\n' "$lines" | grep -c . >> "$UP_EXEMPT_FILE" || true
        if [[ -z "$rest" ]]; then continue; fi
        printf '%s\n' "$rest" | grep -c . | sed 's/^/-/' >> "$UP_EXEMPT_FILE" || true
      fi
      kept+="$f"$'\n'
    done <<< "$hits"
    printf '%s' "$kept"
  }

  # In dòng vi phạm của một file: khi có ngoại lệ upstream thì chỉ in dòng KHÔNG kế thừa.
  show_dash_lines() {
    local ch="$1" code="$2" f="$3"
    if [[ -n "$UP_SET" ]]; then
      grep -nF -- "$ch" "$f" | grep -vF "$code" | while IFS= read -r l; do
        t="$(printf '%s' "${l#*:}" | tr -d '\r' | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')"
        grep -qxF -- "$t" "$UP_SET" || printf '%s\n' "$l"
      done | head -3
    else
      grep -nF -- "$ch" "$f" | grep -vF "$code" | head -3
    fi
  }

  emdash="$(scan_dash "$EM_DASH" 'U+2014')"
  if [[ -n "$emdash" ]]; then
    while IFS= read -r f; do
      [[ -z "$f" ]] && continue
      fail "còn em-dash (U+2014) trong: $f"
      show_dash_lines "$EM_DASH" 'U+2014' "$f" | sed 's/^/        /' >&2
    done <<< "$emdash"
    echo "        Thay bằng gạch ngang ngắn - theo AGENTS.md mục 7.1." >&2
  else
    pass "không còn em-dash trong file văn bản và mã nguồn"
  fi

  # En-dash ở mức SHOULD NOT: cảnh báo chứ không chặn merge.
  endash="$(scan_dash "$EN_DASH" 'U+2013')"
  if [[ -n "$endash" ]]; then
    n_en="$(printf '%s\n' "$endash" | grep -c . || true)"
    warn "có en-dash (U+2013) trong $n_en file - nên thay bằng - (AGENTS.md mục 7.1)"
    printf '%s\n' "$endash" | grep -v '^$' | head -5 | sed 's/^/        /' >&2
  else
    pass "không có en-dash trong file văn bản và mã nguồn"
  fi

  if [[ -n "$UP_SET" ]]; then
    n_ex="$(awk '{s+=$1} END {print s+0}' "$UP_EXEMPT_FILE")"
    [[ "$n_ex" -gt 0 ]] && warn "miễn $n_ex dòng gạch dài kế thừa nguyên văn từ upstream (AGENTS.md mục 7.1, ngoại lệ 3)"
    rm -f "$UP_SET"
  fi
  n_sig="$(sort -u "$SIG_EXEMPT_FILE" | grep -c . || true)"
  [[ "$n_sig" -gt 0 ]] && warn "miễn $n_sig bó Sigstore (*.sigstore.json, bất biến byte) khỏi quét gạch dài (AGENTS.md mục 7.1, ngoại lệ 4)"
  rm -f "$UP_EXEMPT_FILE" "$SIG_EXEMPT_FILE"
fi

# ------------------------------------------------------------------
echo
echo "5. Định dạng ngày (DESIGN_SYSTEM.md mục 4)"
# ------------------------------------------------------------------
if git rev-parse --git-dir >/dev/null 2>&1; then
  isodate="$(git ls-files -- '*.md' 2>/dev/null \
    | xargs -r grep -lE '(^|[^0-9/-])20[0-9]{2}-[01][0-9]-[0-3][0-9]([^0-9/-]|$)' 2>/dev/null || true)"
  if [[ -n "$isodate" ]]; then
    while IFS= read -r f; do
      warn "có ngày dạng YYYY-MM-DD (quy ước hiển thị là DD/MM/YYYY): $f"
    done <<< "$isodate"
  else
    pass "ngày trong tài liệu theo đúng DD/MM/YYYY"
  fi
fi

# ------------------------------------------------------------------
# 5a. Một cổng đăng nhập (AUTH_AND_ACCOUNT.md mục 2.1) - chỉ repo con; cảnh báo, repo bật chặn bằng --strict ở CI.
if [[ $IS_CENTRAL == 0 && -f .standards/scripts/check-central-login.sh ]]; then
  echo
  echo "5a. Một cổng đăng nhập (AUTH_AND_ACCOUNT.md mục 2.1)"
  if login_out="$(bash .standards/scripts/check-central-login.sh --strict 2>&1)"; then
    pass "không thấy trang/ô đăng nhập ngoài cổng"
  else
    printf '%s\n' "$login_out" | head -20 >&2
    warn "nghi vi phạm một cổng đăng nhập - lập phiếu RA_SOAT_DANG_NHAP"
  fi
fi

# 5b. Thẻ phát hành sản phẩm (VERSIONING.md mục 2.2) - chỉ repo có packaging/package.json.
# Mức LƯU Ý: thẻ cũ đã phát hành là bất biến (mục 2.4), khuôn chỉ áp cho bản kế tiếp.
if [[ $IS_CENTRAL == 0 && -f packaging/package.json ]] && git rev-parse --git-dir >/dev/null 2>&1; then
  echo
  echo "5b. Thẻ phát hành (VERSIONING.md mục 2.2)"
  latest_tag="$(git tag --sort=-creatordate 2>/dev/null | grep -v '^deploy-' | head -1 || true)"
  if [[ -z "$latest_tag" ]]; then
    pass "chưa có thẻ phát hành nào"
  elif [[ "$latest_tag" =~ ^v[0-9]{2}\.[1-9][0-9]?\.[0-3][0-9][0-9]{2}(-(beta|rc)\.[0-9]+)?$ ]]; then
    pass "thẻ mới nhất $latest_tag đúng khuôn vYY.M.DDNN"
  else
    warn "thẻ mới nhất $latest_tag lệch khuôn vYY.M.DDNN - bản phát hành KẾ TIẾP phải theo VERSIONING.md mục 2.2 (đọc mục 2.4 trước khi đổi)"
  fi
fi

# 5l. Android versionCode = YY*10^6 + M*10^4 + DDNN (tháng luôn HAI chữ số, VERSIONING.md mục 2.2.1, phiếu KN-0034). Chỉ repo con có
# pubspec.yaml `version: YY.M.DDNN+<mã>` hoặc Gradle khai `versionName`/`versionCode` bằng hằng. Lệch = TRƯỢT: viết `YYMDDNN` theo nghĩa
# đen ở tháng 1-9 ra mã 7 chữ số NHỎ hơn mọi mã tháng 10-12 ⇒ Android/Play coi là hạ cấp, người dùng không cập nhật được.
if [[ $IS_CENTRAL == 0 ]] && git rev-parse --git-dir >/dev/null 2>&1; then
  vc_files="$(git -c core.quotePath=false ls-files -- '*pubspec.yaml' '*build.gradle' '*build.gradle.kts' 2>/dev/null || true)"
  if [[ -n "$vc_files" ]]; then
    echo
    echo "5l. Android versionCode (VERSIONING.md mục 2.2.1)"
    if ! command -v python3 >/dev/null 2>&1; then
      warn "thiếu python3 - không kiểm được versionCode"
    elif ! vc_out="$(git -c core.quotePath=false ls-files -z -- '*pubspec.yaml' '*build.gradle' '*build.gradle.kts' | python3 -I -X utf8 -c '
import re, sys
VER = re.compile(r"^([0-9]{2})\.([1-9][0-9]?)\.([0-3][0-9][0-9]{2})(?:-(?:beta|rc)\.[0-9]+)?$")
# Gradle: chỉ nhận dòng hằng trọn vẹn (biểu thức, biến => bỏ qua); ghép versionName/versionCode trong CÙNG khối {...}.
GN = re.compile(r"^\s*versionName\s*=?\s*\"([^\"]+)\"\s*$")
GC = re.compile(r"^\s*versionCode\s*=?\s*([0-9]+)\s*$")
def ma(v):
    m = VER.match(v)
    return None if not m else int(m[1]) * 10**6 + int(m[2]) * 10**4 + int(m[3])
def bo_comment(s):
    s = re.sub(r"/\*.*?\*/", " ", s, flags=re.S)
    return re.sub(r"(^|[^:])//.*$", r"\1", s, flags=re.M)
for f in sys.stdin.buffer.read().decode("utf-8", "replace").split("\0"):
    if not f:
        continue
    try:
        s = open(f, encoding="utf-8", errors="replace").read()
    except OSError:
        continue
    cap = []
    if f.endswith("pubspec.yaml"):
        m = re.search(r"^version:\s*[\"\x27]?([^\s+\"\x27]+)\+([0-9]+)", s, re.M)
        if m: cap.append((m[1], m[2]))
    else:
        khoi, ngan, dem = {}, [0], 0
        for dong in bo_comment(s).splitlines():
            n, c = GN.match(dong), GC.match(dong)
            if n: khoi.setdefault(ngan[-1], {})["n"] = n[1]
            if c: khoi.setdefault(ngan[-1], {})["c"] = c[1]
            for ch in dong:
                if ch == "{":
                    dem += 1; ngan.append(dem)
                elif ch == "}" and len(ngan) > 1:
                    ngan.pop()
        cap += [(k["n"], k["c"]) for k in khoi.values() if "n" in k and "c" in k]
    for ten, so in cap:
        k = ma(ten)
        if k is None:
            continue
        if int(so) == k:
            print(f"OK\t{f}: {ten} -> {so}")
        else:
            print(f"SAI\t{f}: {ten} có versionCode {so}, phải là {k:08d}")
')"; then
      warn "không chạy được bộ kiểm versionCode (python3 lỗi)"
    elif [[ -z "$vc_out" ]]; then
      pass "không có versionCode hằng theo khuôn YY.M.DDNN để kiểm"
    else
      while IFS=$'\t' read -r kq msg; do
        if [[ $kq == OK ]]; then pass "$msg"; else fail "$msg (YY*10^6 + M*10^4 + DDNN, tháng hai chữ số - VERSIONING.md 2.2.1)"; fi
      done <<< "$vc_out"
    fi
  fi
fi

# 5e. Cổng phát hành "bản cũ thấy yêu cầu cập nhật" (APP_INTEGRITY.md mục 8.1, phiếu CN1). Repo con có workflow phát hành sản phẩm
# chạy được phải khai app-integrity.json. Mức LƯU Ý (hạn chót = bản phát hành kế tiếp của từng repo, mục 7).
if [[ $IS_CENTRAL == 0 ]] && git rev-parse --git-dir >/dev/null 2>&1; then
  echo
  echo "5e. Cổng phát hành - app-integrity.json (APP_INTEGRITY.md mục 8.1)"
  REL_RE='gh release create|action-gh-release|tauri-apps/tauri-action|upload-google-play|goreleaser|electron-builder[^#]*--publish'
  rel_wf="$(grep -lE "$REL_RE" .github/workflows/*.yml .github/workflows/*.yaml 2>/dev/null | head -1 || true)"
  if [[ -f app-integrity.json ]]; then
    if ai_err="$(python3 -I -X utf8 - app-integrity.json <<'PY' 2>&1
import json, os, sys
try:
    d = json.load(open(sys.argv[1], encoding="utf-8"))
except Exception as e:
    sys.exit(f"không đọc được JSON: {e}")
loi = []
if d.get("v") != 1: loi.append('"v" phải là 1')
if not isinstance(d.get("product"), str) or not d["product"]: loi.append('thiếu "product"')
if not isinstance(d.get("channels"), list) or not d["channels"]: loi.append('thiếu "channels"')
nt = {"windows", "linux", "macos", "android", "ios", "web"}
if not isinstance(d.get("platforms"), list) or not d["platforms"] or not set(d["platforms"]) <= nt:
    loi.append('"platforms" phải là danh sách con của ' + ",".join(sorted(nt)))
g = d.get("update_gate") or {}
t = g.get("test") if isinstance(g, dict) else None
if not isinstance(t, str) or not t: loi.append('thiếu "update_gate.test"')
elif not os.path.exists(t): loi.append(f'"update_gate.test" trỏ tới {t} - không tồn tại')
# 13.14.0 (HD9, APP_INTEGRITY 2.6): huy hiệu "bản cũ" vàng/đỏ - {"icons","test"} hoặc {"na": lý do}.
b = g.get("badge") if isinstance(g, dict) else None
if b is None:
    loi.append('thiếu "update_gate.badge" (huy hiệu bản cũ vàng/đỏ, APP_INTEGRITY.md mục 2.6 - hạn bản phát hành kế tiếp)')
elif not isinstance(b, dict):
    loi.append('"update_gate.badge" phải là object')
elif isinstance(b.get("na"), str) and b["na"].strip():
    pass
else:
    for k in ("icons", "test"):
        v = b.get(k)
        if not isinstance(v, str) or not v: loi.append(f'thiếu "update_gate.badge.{k}"')
        elif not os.path.exists(v): loi.append(f'"update_gate.badge.{k}" trỏ tới {v} - không tồn tại')
# 13.22.0 (CN2, APP_INTEGRITY 2.7 + INSTALL_LOCATIONS.md): cài theo người dùng + cập nhật một chạm.
sc = d.get("install_scope")
may_tinh = bool(set(d.get("platforms") or []) & {"windows", "linux", "macos"}) if isinstance(d.get("platforms"), list) else False
if sc is None:
    loi.append('thiếu "install_scope" ("per-user" cho máy tính, "sandbox" cho Android/iOS/Web - INSTALL_LOCATIONS.md mục 1)')
elif sc not in ("per-user", "sandbox", "per-machine"):
    loi.append(f'"install_scope" = {sc!r} - chỉ nhận "per-user", "sandbox", hoặc "per-machine" kèm admin_required (INSTALL_LOCATIONS.md mục 1, 1A)')
elif sc == "per-machine" and not (isinstance(d.get("admin_required"), dict) and isinstance(d["admin_required"].get("reason"), str) and d["admin_required"]["reason"].strip()
                                  and any(isinstance(d["admin_required"].get(k), str) and d["admin_required"][k].strip() for k in ("manifest", "source"))):
    loi.append('"install_scope" = "per-machine" phải kèm "admin_required": {"reason", "manifest"} hoặc {"reason", "elevation": "runas-theo-yeu-cau", "source"} (INSTALL_LOCATIONS.md mục 1A; check-install-update.sh kiểm sâu)')
elif sc == "sandbox" and may_tinh:
    loi.append('"install_scope" = "sandbox" nhưng "platforms" có máy tính - phải "per-user"')
su = d.get("silent_update")
if su is True:
    pass
elif isinstance(su, dict) and isinstance(su.get("na"), str) and su["na"].strip():
    pass
elif su is None:
    loi.append('thiếu "silent_update" (true, hoặc {"na": lý do} - APP_INTEGRITY.md mục 2.7)')
else:
    loi.append('"silent_update" phải là true hoặc {"na": lý do} (cập nhật một chạm, APP_INTEGRITY.md mục 2.7)')
if loi: sys.exit("; ".join(loi))
PY
)"; then
      pass "app-integrity.json hợp lệ"
    else
      warn "app-integrity.json: $ai_err"
    fi
  elif [[ -n "$rel_wf" ]]; then
    warn "có workflow phát hành ($rel_wf) mà thiếu app-integrity.json - bản kế tiếp phải có cổng phiên bản + test bản cũ thấy yêu cầu cập nhật"
  else
    pass "không có workflow phát hành sản phẩm"
  fi
  # 13.71.0 (KN-0050, APP_INTEGRITY 2.1.3): CI tự nâng `latest` bản kê - "version_raise" trỏ workflow có Environment `versions` gọi
  # API nâng (qua .standards/scripts/nang-ban-ke.py), không gửi url `releases/latest`. LƯU Ý tới hết 31/12/2026, TRƯỢT từ 01/01/2027.
  if [[ -f app-integrity.json ]]; then
    vr_today="$(date +%Y%m%d)"
    if [[ "${STANDARDS_TEST:-}" == 1 && "${STANDARDS_TODAY:-}" =~ ^[0-9]{8}$ ]]; then vr_today="$STANDARDS_TODAY"; fi
    if vr_out="$(python3 -I -X utf8 - app-integrity.json <<'PY' 2>&1
import glob, json, os, re, sys
try:
    d = json.load(open(sys.argv[1], encoding="utf-8"))
except Exception as e:
    sys.exit(f"không đọc được JSON: {e}")
if not isinstance(d, dict):
    sys.exit("app-integrity.json phải là object")
vr = d.get("version_raise")
if vr is None:
    sys.exit('thiếu "version_raise" - CI phát hành phải tự nâng latest bản kê (APP_INTEGRITY.md mục 2.1.3, mẫu templates/versions-raise/)')
if not isinstance(vr, dict):
    sys.exit('"version_raise" phải là object')
if isinstance(vr.get("na"), str):
    if not vr["na"].strip(): sys.exit('"version_raise.na" phải ghi lý do')
    print(f'version_raise: na ({vr["na"].strip()})'); sys.exit(0)
loi = []
if vr.get("environment") != "versions":
    loi.append('"version_raise.environment" phải là "versions" (Environment riêng, không dùng chung release/production)')
wf = vr.get("workflow")
if not isinstance(wf, str) or not wf:
    loi.append('thiếu "version_raise.workflow"')
elif not os.path.isfile(wf):
    loi.append(f'"version_raise.workflow" trỏ tới {wf} - không tồn tại')
else:
    s = open(wf, encoding="utf-8", errors="replace").read()
    s = "\n".join(l for l in s.splitlines() if not l.lstrip().startswith("#"))
    if not re.search(r"(?m)^\s*environment:\s*['\"]?versions['\"]?\s*(#.*)?$|^\s*environment:\s*(#.*)?\n\s+name:\s*['\"]?versions['\"]?\s*(#.*)?$", s):
        loi.append(f"{wf} chưa có job khai environment: versions")
    if "nang-ban-ke.py" not in s and "/api/versions/raise/" not in s:
        loi.append(f"{wf} chưa gọi .standards/scripts/nang-ban-ke.py (hoặc /api/versions/raise/)")
ch = d.get("channels") if isinstance(d.get("channels"), list) else []
if "winget" in ch and not re.fullmatch(r"[A-Za-z0-9]+(\.[A-Za-z0-9]+)+", str(vr.get("winget", ""))):
    loi.append('"channels" có winget mà thiếu/sai "version_raise.winget" (vd. tsumind.TsuDisk)')
if "scoop" in ch:
    sc = vr.get("scoop")
    if not isinstance(sc, dict) or not isinstance(sc.get("manifest"), str) or "{version}" not in str(sc.get("asset", "")):
        loi.append('"channels" có scoop mà thiếu "version_raise.scoop" {"manifest", "asset" chứa {version}}')
# url gửi lên máy chủ phải chứa số bản: cấm releases/latest trong tệp gọi API nâng TRỰC TIẾP, chỉ trên dòng có url (tệp chỉ gọi
# nang-ban-ke.py đã được script chặn; link "tải bản mới nhất" trong ghi chú phát hành không bị bắt).
for f in sorted(set(glob.glob(".github/workflows/*.y*ml") + glob.glob("packaging/**/*.*", recursive=True) + glob.glob("tools/**/*.*", recursive=True))):
    try: t = open(f, encoding="utf-8", errors="replace").read()
    except OSError: continue
    if "versions/raise" not in t: continue
    for i, l in enumerate(t.splitlines(), 1):
        if ("releases/latest" in l and re.search(r"url", l, re.I) and "api.github.com" not in l and "repos/" not in l
                and not l.lstrip().startswith(("#", "//"))):
            loi.append(f"{f}:{i} dùng releases/latest - máy chủ đòi url releases/tag/v<V> (APP_INTEGRITY.md 2.1)")
if loi: sys.exit("; ".join(loi))
print(f"version_raise: Environment versions, {wf}")
PY
)"; then
      pass "$vr_out (nâng bản kê bằng CI, APP_INTEGRITY.md 2.1.3)"
    elif [[ "$vr_today" -ge 20270101 ]]; then
      fail "$vr_out"
    else
      warn "$vr_out (hạn 01/01/2027, sau đó chặn merge)"
    fi
  fi
  # 13.70.0 (KN-0049, chỉ đạo chủ dự án 09/12/2026): cổng cài theo người dùng vào TsuMIND + cập nhật một chạm. Workflow phát hành
  # MUST tự chạy check-install-update.sh (chặn phát hành). Ở đây: LƯU Ý tới hết 22/12/2026, từ 23/12/2026 TRƯỢT.
  IU_GATE="$STD_DIR/scripts/check-install-update.sh"
  iu_today="$(date +%Y%m%d)"
  # STANDARDS_TODAY chỉ nhận khi chạy kiểm thử (STANDARDS_TEST=1) - không dùng để né hạn trong workflow.
  if [[ "${STANDARDS_TEST:-}" == 1 && "${STANDARDS_TODAY:-}" =~ ^[0-9]{8}$ ]]; then iu_today="$STANDARDS_TODAY"; fi
  iu_bao() { if [[ "$iu_today" -ge 20261223 ]]; then fail "$1"; else warn "$1 (hạn 23/12/2026, sau đó chặn merge)"; fi; }
  # 13.76.1 (phiếu LO-0033): trước bản này sync-scripts.list thiếu cổng ⇒ sync cũ ở repo con không chép. Ghim >= 13.76.1 mà thiếu
  # = sync hỏng ⇒ TRƯỢT; ghim cũ hơn ⇒ LƯU Ý (nâng bộ quy ước là hết).
  iu_ver="$(tr -d '[:space:]' < "$STD_DIR/VERSION" 2>/dev/null || true)"
  if [[ ! -f "$IU_GATE" && -n "$iu_ver" && "$(printf '%s\n%s\n' 13.76.1 "$iu_ver" | sort -V | head -n1)" == "13.76.1" ]]; then
    fail "thiếu $IU_GATE dù bộ quy ước ghim $iu_ver - sync hỏng hoặc quá cũ; chạy: cp $STD_DIR/scripts/sync-standards.sh scripts/ && chmod +x scripts/sync-standards.sh && ./scripts/sync-standards.sh --ref v$iu_ver"
  elif [[ ! -f "$IU_GATE" ]]; then
    warn "thiếu $IU_GATE - nâng bộ quy ước lên >= 13.76.1 (./scripts/sync-standards.sh; bản cũ hơn thiếu cổng trong sync-scripts.list)"
  elif iu_out="$(bash "$IU_GATE" --root "$ROOT" 2>&1)"; then
    pass "cài theo người dùng, Start Menu TsuMIND, cập nhật một chạm (check-install-update.sh)"
    while IFS= read -r iu_l; do [[ -n "$iu_l" ]] && warn "cổng cài đặt: $iu_l"; done < <(printf '%s\n' "$iu_out" | sed -n 's/^ *LƯU Ý //p')
  else
    iu_tom="$(printf '%s\n' "$iu_out" | sed -n 's/^ *TRƯỢT //p' | head -4 | paste -sd ';' -)"
    [[ -n "$iu_tom" ]] || iu_tom="cổng lỗi: $(printf '%s\n' "$iu_out" | tail -2 | paste -sd ' ' -)"
    iu_bao "cổng cài đặt: $iu_tom"
  fi
  # Lời gọi tính cả composite action trong .github/, bỏ dòng chú thích YAML.
  if [[ -n "$rel_wf" ]] && ! grep -rqsE '^[^#]*check-install-update\.sh' .github/; then
    iu_bao "workflow phát hành ($rel_wf) chưa chạy check-install-update.sh trước khi tạo Release (APP_INTEGRITY.md mục 8.1)"
  fi

  # 5f. Dữ liệu tuyệt đối ở thiết bị (ADR-0008 mục 2.6). Có tệp khai ⇒ cổng TRƯỢT được; repo phát hành chưa khai ⇒ LƯU Ý
  #     (hạn chót = bản phát hành kế tiếp, phiếu con NB1R).
  echo
  echo "5f. Đường mạng của sản phẩm - network-egress.json (ADR-0008)"
  EGRESS_GATE="$STD_DIR/scripts/check-network-egress.sh"
  if [[ -f network-egress.json ]]; then
    if [[ ! -f "$EGRESS_GATE" ]]; then
      fail "có network-egress.json nhưng thiếu $EGRESS_GATE - chạy ./scripts/sync-standards.sh"
    elif eg_out="$(bash "$EGRESS_GATE" --root "$ROOT" 2>&1)"; then
      pass "chỉ dùng đường mạng đã khai (E1-E5)"
    else
      fail "cổng egress: $(printf '%s' "$eg_out" | tail -6 | tr '\n' ' ')"
    fi
  elif [[ -n "$rel_wf" ]]; then
    warn "có workflow phát hành ($rel_wf) mà thiếu network-egress.json - bản kế tiếp phải khai (ADR-0008, mẫu templates/network-egress.json)"
  else
    pass "không có workflow phát hành sản phẩm"
  fi

  # 5g. Thứ tự nền tảng (ADR-0009 mục 2.5): macOS/iOS dừng từ 02/12/2026 - job CI macOS/iOS TRƯỢT trừ khi ARCHITECTURE có lịch
  #     chủ dự án ấn định đã tới ngày; đóng gói Linux LƯU Ý (Lotus Share được miễn).
  echo
  echo "5g. Thứ tự nền tảng Website → Windows → Android (ADR-0009)"
  arch_doc="docs/ARCHITECTURE.md"
  today="$(date +%Y%m%d)"
  lich_ok() { # lich_ok <nền tảng> ⇒ 0 khi ARCHITECTURE có "Lịch nền tảng (ADR-0009): <nền tảng> từ DD/MM/YYYY" và ngày đã tới
    local line d
    [[ -f "$arch_doc" ]] || return 1
    line="$(grep -iE "Lịch nền tảng \(ADR-0009\): *$1 từ [0-9]{2}/[0-9]{2}/[0-9]{4}" "$arch_doc" | head -1)" || return 1
    d="$(printf '%s' "$line" | grep -oE '[0-9]{2}/[0-9]{2}/[0-9]{4}' | head -1 | awk -F/ '{print $3$2$1}')"
    [[ -n "$d" && "$d" -le "$today" ]]
  }
  # v12.1.1 (đề xuất tsufiles): workflow CHỈ có `workflow_dispatch` (không push/pull_request/schedule/workflow_call/release...) coi là
  # đã TẮT - không tự chạy; còn lại giữ (fail-closed: không đọc được khối on: thì coi là đang bật).
  wf_bat() { # wf_bat <tệp...> ⇒ in các tệp KHÔNG phải chỉ-dispatch
    python3 -I -X utf8 - "$@" <<'WFPY'
import re, sys
for f in sys.argv[1:]:
    try:
        lines = open(f, encoding="utf-8", errors="replace").read().splitlines()
    except OSError:
        continue
    trig = None
    for i, ln in enumerate(lines):
        m = re.match(r"^(?:on|['\"]on['\"]|true)\s*:\s*(.*?)\s*(?:#.*)?$", ln)
        if not m:
            continue
        v = m.group(1)
        if v:
            trig = set(re.findall(r"[A-Za-z_]+", v))
        else:
            trig = set()
            for nx in lines[i + 1:]:
                if not nx.strip() or nx.lstrip().startswith("#"):
                    continue
                if not nx.startswith((" ", "\t")):
                    break
                km = re.match(r"^( +|\t+)([A-Za-z_]+)\s*:", nx)
                if km and len(km.group(1)) <= 2:
                    trig.add(km.group(2))
        break
    if trig != {"workflow_dispatch"}:
        print(f)
WFPY
  }
  apple_wf="$(grep -lE 'runs-on:.*macos|xcodebuild|xcrun +(notarytool|altool)|flutter build (ios|ipa|macos)|--target +[a-z0-9_]+-apple-' \
              .github/workflows/*.yml .github/workflows/*.yaml 2>/dev/null || true)"
  apple_tat=""
  for f in $apple_wf; do [[ -n "$(wf_bat "$f")" ]] || apple_tat+="$f "; done
  apple_wf="$( [[ -n "$apple_wf" ]] && wf_bat $apple_wf | tr '\n' ' ' || true)"
  if [[ -n "$apple_tat" ]] && ! lich_ok macOS && ! lich_ok iOS; then
    warn "workflow nền tảng đã dừng chỉ để chạy tay (${apple_tat% }) - XOÁ tệp, ghi lệnh khôi phục 'git show <commit>:<đường dẫn>' vào ADR repo (ADR-0009 mục 2.2.1 điểm 4)"
  fi
  if [[ -n "$apple_wf" ]]; then
    if lich_ok macOS || lich_ok iOS; then
      pass "job macOS/iOS có lịch chủ dự án ấn định ($arch_doc)"
    else
      fail "workflow dựng macOS/iOS ($apple_wf) - dừng từ 02/12/2026 (ADR-0009 2.4): gỡ/tắt job, hoặc chờ chủ dự án ấn định lịch"
    fi
  else
    pass "không có job dựng macOS/iOS"
  fi
  linux_wf="$(grep -lE 'cargo[- ]deb|cargo generate-rpm|appimagetool|linuxdeploy|flatpak-builder|nfpm|dpkg-deb|rpmbuild|flutter build linux|--bundles +[a-z,]*(deb|rpm|appimage)|rid: *linux-(x64|arm64|musl)|(-r|--runtime) +linux-(x64|arm64)|target: *(x86_64|aarch64)-unknown-linux' \
              .github/workflows/*.yml .github/workflows/*.yaml 2>/dev/null || true)"
  linux_wf="$( [[ -n "$linux_wf" ]] && wf_bat $linux_wf | tr '\n' ' ' || true)"
  repo_url="$(git remote get-url origin 2>/dev/null || true)"
  if [[ -n "$linux_wf" && "$repo_url" != *lotus-share* ]] && ! lich_ok Linux; then
    warn "workflow đóng gói Linux ($linux_wf) - Linux tạm dừng (ADR-0009 2.4) trừ Lotus Share; tắt job hoặc chờ lịch chủ dự án"
  elif [[ -n "$linux_wf" ]]; then
    pass "đóng gói Linux được phép (Lotus Share hoặc đã có lịch)"
  fi
fi

# 5h. Đường kích CI thứ hai khi GitHub sự cố (GIT_WORKFLOW 4.6, phiếu KN2/KN3 03/12/2026): workflow chạy cho `pull_request` mà thiếu
#     `workflow_dispatch` thì lúc Actions/Webhooks sự cố không kích lại được bằng `gh workflow run` (scripts/ci-cho.sh). Mức LƯU Ý.
echo
echo "5h. Workflow PR có workflow_dispatch (GIT_WORKFLOW 4.6)"
pr_khong_dispatch=""
for wf in .github/workflows/*.yml .github/workflows/*.yaml; do
  [[ -f "$wf" ]] || continue
  grep -qE '^\s*pull_request\s*:|^on:\s*\[?.*\bpull_request\b' "$wf" || continue
  grep -qE '^\s*workflow_dispatch\s*:|^on:\s*\[.*\bworkflow_dispatch\b' "$wf" || pr_khong_dispatch+="$wf "
done
# Bản trung tâm: mẫu workflow repo con chép nguyên văn cũng phải tự đạt mục này (phiếu LO-0012).
if [[ -f docs/SYNC.md && -d templates ]]; then
  while IFS= read -r -d '' wf; do
    grep -qE '^\s*pull_request\s*:|^on:\s*\[?.*\bpull_request\b' "$wf" || continue
    grep -qE '^\s*workflow_dispatch\s*:|^on:\s*\[.*\bworkflow_dispatch\b' "$wf" && continue
    fail "mẫu workflow chạy cho pull_request mà thiếu workflow_dispatch: $wf - repo con chép nguyên văn sẽ trượt mục này"
  done < <(find templates -name '*.yml' -print0 -o -name '*.yaml' -print0)
fi
if [[ -n "$pr_khong_dispatch" ]]; then
  warn "workflow chạy cho pull_request mà thiếu workflow_dispatch: ${pr_khong_dispatch% } - thêm 'workflow_dispatch:' để ci-cho.sh kích lại được khi GitHub sự cố"
else
  pass "mọi workflow chạy cho pull_request đều có workflow_dispatch (hoặc không có workflow PR)"
fi

# 5i. Kế hoạch huy hiệu (CERTIFICATION.md mục 3, ADR-0012 mục 2.1 + 2.8 - phiếu HD4 03/12/2026). Mức LƯU Ý.
#     Thiếu mục "## Kế hoạch huy hiệu" trong docs/PLAN.md, hoặc dòng C10/C11 (nhãn hiệu, quyền tác giả - có phí) khác "không áp dụng".
if [[ -f docs/PLAN.md ]]; then
  echo
  echo "5i. Kế hoạch huy hiệu (CERTIFICATION.md mục 3)"
  if ! grep -qE '^##+ Kế hoạch huy hiệu' docs/PLAN.md; then
    warn "docs/PLAN.md thiếu mục '## Kế hoạch huy hiệu' - lập theo CERTIFICATION.md mục 3 (ADR-0012)"
  else
    hh_co_phi="$(awk -F'|' '
      /^##+ Kế hoạch huy hiệu/ { f = 1; next }
      f && /^##+ / { f = 0 }
      f && $2 ~ /^[[:space:]]*C1[01][[:space:]]*$/ {
        st = $4; sub(/^[[:space:]]+/, "", st)
        if (st !~ /^không áp dụng/) { c = $2; gsub(/[[:space:]]/, "", c); printf "%s ", c }
      }' docs/PLAN.md)"
    if [[ -n "$hh_co_phi" ]]; then
      warn "Kế hoạch huy hiệu: ${hh_co_phi}phải là 'không áp dụng: có phí (nguyên tắc chi phí 0)' - CERTIFICATION.md mục 1 điểm 5, ADR-0012 mục 2.8"
    else
      pass "có Kế hoạch huy hiệu; C10/C11 (nếu có) ghi không áp dụng"
    fi
  fi
fi

# 5j. Kiến trúc phụ trong CI chỉ chạy tay (ADR-0009 mục 2.2.1, phiếu KN5 03/12/2026): job Windows ARM64 (runner `windows-11-arm`,
#     đích `win-arm64`/`aarch64-pc-windows-msvc`...) tự chạy theo push/PR/tag mà không khai `Ngoại lệ ARM64:` ⇒ TRƯỢT;
#     runner ARM không phải Windows ⇒ LƯU Ý. Logic + 24 ca test: scripts/check-kien-truc-phu.sh, test-check-kien-truc-phu.sh.
#     13.10.1 (phiếu LO5): cổng là vỏ .sh nhúng Python - sync cũ (v12.1.1-v13.10.0) chỉ chép `*.sh` nên bản .py 13.10.0 không tới repo
#     con. Bản ghim >= 13.10.1 mà thiếu cổng = sync hỏng ⇒ TRƯỢT (không còn che bằng LƯU Ý); bản ghim cũ hơn ⇒ LƯU Ý.
if compgen -G ".github/workflows/*.y*ml" >/dev/null; then
  echo
  echo "5j. Kiến trúc phụ (ARM64) chỉ chạy tay (ADR-0009 mục 2.2.1)"
  KTP_GATE="$STD_DIR/scripts/check-kien-truc-phu.sh"
  [[ -f "$KTP_GATE" ]] || KTP_GATE="$STD_DIR/scripts/check-kien-truc-phu.py"
  ktp_ver="$(tr -d '[:space:]' < "$STD_DIR/VERSION" 2>/dev/null || true)"
  if [[ ! -f "$KTP_GATE" ]]; then
    if [[ -n "$ktp_ver" && "$(printf '%s\n%s\n' 13.10.1 "$ktp_ver" | sort -V | head -n1)" == "13.10.1" ]]; then
      fail "thiếu $STD_DIR/scripts/check-kien-truc-phu.sh dù bộ quy ước ghim $ktp_ver - sync hỏng; chạy lại ./scripts/sync-standards.sh"
    else
      warn "thiếu $STD_DIR/scripts/check-kien-truc-phu.sh - chạy ./scripts/sync-standards.sh (bộ quy ước >= 13.10.1)"
    fi
  else
    case "$KTP_GATE" in
      *.sh) ktp_out="$(bash "$KTP_GATE" --root "$ROOT" 2>&1)"; ktp_rc=$? ;;
      *)    ktp_out="$(python3 -I -X utf8 "$KTP_GATE" --root "$ROOT" 2>&1)"; ktp_rc=$? ;;
    esac
    case "$ktp_rc" in
      0) pass "không có job Windows ARM64 tự chạy (hoặc đã khai ngoại lệ có ADR)"
         [[ -n "$ktp_out" ]] && printf '%s\n' "$ktp_out" | sed 's/^/        /' ;;
      1) fail "job kiến trúc phụ tự chạy: $(printf '%s' "$ktp_out" | grep -E '^TRƯỢT' | sed 's/^TRƯỢT: //' | tr '\n' ';')"
         printf '%s\n' "$ktp_out" | grep -E '^Sửa' | sed 's/^/        /' ;;
      *) while IFS= read -r ln; do [[ -n "$ln" ]] && warn "${ln#LƯU Ý: }"; done <<< "$ktp_out" ;;
    esac
  fi
fi

# 5k. Mã phiếu cấp phát toàn hệ (ADR-0017, NAMING_CONVENTION.md mục 19, Phase ID1 03/12/2026): phiếu đặt ngày >= 20261204 theo
#     khuôn `YYYYMMDD_<LOAI>-<NNNN>_<chu-de>.md`, dòng "Mã phiếu" = tên tệp, không trùng mã trong repo, chủ đề an toàn (repo public
#     ⇒ tên phiếu công khai), ADR không trùng số. Phiếu cũ không đổi tên; cũ còn MỞ trùng mã ⇒ LƯU Ý. Logic + test:
#     scripts/tsu-phieu.py, test-tsu-phieu.py; vỏ check-phieu.sh. Bản ghim >= 13.15.0 mà thiếu cổng = sync hỏng ⇒ TRƯỢT.
if [[ -d logs/handover || -d docs/adr ]]; then
  echo
  echo "5k. Mã phiếu cấp phát toàn hệ (ADR-0017)"
  PH_GATE="$STD_DIR/scripts/check-phieu.sh"
  ph_ver="$(tr -d '[:space:]' < "$STD_DIR/VERSION" 2>/dev/null || true)"
  if [[ ! -f "$PH_GATE" || ! -f "$STD_DIR/scripts/tsu-phieu.py" ]]; then
    if [[ -n "$ph_ver" && "$(printf '%s\n%s\n' 13.15.0 "$ph_ver" | sort -V | head -n1)" == "13.15.0" ]]; then
      fail "thiếu $STD_DIR/scripts/check-phieu.sh hoặc tsu-phieu.py dù bộ quy ước ghim $ph_ver - sync hỏng; chạy lại ./scripts/sync-standards.sh"
    else
      warn "thiếu cổng mã phiếu ($STD_DIR/scripts/check-phieu.sh) - chạy ./scripts/sync-standards.sh (bộ quy ước >= 13.15.0)"
    fi
  else
    ph_out="$(bash "$PH_GATE" --root "$ROOT" 2>&1)"; ph_rc=$?
    case "$ph_rc" in
      0) pass "$(printf '%s' "$ph_out" | sed -n 's/^ĐẠT: //p' | head -n1)" ;;
      1) while IFS= read -r ln; do
           case "$ln" in
             TRƯỢT:*) fail "${ln#TRƯỢT: }" ;;
             LƯU\ Ý:*) warn "${ln#LƯU Ý: }" ;;
           esac
         done <<< "$ph_out" ;;
      *) while IFS= read -r ln; do [[ -n "$ln" ]] && warn "${ln#LƯU Ý: }"; done <<< "$ph_out" ;;
    esac
  fi
fi

# 5m. Mã gói/định danh cài đặt `tsudev` → `tsumind` (NAMING_CONVENTION.md mục 21.4, HD-0217, chủ dự án 15/12/2026): manifest
#     winget/Scoop, gói APT/RPM, app-integrity.json, network-egress.json, lệnh cài ở README/website. LƯU Ý tới hết 31/01/2027, TRƯỢT từ
#     01/02/2027. Logic + test: scripts/check-ma-goi.py, test-check-ma-goi.py. Bộ quy ước cũ chưa có cổng ⇒ LƯU Ý.
echo
echo "5m. Mã gói tsudev → tsumind (NAMING_CONVENTION.md mục 21.4)"
MG_GATE="$STD_DIR/scripts/check-ma-goi.py"
[[ $IS_CENTRAL == 1 ]] && MG_GATE="scripts/check-ma-goi.py"
if [[ ! -f "$MG_GATE" ]]; then
  warn "thiếu $MG_GATE - nâng bộ quy ước lên >= 13.98.0 (./scripts/sync-standards.sh)"
else
  # Hạn + ngày hôm nay xử lý trong check-ma-goi.py (--han; STANDARDS_TODAY chỉ nhận khi STANDARDS_TEST=1) - có ca kiểm thử.
  mg_out="$(python3 -I -X utf8 "$MG_GATE" --root "$ROOT" --han 20270201 2>&1)"; mg_rc=$?
  mg_mien="$(printf '%s\n' "$mg_out" | sed -n 's/^LƯU Ý //p' | head -1 | cut -c1-200)"
  [[ -n "$mg_mien" ]] && warn "mã gói: $mg_mien"
  if [[ $mg_rc == 0 ]]; then
    pass "không còn mã gói tsudev ở manifest, tệp khai, lệnh cài (check-ma-goi.py)"
  else
    mg_n="$(printf '%s\n' "$mg_out" | grep -c '^VI PHẠM' || true)"
    mg_tom="$(printf '%s\n' "$mg_out" | sed -n 's/^VI PHẠM //p' | head -3 | cut -c1-140 | paste -sd ';' -)"
    [[ -n "$mg_tom" ]] || mg_tom="cổng lỗi: $(printf '%s\n' "$mg_out" | tail -2 | paste -sd ' ' -)"
    if [[ $mg_rc == 3 ]]; then
      warn "$mg_n dòng còn mã gói tsudev (hạn 01/02/2027, sau đó chặn merge; chạy python3 -I -X utf8 $MG_GATE --root . xem đủ): $mg_tom"
    else
      fail "$mg_n dòng còn mã gói tsudev (đổi ở bản phát hành kế, mục 21.4): $mg_tom"
    fi
  fi
fi

# 5n. Không dẫn tới repo/Org GitHub của hệ trên bề mặt người dùng thấy (PRODUCT_POLICY.md mục 3.10, ADR-0036, HD-0220, chủ dự án
#     16/12/2026). Giữ URL lớp máy (updater, winget, Scoop) và lệnh cài sao chép được. LƯU Ý tới hết 31/01/2027, TRƯỢT từ 01/02/2027 (ADR-0046).
#     Logic + test: scripts/check-lien-ket-github.py, test-check-lien-ket-github.py. Bộ quy ước cũ chưa có cổng ⇒ LƯU Ý.
echo
echo "5n. Liên kết GitHub của hệ trên bề mặt người dùng thấy (PRODUCT_POLICY.md mục 3.10)"
LK_GATE="$STD_DIR/scripts/check-lien-ket-github.py"
[[ $IS_CENTRAL == 1 ]] && LK_GATE="scripts/check-lien-ket-github.py"
if [[ ! -f "$LK_GATE" ]]; then
  warn "thiếu $LK_GATE - nâng bộ quy ước lên >= 13.99.0 (./scripts/sync-standards.sh)"
else
  lk_out="$(python3 -I -X utf8 "$LK_GATE" --root "$ROOT" --han 20270201 2>&1)"; lk_rc=$?
  lk_mien="$(printf '%s\n' "$lk_out" | sed -n 's/^LƯU Ý //p' | paste -sd ';' - | cut -c1-300)"
  [[ -n "$lk_mien" ]] && warn "liên kết GitHub: $lk_mien"
  if [[ $lk_rc == 0 ]]; then
    pass "không còn liên kết GitHub của hệ trên bề mặt người dùng thấy (check-lien-ket-github.py)"
  else
    lk_n="$(printf '%s\n' "$lk_out" | grep -c '^VI PHẠM' || true)"
    lk_tom="$(printf '%s\n' "$lk_out" | sed -n 's/^VI PHẠM //p' | head -3 | cut -c1-140 | paste -sd ';' -)"
    [[ -n "$lk_tom" ]] || lk_tom="cổng lỗi: $(printf '%s\n' "$lk_out" | tail -2 | paste -sd ' ' -)"
    if [[ $lk_rc == 3 ]]; then
      warn "$lk_n dòng còn dẫn tới GitHub của hệ (hạn 01/02/2027, sau đó chặn merge; chạy python3 -I -X utf8 $LK_GATE --root . xem đủ): $lk_tom"
    else
      fail "$lk_n dòng còn dẫn tới GitHub của hệ (mục 3.10, đánh dấu GHLINK-MAY nếu là lớp máy): $lk_tom"
    fi
  fi
fi

# 5r. `tsumind/` không phải chủ GitHub của hệ (PACKAGING.md mục 8, HD-0249). Logic + test: scripts/check-chu-github-la.py, test-check-chu-github-la.py.
echo
echo "5r. Không dùng tsumind/ làm chủ trên GitHub (PACKAGING.md mục 8)"
CL_GATE="$STD_DIR/scripts/check-chu-github-la.py"
[[ $IS_CENTRAL == 1 ]] && CL_GATE="scripts/check-chu-github-la.py"
if [[ ! -f "$CL_GATE" ]]; then
  warn "thiếu $CL_GATE - nâng bộ quy ước lên >= 13.127.0 (./scripts/sync-standards.sh)"
elif cl_out="$(python3 -I -X utf8 "$CL_GATE" --root "$ROOT" 2>&1)"; then
  pass "không có địa chỉ GitHub, tap hay action thuộc tsumind/ của người khác${cl_out:+ ($cl_out)}"
else
  fail "dùng tsumind/ làm chủ GitHub (đúng: tsumind-org/): $(printf '%s\n' "$cl_out" | head -5 | paste -sd ';' -)"
fi

# 5s. Không donate/ủng hộ/đồng hành (PRODUCT_POLICY.md mục 3.7, ADR-0047, HD-0251). LƯU Ý tới hết 31/01/2027, TRƯỢT từ 01/02/2027.
#     Logic + test: scripts/check-ung-ho.py, test-check-ung-ho.py. Bộ quy ước trung tâm định nghĩa quy tắc nên không tự quét.
echo
echo "5s. Không kêu gọi donate, ủng hộ, đồng hành (PRODUCT_POLICY.md mục 3.7)"
UH_GATE="$STD_DIR/scripts/check-ung-ho.py"
if [[ $IS_CENTRAL == 1 ]]; then
  pass "bộ quy ước trung tâm (không quét chính nơi định nghĩa quy tắc)"
elif [[ ! -f "$UH_GATE" ]]; then
  warn "thiếu $UH_GATE - nâng bộ quy ước lên >= 13.128.0 (./scripts/sync-standards.sh)"
else
  uh_out="$(python3 -I -X utf8 "$UH_GATE" --root "$ROOT" --han 20270201 2>&1)"; uh_rc=$?
  uh_mien="$(printf '%s\n' "$uh_out" | sed -n 's/^LƯU Ý //p' | head -1)"
  [[ -n "$uh_mien" ]] && warn "ủng hộ: $uh_mien"
  if [[ $uh_rc == 0 ]]; then
    pass "không còn lời kêu gọi, liên kết hay cấu hình donate (check-ung-ho.py)"
  else
    uh_n="$(printf '%s\n' "$uh_out" | grep -c '^VI PHẠM' || true)"
    uh_tom="$(printf '%s\n' "$uh_out" | sed -n 's/^VI PHẠM //p' | head -3 | cut -c1-140 | paste -sd ';' -)"
    [[ -n "$uh_tom" ]] || uh_tom="cổng lỗi: $(printf '%s\n' "$uh_out" | tail -2 | paste -sd ' ' -)"
    if [[ $uh_rc == 3 ]]; then
      warn "$uh_n chỗ còn kêu gọi ủng hộ (hạn 01/02/2027, sau đó chặn merge; chạy python3 -I -X utf8 $UH_GATE --root . xem đủ): $uh_tom"
    else
      fail "$uh_n chỗ còn kêu gọi ủng hộ (ADR-0047): $uh_tom"
    fi
  fi
fi

# 5u. Hồ sơ cửa hàng khớp mã (STORE_SUBMISSION.md mục 3.1, HD-0271): tên gói, quyền, giới hạn ký tự. LƯU Ý tới hết 31/01/2027, TRƯỢT từ 01/02/2027.
#     Phần cần mạng và ngày đối chiếu chính sách chỉ chạy lúc sắp gửi: check-store-declarations.py --truoc-khi-gui.
echo
echo "5u. Hồ sơ cửa hàng khớp mã (STORE_SUBMISSION.md mục 3.1)"
SD_GATE="$STD_DIR/scripts/check-store-declarations.py"
if [[ $IS_CENTRAL == 1 || ! -f docs/store/google-play.md ]]; then
  pass "không có hồ sơ Google Play"
elif [[ ! -f "$SD_GATE" ]]; then
  warn "thiếu $SD_GATE - nâng bộ quy ước lên >= 13.155.0 (./scripts/sync-standards.sh)"
elif sd_out="$(python3 -I -X utf8 "$SD_GATE" --root "$ROOT" 2>&1)"; then
  pass "$sd_out"
else
  sd_tom="$(printf '%s\n' "$sd_out" | head -4 | paste -sd ';' -)"
  if [[ "$(date +%Y%m%d)" -lt 20270201 ]]; then
    warn "hồ sơ cửa hàng (hạn 01/02/2027, sau đó chặn merge): $sd_tom"
  else
    fail "hồ sơ cửa hàng: $sd_tom"
  fi
fi

# 5o. Không dấu vết AI ở commit mới, mô tả PR, tệp công khai (AGENT_PROTOCOL.md 6.1 lớp 3, HD-0017 mục 2.3, Phase DV1). Commit mới
#     của nhánh/PR và mô tả PR: TRƯỢT ngay. Tệp công khai đã có từ trước: LƯU Ý tới hết 15/01/2027 (phiếu con sửa), TRƯỢT từ 16/01/2027.
#     Lịch sử `main` KHÔNG kiểm (HD-0017 mục 2.5). CI: checkout `fetch-depth: 0` + GH_TOKEN chỉ đọc để kiểm mô tả PR.
#     Logic + test: scripts/check-dau-vet-ai.py, test-check-dau-vet-ai.py. Bộ quy ước cũ chưa có cổng ⇒ LƯU Ý.
echo
echo "5o. Không dấu vết AI ở commit, PR, tệp công khai (AGENT_PROTOCOL.md mục 6.1)"
DV_GATE="$STD_DIR/scripts/check-dau-vet-ai.py"
[[ $IS_CENTRAL == 1 ]] && DV_GATE="scripts/check-dau-vet-ai.py"
if [[ ! -f "$DV_GATE" ]]; then
  warn "thiếu $DV_GATE - nâng bộ quy ước lên >= 13.107.0 (./scripts/sync-standards.sh)"
else
  dv_base="origin/main"
  [[ -n "${GITHUB_BASE_REF:-}" ]] && dv_base="origin/$GITHUB_BASE_REF"
  dv_args=(--root "$ROOT" --base "$dv_base" --han 20270115)
  if [[ "${GITHUB_EVENT_NAME:-}" == pull_request* && "${GITHUB_REF:-}" =~ ^refs/pull/([0-9]+)/ && -n "${GH_TOKEN:-}${GITHUB_TOKEN:-}" ]]; then
    dv_args+=(--pr "${BASH_REMATCH[1]}")
  fi
  dv_out="$(python3 -I -X utf8 "$DV_GATE" "${dv_args[@]}" 2>&1)"; dv_rc=$?
  dv_ln="$(printf '%s\n' "$dv_out" | sed -n 's/^LƯU Ý //p' | head -3 | cut -c1-160 | paste -sd ';' -)"
  if [[ $dv_rc == 0 ]]; then
    [[ -n "$dv_ln" ]] && warn "dấu vết AI: $dv_ln"
    pass "không có dấu vết AI ở commit mới, mô tả PR, tệp công khai (check-dau-vet-ai.py)"
  elif [[ $dv_rc == 3 ]]; then
    dv_n="$(printf '%s\n' "$dv_out" | grep -c '^LƯU Ý .*mang dấu vết AI' || true)"
    warn "$dv_n dòng tệp công khai còn dấu vết AI (hạn 16/01/2027, sau đó chặn merge; chạy python3 -I -X utf8 $DV_GATE --root . --toan-bo xem đủ): $dv_ln"
  else
    dv_tom="$(printf '%s\n' "$dv_out" | sed -n 's/^VI PHẠM //p' | head -3 | cut -c1-160 | paste -sd ';' -)"
    [[ -n "$dv_tom" ]] || dv_tom="cổng lỗi: $(printf '%s\n' "$dv_out" | tail -2 | paste -sd ' ' -)"
    fail "dấu vết AI (AGENT_PROTOCOL.md 6.1 - viết nội dung TsuMIND trung tính; commit của nhánh thì làm lại commit): $dv_tom"
  fi
fi

# 5p. Mức chuẩn công cụ (ADR-0041): Flutter/Rust/Node/JDK ghim đúng bản chuẩn hoặc bản liền trước; lệch hoặc ghim trôi
#     thì LƯU Ý tới hết ngày liền trước hạn chót (ngày nâng + han_ngay), TRƯỢT từ hạn chót; dưới mức tối thiểu bảo mật TRƯỢT
#     ngay. Repo trung tâm quét thêm templates/, không hạn chờ (LO-0064).
echo
echo "5p. Mức chuẩn công cụ - docs/toolchains.json (ADR-0041)"
TC_GATE="$STD_DIR/scripts/check-toolchain.py"
TC_JSON="$STD_DIR/docs/toolchains.json"
if [[ ! -f "$TC_GATE" || ! -f "$TC_JSON" ]]; then
  warn "thiếu cổng mức chuẩn công cụ - nâng bộ quy ước lên >= 13.113.0 (./scripts/sync-standards.sh)"
elif ! command -v python3 >/dev/null 2>&1; then
  warn "không có python3 - bỏ qua cổng mức chuẩn công cụ"
else
  tc_out="$(python3 "$TC_GATE" --root "$ROOT" --chuan "$TC_JSON" 2>&1)"; tc_rc=$?
  while IFS= read -r tc_l; do
    case "$tc_l" in
      "LUU Y "*) warn "công cụ: ${tc_l#LUU Y }" ;;
      "TRUOT "*) fail "công cụ (ADR-0041): ${tc_l#TRUOT }" ;;
    esac
  done <<< "$tc_out"
  if [[ $tc_rc -eq 0 ]]; then pass "công cụ ghim theo mức chuẩn hoặc còn trong hạn"
  elif [[ $tc_rc -ne 1 ]] || ! grep -q '^TRUOT ' <<< "$tc_out"; then fail "cổng mức chuẩn công cụ lỗi: $(printf '%s' "$tc_out" | tail -2 | tr '\n' ' ')"; fi
  if [[ $IS_CENTRAL == 1 ]]; then
    tm_out="$(python3 "$TC_GATE" --mau "$ROOT/templates" --chuan "$TC_JSON" 2>&1)" && tm_rc=0 || tm_rc=$?
    if [[ $tm_rc -eq 0 ]]; then pass "mẫu trong templates/ ghim theo mức chuẩn"
    else
      while IFS= read -r tc_l; do [[ "$tc_l" == "TRUOT "* ]] && fail "mẫu templates/ (ADR-0041): ${tc_l#TRUOT }"; done <<< "$tm_out"
      grep -q '^TRUOT ' <<< "$tm_out" || fail "cổng công cụ của templates/ lỗi: $(printf '%s' "$tm_out" | tail -2 | tr '\n' ' ')"
    fi
  fi
fi

# 5q. Chuỗi cung ứng CI (SECURITY_BASELINE.md mục 5, phiếu XD-U6WQK): action ghim SHA 40 ký tự (TRƯỢT ngay - vốn là MUST);
#     wrapper Gradle git theo dõi có distributionSha256Sum (LƯU Ý tới hết 16/01/2027, từ 17/01/2027 TRƯỢT). Kiểm SHA có thật
#     và jar chính thức cần mạng: chạy tay `check-action-pins.py --mang`, `check-gradle-wrapper.py --mang`.
echo
echo "5q. Chuỗi cung ứng CI - ghim action, wrapper Gradle (SECURITY_BASELINE.md mục 5)"
CQ_PIN="$STD_DIR/scripts/check-action-pins.py"
CQ_GW="$STD_DIR/scripts/check-gradle-wrapper.py"
if [[ ! -f "$CQ_PIN" || ! -f "$CQ_GW" ]]; then
  warn "thiếu cổng chuỗi cung ứng CI - nâng bộ quy ước lên >= 13.114.0 (./scripts/sync-standards.sh)"
elif ! command -v python3 >/dev/null 2>&1; then
  warn "không có python3 - bỏ qua cổng chuỗi cung ứng CI"
else
  cq_out="$(python3 "$CQ_PIN" --root "$ROOT" 2>&1)" && cq_rc=0 || cq_rc=$?
  while IFS= read -r cq_l; do [[ "$cq_l" == "TRUOT "* ]] && fail "action: ${cq_l#TRUOT }"; done <<< "$cq_out"
  [[ $cq_rc -eq 0 ]] && pass "mọi action ghim SHA 40 ký tự (${cq_out##*DA KIEM })"
  if [[ $cq_rc -ne 0 ]] && { [[ $cq_rc -ne 1 ]] || ! grep -q '^TRUOT ' <<< "$cq_out"; }; then fail "cổng ghim action lỗi: $(printf '%s' "$cq_out" | tail -2 | tr '\n' ' ')"; fi
  gw_out="$(python3 "$CQ_GW" --root "$ROOT" 2>&1)" && gw_rc=0 || gw_rc=$?
  gw_han=20270117
  while IFS= read -r gw_l; do
    [[ "$gw_l" == "TRUOT "* ]] || continue
    if [[ "$(date +%Y%m%d)" -ge $gw_han ]]; then fail "wrapper Gradle: ${gw_l#TRUOT }"
    else warn "wrapper Gradle (TRƯỢT từ 17/01/2027): ${gw_l#TRUOT }"; fi
  done <<< "$gw_out"
  [[ $gw_rc -eq 0 ]] && pass "wrapper Gradle ghim checksum (hoặc repo không có wrapper)"
  if [[ $gw_rc -ne 0 ]] && { [[ $gw_rc -ne 1 ]] || ! grep -q '^TRUOT ' <<< "$gw_out"; }; then fail "cổng wrapper Gradle lỗi: $(printf '%s' "$gw_out" | tail -2 | tr '\n' ' ')"; fi
fi

# 5t. Vị trí repo trên máy: ~/projects/<owner>/<repo> trùng remote, worktree ở ~/worktrees/<owner>/<repo>/ (PROJECTS_LAYOUT.md, ADR-0049).
#     Mức LƯU Ý, chỉ khi repo nằm dưới ~/projects hoặc ~/worktrees; CI, submodule và nơi khác bỏ qua.
vt_goc="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [[ -z "${CI:-}" && -z "$(git rev-parse --show-superproject-working-tree 2>/dev/null)" && ( "$vt_goc" == "$HOME/projects/"* || "$vt_goc" == "$HOME/worktrees/"* ) ]]; then
  vt_rem="$(git remote get-url origin 2>/dev/null || true)"; vt_rem="${vt_rem%.git}"; vt_rem="${vt_rem#*github.com[:/]}"
  if [[ ! "$vt_rem" =~ ^[A-Za-z0-9-]+/[A-Za-z0-9._-]+$ ]]; then
    warn "vị trí repo: thiếu remote GitHub - tạo repo Private rồi đẩy lên (PROJECTS_LAYOUT.md mục 7.1)"
  elif [[ -f "$vt_goc/.git" && "$vt_goc" != "$HOME/worktrees/$vt_rem/"* ]]; then
    warn "vị trí worktree: phải nằm dưới ~/worktrees/$vt_rem/ (PROJECTS_LAYOUT.md mục 3.4)"
  elif [[ -d "$vt_goc/.git" && "$vt_goc" != "$HOME/projects/$vt_rem" ]]; then
    warn "vị trí repo: phải là ~/projects/$vt_rem - dời bằng projects-move.py theo PROJECTS_MIGRATION.md, không mv tay"
  else
    pass "vị trí repo trên máy đúng bố cục <owner>/<repo>"
  fi
fi

# 5c. CODEOWNERS chỉ team org, không tên người (GIT_WORKFLOW.md mục 7, D-19). Mức LƯU Ý.
#     Kiểm tĩnh luôn chạy; kiểm GitHub (`codeowners/errors`) chạy khi có `gh` + token (CI: GH_TOKEN=github.token),
#     không có mạng/token thì bỏ qua - không đổi kết quả cổng.
co_file=""
for f in .github/CODEOWNERS CODEOWNERS docs/CODEOWNERS; do
  [[ -f "$f" ]] && { co_file="$f"; break; }
done
if [[ -n "$co_file" ]]; then
  echo
  echo "5c. CODEOWNERS (GIT_WORKFLOW.md mục 7)"
  co_owners="$(sed -e 's/#.*//' "$co_file" | awk 'NF > 1 { for (i = 2; i <= NF; i++) print $i }' | sort -u)"
  co_people="$(printf '%s\n' "$co_owners" | grep -E '^@[A-Za-z0-9-]+$' | tr '\n' ' ' || true)"
  co_mail="$(printf '%s\n' "$co_owners" | grep -E '^[^@[:space:]]+@[^@[:space:]]+$' | tr '\n' ' ' || true)"
  co_legacy="$(printf '%s\n' "$co_owners" | grep -E '^@tsudev-org/' | tr '\n' ' ' || true)"
  # Tên team chuyển tiếp (TEN1, NAMING_CONVENTION mục 20): `chu-so-huu` vẫn ĐẠT tới khi mọi repo đổi sang `maintainers`.
  co_transit="$(printf '%s\n' "$co_owners" | grep -Ex '@tsumind-org/chu-so-huu' | tr '\n' ' ' || true)"
  [[ -n "$co_people$co_mail" ]] && warn "$co_file dùng tên người/email: ${co_people}${co_mail}- đổi sang team org (@tsumind-org/maintainers)"
  [[ -n "$co_legacy" ]] && warn "$co_file trỏ team của org cũ: ${co_legacy}- đổi sang @tsumind-org/maintainers"
  if [[ -z "$co_people$co_mail$co_legacy" ]]; then
    if [[ -n "$co_transit" ]]; then
      pass "$co_file chỉ dùng team org (tên chuyển tiếp ${co_transit}- đổi sang @tsumind-org/maintainers theo phiếu TEN1)"
    else
      pass "$co_file chỉ dùng team org"
    fi
  fi
  co_slug="$(git remote get-url origin 2>/dev/null | sed -nE 's#^(https://|ssh://)?(git@)?github\.com[:/]([^/]+/[^/]+)$#\3#p' | sed 's/\.git$//')"
  if [[ -n "$co_slug" ]] && command -v gh >/dev/null 2>&1; then
    co_ref="${GITHUB_HEAD_REF:-$(git rev-parse --abbrev-ref HEAD 2>/dev/null || true)}"
    [[ "$co_ref" == "HEAD" ]] && co_ref=""
    # Nhánh chưa đẩy lên GitHub (404) thì kiểm nhánh mặc định. gh in thân lỗi ra stdout nên không gộp bằng ||.
    co_n="$(gh api "repos/$co_slug/codeowners/errors${co_ref:+?ref=$co_ref}" -q '.errors | length' 2>/dev/null)" || co_n=""
    [[ "$co_n" =~ ^[0-9]+$ ]] || { co_n="$(gh api "repos/$co_slug/codeowners/errors" -q '.errors | length' 2>/dev/null)" || co_n=""; }
    if [[ "$co_n" =~ ^[0-9]+$ ]]; then
      if [[ "$co_n" == 0 ]]; then
        pass "GitHub không báo lỗi CODEOWNERS ($co_slug)"
      else
        warn "GitHub báo $co_n lỗi CODEOWNERS ($co_slug) - xem: gh api repos/$co_slug/codeowners/errors"
      fi
    else
      printf '  BỎ QUA %s\n' "kiểm codeowners/errors trên GitHub (không có token/mạng)"
    fi
  fi
fi

# 5d. Cổng "Bảo vệ bản quyền" khớp bản chuẩn (ADR-0001, templates/ban-quyen/). Chỉ repo con đã có cổng. Mức LƯU Ý:
#     nâng cổng là PR riêng chủ dự án duyệt (cổng tự bảo vệ) - không tự chép đè ở đây.
BQ_STD="$STD_DIR/templates/ban-quyen"
if [[ $IS_CENTRAL == 0 && -f scripts/bao-ve-ban-quyen.mjs && -f "$BQ_STD/bao-ve-ban-quyen.mjs" ]]; then
  echo
  echo "5d. Cổng bảo vệ bản quyền (templates/ban-quyen, ADR-0001)"
  bq_lech=""; bq_ghim=""
  # Chuẩn hoá dòng `uses: <owner>/<action>@<ref> # <phiên bản>` thành `@GHIM` trước khi so (LO-0022): Dependabot repo con nâng
  # SHA action (chỉ SHA đủ 40 hex; @main/@v7 vẫn lệch) không bị báo lệch; tên action vẫn so nguyên văn, mọi dòng khác vẫn phải khớp từng ký tự.
  # Dòng `node-version:` ghim đủ X.Y.Z cũng chuẩn hoá (LO-0064): bản nào được dùng do cổng 5p quyết, nên nâng Node không phải
  # đồng bộ mẫu cùng lúc. Ghim trôi ('22', lts) vẫn báo lệch.
  bq_chuan() { sed -E -e "s#^([[:space:]]*node-version:[[:space:]]*)('?)[0-9]+\.[0-9]+\.[0-9]+\2[[:space:]]*\$#\1GHIM#" -e 's#^([[:space:]]*-?[[:space:]]*uses:[[:space:]]*[A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+)@[0-9a-f]{40}([[:space:]]+\#.*)?$#\1@GHIM#' "$1"; }
  for pair in "bao-ve-ban-quyen.mjs:scripts/bao-ve-ban-quyen.mjs" "bao-ve-ban-quyen.test.mjs:scripts/bao-ve-ban-quyen.test.mjs" \
              "bao-ve-ban-quyen.yml:.github/workflows/bao-ve-ban-quyen.yml" "bao-ve-ban-quyen-tu-kiem.yml:.github/workflows/bao-ve-ban-quyen-tu-kiem.yml"; do
    src="$BQ_STD/${pair%%:*}"; dst="${pair#*:}"
    [[ -f "$src" ]] || continue
    cmp -s "$src" "$dst" 2>/dev/null && continue
    if [[ "$src" == *.yml && -f "$dst" ]] && cmp -s <(bq_chuan "$src") <(bq_chuan "$dst"); then
      bq_ghim+="$dst "
    else
      bq_lech+="$dst "
    fi
  done
  if [[ -n "$bq_ghim" ]]; then printf '  GHI CHÚ %s\n' "cổng bản quyền chỉ khác ghim action hoặc bản Node: ${bq_ghim}- chấp nhận; đối chiếu SHA với thẻ khi rà PR, bản Node do 5p kiểm"; fi
  if [[ -n "$bq_lech" ]]; then
    warn "cổng bản quyền lệch bản chuẩn: ${bq_lech}- nâng theo $BQ_STD/README.md (PR riêng, chủ dự án duyệt)"
  else
    pass "cổng bản quyền khớp bản chuẩn"
  fi
  if [[ -f config/ban-quyen.json ]] && ! grep -q '"doi_ten_duoc_phep"' config/ban-quyen.json; then
    warn "config/ban-quyen.json chưa có doi_ten_duoc_phep - mọi PR đổi tên máy móc vẫn phải duyệt tay"
  fi
fi

# ------------------------------------------------------------------
if [[ $IS_CENTRAL == 1 ]]; then
  echo
  echo "6. Design token (chỉ ở repo trung tâm)"
  if command -v node >/dev/null 2>&1; then
    if node scripts/build-tokens.mjs --check >/dev/null 2>&1; then
      pass "tokens.css khớp design-tokens.json"
    else
      fail "tokens.css lệch design-tokens.json - chạy: node scripts/build-tokens.mjs"
    fi
    if node scripts/check-contrast.mjs >/dev/null 2>&1; then
      pass "mọi cặp màu đạt ngưỡng WCAG"
    else
      fail "có cặp màu trượt WCAG - chạy: node scripts/check-contrast.mjs"
    fi
    if [[ -f scripts/check-products.mjs ]]; then
      if node scripts/check-products.mjs >/dev/null 2>&1; then
        pass "lớp bản sắc sản phẩm: WCAG, đúng danh mục, khớp bản sinh"
      else
        fail "lớp bản sắc sản phẩm lỗi - chạy: node scripts/check-products.mjs"
      fi
    fi
  else
    warn "thiếu node - bỏ qua kiểm tra token"
  fi

  echo
  echo "6b. Bản mẫu .gitignore không được chặn file bắt buộc"
  # Chính bản mẫu của bộ quy ước từng mắc lỗi này: dotnet.gitignore có dòng
  # [Ll]ogs/ chặn đúng thư mục điều phối phiên mà AGENT_PROTOCOL.md bắt buộc
  # phải commit. Đây là cổng canh để không tái diễn.
  tpl_bad=0
  TMPT="$(mktemp -d)"
  for tpl in templates/gitignore/*.gitignore; do
    name="$(basename "$tpl")"
    [[ "$name" == "base.gitignore" ]] && continue
    rm -rf "${TMPT:?}/t"; mkdir -p "$TMPT/t/logs" "$TMPT/t/.standards/templates/logs"
    ( cd "$TMPT/t" && git init -q . ) || continue
    cat templates/gitignore/base.gitignore "$tpl" > "$TMPT/t/.gitignore"
    touch "$TMPT/t/logs/STATE.md" "$TMPT/t/logs/LOCKS.md" \
          "$TMPT/t/.standards/templates/logs/STATE.md"
    blocked="$( cd "$TMPT/t" && for f in logs/STATE.md logs/LOCKS.md .standards/templates/logs/STATE.md; do
        git check-ignore -q "$f" && echo "$f"
      done || true )"
    if [[ -n "$blocked" ]]; then
      fail "$name chặn file bắt buộc: $(printf '%s' "$blocked" | tr '\n' ' ')"
      tpl_bad=$((tpl_bad + 1))
    fi
  done
  rm -rf "$TMPT"
  [[ $tpl_bad == 0 ]] && pass "không bản mẫu nào chặn file bắt buộc"

  echo
  echo "6c. Tham chiếu \"\`TEN.md\` mục X.Y\" / \"ADR-NNNN mục X\" trỏ tới mục có thật (bài học LO3)"
  if ! command -v python3 >/dev/null 2>&1; then
    warn "thiếu python3 - bỏ qua kiểm tham chiếu mục"
  elif ! python3 -I -X utf8 scripts/check-section-refs.py --tu-kiem >/dev/null 2>&1; then
    fail "check-section-refs.py tự kiểm trượt - chạy: python3 -I -X utf8 scripts/check-section-refs.py --tu-kiem"
  elif refs_loi="$(python3 -I -X utf8 scripts/check-section-refs.py . 2>/dev/null)"; then
    pass "mọi tham chiếu mục trỏ tới tiêu đề/ý có thật"
  else
    while IFS= read -r l; do [[ -n "$l" ]] && fail "$l"; done <<<"$refs_loi"
  fi

  echo
  echo "6d. Hook chặn ghi GitHub sai tài khoản (AGENT_PROTOCOL 6.3)"
  if command -v python3 >/dev/null 2>&1; then
    if python3 scripts/agent-hooks/test-ghi-github-guard.py >/dev/null 2>&1; then
      pass "ghi-github-guard.py: mọi ca kiểm thử đạt"
    else
      fail "ghi-github-guard.py trượt kiểm thử - chạy: python3 scripts/agent-hooks/test-ghi-github-guard.py"
    fi
    if [[ -f scripts/agent-hooks/test-dau-vet-ai-guard.py ]]; then
      if python3 -I -X utf8 scripts/agent-hooks/test-dau-vet-ai-guard.py >/dev/null 2>&1; then
        pass "dau-vet-ai-guard.py: chặn dấu vết AI - mọi ca kiểm thử đạt, mẫu khớp cổng CI (AGENT_PROTOCOL 6.1)"
      else
        fail "dau-vet-ai-guard.py trượt kiểm thử - chạy: python3 -I -X utf8 scripts/agent-hooks/test-dau-vet-ai-guard.py"
      fi
    fi
    if [[ -f scripts/agent-hooks/test-quyen-guard.py ]]; then
      if python3 scripts/agent-hooks/test-quyen-guard.py >/dev/null 2>&1; then
        pass "quyen-guard.py: agent không tự sửa quyền - mọi ca kiểm thử đạt (SECURITY_BASELINE 12.9)"
      else
        fail "quyen-guard.py trượt kiểm thử - chạy: python3 scripts/agent-hooks/test-quyen-guard.py"
      fi
    fi
    if [[ -f scripts/test-tsu-phieu.py ]]; then
      if python3 -I -X utf8 scripts/test-tsu-phieu.py >/dev/null 2>&1; then
        pass "tsu-phieu.py: cấp mã phiếu (đồng thời, đối chiếu, cổng 5k, dọn) - mọi ca kiểm thử đạt (ADR-0017)"
      else
        fail "tsu-phieu.py trượt kiểm thử - chạy: python3 -I -X utf8 scripts/test-tsu-phieu.py"
      fi
    fi
    if [[ -f scripts/test-kiem-quyen-claude.py ]]; then
      if python3 -I -X utf8 scripts/test-kiem-quyen-claude.py >/dev/null 2>&1; then
        pass "kiem-quyen-claude.py: khuôn quy tắc quyền, trùng, xung đột deny - mọi ca kiểm thử đạt (SECURITY_BASELINE 12.9 điểm 2a)"
      else
        fail "kiem-quyen-claude.py trượt kiểm thử - chạy: python3 -I -X utf8 scripts/test-kiem-quyen-claude.py"
      fi
      if python3 -I -X utf8 scripts/kiem-quyen-claude.py --tep templates/claude-permissions.json >/dev/null 2>&1; then
        pass "templates/claude-permissions.json: mọi quy tắc đúng khuôn, không trùng, không xung đột"
      else
        fail "templates/claude-permissions.json có quy tắc lỗi - chạy: python3 scripts/kiem-quyen-claude.py --tep templates/claude-permissions.json"
      fi
    fi
    if [[ -f scripts/test-kiem-lien-tuc-khoa.py ]]; then
      if python3 -I -X utf8 scripts/test-kiem-lien-tuc-khoa.py >/dev/null 2>&1; then
        pass "kiem-lien-tuc-khoa.py: Ed25519 (RFC 8032), minisign/Tauri, OpenPGP, khuôn tuyên bố - mọi ca kiểm thử đạt (DISTRIBUTION_TRUST 2.1)"
      else
        fail "kiem-lien-tuc-khoa.py trượt kiểm thử - chạy: python3 -I -X utf8 scripts/test-kiem-lien-tuc-khoa.py"
      fi
      if python3 -I -X utf8 scripts/kiem-lien-tuc-khoa.py --nhap templates/lien-tuc-khoa/ma-san-pham.json >/dev/null 2>&1; [[ $? -eq 3 ]]; then
        pass "templates/lien-tuc-khoa/ma-san-pham.json: mẫu tuyên bố đúng khuôn (bản nháp chưa ký)"
      else
        fail "mẫu tuyên bố liên tục khoá sai khuôn - chạy: python3 scripts/kiem-lien-tuc-khoa.py --nhap templates/lien-tuc-khoa/ma-san-pham.json"
      fi
    fi
    if [[ -f scripts/agent-hooks/test-ap-mau-quyen.py ]]; then
      if python3 -I -X utf8 scripts/agent-hooks/test-ap-mau-quyen.py >/dev/null 2>&1; then
        pass "ap-mau-quyen.py: gộp mẫu có kiểm khuôn, dọn QUA-RONG, --kiem chỉ đọc, idempotent - mọi ca đạt (HD-0002)"
      else
        fail "ap-mau-quyen.py trượt kiểm thử - chạy: python3 -I -X utf8 scripts/agent-hooks/test-ap-mau-quyen.py"
      fi
    fi
    if [[ -f scripts/agent-hooks/test-duyet-pr.py ]]; then
      if python3 scripts/agent-hooks/test-duyet-pr.py >/dev/null 2>&1; then
        pass "duyet-pr.py: rào chắn tự Approve (ADR-0015) - mọi ca kiểm thử đạt"
      else
        fail "duyet-pr.py trượt kiểm thử - chạy: python3 scripts/agent-hooks/test-duyet-pr.py"
      fi
    fi
    if [[ -f scripts/agent-hooks/test-duyet-moi-truong.py ]]; then
      if python3 scripts/agent-hooks/test-duyet-moi-truong.py >/dev/null 2>&1; then
        pass "duyet-moi-truong.py: rào chắn tự duyệt Environment (ADR-0022) - mọi ca kiểm thử đạt"
      else
        fail "duyet-moi-truong.py trượt kiểm thử - chạy: python3 scripts/agent-hooks/test-duyet-moi-truong.py"
      fi
    fi
  else
    warn "thiếu python3 - bỏ qua kiểm thử hook"
  fi

  if [[ -f scripts/sao-luu/test-sao-luu-github.sh ]]; then
    if bash scripts/sao-luu/test-sao-luu-github.sh >/dev/null 2>&1; then
      pass "sao-luu-github.sh: mirror lớp 1 không prune, giữ commit bị đè, lỗi một repo không dừng lượt, không thông tin xác thực trong config - mọi ca đạt (ADR-0034 3.5)"
    else
      fail "sao-luu-github.sh trượt kiểm thử - chạy: bash scripts/sao-luu/test-sao-luu-github.sh"
    fi
  fi

  echo
  echo "6e. Phân tích tĩnh script shell, 0 cảnh báo (shellcheck -S warning; OpenSSF Best Practices 'warnings', ADR-0012)"
  if command -v shellcheck >/dev/null 2>&1; then
    mapfile -t sh_files < <(git ls-files '*.sh' 2>/dev/null)
    if (( ${#sh_files[@]} == 0 )); then
      pass "không có script shell"
    elif sc_out="$(shellcheck -S warning -f gcc "${sh_files[@]}" 2>&1)"; then
      pass "shellcheck: ${#sh_files[@]} script, 0 cảnh báo"
    else
      printf '%s\n' "$sc_out" | head -20 >&2
      fail "shellcheck báo $(printf '%s\n' "$sc_out" | grep -c ': \(warning\|error\):') cảnh báo/lỗi - sửa trước khi gộp"
    fi
  else
    warn "thiếu shellcheck - bỏ qua (CI ubuntu-latest có sẵn)"
  fi

  echo
  echo "7. MANIFEST.sha256"
  SHA_CMD="sha256sum"
  command -v sha256sum >/dev/null 2>&1 || SHA_CMD="shasum -a 256"
  if [[ ! -f MANIFEST.sha256 ]]; then
    fail "thiếu MANIFEST.sha256 - chạy: ./scripts/make-manifest.sh"
  elif $SHA_CMD --check MANIFEST.sha256 >/dev/null 2>&1; then
    pass "MANIFEST.sha256 khớp toàn bộ file quy ước"
  else
    fail "MANIFEST.sha256 lệch - chạy: ./scripts/make-manifest.sh"
  fi
fi

# ------------------------------------------------------------------
echo
echo "----------------------------------------------------------"
if [[ $FAIL -gt 0 ]]; then
  echo "KẾT QUẢ: $FAIL vi phạm, $WARN lưu ý. Không đạt cổng kiểm." >&2
  exit 1
fi
echo "KẾT QUẢ: đạt cổng kiểm ($WARN lưu ý)."
exit 0
