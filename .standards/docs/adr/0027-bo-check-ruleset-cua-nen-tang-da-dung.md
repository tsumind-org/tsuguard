# ADR-0027: Bỏ check bắt buộc của nền tảng đã dừng khỏi ruleset - không tính là nới

- **Trạng thái**: ĐÃ CHẤP NHẬN (công cụ) - phiên điều phối, phiếu `XD-0023` từ sound-db, bộ quy ước `v13.53.0`. Điều này điều chỉnh cách
  HD-0050 xếp mọi việc bỏ check vào loại "NỚI": việc áp KHÔNG tự động - mỗi lần bỏ check là chủ dự án tự chạy `--ghi` sau khi đọc dòng
  `--kiem`, tức chủ dự án duyệt từng trường hợp (ADR-0018 mục "đảo quyết định đã chốt" được giữ).
- **Ngày**: 07/12/2026
- **Liên quan**: ADR-0009 (thứ tự nền tảng, cổng 5g), ADR-0011 mục 2.1/2.5 (ruleset mẫu, agent không ghi ruleset), ADR-0024 (rào chắn
  "không vượt ruleset + CI xanh"), `scripts/ruleset-mau.py`.

## 1. Bối cảnh

Cổng 5g (`check-standards.sh`) bắt gỡ job `runs-on: macos-*` của nền tảng đã dừng (ADR-0009). Ruleset nhánh `main` của repo con vẫn đòi
check do job đó sinh ra (vd. sound-db `Dựng kiểm iOS + macOS`) ⇒ check không bao giờ báo, mọi PR kẹt. Cổng và ruleset khoá chéo nhau.
HD-0050 coi bỏ check khỏi ruleset là NỚI, và `ruleset-mau.py` chỉ biết đổi tên check.

## 2. Quyết định

1. Bỏ check bắt buộc **không tính là nới** khi đủ cả bốn điều kiện:
   - (a) tên là job DỰNG/ĐÓNG GÓI (danh sách cho phép: build, dựng, đóng gói, bundle, dmg, ipa, xcode, appimage...) của nền tảng đã dừng
     theo ADR-0009 (macOS/iOS/iPadOS/Apple; Linux trừ Lotus Share - mọi tên có Linux ở repo Lotus bị từ chối); không chứa từ khoá bảo mật,
     kiểm thử, quy ước (gitleaks, CodeQL, fuzz, deny, test, quét, ký, egress...); không dạng tên sinh ra (`(matrix)`, `a / b`, `${{ }}`);
   - (b) check do GitHub Actions sinh (`integration_id` 15368 hoặc trống) - check của ứng dụng ngoài không bao giờ bỏ bằng công cụ;
   - (c) ở HEAD của nhánh đích (nhánh mặc định, hoặc nhánh của PR MỞ nhắm vào nhánh mặc định - không nhận nhánh tuỳ ý) tên không còn
     nguyên văn trong `.github/workflows/*` VÀ không có check-run nào cùng tên - "không còn báo", không chỉ "không còn chuỗi";
   - (d) mọi ruleset nhánh của repo vẫn còn ít nhất một check khác; tên có trong ít nhất một ruleset (gõ sai ⇒ lỗi).
   Thiếu một điều kiện ⇒ vẫn là nới ⇒ ADR + chủ dự án duyệt.
2. Công cụ duy nhất: `ruleset-mau.py --bo-check "<tên>" --repo <repo> [--ref <nhánh PR>]`, chạy riêng (không cùng `--doi-check`; `--doi-check`
   cũng không được đổi tên thường sang tên nền tảng dừng). Kiểm nguyên tử: một ruleset bị từ chối ⇒ không ghi ruleset nào. Fail-closed
   (lỗi đọc, workflow > 1 MB không đọc được ⇒ từ chối). Sao lưu ruleset cũ (quyền 600) và ghi dòng kiểm toán
   `~/.local/share/tsumind/ruleset-sao-luu/kiem-toan.tsv` (thời điểm, người chạy, repo, id, ref, SHA đã kiểm, tên bỏ, thay đổi, tệp sao lưu).
3. Agent chạy `--kiem` (chỉ đọc); **chủ dự án chạy `--ghi`** (hook `quyen-guard.py` vẫn chặn agent ghi ruleset, ADR-0011 2.5 điểm 4).
4. Repo con gỡ job nền tảng dừng ⇒ trong cùng PR mở phiếu `XD` về bộ quy ước kèm dòng lệnh `--ghi` đã `--kiem` đạt; khi nền tảng mở lại
   (Phase `⏰`) thì thêm check lại qua ruleset mẫu.

## 3. Hệ quả

- PR đồng bộ cổng 5g không còn kẹt vì check ma; bảo vệ thật (review, check bảo mật, chặn force-push) không đổi.
- Đảo lại được: bản ruleset cũ `ruleset-sao-luu/<repo>-<id>-<thời điểm>.json` (đúng id ruleset); lọc còn các khoá `name, target,
  enforcement, conditions, rules, bypass_actors` rồi `gh api -X PUT repos/<org>/<repo>/rulesets/<id> --input <tệp>`. Lần chạy nguyên tử
  nên không có trạng thái áp một phần cho `--bo-check`; lỗi mạng giữa hai PUT thì khôi phục từng id theo dòng kiểm toán.
