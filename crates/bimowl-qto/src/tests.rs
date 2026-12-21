// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Hand-computed quantities of the house example.

use super::*;
use bimowl_core::resolve::{FsLoader, load};

fn house() -> (Project, Takeoff) {
    let path = format!(
        "{}/../../examples/house/main.bimowl",
        env!("CARGO_MANIFEST_DIR")
    );
    let (p, d) = load(&path, &FsLoader);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let t = takeoff(&p, &bimowl_geom::build(&p));
    (p, t)
}

fn row<'a>(t: &'a Takeoff, id: &str) -> &'a Row {
    t.rows.iter().find(|r| r.id.as_str() == id).unwrap()
}

fn close(a: Option<f64>, b: f64) {
    let a = a.unwrap();
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

#[test]
fn facade_wall_quantities() {
    let (_, t) = house();
    let w = row(&t, "L00/wall/1.A-C");
    // 9000 + 2 x 150 at the L corners, 2.9 high, door 1.0x2.2 and window 1.2x1.4
    close(w.get(Measure::Length), 9.3);
    close(w.get(Measure::Height), 2.9);
    close(w.get(Measure::GrossSideArea), 9.3 * 2.9);
    close(w.get(Measure::NetSideArea), 9.3 * 2.9 - 2.2 - 1.68);
    close(w.get(Measure::Volume), (9.3 * 2.9 - 2.2 - 1.68) * 0.3);
    assert_eq!(w.type_name, "W30");
}

#[test]
fn slab_with_stair_void() {
    let (_, t) = house();
    let s = row(&t, "L01/slab/A-1.C-3");
    close(s.get(Measure::Area), 9.0 * 8.0 - 1.1 * 3.4);
    close(s.get(Measure::Perimeter), 34.0);
    close(s.get(Measure::Volume), (9.0 * 8.0 - 1.1 * 3.4) * 0.2);
}

#[test]
fn a_room_counts_with_its_flat() {
    let src = "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
               region flat within A/1 .. B/2\ntemplate t\n  space flat within flat\n  \
               rooms in flat along x: bath 2000, hall rest\n";
    let l = bimowl_core::resolve::MemLoader([("m".to_string(), src.to_string())].into());
    let (p, d) = bimowl_core::resolve::load("m", &l);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let t = takeoff(&p, &bimowl_geom::build(&p));
    let area = |hit: &dyn Fn(&Row) -> bool| -> f64 {
        t.outer(hit).filter_map(|r| r.get(Measure::Area)).sum()
    };
    close(Some(area(&|r| r.kind == Kind::Space)), 30.0);
    close(Some(area(&|r| r.type_name == "bath")), 10.0);
}

#[test]
fn totals_are_sums_of_rows() {
    let (p, t) = house();
    let by_type = t.by_type();
    let walls: f64 = t
        .rows
        .iter()
        .filter(|r| r.kind == Kind::Wall)
        .map(|r| r.get(Measure::Volume).unwrap())
        .sum();
    let typed: f64 = by_type
        .iter()
        .filter(|((k, _), _)| *k == Kind::Wall)
        .map(|(_, v)| v.q[&Measure::Volume])
        .sum();
    assert!((walls - typed).abs() < 1e-9);
    let n: usize = t.by_level(&p).iter().map(|(_, v)| v.elements).sum();
    assert_eq!(n, p.elements.len());
    // heights are not summed
    assert!(
        by_type
            .iter()
            .all(|(_, v)| !v.q.contains_key(&Measure::Height))
    );
    // doors: area by type
    let d100 = by_type
        .iter()
        .find(|((k, n), _)| *k == Kind::Door && n == "D100")
        .unwrap();
    let per = d100.1.q[&Measure::Area] / d100.1.q[&Measure::Count];
    assert!((per - 2.2).abs() < 1e-9);
}
