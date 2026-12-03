//! Kiểu lỗi + thẻ huỷ riêng của bản chép `.tsubak` - thay `tsulink::Error` và `tsulink::node::CancelToken` (ADR-0015
//! mục 2.4). KHÔNG thuộc mã chép nguyên: tệp này do Tsu Guard viết, không có trong `SOURCE.md`.
//!
//! Chỉ giữ các biến thể mà module `tsubak` dùng; mã [`Error::code`] trùng số của `tsulink::Error` để hai bên đọc
//! chung bảng lỗi khi so sánh chéo.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::Fault;

/// Lỗi của thao tác `.tsubak`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Tham số sai dạng (vd. tên app không hợp lệ).
    Malformed(&'static str),
    /// Không lấy được số ngẫu nhiên từ hệ điều hành.
    Rng,
    /// Lỗi đọc/ghi đĩa.
    Io(std::io::ErrorKind),
    /// Tệp sao lưu hỏng, bị sửa, không an toàn hoặc không khớp app - loại cụ thể ở [`Fault`].
    Backup(Fault),
    /// Mật khẩu sao lưu sai (hoặc thiếu khi tệp có mã hoá).
    WrongPassword,
    /// Mật khẩu sao lưu quá ngắn (< 10 ký tự sau NFKC).
    WeakPassword,
    /// Thao tác bị huỷ qua [`CancelToken`].
    Cancelled,
    /// Tham số không hợp lệ (móc đối chiếu vector).
    InvalidInput(&'static str),
}

impl Error {
    /// Mã lỗi ổn định, trùng số `tsulink::Error::code`.
    pub fn code(&self) -> i32 {
        match self {
            Error::Malformed(_) => 1,
            Error::Rng => 5,
            Error::Io(_) => 8,
            Error::Backup(_) => 11,
            Error::WrongPassword => 12,
            Error::WeakPassword => 13,
            Error::Cancelled => 20,
            Error::InvalidInput(_) => 21,
        }
    }

    /// Mã phụ ổn định (0 = không có): với [`Error::Backup`] là [`Fault::code`].
    pub fn detail(&self) -> i32 {
        match self {
            Error::Backup(f) => f.code(),
            _ => 0,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Malformed(m) => write!(f, "tham số sai dạng: {m}"),
            Error::Rng => f.write_str("không lấy được số ngẫu nhiên từ hệ điều hành"),
            Error::Io(k) => write!(f, "lỗi đọc/ghi: {k:?}"),
            Error::Backup(x) => write!(f, "sao lưu: {x}"),
            Error::WrongPassword => f.write_str("mật khẩu sao lưu không đúng"),
            Error::WeakPassword => f.write_str("mật khẩu sao lưu cần ít nhất 10 ký tự"),
            Error::Cancelled => f.write_str("đã huỷ"),
            Error::InvalidInput(m) => write!(f, "tham số không hợp lệ: {m}"),
        }
    }
}

impl std::error::Error for Error {}

/// Thẻ huỷ dùng chung giữa luồng chạy thao tác và luồng giao diện (bản đồng bộ, không cần tokio).
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    /// Thẻ mới, chưa huỷ.
    pub fn new() -> Self {
        Self::default()
    }

    /// Yêu cầu huỷ: thao tác dừng ở khối kế (≤ 64 KiB).
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    /// Đã yêu cầu huỷ chưa.
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}
