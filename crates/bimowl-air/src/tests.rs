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
