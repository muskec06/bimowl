// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Plans, sections and elevations of works on tests/fixtures/refit and lower: areas of what is filled, by hand.

use bimowl_core::model::{Look, Point2, Project};
use bimowl_core::resolve::{FsLoader, Variant, load_with};
use bimowl_draw::set::{View, draw};
use bimowl_draw::works::Worked;
use bimowl_draw::{Drawing, Paper, Shape};

fn load(before: bool) -> Project {
    at("tests/fixtures/refit", before)
}

fn at(path: &str, before: bool) -> Project {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../{path}/main.bimowl");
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

/// A house that loses its upper storey: its levels, and the areas upright, by hand.
#[test]
fn upright_and_a_level_that_goes() {
    let path = "tests/fixtures/lower";
    let p = at(path, false);
    let g = bimowl_geom::build(&p);
    let w = Worked::of(&p, &g).expect("has works");
    assert_eq!(w.levels(&p, &g), ["L00", "RF", "RF-before"]);
    assert_eq!(w.upright(&p, &g).0, ["S1"]);
    let on = |v: View| draw(&p, &g, &v, &Paper::default()).expect("draws");
    // without the key
    let of = |d: &Drawing, l: &str| -> f64 {
        let all = d.prims.iter().filter(|x| x.layer == l);
        let all = all.filter_map(|x| match &x.shape {
            Shape::Hatch(r, _) if r.iter().all(|q| q.y > -500.0) => {
                let n = r.len();
                let two = (0..n).map(|i| r[i].x * r[(i + 1) % n].y - r[(i + 1) % n].x * r[i].y);
                Some(two.sum::<f64>().abs() / 2e6)
            }
            _ => None,
        });
        all.sum()
    };

    // a storey of 6.3 x 3.0, and the piece of the wall below that makes way for the window
    let d = on(View::WorksElevation(Look::parse("south").unwrap(), &w));
    near(of(&d, "A-DEMO-HATCH"), 6.3 * 3.0 + 1.2 * 1.4);
    near(of(&d, "A-NEWW-HATCH"), 0.0);
    // two walls and the roof, 5.0 long and 0.2 thick; the cut goes through the new window
    let d = on(View::WorksSection("S1", &w));
    near(
        of(&d, "A-DEMO-HATCH"),
        2.0 * 0.3 * 3.0 + 5.0 * 0.2 + 0.3 * 1.4,
    );
    // the level that is gone still has its height
    let says = |d: &Drawing, t: &str| {
        let mut all = d.prims.iter();
        all.any(|x| matches!(&x.shape, Shape::Text(_, _, s) if s.contains(t)))
    };
    assert!(says(&d, "RF +6.000") && says(&d, "RF +3.000"));
    assert!(says(&on(View::Works("RF-before", &w)), "RF +6.000"));

    // the kitchen is fitted, the sofa is not
    let d = on(View::Works("L00", &w));
    let has = |l: &str, id: &str| {
        let mut all = d.prims.iter().filter(|x| x.layer == l);
        all.any(|x| x.id.as_deref() == Some(id))
    };
    assert!(has("A-DEMO", "L00/piece/living.kitchen"));
    assert!(has("A-NEWW", "L00/piece/living.cook"));
    let sofa = |x: &bimowl_draw::Prim| x.id.as_ref().is_some_and(|i| i.ends_with("sofa"));
    assert!(!d.prims.iter().any(sofa));

    // the same from the state before
    let q = at(path, true);
    let h = bimowl_geom::build(&q);
    let u = Worked::of(&q, &h).expect("has works");
    for (a, b) in [
        (View::WorksSection("S1", &w), View::WorksSection("S1", &u)),
        (View::Works("RF-before", &w), View::Works("RF-before", &u)),
    ] {
        assert_eq!(on(a), draw(&q, &h, &b, &Paper::default()).unwrap());
    }
}
