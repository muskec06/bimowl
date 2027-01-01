// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

/// A bath in the middle of a flat, a wc with a small window, a kitchen with a large one.
const FLAT: &str = r#"building "Flat"
grid x A B C D at 0 3000 6000 9000
grid y 1 2 3 at 0 3000 7000
level L00 at 0
level L01 at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
type window W3 size 300x200 sill 1800
type window W15 size 1500x1400 sill 900
type duct EX section 100x100 medium air
RULES
override L00..L01
  slab S20 within A/1 .. D/3
override L00
  wall W20 loop A/1 D/1 D/3 A/3 as ring
  wall W20 along 2 from A to D
  wall W20 along B from 1 to 2 as b
  wall W20 along C from 1 to 2 as c
  door D90 on 2 between A and B as wc
  door D90 on 2 between B and C as bath
  door D90 on 2 between C and D as kitchen
  door D90 on 3 between A and B as in
  window W3 on 1 between A and B as wc
  window W15 on 1 between C and D as kitchen
  space wc within A/1 .. B/2 as wc
  space kitchen within C/1 .. D/2 as kitchen
  space hall within A/2 .. D/3 as hall
  space bath within B/1 .. C/2 as bath
"#;

type Said = (Vec<Room>, Vec<Diagnostic>, Project);

fn said(rules: &str, more: &str) -> Said {
    let src = FLAT.replace("RULES", rules) + more;
    let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    let r = rooms(&p, &g);
    let w = warnings(&p, &r, &l.origins);
    (r, w, p)
}

fn of<'a>(s: &'a Said, name: &str) -> &'a Room {
    s.0.iter()
        .find(|r| s.2.elements[r.room].name == name)
        .unwrap()
}

#[test]
fn nothing_is_said_without_a_rule() {
    let s = said("", "");
    assert!(s.0.is_empty() && s.1.is_empty());
}

#[test]
fn windows_are_measured_and_a_room_without_one_is_named() {
    let s = said("rule room window min 0.09 for bath, wc, kitchen", "");
    assert_eq!(s.0.len(), 3);
    // the wc has 0.3 x 0.2, the kitchen 1.5 x 1.4
    assert!(
        (of(&s, "wc").window - 0.06).abs() < 1e-6,
        "{:?}",
        of(&s, "wc")
    );
    assert!((of(&s, "kitchen").window - 2.1).abs() < 1e-6);
    let told: Vec<String> = s.1.iter().map(|d| d.to_string()).collect();
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(
        told[0].contains("W0598 L00/space/wc has only 0.06 m2 of window (min 0.09)"),
        "{told:?}"
    );
    // a door to the hall is none to the open air
    assert!(
        told[1].contains("L00/space/bath has no window to the open air"),
        "{told:?}"
    );
}

#[test]
fn a_shaft_or_a_duct_brings_air() {
    let rules = "rule room extract min 40 for bath";
    assert_eq!(said(rules, "").1.len(), 1);
    // a shaft for something else is none
    let water = "shaft vent within B/1+(200,200) .. B/1+(800,800) levels L00..L01 for water\n";
    assert_eq!(said(&format!("{rules}\n{water}"), "").1.len(), 1);
    let s = said(&format!("{rules}\n{}", water.replace("water", "air")), "");
    let r = of(&s, "bath");
    assert!(
        s.1.is_empty()
            && r.shaft.unwrap().0 == 0
            && r.shaft.unwrap().1 < 1.0
            && r.duct.is_none()
            && r.extract == Some(40.0)
    );
    // one across the flat is told, and is none where a rule wants it nearer: 1000 to the side, 3900 up
    let far = "shaft vent within A/3+(300,-900) .. A/3+(900,-300) levels L00..L01 for air";
    let s = said(&format!("{rules}\n{far}"), "");
    let away = of(&s, "bath").shaft.unwrap().1;
    assert!(s.1.is_empty() && away > 3000.0 && away < 4500.0, "{away}");
    let s = said(
        &format!("{rules}\n{far}\nrule room shaft max 2000 for air"),
        "",
    );
    assert!(
        s.1.len() == 1 && s.1[0].message.contains("its shaft for air is"),
        "{:?}",
        s.1
    );
    // a duct through the wall from a riser elsewhere
    let duct = "override L00\n  duct EX from shaft vent through hall to bath under slab as ex\n";
    let s = said(&format!("{rules}\n{far}"), duct);
    assert!(of(&s, "bath").duct.is_some() && s.1.is_empty(), "{:?}", s.0);
}

/// Two baths side by side over two storeys: 40 m³/h from each, a shaft in the corner of the first.
#[test]
fn ducts_meet_and_go_up_in_one_shaft() {
    let src = FLAT
        .replace("RULES", "rule room extract min 40 for bath, wc")
        .replace("  window W3 on 1 between A and B as wc\n", "")
        .replace("override L00\n  wall", "override L00..L01\n  wall")
        + "shaft vent within A/1+(100,100) .. A/1+(700,700) levels L00..L01 for air\n";
    let l = load_sources(
        "m.bimowl",
        &MemLoader([("m.bimowl".into(), src.clone())].into()),
    );
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    let w = ways(&p, &g);
    assert_eq!(w.floors.len(), 2);
    let f = &w.floors[0];
    assert!(f.from.iter().all(|x| x.1.is_some()), "{f:?}");
    // what comes in is what goes out: the last piece before the shaft has both
    let most = f.legs.iter().map(|l| l.flow).fold(0.0, f64::max);
    assert_eq!(most, 80.0);
    assert!(f.legs.iter().any(|l| l.flow == 40.0));
    // no shorter than straight, no longer than twice round by the doors
    let far = f.from.iter().filter_map(|x| x.1).fold(0.0, f64::max);
    assert!(far > 4000.0 && far < 16_000.0, "{far}");
    // 80 m³/h up to the next level, 160 out of it
    let up = &w.stacks[0].up;
    assert_eq!(up[0], ("L00".to_string(), 3000.0, 80.0));
    assert_eq!(up[1], ("L01".to_string(), 500.0, 160.0));
    // with a roof on it the last piece is a storey longer
    let roofed = src
        .replace("RULES", "")
        .replace("level L01 at 3000", "level L01 at 3000\nlevel RF at 6000")
        + "override RF\n  slab S20 within A/1 .. D/3\n";
    let l2 = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), roofed)].into()));
    let q = l2.project.unwrap_or_else(|| panic!("{:?}", l2.diags));
    let up = &ways(&q, &bimowl_geom::build(&q)).stacks[0].up;
    assert_eq!(up[1], ("L01".to_string(), 3500.0, 160.0));
    // by hand at 3 m/s: 40 m³/h needs 47 cm² (100 has 79), 80 needs 74, 160 needs 148 (125 has 123)
    assert_eq!(
        [40.0, 80.0, 160.0].map(|q| w.size(q)),
        [Some(100.0), Some(100.0), Some(160.0)]
    );
    let flat: f64 = w.floors.iter().flat_map(|f| &f.legs).map(Leg::length).sum();
    // the fan by hand: below, both levels up; pieces of the way with their bends, all of D100 but the last
    let fan = &fans(&p, &w)[0];
    assert_eq!(
        (fan.flow, p.elements[fan.room].level.as_str()),
        (160.0, "L00")
    );
    let pa = |flow: f64, d: f64, mm: f64| {
        let v = flow / 3600.0 / (std::f64::consts::PI / 4.0 * d * d);
        let push = 0.6 * v * v;
        0.3164 / (v * d / 15.1e-6).sqrt().sqrt() / d * push * mm / 1000.0 + push
    };
    let hand = pa(80.0, 0.1, 3000.0) + pa(160.0, 0.16, 500.0);
    assert!((fan.stack - hand).abs() < 1e-6, "{} {hand}", fan.stack);
    // no less than the longest way with one bend, no more than with one at each piece there is
    let least = far * pa(40.0, 0.1, 1.0) - far * pa(40.0, 0.1, 0.0);
    let most: f64 = f.legs.iter().map(|l| pa(l.flow, 0.1, l.length())).sum();
    assert!(
        fan.ducts > least && fan.ducts <= most + 1e-9,
        "{least} {} {most}",
        fan.ducts
    );
    assert!((fan.all() - fan.ducts - hand - 60.0).abs() < 1e-6);
    // as parts: one size on each level and two pieces up, the first from where the ducts come in
    let all = parts_of(&p, &g, &w);
    let ids: Vec<&str> = all.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "L00/duct/vent.extract-100",
            "L01/duct/vent.extract-100",
            "L00/duct/vent.up-extract-100",
            "L01/duct/vent.up-extract-160"
        ]
    );
    // 2800 clear, 25 and half of 100 under it
    assert_eq!(all[0].lines[0][0].1, 2725.0);
    let lying: f64 = all[..2].iter().map(|x| x.length).sum();
    assert!((lying - flat).abs() < 1e-6);
    assert_eq!([all[2].length, all[3].length], [500.0, 500.0]);
    assert!(untold(&p, &w, &l.origins).is_empty());
    assert!(
        passed(&p, &g, &w, f)
            .iter()
            .any(|x| x.needs == 150.0 && x.has.is_none())
    );
}

#[test]
fn a_shaft_too_narrow_for_its_duct_is_named() {
    let shaft = "shaft vent within A/3+(300,-900) .. A/3+(900,-300) levels L00..L01 for air";
    let head = format!("rule room extract min 40 for bath\n{shaft}");
    let told = |rule: &str| {
        let s = said(&format!("{head}\n{rule}"), "");
        let g = bimowl_geom::build(&s.2);
        let w = ways(&s.2, &g);
        let at = vec![("m".to_string(), 1, 1); s.2.elements.len()];
        let told = untold(&s.2, &w, &at);
        told.iter().map(|d| d.to_string()).collect::<Vec<_>>()
    };
    // 0.05 m/s: 40 m³/h needs 0.22 m2, a duct of 630 in a shaft of 600
    let wide = told("rule duct speed max 0.05");
    assert!(
        wide.len() == 1 && wide[0].contains("duct of 630") && wide[0].contains("600 mm wide"),
        "{wide:?}"
    );
    // 1 cm a second is no duct at all
    let large = told("rule duct speed max 0.01");
    assert!(
        large.len() == 1 && large[0].contains("carries 40 m3/h"),
        "{large:?}"
    );
}

/// Only the bath is under a rule: the window of the kitchen, close to their wall, stays the kitchen's.
#[test]
fn the_window_of_the_next_room_is_none() {
    let src = FLAT
        .replace("RULES", "rule room window min 0.09 for bath")
        .replace(
            "between C and D as kitchen\n  space wc",
            "between C and D at 150 as kitchen\n  space wc",
        );
    assert!(src.contains("at 150"));
    let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
    let p = l.project.unwrap();
    let r = rooms(&p, &bimowl_geom::build(&p));
    assert_eq!((r.len(), r[0].window), (1, 0.0));
}

/// Over a long way a duct keeps off the walls: no piece of it along one has its middle nearer than 120 mm.
#[test]
fn ducts_do_not_lie_in_walls() {
    let vent = "shaft vent within C/3+(-900,-600) .. C/3+(-500,-200) levels L00..L01 for air";
    let src = FLAT.replace(
        "RULES",
        &format!("rule room extract min 40 for bath, kitchen, wc\nrule room window min 5 for kitchen, wc\n{vent}"),
    );
    let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
    let p = l.project.unwrap();
    let w = ways(&p, &bimowl_geom::build(&p));
    let legs = &w.floors[0].legs;
    assert!(legs.len() > 3, "{legs:?}");
    for l in legs.iter().filter(|l| l.length() > 400.0) {
        // walls are 200 thick along x = 0 … 9000 and y = 0, 3000, 7000
        let (c, lines) = match (l.a.x - l.b.x).abs() < 1.0 {
            true => (l.a.x, &[0.0, 3000.0, 6000.0, 9000.0][..]),
            false => (l.a.y, &[0.0, 3000.0, 7000.0][..]),
        };
        let off = lines
            .iter()
            .map(|v: &f64| (v - c).abs())
            .fold(f64::MAX, f64::min);
        assert!(off >= 220.0, "{off}: {l:?}");
    }
}

/// Air leaves a room beside its lamps, not through one.
#[test]
fn a_grille_keeps_clear_of_lamps() {
    let ends = |more: &str| {
        let rules = format!(
            "rule room extract min 40 for bath\nshaft vent within A/1+(100,100) .. A/1+(700,700) levels L00..L01 for air\n{more}"
        );
        let (_, _, p) = said(&rules, "");
        let g = bimowl_geom::build(&p);
        let w = ways(&p, &g);
        let lamps = bimowl_points::points(&p, &g).points;
        let lamps = lamps
            .into_iter()
            .filter(|x| x.sort == "light" && p.elements[x.room].name == "bath");
        (
            w.floors[0].ends()[0],
            lamps.map(|x| x.at).collect::<Vec<_>>(),
        )
    };
    // 2800 square between the walls, the shaft to the west: 400 to that side of the middle
    let (usual, _) = ends("");
    assert_eq!((usual.x, usual.y), (4100.0, 1500.0));
    // a panel of 1200 in the middle reaches farther than that
    let (at, lamps) =
        ends("type lamp PANEL lumens 3000 watts 30 shape panel size 1200\npoints bath: PANEL");
    assert_eq!(lamps, [bimowl_core::model::Point2::new(4500.0, 1500.0)]);
    assert_eq!((at.x, at.y), (3800.0, 1500.0));
}

/// Three storeys of an office of 30 m2 with 180 m3/h each and a unit on the middle one. Up go 180 m3/h, down
/// 180, and the duct from the unit to the shaft has 360: 0.0333 m2 at 3 m/s, a round duct of 250.
#[test]
fn supply_finds_its_way_from_the_unit() {
    let src = |unit: &str, more: &str| {
        format!(
            r#"building "Supply"
grid x A B C at 0 6000 9000
grid y 1 2 at 0 5000
type slab S20 thickness 200 material concrete
type wall W10 thickness 100 material gypsum
type door D90 size 900x2100
type piece AHU shape air-unit size 1200x600 height 1500 air 540 recovers 75
demand office air 180 per room
region riser within C/2+(-800,-800) .. C/2+(-200,-200)
shaft riser within riser levels L00..L02 for air
levels L00..L02 from 0 step 3000 use typical
template typical
  slab S20 within A/1 .. C/2
  wall W10 along B
  door D90 on B between 1 and 2 at 500
  space office within A/1 .. B/2 as office
  space hall within B/1 .. C/2 as hall
override L01
  {unit}
{more}"#
        )
    };
    let of = |src: &str| {
        let all = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
        let r = load_sources("m.bimowl", &all);
        let p = r.project.unwrap_or_else(|| panic!("{:?}", r.diags));
        let g = bimowl_geom::build(&p);
        let w = ways(&p, &g);
        (p, g, w)
    };
    let (p, g, w) = of(&src("furnish hall: AHU on south as unit", ""));
    let sort = |s: Sort| w.floors.iter().filter(move |f| f.sort == s);
    assert_eq!(sort(Sort::Supply).count(), 3);
    assert!(w.floors.iter().all(|f| f.from[0].1.is_some()));
    // it comes back from the hall before each office, and nothing goes out over the roof
    assert_eq!(w.floors.len(), 6);
    for f in sort(Sort::Back) {
        assert_eq!(p.elements[f.from[0].0].name, "hall");
        assert!((f.takes[0] - 180.0).abs() < 1e-9);
    }
    let s = &w.stacks[0];
    assert!((s.total - 540.0).abs() < 1e-9 && s.unit.is_some());
    let up: Vec<(&str, f64)> = s.up.iter().map(|u| (u.0.as_str(), u.2)).collect();
    assert_eq!(up, [("L00", 180.0), ("L01", 180.0)]);
    let here = &w.floors[1];
    let most = here.legs.iter().map(|l| l.flow).fold(0.0, f64::max);
    assert!(
        (most - 360.0).abs() < 1e-9 || (most - 540.0).abs() < 1e-9,
        "{here:?}"
    );
    let all = parts(&p, &g);
    for (sort, word) in [(Sort::Supply, "supply-"), (Sort::Back, "return-")] {
        let its = all.iter().filter(|x| x.sort == sort);
        assert!(its.clone().all(|x| x.type_name.starts_with(word)));
        assert_eq!(its.filter(|x| x.up).count(), 2);
    }
    let fan = &fans(&p, &w)[0];
    assert!(fan.sort == Sort::Supply && fan.stack > 0.0 && (fan.flow - 540.0).abs() < 1e-9);
    // without a unit it comes down from over the roof
    let (_, _, w) = of(&src("furnish hall: desk on south", ""));
    let up: Vec<f64> = w.stacks[0].up.iter().map(|u| u.2).collect();
    assert_eq!(up, [180.0, 360.0, 540.0]);
    // a duct the model has is enough, and no way there or back is looked for on its level
    let own = "override L02\n  duct SUP along 1 from A to C offset 2500 under slab as sup\n";
    let with = src("furnish hall: AHU on south as unit", own)
        .replace("demand", "type duct SUP section 200x200 medium air\ndemand");
    let (_, _, w) = of(&with);
    assert_eq!(w.floors.iter().filter(|f| !f.from.is_empty()).count(), 4);
}

/// The worst way of tests/fixtures/supply by hand (Colebrook, air of 20 °C, half of ρv²/2 twice: 0.6 v² a
/// piece): 118.8 m3/h over 6 m of D100, 237.6 over 6 m and 356.4 over 0.4 and 3.9 m of D160, 1036.8 over
/// 4.8 m of D315, and on the level of the unit 2073.6 over 5.8 and 4.25 m of D400: 116.4 Pa. Up the shaft
/// 1036.8 over 3.6 m of D315 and 2073.6 over 3.6 m of D400: 24.5 Pa. With 60 Pa: 201 Pa, 231 W at a half.
#[test]
fn the_fan_of_a_unit_by_hand() {
    let root = env!("CARGO_MANIFEST_DIR");
    let file = format!("{root}/../../tests/fixtures/supply/main.bimowl");
    let r = load_sources(&file, &bimowl_core::resolve::FsLoader);
    let p = r.project.expect("resolves");
    let g = bimowl_geom::build(&p);
    let all = fans(&p, &ways(&p, &g));
    let fan = all.iter().find(|f| f.sort == Sort::Supply).expect("a unit");
    assert_eq!(p.elements[fan.room].name, "n1");
    assert!((fan.ducts - 116.4).abs() < 1.0, "{fan:?}");
    assert!((fan.stack - 24.5).abs() < 0.3, "{fan:?}");
    assert!((fan.watts() - 231.0).abs() < 2.0, "{}", fan.watts());
}
