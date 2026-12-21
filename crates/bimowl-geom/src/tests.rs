// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Hand-computed volumes and areas on the example buildings.

use super::*;
use bimowl_core::model::{Anchor, ElementData, ElementId, GridRef, ProjectBuilder};
use bimowl_core::resolve::{FsLoader, load};

fn example(name: &str) -> Project {
    let path = format!(
        "{}/../../examples/{name}/main.bimowl",
        env!("CARGO_MANIFEST_DIR")
    );
    let (p, d) = load(&path, &FsLoader);
    p.unwrap_or_else(|| panic!("{name} resolves: {d:?}"))
}

fn id(s: &str) -> ElementId {
    ElementId::parse(s).unwrap()
}

fn close(a: Mm, b: Mm) {
    assert!((a - b).abs() < 1e-3 * b.abs().max(1.0), "{a} != {b}");
}

#[test]
fn house_facade_wall_net_volume() {
    let g = build(&example("house"));
    let w = g.get(&id("L00/wall/1.A-C")).unwrap();
    // 9000 long, 300 thick, 2900 high, minus door 1000x2200 and window 1200x1400
    close(w.solids[0].volume(), 9000.0 * 300.0 * 2900.0);
    assert_eq!(w.voids.len(), 2);
    close(
        w.net_volume(),
        9000.0 * 300.0 * 2900.0 - 300.0 * (1000.0 * 2200.0 + 1200.0 * 1400.0),
    );
    assert_eq!(w.material, "masonry");
}

#[test]
fn house_slab_void_is_a_hole() {
    let g = build(&example("house"));
    let s = g.get(&id("L01/slab/A-1.C-3")).unwrap();
    close(
        s.solids[0].profile.area(),
        9000.0 * 8000.0 - 1100.0 * 3400.0,
    );
    close(s.solids[0].z1, 2900.0);
    close(s.solids[0].z0, 2700.0);
}

#[test]
fn house_stair_climbs_one_storey() {
    let g = build(&example("house"));
    let s = g.get(&id("L00/stair/stair")).unwrap();
    assert_eq!(s.solids.len(), 17); // 2900 / 175 → 17 risers
    close(s.solids.last().unwrap().z1, 2900.0);
}

#[test]
fn tower_has_geometry_for_every_element() {
    let p = example("tower-30");
    let g = build(&p);
    assert_eq!(g.items.len(), p.elements.len());
    assert!(g.items.iter().all(|i| !i.solids.is_empty()));
    let beam = g.get(&id("L05/beam/1.A-B")).unwrap();
    close(beam.solids[0].z1, p.level("L05").unwrap().elevation);
    close(beam.solids[0].volume(), 500.0 * 700.0 * 8100.0);
}

#[test]
fn rotated_column_corners() {
    let p = ProjectBuilder::new("r")
        .grid_x(&["A"], 0.0)
        .grid_y(&["1"], 0.0)
        .level("L00", 0.0)
        .column_type("C", 400.0, 200.0, "concrete")
        .column("L00", "C", Anchor::at(GridRef::new("A", "1")))
        .build();
    let mut p = p;
    if let ElementData::Column(c) = &mut p.elements[0].data {
        c.rotation = 90.0;
    }
    let g = build(&p);
    let Profile::Polygon { outer, .. } = &g.items[0].solids[0].profile else {
        panic!()
    };
    // 400 wide along x becomes 400 along y after a quarter turn
    let xs: Vec<Mm> = outer.iter().map(|p| p.x).collect();
    let ys: Vec<Mm> = outer.iter().map(|p| p.y).collect();
    close(xs.iter().cloned().fold(f64::MIN, f64::max), 100.0);
    close(ys.iter().cloned().fold(f64::MIN, f64::max), 200.0);
    close(g.items[0].solids[0].z1, TOP_STOREY);
}
