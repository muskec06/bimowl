// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::model::Project;
use bimowl_core::resolve::{MemLoader, load_sources};
use bimowl_heat::{Envelope, Part, envelope};

/// Two rooms over one, a garage beside, a window to the south.
fn house() -> (Project, Envelope, Model) {
    let src = "building \"H\"
grid x A B C D at 0 6000 10000 14000
grid y 1 2 at 0 5000
level L0 at 0
level L1 at 3000
level RF at 6000
type wall EW layers plaster 20, wool 100, masonry 190, plaster 15
type wall IW layers gypsum 20, masonry 100, plaster 10
type slab GF layers screed 50, xps 80, concrete 150
type slab MF layers screed 50, concrete 200
type slab RD layers membrane 5, eps 160, concrete 200
type window F size 2000x1500 sill 900 u 1.1 g 0.5
override L0
  slab GF within A/1 .. D/2
  wall EW loop A/1 .. D/2 as out
  wall IW along C from 1 to 2 as mid
  window F on 1 between A and B at 2000
  space living within A/1 .. C/2
  space garage within C/1 .. D/2
override L1
  slab MF within A/1 .. D/2
  wall EW loop A/1 .. D/2 as out
  wall IW along B from 1 to 2 as mid
  space bedroom within A/1 .. B/2
  space study within B/1 .. D/2
override RF
  slab RD within A/1 .. D/2
";
    let of = MemLoader([("h.bimowl".to_string(), src.to_string())].into());
    let l = load_sources("h.bimowl", &of);
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    let e = envelope(&p, &g);
    let m = model(&p, &g, &e, |_| 20.0);
    (p, e, m)
}

fn area(v: &[[f64; 3]]) -> f64 {
    let to = |i: usize| [0, 1, 2].map(|k| v[i][k] - v[0][k]);
    let mut n = [0.0; 3];
    for i in 1..v.len() - 1 {
        let (a, b) = (to(i), to(i + 1));
        n[0] += a[1] * b[2] - a[2] * b[1];
        n[1] += a[2] * b[0] - a[0] * b[2];
        n[2] += a[0] * b[1] - a[1] * b[0];
    }
    n.iter().map(|x| x * x).sum::<f64>().sqrt() / 2.0
}

#[test]
fn faces_add_up_to_the_envelope() {
    let (_, e, m) = house();
    let warm = |s: &&Surface| m.zones[s.zone].warm.is_some();
    let of = |part: Part, beyond: Beyond| -> f64 {
        let all = m.surfaces.iter().filter(warm);
        let all = all.filter(|s| s.part == part && s.beyond == beyond);
        all.map(|s| area(&s.corners) - s.holes.iter().map(|h| area(&h.corners)).sum::<f64>())
            .sum()
    };
    let told = |part: Part| -> f64 {
        (e.lines.iter().filter(|l| l.part == part))
            .map(|l| l.area)
            .sum()
    };
    for (part, beyond) in [
        (Part::Wall, Beyond::Out),
        (Part::Roof, Beyond::Out),
        (Part::Floor, Beyond::Earth),
    ] {
        let (ours, theirs) = (of(part, beyond), told(part));
        assert!(
            (ours / theirs - 1.0).abs() < 0.03,
            "{part:?} {ours} {theirs}"
        );
    }
    assert_eq!(m.zones.iter().filter(|z| z.warm.is_none()).count(), 1);
    let hole = m.surfaces.iter().flat_map(|s| &s.holes).next().unwrap();
    assert!((area(&hole.corners) - 3.0).abs() < 1e-6 && hole.sun.unwrap() < 0.5);
}

/// Both rooms beside a wall have it, seen each from the other.
#[test]
fn what_lies_between_is_told_twice() {
    let (_, _, m) = house();
    let mut n = 0;
    for s in &m.surfaces {
        let Beyond::Zone(z) = s.beyond else { continue };
        let other = m
            .surfaces
            .iter()
            .find(|o| o.face == (s.face.0, 1 - s.face.1))
            .unwrap();
        assert_eq!((other.zone, other.beyond), (z, Beyond::Zone(s.zone)));
        let mut back = other.corners.clone();
        back.reverse();
        assert_eq!(s.corners, back);
        n += 1;
    }
    // living and garage, bedroom and study; under the bedroom living, under the study living and garage
    assert_eq!(n, 10);
}

/// The south wall seen from outside starts at its upper left corner and turns to the left.
#[test]
fn corners_turn_as_seen_from_outside() {
    let (_, _, m) = house();
    let south = m.surfaces.iter().find(|s| !s.holes.is_empty()).unwrap();
    let c = &south.corners;
    assert!(
        c[0][0] < c[2][0] && c[0][2] > c[1][2] && c[0][0] == c[1][0],
        "{c:?}"
    );
    assert!(c.iter().all(|q| q[1].abs() < 1e-9));
}

#[test]
fn both_files_hold_what_they_must() {
    let (p, _, m) = house();
    let idf = idf::write(&p, &m);
    let n = |what: &str| idf.matches(&format!("\n{what},")).count();
    assert_eq!((n("Zone"), n("ZoneHVAC:IdealLoadsAirSystem")), (4, 3));
    assert_eq!(n("BuildingSurface:Detailed"), m.surfaces.len());
    assert_eq!(n("FenestrationSurface:Detailed"), 1);
    // layers from outside to inside, and turned for the room on the other side
    assert!(
        idf.contains("Construction,\n  wall IW,\n  gypsum 20,\n  masonry 100,\n  plaster 10;"),
        "{idf}"
    );
    assert!(
        idf.contains(
            "Construction,\n  wall IW turned,\n  plaster 10,\n  masonry 100,\n  gypsum 20;"
        )
    );
    let xml = gbxml::write(&p, &m);
    let n = |what: &str| xml.matches(what).count();
    let twice = m
        .surfaces
        .iter()
        .filter(|s| matches!(s.beyond, Beyond::Zone(_)))
        .count();
    assert_eq!(n("<Surface "), m.surfaces.len() - twice / 2);
    assert_eq!((n("<Space "), n("<Opening ")), (4, 1));
    assert_eq!(idf, idf::write(&p, &m));
}
