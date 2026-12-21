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
