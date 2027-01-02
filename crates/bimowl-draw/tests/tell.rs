// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Sheets in words: they agree with the drawing, and are never long.

use bimowl_core::model::Project;
use bimowl_core::resolve::{FsLoader, load_sources};
use bimowl_draw::{Paper, Shape, room, tell};
use bimowl_geom::Geometry;

fn load(path: &str) -> (Project, Geometry) {
    let path = format!("{}/../../{path}/main.bimowl", env!("CARGO_MANIFEST_DIR"));
    let p = load_sources(&path, &FsLoader).project.expect("resolves");
    let g = bimowl_geom::build(&p);
    (p, g)
}

/// By hand from the sheet: the kitchen turns the corner of the walls A and B.
#[test]
fn a_kitchen_by_its_walls() {
    let (p, g) = load("examples/villa");
    let t = tell::room(&p, &g, "villa.kitchen");
    assert_eq!(t.len(), 6, "{t:?}");
    assert!(
        t[0].starts_with("L00 villa.kitchen - 25.92 m2, 4848 x 5348, 2840 high, floor oak-boards")
    );
    for (i, w) in [
        "A north, 4848 long, 2840 high: 2148-4848 corner-kitchen, 900 high; points: socket x2 1100 at 2798, hot 550 at 3122, waste 500 at 3198, water 550 at 3272, socket x2 1100 at 4048",
        "B east, 5348 long, 2840 high: 0-1800 corner-kitchen, 900 high; 1800-3600 window W18, 1300 high at 1000; 2100-3300 R12, 600 high at 120; points: socket x2 1100 at 600, power 300 at 1200",
        "C south, 4848 long, 2840 high: 598-4198 door SLIDE to outside, 2400 high; points: switch 1100 at 4348, socket 300 at 4348",
        "D west, 5348 long, 2840 high: 848-4448 opening to villa.living, 2500 high; points: socket x2 300 at 4898",
        "not at a wall: table 1600x900 (1974 from west, 1874 from south), 4 x chair 450x520, pendant 450x450 (2199 from west, 2449 from south)",
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(t[i + 1], *w);
    }
    // the sizes on the sheet are the differences of those places
    let sheet = room::sheets(&p, &g, &["villa.kitchen".into()], &Paper::ALL[1]);
    let prims = sheet.iter().flat_map(|(_, d)| &d.prims);
    let dims: Vec<String> = prims
        .filter_map(|x| match &x.shape {
            Shape::Dim(a, b, ..) => {
                Some(format!("{:.0}", (b.x - a.x).abs().max((b.y - a.y).abs())))
            }
            _ => None,
        })
        .collect();
    for size in [
        "2148", "2700", "1800", "1748", "598", "3600", "650", "848", "900",
    ] {
        assert!(dims.iter().any(|d| d == size), "{size} in {dims:?}");
    }
}

#[test]
fn a_plan_by_its_rooms() {
    let (p, g) = load("examples/house");
    let t = tell::plan(&p, &g, "L00");
    assert_eq!(t.len(), 4, "{t:?}");
    assert!(
        t[0].contains("3 rooms, 3 doors, 6 windows, stair to L01 (north)"),
        "{}",
        t[0]
    );
    let kitchen = t.iter().find(|l| l.starts_with("kitchen")).unwrap();
    assert!(
        kitchen.ends_with(
            "south-east - north: bath B-2.C-3; south: window 1200; west: living A-1.B-3 (door 800)"
        ),
        "{kitchen}"
    );
    assert!(tell::plan(&p, &g, "L7").is_empty() && tell::room(&p, &g, "sauna").is_empty());
    // a door to a shaft, and one to a room nobody drew
    let (p, g) = load("examples/office");
    let t = tell::plan(&p, &g, "L00").join("\n");
    assert!(t.contains("east: shaft riser (door 900)"), "{t}");
}

/// Homes and uses instead of thirty rooms, rooms that are the same once.
#[test]
fn many_rooms_are_few_lines() {
    let (p, g) = load("examples/bend");
    let t = tell::plan(&p, &g, "L01");
    assert_eq!(t.len(), 7, "{t:?}");
    assert!(
        t[2].starts_with("flat-4 (3+1), ") && t[2].ends_with("beside flat-3, flat-5"),
        "{}",
        t[2]
    );
    let (p, g) = load("examples/school");
    let t = tell::plan(&p, &g, "L00");
    assert!(
        t.iter()
            .any(|l| l.starts_with("10 classroom, 487.56 m2: c1 48.21 south-west"))
    );
    let (p, g) = load("examples/residential-6");
    let t = tell::room(&p, &g, "bath");
    assert!(
        t.iter().any(|l| l.starts_with("the same: L02/flat-1.bath")),
        "{t:?}"
    );
    assert_eq!(t.last().unwrap(), "others that differ: L01/flat-3.bath");
}

/// No straight wall, a slope over it, a turned wing: words all the same, at most fifteen lines.
#[test]
fn rooms_of_every_shape() {
    for path in ["guggenheim", "loft", "wing", "round", "slope", "leaning"] {
        let (p, g) = load(&format!("tests/fixtures/{path}"));
        for l in &p.levels {
            let t = tell::plan(&p, &g, &l.name);
            assert!((1..=tell::MOST).contains(&t.len()), "{path} {}", l.name);
        }
        for w in p.room_words() {
            let t = tell::room(&p, &g, w);
            assert!((1..=tell::MOST).contains(&t.len()), "{path} {w}: {t:?}");
            assert!(
                t.iter().all(|l| !l.contains("NaN") && l.len() < 900),
                "{t:?}"
            );
        }
    }
}
