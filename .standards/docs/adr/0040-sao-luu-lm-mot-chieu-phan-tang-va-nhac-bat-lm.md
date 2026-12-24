# ADR-0040: Sao lưu máy agent sang laptop LM - một chiều bất biến, phân tầng, luôn nhắc khi LM vắng

- **Trạng thái**: CHẤP THUẬN (chủ dự án ủy quyền tự chọn phương án, 18/12/2026); **sửa 23/12/2026**: mục 2.6 thay tầng nóng ở mục 2.2 và cách nhắc ở mục 2.4
- **Nguồn**: phiếu HD-0238; số đo 07-18/12/2026
- **Liên quan**: ADR-0034 mục 3.5 (3-2-1), ADR-0025 (khung bảo trì), `docs/DISK_AND_WSL_SAFETY.md` mục 7

## 1. Bối cảnh (số đo)

- Lượt hằng ngày dùng restic gia tăng: 07/12 quét 231.821 tệp (7,7 GiB) trong 43 giây, chỉ thêm 195 MiB sau nén. Việc "không ghi đè phần không đổi" đã đạt.
- Từ 07/12 đến 18/12 lượt hằng ngày trượt liên tiếp 355 lần vì laptop LM vắng mặt; chủ dự án không biết trong 11 ngày dù hệ thống có gửi phiếu.
- 18/12: một khoá mồ côi (từ lượt bị ngắt 07/12) làm trượt `restic check` của cả lượt hằng ngày lẫn khung bảo trì dù dữ liệu không hỏng.
- Kho trên LM chưa có hạn mức dung lượng (PC-042 điểm 2).
- GitHub không thay được sao lưu: nhánh chưa đẩy, stash, bí mật, `.env`, keystore, cơ sở dữ liệu cục bộ, bản xuất distro (điều kiện D2.3/D2.4 để thu nhỏ VHDX).

## 2. Quyết định

1. **Một chiều, bất biến, mã hoá.** Chỉ dùng sao lưu một chiều có lịch sử (restic, kho append-only trên LM). `MUST NOT` dùng đồng bộ hai chiều (Syncthing, Unison, rsync
   mirror hai chiều) cho mã nguồn, bí mật hay dữ liệu: nó lan truyền xoá nhầm và tệp hỏng, sinh xung đột, không có lịch sử.
2. **Ba tầng.**
   - Nóng, mỗi 2 giờ khi LM thấy được: `~/agent-kb`, `~/.config/tsumind`, `~/.local/share/tsumind`, `logs/handover` và `logs/STATE.md` của mọi repo. Mất tối đa 2 giờ.
   - Ấm, mỗi ngày (như hiện tại): thư mục chủ trừ bản build (`loai-tru.txt`). Mất tối đa 24 giờ.
   - Lạnh, khi nén VHDX hoặc mỗi quý: `wsl --export` đầy đủ qua khung bảo trì, giữ 2 bản mới nhất.
3. **Độ bền.** (a) Trước mỗi lượt chạy `restic unlock` (không `--remove-all`: chỉ xoá khoá đã chết). (b) `check` xoay vòng mỗi ngày (đã có), đọc toàn bộ mỗi tháng một lần.
   (c) Diễn tập khôi phục mỗi quý (`dien-tap-khoi-phuc.sh`). (d) Phiên LM đặt hạn mức kho (`rest-server --max-size`) và giữ chính sách xoá tại chỗ trên LM
   (`keep-hourly 48` cho thẻ `nong`, `keep-daily 14`, `weekly 8`, `monthly 12`, `wsl-export` 2 bản).
4. **Luôn nhắc khi LM vắng.** `scripts/trang-thai-sao-luu.sh` (chỉ đọc) đo tuổi lần ĐẠT gần nhất: quá 26 giờ là CẦN XEM, quá 72 giờ hoặc chưa từng đạt là KHẨN. Mọi agent chạy nó đầu
   phiên và báo chủ dự án kèm hướng dẫn (AGENT_PROTOCOL mục 7.4). Hook đầu phiên là việc 👤 của chủ dự án (agent không sửa thư mục hook của máy).
5. **Bảo mật không đổi.** Kho mã hoá bằng khoá nằm trong kho bí mật (`tsu-kv`); script trạng thái không in và không đọc bí mật; đường tới LM chỉ cáp LAN riêng hoặc Tailscale với khoá host
   ghim; phiếu và thông báo không chứa giá trị bí mật; không thêm nơi lưu bản rõ; khoá SSH và mật khẩu kho vẫn do chủ dự án quản (`tsu-kv dat-khoa`).

6. **Một lượt mỗi ngày, khung 21 giờ** (chủ dự án chốt 23/12/2026). Bỏ tầng nóng 2 giờ. Tầng ấm chạy 21:00, trượt thì thử lại 21:15, 21:30, 21:45; không chạy bù ngoài khung.
   Phạm vi thêm thư mục tải về của Windows, loại thêm `bin/Debug`, `bin/Release`, `.turbo` (LM-100): lượng quét giảm từ 9,8 GiB xuống 2,9 GiB. Nhắc tối đa một lần mỗi ngày:
   máy hiện thông báo khi hết khung vẫn trượt, và chỉ phiên điều phối `tsumind-standards` nói với chủ dự án.
   Đánh đổi: phần không nằm trong git có thể mất tối đa 24 giờ, 48 giờ nếu một khung bị bỏ (máy tắt hoặc LM vắng). Mã nguồn vẫn theo nhịp đẩy 30 phút (ADR-0042 mục 2.2).

## 3. Hệ quả

- Mất dữ liệu tối đa 24 giờ với phần chỉ có trên máy (tầng nóng 2 giờ đã bỏ 23/12/2026); mã nguồn dựa vào đẩy nhánh 30 phút.
- Cần phiên LM đặt hạn mức và chính sách giữ (phiếu PC gửi LM). Cần chủ dự án gắn hook nhắc (một dòng).
- Không đổi công cụ: giữ restic, chỉ thêm tầng, tự gỡ khoá và hiển thị trạng thái.
