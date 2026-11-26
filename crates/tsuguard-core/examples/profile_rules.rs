//! Bench: thời gian lọc từ khoá + regex của từng luật trên một thư mục (chỉ in id luật + thời gian, không in nội dung).
//! Dùng: cargo run --release -p tsuguard-core --example profile_rules -- <thư mục> [giới hạn MB]
use std::time::{Duration, Instant};

use tsuguard_core::rules::Engine;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(dir) = args.next() else {
        eprintln!("cần thư mục");
        return;
    };
    let limit: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(300) * 1_000_000;
    let Ok((engine, _)) = Engine::builtin() else {
        return;
    };
    let _ = engine.check_all();
    let mut spent = vec![Duration::ZERO; engine.rules().len() + 1];
    let (mut bytes, mut files) = (0u64, 0u64);
    let start = Instant::now();
    for e in walkdir::WalkDir::new(&dir).into_iter().flatten() {
        if !e.file_type().is_file() || bytes > limit {
            continue;
        }
        let Ok(data) = std::fs::read(e.path()) else {
            continue;
        };
        if data.len() > 10_000_000 || memchr::memchr(0, &data[..data.len().min(8192)]).is_some() {
            continue;
        }
        bytes += data.len() as u64;
        files += 1;
        let rel = e.path().to_string_lossy();
        engine.profile(&rel, &data, &mut spent);
    }
    let total: Duration = spent.iter().sum();
    println!(
        "{files} tệp, {} MB, tổng {:.2?} (wall {:.2?})",
        bytes / 1_000_000,
        total,
        start.elapsed()
    );
    println!("lọc từ khoá: {:.2?}", spent[engine.rules().len()]);
    let mut idx: Vec<usize> = (0..engine.rules().len()).collect();
    idx.sort_by_key(|&i| std::cmp::Reverse(spent[i]));
    for &i in idx.iter().take(15) {
        println!("{:>10.2?}  {}", spent[i], engine.rule(i).id);
    }
}
