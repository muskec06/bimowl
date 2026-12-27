// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan of the works on tests/fixtures/refit: areas of what is filled, by hand.

use bimowl_core::model::{Point2, Project};
use bimowl_core::resolve::{FsLoader, Variant, load_with};
use bimowl_draw::set::{View, draw};
use bimowl_draw::works::Worked;
use bimowl_draw::{Drawing, Paper, Shape};

fn load(before: bool) -> Project {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../tests/fixtures/refit/main.bimowl");
    let v = Variant {
        before,
        ..Variant::default()
    };
    load_with(&path, &FsLoader, &v).project.expect("resolves")
}

fn plan(p: &Project) -> Drawing {
    let g = bimowl_geom::build(p);
    let w = Worked::of(p, &g).expect("has works");
    assert_eq!(w.levels(p, &g), ["L00"]);
    draw(p, &g, &View::Works("L00", &w), &Paper::default()).expect("draws")
}

/// Filled area on a layer (m2), without the key under the plan.
fn filled(d: &Drawing, layer: &str) -> f64 {
    let area = |r: &[Point2]| {
        let n = r.len();
        let two = (0..n).map(|i| r[i].x * r[(i + 1) % n].y - r[(i + 1) % n].x * r[i].y);
        two.sum::<f64>().abs() / 2e6
    };
    let all = d.prims.iter().filter(|x| x.layer == layer);
    let all = all.filter_map(|x| match &x.shape {
        Shape::Hatch(r, _) if r.iter().all(|q| q.y > -200.0) => Some(area(r)),
        _ => None,
    });
    all.sum()
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} is not {b}");
}

#[test]
fn what_goes_is_yellow_and_what_is_new_red() {
    let d = plan(&load(false));
    // 7.7 and 4.8 long, 0.1 thick, a door in each; 2.4 out of the outer wall of 0.3
    let down = (7.7 + 4.8 - 2.0 * 0.9) * 0.1 + 2.4 * 0.3;
    near(filled(&d, "A-DEMO-HATCH"), down);
    let new = (8.7 + 3.775 - 2.0 * 0.9) * 0.15;
    near(filled(&d, "A-NEWW-HATCH"), new);
    // the outer walls without their openings at the cut: 3 windows, a door and the way out
    let outer = 9.3 * 8.3 - 8.7 * 7.7 - (3.0 * 1.2 + 1.1 + 2.4) * 0.3;
    near(filled(&d, "A-WALL-HATCH"), outer);
}

#[test]
fn both_states_give_the_same_plan() {
    assert_eq!(plan(&load(false)), plan(&load(true)));
}
