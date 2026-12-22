// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Golden preview SVG and GLB fingerprint of the house; regenerate with
//! `BLESS=1 cargo test -p bimowl-glb`.

use bimowl_core::model::Project;
use bimowl_core::resolve::{FsLoader, load};
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn house() -> Project {
    let (p, d) = load(
        root().join("examples/house/main.bimowl").to_str().unwrap(),
        &FsLoader,
    );
    p.unwrap_or_else(|| panic!("{d:?}"))
}

fn golden(name: &str, got: &str) {
    let path = root().join("tests/golden/preview").join(name);
    if std::env::var_os("BLESS").is_some() {
        fs::write(&path, got).unwrap();
    }
    assert_eq!(
        fs::read_to_string(&path).unwrap_or_default(),
        got,
        "{name}: BLESS=1 to update"
    );
}

fn fnv64(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, &x| {
        (h ^ u64::from(x)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap())
}

#[test]
fn house_svg_matches_golden() {
    let p = house();
    let a = bimowl_glb::svg::write(&p, None);
    assert_eq!(
        a.svg,
        bimowl_glb::svg::write(&p, None).svg,
        "two runs differ"
    );
    assert!(a.svg.starts_with("<svg ") && a.svg.ends_with("</svg>\n"));
    golden("house.svg", &a.svg);
}

#[test]
fn shot_of_the_house_matches_golden() {
    let p = house();
    let g = bimowl_geom::build(&p);
    let c = bimowl_geom::shots::camera(&p, &g, &p.shots[0]).unwrap();
    let a = bimowl_glb::svg::write_shot(&p, &g, &c);
    assert!(a.svg.contains("viewBox=\"0 0 1200 675\""));
    golden("house-garden.svg", &a.svg);
}

#[test]
fn house_glb_is_valid_and_stable() {
    let p = house();
    let b = bimowl_glb::glb::write(&p, None);
    assert_eq!(b, bimowl_glb::glb::write(&p, None), "two runs differ");
    // header: magic, version 2, total length; then a JSON chunk and a BIN chunk
    assert_eq!(&b[0..4], b"glTF");
    assert_eq!(u32_at(&b, 4), 2);
    assert_eq!(u32_at(&b, 8) as usize, b.len());
    let json_len = u32_at(&b, 12) as usize;
    assert_eq!(&b[16..20], b"JSON");
    let json = std::str::from_utf8(&b[20..20 + json_len]).unwrap();
    assert!(json.contains("\"asset\"") && json.contains("\"meshes\""));
    let bin = 20 + json_len;
    assert_eq!(&b[bin + 4..bin + 8], b"BIN\0");
    assert_eq!(bin + 8 + u32_at(&b, bin) as usize, b.len());
    assert_eq!(b.len() % 4, 0);
    golden(
        "house.glb.txt",
        &format!("bytes {}\nfnv64 {:016x}\n", b.len(), fnv64(&b)),
    );
}

#[test]
fn a_ramp_is_seen_above_its_floor() {
    let path = root().join("tests/fixtures/ramp/main.bimowl");
    let (p, d) = load(path.to_str().unwrap(), &FsLoader);
    let v = bimowl_glb::svg::write(&p.unwrap_or_else(|| panic!("{d:?}")), Some("B1"));
    assert!(v.svg.contains("B1/ramp/car"));
}
