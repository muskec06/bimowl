// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The walls of a room from inside: which rooms, which sizes, what is drawn once.

use bimowl_core::model::Project;
use bimowl_core::resolve::{FsLoader, MemLoader, load_sources};
use bimowl_draw::room::{JOINTS, sheets};
use bimowl_draw::{Drawing, Paper, Shape, labels, svg};
use bimowl_geom::Geometry;

fn load(path: &str) -> (Project, Geometry) {
    let path = format!("{}/../../{path}/main.bimowl", env!("CARGO_MANIFEST_DIR"));
    let p = load_sources(&path, &FsLoader).project.expect("resolves");
    let g = bimowl_geom::build(&p);
    (p, g)
}

fn of(path: &str, room: &str, largest: &Paper) -> Vec<(String, Drawing)> {
    let (p, g) = load(path);
    sheets(&p, &g, &[room.to_string()], largest)
}

fn texts(sheets: &[(String, Drawing)]) -> Vec<String> {
    let prims = sheets.iter().flat_map(|(_, d)| &d.prims);
    let text = prims.filter_map(|p| match &p.shape {
        Shape::Text(_, _, t) => Some(t.clone()),
        Shape::Dim(a, b, ..) => {
            let (x, y) = (b.x - a.x, b.y - a.y);
            Some(format!("{:.0}", (x * x + y * y).sqrt()))
        }
        _ => None,
    });
    text.collect()
}

/// By hand: 4500 and 4000 between axes less half of the walls, 2700 high, sills of 900 and 1500.
#[test]
fn sizes_are_those_of_the_model() {
    let house = of("examples/house", "L00/kitchen", &Paper::ALL[0]);
    assert!(house.iter().all(|(_, d)| svg::scale(d) <= 25.0));
    let t = texts(&house);
    for size in ["4250", "3800", "2700", "900", "1500"] {
        assert!(t.iter().any(|x| x == size), "{size} in {t:?}");
    }
    // a mark in the plan and one under the view, for each of four walls
    for mark in ["A", "B", "C", "D"] {
        assert_eq!(t.iter().filter(|x| *x == mark).count(), 2, "{mark}");
    }

    // 1800 x 1300 over a sill of 1000, the worktop at 900
    let t = texts(&of("examples/villa", "villa.kitchen", &Paper::ALL[1]));
    for size in ["4848", "5348", "2900", "1800", "1300", "1000", "900"] {
        assert!(t.iter().any(|x| x == size), "{size} in {t:?}");
    }
}

#[test]
fn joints_only_where_there_are_tiles() {
    let joints = |room: &str| {
        let s = of("examples/villa", room, &Paper::ALL[0]);
        let prims = s.iter().flat_map(|(_, d)| &d.prims);
        prims.filter(|p| p.layer == JOINTS).count()
    };
    assert!(joints("villa.bath") > 10);
    assert_eq!(joints("villa.kitchen"), 0);
}

/// Equal rooms of several storeys are one drawing that names them.
#[test]
fn equal_rooms_are_drawn_once() {
    let wing = of("tests/fixtures/wing", "bedroom", &Paper::ALL[0]);
    assert!(wing.iter().all(|(n, _)| n.starts_with("room-L00-")));
    let t = texts(&wing);
    assert!(t.iter().any(|x| x == "the same: L01 flat.bedroom"), "{t:?}");
}

/// The wall under a roof has the shape of the roof, and the room ends at its face.
#[test]
fn a_gable_from_inside() {
    let t = texts(&of("tests/fixtures/loft", "loft", &Paper::ALL[0]));
    assert!(t.iter().any(|x| x == "7800"), "{t:?}");
}

/// Sizes of a sheet as numbers.
fn sizes(d: &Drawing) -> Vec<i64> {
    let dims = d.prims.iter().filter_map(|p| match &p.shape {
        Shape::Dim(a, b, ..) => Some((b.x - a.x, b.y - a.y)),
        _ => None,
    });
    dims.map(|(x, y)| (x * x + y * y).sqrt().round() as i64)
        .collect()
}

/// By hand: the L of 2700 x 1800 is 600 deep and stands in the corner, the doors to the garden begin 650 from D,
/// the window behind the 1800 of the worktop. The radiator of 1200 has the middle of the window: 1748 + 900 - 600.
#[test]
fn the_plan_has_sizes_of_what_stands_there() {
    let s = of("examples/villa", "villa.kitchen", &Paper::ALL[0]);
    let plan = sizes(&s[0].1);
    for row in [
        &[2148, 2100, 600][..],
        &[650, 3600, 598],
        &[2048, 1200, 300],
        &[300, 1200, 600],
        &[1748, 1800, 1800],
        &[848, 3600, 900],
    ] {
        assert!(plan.windows(3).any(|w| w == row), "{row:?} in {plan:?}");
    }
    // the plan is too large for A3, the walls are not smaller for that
    let scales: Vec<f64> = s.iter().map(|(_, d)| svg::scale(d)).collect();
    assert_eq!(scales[0], 50.0);
    assert!(scales[1..].iter().all(|n| *n == 25.0), "{scales:?}");
}

/// A round wall is one wall, as long as its face: 2 x 3.14159 x 6425 = 40370, in parts at 1:25; the door of 900 in
/// the middle of it is 895 wide there.
#[test]
fn a_round_room_is_unrolled() {
    let s = of("tests/fixtures/round", "gallery", &Paper::ALL[0]);
    let t = texts(&s);
    for x in ["A", "1/5", "5/5", "12849", "2100"] {
        assert!(t.iter().any(|y| y == x), "{x} in {t:?}");
    }
    assert!(!t.iter().any(|x| x == "B"), "{t:?}");
    let parts = s[1..].iter().map(|(_, d)| sizes(d));
    // the longest size of each part is the part
    let long: i64 = parts.map(|v| v.into_iter().max().unwrap()).sum();
    assert!((long - 40370).abs() < 6, "{long}");

    let t = texts(&of("tests/fixtures/guggenheim", "L01/B-5", &Paper::ALL[2]));
    assert!(t.iter().any(|x| x == "A"), "{t:?}");
    assert!(t.iter().any(|x| x.contains("thannhauser")), "{t:?}");
}

/// Walls that lean 600 on their 3000: a window of 1200 along the wall is 1177 high, and one hole, not its slices.
#[test]
fn a_window_in_a_leaning_wall_is_whole() {
    let path = format!(
        "{}/../../tests/fixtures/leaning/main.bimowl",
        env!("CARGO_MANIFEST_DIR")
    );
    let src = std::fs::read_to_string(path).unwrap();
    let rooms = "  space living within A/1 .. B/2 as pav\n\
                 \x20 space living circle C/1+(0,3000) radius 2500 as cone\ntemplate roof";
    let src = src.replace("template roof", rooms);
    let l = MemLoader([("m.bimowl".to_string(), src)].into());
    let p = load_sources("m.bimowl", &l).project.unwrap();
    let g = bimowl_geom::build(&p);
    let s = sheets(&p, &g, &["pav".to_string()], &Paper::ALL[0]);
    let all: Vec<i64> = s.iter().flat_map(|(_, d)| sizes(d)).collect();
    let row = [900, 1177, 723];
    assert!(all.windows(3).any(|w| w == row), "{all:?}");
    assert!(all.iter().all(|x| *x > 700), "{all:?}");
    // a cone is one round wall
    let s = sheets(&p, &g, &["cone".to_string()], &Paper::ALL[0]);
    assert!(texts(&s).iter().all(|x| x != "B"));
}

/// No size, mark or name of a room lies on another.
#[test]
fn nothing_lies_on_another() {
    let most = &Paper::ALL[0];
    for (path, room) in [
        ("examples/villa", "villa.kitchen"),
        ("examples/villa", "L01/villa.bath"),
        ("examples/villa", "L01/villa.ensuite"),
        ("tests/fixtures/flat", "kitchen"),
        ("tests/fixtures/flat", "bath"),
        ("tests/fixtures/round", "L00/hall"),
        ("tests/fixtures/round", "gallery"),
    ] {
        for (name, d) in of(path, room, most) {
            let hits = labels::collisions(&d);
            assert!(hits.is_empty(), "{path} {name}: {hits:?}");
        }
    }
}

/// Heights of points are on the walls, the signs in the plan and a legend; by hand: a basin has water at 550
/// and a drain at 500, taps of a shower are at 1100, of a toilet at 200 and 180.
#[test]
fn points_have_signs_and_heights() {
    let s = of("examples/villa", "L01/villa.ensuite", &Paper::ALL[0]);
    let t = texts(&s);
    for x in [
        "550",
        "500",
        "1100",
        "1900",
        "200",
        "180",
        "cold water",
        "drain",
    ] {
        assert!(t.iter().any(|y| y == x), "{x} in {t:?}");
    }
    // basin, shower and toilet: once in the plan, once on a wall, once in the legend
    let circles = |layer: &str| {
        let prims = s.iter().flat_map(|(_, d)| &d.prims);
        prims
            .filter(|p| p.layer == layer && matches!(p.shape, Shape::Circle(..)))
            .count()
    };
    assert_eq!(circles("P-DOMW"), 2 * 5 + 2);
    // two circles each; that of the shower is in the floor, on no wall
    assert_eq!(circles("P-SANR"), 2 * (3 + 2 + 1));
}
