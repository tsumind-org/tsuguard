//! Lõi Tsu Guard: bộ IOC, ảnh chụp tư thế máy, đối chiếu, lịch sử sự kiện chống sửa trộm.
//! Không I/O mạng. Xem `docs/ARCHITECTURE.md` và `docs/THREAT_MODEL.md`.

pub mod hash;
pub mod history;
pub mod ioc;
pub mod posture;
pub mod snapshot;
