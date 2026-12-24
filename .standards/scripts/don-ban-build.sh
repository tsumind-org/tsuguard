#!/usr/bin/env bash
# Dọn bản build tạo lại được của repo HIỆN TẠI (DISK_AND_WSL_SAFETY.md mục 6, HD-0237).
#
#   don-ban-build.sh --kiem        Chỉ đọc: liệt kê thư mục build, dung lượng, tuổi và lệnh xoá cụ thể.
#   don-ban-build.sh --do-o        Chỉ đọc: đo ổ WSL, ổ C, ext4.vhdx; cảnh báo khi ổ C trống dưới 15%.
#   don-ban-build.sh --ap-dung --yes
#                                  Xoá đúng các thư mục mà --kiem liệt kê, chỉ trong repo hiện tại.
#
# Rào chắn của --ap-dung (mỗi cái đều chặn, không cái nào lách được bằng cờ):
#   1. Chỉ xoá đường dẫn được git coi là BỊ BỎ QUA (git check-ignore) và không có tệp nào git theo dõi bên trong.
#   2. Chỉ xoá tên trong danh sách cố định (target, node_modules, dist, build, .next, .dart_tool, artifacts,
#      bin/obj của dotnet); không bao giờ đụng .env, keystore, logs, migrations, corpus.
#   3. Từ chối khi repo có tiến trình build đang chạy (cargo, rustc, flutter, dart, gradle, node, npm, pnpm, dotnet, msbuild).
#   4. Từ chối nếu thư mục vừa ghi trong 120 phút (có thể đang dùng).
#   5. Không bao giờ chạy `git clean`. Không chạm ngoài thư mục gốc của repo hiện tại.
#   6. Không chạm worktree, submodule hay repo lồng trong repo hiện tại, và thư mục build có chứa repo (LO-0064): git của repo ngoài
#      không biết tệp nào đang được theo dõi ở đó.
#   7. Giữ nguyên cả thư mục nếu bên trong có tệp giống bí mật (.env*, khoá, keystore, chứng thư), hoặc không đọc hết được bên trong.
#      Riêng node_modules không xét điểm này: gói npm thường kèm .env/.pem mẫu, và nội dung do lockfile tạo lại.
set -u

CHE_DO="${1:-}"; XAC_NHAN="${2:-}"
TUOI_TOI_THIEU_PHUT=120

loi() { echo "LỖI: $*" >&2; exit 2; }

doc_dung_luong() { du -sk "$1" 2>/dev/null | cut -f1; }
dep_gb() { awk -v k="$1" 'BEGIN{printf "%.2f", k/1048576}'; }

do_o() {
  echo "== Ổ đĩa (chỉ đọc)"
  df -h / 2>/dev/null | tail -1 | awk '{printf "Ổ WSL (Linux): dùng %s / %s, trống %s\n",$3,$2,$4}'
  if [ -d /mnt/c ]; then
    local tong trong pct
    read -r tong trong < <(df -k /mnt/c | awk 'NR==2{print $2, $4}')
    pct=$(awk -v t="$tong" -v f="$trong" 'BEGIN{printf "%.1f", 100*f/t}')
    printf 'Ổ C: trống %s GB / %s GB (%s%%)\n' "$(dep_gb "$trong")" "$(dep_gb "$tong")" "$pct"
    if awk -v p="$pct" 'BEGIN{exit !(p<15)}'; then
      echo "CẢNH BÁO: ổ C trống dưới 15%. Không bắt đầu build lớn mới (DISK_AND_WSL_SAFETY.md mục 6.4); báo chủ dự án."
    fi
  fi
  # ext4.vhdx: chỉ stat, không mở, không chạm
  local f
  for f in /mnt/c/Users/*/AppData/Local/wsl/*/ext4.vhdx; do
    [ -f "$f" ] && printf 'ext4.vhdx: %s GB (%s)\n' "$(stat -c %s "$f" | awk '{printf "%.1f",$1/1073741824}')" "$(basename "$(dirname "$f")")"
  done
  echo "Ghi nhớ: dọn trong WSL KHÔNG trả dung lượng về ổ C; nén VHDX là việc của chủ dự án (mục 6.6)."
}

# In ra các thư mục ứng viên của repo hiện tại, mỗi dòng: <kích thước KB>\t<tuổi phút>\t<đường dẫn tuyệt đối>
ung_vien() {
  # In đường dẫn thư mục ứng viên; cắt nhánh sau khi in nên không đi vào thư mục lồng nhau.
  find "$1" -maxdepth 6 \( -name .git -prune \) -o \
    \( -type d \( -name node_modules -o -name target -o -name .dart_tool -o -name build -o -name dist \
       -o -name artifacts -o -name .next -o -name bin -o -name obj \) -print0 -prune \) 2>/dev/null
}

# In tệp đầu tiên bên trong $1 khiến thư mục phải được giữ: repo lồng nhau hoặc tệp giống bí mật. Trả 1 nếu không đọc hết được.
vat_can_giu() {
  local ra
  # Repo lồng nhau: xét mọi độ sâu, kể cả trong node_modules. Tệp tên HEAD bắt được cả repo bare (không có .git).
  ra=$(find "$1" \( -name .git -o -type f -name HEAD \) -print 2>/dev/null) || return 1
  if [ -z "$ra" ] && [ "$(basename "$1")" != node_modules ]; then
    ra=$(find "$1" \( -name node_modules -prune \) -o \( \( -type f -o -type l \) \( \
        -iname '.env*' -o -iname '*.env' -o -name '.dev.vars*' -o -iname '*.jks' -o -iname '*.keystore' -o -iname '*.p12' \
        -o -iname '*.pfx' -o -iname '*.p8' -o -iname '*.key' -o -iname '*.pem' -o -iname '*.age' -o -iname '*.gpg' \
        -o -name 'id_rsa*' -o -name 'id_ed25519*' -o -name 'id_ecdsa*' -o -iname 'credentials*.json' \
        -o -name 'key.properties' \) ! -name '*.example' \) -print 2>/dev/null) || return 1
  fi
  printf '%s' "${ra%%$'\n'*}"
}

hop_le() {
  # $1 = thư mục ứng viên, $2 = gốc repo. In lý do từ chối ra stdout và trả 1 nếu KHÔNG hợp lệ (2 = giữ vì an toàn, luôn in ra).
  local d="$1" goc="$2" ten parent cha giu
  ten=$(basename "$d"); parent=$(dirname "$d")
  case "$d" in "$goc"/*) ;; *) echo "ngoài repo"; return 1;; esac
  cha="$parent"
  while [ "$cha" != "$goc" ]; do
    [ -e "$cha/.git" ] && { echo "thuộc worktree/repo khác: ${cha#"$goc"/}"; return 1; }
    cha=$(dirname "$cha")
  done
  case "$ten" in
    bin|obj)
      { compgen -G "$parent/*.csproj" || compgen -G "$parent/*.sln" || compgen -G "$parent/*.fsproj" \
          || compgen -G "$parent/*.vbproj"; } >/dev/null \
        || { echo "bin/obj không thuộc dự án dotnet"; return 1; } ;;
    target)
      [ -f "$parent/Cargo.toml" ] || [ -f "$parent/pom.xml" ] || [ -f "$parent/build.gradle" ] \
        || { echo "target không cạnh Cargo.toml/pom.xml"; return 1; } ;;
    build)
      [ -f "$parent/pubspec.yaml" ] || [ -f "$parent/build.gradle" ] || [ -f "$parent/build.gradle.kts" ] \
        || [ -f "$parent/package.json" ] || [ -f "$parent/CMakeLists.txt" ] \
        || { echo "build không cạnh tệp dự án"; return 1; } ;;
  esac
  git -C "$goc" check-ignore -q "$d" 2>/dev/null || { echo "git không coi là bị bỏ qua (không phải tệp sinh ra)"; return 1; }
  if [ -n "$(git -C "$goc" ls-files -- "$d" 2>/dev/null | head -1)" ]; then echo "có tệp git theo dõi bên trong"; return 1; fi
  giu=$(vat_can_giu "$d") || { echo "không đọc hết được bên trong"; return 2; }
  [ -n "$giu" ] && { echo "bên trong có ${giu#"$goc"/}"; return 2; }
  return 0
}

tuoi_phut() {
  local m now; m=$(find "$1" -type f -printf '%T@\n' 2>/dev/null | sort -n | tail -1)
  now=$(date +%s)
  [ -z "$m" ] && { echo 99999; return; }
  awk -v n="$now" -v m="$m" 'BEGIN{printf "%d",(n-m)/60}'
}

dang_build() {
  # Có tiến trình build nào có thư mục làm việc nằm trong repo không (đọc /proc, không dừng gì).
  local goc="$1" p cwd comm
  for p in /proc/[0-9]*; do
    comm=$(cat "$p/comm" 2>/dev/null) || continue
    case "$comm" in cargo|rustc|flutter|dart|java|gradle|node|npm|pnpm|yarn|dotnet|msbuild|cmake|ninja|make) ;; *) continue;; esac
    cwd=$(readlink "$p/cwd" 2>/dev/null) || continue
    case "$cwd" in "$goc"|"$goc"/*) echo "$comm (pid ${p#/proc/})"; return 0;; esac
  done
  return 1
}

main() {
  case "$CHE_DO" in
    --do-o) do_o; exit 0;;
    --kiem|--ap-dung) ;;
    *) echo "Dùng: $0 --kiem | --do-o | --ap-dung --yes"; exit 2;;
  esac

  local goc; goc=$(git rev-parse --show-toplevel 2>/dev/null) || loi "không ở trong repo git"
  goc=$(cd "$goc" && pwd -P)
  if [ "$CHE_DO" = "--ap-dung" ]; then
    [ "$XAC_NHAN" = "--yes" ] || loi "--ap-dung cần thêm --yes (chạy --kiem trước để xem sẽ xoá gì)"
    if tt=$(dang_build "$goc"); then loi "repo đang có tiến trình build chạy: $tt. Không dọn lúc này."; fi
  fi

  local tong_kb=0 n=0 tong_xoa_kb=0 d kb tuoi ly
  echo "== Repo: $goc ($CHE_DO)"
  while IFS= read -r -d '' d; do
    case "$d" in *$'\n'*) echo "bỏ qua  một thư mục có ký tự xuống dòng trong đường dẫn"; continue;; esac
    [ -d "$d" ] || continue
    ly=$(hop_le "$d" "$goc") || {
      if [ $? -eq 2 ]; then echo "GIỮ (tự xem rồi quyết)  ${d#"$goc"/}  ($ly)"
      elif [ -n "${DON_BAN_BUILD_NOI_LY_DO:-}" ]; then echo "bỏ qua  ${d#"$goc"/}  ($ly)"; fi
      continue
    }
    kb=$(doc_dung_luong "$d"); [ "${kb:-0}" -lt 1024 ] && continue   # dưới 1 MB: bỏ qua
    tuoi=$(tuoi_phut "$d")
    tong_kb=$((tong_kb + kb)); n=$((n + 1))
    printf '%8s GB  %6s phút tuổi  %s\n' "$(dep_gb "$kb")" "$tuoi" "${d#$goc/}"
    if [ "$CHE_DO" = "--kiem" ]; then
      printf '           lệnh xoá: rm -rf -- %q\n' "$d"
    else
      if [ "$tuoi" -lt "$TUOI_TOI_THIEU_PHUT" ]; then echo "           GIỮ: vừa ghi trong $TUOI_TOI_THIEU_PHUT phút"; continue; fi
      rm -rf -- "$d" && tong_xoa_kb=$((tong_xoa_kb + kb)) && echo "           đã xoá"
    fi
  done < <(ung_vien "$goc" | sort -zu)

  echo "== $n thư mục build tạo lại được, tổng $(dep_gb "$tong_kb") GB"
  if [ "$CHE_DO" = "--ap-dung" ]; then
    echo "== Đã giải phóng khoảng $(dep_gb "$tong_xoa_kb") GB trong WSL. Ghi vào STATE: Dọn build: ~$(dep_gb "$tong_xoa_kb") GB"
    echo "   (ổ C chỉ lấy lại khi chủ dự án nén VHDX - mục 6.6)"
  else
    echo "Chạy lại với: $0 --ap-dung --yes   (chỉ xoá đúng các dòng trên, chỉ khi git coi là tệp sinh ra)"
    local tam; tam="$(dirname "$(readlink -f "$0")")/thu-muc-tam.py"
    if [ -f "$tam" ] && command -v python3 >/dev/null; then
      echo "== Thư mục tạm của phiên (mục 6.5, chỉ liệt kê)"
      python3 -I "$tam" --kiem || true
      python3 -I "$tam" --liet-ke || true
    fi
  fi
}

main
