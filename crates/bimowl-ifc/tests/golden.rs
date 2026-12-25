// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Golden IFC of the house; regenerate with `BLESS=1 cargo test -p bimowl-ifc`.

use bimowl_core::resolve::{FsLoader, load};
use std::fs;
use std::path::Path;

fn house() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (p, d) = load(
        root.join("examples/house/main.bimowl").to_str().unwrap(),
        &FsLoader,
    );
    bimowl_ifc::write(&p.unwrap_or_else(|| panic!("{d:?}")), "house.ifc")
}

#[test]
fn house_matches_golden_and_is_deterministic() {
    let got = house();
    assert_eq!(got, house(), "two runs differ");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden/ifc/house.ifc");
    if std::env::var_os("BLESS").is_some() {
        fs::write(&path, &got).unwrap();
    }
    assert_eq!(
        fs::read_to_string(&path).unwrap_or_default(),
        got,
        "BLESS=1 to update"
    );
}

/// Each car is one transport element of kind elevator, with the persons and the size of its type.
#[test]
fn lifts_are_transport_elements() {
    let main = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/round-tower/main.bimowl"
    );
    let (p, _) = load(main, &FsLoader);
    let text = bimowl_ifc::write(&p.expect("example resolves"), "round-tower.ifc");
    let count = |what: &str| text.lines().filter(|l| l.contains(what)).count();
    assert_eq!(count("=IFCTRANSPORTELEMENT("), 4);
    assert_eq!(count("=IFCTRANSPORTELEMENTTYPE("), 1);
    assert!(count("'CapacityPeople',$,IFCCOUNTMEASURE(21") >= 1);
    // a door on each of the twenty levels, for each car
    let doors = |l: &&str| l.contains("=IFCDOOR(") && l.contains("SLIDING");
    assert_eq!(text.lines().filter(doors).count(), 80);
}
