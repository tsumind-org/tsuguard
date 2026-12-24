# ADR-0042: An toàn dữ liệu toàn máy sau sự cố SSD máy chính - giám sát ổ, nhịp đẩy 30 phút, giới hạn tải ghi, khôi phục nguyên máy

- **Trạng thái**: CHẤP THUẬN (chủ dự án ủy quyền tự chọn phương án, 22/12/2026): mục 2.1-2.3 và 2.5-2.10 là MUST; mục 2.4 (phần cứng) là NÊN, việc mua ổ thuộc gói việc chủ dự án (LM-082 mục 4).
- **Nguồn**: phiếu LM-078 (laptop LM, 22/12/2026), LM-082, PC-053..056; số đo chỉ đọc của ổ hỏng 21-22/12/2026
- **Liên quan**: ADR-0034 mục 3.5 (3-2-1), ADR-0040 (sao lưu LM), `docs/DISK_AND_WSL_SAFETY.md`, `SECURITY_BASELINE.md` mục 2 và 9

## 1. Bối cảnh (số đo)

- 21/12/2026: máy chính (Dell E5570) đang chạy 6 phiên agent cục bộ thì tắt đột ngột; khởi động lại thì ổ không còn phân vùng. LM boot máy qua PXE và đọc ổ, không ghi:
  Lexar 512 GB SATA không DRAM, `Percentage Used` **160%**, **30.693 lỗi thiết bị** có `UNC` từ giờ 13.179, hỏng ở giờ 13.952 (khoảng 770 giờ sau). Đã ghi khoảng 97 TB
  (khoảng 7 GB mỗi giờ máy chạy). Cả ổ đọc ra toàn số 0. Dòng `SMART overall: PASSED` vẫn báo đạt.
- Còn lại: GitHub khớp kho gương LM (39 repo). Restic: snapshot cuối 18:36 21/12, trước đó trượt 67 giờ liên tục (LM-077).
- Mất: mọi thay đổi chưa đẩy của 6 phiên và mọi thứ ngoài git sau 18:36. Khôi phục 22/12 (PC-055): 590/597 nhánh cục bộ đã gộp qua PR; 7 nhánh + 8 việc dở
  chỉ còn trong snapshot cũ, được cứu thành `cuu/20261222-*`.
- Chỗ hở của quy ước (LM-078 mục 2): H1 không giám sát sức khoẻ ổ · H2 không có nhịp đẩy việc dở · H3 không giới hạn tải ghi cục bộ · H4 không có đường khôi phục
  nguyên máy · H5 sao lưu trượt chỉ nhắc, không hạn chế · H6 không có sổ tay dựng lại máy, chưa xác nhận khoá nằm ngoài máy.

## 2. Quyết định

1. **Giám sát sức khoẻ ổ hằng ngày (H1).** Mọi máy giữ dữ liệu TsuMIND kiểm SMART mỗi ngày (Windows: `smartctl` hoặc `Get-StorageReliabilityCounter`; Linux:
   `smartd`), ghi vào tệp trạng thái đọc được từ máy khác (máy chính: dòng `SMART` trong `SAOLUU_DELL.md`): mức mòn %, số lỗi thiết bị, sector tái cấp phát, UNC,
   nhiệt độ, tổng ghi. Ngưỡng: mòn **>= 70%** ⇒ phiếu nhắc mua ổ; **>= 90%**, hoặc lỗi thiết bị / UNC / tái cấp phát **tăng dù 1 đơn vị** ⇒ dừng việc nặng, sao lưu
   ngay, phiếu khẩn cho chủ dự án. `MUST NOT` coi `SMART PASSED` là bằng chứng ổ khoẻ.
2. **Việc chưa đẩy không quá 30 phút (H2).** Agent cục bộ commit + đẩy nhánh làm việc ít nhất 30 phút một lần và sau mỗi bước xong; chưa sẵn PR thì đẩy nhánh nháp
   `wip/<chu-de>` (không mở PR, không `main`, không ép). Đóng phiên: `git status`, `git log --branches --not --remotes`, `git stash list` đều trống. Tệp ngoài git
   (`.env`, khoá, dữ liệu thử) phải nằm trong phạm vi sao lưu ADR-0040 và có dòng trong sổ kiểm kê 2.6.
3. **Giới hạn tải ghi cục bộ (H3).** Tối đa **2 phiên agent cục bộ** song song trên máy chính; phần vượt chuyển cloud (ADR-0034, khi mở lại) hoặc xếp hàng.
   Build/test nặng qua `nang` (một lượt cả máy, trần RAM, không swap - LM-079). Mỗi tháng tính ngân sách ghi: (TBW hãng công bố - đã ghi) / tốc độ ghi đo được;
   dưới 6 tháng ⇒ phiếu cho chủ dự án.
4. **Phần cứng tối thiểu cho máy giữ dữ liệu (NÊN, chủ dự án quyết).** SSD có DRAM, TLC, TBW >= 600 TB cho 1 TB; không dùng ổ không DRAM, QLC, không rõ hãng cho máy
   chạy agent. Kiểm pin hằng tháng (`powercfg /batteryreport`) để máy tắt an toàn khi mất điện.
5. **Khôi phục nguyên máy (H4).** Mục tiêu: **RPO 30 phút** với mã nguồn (qua 2.2), **24 giờ** với phần ngoài git (ADR-0040 mục 2.6, sửa 23/12/2026), **RTO <= 4 giờ**. Máy một khe ổ (E5570) dùng
   ổ USB ngoài cho ảnh hệ thống hằng tuần (không tính là "thiết bị khác" của 3-2-1). Diễn tập hằng tháng thêm: khôi phục thử một thư mục ngoài git từ restic.
6. **Sổ kiểm kê dữ liệu toàn máy.** Một tệp liệt kê mọi nơi có dữ liệu (repo, VHDX của WSL, cơ sở dữ liệu cục bộ, `.env`, khoá ký, tài liệu, tải về, cấu hình công cụ
   `~/.claude`, `~/.config/gh`, `~/.ssh`), mỗi dòng ghi mức phân loại (`SECURITY_BASELINE.md` mục 2), tầng sao lưu đang bảo vệ và cách khôi phục. Dòng không thuộc
   tầng nào là lỗi chặn. Agent rà hằng tuần; cập nhật khi thêm dự án. Tệp chỉ ghi đường dẫn và siêu dữ liệu, không giá trị bí mật.
7. **Sao lưu trượt ⇒ hạn chế việc nặng (H5).** Không có snapshot nào trong **26 giờ** (`trang-thai-sao-luu --ngan` mã khác 0): agent không khởi động việc ghi nặng mới
   (build lớn, cài lại phụ thuộc, thêm phiên song song) cho tới khi có lượt ĐẠT. ADR-0040 nâng từ "nhắc" thành "nhắc + hạn chế".
8. **Sổ tay dựng lại máy chính (H6)** - bản chi tiết: [`docs/MACHINE_REBUILD.md`](../MACHINE_REBUILD.md). Thứ tự: Windows (UEFI + GPT) → BitLocker → khoá từ kho ngoài máy → `gh auth` → kênh LM + khôi phục restic → clone từ GitHub
   và đối chiếu kho gương → khôi phục `.env`/khoá ký → kiểm hook, quyền, sao lưu chạy lại. Phải nằm **ngoài máy chính** (chủ dự án xác nhận từng dòng): mật khẩu kho
   restic, khoá khôi phục BitLocker, mã khôi phục 2FA (GitHub, Cloudflare, Google), khoá ký Android/Windows (bản `.age`, ADR-0034 3.5 lớp 3).
9. **Dữ liệu lúc nghỉ.** Bật BitLocker cho ổ máy chính, khoá khôi phục ở tài khoản Microsoft **và** giấy hoặc kho bí mật. Khoá restic và khoá ký `MUST NOT` chỉ có
   trên máy. Ổ hỏng thải bỏ: phá vật lý hoặc xoá an toàn trước khi rời tay; không bán, không bảo hành khi chưa xoá.
10. **Sau sự cố.** Ghi bài học `KN-` (mục 9 `SECURITY_BASELINE.md`) gắn LM-078. Xét lại việc tạm dừng phần cloud của ADR-0034 (18/12): tạm dừng đã dồn 6 phiên về máy
    cục bộ - quyết định mở lại thuộc chủ dự án.

## 3. Đã áp dụng ngay trên máy chính (ổ Lexar tạm, LM-078 mục 4)

- 2.1: tác vụ Windows `TsuMIND kiem SMART o SSD` ghi `C:\TsuMIND\smart.log`, báo động khi lỗi tăng hoặc tái cấp phát > 0; dòng `SMART` vào `SAOLUU_DELL.md` (LM-082 M4).
- 2.3: tối đa 2 phiên cục bộ; không build, không cài SDK/`node_modules` nặng cho tới khi có ổ mới. `nang` chặn swap (`13.114.2`, LM-079).
- 2.2: việc dở của 8 repo đã đẩy lên `cuu/20261222-wip-*` khi khôi phục.

## 4. Hệ quả

- Tốt: phát hiện ổ hỏng dần trước khi mất dữ liệu; mất tối đa 30 phút mã nguồn thay vì cả ngày; dựng lại máy có trình tự và mục tiêu đo được.
- Giá: thêm nhiều commit `wip`; giới hạn 2 phiên làm chậm việc song song; cần ổ USB và (NÊN) ổ mới.
- Đã áp cùng bản `13.115.0`: `SECURITY_BASELINE.md` mục 12.13, `AGENT_PROTOCOL.md` mục 7.4 điểm 5-8, `DISK_AND_WSL_SAFETY.md` mục 7 điểm 9-11.
- Việc còn trong hàng đợi (STATE): `SECURITY_BASELINE.md` đã áp - còn lại: mẫu sổ kiểm kê (2.6), script kiểm SMART dùng chung Windows/Linux (2.1), mẫu sổ tay dựng lại máy (2.8), cổng `trang-thai-sao-luu`
  hạn chế việc nặng (2.7) - mỗi phần một PR.

## 5. Phương án đã loại

- Chỉ dựa vào GitHub: không giữ nhánh chưa đẩy, stash, `.env`, khoá ký, dữ liệu cục bộ.
- Đồng bộ hai chiều sang LM: ADR-0040 mục 2.1 đã loại (lan truyền xoá nhầm, không có lịch sử).
- Tin `SMART PASSED`: lần này vẫn PASSED khi ổ đã có hơn 30.000 lỗi.
