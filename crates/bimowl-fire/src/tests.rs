// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::resolve::{MemLoader, load};

/// Two flats with a stair between them, on two storeys.
const FLATS: &str = "building \"B\"\n\
grid x A B C D at 0 5000 8000 13000\ngrid y 1 2 3 at 0 3000 6000\n\
level L00 at 0 use low\nlevel L01 at 3000 use low\nlevel RF at 6000 use roof\n\
type wall W20 thickness 200 material masonry\ntype wall W10 thickness 100 material gypsum\n\
type slab S20 thickness 200 material concrete fire REI 60\n\
type door D90 size 900x2100\n\
template low\n  slab S20 within A/1 .. D/3\n  wall W20 along 1, 3\n  wall W20 along A, B, C, D\n\
\x20 wall W10 along 2 from A to B\n\
\x20 space living within A/1 .. B/2 as flat-1.living\n  space bedroom within A/2 .. B/3 as flat-1.bedroom\n\
\x20 space stairwell within B/1 .. C/3 as stair\n\
\x20 space living within C/1 .. D/3 as flat-2.living\n  door D90 on B between 1 and 2 as d1\n\
template roof\n  slab S20 within A/1 .. D/3\n";

fn told(more: &str) -> Vec<Diagnostic> {
    let src = FLATS.to_string() + more;
    let (p, d) = load(
        "m.bimowl",
        &MemLoader([("m.bimowl".to_string(), src)].into()),
    );
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    warnings(&p, &g, &vec![("m.bimowl".into(), 1, 1); p.elements.len()])
}

#[test]
fn walls_between_homes_and_others() {
    assert!(told("").is_empty());
    let d = told("rule wall fire min EI 60 between home and others by \"BYY 24\"\n");
    assert_eq!(d.len(), 1, "{d:?}");
    // B and C on two storeys; the wall in the flat and those outside are not of it
    assert_eq!(
        d[0].message,
        "wall W20 between home and others says no fire (min EI 60 (BYY 24)): 4, first L00/wall/B.1-3"
    );
    let d = told("rule wall fire min EI 30 between living and bedroom\n");
    assert!(d.len() == 1 && d[0].message.contains("wall W10 "), "{d:?}");
    let d = told("rule door fire min EI 30 between home and stairwell\n");
    assert!(
        d.len() == 1 && d[0].message.starts_with("door D90 "),
        "{d:?}"
    );
}

#[test]
fn what_a_type_says_is_enough_or_not() {
    // the floor between two flats over each other
    assert!(told("rule slab fire min REI 60 between home and home\n").is_empty());
    assert!(told("rule slab fire min EI 45\n").is_empty());
    let d = told("rule slab fire min REI 90 for S20\n");
    assert!(
        d[0].message
            .starts_with("slab S20 holds REI 60 (min REI 90): 3, first "),
        "{d:?}"
    );
    // a storey count that is not reached
    assert!(told("rule slab fire min REI 90 from 5 storeys\n").is_empty());
    // letters that are not there do not count, whatever the minutes
    let fire = |w: &str, minutes| {
        let [r, e, i] = bimowl_core::model::Fire::letters(w).unwrap();
        bimowl_core::model::Fire {
            r,
            e,
            i,
            minutes,
            by: None,
        }
    };
    assert!(!fire("E", 120).meets(&fire("EI", 30)));
    assert!(fire("REI", 90).meets(&fire("EI", 90)));
    assert!(bimowl_core::model::Fire::letters("IE").is_none());
}
