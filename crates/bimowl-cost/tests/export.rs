// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Budget export of the house: CSV golden, XLSX structure and fingerprint. Regenerate with
//! `BLESS=1 cargo test -p bimowl-cost --test export`.

use bimowl_core::resolve::{FsLoader, load};
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn house() -> (bimowl_cost::Cost, bimowl_qto::Takeoff) {
    let ex = root().join("examples");
    let (p, d) = load(ex.join("house/main.bimowl").to_str().unwrap(), &FsLoader);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let (book, _) = bimowl_cost::parse(ex.join("sample.prices").to_str().unwrap(), &FsLoader);
    let t = bimowl_qto::takeoff(&p, &bimowl_geom::build(&p));
    (bimowl_cost::cost(&book, &t).0, t)
}

fn golden(name: &str, got: &str) {
    let path = root().join("tests/golden/cost").join(name);
    if std::env::var_os("BLESS").is_some() {
        fs::write(&path, got).unwrap();
    }
    assert_eq!(
        fs::read_to_string(&path).unwrap_or_default(),
        got,
        "{name}: BLESS=1 to update"
    );
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap())
}

fn u16_at(b: &[u8], i: usize) -> usize {
    u16::from_le_bytes(b[i..i + 2].try_into().unwrap()) as usize
}

/// Entry names from the ZIP central directory.
fn entries(z: &[u8]) -> Vec<String> {
    let eocd = z.len() - 22;
    assert_eq!(u32_at(z, eocd), 0x0605_4b50);
    let (n, mut at) = (u16_at(z, eocd + 10), u32_at(z, eocd + 16) as usize);
    let mut out = Vec::new();
    for _ in 0..n {
        assert_eq!(u32_at(z, at), 0x0201_4b50);
        let len = u16_at(z, at + 28);
        out.push(String::from_utf8(z[at + 46..at + 46 + len].to_vec()).unwrap());
        at += 46 + len;
    }
    out
}

#[test]
fn house_csv_matches_golden() {
    let (c, _) = house();
    let csv = bimowl_cost::export::csv(&c);
    assert!(csv.starts_with('\u{feff}') && csv.ends_with("\r\n"));
    golden("house.csv", &csv);
}

#[test]
fn house_xlsx_is_a_stable_workbook() {
    let (c, t) = house();
    let x = bimowl_cost::export::xlsx(&c, &t);
    assert_eq!(x, bimowl_cost::export::xlsx(&c, &t), "two runs differ");
    assert_eq!(
        entries(&x),
        [
            "[Content_Types].xml",
            "_rels/.rels",
            "xl/workbook.xml",
            "xl/_rels/workbook.xml.rels",
            "xl/styles.xml",
            "xl/worksheets/sheet1.xml",
            "xl/worksheets/sheet2.xml"
        ]
    );
    let text = String::from_utf8_lossy(&x);
    assert!(text.contains("<f>SUM(F2:F10)</f><v>708687.40</v>"));
    let fnv = x.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    golden(
        "house.xlsx.txt",
        &format!("bytes {}\nfnv64 {fnv:016x}\n", x.len()),
    );
}
