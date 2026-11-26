# Spike P0-2 - engine phát hiện

`rules-v8.30.1/gitleaks.toml`: bộ luật mặc định của gitleaks (MIT, © Zachary Rice), ghim tag v8.30.1,
sha256 `e163e53b9e7e8a8511e77271e2b323ed057759542a6d988258afe3a1fa329caf`.

```bash
T=$(mktemp -d)                                   # ngoài repo
python3 -I gen_corpus.py $T/corpus 40            # 25 loại x 40 secret GIẢ + 4 000 dòng âm tính
cargo build --release
./target/release/spike-engine-b rules-v8.30.1/gitleaks.toml $T/corpus $T/b.json
(cd $T/corpus && gitleaks dir . --no-banner --redact --report-format json --report-path $T/gl.json --exit-code 0)
(cd $T/corpus && kingfisher scan . --no-validate --no-update-check --redact --format json --output $T/kf.json -q)
python3 -I evaluate.py $T/corpus-truth.json b=$T/b.json gitleaks=$T/gl.json kingfisher=$T/kf.json
```

kingfisher: bản phát hành v2.20.0 `kingfisher-linux-x64.tgz`, sha256
`825a5e89cdf6c0d52e85bf029061f76ad6ba7cc6e55406c6eb9f68572ee6b774`. Luôn chạy với `--no-validate --no-update-check`.
Báo cáo JSON chỉ dùng tệp/dòng/id luật; không in giá trị.
