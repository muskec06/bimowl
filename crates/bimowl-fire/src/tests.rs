// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::model::Kind;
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

/// The office of the examples, changed.
fn office(change: impl Fn(String) -> String) -> (Project, Vec<Compartment>, Vec<Diagnostic>) {
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/office/main.bimowl"
    ))
    .unwrap();
    let (p, d) = load(
        "m.bimowl",
        &MemLoader([("m.bimowl".to_string(), change(src))].into()),
    );
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    let t = bimowl_qto::takeoff(&p, &g);
    let c = compartments(&p, &g, &t, &asked(&p));
    let w = warnings(&p, &g, &vec![("m.bimowl".into(), 1, 1); p.elements.len()]);
    (p, c, w)
}

/// Every type of wall, slab and door with minutes.
fn told_all(src: String) -> String {
    let line = |l: &str| match l.starts_with("type ") {
        true if l.contains("type wall") || l.contains("type slab") => format!("{l} fire REI 60\n"),
        true if l.contains("type door") => format!("{l} fire EI 30\n"),
        _ => format!("{l}\n"),
    };
    src.lines().map(line).collect()
}

#[test]
fn an_open_stair_joins_two_storeys() {
    let (p, all, _) = office(|s| s);
    assert_eq!(all.len(), 1, "no type says a word");
    let why = all[0].why(&p);
    assert!(
        why[0].starts_with("open round a stair L00/stair/stair from "),
        "{why:?}"
    );
    assert!(
        why.iter()
            .any(|w| w.starts_with("door D90 says no fire: x7")),
        "{why:?}"
    );

    let (p, all, w) = office(|s| {
        told_all(s) + "\nrule compartment area max 120 for lobby\nrule compartment levels max 1\n"
    });
    // the lobbies of 10.8 by 6 m over each other, by the stair; upstairs the office and the meeting room
    // have no wall between them; the wall of the corridor below ends 220 mm under the slab; two rooms stand alone
    assert_eq!(all.len(), 5, "{all:?}");
    assert!(
        (all[0].area - 2.0 * 64.8).abs() < 0.01 && all[0].levels.len() == 2,
        "{:?}",
        all[0]
    );
    assert_eq!(all[0].why(&p).len(), 1);
    assert_eq!(
        all[1].why(&p),
        ["no wall between L01/space/office and L01/space/meeting"]
    );
    assert_eq!(
        all[3].why(&p),
        [
            "a wall that ends 220 mm under the ceiling L00/wall/corridor-wall between L00/space/corridor and L00/space/meeting"
        ]
    );
    let said: Vec<&str> = w.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(
        said,
        [
            "the compartment of L00/space/lobby with 2 rooms is 130 m2 (max 120)",
            "the compartment of L00/space/lobby with 2 rooms runs over 2 levels (max 1)"
        ]
    );
}

#[test]
fn more_minutes_need_better_doors() {
    let more = |line: &str| {
        let line = line.to_string();
        office(move |s| told_all(s) + "\n" + &line + "\n").1.len()
    };
    // walls of 60, doors of 30 are not enough for 60; the plant has one, the risers are no rooms
    let sixty = more("rule compartment fire min EI 60");
    assert!(sixty < more("rule compartment fire min EI 30"), "{sixty}");
    let ninety = asked_of(
        Kind::Door,
        &bimowl_core::model::Fire {
            r: true,
            e: true,
            i: true,
            minutes: 90,
            by: None,
        },
    );
    assert_eq!(ninety.to_string(), "EI 60");
}

/// The stair of the office stands in the lobby; in a room of its own between good walls it is protected.
#[test]
fn a_stair_is_protected_or_not() {
    let rule = "\nrule exit protected min 1\n";
    let (_, _, w) = office(|s| told_all(s) + rule);
    let said: Vec<&str> = w.iter().map(|d| d.message.as_str()).collect();
    assert!(
        said.is_empty(),
        "nothing but the lobby is with it: {said:?}"
    );
    let (_, _, w) = office(|s| s + rule);
    assert_eq!(
        w[0].message,
        "L01: 0 of 1 stairs protected (min 1): stair not"
    );
    let hint = w[0].hint.clone().unwrap();
    assert!(
        hint.starts_with("it burns together with L00/space/"),
        "{hint}"
    );
}

/// The pack asks a model without minutes once, and one with them line by line, by the height of the building.
#[test]
fn a_pack_asks_by_height() {
    let said = |s: String| -> Vec<String> {
        let (_, _, w) = office(|_| s.clone());
        w.into_iter().map(|d| d.message).collect()
    };
    let bare = std::cell::RefCell::new(String::new());
    office(|s| {
        *bare.borrow_mut() = s.clone();
        s
    });
    let model = bare.into_inner();
    let plain: String = model
        .lines()
        .filter(|l| !l.starts_with("rule "))
        .map(|l| match l.find(" fire ") {
            Some(i) if l.starts_with("type ") => format!("{}\n", &l[..i]),
            _ => format!("{l}\n"),
        })
        .collect();
    assert!(said(plain.clone() + "rules tr\n").is_empty());
    let some = said(
        plain
            + "rule slab fire min REI 30 from 90000 high\nrule slab fire min REI 45 from 3000 high\nrule slab fire min REI 15\n",
    );
    assert!(some[0].contains("(min REI 45)"), "{some:?}");
}

/// `rules tr` by the height of a block of flats: minutes, protected stairs, storeys in one compartment.
#[test]
fn the_turkish_pack_follows_the_height() {
    let block = |storeys: usize| {
        let mut s = String::from(
            "building \"B\"\nrules tr\ngrid x A B at 0 8000\ngrid y 1 2 at 0 8000\n\
type slab S20 thickness 200 material concrete\ntemplate t\n  slab S20 within A/1 .. B/2\n\
\x20 space living within A/1 .. B/2 as flat.living\n",
        );
        for i in 0..=storeys {
            let with = if i < storeys { " use t" } else { "" };
            s += &format!("level L{i:02} at {}{with}\n", i * 3000);
        }
        let loader = MemLoader([("m.bimowl".to_string(), s)].into());
        let (p, d) = bimowl_core::resolve::load("m.bimowl", &loader);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let least = |kind: Kind| {
            let r = p
                .fires
                .iter()
                .find(|r| r.kind == kind && r.between.is_none());
            r.unwrap().least.minutes
        };
        let home = |of: &str| {
            let r = (p.exits.iter()).find(|r| r.of == of && r.uses.iter().any(|u| u == "living"));
            r.map(|r| r.value as u32)
        };
        let levels = p.compartments.iter().find(|r| r.of == "levels");
        (
            [Kind::Column, Kind::Slab].map(least),
            asked(&p).minutes,
            [home("count"), home("protected")],
            levels.map(|r| r.max as u32),
        )
    };
    assert_eq!(block(1), ([30, 30], 60, [None, None], None));
    assert_eq!(block(7), ([60, 60], 60, [None, None], None));
    assert_eq!(block(8), ([90, 90], 90, [Some(2), Some(1)], None));
    assert_eq!(block(11), ([120, 120], 90, [Some(2), Some(2)], Some(3)));
}

#[test]
fn a_wall_that_leaves_the_ceiling_free_holds_no_fire() {
    let all = |change: &dyn Fn(String) -> String| {
        let src = change(FLATS.to_string()).replace("masonry\n", "masonry fire REI 60\n");
        let src = src.replace("size 900x2100", "size 900x2100 fire EI 60");
        let (p, d) = load(
            "m.bimowl",
            &MemLoader([("m.bimowl".to_string(), src)].into()),
        );
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        let c = compartments(&p, &g, &bimowl_qto::takeoff(&p, &g), &asked(&p));
        c.iter().map(|c| c.why(&p)).collect::<Vec<_>>()
    };
    // two flats and a stair on two storeys; the wall within a flat says nothing
    let whole = all(&|s| s);
    assert_eq!(whole.len(), 6, "{whole:?}");
    // 2400 under a slab at 2800
    let low = |s: String| {
        s.replace(
            "wall W20 along A, B, C, D",
            "wall W20 along A, B, D\n  wall W20 along C height 2400",
        )
    };
    let why = all(&low).concat();
    let word = "a wall that ends 400 mm under the ceiling L00/wall/C.1-3 between L00/space/stair and L00/space/flat-2.living";
    assert!(why.iter().any(|w| w == word), "{why:?}");
    // a beam of 600, slab included, on it closes it; the one over L01 is of the roof
    let beam = |s: String| {
        let s = low(s).replace("template low\n", "type beam B40 section 200x600 material concrete\ntemplate low\n  column R at C/1, C/3\n  beam B40 along C\n");
        let s = s.replace("template roof\n", "template roof\n  beam B40 along C\n");
        s.replace(
            "type slab",
            "type column R section 200x200 material concrete\ntype slab",
        )
    };
    let why = all(&beam).concat();
    assert!(
        !why.iter().any(|w| w.contains("under the ceiling")),
        "{why:?}"
    );
}

/// A flat drawn as one room with its rooms in it is one home, its inner walls between nobody else.
#[test]
fn a_room_round_the_rooms_of_a_home_is_of_the_home() {
    let src = FLATS.replace(
        "template roof",
        "  space flat within A/1 .. B/3 as flat.1\n  space flat within C/1 .. D/3 as flat.2\ntemplate roof",
    );
    let (p, _) = load(
        "m.bimowl",
        &MemLoader([("m.bimowl".to_string(), src)].into()),
    );
    let p = p.unwrap();
    let g = bimowl_geom::build(&p);
    let names = bimowl_sides::Names::of(&p, &g, &bimowl_homes::homes(&p, &g));
    let home = |id: &str| {
        let at = p.elements.iter().position(|e| e.id().to_string() == id);
        names.home(at.unwrap())
    };
    assert!(home("L00/space/flat.1").is_some());
    assert_eq!(home("L00/space/flat.1"), home("L00/space/flat-1.living"));
    assert_ne!(home("L00/space/flat.1"), home("L00/space/flat.2"));
    assert_eq!(home("L00/space/stair"), None);
}

/// A hatch in the wall of a stair holds what its type says, and nobody leaves by it.
#[test]
fn a_hatch_holds_and_is_no_way() {
    let src = FLATS.replace(
        "template low\n",
        "type door H50 size 500x900 sill 900 fire EI 30\ntemplate low\n  door H50 on C between 1 and 2 at 500 as h\n  door H50 on 1 between A and B at 500 as out\n",
    ) + "rule door fire min EI 60 between living, bedroom and others\nrule door fire min EI 30 for H50\n";
    let (p, d) = load(
        "m.bimowl",
        &MemLoader([("m.bimowl".to_string(), src)].into()),
    );
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    let at = |id: &str| {
        p.elements
            .iter()
            .position(|e| e.id().to_string() == id)
            .unwrap()
    };
    let h = &g.items[at("L00/door/h")].solids[0];
    assert_eq!((h.z0, h.z1), (900.0, 1800.0));
    assert!(p.hatch(&p.elements[at("L00/door/h")]) && !p.hatch(&p.elements[at("L00/door/d1")]));
    let told = warnings(&p, &g, &vec![("m.bimowl".into(), 1, 1); p.elements.len()]);
    let told: Vec<&str> = told.iter().map(|d| d.message.as_str()).collect();
    let word =
        "door H50 between living, bedroom and others holds EI 30 (min EI 60): 2, first L00/door/h";
    assert!(told.contains(&word), "{told:?}");
    // the way out of the ground floor is no hatch
    let f = bimowl_lint::flow::floor(&p, &g, "L00");
    assert!(f.is_none_or(|f| f.outs.is_empty()));
}
