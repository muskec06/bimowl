// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The walls of a room from inside: which rooms, which sizes, what is drawn once.

use bimowl_core::model::Project;
use bimowl_core::resolve::{FsLoader, load_sources};
use bimowl_draw::room::{JOINTS, sheets};
use bimowl_draw::{Drawing, Paper, Shape, svg};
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

/// A round wall is not unrolled: how wide the room is, and no view of a piece of the circle.
#[test]
fn a_round_room_has_its_width() {
    let t = texts(&of("tests/fixtures/guggenheim", "L01/B-5", &Paper::ALL[2]));
    assert!(!t.iter().any(|x| x == "A"), "{t:?}");
    assert!(t.iter().any(|x| x.contains("thannhauser")), "{t:?}");
}
