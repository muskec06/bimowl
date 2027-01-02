// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

/// One basement 32 x 20 m with a ramp along its north wall and a row of bays along the south one.
fn basement(extra: &str) -> (Project, Geometry) {
    let text = format!(
        "building \"B\"\ngrid x A..E every 8000\ngrid y 1..3 at 0 12000 20000\nlevel B1 at -3000\nlevel L00 at 0\nlevel L01 at 3000\n\
         type slab S25 thickness 250 material concrete\ntype wall W20 thickness 200 material concrete\n\
         type column C50 section 500x500 material concrete\n\
         override B1\n  slab S25 within A/1 .. E/3\n  wall W20 loop A/1 .. E/3 as r\n  ramp width 3500 from D/3+(0,-2500) to A/3+(4000,-2500) as car\n\
         {extra}\noverride L00\n  slab S25 within A/1 .. E/3\n  void within A/3+(4000,-4500) .. D/3+(0,-500) as car\n"
    );
    let l = load_sources(
        "m.bimowl",
        &MemLoader([("m.bimowl".to_string(), text)].into()),
    );
    assert!(l.project.is_some(), "{:?}", l.diags);
    let p = l.project.expect("a project");
    let g = bimowl_geom::build(&p);
    (p, g)
}

fn told(extra: &str) -> Vec<String> {
    let (p, g) = basement(extra);
    let origins = vec![("m.bimowl".to_string(), 1, 1); p.elements.len()];
    let all = warnings(&p, &g, &origins);
    all.into_iter().map(|d| format!("{d}")).collect()
}

const ROW: &str = "  parking along 1 from A to E aisle north as row\n";

#[test]
fn cars_come_down_the_ramp_into_every_bay() {
    let (p, g) = basement(ROW);
    let c = cars(&p, &g);
    assert_eq!(c.rows.len(), 1);
    assert_eq!(c.rows[0].bays.len(), 12);
    assert!(
        c.rows[0].bays.iter().all(|w| matches!(w, Way::In(_))),
        "{:?}",
        c.rows[0].bays
    );
    assert!(told(ROW).is_empty());
}

#[test]
fn a_walled_in_bay_is_named_alone() {
    let wall = "  wall W20 from D/1+(5100,100) to D/1+(5100,7000) to E/1+(-100,7000) as store\n";
    let said = told(&format!("{wall}{ROW}"));
    assert_eq!(
        said,
        [
            "m.bimowl:1:1 warning W0625 no car gets into 1 of 12 bays of B1/parking/row: 12\n  hint: walls close it off: leave a gap or an `opening` 2300 wide"
        ]
    );
}

#[test]
fn a_ramp_walled_in_at_its_foot_shuts_the_row() {
    let wall = "  wall W20 from A/3+(100,-5200) to D/3+(7900,-5200) as side\n  wall W20 from D/3+(3000,-5200) to D/3+(3000,-100) as end\n";
    let said = told(&format!("{wall}{ROW}"));
    assert_eq!(
        said,
        [
            "m.bimowl:1:1 warning W0625 no car gets into 12 of 12 bays of B1/parking/row: all\n  hint: B1/wall/end stands before the foot of B1/ramp/car: keep 5800 mm free there, 8000 where cars turn off"
        ]
    );
}

#[test]
fn a_ramp_too_narrow_shuts_the_level() {
    let (p, g) = basement(ROW);
    let mut q = p.clone();
    for e in &mut q.elements {
        if let ElementData::Ramp(r) = &mut e.data {
            r.width = 2000.0;
        }
    }
    let origins = vec![("m.bimowl".to_string(), 1, 1); q.elements.len()];
    let said = warnings(&q, &g, &origins);
    assert_eq!(said.len(), 1);
    assert_eq!(
        said[0].to_string(),
        "m.bimowl:1:1 warning W0625 no car gets to B1: 12 bays\n  hint: ramp B1/ramp/car is 2000 mm wide, a car needs 2200"
    );
}

/// A column 300 mm before one side of the car in a bay, just out of the bay.
#[test]
fn a_column_at_the_mouth_is_named_with_what_lacks() {
    let post = "  column C50 at C/1+(300,5400) as post\n";
    let said = told(&format!("{post}{ROW}"));
    assert_eq!(
        said,
        [
            "m.bimowl:1:1 warning W0625 no car gets into 1 of 12 bays of B1/parking/row: 7\n  hint: B1/column/post keeps a car out of bay 7; it lacks about 200 mm: tried without it, one turns in; move the row by `offset`, or the bay away from it"
        ]
    );
}

/// Two walls 2600 apart leave 400 on both sides of a car 1800 wide.
#[test]
fn a_door_needs_room() {
    let walls = "  wall W20 from C/1+(1000,100) to C/1+(1000,4000) as a\n  wall W20 from C/1+(3800,100) to C/1+(3800,4000) as b\n";
    let said = told(&format!("{walls}{ROW}"));
    assert_eq!(
        said,
        [
            "m.bimowl:1:1 warning W0627 no door of a car opens in bay 7 of B1/parking/row: 400 mm beside it, needs 500\n  hint: walls or columns stand close on both sides: wider bays (`size 2900x5000`), or no bay there"
        ]
    );
}

/// What is drawn is what was driven: it begins before the ramp, ends in the bay, and its corners touch
/// no wall and no other car.
#[test]
fn the_strip_drawn_runs_clear_into_the_bay() {
    let (p, g) = basement(ROW);
    let (_, worst) = worst(&p, &g, "B1");
    let w = worst.expect("a way");
    let end = w.cars[w.cars.len() - 1];
    let bay = ring(&g.items[w.row].solids[w.bay].profile);
    let m = Point2::new((end[0].x + end[2].x) / 2.0, (end[0].y + end[2].y) / 2.0);
    assert!(bimowl_geom::poly::inside(m, &bay));
    let things = standing(&g, "B1", -3000.0);
    for q in w.cars.iter().flatten() {
        assert!(
            !things.iter().any(|t| bimowl_geom::poly::inside(*q, &t.1)),
            "{q:?}"
        );
    }
}

/// A tree keeps a car off by its stem, not by the height at which its crown starts.
#[test]
fn cars_drive_between_trees() {
    let text = "building \"B\"\ngrid x A..E every 6000\ngrid y 1..2 every 8000\nlevel L00 at 0\nlevel L01 at 3000\n\
                site ground 3000 north 14000 south 8000\nsite street south width 7000\nsite trees south every 4500 height 5000 gap 2000\n\
                type slab S20 thickness 200 material concrete\n\
                override L00\n  slab S20 within A/1 .. E/2\n  parking along 2 from A to E aisle north offset 6000 as row\n";
    let l = load_sources(
        "m.bimowl",
        &MemLoader([("m.bimowl".to_string(), text.to_string())].into()),
    );
    let p = l.project.expect("a project");
    let g = bimowl_geom::build(&p);
    assert!(bimowl_geom::site::trees(&p).len() > 3);
    let c = cars(&p, &g);
    assert!(
        c.rows[0].bays.iter().all(|w| !w.lost()),
        "{:?}",
        c.rows[0].bays
    );
}

/// Where not one bay of a row is reached, the foot of the ramp is named, not the aisle.
#[test]
fn a_ramp_that_ends_by_a_wall_is_named() {
    let said = told(&format!(
        "  wall W20 from D/1+(4700,12000) to D/3+(4700,0) as near\n{ROW}"
    ));
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("12 of 12 bays"), "{said:?}");
    assert!(
        said[0].contains("stands before the foot of B1/ramp/car"),
        "{said:?}"
    );
}

#[test]
fn rows_are_laid_out_round_the_ramp() {
    let (p, g) = basement("  column C50 at B..D/2\n");
    let plans = lay::lay(&p, &g, "B1");
    let best = plans.first().expect("a plan");
    // by hand one row along the south wall: 12
    assert!(best.bays >= 12, "{best:?}");
    assert_eq!(best.bays, best.rows.iter().map(|r| r.bays).sum::<usize>());
    // not where no car comes down
    let (p, g) = basement("  wall W20 along D from 1 to 3\n  wall W20 along 2 from A to D\n");
    let all = lay::lay(&p, &g, "L01");
    assert!(all.is_empty(), "{all:?}");
}

#[test]
fn what_stands_before_the_foot_of_a_ramp_is_named() {
    let all = told(&format!(
        "{ROW}  wall W20 along D from 2 to 3 offset 2500 as shut\n"
    ));
    assert!(
        all[0].contains("B1/wall/shut stands before the foot of B1/ramp/car"),
        "{all:?}"
    );
}
