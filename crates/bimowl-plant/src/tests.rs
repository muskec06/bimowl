// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

const TWO: &str = "building \"T\"
site cold -12
grid x A B C at 0 4000 8000
grid y 1 2 at 0 4000
levels L00..L01 from 0 step 3000
level RF at 6000
type wall W200 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
type piece R shape radiator size 1000x100 height 600 watts 1500
type piece K shape boiler size 450x350 height 750 BOILER
home living joins L00..L01
override L00..L01
  slab S20 within A/1 .. C/2
  wall W200 from A/1 to C/1 to C/2 to A/2 to A/1 as w
  wall W200 along B from 1 to 2 as mid
  door D90 on B between 1 and 2 at 400 as d
  space living within A/1 .. B/2 as living
  space laundry within B/1 .. C/2 as laundry
  furnish living: R on west as radiator
override L00
  furnish laundry: K on north, meter on east
override L01
  furnish laundry: basin on east
";

fn of(boiler: &str) -> (Project, Geometry, Vec<Diagnostic>) {
    let src = TWO.replace("BOILER", boiler);
    let r = load_sources(
        "m.bimowl",
        &MemLoader([("m.bimowl".to_string(), src)].into()),
    );
    let p = r.project.unwrap_or_else(|| panic!("{:?}", r.diags));
    let g = bimowl_geom::build(&p);
    let w = warnings(&p, &g, &r.origins);
    (p, g, w)
}

/// By hand: 160 l and 8 m over the vessel: 1.1 bar before filling; 3.632 + 3 l between 1.1 and 2.5 bar.
#[test]
fn a_vessel_by_hand() {
    let x = Plant {
        boiler: 0,
        coldest: Some(9000.0),
        air: 0.0,
        persons: 4,
        each: PERSON,
        homes: 1,
        water: 160.0,
        high: 8.0,
    };
    let v = x.vessel().unwrap();
    assert!(
        (v.bar - 1.1).abs() < 1e-9 && (v.litres - 6.632 * 3.5 / 1.4).abs() < 1e-9,
        "{v:?}"
    );
    assert_eq!(x.vessel_name().unwrap(), "18 l");
    // 4 x 40 l, warm in three hours from 10 to 60
    assert_eq!((x.hot(), x.tank_name().as_str()), (160.0, "200 l"));
    assert!((x.warms() - 3096.0).abs() < 1.0, "{}", x.warms());
    // a shower as it runs takes more than the rooms
    assert!((x.needs(false) - 21_945.0).abs() < 1.0 && x.needs(true) == 9000.0);
    let tower = Plant { high: 40.0, ..x };
    assert!(tower.vessel().is_none());
    assert_eq!(name(buy(1300.0, &VESSELS)), "3 of 500 l");
}

#[test]
fn what_a_boiler_says_is_held_against_its_homes() {
    let (p, g, none) = of("");
    assert!(none.is_empty(), "{none:?}");
    let all = plants(
        &p,
        &g,
        &bimowl_pipes::nets(&p, &g),
        &bimowl_pipes::water(&p, &g),
    );
    assert_eq!(all.len(), 1);
    assert_eq!((all[0].homes, all[0].high), (1, 4.0));
    assert!(all[0].coldest.unwrap() > 3000.0 && all[0].water > 10.0);
    let codes = |d: &[Diagnostic]| d.iter().map(|d| d.code).collect::<Vec<_>>();
    // too little for a shower; with a tank for the rooms, that here lose much
    assert_eq!(codes(&of("watts 12000").2), ["W0618"]);
    assert_eq!(codes(&of("watts 24000 litres 20").2), ["W0619"]);
    assert_eq!(codes(&of("watts 1000 litres 200").2), ["W0618"]);
    assert!(of("watts 24000 litres 200").2.is_empty());
    assert!(of("watts 24000").2.is_empty());
}

fn codes(all: &[Diagnostic]) -> Vec<&str> {
    all.iter().map(|d| d.code).collect()
}

#[test]
fn cold_water_kept_by_a_rule() {
    // two storeys joined, no bedroom: one person
    let with = |more: &str, tank: &str| {
        let src = TWO
            .replace("BOILER", "")
            .replace("home living", &format!("{more}\nhome living"))
            .replace("override L01\n", &format!("override L01\n{tank}"));
        let r = load_sources(
            "m.bimowl",
            &MemLoader([("m.bimowl".to_string(), src)].into()),
        );
        let p = r.project.unwrap_or_else(|| panic!("{:?}", r.diags));
        let g = bimowl_geom::build(&p);
        let all = warnings(&p, &g, &r.origins);
        (kept(&p, &g), all)
    };
    let rule = "rule piece litres min 200 for tank";
    assert_eq!(with("", "").0, None);
    let (k, all) = with(rule, "");
    assert_eq!((k.unwrap().short(), all.len()), (Some(200.0), 1));
    assert_eq!(codes(&all), ["W0620"]);
    let tank = "  furnish laundry: T on west\n";
    let small = format!("{rule}\ntype piece T shape tank size 500x500 height 800 litres 150");
    let (k, all) = with(&small, tank);
    assert_eq!((k.unwrap().litres(), codes(&all)), (150.0, vec!["W0620"]));
    // what its type does not say is four fifths of its box
    let usual = format!("{rule}\ntype piece T shape tank size 1000x500 height 1000");
    let (k, all) = with(&usual, tank);
    assert_eq!((k.unwrap().litres(), all.len()), (400.0, 0));
}

/// An office has no home: its boiler heats every room that is in none.
#[test]
fn a_boiler_of_an_office_knows_its_rooms() {
    let src = TWO.replace("BOILER", "").replace("living", "office");
    let src = src
        .replace("home office joins L00..L01\n", "")
        .replace("laundry", "plant");
    let of = MemLoader([("m.bimowl".to_string(), src)].into());
    let p = load_sources("m.bimowl", &of).project.expect("resolves");
    let g = bimowl_geom::build(&p);
    assert!(homes(&p, &g).is_empty());
    let all = plants(&p, &g, &bimowl_pipes::nets(&p, &g), &[]);
    let need: f64 = need(&p, &g, &envelope(&p, &g), -12.0, |_| 0.0)
        .rooms
        .iter()
        .map(|r| r.watts())
        .sum();
    assert!(need > 1000.0);
    assert!(
        (all[0].coldest.unwrap() - need).abs() < 1e-6,
        "{:?} {need}",
        all[0].coldest
    );
}

/// Two offices of 4000 x 4000 between axes, 100 m3/h each by a shaft: 200 x 0.34 x 32 degrees more.
#[test]
fn a_boiler_warms_the_air_that_ducts_bring() {
    let of = |more: &str| {
        let src = TWO
            .replace("BOILER", "watts 1000")
            .replace("living", "office");
        let src = src
            .replace("home office joins L00..L01\n", more)
            .replace("laundry", "plant");
        let r = load_sources(
            "m.bimowl",
            &MemLoader([("m.bimowl".to_string(), src)].into()),
        );
        let p = r.project.unwrap_or_else(|| panic!("{:?}", r.diags));
        let g = bimowl_geom::build(&p);
        let all = plants(&p, &g, &bimowl_pipes::nets(&p, &g), &[]);
        (all[0].clone(), warnings(&p, &g, &r.origins))
    };
    let (without, _) = of("demand office air 100 per room\n");
    let riser = "region riser within A/1+(300,300) .. A/1+(700,700)\nshaft riser within riser levels L00..L01 for air\n";
    let (with, said) = of(&format!("demand office air 100 per room\n{riser}"));
    assert!(without.air.abs() < 1e-9);
    assert!((with.air - 200.0 * 0.34 * 32.0).abs() < 1e-6, "{with:?}");
    assert!((with.needs(true) - with.coldest.unwrap() - with.air).abs() < 1e-6);
    assert!(
        said[0].message.contains("with the air that ducts bring"),
        "{said:?}"
    );
}
