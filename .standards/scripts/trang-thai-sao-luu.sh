#!/usr/bin/env bash
# Trạng thái sao lưu máy agent sang laptop LM (DISK_AND_WSL_SAFETY.md mục 7, HD-0238). CHỈ ĐỌC, không in bí mật.
#
#   trang-thai-sao-luu.sh           In trạng thái đầy đủ và hướng dẫn nếu cần chủ dự án làm gì.
#   trang-thai-sao-luu.sh --ngan    In MỘT dòng (cho hook đầu phiên hoặc thanh trạng thái).
#
# Mã thoát: 0 = ĐẠT gần đây | 1 = CẦN XEM (quá 26 giờ) | 2 = KHẨN (quá 72 giờ, hoặc chưa từng đạt).
# Đọc: <thư mục trạng thái>/dat-cuoi (epoch lần ĐẠT gần nhất), so-truot (số lượt trượt liên tiếp), nong-cuoi (tầng nóng, nếu có).
# Địa chỉ LM: TSU_SAOLUU_LM_IP, không có thì lấy HostName của `Host tsumind-lm` trong ~/.ssh/config. Repo công khai nên không ghi cứng địa chỉ.
# Biến thử nghiệm: TSU_SAOLUU_DIR, TSU_SAOLUU_BAY (epoch "bây giờ"), TSU_SAOLUU_LM_IP, TSU_SAOLUU_KHONG_PING=1.
set -u
DIR="${TSU_SAOLUU_DIR:-$HOME/tsumind-lien-may/trang-thai-hang-ngay}"
LM_IP="${TSU_SAOLUU_LM_IP:-}"
if [ -z "$LM_IP" ]; then
  LM_IP=$(ssh -G tsumind-lm 2>/dev/null </dev/null | awk '$1 == "hostname" { print $2; exit }')
  [ "$LM_IP" = tsumind-lm ] && LM_IP=""   # ssh trả lại chính alias = chưa khai trong ~/.ssh/config
fi
BAY="${TSU_SAOLUU_BAY:-$(date +%s)}"
CANH_BAO_GIO=26; KHAN_GIO=72; NONG_GIO=6
NGAN=0; [ "${1:-}" = "--ngan" ] && NGAN=1

doc_so() { local v; v=$(cat "$1" 2>/dev/null | tr -dc '0-9'); echo "${v:-0}"; }
gio_truoc() { echo $(( (BAY - $1) / 3600 )); }
ngay_gio() { date -d "@$1" '+%H:%M %d/%m/%Y' 2>/dev/null || echo "?"; }

dat=$(doc_so "$DIR/dat-cuoi"); truot=$(doc_so "$DIR/so-truot"); nong=$(doc_so "$DIR/nong-cuoi")

lm="không đo"
if [ "${TSU_SAOLUU_KHONG_PING:-0}" != 1 ]; then
  if [ -z "$LM_IP" ]; then lm="chưa khai địa chỉ (Host tsumind-lm)"
  elif timeout 3 ping -c1 -W2 -- "$LM_IP" >/dev/null 2>&1; then lm="thấy"; else lm="KHÔNG thấy"; fi
fi

if [ "$dat" -le 0 ]; then
  muc=2; tt="chưa có lượt ĐẠT nào"
else
  g=$(gio_truoc "$dat")
  tt="ĐẠT lần cuối $(ngay_gio "$dat") (cách ${g} giờ)"
  if   [ "$g" -ge "$KHAN_GIO" ];     then muc=2
  elif [ "$g" -ge "$CANH_BAO_GIO" ]; then muc=1
  else muc=0; fi
fi

nong_ghi=""
if [ "$nong" -gt 0 ]; then
  gn=$(gio_truoc "$nong")
  nong_ghi="tầng nóng cách ${gn} giờ"
  [ "$gn" -ge "$NONG_GIO" ] && [ "$muc" -lt 1 ] && muc=1
fi

case "$muc" in 0) nhan="ĐẠT";; 1) nhan="CẦN XEM";; *) nhan="KHẨN";; esac

if [ "$NGAN" = 1 ]; then
  echo "Sao lưu LM: $nhan - $tt; LM $lm; trượt liên tiếp $truot${nong_ghi:+; $nong_ghi}"
  exit "$muc"
fi

echo "== Sao lưu máy agent sang laptop LM: $nhan"
echo "Lần ĐẠT gần nhất : $tt"
[ -n "$nong_ghi" ] && echo "Tầng nóng        : $nong_ghi"
echo "Lượt trượt liên tiếp: $truot"
echo "Laptop LM        : $lm"
if [ "$muc" -ge 1 ]; then
  echo
  echo "CẦN CHỦ DỰ ÁN LÀM (không cần gõ lệnh):"
  echo "  1. Bật laptop LM, cắm sạc, đừng để ngủ."
  echo "  2. Nối cáp LAN giữa hai máy, hoặc để cả hai cùng mạng/Tailscale."
  echo "  3. Chờ tối đa 10 phút: sao lưu tự chạy lại mỗi 5 phút khi thấy LM."
  echo "  4. Hỏi lại agent hoặc chạy lại lệnh này; mong đợi dòng \"ĐẠT\"."
  [ "$muc" -ge 2 ] && echo "  KHẨN: mã nguồn chưa đẩy lên GitHub và bí mật cục bộ đang KHÔNG có bản dự phòng. Trước đó hãy git push các nhánh đang làm."
fi
exit "$muc"
