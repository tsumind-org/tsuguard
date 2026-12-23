//! Tệp/thư mục "chỉ có trên đám mây" (OneDrive Files On-Demand, Phone Link `CrossDevice`, HSM): mở hoặc đọc chúng làm
//! Windows TẢI VỀ qua mạng (có khi hàng trăm MB từ điện thoại). Tsu Guard không gây lưu lượng mạng (ADR-0008 bộ quy ước)
//! ⇒ bộ quét chỉ xét theo siêu dữ liệu và bỏ qua nội dung. Lấy siêu dữ liệu (`symlink_metadata`, dữ liệu của
//! liệt kê thư mục mà `walkdir` giữ sẵn) không kích hoạt tải về.

use std::fs::Metadata;
use std::path::Path;

pub const FILE_ATTRIBUTE_OFFLINE: u32 = 0x0000_1000;
pub const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
pub const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;

/// Thuộc tính Windows cho thấy nội dung không nằm trên đĩa (hàm thuần, test được trên mọi nền tảng).
pub fn attrs_cloud_only(attrs: u32) -> bool {
    attrs
        & (FILE_ATTRIBUTE_OFFLINE
            | FILE_ATTRIBUTE_RECALL_ON_OPEN
            | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS)
        != 0
}

/// `true` khi mở/đọc mục này sẽ kéo dữ liệu từ đám mây/thiết bị khác về. Ngoài Windows luôn `false`.
pub fn is_cloud_only(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        attrs_cloud_only(meta.file_attributes())
    }
    #[cfg(not(windows))]
    {
        let _ = meta;
        false
    }
}

/// Như [`is_cloud_only`] cho mục `walkdir` đang duyệt: `walkdir` 3 có kiểu `Metadata` riêng, trên Windows lấy từ dữ liệu
/// liệt kê thư mục (không mở mục đó).
pub fn entry_is_cloud_only(entry: &walkdir::DirEntry) -> bool {
    #[cfg(windows)]
    {
        use walkdir::os::windows::MetadataExt;
        entry
            .metadata()
            .is_ok_and(|m| attrs_cloud_only(m.file_attributes()))
    }
    #[cfg(not(windows))]
    {
        let _ = entry;
        false
    }
}

/// Như [`is_cloud_only`] theo đường dẫn (không theo reparse point/symlink, không mở nội dung).
pub fn path_is_cloud_only(path: &Path) -> bool {
    cfg!(windows) && std::fs::symlink_metadata(path).is_ok_and(|m| is_cloud_only(&m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_entries_are_not_cloud_only() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let entries: Vec<_> = walkdir::WalkDir::new(dir).into_iter().flatten().collect();
        assert!(entries.len() > 1);
        assert!(!entries.iter().any(entry_is_cloud_only));
    }

    #[test]
    fn placeholder_attributes() {
        // Thuộc tính thật của một .zip trong `CrossDevice\<điện thoại>\` (Phone Link), đo 03/12/2026: 4199969.
        assert!(attrs_cloud_only(0x0040_1621));
        assert!(attrs_cloud_only(FILE_ATTRIBUTE_RECALL_ON_OPEN | 0x10));
        assert!(attrs_cloud_only(FILE_ATTRIBUTE_OFFLINE));
        // Tệp thường (Archive), thư mục, tệp đã "luôn giữ trên thiết bị" (Pinned 0x80000) ⇒ đọc được.
        assert!(!attrs_cloud_only(0x20));
        assert!(!attrs_cloud_only(0x10));
        assert!(!attrs_cloud_only(0x0008_0020));
        // ReparsePoint đơn thuần (junction, symlink) không phải đám mây.
        assert!(!attrs_cloud_only(0x0400 | 0x10));
    }
}
