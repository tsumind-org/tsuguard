#!/usr/bin/env python3
"""Phụ trợ đo mạng cho `scripts/do-mang.sh` (Phase PE, ADR-0008 bộ quy ước). Chỉ thư viện chuẩn. `proxy` chỉ nghe
127.0.0.1; `bay` nghe mọi địa chỉ nhưng CHỈ chạy trong namespace mạng riêng chỉ có `lo` (tự kiểm, xem `chi_co_lo`).

  bay  CỔNG_TỆP NHẬT_KÝ        Bẫy trong namespace mạng riêng: UDP 53 (ghi tên được hỏi, trả REFUSED) + TCP 80/443
                               (ghi đích, đóng). Mọi IP đã được định tuyến về `lo` nên địa chỉ nào cũng rơi vào đây.
  proxy chan|noi CỔNG_TỆP NHẬT_KÝ
                               Proxy HTTP ghi nhật ký mọi yêu cầu (CONNECT máy:cổng / GET URL). `chan` = trả 403 (giả
                               lập chế độ máy bay), `noi` = chỉ nối CONNECT tới máy trong DANH_SÁCH_CHO (E1/E2), còn lại 403.

Nhật ký: mỗi dòng `<loại>\t<đích>` - không ghi nội dung, không ghi header (không có gì của người dùng đi qua đây).
"""

import os
import select
import socket
import sys
import threading

# Phải khớp `tsuguard_core::update::UPDATE_HOSTS` (do-mang.sh đối chiếu lại bằng grep).
DANH_SACH_CHO = os.environ.get("DO_MANG_CHO", "").split()


def ghi(log, loai, dich):
    with open(log, "a", encoding="utf-8") as f:
        f.write(f"{loai}\t{dich}\n")


def ten_dns(goi):
    i, phan = 12, []
    while i < len(goi) and goi[i]:
        n = goi[i]
        phan.append(goi[i + 1 : i + 1 + n].decode("ascii", "replace"))
        i += 1 + n
    return ".".join(phan) or "?"


def chi_co_lo():
    """True khi namespace mạng hiện tại chỉ có giao diện `lo` (như trong `unshare -rn` của do-mang.sh)."""
    # if_nameindex() hỏi đúng namespace hiện tại (/sys/class/net thì không: unshare -rn không gắn lại /sys).
    try:
        return [ten for _, ten in socket.if_nameindex()] == ["lo"]
    except OSError:
        return False


def bay(cong_tep, log):
    # Nghe 0.0.0.0/:: là chủ ý: trong namespace riêng mọi IP định tuyến về `lo`. Ngoài namespace đó sẽ mở cổng
    # 53/80/443 ra mạng thật ⇒ từ chối.
    if not chi_co_lo():
        sys.exit("bay: chỉ chạy trong namespace mạng riêng chỉ có lo (scripts/do-mang.sh linux)")
    socks = []
    for fam, addr in ((socket.AF_INET, "0.0.0.0"), (socket.AF_INET6, "::")):
        u = socket.socket(fam, socket.SOCK_DGRAM)
        if fam == socket.AF_INET6:
            u.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 1)
        u.bind((addr, 53))
        socks.append(u)
        for port in (80, 443):
            t = socket.socket(fam, socket.SOCK_STREAM)
            t.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            if fam == socket.AF_INET6:
                t.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 1)
            t.bind((addr, port))
            t.listen(16)
            socks.append(t)
    open(cong_tep, "w").write("san-sang\n")
    while True:
        r, _, _ = select.select(socks, [], [])
        for s in r:
            if s.type == socket.SOCK_DGRAM:
                goi, nguon = s.recvfrom(4096)
                ghi(log, "dns", ten_dns(goi))
                if len(goi) >= 12:  # REFUSED, giữ id + câu hỏi
                    tra = goi[:2] + bytes([0x81, 0x05]) + goi[4:6] + b"\0\0\0\0\0\0" + goi[12:]
                    s.sendto(tra, nguon)
            else:
                c, _ = s.accept()
                ghi(log, "tcp", "%s:%s" % c.getsockname()[:2])
                c.close()


def chuyen(a, b):
    try:
        while True:
            r, _, _ = select.select([a, b], [], [], 120)
            if not r:
                return
            for s in r:
                d = s.recv(65536)
                if not d:
                    return
                (b if s is a else a).sendall(d)
    except OSError:
        return
    finally:
        a.close()
        b.close()


def phuc_vu(c, che_do, log):
    try:
        dau = b""
        while b"\r\n\r\n" not in dau and len(dau) < 16384:
            d = c.recv(4096)
            if not d:
                return
            dau += d
        dong = dau.split(b"\r\n", 1)[0].decode("latin-1")
        phan = dong.split()
        if len(phan) < 2:
            return
        phuong_thuc, dich = phan[0], phan[1]
        ghi(log, phuong_thuc.lower(), dich)
        may, _, cong = dich.rpartition(":")
        if che_do == "noi" and phuong_thuc == "CONNECT" and cong == "443" and may in DANH_SACH_CHO:
            u = socket.create_connection((may, 443), timeout=30)
            c.sendall(b"HTTP/1.1 200 Connection established\r\n\r\n")
            chuyen(c, u)
            return
        c.sendall(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
    except OSError:
        pass
    finally:
        try:
            c.close()
        except OSError:
            pass


def proxy(che_do, cong_tep, log):
    s = socket.socket()
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind(("127.0.0.1", 0))
    s.listen(64)
    open(cong_tep, "w").write("%d\n" % s.getsockname()[1])
    while True:
        c, _ = s.accept()
        threading.Thread(target=phuc_vu, args=(c, che_do, log), daemon=True).start()


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["bay"] and len(a) == 3:
        bay(a[1], a[2])
    elif a[:1] == ["proxy"] and len(a) == 4 and a[1] in ("chan", "noi"):
        proxy(a[1], a[2], a[3])
    else:
        sys.exit(__doc__)
