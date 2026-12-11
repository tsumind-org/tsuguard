#!/usr/bin/env bash
# check-naming.sh - cổng kiểm quy ước đặt tên TsuMIND (docs/NAMING_CONVENTION.md mục 14).
#
# Quét file được git theo dõi, tìm biến thể tên bị cấm (mục 4). Dòng có `TMNC-EXCEPTION`
# được miễn (mục 13).
#
#   ./scripts/check-naming.sh                 cảnh báo, luôn thoát 0 (giai đoạn chuyển dần)
#   NAMING_STRICT=1 ./scripts/check-naming.sh thoát 1 khi còn vi phạm (bật ở CI sau Phase TM7 của repo)
#   NAMING_LEGACY=1 ...                       quét thêm tên thương hiệu CŨ "TsuDEV"/"tsudev.com" trong văn bản
#                                             (dùng ở Phase TM7-TM10; tệp/dòng hợp lệ khai ở allowlist-legacy.txt)
#   NAMING_LEGACY=full ...                    quét MỌI dạng tên cũ, không phân biệt hoa/thường: tsudev, TsuDEV,
#                                             TSUDEV_, tsu_dev, Tsu Dev... (nghiệm thu phiếu TM7 của repo)
#   NAMING_OLD='Filee|LocalSend' ...          quét thêm tên cũ của sản phẩm (mục 21.3), không phân biệt hoa/thường. Chỉ phần quét
#                                             này bỏ qua LICENSE*, NOTICE*, THIRD-PARTY-NOTICES* và dòng có chữ Copyright.
#                                             Mẫu là PCRE bọc `(?i:...)` và khớp CHUỖI CON: tên cũ là tiền tố của từ thường
#                                             bắt nhầm (`Filee` khớp `FileExists`, `MoveFileEx`). Loại bằng lookahead, ví dụ
#                                             `filee(?!x|ntr|rr|dit)`, và đếm từ khớp trước khi bật NAMING_STRICT (phiếu KN-0039).
#   naming-old.txt (gốc repo)                 không đặt NAMING_OLD thì đọc mẫu từ tệp này: mỗi dòng một mẫu PCRE, bỏ dòng trống
#                                             và dòng `#`, ghép bằng `|` - CI và người chạy tay dùng cùng một mẫu. Tệp không bị quét;
#                                             bỏ BOM/CRLF; tệp không còn mẫu nào => thoát 2. `NAMING_OLD=` (rỗng) tắt cả tệp.
#   NAMING_MAX=0 ...                          in HẾT danh sách vi phạm (mặc định in 50 dòng đầu; vượt thì in kèm thống kê
#                                             số dòng theo tệp, phiếu KN-0029). Phải là số nguyên 0-999999999.
#
# allowlist-legacy.txt (gốc repo): mỗi dòng một biểu thức đầu dòng khớp với "<tệp>:<số dòng>:", ví dụ
#   ^logs/            lịch sử bàn giao giữ nguyên văn
#   ^CHANGELOG.md:    mục phát hành cũ
# Mẫu là **GNU grep BRE** (nhóm/lựa chọn viết `\(lib\|test\)/`, lặp `\+`), KHÔNG phải ERE `(a|b)`.
# Mẫu sai cú pháp BRE (vd. `\(` không đóng) làm cổng thoát 2 (fail-closed) thay vì âm thầm bỏ qua vi phạm; mẫu
# viết kiểu ERE `(a|b)` là BRE hợp lệ nhưng khớp chữ nguyên văn => cổng in cảnh báo (phiếu TM7X).
# Quét cả tệp mới chưa commit (`git grep --untracked`, vẫn tôn trọng .gitignore).
# Tệp UTF-16 có BOM (`FF FE`/`FE FF`: .rc, .reg, .ini Windows) bị `git grep -I` coi là nhị phân => chuyển mã sang UTF-8
# (`iconv`) rồi quét cùng mẫu, in dạng `<tệp>:<số dòng>:` để allowlist/TMNC-EXCEPTION áp như tệp thường (phiếu TM7U).
# Chuyển mã lỗi => thoát 2 (fail-closed).
# Bản sao chỉ-đọc `.standards/` không bao giờ bị quét (nó chứa chính các biến thể để định nghĩa quy tắc).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
max=${NAMING_MAX:-50}
if [[ ! "$max" =~ ^[0-9]{1,9}$ ]]; then # tối đa 9 chữ số: số lớn hơn tràn số học bash
  echo "check-naming: NAMING_MAX phải là số nguyên 0-999999999 (nhận '$max')." >&2
  exit 2
fi
max=$((10#$max))

patterns=(
  '\bTsumind\b'
  '\bTsu[ _-]MIND\b'
  '\bTsu[ _-]Mind\b'
  '\bTSU[ _-]MIND\b'
  '\bTsu[ _-]?(CWICO|SWICO|TRAMON|CONTACT)\b'
  '\bTsu (Cwico|Swico|Contact|Tramon|Scan|Link)\b'
  '\bTSU (Cwico|Swico|Contact|Tramon|Scan|Link)\b'
  '\btsuwico\b'
)
case "${NAMING_LEGACY:-0}" in
  1) patterns+=('\bTsuDEV\b' '\btsudev\.com\b') ;;
  full) patterns+=('(?i:tsu[ _-]?dev)') ;;
esac

allow=()
[[ -f allowlist-legacy.txt ]] && mapfile -t allow < <(grep -vE '^\s*(#|$)' allowlist-legacy.txt)

regex=$(IFS='|'; echo "${patterns[*]}")
rc=0
spec=(-- . ':!*.lock' ':!package-lock.json' ':!MANIFEST.sha256' \
  ':!docs/NAMING_CONVENTION.md' ':!scripts/check-naming.sh' ':!.standards/' ':!allowlist-legacy.txt' ':!naming-old.txt')
hits=$(git grep --untracked -nIP "$regex" "${spec[@]}") || rc=$?
if (( rc > 1 )); then
  echo "check-naming: git grep lỗi (mã $rc) - không kết luận được, coi là thất bại." >&2
  exit 2
fi

# Tệp UTF-16 có BOM (phiếu TM7U): git ls-files tôn trọng cùng pathspec + .gitignore như git grep ở trên.
mapfile -d '' utf16 < <(git ls-files -z --cached --others --exclude-standard "${spec[@]}" | sort -zu |
  perl -0ne 'chomp; next if -l $_ || ! -f _; open(my $f, "<:raw", $_) or next; read($f, my $b, 2);
    print "$_\0" if defined $b && ($b eq "\xFF\xFE" || $b eq "\xFE\xFF")')
for f in "${utf16[@]}"; do
  if ! txt=$(iconv -f UTF-16 -t UTF-8 -- "$f" 2>/dev/null); then
    echo "check-naming: không chuyển mã được tệp UTF-16 '$f' - không kết luận được, coi là thất bại." >&2
    exit 2
  fi
  rc=0
  h=$(printf '%s\n' "$txt" | sed 's/\r$//' | grep -nP -- "$regex") || rc=$?
  if (( rc > 1 )); then
    echo "check-naming: grep lỗi (mã $rc) khi quét tệp UTF-16 '$f'." >&2
    exit 2
  fi
  [[ -z "$h" ]] && continue
  while IFS= read -r l; do hits+=$'\n'"$f:$l"; done <<<"$h"
done
nguon_old='NAMING_OLD'
# KN-0041: NAMING_OLD= (rỗng) tắt cả naming-old.txt - CI truyền biến chưa đặt (vd. `vars.X` trống) cũng ra rỗng ⇒ để lại dấu vết.
if [[ -n "${NAMING_OLD+x}" && -z "$NAMING_OLD" && -f naming-old.txt ]]; then
  echo "check-naming: CẢNH BÁO - NAMING_OLD đặt rỗng nên naming-old.txt bị bỏ qua (cổng tên cũ TẮT). Nếu không chủ ý, bỏ đặt biến (unset)." >&2
fi
if [[ -z "${NAMING_OLD+x}" && -f naming-old.txt ]]; then # chỉ khi biến CHƯA đặt; NAMING_OLD= (rỗng) tắt cả tệp
  nguon_old='naming-old.txt'
  # Bỏ BOM UTF-8 và \r (tệp lưu từ Windows): BOM dính vào mẫu dòng đầu làm mẫu không bao giờ khớp = fail-open im lặng.
  NAMING_OLD=$(sed '1s/^\xEF\xBB\xBF//; s/\r$//' naming-old.txt | grep -vE '^\s*(#|$)' \
    | sed 's/^[[:space:]]*//; s/[[:space:]]*$//' | paste -sd'|' || true)
  if [[ -z "$NAMING_OLD" ]]; then
    echo "check-naming: naming-old.txt không có mẫu nào (chỉ dòng trống/#), coi là thất bại - xoá tệp hoặc thêm mẫu." >&2
    exit 2
  fi
  echo "check-naming: đọc mẫu tên cũ từ naming-old.txt."
fi
if [[ -n "${NAMING_OLD:-}" ]]; then
  rc=0
  old=$(git grep --untracked -nIP "(?i:$NAMING_OLD)" "${spec[@]}" ':(exclude,glob)**/LICENSE*' ':(exclude,glob)**/NOTICE*' \
    ':(exclude,glob)**/THIRD-PARTY-NOTICES*') || rc=$?
  if (( rc > 1 )); then
    echo "check-naming: mẫu tên cũ ($nguon_old) sai cú pháp hoặc git grep lỗi (mã $rc), coi là thất bại." >&2
    exit 2
  fi
  hits+=$'\n'$(printf '%s\n' "$old" | grep -vi 'copyright' || true)
fi
hits=$(printf '%s\n' "$hits" | grep -v 'TMNC-EXCEPTION' || true)
for a in "${allow[@]:-}"; do
  [[ -z "$a" ]] && continue
  a=${a#^}
  rc=0; printf 'x\n' | grep -q -- "^$a" || rc=$?
  if (( rc > 1 )); then
    echo "check-naming: mẫu allowlist lỗi cú pháp (GNU grep BRE): $a" >&2
    exit 2
  fi
  if grep -qE '(^|[^\\])[(|)+?]' <<<"$a"; then
    echo "check-naming: cảnh báo - mẫu '$a' có ( | ) + ? không thoát: BRE hiểu là ký tự thường (ERE thì viết \\( \\| \\) \\+;" \
      "cần đúng ký tự | của ô bảng Markdown thì viết . để hết cảnh báo)." >&2
  fi
  hits=$(printf '%s\n' "$hits" | grep -v -- "^$a" || true)
done
hits=$(printf '%s\n' "$hits" | sed '/^$/d')

if [[ -z "$hits" ]]; then
  echo "check-naming: OK - không có biến thể tên bị cấm."
  exit 0
fi
n=$(printf '%s\n' "$hits" | wc -l)
if (( max == 0 || n <= max )); then
  printf '%s\n' "$hits"
else
  head -n "$max" <<<"$hits"
  echo "check-naming: ... còn $((n - max)) dòng không in (NAMING_MAX=0 để in hết). Số dòng theo tệp:"
  printf '%s\n' "$hits" | cut -d: -f1 | sort | uniq -c | sort -rn
fi
echo "check-naming: $n dòng dùng biến thể tên bị cấm (docs/NAMING_CONVENTION.md mục 4)."
if [[ "${NAMING_STRICT:-0}" == 1 ]]; then exit 1; fi
echo "check-naming: chế độ cảnh báo (NAMING_STRICT=1 để chặn)."
