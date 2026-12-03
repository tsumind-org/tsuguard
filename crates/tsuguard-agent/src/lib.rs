//! Tsu Guard phía máy người dùng: đường dẫn dữ liệu, thăm dò Windows (S8), kho khoá lịch sử (ADR-0008), cầu nối
//! PowerShell (ADR-0003) và daemon (P3). Dùng chung bởi CLI `tsuguard` và `tsuguard daemon`.

pub mod actions;
pub mod alert;
pub mod audit;
pub mod clipboard;
pub mod config;
pub mod consent;
pub mod daemon;
pub mod exec;
pub mod exposure;
pub mod hygiene;
pub mod ipc;
pub mod keystore;
pub mod migrate;
pub mod notifier;
pub mod paths;
pub mod powershell;
pub mod probe;
pub mod queue;
pub mod revoke;
pub mod sensor8;
pub mod store;
#[cfg(all(test, unix))]
mod test_support;
pub mod watch;
