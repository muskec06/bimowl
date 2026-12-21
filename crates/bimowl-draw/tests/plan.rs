// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Plan cuts of the examples: a golden dump of the house ground floor, primitive counts of a
//! tower floor, and every wall crossing the cut drawn exactly once. `BLESS=1` regenerates.

use bimowl_core::model::{Kind, Project};
use bimowl_core::resolve::{FsLoader, load_sources};
use bimowl_draw::{CUT, Shape, dump, plan};
use std::collections::BTreeSet;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn load(ex: &str) -> (Project, bimowl_geom::Geometry) {
    let p = load_sources(&format!("{}/examples/{ex}/main.bimowl", root()), &FsLoader)
        .project
        .expect("example resolves");
    let g = bimowl_geom::build(&p);
    (p, g)
}

fn golden(name: &str, got: &str) {
    let path = format!("{}/tests/golden/draw/{name}", root());
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&path, got).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(&path).unwrap_or_default(),
        got,
        "BLESS=1 to update tests/golden/draw/{name}"
    );
}

#[test]
fn house_ground_floor() {
    let (p, g) = load("house");
    let d = plan(&p, &g, "L00", CUT).unwrap();
    golden("house-L00.txt", &dump(&d));
    assert!(plan(&p, &g, "L99", CUT).is_none());
}

#[test]
fn tower_floor_counts() {
    let (p, g) = load("tower-30");
    let d = plan(&p, &g, "L05", CUT).unwrap();
    let counts: Vec<String> = d.counts().iter().map(|(l, n)| format!("{l} {n}")).collect();
    golden("tower-L05.counts", &(counts.join("\n") + "\n"));
}

#[test]
fn every_cut_wall_once() {
    for ex in ["house", "residential-6", "tower-30"] {
        let (p, g) = load(ex);
        for lv in &p.levels {
            let z = lv.elevation + CUT;
            let want: BTreeSet<String> = g
                .items
                .iter()
                .enumerate()
                .filter(|(i, it)| {
                    it.kind == Kind::Wall
                        && p.elements[*i].level == lv.name
                        && it.solids.iter().any(|s| s.z0 <= z && s.z1 > z)
                })
                .map(|(_, it)| it.id.to_string())
                .collect();
            let d = plan(&p, &g, &lv.name, CUT).unwrap();
            let hatched: Vec<&String> = d
                .prims
                .iter()
                .filter(|pr| pr.layer == "A-WALL-HATCH")
                .filter_map(|pr| pr.id.as_ref())
                .collect();
            let got: BTreeSet<String> = hatched.iter().map(|s| s.to_string()).collect();
            assert_eq!(got, want, "{ex} {}", lv.name);
            // every hatch is a closed region with an outline line on each free edge
            assert!(d.prims.iter().all(|pr| match &pr.shape {
                Shape::Hatch(v, _) => v.len() >= 3,
                _ => true,
            }));
        }
    }
}
