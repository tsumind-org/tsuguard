# ĐỒNG BỘ BỘ QUY ƯỚC - repo con luôn ở trạng thái mới nhất (v3.3.0)

> Quy ước chỉ có giá trị khi mọi repo thực sự đang chạy cùng một bản. Tài liệu
> này mô tả cơ chế bắt buộc để repo con biết mình đang ở bản nào, và biết ngay
> khi mình đã lệch.

## 1. Mô hình

```
                tsumind-standards  (Public, nguồn chân lý)
                        |
                        |  scripts/sync-standards.sh  (không cần token)
                        v
    tsudev/.standards/   tsuswico/.standards/   <repo khác>/.standards/
        (bản sao chỉ-đọc, ĐƯỢC COMMIT vào repo con)
```

**Gói đồng bộ gồm những gì:** `AGENTS.md`, `VERSION`, `SECURITY.md`,
`MANIFEST.sha256`, `docs/`, `tokens/`, `templates/`, và **`scripts/`** với hai
script `check-standards.sh` + `sync-standards.sh`.

Cổng kiểm nằm trong gói **từ `v3.1.0`**. Trước đó nó đứng ngoài, và hậu quả đã
xảy ra thật: bản `v3.0.0` mở cổng kiểm gạch ngang từ 10 lên 47 đuôi file, nhưng
cải tiến đó không tự đến được repo con nào - chúng đồng bộ xong vẫn chạy script
cũ, thấy xanh và tưởng mình đạt chuẩn. Cổng kiểm là **một phần của quy ước**,
không phải file riêng của repo con.

**Một chiều duy nhất.** Sửa quy ước thì sửa ở trung tâm rồi đồng bộ xuống. Không
bao giờ sửa `.standards/` ở repo con - mọi thay đổi ở đó sẽ bị lần đồng bộ sau
ghi đè, và cổng kiểm sẽ báo lệch.

Muốn đổi quy ước: mở đề xuất tại `proposals/` hoặc Issue ở repo trung tâm. Xem
[`../CONTRIBUTING.md`](../CONTRIBUTING.md).

## 2. Vì sao `.standards/` phải được commit

Có ba lý do, cả ba đều là lý do vận hành thật:

1. **Đọc được khi không có mạng.** Lập trình viên và agent AI phải mở được quy
   ước ngay trong repo đang làm việc, không phải đi tìm ở nơi khác.
2. **CI kiểm được mà không gọi ra ngoài.** Cổng kiểm chạy trên bản đã commit,
   nhanh và không phụ thuộc GitHub còn sống hay không.
3. **Truy nguyên được.** Nhìn lịch sử git của repo con là biết ngày nào nó nâng
   lên bản quy ước nào, và code lúc đó tuân bản nào.

## 3. Cài đặt lần đầu cho một repo con

```bash
# 1. Lấy script đồng bộ (một lần duy nhất)
mkdir -p scripts
curl -fsSL https://raw.githubusercontent.com/tsumind-org/tsumind-standards/main/scripts/sync-standards.sh \
  -o scripts/sync-standards.sh
chmod +x scripts/sync-standards.sh

# 2. Đồng bộ
./scripts/sync-standards.sh

# 3. Ghép .gitignore theo GITIGNORE_POLICY.md mục 2
cat .standards/templates/gitignore/base.gitignore > .gitignore
cat .standards/templates/gitignore/node.gitignore >> .gitignore   # đúng ngôn ngữ của repo

# 4. Dựng thư mục phối hợp giữa các phiên
# LƯU Ý: file trong .standards/ là chỉ-đọc, và `cp` giữ nguyên quyền đó.
# Không mở lại quyền ghi thì agent không cập nhật được STATE.md ở cuối phiên.
mkdir -p logs/handover
cp .standards/templates/logs/STATE.md logs/STATE.md
cp .standards/templates/logs/LOCKS.md logs/LOCKS.md
chmod u+w logs/STATE.md logs/LOCKS.md
touch logs/handover/.gitkeep

# 5. Cổng kiểm: KHÔNG cần tải riêng nữa.
# Bước 2 đã đặt sẵn scripts/check-standards.sh từ gói đồng bộ, và mỗi lần đồng
# bộ sau nó tự cập nhật theo bản trung tâm.

# 6. Commit toàn bộ
git add .standards .standards-version .gitignore logs scripts
git commit -m "chore(standards): đồng bộ bộ quy ước TsuMIND v3.1.0"
```

Sau bước này, repo con `MUST` có `AGENTS.md` ở gốc trỏ về `.standards/AGENTS.md`
và bổ sung phần phân vai riêng. Mẫu: `.standards/templates/AGENTS.downstream.md`.

### 3.1. Loại `.standards/` khỏi mọi công cụ tự sửa file

`MUST` thêm `.standards/` vào danh sách loại trừ của **mọi** công cụ có khả năng
ghi đè file: Prettier, ESLint `--fix`, Black, `dotnet format`, `clang-format`,
`rustfmt`, và cả cấu hình "format on save" của IDE.

```bash
printf '\n# Bản sao chỉ-đọc của bộ quy ước trung tâm - không định dạng lại.\n.standards/\n' >> .prettierignore
printf '\n# Bản sao chỉ-đọc của bộ quy ước trung tâm - không lint, không sửa.\n.standards/\n' >> .eslintignore
```

**Vì sao bắt buộc:** `MANIFEST.sha256` băm từng byte của mỗi file quy ước. Một
lần Prettier chạy qua là đủ đổi dấu cách và xuống dòng, làm lệch băm, và
`./scripts/sync-standards.sh --check` sẽ báo lệch **vĩnh viễn** cho tới khi ai
đó đồng bộ lại. Tệ hơn: cổng kiểm CI đỏ vì một lý do không liên quan gì tới nội
dung công việc, và người ta bắt đầu học cách bỏ qua nó.

Đây là lỗi có thật, gặp ngay ở repo đầu tiên áp bộ quy ước v2.

### 3.2. Lần đồng bộ đầu là PR riêng

Lần đồng bộ đầu (repo nhập hệ) `MUST` là **một PR riêng chỉ gồm `.standards/` + `.standards-version`** (kèm `scripts/check-standards.sh`,
`scripts/sync-standards.sh` do gói đồng bộ đặt); phần hồ sơ repo (`AGENTS.md`, `.gitignore`, `logs/`, thay gạch dài hàng loạt...) đi PR sau,
rebase lên `main` sau khi PR đầu đã gộp. PR thay hàng loạt (gạch dài, định dạng) `SHOULD` tách khỏi PR có thay đổi nghĩa.

**Vì sao:** `.standards/` đã hơn 200 tệp; gộp chung với hồ sơ repo dễ vượt 300 tệp, ngưỡng API diff GitHub từ chối (HTTP 406) - người rà và
`duyet-pr.py` không đọc được diff nên không duyệt được. Tách riêng thì PR đầu rà bằng cách đối chiếu `MANIFEST.sha256`
(`./scripts/sync-standards.sh --check`), PR sau đọc được toàn diff. Nguồn: phiếu KN-0036 (wedding-sumy, 08/12/2026).

## 4. Cập nhật định kỳ

```bash
./scripts/sync-standards.sh              # lấy bản mới nhất của nhánh main
./scripts/sync-standards.sh --ref v3.1.0 # hoặc ghim theo nhãn phát hành
git add .standards .standards-version scripts/check-standards.sh
git commit -m "chore(standards): nâng lên quy ước v3.1.0"
```

`scripts/check-standards.sh` **được lần đồng bộ ghi đè** theo bản trung tâm, nên
nhớ `git add` cả nó. Đồng bộ có sửa file này thì nó in ra một dòng báo.

**Ca một lần, chỉ gặp khi repo con còn ở bản trước `v3.1.0`:** bản vá đưa cổng
kiểm vào gói đồng bộ nằm bên trong chính `sync-standards.sh`, nên script cũ không
mang gói mới về được - nó chép đúng gói mà nó biết. Triệu chứng: `.standards-version`
lên bản mới nhưng `ls .standards/scripts/` ra rỗng. Nhìn số bản không phát hiện
được. Làm một lần rồi thôi:

```bash
curl -fsSL https://raw.githubusercontent.com/tsumind-org/tsumind-standards/v3.1.1/scripts/sync-standards.sh \
  -o scripts/sync-standards.sh
chmod +x scripts/sync-standards.sh
```

`MUST` đọc `CHANGELOG.md` của bản mới trước khi commit. Nếu là thay đổi phá vỡ
(số chính tăng), `MUST` thực hiện phần "Hướng dẫn nâng cấp" trong CHANGELOG
trước khi merge.

## 5. Phát hiện lệch tự động

> **Hai câu hỏi khác nhau, đừng trộn vào một cổng.**
>
> | Câu hỏi | Trả lời ở đâu | Đỏ thì có chặn merge không |
> | --- | --- | --- |
> | Bản sao của tôi có bị sửa trộm không? | `--check` ở mục 5.1 | **Có** |
> | Đã có bản mới hơn bản tôi ghim chưa? | PR định kỳ ở mục 5.2 | Không |
>
> Trước `v3.1.0`, `--check` đối chiếu với nhánh `main` của trung tâm, tức là nó
> trả lời **câu thứ hai** trong khi đứng ở vị trí cổng chặn merge. Hệ quả: mỗi
> lần trung tâm phát hành, CI trên `main` của **mọi** repo con đỏ ngay lập tức
> dù chúng không làm gì sai, và việc ghim theo nhãn ở mục 7 trở thành vô nghĩa.
> Chuyện này xảy ra thật ngày 25/08/2026 với repo `tsudev` (nay `tsumind`).
>
> Từ `v3.1.0`, `--check` **mặc định đối chiếu với đúng nhãn ghi trong
> `.standards-version`**. Muốn hỏi câu thứ hai thì truyền tay `--ref main`.

### 5.1. Trên CI của repo con (bắt buộc)

Chặn merge khi bản sao quy ước của repo con bị sửa trộm, hoặc khi cổng kiểm ở
`scripts/` đã cũ hơn bản đang ghim:

```yaml
# .github/workflows/standards.yml
name: Cổng kiểm quy ước
on: [pull_request, push]

permissions:
  contents: read
  pull-requests: read   # mục 5o đọc mô tả PR ở repo private (chỉ đọc)

jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
        with:
          fetch-depth: 0   # mục 5o so commit mới của PR với nhánh gốc (AGENT_PROTOCOL.md 6.1)
      - name: Kiểm quy ước cục bộ
        run: ./scripts/check-standards.sh
        env:
          GH_TOKEN: ${{ github.token }}   # chỉ đọc (contents: read): mục 5o đọc mô tả PR, mục 5c đọc codeowners/errors
      - name: Đối chiếu với bộ quy ước trung tâm
        # Không truyền --ref: mặc định đối chiếu với đúng nhãn repo này đang
        # ghim. Thêm `--ref main` vào đây là biến cổng này thành cổng "đã nâng
        # cấp chưa", và nó sẽ đỏ mỗi lần trung tâm phát hành.
        run: ./scripts/sync-standards.sh --check
```

Bước này bắt ba loại lệch:

1. File trong `.standards/` khác bản trung tâm - có người sửa bản sao chỉ-đọc.
2. `scripts/check-standards.sh` khác bản trung tâm - cổng kiểm đã cũ đi. Đây là
   lỗ hổng mà `v3.1.0` vá; trước đó không ai bắt được ca này.
3. `.standards/VERSION` khác `VERSION` của nhãn đang ghim - file bị sửa tay.

### 5.2. Tự mở PR nâng cấp hằng tuần (khuyến nghị)

```yaml
# .github/workflows/standards-update.yml
name: Nâng cấp bộ quy ước
on:
  schedule:
    - cron: '0 1 * * 1'   # 08:00 giờ Việt Nam, thứ Hai hằng tuần
  workflow_dispatch:

permissions:
  contents: write
  pull-requests: write

jobs:
  bump:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: ./scripts/sync-standards.sh
      - uses: peter-evans/create-pull-request@271a8d0340265f705b14b6d32b9829c1cb33d45e # v7.0.8
        with:
          branch: chore/standards-bump
          title: 'chore(standards): nâng bộ quy ước lên bản mới nhất'
          body: |
            PR tự động. Đọc CHANGELOG của bộ quy ước trước khi merge.
            Nếu là thay đổi phá vỡ, làm phần "Hướng dẫn nâng cấp" trước.
          commit-message: 'chore(standards): đồng bộ bộ quy ước'
          delete-branch: true
```

### 5.3. Sau mỗi lần đồng bộ: checklist trước khi commit (MUST - v3.2.0, phiếu KN-0002)

1. **Artifact sinh từ `.standards/tokens`** (bảng màu sản phẩm, CSS biến, `*.generated.ts`...) `MUST` được sinh lại rồi chạy cổng token của
   repo **trước** khi commit - chúng lệch im lặng khi bản sao đổi, và cổng thường chỉ chạy ở CI. `sync-standards.sh` (từ 13.17.3) in
   `LƯU Ý: ./.standards/tokens đã đổi` kèm script npm có vẻ liên quan khi phát hiện đổi. Repo có artifact như vậy `SHOULD` đưa cổng token
   vào pre-push.
2. Chạy `./scripts/check-standards.sh` và mọi cổng CI chạy được cục bộ (lint, test, cổng sinh `--check`).
3. `sync-standards.sh` in `CẢNH BÁO: scripts/sync-standards.sh khác bản trung tâm` ⇒ chép bản mới (`cp` theo dòng in ra) rồi **chạy sync lần
   nữa**: script cố ý không tự ghi đè chính nó, nên bản sync rất cũ (< 13.10.1) chỉ chép cổng `.py` (vd. `tsu-phieu.py`) ở lần chạy thứ hai.
4. Commit `.standards/`, `.standards-version`, `scripts/check-standards.sh`, `scripts/sync-standards.sh` (nếu đổi) và artifact vừa sinh
   trong **cùng một PR**.

## 6. Bảo đảm toàn vẹn

Mỗi bản phát hành của bộ quy ước đi kèm `MANIFEST.sha256` liệt kê SHA-256 của
từng file. `sync-standards.sh` **tự xác minh** bản tải về trước khi ghi vào
`.standards/`, và từ chối nếu không khớp.

Kiểm lại bằng tay bất cứ lúc nào:

```bash
cd .standards && sha256sum --check MANIFEST.sha256
```

Nếu có file lệch, ai đó đã sửa bản sao chỉ-đọc. Cách xử lý đúng: hoàn nguyên bản
sao (`./scripts/sync-standards.sh`), rồi đưa thay đổi đó lên trung tâm dưới dạng
đề xuất.

## 7. Ghim bản cho môi trường sản xuất

Repo phục vụ người dùng thật `SHOULD` ghim theo nhãn phát hành thay vì `main`:

```bash
./scripts/sync-standards.sh --ref v3.1.0
```

Ghi lựa chọn này vào `.env.example` qua biến `TSUMIND_STANDARDS_REF` (tên cũ `TSUDEV_STANDARDS_REF` đọc tương đương tới TM11) để người sau
biết repo cố ý đứng ở bản nào, chứ không phải quên nâng.

Ghim chỉ thật sự có tác dụng nhờ hành vi mặc định của `--check` mô tả ở mục 5:
repo ghim `v3.1.0` vẫn xanh khi trung tâm đã lên `v3.2.0`. Muốn biết mình đang
đứng sau bao xa thì để PR định kỳ ở mục 5.2 trả lời, đó là việc của người, không
phải của cổng chặn merge.

## 8. Xử lý sự cố

| Hiện tượng | Nguyên nhân thường gặp | Cách xử lý |
| --- | --- | --- |
| `Không giải nén được bản tải về` | Sai `--ref`, hoặc mạng chặn codeload | Kiểm tra nhãn có tồn tại; thử lại với `--ref main` |
| `bản tải về không khớp MANIFEST.sha256` | Bản trung tâm quên chạy `make-manifest.sh`, hoặc gói bị can thiệp trên đường truyền | **Không dùng bản đó.** Báo ngay theo `SECURITY.md` mục 3 |
| `LỆCH: .standards/... khác bản trung tâm` | Có người sửa bản sao chỉ-đọc | Chạy `./scripts/sync-standards.sh`, đưa thay đổi lên `proposals/` |
| `thiếu .standards-version` | Chép tay thay vì chạy script | Chạy `./scripts/sync-standards.sh` |
| `LỆCH: scripts/check-standards.sh khác bản trung tâm` | Cổng kiểm ở gốc repo đã cũ hơn bản đang ghim | Chạy `./scripts/sync-standards.sh` - từ `v3.1.0` nó tự ghi đè file này |
| `LƯU Ý: .standards/scripts/... chưa có` | Repo đang ghim bản cũ hơn `v3.1.0`, khi đó gói đồng bộ chưa mang cổng kiểm | Không phải lỗi, không chặn merge. Nâng lên `v3.1.0` trở lên thì hết |
| `.standards-version` lên bản mới nhưng `ls .standards/scripts/` ra rỗng | Đồng bộ bằng `sync-standards.sh` cũ hơn `v3.1.0`, script cũ chép gói cũ | Lấy script mới bằng `curl` ở mục 4, rồi đồng bộ lại. Chỉ gặp một lần |
| `CẢNH BÁO: scripts/sync-standards.sh khác bản trung tâm` | Script bootstrap đã cũ. Nó **không** tự ghi đè chính mình, vì đổi công cụ ngay giữa lúc nó đang chạy là rủi ro không đáng | Chép tay đúng một lần theo lệnh script in ra |
| Không ghi được vào `.standards/` | File đã bị đặt chỉ-đọc sau khi đồng bộ | Đúng như thiết kế. Đừng `chmod` để sửa, hãy sửa ở trung tâm |
| Cổng kiểm CI đỏ ngay sau khi chạy công cụ định dạng | Prettier hoặc tương đương đã sửa file trong `.standards/`, làm lệch băm | Thêm `.standards/` vào `.prettierignore` và `.eslintignore` theo mục 3.1, rồi `./scripts/sync-standards.sh` để khôi phục |
| `Permission denied` khi agent ghi `logs/STATE.md` | File được `cp` từ `.standards/templates/` nên thừa hưởng quyền chỉ-đọc | `chmod u+w logs/STATE.md logs/LOCKS.md` |
| `git checkout` báo `unable to unlink '.standards/...'` | Cây cũ đồng bộ bằng bản trước v2.2.1 bị đặt chỉ-đọc cả **thư mục** | `chmod -R u+w .standards` một lần, rồi `./scripts/sync-standards.sh` để lấy bản đã vá |
