//! Kiểm thử `.tsubak` - `LOCAL_SYNC.md` mục 10: xuất rồi nhập lại khớp từng byte; sai mật khẩu ⇒ lỗi rõ, không hỏng.

use super::*;

const APP: &str = "qulythuchi";
/// Mật khẩu thử công khai của tệp mẫu `conformance/tsubak-v1-mau.json` (đọc lúc chạy, không gõ cứng trong mã).
static PW_BUF: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    // Nhúng lúc dựng: `scripts/test-windows.sh` chạy bản dựng chéo trên Windows gốc, không đọc được đường dẫn Linux.
    let v: serde_json::Value =
        serde_json::from_str(include_str!("../conformance/tsubak-v1-mau.json"))
            .expect("JSON vector");
    v["password"].as_str().expect("password").to_owned()
});

fn pw() -> &'static str {
    &PW_BUF
}
const NOW: u64 = 1_795_000_000;

/// Zip dựng tay cho test (crate `zip`, như bản 0.3-0.8 ghi).
fn write_zip(files: &[(&str, &[u8])]) -> Result<Vec<u8>, Error> {
    let mut w = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in files {
        w.start_file(*name, opts()).unwrap();
        w.write_all(data).unwrap();
    }
    Ok(w.finish().unwrap().into_inner())
}

/// Mọi tệp của một zip: (tên, nội dung).
fn read_zip(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, Error> {
    let mut z = ZipArchive::new(Cursor::new(bytes)).unwrap();
    Ok((0..z.len())
        .map(|i| {
            let mut f = z.by_index(i).unwrap();
            let mut d = Vec::new();
            f.read_to_end(&mut d).unwrap();
            (f.name().unwrap().into_owned(), d)
        })
        .collect())
}

fn entries() -> Vec<Entry> {
    vec![
        Entry {
            path: "data/thu-chi.csv".into(),
            data: "ngay,so_tien,ghi_chu\n26/11/2026,-45000,Cà phê\n"
                .as_bytes()
                .to_vec(),
        },
        Entry {
            path: "data/cai-dat.json".into(),
            data: br#"{"tien_te":"VND"}"#.to_vec(),
        },
        Entry {
            path: "files/hoa-don/1.bin".into(),
            data: (0..200_000u32).map(|i| (i * 31 + 7) as u8).collect(),
        },
        Entry {
            path: "rong.txt".into(),
            data: Vec::new(),
        },
    ]
}

/// Chi phí KDF thấp nhất cho phép (2 lượt / 19 MiB) để test nhanh; mặc định thật là 3 lượt / 64 MiB.
fn export_fast(pw: Option<&str>) -> Vec<u8> {
    export_with_cost(APP, 3, &entries(), pw, NOW, crypto::KDF_MIN).unwrap()
}

#[test]
fn khong_ma_hoa_khu_hoi_tung_byte_va_mo_bang_trinh_giai_nen_thuong() {
    let bytes = export(APP, 3, &entries(), None, NOW).unwrap();
    assert_eq!(
        inspect(&bytes).unwrap(),
        Info {
            app: APP.into(),
            encrypted: false,
            schema_version: Some(3),
        }
    );
    let b = import(&bytes, APP, None).unwrap();
    assert_eq!(b.entries, entries());
    assert_eq!(b.manifest.schema_version, 3);
    assert_eq!(b.manifest.created_at, NOW);
    // Định dạng mở: zip thường đọc được bản kê + tệp CSV.
    let mut z = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let mut csv = String::new();
    z.by_name("data/thu-chi.csv")
        .unwrap()
        .read_to_string(&mut csv)
        .unwrap();
    assert!(csv.contains("Cà phê"));
    assert!(z.by_name(MANIFEST).is_ok());
}

#[test]
fn co_ma_hoa_khu_hoi_tung_byte_va_khong_lo_ten_tep() {
    let bytes = export_fast(Some(pw()));
    let info = inspect(&bytes).unwrap();
    assert!(info.encrypted);
    assert_eq!(info.schema_version, None, "bản mã giấu lược đồ");
    let z = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let names: Vec<_> = z.file_names().map(|n| n.unwrap().into_owned()).collect();
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(!String::from_utf8_lossy(&bytes).contains("thu-chi"));
    let b = import(&bytes, APP, Some(pw())).unwrap();
    assert_eq!(b.entries, entries());
    // Mật khẩu gõ dạng NFD (macOS/iOS) vẫn mở được.
    use unicode_normalization::UnicodeNormalization;
    let nfd: String = pw().nfd().collect();
    assert_ne!(nfd, pw());
    assert_eq!(import(&bytes, APP, Some(&nfd)).unwrap().entries, entries());
}

#[test]
fn mac_dinh_dung_argon2id_64mib_3_luot() {
    let bytes = export(APP, 1, &entries()[..1], Some(pw()), NOW).unwrap();
    let mut z = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let mut m = String::new();
    z.by_name(MANIFEST).unwrap().read_to_string(&mut m).unwrap();
    let v: serde_json::Value = serde_json::from_str(&m).unwrap();
    assert_eq!(v["kdf"]["alg"], "argon2id13");
    assert_eq!(v["kdf"]["ops"], 3);
    assert_eq!(v["kdf"]["mem"], 64 * 1024 * 1024);
}

#[test]
fn sai_hoac_thieu_mat_khau_bao_loi_ro() {
    let bytes = export_fast(Some(pw()));
    assert_eq!(
        import(&bytes, APP, Some("mật khẩu sai hoàn toàn")).unwrap_err(),
        Error::WrongPassword
    );
    assert_eq!(import(&bytes, APP, None).unwrap_err(), Error::WrongPassword);
    // Tệp không bị đổi sau lần mở sai.
    assert_eq!(import(&bytes, APP, Some(pw())).unwrap().entries, entries());
}

#[test]
fn mat_khau_yeu_bi_tu_choi() {
    assert_eq!(
        export(APP, 1, &entries(), Some("ngan"), NOW).unwrap_err(),
        Error::WeakPassword
    );
}

/// Sửa một byte trong một tệp của zip (giữ khuôn zip hợp lệ bằng cách ghi lại).
fn rewrite(bytes: &[u8], f: impl Fn(&str, &mut Vec<u8>)) -> Vec<u8> {
    let files = read_zip(bytes).unwrap();
    let mut owned: Vec<(String, Vec<u8>)> = files;
    for (n, d) in &mut owned {
        f(n, d);
    }
    let refs: Vec<(&str, &[u8])> = owned
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_slice()))
        .collect();
    write_zip(&refs).unwrap()
}

#[test]
fn ban_ma_bi_sua_bi_tu_choi() {
    let bytes = export_fast(Some(pw()));
    let bad = rewrite(&bytes, |n, d| {
        if n == PAYLOAD {
            let i = d.len() - 5;
            d[i] ^= 1;
        }
    });
    assert_eq!(
        import(&bad, APP, Some(pw())).unwrap_err(),
        Error::Backup(Fault::ChecksumMismatch)
    );
}

#[test]
fn tep_khong_ma_hoa_bi_sua_bi_tu_choi() {
    let bytes = export(APP, 1, &entries(), None, NOW).unwrap();
    let bad = rewrite(&bytes, |n, d| {
        if n == "data/cai-dat.json" {
            d[2] ^= 1;
        }
    });
    assert_eq!(
        import(&bad, APP, None).unwrap_err(),
        Error::Backup(Fault::ChecksumMismatch)
    );
    let extra = rewrite(&bytes, |_, _| {});
    let mut files = read_zip(&extra).unwrap();
    files.push(("la.txt".into(), b"x".to_vec()));
    let refs: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_slice()))
        .collect();
    assert!(import(&write_zip(&refs).unwrap(), APP, None).is_err());
}

#[test]
fn sai_app_bi_tu_choi() {
    let bytes = export(APP, 1, &entries(), None, NOW).unwrap();
    assert_eq!(
        import(&bytes, "sound-db", None).unwrap_err(),
        Error::Backup(Fault::WrongApp)
    );
    let enc = export_fast(Some(pw()));
    assert!(import(&enc, "sound-db", Some(pw())).is_err());
}

#[test]
fn duong_dan_khong_an_toan_bi_tu_choi_ca_khi_xuat_va_nhap() {
    for p in [
        "../thoat.txt",
        "/tuyet-doi",
        "a/../../b",
        "a\\b",
        "C:/x",
        "",
        "a//b",
        "./a",
        MANIFEST,
        PAYLOAD,
        "a\nb",
    ] {
        let e = vec![Entry {
            path: p.into(),
            data: b"x".to_vec(),
        }];
        assert!(export(APP, 1, &e, None, NOW).is_err(), "xuất {p:?}");
    }
    // Zip độc tự dựng (không qua export) có đường dẫn thoát thư mục.
    let m = br#"{"format":"tsubak","v":1,"app":"qulythuchi","schema_version":1,"created_at":0,"encrypted":false,"entries":[{"path":"../x","size":1,"sha256":"2d711642b726b04401627ca9fbac32f5c8530fb1903cc4db02258717921a4881"}]}"#;
    let evil = write_zip(&[(MANIFEST, m), ("../x", b"x")]).unwrap();
    assert_eq!(
        import(&evil, APP, None).unwrap_err(),
        Error::Backup(Fault::UnsafePath)
    );
}

#[test]
fn trung_ten_bi_tu_choi() {
    let e = vec![
        Entry {
            path: "a".into(),
            data: vec![1],
        },
        Entry {
            path: "a".into(),
            data: vec![2],
        },
    ];
    assert_eq!(
        export(APP, 1, &e, None, NOW).unwrap_err(),
        Error::Backup(Fault::DuplicatePath)
    );
}

#[test]
fn khong_phai_tsubak() {
    assert!(inspect(b"khong phai zip").is_err());
    let z = write_zip(&[("a.txt", b"x")]).unwrap();
    assert_eq!(inspect(&z).unwrap_err(), Error::Backup(Fault::NotTsubak));
    let wrong = write_zip(&[(MANIFEST, br#"{"format":"khac","v":1}"#)]).unwrap();
    assert_eq!(
        inspect(&wrong).unwrap_err(),
        Error::Backup(Fault::NotTsubak)
    );
    let v2 = write_zip(&[(MANIFEST, br#"{"format":"tsubak","v":2}"#)]).unwrap();
    assert_eq!(
        inspect(&v2).unwrap_err(),
        Error::Backup(Fault::UnsupportedVersion)
    );
}

#[test]
fn ghi_nguyen_tu() {
    let dir = std::env::temp_dir().join(format!("tsubak-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("sao-luu.tsubak");
    write_atomic(&p, b"lan 1").unwrap();
    write_atomic(&p, b"lan 2").unwrap();
    assert_eq!(std::fs::read(&p).unwrap(), b"lan 2");
    let left: Vec<_> = std::fs::read_dir(&dir).unwrap().collect();
    assert_eq!(left.len(), 1, "không để lại tệp tạm");
    std::fs::remove_dir_all(&dir).unwrap();
}

fn tmp_dir(tag: &str) -> std::path::PathBuf {
    let mut r = [0u8; 8];
    getrandom::fill(&mut r).unwrap();
    let d = std::env::temp_dir().join(format!("tsubak-{tag}-{:016x}", u64::from_le_bytes(r)));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn ghi_tep_tu_nguon_dia_roi_bung_ra_thu_muc_khop_tung_byte() {
    let dir = tmp_dir("bung");
    let src = dir.join("anh.bin");
    let e = entries();
    std::fs::write(&src, &e[2].data).unwrap();
    let out = dir.join("sao-luu.tsubak");
    let sources = vec![
        (e[0].path.clone(), Source::Bytes(e[0].data.clone())),
        (e[1].path.clone(), Source::Bytes(e[1].data.clone())),
        (e[2].path.clone(), Source::File(src)),
        (e[3].path.clone(), Source::Bytes(Vec::new())),
    ];
    let m = write_file(&out, APP, 4, sources, None, NOW).unwrap();
    assert_eq!(m.entries.len(), 4);
    assert!(!m.encrypted);
    assert_eq!(inspect_file(&out).unwrap().schema_version, Some(4));
    assert_eq!(read_file(&out, APP, None).unwrap().entries, e);
    let dest = dir.join("bung");
    assert_eq!(extract(&out, APP, None, &dest).unwrap(), m);
    for x in &e {
        assert_eq!(
            std::fs::read(dest.join(&x.path)).unwrap(),
            x.data,
            "{}",
            x.path
        );
    }
    // Thư mục đích đã có ⇒ từ chối, không ghi đè.
    assert_eq!(
        extract(&out, APP, None, &dest).unwrap_err(),
        Error::Backup(Fault::Destination)
    );
    // Sai app ⇒ không để lại thư mục dở.
    let d2 = dir.join("bung2");
    assert_eq!(
        extract(&out, "sound-db", None, &d2).unwrap_err(),
        Error::Backup(Fault::WrongApp)
    );
    assert!(!d2.exists());
    let left: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".tmp"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
    // Tệp nguồn không có ⇒ lỗi Io, không tạo tệp đích.
    let out2 = dir.join("khong.tsubak");
    assert!(matches!(
        write_file(
            &out2,
            APP,
            1,
            vec![("a".into(), Source::File(dir.join("khong-co")))],
            None,
            NOW
        ),
        Err(Error::Io(_))
    ));
    assert!(!out2.exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn ma_phu_on_dinh() {
    // Bảng mã phụ đã phát hành (C ABI tsulink_last_error_detail, Dart TsubakException, .NET) - chỉ THÊM.
    let t = [
        (Fault::NotTsubak, 1),
        (Fault::UnsupportedVersion, 2),
        (Fault::WrongApp, 3),
        (Fault::UnsafePath, 4),
        (Fault::TooLarge, 5),
        (Fault::ChecksumMismatch, 6),
        (Fault::Corrupt, 7),
        (Fault::DuplicatePath, 8),
        (Fault::Destination, 9),
    ];
    for (f, c) in t {
        assert_eq!(f.code(), c, "{f:?}");
        assert_eq!(Error::Backup(f).code(), 11);
        assert_eq!(Error::Backup(f).detail(), c);
    }
    assert_eq!(Error::WrongPassword.detail(), 0);
}

#[test]
fn sua_mot_byte_khong_bao_gio_la_loi_dia_hay_tra_du_lieu() {
    // Zip nằm trong bộ nhớ: deflate/CRC hỏng phải ra lỗi tệp (Bad), không phải Io (người dùng tưởng hỏng đĩa).
    let bytes = export(APP, 3, &entries(), None, NOW).unwrap();
    for i in (0..bytes.len()).step_by(97) {
        let mut b = bytes.clone();
        b[i] ^= 1;
        match import(&b, APP, None) {
            Err(Error::Io(k)) => panic!("byte {i}: lỗi Io {k:?}"),
            Ok(x) => assert_eq!(x.entries, entries(), "byte {i}: trả dữ liệu sai"),
            Err(_) => {}
        }
    }
}

// ---------------------------------------------------------------- theo luồng (ADR-0006, Phase P7)

fn noise(n: usize, seed: u64) -> Vec<u8> {
    let mut x = seed | 1;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}

/// Tệp mẫu nhúng lúc dựng (chạy được cả bản dựng chéo trên Windows gốc).
fn mau(name: &str) -> Vec<u8> {
    match name {
        "tsubak-v1-mau-plain.tsubak" => {
            include_bytes!("../conformance/tsubak-v1-mau-plain.tsubak").to_vec()
        }
        "tsubak-v1-mau-enc.tsubak" => {
            include_bytes!("../conformance/tsubak-v1-mau-enc.tsubak").to_vec()
        }
        "tsubak-v1-mau-enc-nhieu-khoi.tsubak" => {
            include_bytes!("../conformance/tsubak-v1-mau-enc-nhieu-khoi.tsubak").to_vec()
        }
        _ => panic!("chưa nhúng tệp mẫu {name}"),
    }
}

fn ls(d: &std::path::Path) -> Vec<String> {
    let mut v: Vec<_> = std::fs::read_dir(d)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

#[test]
fn mo_duoc_tep_mau_do_v081_ghi() {
    // Sinh bằng v0.8.1 (`79a40e3`, crate `zip` trong bộ nhớ) - bộ đọc theo luồng phải mở được tệp cũ.
    let plain = import(&mau("tsubak-v1-mau-plain.tsubak"), APP, None).unwrap();
    assert_eq!(plain.entries, entries());
    assert_eq!(plain.manifest.created_at, NOW);
    let enc = import(&mau("tsubak-v1-mau-enc.tsubak"), APP, Some(pw())).unwrap();
    assert_eq!(enc.entries, entries());
    let many = import(&mau("tsubak-v1-mau-enc-nhieu-khoi.tsubak"), APP, Some(pw())).unwrap();
    let mut want = entries();
    want.push(Entry {
        path: "files/nhieu.bin".into(),
        data: noise(150_000, 0x9E37_79B9_7F4A_7C15),
    });
    assert_eq!(many.entries, want);
    // Qua đĩa: bung ra thư mục theo luồng.
    let d = tmp_dir("mau");
    let p = d.join("cu.tsubak");
    std::fs::write(&p, mau("tsubak-v1-mau-enc-nhieu-khoi.tsubak")).unwrap();
    extract(&p, APP, Some(pw()), &d.join("ra")).unwrap();
    assert_eq!(
        std::fs::read(d.join("ra/files/nhieu.bin")).unwrap(),
        want[4].data
    );
    assert_eq!(
        import(
            &mau("tsubak-v1-mau-enc.tsubak"),
            APP,
            Some("sai mật khẩu rồi")
        ),
        Err(Error::WrongPassword)
    );
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn ghi_theo_luong_khop_tung_byte_ban_trong_bo_nho_va_tat_dinh() {
    let d = tmp_dir("khop");
    let mut sources = Vec::new();
    for (i, e) in entries().into_iter().enumerate() {
        // Nửa từ đĩa, nửa từ bộ nhớ.
        if i % 2 == 0 {
            let p = d.join(format!("nguon-{i}"));
            std::fs::write(&p, &e.data).unwrap();
            sources.push((e.path, Source::File(p)));
        } else {
            sources.push((e.path, Source::Bytes(e.data)));
        }
    }
    let out = d.join("a.tsubak");
    write_file(&out, APP, 3, sources, None, NOW).unwrap();
    let mem = export(APP, 3, &entries(), None, NOW).unwrap();
    assert_eq!(std::fs::read(&out).unwrap(), mem);
    assert_eq!(export(APP, 3, &entries(), None, NOW).unwrap(), mem);
    // Zip chuẩn: crate `zip` (bộ đọc của bản 0.3-0.8) đọc đủ, đúng quyền 0600.
    let mut z = ZipArchive::new(Cursor::new(&mem)).unwrap();
    assert_eq!(z.len(), 5);
    assert_eq!(z.by_index(3).unwrap().unix_mode(), Some(0o100_600));
    let files = read_zip(&mem).unwrap();
    assert_eq!(files[3].1, entries()[2].data);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn co_ma_hoa_payload_stored_va_zip_trong_doc_duoc_bang_crate_zip() {
    let bytes = export_fast(Some(pw()));
    let mut z = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    assert_eq!(
        z.by_name(PAYLOAD).unwrap().compression(),
        CompressionMethod::Stored
    );
    // Bản rõ bên trong (giải mã một lần) là zip chuẩn đọc được bằng ZipArchive như bản cũ.
    let (_, v) = {
        let files = read_zip(&bytes).unwrap();
        let m: serde_json::Value = serde_json::from_slice(&files[0].1).unwrap();
        (files, m)
    };
    let keys = crypto::unlock_keys(pw(), &v["kdf"]).unwrap();
    let ct = read_zip(&bytes).unwrap().remove(1).1;
    let inner = crypto::decrypt(&keys.data_key, &payload_ctx(APP), &ct).unwrap();
    let files = read_zip(&inner).unwrap();
    assert_eq!(files.len(), 5);
    assert_eq!(files[0].0, MANIFEST);
}

#[test]
fn tien_do_tang_dan_va_ket_thuc_o_tong() {
    let d = tmp_dir("tiendo");
    let big = noise(1_000_000, 3);
    let src = d.join("lon.bin");
    std::fs::write(&src, &big).unwrap();
    let mut seen: Vec<Progress> = Vec::new();
    let out = d.join("a.tsubak");
    {
        let mut ctl = Control {
            cancel: None,
            progress: Some(Box::new(|p| seen.push(p))),
        };
        write_file_cost(
            &out,
            APP,
            1,
            &[("lon.bin".into(), Source::File(src))],
            Some(pw()),
            NOW,
            crypto::KDF_MIN,
            &mut ctl,
        )
        .unwrap();
    }
    assert!(seen.windows(2).all(|w| w[0].done <= w[1].done));
    assert_eq!(seen.last().unwrap().done, 2_000_000);
    assert_eq!(seen.last().unwrap().total, 2_000_000);
    assert!(seen.len() > 10 && seen.len() <= 1002, "{}", seen.len());

    let mut seen: Vec<Progress> = Vec::new();
    {
        let mut ctl = Control {
            cancel: None,
            progress: Some(Box::new(|p| seen.push(p))),
        };
        extract_with(&out, APP, Some(pw()), &d.join("ra"), &mut ctl).unwrap();
    }
    let len = std::fs::metadata(&out).unwrap().len();
    assert!(seen.windows(2).all(|w| w[0].done <= w[1].done));
    assert_eq!(
        *seen.last().unwrap(),
        Progress {
            done: len,
            total: len
        }
    );
    assert_eq!(std::fs::read(d.join("ra/lon.bin")).unwrap(), big);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn huy_giua_chung_khong_de_rac() {
    let d = tmp_dir("huy");
    let src = d.join("lon.bin");
    std::fs::write(&src, noise(3_000_000, 5)).unwrap();
    let sources = [("lon.bin".to_owned(), Source::File(src.clone()))];
    for pw in [None, Some(pw())] {
        // Huỷ khi đang ghi (lượt 2).
        let t = crate::CancelToken::new();
        let t2 = t.clone();
        let mut ctl = Control {
            cancel: Some(t),
            progress: Some(Box::new(move |p| {
                if p.done > p.total * 3 / 4 {
                    t2.cancel();
                }
            })),
        };
        let out = d.join("huy.tsubak");
        let r = write_file_cost(&out, APP, 1, &sources, pw, NOW, crypto::KDF_MIN, &mut ctl);
        assert_eq!(r, Err(Error::Cancelled));
        assert_eq!(ls(&d), ["lon.bin"], "không để tệp tạm");
    }
    // Huỷ khi đang bung.
    let out = d.join("a.tsubak");
    write_file_cost(
        &out,
        APP,
        1,
        &sources,
        Some(pw()),
        NOW,
        crypto::KDF_MIN,
        &mut Control::default(),
    )
    .unwrap();
    let t = crate::CancelToken::new();
    let t2 = t.clone();
    let mut ctl = Control {
        cancel: Some(t),
        progress: Some(Box::new(move |p| {
            if p.done > p.total / 2 {
                t2.cancel();
            }
        })),
    };
    assert_eq!(
        extract_with(&out, APP, Some(pw()), &d.join("ra"), &mut ctl),
        Err(Error::Cancelled)
    );
    assert_eq!(ls(&d), ["a.tsubak", "lon.bin"], "không để thư mục dở");
    // Huỷ trước khi bắt đầu.
    let t = crate::CancelToken::new();
    t.cancel();
    let mut ctl = Control {
        cancel: Some(t),
        progress: None,
    };
    assert_eq!(
        read_file_with(&out, APP, Some(pw()), &mut ctl),
        Err(Error::Cancelled)
    );
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn nguon_bi_sua_giua_hai_luot_bi_tu_choi() {
    let d = tmp_dir("sua");
    let src = d.join("a.csv");
    std::fs::write(&src, noise(500_000, 9)).unwrap();
    for pw in [None, Some(pw())] {
        std::fs::write(&src, noise(500_000, 9)).unwrap();
        let s2 = src.clone();
        let mut done = false;
        let mut ctl = Control {
            cancel: None,
            // Xong lượt băm (nửa tổng) ⇒ sửa tệp nguồn: cùng cỡ, khác nội dung.
            progress: Some(Box::new(move |p| {
                if !done && p.done >= p.total / 2 {
                    done = true;
                    std::fs::write(&s2, noise(500_000, 10)).unwrap();
                }
            })),
        };
        let out = d.join("x.tsubak");
        let r = write_file_cost(
            &out,
            APP,
            1,
            &[("a.csv".into(), Source::File(src.clone()))],
            pw,
            NOW,
            crypto::KDF_MIN,
            &mut ctl,
        );
        assert_eq!(r, Err(Error::Backup(Fault::SourceChanged)));
        assert!(!out.exists());
        assert_eq!(Fault::SourceChanged.code(), 10);
    }
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn hon_65535_muc_dung_zip64_va_mo_lai_duoc() {
    let es: Vec<Entry> = (0..70_000)
        .map(|i| Entry {
            path: format!("d/{i}.txt"),
            data: i.to_string().into_bytes(),
        })
        .collect();
    let bytes = export_with_cost(APP, 1, &es, None, NOW, crypto::KDF_MIN).unwrap();
    assert_eq!(ZipArchive::new(Cursor::new(&bytes)).unwrap().len(), 70_001);
    assert_eq!(import(&bytes, APP, None).unwrap().entries, es);
    let enc = export_with_cost(APP, 1, &es, Some(pw()), NOW, crypto::KDF_MIN).unwrap();
    assert_eq!(import(&enc, APP, Some(pw())).unwrap().entries.len(), 70_000);
}

#[test]
fn doc_tuan_tu_tu_choi_data_descriptor_va_rac() {
    // Zip ghi kiểu luồng (data descriptor) - bản 1 chưa từng ghi - bị từ chối, không hoảng.
    let mut w = ZipWriter::new_stream(Vec::new());
    w.start_file(MANIFEST, opts()).unwrap();
    w.write_all(b"{}").unwrap();
    let dd = w.finish().unwrap().into_inner();
    assert!(matches!(
        fuzzing::read_inner(&dd, APP),
        Err(Error::Backup(_))
    ));
    let good = export(APP, 3, &entries(), None, NOW).unwrap();
    assert!(fuzzing::read_inner(&good, APP).is_ok());
    for cut in [0, 10, 100, good.len() / 2] {
        assert!(
            matches!(
                fuzzing::read_inner(&good[..cut], APP),
                Err(Error::Backup(_))
            ),
            "{cut}"
        );
    }
}

/// Bộ nhớ đỉnh khi xuất + bung tệp 1 GiB (nghiệm thu P7: < 64 MiB ngoài Argon2id). Chạy riêng, bản release:
/// `cargo test --release -p tsulink --lib bo_nho_dinh -- --ignored --test-threads=1 --nocapture`.
#[test]
#[ignore]
fn bo_nho_dinh_tep_1gib() {
    fn hwm_kib() -> u64 {
        let s = std::fs::read_to_string("/proc/self/status").unwrap();
        let l = s.lines().find(|l| l.starts_with("VmHWM:")).unwrap();
        l.split_whitespace().nth(1).unwrap().parse().unwrap()
    }
    fn reset_hwm() {
        std::fs::write("/proc/self/clear_refs", "5").unwrap();
    }
    let d = tmp_dir("1gib");
    let src = d.join("lon.bin");
    {
        let mut f = std::io::BufWriter::new(std::fs::File::create(&src).unwrap());
        for i in 0..1024u64 {
            f.write_all(&noise(1 << 20, i + 1)).unwrap();
        }
    }
    let sources = [("files/lon.bin".to_owned(), Source::File(src.clone()))];
    for (pw, cost) in [(None, crypto::KDF_MIN), (Some(pw()), crypto::KDF_DEFAULT)] {
        let out = d.join("a.tsubak");
        let ra = d.join("ra");
        let argon = if pw.is_some() { cost.mem / 1024 } else { 0 };
        reset_hwm();
        let base = hwm_kib();
        write_file_cost(
            &out,
            APP,
            1,
            &sources,
            pw,
            NOW,
            cost,
            &mut Control::default(),
        )
        .unwrap();
        let w = hwm_kib() - base;
        reset_hwm();
        let base = hwm_kib();
        extract(&out, APP, pw, &ra).unwrap();
        let r = hwm_kib() - base;
        println!(
            "mã hoá {}: đỉnh ghi {} KiB, đỉnh bung {} KiB (Argon2id {} KiB)",
            pw.is_some(),
            w,
            r,
            argon
        );
        assert!(w < 64 * 1024 + argon, "ghi {w} KiB");
        assert!(r < 64 * 1024 + argon, "bung {r} KiB");
        assert_eq!(
            std::fs::metadata(ra.join("files/lon.bin")).unwrap().len(),
            1 << 30
        );
        std::fs::remove_file(&out).unwrap();
        std::fs::remove_dir_all(&ra).unwrap();
    }
    std::fs::remove_dir_all(d).unwrap();
}
