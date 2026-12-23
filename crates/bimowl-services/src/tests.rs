// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Distances and overlaps computed by hand on small plans.

use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

/// Two storeys; the riser stands at x 0..500, y 0..500.
const HOUSE: &str = r#"building "Wet"
grid x A B C at 0 5000 10000
grid y 1 2 3 at 0 4000 8000
type slab S20 thickness 200 material concrete
levels L00..L01 from 0 step 3000 use typical
region riser within A/1 .. A/1+(500,500)
shaft riser within riser levels L00..L01 for water, drain
needs bath, wc water, drain
template typical
  slab S20 within A/1 .. C/3
"#;

fn load(src: &str) -> (Project, Geometry, Vec<(String, u32, u32)>) {
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let loaded = load_sources("m.bimowl", &l);
    let p = loaded
        .project
        .unwrap_or_else(|| panic!("{:?}", loaded.diags));
    let g = bimowl_geom::build(&p);
    (p, g, loaded.origins)
}

fn found(rules: &str, l00: &str, l01: &str) -> Vec<String> {
    let src = format!("{rules}\n{HOUSE}override L00\n  {l00}\noverride L01\n  {l01}\n");
    let (p, g, o) = load(&src);
    let all = warnings(&p, &g, &o).into_iter();
    all.map(|d| format!("{} {}", d.code, d.message)).collect()
}

fn rect(x0: Mm, y0: Mm, x1: Mm, y1: Mm) -> Vec<Point2> {
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
        .map(|(x, y)| Point2::new(x, y))
        .to_vec()
}

#[test]
fn distances_by_hand() {
    let a = rect(0.0, 0.0, 500.0, 500.0);
    // beside, across a corner (3-4-5), touching, inside, crossing without a corner inside
    for (b, want) in [
        (rect(2500.0, 100.0, 3000.0, 400.0), 2000.0),
        (rect(3500.0, 4500.0, 4000.0, 5000.0), 5000.0),
        (rect(500.0, 0.0, 900.0, 500.0), 0.0),
        (rect(100.0, 100.0, 200.0, 200.0), 0.0),
        (rect(-100.0, 200.0, 900.0, 300.0), 0.0),
    ] {
        assert!((distance(&a, &b) - want).abs() < 1e-6, "{b:?}");
        assert!((distance(&b, &a) - want).abs() < 1e-6, "{b:?}");
    }
}

#[test]
fn shared_area_by_hand() {
    // an L of 3 m² and a square in its notch, then one over both legs
    let l: Vec<Point2> = [(0, 0), (2, 0), (2, 1), (1, 1), (1, 2), (0, 2)]
        .map(|(x, y)| Point2::new(f64::from(x) * 1000.0, f64::from(y) * 1000.0))
        .to_vec();
    let turned: Vec<Point2> = l.iter().rev().copied().collect();
    for l in [&l, &turned] {
        assert!(shared(l, &rect(1000.0, 1000.0, 2000.0, 2000.0)) < 1.0);
        assert!((shared(l, &rect(500.0, 500.0, 1500.0, 1500.0)) - 750_000.0).abs() < 1.0);
        assert!((shared(l, l) - 3_000_000.0).abs() < 1.0);
    }
}

#[test]
fn a_room_too_far_is_one_warning() {
    let far = "space bath within A/1+(3500,4500) .. C/3 as b";
    // no limit without the rule
    assert_eq!(found("", far, "space office within A/1 .. C/3"), [""; 0]);
    let limit = "rule room shaft max 4999";
    assert_eq!(
        found(limit, far, "space office within A/1 .. C/3"),
        ["W0530 L00/space/b is 5000 mm from riser, the nearest shaft for water, drain (max 4999)"]
    );
    let enough = "rule room shaft max 5000";
    assert_eq!(
        found(enough, far, "space office within A/1 .. C/3"),
        [""; 0]
    );
    // a line for one medium goes before the one for all
    let drain = "rule room shaft max 9000\nrule room shaft max 3000 for drain";
    assert_eq!(
        found(drain, far, "space office within A/1 .. C/3"),
        ["W0530 L00/space/b is 5000 mm from riser, the nearest shaft for drain (max 3000)"]
    );
}

#[test]
fn a_missing_medium_is_one_warning() {
    let bath = "space bath within A/1 .. B/2 as b";
    let gas = "needs kitchen gas";
    assert_eq!(
        found(
            gas,
            "space kitchen within B/1 .. C/2 as k",
            "space kitchen within B/1 .. C/2 as k"
        ),
        ["W0530 no shaft for gas: 2 rooms need it, first L00/space/k"]
    );
    let src = HOUSE.replace("levels L00..L01 for", "levels L01..L02 for");
    let src = src.replace("levels L00..L01 from", "levels L00..L02 from");
    let (p, g, o) = load(&format!("{src}override L00..L01\n  {bath}\n"));
    let all: Vec<String> = warnings(&p, &g, &o)
        .into_iter()
        .map(|d| d.message)
        .collect();
    assert_eq!(
        all,
        ["no shaft for water, drain on L00: L00/space/b needs it"]
    );
}

#[test]
fn wet_over_dry_and_beside_wet() {
    let rule = "rule wet over not bedroom, living";
    let bed = "space bedroom within A/1 .. B/2 as bed";
    assert_eq!(
        found(rule, bed, "space bath within A/1 .. B/2 as b"),
        ["W0531 wet room L01/space/b lies over L00/space/bed"]
    );
    // side by side, and over a use the rule does not name
    assert_eq!(
        found(rule, bed, "space bath within B/1 .. C/2 as b"),
        [""; 0]
    );
    let hall = "space hall within A/1 .. B/2 as hall";
    assert_eq!(
        found(rule, hall, "space bath within A/1 .. B/2 as b"),
        [""; 0]
    );
    let of = |up: &str| {
        let (l0, l1) = ("space bath within A/1 .. B/2 as b", up);
        let (p, g, _) = load(&format!(
            "{HOUSE}override L00\n  {l0}\noverride L01\n  {l1}\n"
        ));
        rooms(&p, &g)
            .iter()
            .map(|r| r.unstacked)
            .collect::<Vec<_>>()
    };
    assert_eq!(of("space wc within A/1 .. B/2 as w"), [false, false]);
    assert_eq!(of("space wc within B/1 .. C/2 as w"), [false, true]);
}
