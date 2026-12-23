//! Lõi Tsu Guard: phát hiện secret (luật, che, vân tay), bộ IOC, ảnh chụp tư thế máy, đối chiếu, lịch sử sự kiện chống sửa trộm.
//! Không I/O mạng. Xem `docs/ARCHITECTURE.md` và `docs/THREAT_MODEL.md`.

/// Trần số thư mục mở cùng lúc khi duyệt cây: `walkdir` 3 mặc định không giới hạn, cây lồng rất sâu có thể cạn mô tả tệp.
pub const MAX_OPEN_DIRS: usize = 256;

pub mod archive;
pub mod cloud;
pub mod config;
pub mod finding;
pub mod hash;
pub mod history;
pub mod ioc;
pub mod keyfile;
pub mod policy;
pub mod posture;
pub mod rules;
pub mod scan;
pub mod secret;
pub mod snapshot;
pub mod update;
pub mod validate;
