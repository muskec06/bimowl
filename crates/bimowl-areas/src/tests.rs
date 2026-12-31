// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use crate::{Level, What, areas};
use bimowl_core::resolve::{MemLoader, load};

fn of(src: &str) -> Vec<Level> {
    let files = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let (p, d) = load("m.bimowl", &files);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    areas(&p, &g, &bimowl_homes::homes(&p, &g))
}

/// 12 by 11 m to the axes, outer walls of 300, inner ones of 200: a flat of 6 x 11 beside an office and
/// a stair of 6 x 5 with a cellar under all of it.
const HOUSE: &str = "grid x A B C at 0 6000 12000
grid y 1 2 3 at 0 6000 11000
level B1 at -3000 use low
level L00 at 0 use low
level L01 at 3000 use low
level RF at 6000 use top
type wall W30 thickness 300 material concrete
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type railing R11 height 1100 material steel
region flight within B/2+(300,300) .. C/3+(-300,-300)
shaft well within B/2 .. C/3 levels B1..RF
template low
  slab S20 within A/1 .. C/3
  wall W30 along 1, 3
  wall W30 along A, C
  wall W20 along B from 2 to 3
  wall W20 along 2 from B to C
  stair within flight from south turn right railing R11 both as st
  space storage within A/1 .. B/3 as one
  space storage within B/1 .. C/2 as two
override L00..L01
  remove space one, two
  wall W20 along B from 1 to 2
  balcony S20 on 1 between A and B at 1000 width 3000 depth 1500 railing R11
  space living within A/1 .. B/3 as flat.living
  space office within B/1 .. C/2 as office
template top
  slab S20 within A/1 .. C/3
";

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 0.03, "{a} is not {b}");
}

#[test]
fn a_small_house_by_hand() {
    let all = of(HOUSE);
    let names: Vec<&str> = all.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["B1", "L00", "L01"]);
    for l in &all {
        // to the outside of the walls
        close(l.roofed, 12.3 * 11.3);
        close(l.nameless(), 0.0);
    }
    let of = |w: What| -> f64 {
        let v = all[1].parts.iter().filter(|x| x.what == w);
        v.map(|x| x.gross).sum()
    };
    close(all[0].open, 0.0);
    // the balcony starts at the face of the wall
    close(all[1].open, 3.0 * 1.5);
    close(of(What::Home), 6.15 * 11.3);
    close(of(What::Room), 6.15 * 6.15);
    close(of(What::Stairs), 6.15 * 5.15);
}

#[test]
fn what_nobody_names_is_left() {
    let all = of(&HOUSE.replace("shaft well within B/2 .. C/3 levels B1..RF\n", ""));
    // the lowest floor has no hole: nothing says that there is a stair
    assert!(all[0].parts.iter().all(|x| x.what != What::Stairs));
    assert!(all[0].nameless() > 20.0, "{}", all[0].nameless());
}

/// 6.15 x 11.3 of flat with a balcony, an office, a stair on two levels, and a cellar of stores.
#[test]
fn what_counts_by_hand() {
    let of = |rules: &str| {
        let src = HOUSE.replace(
            "shaft well",
            &format!("site ground 5000 at -150\n{rules}\nshaft well"),
        );
        let files = MemLoader([("m.bimowl".to_string(), src)].into());
        let (p, d) = load("m.bimowl", &files);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        let homes = bimowl_homes::homes(&p, &g);
        let sizes = bimowl_homes::measure(&p, &g, &homes);
        let all = areas(&p, &g, &homes);
        let homes: Vec<_> = homes.into_iter().zip(sizes).collect();
        crate::ratio::counted(&p, &all, &homes)
    };
    assert!(of("").is_none());
    let (level, stair, balcony) = (12.3 * 11.3, 6.15 * 5.15, 4.5);
    let built = 3.0 * level + 2.0 * balcony;
    // the cellar shows 150 mm: it is below ground
    let c = of("rule ratio not stairs\nrule ratio not storage below ground apart").expect("lines");
    close(c.built, built);
    let cellar = level - stair;
    close(c.counts, built - 3.0 * stair - cellar);
    assert_eq!(c.most, None);
    // 1 % of the 63.2 m2 of a flat, net; its balcony is larger
    let net = 5.75 * 10.7;
    let c = of("rule ratio not balcony max 1 percent of home").expect("lines");
    close(c.counts, built - 2.0 * net * 0.01);
    // all together at most a tenth of what counts
    let c = of("rule ratio not stairs\nrule ratio not all max 10 percent").expect("lines");
    let counts = built - 3.0 * stair;
    close(c.counts, counts + (3.0 * stair - counts * 0.1));
}

/// The office with the smaller store in the cellar, the flat for itself.
#[test]
fn units_add_up_to_what_is_built() {
    let of = |lines: &str| {
        let src = HOUSE.replace("shaft well", &format!("{lines}\nshaft well"));
        let files = MemLoader([("m.bimowl".to_string(), src)].into());
        let (p, d) = load("m.bimowl", &files);
        p.map(|p| {
            let g = bimowl_geom::build(&p);
            let homes = bimowl_homes::homes(&p, &g);
            let sizes = bimowl_homes::measure(&p, &g, &homes);
            let all = areas(&p, &g, &homes);
            let homes: Vec<_> = homes.into_iter().zip(sizes).collect();
            crate::units::units(&p, &g, &all, &homes)
        })
        .ok_or_else(|| d.iter().map(|x| x.code).collect::<Vec<_>>())
    };
    let u =
        of("unit office on L00 with two\nunit office on L01\nshares 100 by gross").expect("fine");
    let ids: Vec<&str> = u.list.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["L00/flat", "L00/office", "L01/flat", "L01/office"]);
    let (level, office, store) = (12.3 * 11.3, 6.15 * 6.15, 6.15 * 6.15);
    close(u.list[1].with.1, store);
    close(u.list[1].total(), office + store);
    close(u.list[3].total(), office);
    close(u.list[1].net, 5.75 * 5.75);
    let all: f64 = u.list.iter().map(|x| x.all()).sum();
    close(all, 3.0 * level + 2.0 * 4.5);
    assert_eq!(u.list.iter().map(|x| x.share).sum::<u32>(), 100);
    // a store goes with one office, not with that of every level
    assert_eq!(
        of("unit office with two").expect_err("two levels"),
        ["E0102"]
    );
    assert_eq!(of("unit shop").expect_err("no shop"), ["E0111"]);
}
