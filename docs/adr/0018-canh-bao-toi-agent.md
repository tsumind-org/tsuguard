# ADR-0018: Cảnh báo phải tới chính agent, theo thời gian thực

- **Trạng thái**: ĐÃ CHẤP NHẬN - chủ dự án yêu cầu 26/12/2026
- **Ngày**: 27/12/2026
- **Liên quan**: ADR-0007 (chính sách cổng), ADR-0003 (IPC), ADR-0008 bộ quy ước (dữ liệu ở thiết bị); PLAN Phase PT1-PT4

## 1. Bối cảnh

Cài bản 26.12.2401 trên máy thật rồi thử bằng token giả cho thấy ba chỗ hở:

1. Mức "cảnh báo" của hook Claude Code chỉ trả `systemMessage`. Trường này hiện cho người dùng, không vào ngữ cảnh mô hình, nên agent
   không biết mình vừa ghi secret.
2. Đầu ra của công cụ (đọc nhầm tệp `.env`, lệnh in token) không được quét.
3. Cảnh báo S4 của daemon chỉ thành toast. Ngoài ra `project_roots = ["~/projects"]` không được mở rộng, daemon theo dõi 0 thư mục.

## 2. Quyết định

1. **Hai đường cho mọi cảnh báo**: `systemMessage` (người dùng) và `hookSpecificOutput.additionalContext` (agent). Chặn vẫn là mã 2 + stderr.
2. **Cổng `claude_output`** (`PostToolUse`, `PostToolUseFailure`): quét đầu ra lệnh, `Read`, `Grep`, `WebFetch`, công cụ MCP. Dữ liệu đã vào
   ngữ cảnh nên không chặn được nữa; chính sách `block` ở cổng này có tác dụng như `warn`. Thông điệp dặn agent không lặp lại giá trị và báo
   người dùng xoay khoá. Mức `low` tắt mặc định để không làm nhiễu.
3. **Kéo cảnh báo S4 về agent** (`agent_feed.rs`): ở `SessionStart`, `UserPromptSubmit`, `PostToolUse*`, hook hỏi daemon qua IPC (hạn 1 giây),
   lọc đúng repo đang làm, quét lại tệp để chắc secret còn đó (khớp theo vân tay), báo một lần mỗi phiên, tối đa 5 mục mỗi lần.
   Tệp không đổi từ lần kiểm trước không bị quét lại; mỗi lần gọi chỉ bắt đầu quét thêm tệp trong 100 ms đầu. `cwd` ngoài mọi repo thì chỉ
   xét repo của tệp vừa đụng tới.
   Bổ sung 29/12/2026: Claude Code gửi kèm diff của tệp mà lệnh Bash vừa sửa (`bashEditDiff`), agent không thấy trường này nên nó không thuộc
   `claude_output`. Hook quét dòng thêm; có phát hiện thì quét lại tệp đó và báo theo cùng luật S4, kể cả khi không có daemon.
4. **Nói rõ khi lớp bảo vệ không chạy**: daemon đã cài mà không trả lời hoặc theo dõi 0 thư mục ⇒ báo ở `SessionStart`.
5. **`install --claude` nâng cấp** hook của bản cũ lên đủ sự kiện; mốc sao lưu vẫn là tệp trước lần cài đầu, nên gỡ vẫn trả đúng từng byte.

## 3. Phương án không chọn

- `updatedToolOutput` (thay đầu ra trước khi agent thấy): phải đúng hình dạng đầu ra của từng công cụ, sai thì hỏng công cụ. Xem lại ở Phase PT4.
- Daemon tự đánh thức agent (`asyncRewake`): cần tiến trình nền cho mỗi phiên và ngắt việc đang làm. Kéo ở lần gọi công cụ kế tiếp là đủ sớm.

## 4. Hệ quả

- Thêm một tiến trình ngắn sau mỗi lần gọi công cụ trong phạm vi: đo 27/12/2026 trên bản release, trung vị 51 ms (đầu ra 150 byte lẫn
  1 MB); `PreToolUse` 18 ms; `SessionStart` 102 ms. Khi dồn 300 cảnh báo cũ đã gỡ, các lần gọi đầu mất 150-200 ms (máy tải nặng: tối đa 418 ms) cho tới khi kiểm hết.
- Thông điệp vẫn không có giá trị hay bản che: `body` của cảnh báo S4 có bản che nên không được chuyển tiếp. Đường dẫn chứa secret bị ẩn; đường dẫn khác được
  thoát ký tự vô hình/đổi chiều, đặt trong ngoặc kép và ghi rõ là dữ liệu (tên tệp do người khác đặt có thể mang chỉ dẫn).
- Tệp không đọc được hoặc chưa hỏi được git thì chưa coi là đã kiểm; lần gọi sau kiểm lại, xếp sau các tệp khác. Tệp vượt giới hạn kích thước quét không được báo.
- Chỉ đổi `.gitignore` mà không đổi tệp thì cảnh báo tới ở phiên hoặc lần nén ngữ cảnh kế tiếp.
- `$TSUGUARD_HOME/agent-feed/` giữ mã băm đánh dấu cảnh báo đã báo và tệp đã kiểm, tên tệp là băm mã phiên, tự xoá sau 7 ngày.
- Bổ sung 29/12/2026: hook không gọi git khi gốc repo không có tệp cấu hình của Tsu Guard. Có tệp đó và đang ở thư mục con thì git phải xác nhận
  chủ repo trước khi tệp được đọc.
- Chưa phủ: daemon S4 chạy gốc trên Windows (Phase PT2); agent khác Claude Code (Phase PT4).
