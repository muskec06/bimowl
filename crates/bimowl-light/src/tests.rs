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
    let dark = used(1.0, 4.0, 1.0, [0.0; 3])[0];
    assert!((dark - 0.1998).abs() < 0.0005);
    // where nothing swallows light but the table, all of it comes there
    let white = used(1.0, 4.0, 1.0, [1.0, 1.0, 0.0])[0];
    assert!((white - 1.0).abs() < 1e-6, "{white}");
    // brighter walls help a narrow room more than a wide one
    let gain =
        |a: f64| used(a, 4.0 * a.sqrt(), 1.0, BACK)[0] / used(a, 4.0 * a.sqrt(), 1.0, [0.0; 3])[0];
    assert!(gain(1.0) > gain(25.0));
}

fn src(finish: &str) -> String {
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
}

fn load(more: &str) -> (Project, Geometry, Vec<(String, u32, u32)>) {
    let l = load_sources(
        "m.bimowl",
        &MemLoader([("m.bimowl".into(), src(more))].into()),
    );
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    (p, g, l.origins)
}

fn read(more: &str) -> Vec<Room> {
    let (p, g, _) = load(more);
    rooms(&p, &g)
}

#[test]
fn an_office_and_a_living_room() {
    // 5000 x 6000 between the walls, 2800 high: one light of the usual kind
    let all = read("");
    assert_eq!(all.len(), 2);
    let r = &all[0];
    assert!((r.shape.area - 30.0).abs() < 1e-9, "{}", r.shape.area);
    assert_eq!((r.shape.over, r.lights, r.lumens), (2050.0, 1, 1500.0));
    // worked out apart from this: the formula for two rectangles, 0.5093, and three equations
    assert!((r.shape.used - 0.70274).abs() < 0.0005, "{}", r.shape.used);
    assert!((r.lux() - 28.11).abs() < 0.02, "{}", r.lux());
    // twice as bright takes as much again
    assert!((r.lacks(2.0 * r.lux()) - 1500.0).abs() < 1e-6);
    assert_eq!((r.lacks(10.0), r.plain, r.watts), (0.0, 1, None));
    // a ceiling that hangs lower and dark walls
    let low = read("finish office walls concrete ceiling board drop 300");
    assert_eq!(low[0].shape.over, 1750.0);
    assert!(
        low[0].shape.back[0] > 0.8 && low[0].shape.back[1] < 0.5,
        "{:?}",
        low[0].shape.back
    );
}

#[test]
fn lamps_of_two_types() {
    let lamps = "type lamp light lumens 1000 watts 9\ntype lamp SPOT lumens 600 watts 7\n";
    let all = read(&format!(
        "{lamps}points office: SPOT x4 on north height 2500, light centre"
    ));
    // 4 x 600 and 1000, 4 x 7 and 9
    let r = &all[0];
    assert_eq!(
        (r.lights, r.plain, r.lumens, r.watts),
        (5, 0, 3400.0, Some(37.0))
    );
    assert!((r.lux() - 3400.0 * 0.70274 * 0.8 / 30.0).abs() < 0.05);
    assert_eq!(all[1].lumens, 1000.0);
}

#[test]
fn a_lit_border_lights_the_ceiling() {
    let border = "finish office ceiling gypsum drop 60 border 600 drop 240 cove";
    let none = read(border);
    assert_eq!(none[0].up, 0.0);
    let lit = read(&format!("{border}\ntype lamp cove lumens 1000 watts 10"));
    let r = &lit[0];
    // round the field of 3800 x 4800, by its trough somewhat less or more
    assert!((r.line - 17.2).abs() < 1.0, "{}", r.line);
    assert!((r.up - 1000.0 * r.line).abs() < 1e-6);
    // the ceiling gives it back as if it were a lamp of so much less
    assert!(
        (r.shape.used_up - r.shape.back[0] * r.shape.used).abs() < 1e-9,
        "{}",
        r.shape.used_up
    );
    assert!(r.lux() > none[0].lux() + 100.0);
}

#[test]
fn a_rule_for_light() {
    let told = |more: &str| {
        let (p, g, origins) = load(more);
        let all = warnings(&p, &g, &origins);
        all.iter().map(ToString::to_string).collect::<Vec<_>>()
    };
    assert!(told("").is_empty());
    assert!(told("rule room light min 28 for office").is_empty());
    let dark = told("rule room light min 100 for office");
    assert_eq!(dark.len(), 1);
    assert!(
        dark[0].contains("W0604 lamps make L00/space/office 28 lx bright (min 100)"),
        "{dark:?}"
    );
    assert!(dark[0].contains("3836 lm more"), "{dark:?}");
    // what the hint says is enough
    assert!(dark[0].contains("light for 100 lux"), "{dark:?}");
    assert!(
        told("rule room light min 100 for office\npoints office: light for 100 lux").is_empty()
    );
    let none = told("rule room light min 100\npoints living: no light");
    assert_eq!(none.len(), 2);
    assert!(none[1].contains("0 lx bright") && none[1].contains("light centre"));
}
