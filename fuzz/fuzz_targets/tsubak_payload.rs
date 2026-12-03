//! Bộ giải mã luồng `TS 01` (payload của `.tsubak` mã hoá): tiêu đề, khung khối, đệm, thẻ xác thực.
#![no_main]

use libfuzzer_sys::fuzz_target;
use tsuguard_tsubak::conformance::stream_decrypt;

const KEY: [u8; 32] = [7; 32];

fuzz_target!(|data: &[u8]| {
    let _ = stream_decrypt(&KEY, "vn.tsumind.fuzz", "file", "tsubak", data);
    let _ = stream_decrypt(&KEY, "vn.tsumind.fuzz", "rec", "r1", data);
});
