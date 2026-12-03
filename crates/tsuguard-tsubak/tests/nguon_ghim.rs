//! Ghim bản chép: mọi tệp đánh dấu `nguyên` trong `SOURCE.md` phải trùng từng byte (sha256) với nguồn tsulink.
//! Sửa một tệp chép nguyên mà không cập nhật `SOURCE.md` (và lý do) ⇒ test đỏ.

use sha2::{Digest, Sha256};
use std::path::Path;

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn tep_chep_nguyen_trung_ma_bam_nguon() -> Result<(), String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Bản dựng chéo chạy trên Windows gốc (`scripts/test-windows.sh`) không đọc được đường dẫn Linux; kiểm nguồn ghim không
    // phụ thuộc nền tảng ⇒ đã chạy ở bộ test Linux.
    if cfg!(windows) && !dir.exists() {
        eprintln!("bỏ qua: {} không đọc được từ bản dựng chéo", dir.display());
        return Ok(());
    }
    let src = std::fs::read_to_string(dir.join("SOURCE.md")).map_err(|e| e.to_string())?;
    let mut checked = 0;
    for line in src.lines().filter(|l| l.starts_with("| `")) {
        let cols: Vec<&str> = line
            .split('|')
            .map(|c| c.trim().trim_matches('`'))
            .collect();
        // | tệp trong crate | tệp nguồn | sha256 nguồn | bản chép |
        let [_, ours, _, sha, kind, ..] = cols.as_slice() else {
            return Err(format!("dòng bảng sai dạng: {line}"));
        };
        if *kind != "nguyên" {
            continue;
        }
        let bytes = std::fs::read(dir.join(ours)).map_err(|e| format!("{ours}: {e}"))?;
        let got = hex(&Sha256::digest(&bytes));
        if got != *sha {
            return Err(format!(
                "{ours}: sha256 {got} khác nguồn {sha} - xem SOURCE.md"
            ));
        }
        checked += 1;
    }
    // 2 tệp mã + 6 tệp vector/mẫu + LICENSE.
    if checked != 9 {
        return Err(format!(
            "chỉ kiểm {checked}/9 tệp nguyên - bảng SOURCE.md đổi?"
        ));
    }
    Ok(())
}
