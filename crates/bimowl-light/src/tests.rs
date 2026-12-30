// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

#[test]
fn straight_light_as_in_books() {
    // two sides of a cube, and two squares half as far apart as they are wide
    assert!((straight(1.0, 1.0, 1.0) - 0.1998).abs() < 0.0005);
    assert!((straight(2.0, 2.0, 1.0) - 0.4153).abs() < 0.0005);
    // a hall 100 times as wide as high: 0.9804 by the formula for it
    assert!((straight(100.0, 100.0, 1.0) - 0.9804).abs() < 0.002);
}

#[test]
fn colours_give_light_back() {
    assert!((gives_back([255; 3]) - 1.0).abs() < 1e-9);
    assert_eq!(gives_back([0; 3]), 0.0);
    // the middle grey of a screen
    assert!((gives_back([188; 3]) - 0.5029).abs() < 0.001);
}

#[test]
fn light_from_wall_to_wall() {
    // black walls: only what comes straight
    let dark = used(1.0, 4.0, 1.0, [0.0; 3]);
    assert!((dark - 0.1998).abs() < 0.0005);
    // where nothing swallows light but the table, all of it comes there
    let white = used(1.0, 4.0, 1.0, [1.0, 1.0, 0.0]);
    assert!((white - 1.0).abs() < 1e-6, "{white}");
    // brighter walls help a narrow room more than a wide one
    let gain = |a: f64| used(a, 4.0 * a.sqrt(), 1.0, BACK) / used(a, 4.0 * a.sqrt(), 1.0, [0.0; 3]);
    assert!(gain(1.0) > gain(25.0));
}

#[test]
fn an_office_and_a_living_room() {
    let src = |finish: &str| {
        format!(
            r#"building "Light"
grid x A B C at 0 5200 10400
grid y 1 2 at 0 6200
level L00 at 0
level L01 at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
{finish}
override L00..L01
  slab S20 within A/1 .. C/2
override L00
  wall W20 loop A/1 C/1 C/2 A/2 as ring
  wall W20 along B from 1 to 2 as b
  space office within A/1 .. B/2 as office
  space living within B/1 .. C/2 as living
"#
        )
    };
    let read = |finish: &str| {
        let l = load_sources(
            "m.bimowl",
            &MemLoader([("m.bimowl".into(), src(finish))].into()),
        );
        let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
        rooms(&p, &bimowl_geom::build(&p))
    };
    // 5000 x 6000 between the walls, 2800 high: one light of the usual kind
    let all = read("");
    assert_eq!(all.len(), 2);
    let r = &all[0];
    assert!((r.area - 30.0).abs() < 1e-9, "{}", r.area);
    assert_eq!((r.over, r.lights, r.lumens), (2050.0, 1, 1500.0));
    // worked out apart from this: the formula for two rectangles, 0.5093, and three equations
    assert!((r.used - 0.70274).abs() < 0.0005, "{}", r.used);
    assert!((r.lux() - 28.11).abs() < 0.02, "{}", r.lux());
    assert!((r.takes(r.lux()) - 1500.0).abs() < 1e-6);
    // a ceiling that hangs lower and dark walls
    let low = read("finish office walls concrete ceiling board drop 300");
    assert_eq!(low[0].over, 1750.0);
    assert!(
        low[0].back[0] > 0.8 && low[0].back[1] < 0.5,
        "{:?}",
        low[0].back
    );
}
