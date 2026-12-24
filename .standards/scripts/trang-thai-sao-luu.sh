#!/usr/bin/env bash
# Trạng thái sao lưu máy agent sang laptop LM (DISK_AND_WSL_SAFETY.md mục 7, HD-0238). CHỈ ĐỌC, không in bí mật.
#
#   trang-thai-sao-luu.sh           In trạng thái đầy đủ và hướng dẫn nếu cần chủ dự án làm gì.
#   trang-thai-sao-luu.sh --ngan    In MỘT dòng (phiên điều phối, từ 21 giờ mỗi ngày).
#
# Mã thoát: 0 = ĐẠT gần đây, hoặc máy không thuộc diện sao lưu sang LM | 1 = CẦN XEM (quá 26 giờ) | 2 = KHẨN (quá 72 giờ, hoặc chưa từng đạt).
# Đọc: <thư mục trạng thái>/dat-cuoi (epoch lần ĐẠT gần nhất), so-truot (số lượt trượt liên tiếp).
# Máy không nối với LM: chủ dự án ghi MỘT dòng `<tên máy>: <lý do, từ 15 ký tự>` vào <thư mục trạng thái>/khong-ap-dung. Dấu bị BỎ QUA khi máy có
# bất kỳ dấu vết sao lưu nào (tệp dat-cuoi, nong-cuoi, snapshot-moi-nhat, so-truot, kể cả rỗng hay hỏng), hoặc khi tên máy không khớp
# (thư mục này được khôi phục sang máy khác, MACHINE_REBUILD.md mục 6). Nhờ vậy dấu không tắt được cảnh báo của máy đang sao lưu thật.
# Địa chỉ LM: TSU_SAOLUU_LM_IP, không có thì lấy HostName của `Host tsumind-lm` trong ~/.ssh/config. Repo công khai nên không ghi cứng địa chỉ.
# Biến thử nghiệm: TSU_SAOLUU_DIR, TSU_SAOLUU_BAY (epoch "bây giờ"), TSU_SAOLUU_LM_IP, TSU_SAOLUU_KHONG_PING=1, TSU_SAOLUU_MAY (tên máy).
set -u
DIR="${TSU_SAOLUU_DIR:-$HOME/tsumind-lien-may/trang-thai-hang-ngay}"
LM_IP="${TSU_SAOLUU_LM_IP:-}"
if [ -z "$LM_IP" ]; then
  LM_IP=$(ssh -G tsumind-lm 2>/dev/null </dev/null | awk '$1 == "hostname" { print $2; exit }')
  [ "$LM_IP" = tsumind-lm ] && LM_IP=""   # ssh trả lại chính alias = chưa khai trong ~/.ssh/config
fi
BAY="${TSU_SAOLUU_BAY:-$(date +%s)}"
CANH_BAO_GIO=26; KHAN_GIO=72
NGAN=0; [ "${1:-}" = "--ngan" ] && NGAN=1

doc_so() { local v; v=$(cat "$1" 2>/dev/null | tr -dc '0-9'); echo "${v:-0}"; }
gio_truoc() { echo $(( (BAY - $1) / 3600 )); }
ngay_gio() { date -d "@$1" '+%H:%M %d/%m/%Y' 2>/dev/null || echo "?"; }

dat=$(doc_so "$DIR/dat-cuoi"); truot=$(doc_so "$DIR/so-truot")

DAU="$DIR/khong-ap-dung"; ghi_dau=""
if [ -f "$DAU" ]; then
  dong=$(head -n 1 -- "$DAU" 2>/dev/null | tr -d '[:cntrl:]' | cut -c1-200)
  may="${TSU_SAOLUU_MAY:-$(hostname 2>/dev/null)}"; ten="${dong%%:*}"; ly_do="${dong#*:}"; ly_do="${ly_do# }"
  chu=$(tr -cd '[:alnum:]' <<<"$ly_do")
  if [ -e "$DIR/dat-cuoi" ] || [ -e "$DIR/nong-cuoi" ] || [ -e "$DIR/snapshot-moi-nhat" ] || [ -e "$DIR/so-truot" ]; then
    ghi_dau="bỏ qua dấu khong-ap-dung vì máy này từng sao lưu sang LM"
  elif [ "$ten" = "$dong" ] || [ -z "$may" ] || [ "${ten,,}" != "${may,,}" ]; then ghi_dau="dấu khong-ap-dung không ghi đúng tên máy này nên không có hiệu lực"
  elif [ "${#ly_do}" -lt 15 ] || [ "${#chu}" -lt 8 ]; then ghi_dau="dấu khong-ap-dung chưa ghi rõ lý do nên không có hiệu lực"
  else
    echo "Sao lưu LM: KHÔNG ÁP DỤNG cho máy này - $ly_do. Máy không có bản dự phòng qua LM: đẩy nhánh lên GitHub thường xuyên."
    exit 0
  fi
fi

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

case "$muc" in 0) nhan="ĐẠT";; 1) nhan="CẦN XEM";; *) nhan="KHẨN";; esac

if [ "$NGAN" = 1 ]; then
  echo "Sao lưu LM: $nhan - $tt; LM $lm; trượt liên tiếp $truot${ghi_dau:+; $ghi_dau}"
  exit "$muc"
fi

echo "== Sao lưu máy agent sang laptop LM: $nhan"
echo "Lần ĐẠT gần nhất : $tt"
echo "Lượt trượt liên tiếp: $truot"
echo "Laptop LM        : $lm"
[ -n "$ghi_dau" ] && echo "Lưu ý            : $ghi_dau"
if [ "$muc" -ge 1 ]; then
  echo
  echo "CẦN CHỦ DỰ ÁN LÀM (không cần gõ lệnh):"
  echo "  1. Bật laptop LM, cắm sạc, đừng để ngủ."
  echo "  2. Nối cáp LAN giữa hai máy, hoặc để cả hai cùng mạng/Tailscale."
  echo "  3. Giữ LM thức trong khung 21:00-22:00: sao lưu chạy 21:00, trượt thì thử lại tới 21:45."
  echo "  4. Sau 22:00 chạy lại lệnh này; mong đợi dòng \"ĐẠT\"."
  [ "$muc" -ge 2 ] && echo "  KHẨN: mã nguồn chưa đẩy lên GitHub và bí mật cục bộ đang KHÔNG có bản dự phòng. Trước đó hãy git push các nhánh đang làm."
fi
exit "$muc"
