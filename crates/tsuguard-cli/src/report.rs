//! Hiển thị kết quả cho người (tiếng Việt, ngày DD/MM/YYYY theo giờ máy).

use std::path::Path;
use tsuguard_core::history::{Entry, Event, Integrity, ScanDelta};
use tsuguard_core::ioc::IocSet;
use tsuguard_core::posture::Finding;

fn local_time(ts: i64) -> String {
    jiff::Timestamp::from_second(ts)
        .map(|t| {
            t.to_zoned_datetime(jiff::tz::TimeZone::system())
                .strftime("%d/%m/%Y %H:%M:%S")
                .to_string()
        })
        .unwrap_or_else(|_| format!("@{ts}"))
}

fn finding_line(finding: &Finding) -> String {
    format!(
        "[{}] {}: {} ({})",
        finding.severity.label_vi(),
        finding.kind.label_vi(),
        finding.subject,
        finding.detail
    )
}

pub fn print_posture(
    sets: &[IocSet],
    findings: &[Finding],
    probe_errors: &[String],
    delta: Option<&ScanDelta>,
    path: &Path,
) {
    if findings.is_empty() {
        println!(
            "✅ Không phát hiện dấu hiệu mã độc đã biết ({} bộ IOC).",
            sets.len()
        );
    } else {
        println!("⛔ PHÁT HIỆN {} dấu hiệu mã độc:", findings.len());
        for finding in findings {
            println!("  - {}", finding_line(finding));
        }
        let mut shown = Vec::new();
        for finding in findings {
            if shown.contains(&finding.ioc_id) {
                continue;
            }
            shown.push(finding.ioc_id.clone());
            if let Some(set) = sets.iter().find(|s| s.id == finding.ioc_id) {
                println!(
                    "\n{}: {}\n  Việc nên làm: {}",
                    set.name, set.description, set.advice
                );
            }
        }
        println!("\nTsu Guard chỉ báo, không xoá gì. Không phải antivirus.");
    }
    for error in probe_errors {
        println!("⚠️  Không kiểm được một nguồn: {error}");
    }
    if let Some(delta) = delta {
        println!(
            "\nLịch sử: {} mới, {} đã hết ⇒ {}",
            delta.opened.len(),
            delta.resolved.len(),
            path.display()
        );
        for finding in &delta.resolved {
            println!("  ✔ đã hết: {}", finding_line(finding));
        }
        if let Some(integrity @ Integrity::Broken { .. }) = &delta.integrity_before {
            print_integrity(integrity, path);
        }
    }
}

pub fn print_history(entries: &[Entry], limit: usize) {
    if entries.is_empty() {
        println!("Chưa có lịch sử. Chạy `tsuguard posture` để quét lần đầu.");
        return;
    }
    let open = tsuguard_core::history::open_findings(entries);
    println!("Đang mở: {} phát hiện", open.len());
    for finding in open.values() {
        println!("  ⛔ {}", finding_line(finding));
    }
    let start = entries.len().saturating_sub(limit);
    println!(
        "\nNhật ký ({} / {} mục, mới nhất ở cuối):",
        entries.len() - start,
        entries.len()
    );
    for entry in &entries[start..] {
        let text = match &entry.event {
            Event::Opened { finding } => format!("PHÁT HIỆN  {}", finding_line(finding)),
            Event::Resolved { finding } => format!("ĐÃ HẾT     {}", finding_line(finding)),
            Event::Scan {
                open_findings,
                probe_errors,
            } if probe_errors.is_empty() => {
                format!("quét       {open_findings} phát hiện đang có")
            }
            Event::Scan {
                open_findings,
                probe_errors,
            } => {
                format!(
                    "quét       {open_findings} phát hiện đang có; {} nguồn lỗi",
                    probe_errors.len()
                )
            }
            Event::Alert {
                sensor,
                title,
                location,
                delivery,
                ..
            } => format!("CẢNH BÁO   [{sensor}] {title} - {location} (báo qua: {delivery})"),
            Event::Action {
                action,
                file,
                target,
                outcome,
            } => format!("THAO TÁC   {action} {target} → {file}: {outcome}"),
            Event::Rekey {
                reason,
                prior_entries,
                anchors_matched,
            } => format!(
                "THAY KHOÁ  {reason}: {prior_entries} mục trước chỉ còn kiểm bằng chuỗi băm ({anchors_matched} mốc neo khớp lúc thay)"
            ),
        };
        println!("  #{:<5} {}  {}", entry.seq, local_time(entry.ts), text);
    }
}

pub fn print_integrity(integrity: &Integrity, path: &Path) {
    match integrity {
        Integrity::Ok { entries } => println!(
            "\n🔒 Lịch sử toàn vẹn (chuỗi băm + MAC + mốc neo): {entries} mục ({}).",
            path.display()
        ),
        Integrity::Broken { line, reason } => println!(
            "\n🚨 LỊCH SỬ BỊ SỬA tại dòng {line}: {reason}. Có thể mã độc/kẻ tấn công đã xoá dấu vết. Giữ nguyên tệp {} làm bằng chứng.",
            path.display()
        ),
    }
}

/// Lịch sử đã từng thay khoá (ADR-0008 mục 6): nói rõ đoạn nào chỉ kiểm bằng chuỗi băm.
pub fn print_rekey(entry: Option<&tsuguard_core::history::Entry>) {
    if let Some(entry) = entry {
        println!(
            "ℹ️  Khoá lịch sử đã được thay ở mục #{} ({}): các mục #1-#{} do khoá cũ (đã mất) ký, chỉ kiểm bằng chuỗi băm.",
            entry.seq,
            local_time(entry.ts),
            entry.seq.saturating_sub(1)
        );
    }
}

/// Nơi giữ khoá HMAC lịch sử + lỗi mốc neo (ADR-0008).
pub fn print_key_status(
    backend: Option<tsuguard_agent::keystore::Backend>,
    error: Option<&str>,
    delta: Option<&ScanDelta>,
) {
    if let Some(error) = error {
        println!(
            "\n🚨 KHÔNG MỞ ĐƯỢC KHOÁ LỊCH SỬ: {error}\n   Lần quét này KHÔNG được ghi vào lịch sử."
        );
        if error.starts_with("DPAPI unprotect") {
            println!(
                "   Nếu Windows vừa được cài lại hoặc đổi tài khoản Windows, khoá cũ đã mất hẳn: chạy\n   \
                 `tsuguard history rekey --confirm-lost-key` (giữ blob cũ, ghim lịch sử cũ vào khoá mới, ADR-0008 mục 6).\n   \
                 Nếu KHÔNG có thay đổi nào như vậy: coi là dấu hiệu bị can thiệp, đừng thay khoá."
            );
        }
        return;
    }
    if let Some(backend) = backend {
        let icon = match backend {
            tsuguard_agent::keystore::Backend::Dpapi => "🔑",
            tsuguard_agent::keystore::Backend::File => "⚠️ ",
        };
        println!("{icon} Khoá HMAC lịch sử: {}", backend.label_vi());
    }
    for error in delta
        .map(|d| d.anchor_errors.as_slice())
        .unwrap_or_default()
    {
        println!("⚠️  Không ghi được mốc neo {error}");
    }
}
