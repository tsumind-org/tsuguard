# Mẫu theo dõi bảo mật dự án gốc cho repo fork

Bộ quy ước: [`docs/SECURITY_BASELINE.md`](../../docs/SECURITY_BASELINE.md) mục 5 (phiếu KN-0064). Gốc: tsufiles PR #352.

Áp cho **mọi repo fork/hard fork** còn giữ mã của dự án khác, kể cả repo đã thôi gộp mã gốc và tự vá: lỗi trong mã kế thừa vẫn là lỗi
của mình, và dự án gốc công bố nó công khai.

| Tệp mẫu | Chép tới | Ghi chú |
| --- | --- | --- |
| `advisory-goc.yml` | `.github/workflows/advisory-goc.yml` | Theo lịch >= 1 lần/tuần + `workflow_dispatch`; chỉ `contents: read` + `issues: write` |
| `kiem-advisory-goc.py` | `tools/kiem-advisory-goc.py` | Chỉ thư viện chuẩn; mã thoát 0 / 3 (có mục mới) / 2 (dữ liệu hỏng) |
| `upstream-advisories.example.json` | `docs/upstream-advisories.json` | `goc` = `owner/repo` dự án gốc; `theo_ban: false` nếu gốc không dùng Release |

## Áp vào repo

1. Chép ba tệp; điền `goc`. Ghi **mọi** advisory gốc đã công bố tới nay vào `advisories` sau khi rà từng mã (`xu_ly`: "có sẵn trong nền
   x.y", "chép bản vá PR #n", "tự vá PR #n", "không ảnh hưởng: <lý do>"). Mã chưa rà thì để ngoài danh sách - workflow sẽ mở issue.
2. `ban_goc_da_ra` = bản gốc mới nhất đã đọc CHANGELOG + commit có tính bảo mật. Dự án gốc hay vá lỗi cùng lớp mà không kèm advisory.
3. Gộp xong chạy `workflow_dispatch` ngay (GIT_WORKFLOW.md mục 4.8 điểm 5); thêm workflow vào danh sách giám sát bot theo lịch
   (SECURITY_BASELINE.md mục 12.10).
4. Issue nhãn `bao-mat-goc` mở ⇒ vá trong PR, thêm mã vào danh sách cùng PR, gộp xong đóng issue. Advisory mức cao/nghiêm trọng chạm mã còn
   giữ ⇒ coi như lỗ hổng của chính repo (vá + phát hành bản mới, SECURITY.md của repo).

Thử trên máy (không cần mạng):

```bash
python3 -I tools/kiem-advisory-goc.py --goc
echo '[]' > /tmp/adv.json && python3 -I tools/kiem-advisory-goc.py /tmp/adv.json "$(python3 -I -c 'import json;print(json.load(open("docs/upstream-advisories.json"))["ban_goc_da_ra"])')"
```

Kiểm thử của mẫu: `scripts/test-kiem-advisory-goc.py` (bộ quy ước).
