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

/// Points for fitters are written with their class in a model with a `points` line, and only there.
#[test]
fn points_are_outlets_fittings_and_fixtures() {
    let of = |path: &str| {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let (p, _) = load(&format!("{root}/{path}/main.bimowl"), &FsLoader);
        bimowl_ifc::write(&p.expect("resolves"), "x.ifc")
    };
    let villa = of("examples/villa");
    let count = |what: &str| villa.lines().filter(|l| l.contains(what)).count();
    // two baths, a wc, a laundry and a kitchen: 11 cold, 6 hot, 11 drains
    // and the manifold of the warm floor
    assert_eq!(count("=IFCPIPEFITTING("), 29);
    assert_eq!(count(",.ENTRY.);"), 11);
    assert_eq!(count("=IFCJUNCTIONBOX("), 1);
    assert!(count("=IFCOUTLET(") > 20 && count(",.DATAOUTLET.);") == 5);
    assert!(villa.contains("'socket x2',"));
    assert!(!of("tests/fixtures/flat").contains("=IFCOUTLET("));
}

/// A model with a board has a system for it, and a circuit of it for each of `bimowl circuits`.
#[test]
fn circuits_hold_their_points() {
    let of = |path: &str| {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let (p, _) = load(&format!("{root}/{path}/main.bimowl"), &FsLoader);
        bimowl_ifc::write(&p.expect("resolves"), "x.ifc")
    };
    let villa = of("examples/villa");
    let line = |what: &str| villa.lines().find(|l| l.contains(what)).expect("a line");
    let count = |what: &str| villa.lines().filter(|l| l.contains(what)).count();
    assert_eq!(count("=IFCDISTRIBUTIONCIRCUIT("), 18);
    assert_eq!(count(",.LIGHTING.);"), 7);
    let board = line("'board',$,.ELECTRICAL.);");
    let id = board.split('=').next().unwrap();
    let parts = line(&format!(",$,$,$,{id},("));
    assert!(parts.contains("IFCRELAGGREGATES") && parts.matches('#').count() == 1 + 1 + 18);
    // two lights and their switches, the circuit and the line itself
    let first = line("=IFCDISTRIBUTIONCIRCUIT(");
    let id = first.split('=').next().unwrap();
    let on = line(&format!(",$,{id});"));
    assert!(on.contains("IFCRELASSIGNSTOGROUP") && on.matches('#').count() >= 6);
    assert!(!of("tests/fixtures/flat").contains("DISTRIBUTIONCIRCUIT"));
}
