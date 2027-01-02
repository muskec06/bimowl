// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use crate::{Layout, SETS, holds, layout};
use bimowl_core::lang::ast::PieceItem;
use bimowl_core::model::{Kind, Piece, PiecePlace, Point2, Project, Spot};
use bimowl_core::resolve::{MemLoader, load_sources};
use bimowl_geom::Geometry;

/// One room with a door in the south, a window in the north and `more`.
fn text(w: u32, d: u32, more: &[String]) -> String {
    let mut s = format!(
        "grid x A B at 0 {w}\ngrid y 1 2 at 0 {d}\nlevel L00 at 0 use t\nlevel L01 at 3000 use t\n\
         level RF at 6000\ntype wall W20 thickness 200 material masonry\n\
         type slab S20 thickness 200 material concrete\ntype door D80 size 800x2100\n\
         type window F12 size 1000x1400 sill 900\n"
    );
    let (types, lines): (Vec<_>, Vec<_>) = more.iter().partition(|l| l.starts_with("type"));
    for l in types {
        s += &format!("{l}\n");
    }
    s += "template t\n  slab S20 within A/1 .. B/2\n  wall W20 along 1, 2\n  wall W20 along A, B\n\
          \x20 door D80 on 1 between A and B as door\n  window F12 on 2 between A and B as window\n\
          \x20 space living within A/1 .. B/2 as room\n";
    for l in lines {
        s += &format!("  {l}\n");
    }
    s
}

fn load(text: &str) -> (Project, Geometry, Vec<String>) {
    let l = MemLoader([("t.bimowl".to_string(), text.to_string())].into());
    let r = load_sources("t.bimowl", &l);
    let errors: Vec<String> = r.diags.iter().map(ToString::to_string).collect();
    let p = r.project.unwrap_or_else(|| panic!("{errors:?}\n{text}"));
    let g = bimowl_geom::build(&p);
    let bad = bimowl_lint::lint(&p, &g, &r.origins);
    let bad = bad.iter().map(ToString::to_string);
    let bad = bad.filter(|d| d.contains("W054")).collect();
    (p, g, bad)
}

fn make(w: u32, d: u32, sets: &[&'static str], n: Option<u32>) -> (Layout, u32) {
    let (p, g, _) = load(&text(w, d, &[]));
    let room = p.elements.iter().position(|e| e.kind() == Kind::Space);
    layout(&p, &g, room.unwrap(), sets, n, &[], false).unwrap()
}

/// Whatever a set does in a room, small or large, the checks have nothing against it, and what
/// is written reads the same.
#[test]
fn every_set_is_sound_in_every_room() {
    let full: u32 = std::thread::scope(|s| {
        let each = SETS.map(|set| s.spawn(move || in_every_room(set)));
        each.map(|t| t.join().unwrap()).iter().sum()
    });
    assert!(full >= 50, "only {full} rooms of 133 got all");
}

/// In how many rooms nothing is left out.
fn in_every_room(set: &'static str) -> u32 {
    let mut full = 0;
    for (w, d) in [
        (1500, 2000),
        (2000, 2600),
        (2600, 3800),
        (3400, 3400),
        (4200, 5200),
        (7000, 3200),
        (9000, 8000),
    ] {
        let (l, n) = make(w, d, &[set], None);
        if w == 3400 {
            assert_eq!((l.clone(), n), make(w, d, &[set], None), "{set} {w}x{d}");
        }
        let lines = [l.declarations(), l.text("room")].concat();
        let (p, g, bad) = load(&text(w, d, &lines));
        assert!(bad.is_empty(), "{set} {w}x{d}: {bad:?}\n{lines:#?}");
        let each = PieceItem::all("room", l.lines.iter().flatten());
        let made = p.elements_on("L00").filter(|e| e.kind() == Kind::Piece);
        assert_eq!(made.count(), each.len());
        assert!(!l.left.is_empty() || !l.lines.is_empty());
        full += u32::from(l.left.is_empty());
        // the storey above is the same
        let up = p.elements.iter().rposition(|e| e.kind() == Kind::Space);
        assert!(holds(&p, &g, up.unwrap(), &l), "{set} {w}x{d}");
    }
    full
}

/// What two models worked out by hand for an office: islands, visitors across the desk, tables of a café.
#[test]
fn an_office_is_furnished_as_one_works_in_it() {
    let said = |w, d, set, n| make(w, d, &[set], n).0;
    let open = said(14_000, 6400, "office", Some(14));
    assert_eq!(
        open.text("open"),
        ["furnish open: desk x14 spread by 6, chair before desk"]
    );
    assert_eq!(open.summary(), "desk x14, chair x14");
    let own = said(4300, 6400, "private", None);
    assert_eq!(own.summary(), "DESK-18, chair x3, shelf x2");
    // who sits there does not have the door (south) behind
    assert!(
        !own.text("own")[0].contains("on north"),
        "{:?}",
        own.text("own")
    );
    assert!(
        said(2600, 3000, "private", None)
            .left
            .iter()
            .any(|l| l.contains("visitors"))
    );
    let cafe = said(7000, 6300, "cafe", None);
    assert!(
        cafe.left.is_empty() && cafe.summary().contains("chair x12"),
        "{:?}",
        cafe
    );
}

/// How many it is for changes what one gets, and what is missing is said.
#[test]
fn a_set_is_for_so_many() {
    let seats = |n| make(9000, 8000, &["living"], Some(n)).0.summary();
    assert_eq!(seats(2), "SOFA2, rug, coffee-table, lowboard");
    assert_eq!(seats(3), "sofa, rug, coffee-table, lowboard");
    assert_eq!(seats(5), "sofa, rug, coffee-table, armchair x2, lowboard");
    assert_eq!(
        seats(8),
        "sofa x2, rug, coffee-table, armchair x2, lowboard"
    );
    let (l, _) = make(4200, 5200, &["office"], Some(12));
    let desks = l.lines.iter().flatten().filter(|x| x.piece.text == "desk");
    let k = desks.count();
    assert!((3..12).contains(&k), "{}", l.summary());
    assert_eq!(l.left, [format!("{} of 12 desks left out", 12 - k)]);
    let (l, _) = make(9000, 8000, &["living", "dining"], Some(6));
    assert!(l.left.is_empty(), "{:?}", l.left);
    assert!(l.summary().contains("chair x6"), "{}", l.summary());
    let (l, _) = make(1500, 2000, &["bedroom"], Some(2));
    assert!(l.lines.is_empty() || !l.left.is_empty(), "{}", l.summary());
}

/// Sets that share a thing have it once, and many sets for one small room still come to an end.
#[test]
fn sets_that_overlap() {
    let once = |sets: &[&'static str], n| {
        let (l, _) = make(7000, 3200, sets, n);
        let (_, _, bad) = load(&text(
            7000,
            3200,
            &[l.declarations(), l.text("room")].concat(),
        ));
        assert!(bad.is_empty(), "{sets:?}: {bad:?}");
        l.summary()
    };
    assert_eq!(
        once(&["reception", "waiting"], None).matches("rug").count(),
        1
    );
    assert_eq!(
        once(&["kitchen", "dining"], Some(4))
            .matches("table")
            .count(),
        1
    );
    once(
        &["office", "meeting", "reception", "kitchen", "waiting"],
        Some(8),
    );
}

/// Curtains, lamps and the like come on top of what stands, and nothing is in the way of them.
#[test]
fn a_dressed_room_is_still_sound() {
    let mut words: Vec<String> = Vec::new();
    for set in SETS {
        for (w, d) in [(3000, 3600), (4800, 5200), (7000, 5000)] {
            let (p, g, _) = load(&text(w, d, &[]));
            let room = p.elements.iter().position(|e| e.kind() == Kind::Space);
            let made = |dressed| {
                layout(&p, &g, room.unwrap(), &[set], None, &[], dressed)
                    .unwrap()
                    .0
            };
            let (plain, l) = (made(false), made(true));
            assert_eq!(plain.lines[..], l.lines[..plain.lines.len()], "{set}");
            let mut more = l.declarations();
            more.extend(l.text("room"));
            let (_, _, bad) = load(&text(w, d, &more));
            assert!(bad.is_empty(), "{set} {w}x{d}: {bad:?}\n{more:?}");
            words.extend(
                l.lines[plain.lines.len()..]
                    .concat()
                    .iter()
                    .map(|x| x.piece.text.clone()),
            );
        }
    }
    for w in ["panel", "curtain", "floor-lamp", "plant", "pendant", "art"] {
        assert!(words.iter().any(|x| x == w), "no {w}: {words:?}");
    }
}

/// Two doors of the level that meet are no fault of the furniture, also in a room too small for
/// a rug.
#[test]
fn doors_that_meet_leave_the_room_its_furniture() {
    let two = |second: &str| {
        let src = text(1900, 2400, &[]).replace(
            "  window F12",
            &format!(
                "  door D80 on A between 1 and 2 at {second} into room as other\n  window F12"
            ),
        );
        let (p, g, bad) = load(&src);
        let room = p.elements.iter().position(|e| e.kind() == Kind::Space);
        (
            layout(&p, &g, room.unwrap(), &["wc"], None, &[], false)
                .unwrap()
                .0
                .lines
                .len(),
            bad,
        )
    };
    let (n, bad) = two("150");
    assert!(bad.len() == 1 && bad[0].contains("W0542"), "{bad:?}");
    assert!(n > 0);
}

#[test]
fn a_bath_has_what_one_asks_for_besides() {
    let (p, g, _) = load(&text(3000, 3400, &[]));
    let room = p.elements.iter().position(|e| e.kind() == Kind::Space);
    let (l, _) = layout(
        &p,
        &g,
        room.unwrap(),
        &["bath"],
        None,
        &["shower", "washer"],
        false,
    )
    .unwrap();
    assert_eq!(l.summary(), "shower, toilet, basin, washer");
    assert!(l.left.is_empty(), "{:?}", l.left);
    let (l, _) = make(3000, 3600, &["kitchen"], Some(2));
    assert!(l.summary().contains("TABLE-2, chair x2"), "{}", l.summary());
}

/// One eats beside the rug of the sofa where the room has the place: no middle of a table or a chair is over it.
#[test]
fn a_table_beside_the_rug() {
    use bimowl_geom::{furniture, poly::inside};
    let (p, g, _) = load(&text(6500, 5200, &[]));
    let room = p.elements.iter().position(|e| e.kind() == Kind::Space);
    let room = room.unwrap();
    let (l, _) = layout(&p, &g, room, &["living", "dining"], Some(4), &[], false).unwrap();
    let mut t = bimowl_lint::Trial::new(&p, &g, room);
    for (n, x) in &l.types {
        t.declare(n, *x);
    }
    let lines = l.lines.iter().flatten();
    let all = PieceItem::all("room", lines);
    let all = t.put(&all).unwrap();
    let rug = all.iter().find(|x| x.1.shape == "rug").unwrap();
    let rug = furniture::outline("rug", &rug.0, 0.0);
    let mut seats = all
        .iter()
        .filter(|x| ["table", "chair"].contains(&x.1.shape));
    assert_eq!(seats.clone().count(), 5, "{}", l.summary());
    assert!(
        !seats.any(|x| inside(x.0.at(0.0, x.0.depth / 2.0), &rug)),
        "{}",
        l.summary()
    );
}

/// A radiator under the window of a dormer, which is on the level of the roof, has its place too.
#[test]
fn under_a_dormer_a_radiator_stands() {
    let (p, g, _) = load(
        "grid x A..C at 0 4000 8000
grid y 1..2 at 0 9000
level L00 at 0
level RF at 1000
type wall W25 thickness 250 material masonry
type wall W15 thickness 150 material wood
type slab S20 thickness 200 material concrete
type window F12 size 1200x1200 sill 900
override L00
  slab S20 within A/1 .. C/2 as floor
  wall W25 loop A/1 .. C/2 height 1000 as knee
  space bath within A/1 .. C/2 as bath
  furnish bath: radiator under house.dormer-B.window
override RF
  slab S20 within A/1 .. C/2 fall 80 north south eaves 500 as house
  wall W25 along A, C from 1 to 2 under roof
  dormer W15 on house to south at B width 2000 height 1800 window F12
",
    );
    let room = p.elements.iter().position(|e| e.kind() == Kind::Space);
    let mut t = bimowl_lint::Trial::heated(&p, &g, room.unwrap());
    let mut free = |x: f64| {
        let toilet = Piece {
            piece_type: "toilet".into(),
            room: "bath".into(),
            place: PiecePlace::Free(Spot {
                back: Point2::new(x, 125.0),
                front: Point2::new(0.0, 1.0),
                width: 370.0,
                left: false,
                up: 0.0,
            }),
            gap: None,
        };
        t.put(&[("bath.toilet".to_string(), toilet)]).is_some() && t.sound(false)
    };
    assert!(free(1500.0));
    assert!(!free(4000.0));
}

/// What was left out says why: the slope, or the piece that took its place.
#[test]
fn what_is_left_out_says_why() {
    let attic = |deep: u32, low: u32| {
        format!(
            "grid x A..C at 0 4000 8000\ngrid y 1..2 at 0 {deep}\nlevel L00 at 0\nlevel RF at {low}\n\
             type wall W25 thickness 250 material masonry\ntype slab S20 thickness 200 material concrete\n\
             override L00\n  slab S20 within A/1 .. C/2 as floor\n\
             \x20 wall W25 loop A/1 .. C/2 height {low} as knee\n  space child within A/1 .. C/2 as child\n\
             override RF\n  slab S20 within A/1 .. C/2 fall 40 north south eaves 500 as house\n\
             \x20 wall W25 along A, C from 1 to 2 under roof\n"
        )
    };
    let left = |src: String| {
        let (p, g, _) = load(&src);
        let room = p.elements.iter().position(|e| e.kind() == Kind::Space);
        let made = layout(&p, &g, room.unwrap(), &["child"], Some(1), &[], false);
        made.unwrap().0.left
    };
    assert_eq!(left(attic(9000, 1000)), [""; 0]);
    let slope = "the slope is too low for it";
    let told = left(attic(4500, 600));
    assert_eq!(
        told,
        [
            format!("bed 1 of 1 left out: {slope}"),
            format!("wardrobe left out: {slope}")
        ]
    );
}

/// Under a slope no curtain runs along a gable and no picture hangs over the eaves.
#[test]
fn a_dressed_attic_hangs_nothing_under_the_eaves() {
    let src = "grid x A..C at 0 4000 8000\ngrid y 1..2 at 0 9000\nlevel L00 at 0\nlevel RF at 1000\n\
        type wall W25 thickness 250 material masonry\ntype slab S20 thickness 200 material concrete\n\
        type window F12 size 1200x1200 sill 900\noverride L00\n  slab S20 within A/1 .. C/2 as floor\n\
        \x20 wall W25 along 1, 2 from A to C height 1000 as knee\n  wall W25 along A, C from 1 to 2 under roof as gable\n\
        \x20 window F12 on C between 1 and 2\n  space bed within A/1 .. C/2 as bedroom\n\
        override RF\n  slab S20 within A/1 .. C/2 fall 40 north south eaves 500 as house\n";
    let (p, g, _) = load(src);
    let room = p.elements.iter().position(|e| e.kind() == Kind::Space);
    let made = layout(&p, &g, room.unwrap(), &["bedroom"], Some(2), &[], true);
    let said = made.unwrap().0.summary();
    assert!(said.contains("bed"), "{said}");
    assert!(!said.contains("curtain") && !said.contains("art"), "{said}");
}

/// A bedroom named after a child gets one single bed, whatever its size.
#[test]
fn a_bedroom_of_a_child_gets_a_single_bed() {
    let set = |name: &str| {
        let src = format!(
            "grid x A..B at 0 5000\ngrid y 1..2 at 0 5000\nlevel L00 at 0\ntype wall W20 thickness 200 material masonry\n\
             override L00\n  wall W20 loop A/1 .. B/2 as out\n  space bedroom within A/1 .. B/2 as {name}\n"
        );
        let (p, _, _) = load(&src);
        let room = p.elements.iter().position(|e| e.kind() == Kind::Space);
        crate::set_of(&p, room.unwrap())
    };
    assert_eq!(set("house.child-1"), Some("child"));
    assert_eq!(set("kids"), Some("child"));
    assert_eq!(set("house.bedroom-2"), Some("bedroom"));
}

/// Coats hang in the hall one enters a home by; halls further in and upstairs get a console, and what is
/// no home stays as it is.
#[test]
fn a_hall_is_furnished_by_its_front_door() {
    let of = |home: &str| {
        let src = format!(
            "grid x A B C at 0 4000 9000\ngrid y 1 2 3 at 0 3000 8000\nlevel L00 at 0 use t\nlevel RF at 3000\n\
             type wall W20 thickness 200 material masonry\ntype door D90 size 900x2100\ntemplate t\n  \
             wall W20 along 1, 2, 3\n  wall W20 along A, B, C\n  door D90 on 1 between A and B as front\n  \
             door D90 on 2 between A and B as inner\n  space hall within A/1 .. B/2 as {home}hall\n  \
             space hall within A/2 .. B/3 as {home}pass\n  space store within B/1 .. C/2 as {home}store\n  \
             space dressing within B/2 .. C/3 as {home}dressing\n"
        );
        let (p, g, _) = load(&src);
        let rooms = (0..p.elements.len()).filter(|i| p.elements[*i].kind() == Kind::Space);
        let sets: Vec<_> = rooms.map(|i| (i, crate::set_of(&p, i))).collect();
        let words: Vec<String> = (sets.iter())
            .filter_map(|(i, s)| Some(layout(&p, &g, *i, &[(*s)?], None, &[], false)?.0.summary()))
            .collect();
        (sets.into_iter().map(|x| x.1).collect::<Vec<_>>(), words)
    };
    let (sets, words) = of("house.");
    assert_eq!(
        sets,
        [
            Some("hall"),
            Some("landing"),
            Some("store"),
            Some("dressing")
        ]
    );
    assert_eq!(words[0], "COATS, SHOES, mirror, SEAT");
    assert_eq!(words[1], "CONSOLE, mirror");
    assert!(words[2].starts_with("shelf x"), "{words:?}");
    assert!(
        words[3].contains("open-wardrobe") && words[3].contains("GLASS"),
        "{words:?}"
    );
    assert_eq!(of("").0, [None, None, Some("store"), Some("dressing")]);
}

/// Uses named for many rooms at once go where they belong, not into each of them.
#[test]
fn each_room_takes_the_uses_that_suit_it() {
    use crate::share;
    let all = [Some("living"), Some("kitchen"), Some("bath"), Some("hall")];
    let of = |sets: &[&'static str]| share(sets, &all);
    let many = of(&["living", "dining", "kitchen", "bath", "hall"]).unwrap();
    let want: [&[&str]; 4] = [&["living", "dining"], &["kitchen"], &["bath"], &["hall"]];
    assert_eq!(many, want);
    // rooms that are not named keep their own
    let two = of(&["living", "dining"]).unwrap();
    assert_eq!(two, want);
    let office = [Some("living"), Some("office")];
    let desk = share(&["living", "study"], &office).unwrap();
    assert_eq!(desk, [["living"], ["study"]]);
    // nobody here is a room for that
    assert_eq!(share(&["living", "wc"], &[Some("living")]), Err("wc"));
    assert_eq!(share(&["wc", "bath"], &[Some("office")]), Err("wc"));
    // one thing for one room is meant
    assert_eq!(share(&["bath"], &[Some("store")]), Ok(vec![vec!["bath"]]));
    // a room without a use of its own takes what is said
    assert_eq!(
        share(&["office", "wc"], &[None]),
        Ok(vec![vec!["office", "wc"]])
    );
}

/// A living room open to the kitchen has no wall in the west: nothing hangs or stands with its back there.
#[test]
fn nothing_is_put_against_the_side_without_a_wall() {
    let src = "grid x A B C at 0 4000 9000\ngrid y 1 2 at 0 4500\nlevel L00 at 0 use t\nlevel RF at 3000\n\
        type wall W20 thickness 200 material masonry\ntype door D90 size 900x2100\ntemplate t\n  \
        wall W20 along 1, 2\n  wall W20 along A, C\n  door D90 on 1 between A and B as door\n  \
        space kitchen within A/1 .. B/2 as home.kitchen\n  space living within B/1 .. C/2 as home.living\n";
    let (p, g, _) = load(src);
    let room = (p.elements.iter()).position(|e| e.name == "home.living");
    let made = layout(&p, &g, room.unwrap(), &["living"], Some(3), &[], true).unwrap();
    let text = made.0.text("home.living").join("\n");
    assert!(text.contains("art ") && text.contains("lowboard"), "{text}");
    for piece in ["art on west", "lowboard on west", "panel along west"] {
        assert!(!text.contains(piece), "{text}");
    }
    let hung = format!(
        "{src}  furnish home.living: art on west, mirror on east, sofa on north, mirror over sofa as glass\n"
    );
    let (p, g, _) = load(&hung);
    let said = bimowl_lint::lint(&p, &g, &vec![(String::new(), 1, 1); p.elements.len()]);
    let said: Vec<_> = said.iter().filter(|d| d.code == "W0642").collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].message.contains("home.living.art hangs"),
        "{said:?}"
    );
}

/// Coats and benches leave the way through a hall as wide as one walks.
#[test]
fn a_narrow_hall_keeps_its_way() {
    let of = |wide: u32| {
        let src = format!(
            "grid x A B at 0 {wide}\ngrid y 1 2 at 0 6000\nlevel L00 at 0 use t\nlevel RF at 3000\n\
             type wall W20 thickness 200 material masonry\ntype door D90 size 900x2100\ntemplate t\n  \
             wall W20 along *\n  door D90 on 1 between A and B as front\n  \
             space hall within A/1 .. B/2 as home.hall\n"
        );
        let (p, g, _) = load(&src);
        let room = p.elements.iter().position(|e| e.kind() == Kind::Space);
        let l = layout(&p, &g, room.unwrap(), &["hall"], None, &[], false)
            .unwrap()
            .0;
        l.text("home.hall").join("\n")
    };
    assert!(of(2000).contains("COATS"));
    // 1300 between the walls less 400 of coats leaves 900, 1200 does not
    assert!(of(1510).contains("COATS"), "{}", of(1510));
    let narrow = of(1400);
    assert!(
        !narrow.contains(" along ") && !narrow.contains("COATS on east"),
        "{narrow}"
    );
}
