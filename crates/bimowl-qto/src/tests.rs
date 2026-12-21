// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Hand-computed quantities of the house example.

use super::*;
use bimowl_core::resolve::{FsLoader, MemLoader, load};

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

/// Summary of a model given as text.
fn summed(src: &str) -> crate::summary::Summary {
    let l = bimowl_core::resolve::MemLoader([("m".to_string(), src.to_string())].into());
    let (p, d) = bimowl_core::resolve::load("m", &l);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    crate::summary::summary(&p, &g, &takeoff(&p, &g))
}

#[test]
fn facade_is_the_outside_above_ground() {
    let s = summed(
        "grid x A..C every 6000\ngrid y 1..2 every 5000\ntype wall W thickness 200 material concrete\n\
         type slab S thickness 200 material concrete\nlevel B at -3000 use t\nlevel L at 0 use t\n\
         level R at 3000 use r\nregion all within A/1 .. C/2\ntemplate r\n  slab S within all\n\
         template t\n  slab S within all\n  wall W loop all\n  wall W along B from 1 to 2\n  \
         space office within A/1 .. B/2\n",
    );
    // the basement and the wall between two rooms are not facade; the roof is not a floor
    close(Some(s.facade), 2.0 * (12.0 + 5.0) * 3.0);
    close(Some(s.gross), 2.0 * 60.0);
    close(Some(s.net), 2.0 * 30.0);
    assert_eq!(s.levels, 3);
}

#[test]
fn massing_side_by_side_has_no_facade_between() {
    let s = summed(
        "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0\nlevel R at 4000\n\
         massing shop within A/1 .. B/2 level L\nmassing office within B/1 .. C/2 level L\n",
    );
    close(Some(s.facade), 2.0 * (12.0 + 5.0) * 4.0);
    close(Some(s.gross), 60.0);
    close(Some(s.net), 0.0);
}

#[test]
fn a_balcony_is_not_floor_and_hides_no_facade() {
    let src = |balcony: &str| {
        format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\ntype wall W thickness 200 material concrete\n\
             type slab S thickness 200 material concrete\ntype slab P thickness 150 material concrete\n\
             level L at 0 use t\nlevel R at 3000 use r\nregion all within A/1 .. B/2\n\
             template r\n  slab S within all\ntemplate t\n  slab S within all\n  wall W loop all\n{balcony}"
        )
    };
    let (plain, with) = (
        summed(&src("")),
        summed(&src("  balcony P on 1 between A and B depth 1500\n")),
    );
    assert_eq!((plain.gross, plain.facade), (with.gross, with.facade));
    // 1500 from the outer face of the wall, which is 100 beyond the axis
    close(Some(with.balcony), 6.0 * 1.6);
}

#[test]
fn a_curtain_wall_counts_its_glass_and_mullions() {
    // 12 m on three axes, 3 m high, panels of 1500 at most, a door 1000 x 2100
    let src = "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
               type wall W thickness 150 material glass mullion 50 every 1500 spandrel 600\n\
               level R at 3000 use r\ntemplate r\ntemplate t\n  wall W along 1\n";
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let p = load("m.bimowl", &l).0.unwrap();
    let t = takeoff(&p, &bimowl_geom::build(&p));
    let w = &t.rows[0];
    // each half: 25 at the end, 4 panels to the axis; 9 mullions in all, 8 panels between them
    let clear = 12.0 - 9.0 * 0.05;
    // foot transom, transom under the spandrel, head transom
    close(w.get(Measure::GlassArea), clear * (3.0 - 0.6 - 2.0 * 0.05));
    close(w.get(Measure::MullionLength), 9.0 * 3.0 + 3.0 * clear);
    close(w.get(Measure::GrossSideArea), 12.0 * 3.0);
}
