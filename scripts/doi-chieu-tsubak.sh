#!/usr/bin/env bash
# Đối chiếu chéo `.tsubak` giữa Tsu Guard và tsulink (nghiệm thu Phase PK, ADR-0015 mục 2.4).
#
#   scripts/doi-chieu-tsubak.sh [ĐƯỜNG_DẪN_TSULINK]     (mặc định ~/projects/tsumind-org/tsulink, hoặc biến TSULINK_DIR)
#
# Ba chiều, mỗi chiều cả có mã hoá lẫn --no-encrypt:
#   1. `tsuguard export` (CLI thật, dữ liệu giả trong thư mục tạm) ⇒ mở bằng crate `tsulink` THẬT (không phải bản chép)
#      và bằng crate `tsubak` ĐÚNG `rev` Tsu Guard ghim (crates/tsuguard-cli/Cargo.toml); hai bản kê + nội dung phải trùng nhau, và trùng mã băm tệp nguồn.
#   2. `tsulink::tsubak::export` với app `tsuguard` ⇒ mở bằng `tsubak` bản ghim; trùng từng byte.
# Từ KN-0005 Tsu Guard dùng chính crate `tsubak` của tsulink (ghim commit) ⇒ script này bắt lệch khuôn giữa tsulink ĐANG
# phát triển (thư mục cục bộ) và bản Tsu Guard đang ghim - chạy trước khi nâng `rev`.
#   3. Sai mật khẩu ⇒ tsulink báo `WrongPassword`; app khác ⇒ từ chối.
# Chỉ đọc repo tsulink (crate kiểm dựng trong target/ của repo này). Không mạng ngoài việc cargo tải crate lần đầu.
# Mật khẩu là chuỗi thử rõ là giả. Mã thoát: 0 đạt, 1 lệch, 2 lỗi môi trường.
set -euo pipefail

REPO=$(cd "$(dirname "$0")/.." && pwd)
TSULINK=${1:-${TSULINK_DIR:-$HOME/projects/tsumind-org/tsulink}}
CHUOI_THU="chuoi-thu-doi-chieu-NOT-REAL"

[ -f "$TSULINK/crates/tsubak/src/lib.rs" ] || { echo "không thấy tsulink ở $TSULINK" >&2; exit 2; }
TSULINK=$(cd "$TSULINK" && pwd)

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
KIEM="$REPO/target/doi-chieu-tsubak"
mkdir -p "$KIEM/src"

# --- Crate kiểm tạm: phụ thuộc tsulink (thư mục cục bộ) + tsubak bản Tsu Guard ghim ----------------------------------
REV=$(sed -n 's/^tsubak = { git = "https:\/\/github.com\/tsumind-org\/tsulink", rev = "\([0-9a-f]\{40\}\)" }$/\1/p' "$REPO/crates/tsuguard-cli/Cargo.toml")
[ -n "$REV" ] || { echo "không đọc được rev tsubak trong crates/tsuguard-cli/Cargo.toml" >&2; exit 2; }
cat >"$KIEM/Cargo.toml" <<EOF
[package]
name = "doi-chieu-tsubak"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
tsulink = { path = "$TSULINK/crates/tsulink" }
tsubak-guard = { package = "tsubak", git = "https://github.com/tsumind-org/tsulink", rev = "$REV" }
sha2 = "0.11"
EOF

cat >"$KIEM/src/main.rs" <<'EOF'
//! Công cụ kiểm của scripts/doi-chieu-tsubak.sh. In bản kê dạng `sha256 size path` (sắp xếp) để script so sánh.
use std::io::Read;

fn password() -> Option<String> {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).expect("stdin");
    let s = s.trim_end_matches('\n').to_string();
    (!s.is_empty()).then_some(s)
}

fn sha(d: &[u8]) -> String {
    use sha2::Digest;
    use std::fmt::Write;
    sha2::Sha256::digest(d).iter().fold(String::new(), |mut o, b| {
        let _ = write!(o, "{b:02x}");
        o
    })
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (cmd, file, app) = (a[1].as_str(), std::path::Path::new(&a[2]), a[3].as_str());
    match cmd {
        // Mở bằng tsulink thật: in tiêu đề + từng mục (kiểm mã băm nội dung khớp bản kê).
        "nhap-tsulink" => match tsulink::tsubak::read_file(file, app, password().as_deref()) {
            Ok(b) => {
                let m = &b.manifest;
                let vo = tsulink::tsubak::inspect_file(file).expect("inspect").encrypted;
                // `m.encrypted` là của bản kê TRONG (luôn false sau giải mã); `vo` = vỏ ngoài có mã hoá không.
                println!("# app={} schema={} v={} vo_ma_hoa={} n={}", m.app, m.schema_version, m.v, vo, b.entries.len());
                let mut rows: Vec<String> = b.entries.iter().map(|e| {
                    let i = m.entries.iter().find(|i| i.path == e.path).expect("mục không có trong bản kê");
                    assert_eq!(i.sha256, sha(&e.data), "mã băm lệch ở {}", e.path);
                    format!("{} {} {}", sha(&e.data), e.data.len(), e.path)
                }).collect();
                rows.sort();
                rows.iter().for_each(|r| println!("{r}"));
            }
            Err(e) => { println!("LOI {e:?}"); std::process::exit(3) }
        },
        // Mở bằng `tsubak` bản Tsu Guard ghim.
        "nhap-guard" => match tsubak_guard::read_file(file, app, password().as_deref()) {
            Ok(b) => {
                let m = &b.manifest;
                let vo = tsubak_guard::inspect_file(file).expect("inspect").encrypted;
                // `m.encrypted` là của bản kê TRONG (luôn false sau giải mã); `vo` = vỏ ngoài có mã hoá không.
                println!("# app={} schema={} v={} vo_ma_hoa={} n={}", m.app, m.schema_version, m.v, vo, b.entries.len());
                let mut rows: Vec<String> = b.entries.iter().map(|e| format!("{} {} {}", sha(&e.data), e.data.len(), e.path)).collect();
                rows.sort();
                rows.iter().for_each(|r| println!("{r}"));
            }
            Err(e) => { println!("LOI {e:?}"); std::process::exit(3) }
        },
        // Tạo bằng tsulink thật cho app đã cho (nội dung cố định, có tiếng Việt + nhị phân + tệp rỗng).
        "xuat-tsulink" => {
            let entries: Vec<tsulink::tsubak::Entry> = [
                ("data/history.jsonl", b"{\"seq\":1}\n{\"seq\":2}\n".to_vec()),
                ("data/reports/bao-cao.md", "# Báo cáo đối chiếu\n".as_bytes().to_vec()),
                ("data/nhi-phan.bin", (0..=255u8).collect()),
                ("config/rong.toml", vec![]),
            ].into_iter().map(|(p, d)| tsulink::tsubak::Entry { path: p.into(), data: d }).collect();
            let bytes = tsulink::tsubak::export(app, 1, &entries, password().as_deref(), 1_796_400_000).expect("xuất");
            tsulink::tsubak::write_atomic(file, &bytes).expect("ghi");
            let mut rows: Vec<String> = entries.iter().map(|e| format!("{} {} {}", sha(&e.data), e.data.len(), e.path)).collect();
            rows.sort();
            rows.iter().for_each(|r| println!("{r}"));
        }
        _ => { eprintln!("lệnh lạ"); std::process::exit(2) }
    }
}
EOF

echo "== Dựng tsuguard + crate kiểm (tsulink $(git -C "$TSULINK" rev-parse --short HEAD))"
cargo build -q -p tsuguard --manifest-path "$REPO/Cargo.toml"
cargo build -q --manifest-path "$KIEM/Cargo.toml" --target-dir "$KIEM/target"
TG="$REPO/target/debug/tsuguard"
DC="$KIEM/target/debug/doi-chieu-tsubak"

# --- Dữ liệu giả trong thư mục tạm (như tests/export.rs) --------------------------------------------------------------
D="$WORK/xdg-data/tsuguard"; C="$WORK/xdg-config/tsuguard"
mkdir -p "$WORK/home" "$D/reports" "$C/ioc"
printf '{"seq":1}\n{"seq":2}\n' >"$D/history.jsonl"
printf '{"clipboard":false}' >"$D/consent.json"
printf '{"fp":"EXAMPLE"}\n' >"$D/bypass.jsonl"
printf '# Báo cáo đối chiếu\n' >"$D/reports/audit-2026-12-04.md"
printf '[posture]\nproject_roots = []\n' >"$C/config.toml"
printf '# ioc\n' >"$C/ioc/them.toml"
printf 'KHONG-DUOC-XUAT-NOT-REAL' >"$D/fingerprint.key"
NGUON=$(cd "$WORK" && find xdg-data xdg-config -type f ! -name fingerprint.key -exec sha256sum {} + | awk '{print $1}' | sort)

tg() {
  env -u TSUGUARD_HOME HOME="$WORK/home" XDG_DATA_HOME="$WORK/xdg-data" XDG_CONFIG_HOME="$WORK/xdg-config" "$TG" "$@"
}

LOI=0
lech() { echo "  ❌ $*"; LOI=1; }
dat() { echo "  ✅ $*"; }

for che_do in ma-hoa khong-ma-hoa; do
  F="$WORK/guard-$che_do.tsubak"
  if [ "$che_do" = ma-hoa ]; then
    printf '%s' "$CHUOI_THU" | tg export --out "$F" >/dev/null; MK="$CHUOI_THU"
  else
    tg export --out "$F" --no-encrypt </dev/null >/dev/null; MK=""
  fi
  echo "== Chiều 1 ($che_do): tsuguard export ⇒ tsulink"
  A=$(printf '%s' "$MK" | "$DC" nhap-tsulink "$F" tsuguard) || { lech "tsulink không mở được: $A"; continue; }
  B=$(printf '%s' "$MK" | "$DC" nhap-guard "$F" tsuguard) || { lech "tsubak (bản ghim) không mở được: $B"; continue; }
  MONG=$([ "$che_do" = ma-hoa ] && echo true || echo false)
  grep -q "vo_ma_hoa=$MONG " <<<"$A" && dat "vỏ ngoài mã hoá = $MONG đúng chế độ" || lech "vỏ ngoài sai chế độ: $(head -1 <<<"$A")"
  [ "$A" = "$B" ] && dat "tsulink và tsubak (bản ghim) đọc ra giống hệt ($(head -1 <<<"$A"))" || lech "hai bản đọc khác nhau"
  CO=$(tail -n +2 <<<"$A" | awk '{print $1}' | sort)
  [ "$(comm -23 <(echo "$NGUON") <(echo "$CO"))" = "" ] && dat "mọi tệp nguồn có mặt, nội dung khớp mã băm" \
    || lech "thiếu/lệch tệp nguồn"
  grep -q "$(sha256sum "$D/fingerprint.key" | awk '{print $1}')" <<<"$A" && lech "khoá lọt vào tệp xuất" || dat "không chứa khoá"
  if [ "$che_do" = ma-hoa ]; then
    R=$(printf 'sai-mat-khau-NOT-REAL' | "$DC" nhap-tsulink "$F" tsuguard || true)
    grep -q "WrongPassword" <<<"$R" && dat "sai mật khẩu ⇒ tsulink báo WrongPassword" || lech "sai mật khẩu: $R"
  fi
  R=$(printf '%s' "$MK" | "$DC" nhap-tsulink "$F" tsulink || true)
  grep -q "^LOI" <<<"$R" && dat "mở với app khác ⇒ tsulink từ chối (${R#LOI })" || lech "app khác vẫn mở được"

  echo "== Chiều 2 ($che_do): tsulink export (app tsuguard) ⇒ tsubak bản ghim"
  G="$WORK/tsulink-$che_do.tsubak"
  X=$(printf '%s' "$MK" | "$DC" xuat-tsulink "$G" tsuguard)
  Y=$(printf '%s' "$MK" | "$DC" nhap-guard "$G" tsuguard) || { lech "tsubak (bản ghim) không mở được: $Y"; continue; }
  grep -q "vo_ma_hoa=$MONG " <<<"$Y" || lech "tệp tsulink: vỏ ngoài sai chế độ"
  [ "$X" = "$(tail -n +2 <<<"$Y")" ] && dat "khớp từng byte 4 mục ($(head -1 <<<"$Y"))" || lech "nội dung lệch"
done

[ "$LOI" = 0 ] && echo "ĐẠT" || echo "KHÔNG ĐẠT"
exit "$LOI"
