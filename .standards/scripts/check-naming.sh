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
#
# allowlist-legacy.txt (gốc repo): mỗi dòng một biểu thức đầu dòng khớp với "<tệp>:<số dòng>:", ví dụ
#   ^logs/            lịch sử bàn giao giữ nguyên văn
#   ^CHANGELOG.md:    mục phát hành cũ
# Mẫu là **GNU grep BRE** (nhóm/lựa chọn viết `\(lib\|test\)/`, lặp `\+`), KHÔNG phải ERE `(a|b)`.
# Mẫu sai cú pháp BRE (vd. `\(` không đóng) làm cổng thoát 2 (fail-closed) thay vì âm thầm bỏ qua vi phạm; mẫu
# viết kiểu ERE `(a|b)` là BRE hợp lệ nhưng khớp chữ nguyên văn => cổng in cảnh báo (phiếu TM7X).
# Quét cả tệp mới chưa commit (`git grep --untracked`, vẫn tôn trọng .gitignore).
# Bản sao chỉ-đọc `.standards/` không bao giờ bị quét (nó chứa chính các biến thể để định nghĩa quy tắc).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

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
hits=$(git grep --untracked -nIP "$regex" -- . ':!*.lock' ':!package-lock.json' ':!MANIFEST.sha256' \
  ':!docs/NAMING_CONVENTION.md' ':!scripts/check-naming.sh' ':!.standards/' ':!allowlist-legacy.txt') || rc=$?
if (( rc > 1 )); then
  echo "check-naming: git grep lỗi (mã $rc) - không kết luận được, coi là thất bại." >&2
  exit 2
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
    echo "check-naming: cảnh báo - mẫu '$a' có ( | ) + ? không thoát: BRE hiểu là ký tự thường (ERE thì viết \\( \\| \\) \\+)." >&2
  fi
  hits=$(printf '%s\n' "$hits" | grep -v -- "^$a" || true)
done
hits=$(printf '%s\n' "$hits" | sed '/^$/d')

if [[ -z "$hits" ]]; then
  echo "check-naming: OK - không có biến thể tên bị cấm."
  exit 0
fi
n=$(printf '%s\n' "$hits" | wc -l)
head -50 <<<"$hits"
echo "check-naming: $n dòng dùng biến thể tên bị cấm (docs/NAMING_CONVENTION.md mục 4)."
if [[ "${NAMING_STRICT:-0}" == 1 ]]; then exit 1; fi
echo "check-naming: chế độ cảnh báo (NAMING_STRICT=1 để chặn)."
