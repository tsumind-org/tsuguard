# Nguồn gốc bộ luật trong `rules/`

## `gitleaks-v8.30.1.toml`

Bộ luật mặc định của [gitleaks](https://github.com/gitleaks/gitleaks), tag `v8.30.1`, tệp `config/gitleaks.toml`, chép
nguyên văn, không sửa. sha256 `e163e53b9e7e8a8511e77271e2b323ed057759542a6d988258afe3a1fa329caf` (test
`ruleset_pinned_sha256` kiểm lại mỗi lần chạy). Cập nhật: tải tag mới, đổi tên tệp, đổi sha256 trong
`crates/tsuguard-core/src/rules/mod.rs`, chạy lại bộ chấm điểm (`tests/bench/`).

Giấy phép MIT:

```
MIT License

Copyright (c) 2019 Zachary Rice

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## `tsuguard.toml`

Luật riêng của Tsu Guard (AGPL-3.0-only, như sản phẩm), cùng cú pháp gitleaks cộng thêm trường mở rộng `tsuguard*`.
