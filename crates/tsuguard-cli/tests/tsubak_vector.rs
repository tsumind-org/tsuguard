//! Chạy lại vector `.tsubak` của tsulink PHÍA Tsu Guard trên crate `tsubak` đang ghim (phiếu KN-0005): test nội bộ của crate
//! chỉ chạy ở CI tsulink, nên nâng `rev` mà khuôn đổi lệch thì bắt ở đây. Chỉ dùng API công khai (`import`, `conformance`).
//! Vector + tệp mẫu: bản sao trùng từng byte `conformance/` của tsulink, ở `testdata/tsubak/` (nhúng lúc dựng - chạy được cả
//! bản dựng chéo trên Windows gốc). Mật khẩu trong vector là chuỗi thử công khai.

use serde_json::Value;

type R<T = ()> = Result<T, String>;

const CHUNK_BYTES: usize = 64 * 1024;
const ABYTES: usize = 17;
const HEAD: usize = 4 + 24;
const FULL: usize = CHUNK_BYTES + ABYTES;

const VECTORS: &str = include_str!("../../../testdata/tsubak/tsubak-vectors-v1.json");
const MAU: &str = include_str!("../../../testdata/tsubak/tsubak-v1-mau.json");
const MAU_PLAIN: &[u8] = include_bytes!("../../../testdata/tsubak/tsubak-v1-mau-plain.tsubak");
const MAU_ENC: &[u8] = include_bytes!("../../../testdata/tsubak/tsubak-v1-mau-enc.tsubak");
const MAU_NHIEU: &[u8] =
    include_bytes!("../../../testdata/tsubak/tsubak-v1-mau-enc-nhieu-khoi.tsubak");

fn json(src: &str) -> R<Value> {
    serde_json::from_str(src).map_err(|e| e.to_string())
}

fn s<'a>(v: &'a Value, k: &str) -> R<&'a str> {
    v[k].as_str().ok_or_else(|| format!("thiếu {k}"))
}

fn u(v: &Value, k: &str) -> R<u64> {
    v[k].as_u64().ok_or_else(|| format!("thiếu {k}"))
}

fn n(v: &Value) -> usize {
    v.as_u64()
        .and_then(|x| usize::try_from(x).ok())
        .unwrap_or(0)
}

fn arr<'a>(v: &'a Value, k: &str) -> R<&'a Vec<Value>> {
    v[k].as_array().ok_or_else(|| format!("thiếu mảng {k}"))
}

fn pattern(len: usize) -> Vec<u8> {
    (0..len).map(|i| ((i * 31 + 7) & 0xff) as u8).collect()
}

/// base64url không đệm, nghiêm (đúng khuôn vector).
fn b64u(s: &str) -> R<Vec<u8>> {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0u32);
    for c in s.bytes() {
        let v = A
            .iter()
            .position(|&a| a == c)
            .ok_or_else(|| format!("ký tự base64url sai: {c}"))?;
        acc = (acc << 6) | u32::try_from(v).map_err(|e| e.to_string())?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xff) as u8);
        }
    }
    Ok(out)
}

/// Đột biến `must_fail` - CÙNG ngữ nghĩa `crypto_vectors.rs` của tsulink và `verify_libsodium.py`.
fn mutate(src: &[u8], m: &Value) -> R<Vec<u8>> {
    let mut ct = src.to_vec();
    if let Some(flip) = m["flip"].as_i64() {
        let back = usize::try_from(flip.unsigned_abs()).map_err(|e| e.to_string())?;
        let i = if flip < 0 { ct.len() - back } else { back };
        ct[i] ^= 1;
    }
    if m["truncate"].is_u64() {
        ct.truncate(ct.len() - n(&m["truncate"]));
    }
    if m["keep"].is_u64() {
        ct.truncate(n(&m["keep"]));
    }
    if m["drop_last_chunk"] == Value::Bool(true) {
        let k = (ct.len() - HEAD).div_ceil(FULL).max(1);
        ct.truncate(HEAD + (k - 1) * FULL);
    }
    if let Some(a) = m["append_b64"].as_str() {
        ct.extend(b64u(a)?);
    }
    if let Some(sw) = m["swap_chunks"].as_array() {
        let (a, b) = (n(&sw[0]), n(&sw[1]));
        let ca = ct[HEAD + a * FULL..HEAD + (a + 1) * FULL].to_vec();
        let cb = ct[HEAD + b * FULL..HEAD + (b + 1) * FULL].to_vec();
        ct[HEAD + a * FULL..HEAD + (a + 1) * FULL].copy_from_slice(&cb);
        ct[HEAD + b * FULL..HEAD + (b + 1) * FULL].copy_from_slice(&ca);
    }
    if let Some(sb) = m["set_byte"].as_array() {
        ct[n(&sb[0])] = u8::try_from(n(&sb[1])).map_err(|e| e.to_string())?;
    }
    Ok(ct)
}

#[test]
fn luong_giai_ma_dung_va_tu_choi_dot_bien() -> R {
    let v = json(VECTORS)?;
    let key = b64u(s(&v["stream"], "data_key")?)?;
    let cases = arr(&v["stream"], "cases")?;
    assert!(cases.len() >= 7);
    for c in cases {
        let name = s(c, "name")?;
        let expected = match c["plaintext_pattern"].as_u64() {
            Some(_) => pattern(n(&c["plaintext_pattern"])),
            None => b64u(s(c, "plaintext_b64")?)?,
        };
        let got = tsubak::conformance::stream_decrypt(
            &key,
            s(c, "namespace")?,
            s(c, "kind")?,
            s(c, "id")?,
            &b64u(s(c, "ciphertext")?)?,
        )
        .map_err(|e| format!("{name}: {e}"))?;
        assert_eq!(got, expected, "{name}");
    }
    let fails = arr(&v["stream"], "must_fail")?;
    assert!(fails.len() >= 16);
    for f in fails {
        let base = cases
            .iter()
            .find(|c| c["name"] == f["base"])
            .ok_or("thiếu ca gốc")?;
        let m = &f["mutation"];
        let over = |k: &str| -> R<String> {
            Ok(m["context"][k].as_str().map_or(s(base, k), Ok)?.to_owned())
        };
        let k = match m["key"].as_str() {
            Some(b) => b64u(b)?,
            None => key.clone(),
        };
        let r = tsubak::conformance::stream_decrypt(
            &k,
            &over("namespace")?,
            &over("kind")?,
            &over("id")?,
            &mutate(&b64u(s(base, "ciphertext")?)?, m)?,
        );
        assert!(r.is_err(), "{}: lẽ ra phải thất bại", s(f, "name")?);
    }
    Ok(())
}

#[test]
fn suy_khoa_va_mo_khoa() -> R {
    let v = json(VECTORS)?;
    let kdf = &v["kdf"];
    for k in arr(kdf, "cases")? {
        let name = s(k, "name")?;
        let (data_key, check) = tsubak::conformance::derive(
            s(k, "password")?,
            &b64u(s(k, "salt")?)?,
            u(k, "ops")?,
            u(k, "mem")?,
        )
        .map_err(|e| format!("{name}: {e}"))?;
        assert_eq!(data_key, b64u(s(k, "data_key")?)?, "{name}");
        assert_eq!(check, b64u(s(k, "check")?)?, "{name}");
    }
    for k in arr(kdf, "reject")? {
        let name = s(k, "name")?;
        let r = tsubak::conformance::derive(
            s(k, "password")?,
            &b64u(s(k, "salt")?)?,
            u(k, "ops")?,
            u(k, "mem")?,
        );
        match s(k, "error")? {
            "weak_password" => assert!(matches!(r, Err(tsubak::Error::WeakPassword)), "{name}"),
            _ => assert!(r.is_err(), "{name}"),
        }
    }
    for k in arr(kdf, "unlock")? {
        let name = s(k, "name")?;
        let r = tsubak::conformance::unlock(s(k, "password")?, &k["params"].to_string());
        if k.get("error").is_some() {
            assert!(matches!(r, Err(tsubak::Error::WrongPassword)), "{name}");
        } else {
            assert_eq!(
                r.map_err(|e| format!("{name}: {e}"))?,
                b64u(s(k, "data_key")?)?,
                "{name}"
            );
        }
    }
    Ok(())
}

fn noise(len: usize, seed: u64) -> Vec<u8> {
    let mut x = seed | 1;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x.to_le_bytes()[0]
        })
        .collect()
}

#[test]
fn mo_duoc_tep_mau_cua_tsulink() -> R {
    let m = json(MAU)?;
    let (app, pw) = (s(&m, "app")?, s(&m, "password")?);
    let e = |e: tsubak::Error| e.to_string();
    let plain = tsubak::import(MAU_PLAIN, app, None).map_err(e)?;
    let enc = tsubak::import(MAU_ENC, app, Some(pw)).map_err(e)?;
    assert_eq!(plain.entries, enc.entries);
    assert_eq!(plain.entries.len(), 4);
    assert_eq!(
        Some(plain.manifest.created_at),
        m["created_at"].as_i64().map(|t| t as _)
    );
    let many = tsubak::import(MAU_NHIEU, app, Some(pw)).map_err(e)?;
    let nb = &m["nhieu_bin"];
    let last = many.entries.last().ok_or("tệp nhiều khối rỗng")?;
    assert_eq!(last.path, s(nb, "path")?);
    let seed = u64::from_str_radix(s(nb, "seed")?.trim_start_matches("0x"), 16)
        .map_err(|e| e.to_string())?;
    assert_eq!(last.data, noise(n(&nb["size"]), seed));
    assert_eq!(many.entries.get(..4), Some(&plain.entries[..]));
    assert!(matches!(
        tsubak::import(MAU_ENC, app, Some("sai mật khẩu rồi")),
        Err(tsubak::Error::WrongPassword)
    ));
    assert!(tsubak::import(MAU_PLAIN, "tsuguard", None).is_err());
    Ok(())
}
