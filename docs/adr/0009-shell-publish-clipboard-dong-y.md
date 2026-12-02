# ADR-0009: S3 shell, S5 phát hành, S6 clipboard có đồng ý theo phiên bản

- **Trạng thái**: ĐÃ CHẤP NHẬN
- **Ngày**: 02/12/2026
- **Người quyết định**: agent tsuguard (Phase P5) theo `docs/PLAN.md` mục 3 (S6 tắt mặc định, bật qua màn hình đồng ý)
- **Liên quan**: `docs/PLAN.md` Phase P5; ADR-0005, ADR-0007; `PRIVACY.md`; `docs/THREAT_MODEL.md`; phiếu `20261123-SEC1`

## 1. Bối cảnh

P5 thêm ba cảm biến. Mỗi cảm biến đọc một loại dữ liệu nhạy cảm hơn các cảm biến trước:

- **S3** đọc mọi dòng lệnh người dùng gõ.
- **S5** giải nén nội dung sắp phát hành (gói npm, crate, image Docker, tệp đính kèm release). Đây là dữ liệu không tin
  cậy.
- **S6** đọc clipboard, nơi có cả mật khẩu và tin nhắn riêng.

Yêu cầu chung cho cả ba: không lưu bản gốc, không gửi dữ liệu đi, fail-open khi lỗi nội bộ (PLAN mục 2), và không ghi đè
cấu hình người dùng ngoài khối có đánh dấu.

## 2. Quyết định

### 2.1. S3 shell: cảnh báo và giữ dòng lệnh khỏi lịch sử, không chặn lệnh

- `tsuguard shell init bash|zsh|pwsh` in đoạn tích hợp. Lệnh `tsuguard install --shell ...` thêm vào tệp rc một khối
  `# >>> tsuguard shell` / `# <<< tsuguard shell <<<`, có sao lưu + sha256. Gỡ cài đặt khôi phục đúng từng byte.
  **Không cài mặc định**: S3 đọc mọi dòng lệnh nên phải chọn rõ.
- Mỗi shell dùng một điểm móc:
  - **bash**: bẫy `DEBUG` (hoặc `preexec_functions` nếu có bash-preexec). Dòng có secret bị xoá bằng `history -d`.
    Bẫy `DEBUG` có sẵn được nối chuỗi. Bash giấu bẫy có sẵn bên trong `source` và thân hàm, nên bẫy cũ được bắt ở mức
    trên cùng qua đối số của `PROMPT_COMMAND`, ở lần hiện dấu nhắc đầu tiên.
  - **zsh**: `zshaddhistory` trả 1 để giữ dòng khỏi lịch sử.
  - **PowerShell**: `PSReadLine AddToHistoryHandler`, nối chuỗi handler cũ.
- Dòng lệnh truyền qua stdin (tối đa 256 KiB). Hết thời gian (`TSUGUARD_SHELL_TIMEOUT`, 3 giây) thì cho qua.
  `TSUGUARD_SHELL=off` tạm tắt.
- Cổng `shell` mặc định `warn` ở mọi mức. Lý do: chặn lệnh gõ tay làm hỏng thói quen và dễ bị gỡ. Mục tiêu của S3 là
  giữ secret khỏi tệp lịch sử, nơi hay bị sao lưu hoặc đồng bộ.

### 2.2. S5 phát hành: quét đúng thứ sắp ra ngoài, chặn ở mức cao

- Lệnh `npm|pnpm|yarn publish`, `cargo publish`, `docker push`, `gh release upload|create` được bắt theo hai đường:
  - qua S3: đoạn tích hợp shell tạo hàm bọc, hàm này gọi `tsuguard hook publish -- <lệnh>` trước khi chạy lệnh thật;
  - qua S2: `hook claude` phân tích lệnh Bash, kể cả `cd`/`pushd` và tiền tố `sudo`/`env`.
- Nội dung được dựng lại bằng chính công cụ phát hành, không đoán:

  | Công cụ | Cách dựng nội dung |
  | --- | --- |
  | npm | `npm pack --ignore-scripts` (không chạy script) |
  | cargo | `cargo package --list` |
  | Docker | `docker save`: config + history + từng layer. Image lớn hơn `TSUGUARD_PUBLISH_MAX_MB` thì chỉ quét config + history |
  | gh release | tệp đính kèm (giải nén nếu là gói) và ghi chú `-t/-n/-F` |

- Giải nén vào thư mục riêng quyền 700 dưới `$TSUGUARD_HOME/tmp/`, xoá khi xong. Dùng
  `tar --no-same-owner --no-same-permissions`.
- Quét bằng `scan_detached`, bỏ ngữ cảnh git. Nếu không bỏ, thư mục tạm có thể nằm trong vùng đã gitignore và phát hiện
  bị hạ mức sai.
- Cổng `publish` dùng chế độ nghiêm (ADR-0007 mục 5): mức cao/nghiêm trọng thì **chặn**. Lối vượt là `TSUGUARD_ALLOW`,
  có ghi `bypass.jsonl`.
- Lỗi khi dựng nội dung, hoặc vượt `TSUGUARD_PUBLISH_TIMEOUT` (300 giây), thì cho qua kèm cảnh báo (fail-open).

### 2.3. S6 clipboard: tắt mặc định, đồng ý gắn phiên bản văn bản

- Trạng thái đồng ý nằm trong `consent.json` (600): `{clipboard: {granted_at, privacy_version}}`. Không có tệp, hoặc tệp
  hỏng, nghĩa là **chưa đồng ý**.
- `PRIVACY_VERSION` trong mã phải khớp số phiên bản trong `PRIVACY.md`. Đồng ý chỉ có hiệu lực khi
  `granted.privacy_version == PRIVACY_VERSION`. Đổi văn bản thì tăng số, mọi đồng ý cũ tự hết hiệu lực.
- **Chỉ khay bật được.** IPC `set_consent` khi bật phải kèm `privacy_version` của văn bản vừa hiển thị; sai số hoặc thiếu
  thì daemon từ chối. Màn hình đồng ý bắt buộc tick ô "Tôi đã đọc và đồng ý" thì nút bật mới dùng được.
- CLI chỉ xem hoặc rút đồng ý (`tsuguard agent consent [revoke clipboard]`). Lý do: không để script hay agent tự bật
  đồng ý thay người dùng.
- Mọi lần đổi đồng ý, kể cả lần bị từ chối, đều được ghi vào lịch sử HMAC (`action = consent`).
- Vòng đọc:
  - mỗi 2 giây, chỉ đọc chữ, tối đa 1 MiB;
  - nguồn đọc: `wl-paste` (trên WSLg, clipboard Windows được đồng bộ sang), rồi `xclip`; `TSUGUARD_CLIPBOARD_CMD` để
    test;
  - chỉ quét khi SHA-256 nội dung đổi; giữ trong bộ nhớ;
  - mỗi vân tay báo một lần; chỉ báo từ mức trung bình trở lên.
- Không đọc clipboard khi cờ tắt. Rút đồng ý thì có hiệu lực ngay, không cần khởi động lại daemon.
- **Đối chiếu SEC1**: quy trình `tsu-nhan-bi-mat --dua-vao-clipboard` cố ý đặt secret vào clipboard. S6 không chặn và
  không sửa clipboard. Cảnh báo S6 chỉ nhắc "dán xong vào đúng chỗ thì xoá clipboard và mục trong Win+V", nên khớp với
  quy trình đó.

## 3. Phương án đã cân nhắc

| Phương án | Vì sao không chọn |
| --- | --- |
| S3 chặn lệnh có secret | Phiền, người dùng sẽ gỡ. Secret đã nằm trên máy; rủi ro thật là tệp lịch sử |
| S5 quét cả thư mục dự án thay vì nội dung gói | Sai cả hai chiều: báo tệp không được phát hành, bỏ sót tệp sinh lúc build |
| S6 đồng ý qua cờ cấu hình/CLI | Agent hay script tự bật được, không có bằng chứng người dùng đã đọc văn bản |
| S6 đọc lịch sử clipboard Win+V | Xâm phạm quá mức; chỉ cần nội dung hiện tại |

## 4. Hệ quả

**Tích cực:**

- Secret gõ nhầm trong shell không còn nằm lại trong tệp lịch sử.
- Gói phát hành bị chặn trước khi lên registry, đúng với nội dung thật của gói.
- S6 có bằng chứng đồng ý có phiên bản và có kiểm toán.

**Tiêu cực:**

- Hook shell tốn khoảng 50 ms mỗi lệnh (bản release); bash dùng bẫy `DEBUG` có thể xung đột với framework prompt lạ. Có
  `TSUGUARD_SHELL=off` và gỡ một lệnh.
- `docker save` image lớn chậm, nên có ngưỡng MB.
- S6 trên Windows thuần cần nguồn đọc clipboard Win32 (Phase P4b). Hiện chỉ có Linux/WSLg.

## 5. Đường lùi

- Nếu bẫy `DEBUG` gây lỗi trên shell của người dùng: chuyển bash sang yêu cầu bash-preexec.
- Nếu `PRIVACY_VERSION` cần nhiều cảm biến hơn: mở rộng `Consents` theo khoá cảm biến, giữ định dạng tệp tương thích
  (trường mới là tuỳ chọn).
