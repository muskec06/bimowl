// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use crate::{Home, Size, homes, measure, same, strays};
use bimowl_core::model::Project;
use bimowl_core::resolve::{MemLoader, load};
use bimowl_geom::Geometry;

fn model(src: &str) -> (Project, Geometry, Vec<Home>, Vec<Size>) {
    let files = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let (p, d) = load("m.bimowl", &files);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    let h = homes(&p, &g);
    let s = measure(&p, &g, &h);
    (p, g, h, s)
}

/// Two flats of 6 x 8 m to the axes, a corridor of 2 m behind both, a shaft between them.
const HOUSE: &str = "building \"Two\"
grid x A B C at 0 6000 12000
grid y 1 2 3 at 0 8000 10000
site latitude 41 longitude 29 zone 3 north 90
level L00 at 0 use floor
levels L01..L02 from 3000 step 3000 use floor
level RF at 9000 use roof
type wall W30 thickness 300 material concrete
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type column C50 section 500x500 material concrete
type window F18 size 1800x1500 sill 900
type railing R11 height 1100 infill glass material steel
home east, west type A
template roof
  slab S20 within A/1 .. C/3
template floor
  slab S20 within A/1 .. C/3
  wall W30 along 1, 3
  wall W30 along A, C
  wall W20 along 2
  wall W20 along B from 1 to 2
  column C50 at B/1
  balcony S20 on 1 between A and B at 1000 width 3000 depth 1500 railing R11
  window F18 on 1 between A and C each bay at 2500
  space corridor within A/2 .. C/3
  space living within A/1 .. B/1+(0,5000) as west.living
  space bed within A/1+(0,5000) .. B/2 as west.bed
  space living within B/1 .. C/1+(0,5000) as east.living
  space bed within B/1+(0,5000) .. C/2 as east.bed
";

#[test]
fn net_and_gross_by_hand() {
    let (p, g, h, s) = model(HOUSE);
    assert_eq!(h.len(), 6);
    assert_eq!((h[0].id(), h[0].plan()), ("L00/west".into(), "1+1".into()));
    assert_eq!(h[0].kind.as_deref(), Some("A"));
    // between the walls: 5.75 x 7.75 m, without what the column has beyond them
    let post = 0.15 * 0.1;
    let net = 5.75 * 7.75 - post;
    assert!((s[0].net - net).abs() < 1e-6, "{} {net}", s[0].net);
    // to the outside of the facade and the middle of the others; half of the column stands out by 100
    let gross = 6.15 * 8.15 + 0.25 * 0.1;
    assert!((s[0].gross - gross).abs() < 0.02, "{} {gross}", s[0].gross);
    assert!((s[0].gross - s[1].gross).abs() < 0.02);
    assert!(s[0].open > 4.0 && s[1].open == 0.0, "{:?}", s[0].open);
    // north lies to the east of the sheet: the south wall of the sheet looks east
    let sides: Vec<&str> = s[0].sides.iter().map(|x| x.0).collect();
    assert_eq!(sides, ["e"]);
    assert_eq!(same(&p, &g, (&h[0], &s[0]), (&h[1], &s[1])), Ok(false));
    assert_eq!(same(&p, &g, (&h[0], &s[0]), (&h[2], &s[2])), Ok(false));
    assert!(strays(&p, &h).is_empty());
}

#[test]
fn a_mirrored_home_is_the_same() {
    let src = HOUSE.to_string()
        + "  space bath within A/1+(0,5000) .. A/1+(2000,8000) as west.bath
  space bath within C/1+(-2000,5000) .. C/2 as east.bath
";
    let src = src
        .replace("A/1+(0,5000) .. B/2 as", "A/1+(2000,5000) .. B/2 as")
        .replace("B/1+(0,5000) .. C/2 as", "B/1+(0,5000) .. C/2+(-2000,0) as");
    let (p, g, h, s) = model(&src);
    assert_eq!(same(&p, &g, (&h[0], &s[0]), (&h[1], &s[1])), Ok(true));
    assert_eq!(same(&p, &g, (&h[0], &s[0]), (&h[2], &s[2])), Ok(false));
}

#[test]
fn a_line_joins_levels_and_a_changed_room_is_told() {
    let src = HOUSE.replace(
        "home east, west type A",
        "home east type A joins L01..L02\nhome west type B",
    ) + "override L02\n  remove space west.bed\n  space study within A/1+(0,5000) .. B/2 as west.study\n  space bed within A/2 .. B/3 as guest\n";
    let (p, g, h, s) = model(&src);
    let ids: Vec<String> = h.iter().map(Home::id).collect();
    let all = [
        "L00/west",
        "L00/east",
        "L01/west",
        "L01..L02/east",
        "L02/west",
    ];
    assert_eq!(ids, all);
    assert_eq!(h[3].plan(), "2+2");
    assert!((s[3].gross - 2.0 * s[1].gross).abs() < 1e-6);
    let said = same(&p, &g, (&h[0], &s[0]), (&h[4], &s[4]));
    assert_eq!(said, Err("no bed there".into()));
    let lost: Vec<&str> = strays(&p, &h)
        .iter()
        .map(|i| p.elements[*i].name.as_str())
        .collect();
    assert_eq!(lost, ["guest"]);
}

#[test]
fn holes_and_shafts_are_nobodys() {
    let shaft = "  wall W20 from A/1+(150,3000) to A/1+(1250,3000) as s1
  wall W20 from A/1+(1150,3000) to A/1+(1150,4000) as s2
  wall W20 from A/1+(1250,4000) to A/1+(150,4000) as s3
  void within A/1+(150,3100) .. A/1+(1050,3900) as shaft
";
    let (_, _, _, a) = model(HOUSE);
    let (_, _, _, b) = model(&format!("{HOUSE}{shaft}"));
    // the hole is 0.9 x 0.8 m, its walls take 1.1 x 1.2 m less that
    assert!(
        (a[0].net - b[0].net - 1.1 * 1.2).abs() < 0.01,
        "{} {}",
        a[0].net,
        b[0].net
    );
    assert!(
        (a[0].gross - b[0].gross - 0.9 * 0.8).abs() < 0.01,
        "{} {}",
        a[0].gross,
        b[0].gross
    );
}

#[test]
fn slanted_walls_and_a_house_without_dots() {
    let src = "building \"Turned\"
grid x A B at 0 1000
grid y 1 2 at 0 1000
grid x P Q at 0 8000 turned 30 at A/1
grid y 11 12 at 0 5000 turned 30 at A/1
level L00 at 0 use t
level RF at 3000 use t2
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
template t2
  slab S20 within P/11 .. Q/12
template t
  slab S20 within P/11 .. Q/12
  wall W20 along 11, 12 from P to Q
  wall W20 along P, Q from 11 to 12
  space living within P/11 .. Q/12 as living
";
    let (_, _, h, s) = model(src);
    assert_eq!((h.len(), h[0].id()), (1, "L00/home".into()));
    assert!((s[0].net - 7.8 * 4.8).abs() < 1e-3, "{}", s[0].net);
    assert!((s[0].gross - 8.2 * 5.2).abs() < 0.03, "{}", s[0].gross);
}

/// A round house of 5 m to the middle of its wall: the ring counts whole.
#[test]
fn round_walls() {
    let src = "building \"Round\"
grid x A B at 0 10000
grid y 1 2 at 0 10000
level L00 at 0 use t
level RF at 3000 use t2
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
template t2
  slab S20 circle A/1+(5000,5000) radius 5000 as roof
template t
  slab S20 circle A/1+(5000,5000) radius 5000 as floor
  wall W20 circle A/1+(5000,5000) radius 5000 as round
  space living circle A/1+(5000,5000) radius 5000 as living
";
    let (_, _, h, s) = model(src);
    assert_eq!(h.len(), 1);
    let pi = std::f64::consts::PI;
    let (net, gross) = (pi * 4.9 * 4.9, pi * 5.1 * 5.1);
    assert!((s[0].net - net).abs() < 0.3, "{} {net}", s[0].net);
    assert!((s[0].gross - gross).abs() < 0.3, "{} {gross}", s[0].gross);
}

#[test]
fn a_garage_is_not_in_net_and_an_office_is_no_home() {
    let with = |usage: &str| {
        let (_, _, h, s) = model(&format!(
            "building \"H\"\ngrid x A B C at 0 6000 9000\ngrid y 1 2 at 0 8000\nlevel L00 at 0\nlevel L01 at 3000\n\
             override L00\n  space living within A/1 .. B/2 as living\n  \
             space {usage} within B/1 .. C/2 as other\n"
        ));
        s.first().map(|s| (h.len(), s.net, s.rooms[1], s.gross))
    };
    assert_eq!(with("garage"), Some((1, 48.0, 24.0, 72.0)));
    assert_eq!(with("bedroom"), Some((1, 72.0, 24.0, 72.0)));
    assert_eq!(with("office"), None);
}
