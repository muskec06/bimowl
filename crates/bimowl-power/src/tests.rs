// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

fn model(src: &str) -> (Project, Geometry) {
    let l = load_sources(
        "m.bimowl",
        &MemLoader([("m.bimowl".into(), src.into())].into()),
    );
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    (p, g)
}

/// A flat of three rooms and a bath, its board in the hall.
const FLAT: &str = r#"building "Flat"
grid x A B C at 0 5000 10000
grid y 1 2 3 at 0 3000 7000
level L00 at 0
level L01 at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
override L00..L01
  slab S20 within A/1 .. C/3
override L00
  wall W20 loop A/1 C/1 C/3 A/3 as ring
  wall W20 along 2 from A to C
  wall W20 along B from 1 to 3
  door D90 on 1 between A and B as in
  door D90 on 2 between A and B as living
  door D90 on B between 1 and 2 as bath
  door D90 on B between 2 and 3 as kitchen
  space hall within A/1 .. B/2 as hall
  space bath within B/1 .. C/2 as bath
  space living within A/2 .. B/3 as living
  space kitchen within B/2 .. C/3 as kitchen
  furnish hall: fuseboard on west
  furnish bath: washer on east, basin on south
  furnish kitchen: kitchen on north
"#;

#[test]
fn a_flat_has_its_circuits() {
    let (p, g) = model(FLAT);
    let f = circuits(&p, &g);
    assert_eq!(f.boards.len(), 1);
    let b = &f.boards[0];
    assert!(b.at.is_some());
    // each light, socket and fixed connection hangs on one circuit
    let mut on: Vec<usize> = b.circuits.iter().flat_map(|c| c.points.clone()).collect();
    on.sort_unstable();
    let wired = |x: &Point| ["light", "socket", "power"].contains(&x.sort);
    let all: Vec<usize> = (0..f.points.len())
        .filter(|i| wired(&f.points[*i]))
        .collect();
    assert_eq!(on, all);
    // the washer and the hob alone, the board's room first
    let own = b.circuits.iter().filter(|c| c.sort == Sort::Own);
    assert_eq!(own.map(|c| c.points.len()).collect::<Vec<_>>(), [1, 1]);
    assert_eq!(p.elements[b.circuits[0].rooms[0]].name, "hall");
    for c in &b.circuits {
        let most = if c.sort == Sort::Lights {
            LIGHTS
        } else {
            SOCKETS
        };
        assert!(c.points.len() <= most, "{c:?}");
    }
    // kitchen and bath share their sockets with no other room
    for name in ["kitchen", "bath"] {
        let mut has = b.circuits.iter().filter(|c| c.sort == Sort::Sockets);
        let with = has.find(|c| c.rooms.iter().any(|r| p.elements[*r].name == name));
        assert_eq!(with.unwrap().rooms.len(), 1, "{name}");
    }
}

#[test]
fn a_circuit_keeps_to_its_level_and_its_number() {
    // eleven lights in one row of rooms, and as many a storey higher
    let mut src = "building \"Row\"\ngrid x A..L every 3000\ngrid y 1 2 at 0 4000\nlevel L00 at 0\nlevel L01 at 3000\nlevel L02 at 6000\n\
type slab S20 thickness 200 material concrete\ntype wall W20 thickness 200 material masonry\n\
override L00..L02\n  slab S20 within A/1 .. L/2\noverride L00..L01\n"
        .to_string();
    for (i, w) in ('A'..='L').collect::<Vec<_>>().windows(2).enumerate() {
        src += &format!("  space bedroom within {}/1 .. {}/2 as r{i}\n", w[0], w[1]);
    }
    let (p, g) = model(&src);
    let f = circuits(&p, &g);
    for b in &f.boards {
        for c in &b.circuits {
            assert!(c.points.len() <= LIGHTS);
            let level = |r: &usize| &p.elements[*r].level;
            assert!(c.rooms.iter().all(|r| level(r) == level(&c.rooms[0])));
        }
    }
    let lights = f
        .boards
        .iter()
        .flat_map(|b| &b.circuits)
        .filter(|c| c.sort == Sort::Lights);
    assert_eq!(
        lights.map(|c| c.points.len()).collect::<Vec<_>>(),
        [9, 2, 9, 2]
    );
}

#[test]
fn a_rule_says_how_many_hang_on_one() {
    let most = |rules: &str, sort: Sort| {
        let (p, g) = model(&format!("{rules}{FLAT}"));
        let f = circuits(&p, &g);
        let all = f.boards.iter().flat_map(|b| &b.circuits);
        let of = all.filter(|c| c.sort == sort).map(|c| c.points.len());
        of.collect::<Vec<_>>()
    };
    let usual = most("", Sort::Lights);
    assert_eq!(usual.len(), 1);
    let one = most("rule circuit lights max 1\n", Sort::Lights);
    assert_eq!(one, vec![1; usual[0]]);
    // the room that allows least counts for the circuit it is on
    let bath = most("rule circuit lights max 1 for bath\n", Sort::Lights);
    assert_eq!(bath.iter().sum::<usize>(), usual[0]);
    assert!(bath.len() > 1 && bath.len() < one.len(), "{bath:?}");
    let sockets = most("rule circuit sockets max 2\n", Sort::Sockets);
    assert!(sockets.iter().all(|n| *n <= 2), "{sockets:?}");
    assert_eq!(
        sockets.iter().sum::<usize>(),
        most("", Sort::Sockets).iter().sum::<usize>()
    );
}

#[test]
fn a_home_has_as_many_as_the_rules_ask() {
    let own = |l: &str| match l {
        l if l.starts_with("  space ") => l.replace(" as ", " as flat-1."),
        l if l.starts_with("  furnish ") => l.replace("furnish ", "furnish flat-1."),
        l => l.to_string(),
    };
    let flat: Vec<String> = FLAT.lines().map(own).collect();
    let home = |rules: &str| model(&format!("{rules}{}\n", flat.join("\n")));
    let count = |rules: &str, of: &str| {
        let (p, g) = home(rules);
        let f = circuits(&p, &g);
        assert_eq!(f.boards.len(), 1);
        assert!(f.boards[0].home, "{}", f.boards[0].id);
        // divided or not, each point hangs on one
        let mut on: Vec<usize> = Vec::new();
        on.extend(f.boards[0].circuits.iter().flat_map(|c| &c.points));
        let n = on.len();
        on.sort_unstable();
        on.dedup();
        assert_eq!(on.len(), n);
        let said = warnings(&p, &g, &vec![("m".to_string(), 1, 1); p.elements.len()]);
        (f.boards[0].count(of), n, said)
    };
    let (one, all, _) = count("", "lights");
    assert_eq!(one, 1);
    let (two, same, said) = count("rules tr\n", "lights");
    assert_eq!((two, same, said.len()), (2, all, 0));
    // the flat has 66 m2 net: the line from 50 m2 holds, that from 75 does not
    let rules = "rule circuit count min 3\nrule circuit count min 6 from 50 m2\nrule circuit count min 7 from 75 m2\n";
    assert_eq!(count(rules, "count").0, 6);
    let (n, _, said) = count("rule circuit lights min 50\n", "lights");
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0].code, "W0596");
    let part = format!("points for {n} circuits of lights (min 50)");
    assert!(said[0].message.contains(&part), "{said:?}");
}

#[test]
fn a_cable_is_as_long_as_by_hand() {
    let (p, g) = model(FLAT);
    let f = circuits(&p, &g);
    let w = &ways(&p, &g, &f)[0];
    let of = |name: &str| {
        let k = f.boards[0].circuits.iter().position(|c| c.name == name);
        w[k.unwrap()].clone()
    };
    // cables lie 2500 over the floor and 100 off the walls, the board ends at 2000. Sockets of hall and
    // living room: 500 up, 1300 and 2900 along two walls to the first; 1300, 2300, through the door 400
    // and 600 to the second; 2200 down to each
    let s1 = of("S1");
    let hand = 500.0 + 4200.0 + 4600.0 + 2.0 * 2200.0;
    assert!(
        (s1.length - hand).abs() < 1.0,
        "{} by hand {hand}",
        s1.length
    );
    assert!(
        (s1.far - (500.0 + 4600.0 + 2200.0)).abs() < 1.0,
        "{}",
        s1.far
    );
    // the washer: round the hall to the door of the bath, round the bath to its socket 1100 high
    let m2 = of("M2");
    let hand = 500.0 + 1300.0 + 4600.0 + 1300.0 + 400.0 + 1300.0 + 4600.0 + 1300.0 + 1400.0;
    assert!(
        (m2.length - hand).abs() < 0.05 * hand,
        "{} by hand {hand}",
        m2.length
    );
    assert_eq!(w.iter().map(|w| w.lost).sum::<usize>(), 0);
}

#[test]
fn cables_go_up_once_and_only_from_a_board() {
    let up = FLAT.replace("override L00\n", "override L00..L01\n");
    let up = up.replace("level L01 at 3000", "level L01 at 3000\nlevel L02 at 6000");
    let up = up.replacen("override L00..L01", "override L00..L02", 1);
    let own = |l: &str| match l {
        l if l.starts_with("  space ") => l.replace(" as ", " as h."),
        l if l.starts_with("  furnish hall") => String::new(),
        l if l.starts_with("  furnish ") => l.replace("furnish ", "furnish h."),
        l => l.to_string(),
    };
    let lines: Vec<String> = up.lines().map(own).collect();
    let text = |more: &str| {
        let head = lines
            .join("\n")
            .replacen("override", "home h joins L00..L01\noverride", 1);
        format!("{head}\n{more}")
    };
    let (p, g) = model(&text(""));
    let f = circuits(&p, &g);
    assert!(ways(&p, &g, &f).iter().all(Vec::is_empty));
    let (p, g) = model(&text("override L00\n  furnish h.hall: fuseboard on west\n"));
    let f = circuits(&p, &g);
    assert_eq!(f.boards.len(), 1);
    let w = &ways(&p, &g, &f)[0];
    let on = |level: &str, sort: Sort| {
        let mut all = f.boards[0].circuits.iter().zip(w);
        let its = all.find(|(c, _)| {
            c.sort == sort && p.elements[c.rooms[0]].level == level && c.rooms.len() > 1
        });
        its.unwrap().1.clone()
    };
    let (low, high) = (on("L00", Sort::Sockets), on("L01", Sort::Sockets));
    // the same rooms a storey higher: 3000 more, once
    assert!(
        (high.length - low.length - 3000.0).abs() < 1.0,
        "{high:?} {low:?}"
    );
    assert!((high.far - low.far - 3000.0).abs() < 1.0);
    let sum = |w: &Way| w.on.iter().map(|o| o.length).sum::<f64>();
    assert!(w.iter().all(|w| (sum(w) - w.length).abs() < 1.0));
}

#[test]
fn a_board_stands_near_enough() {
    let said = |rule: &str| {
        let (p, g) = model(&FLAT.replacen("override", &format!("{rule}\noverride"), 1));
        let at: Vec<_> = (0..p.elements.len() as u32)
            .map(|i| ("m".to_string(), i, 1))
            .collect();
        let board = circuits(&p, &g).boards[0].at.unwrap() as u32;
        (warnings(&p, &g, &at), board)
    };
    assert!(said("rule circuit cable max 60000").0.is_empty());
    // the washer is farthest, 16.7 m by hand (above)
    let (w, board) = said("rule circuit cable max 16000");
    assert_eq!((w.len(), w[0].code, w[0].line), (1, "W0597", board));
    let m = &w[0].message;
    assert!(
        m.contains("M2 to bath is 16.7 m") && m.contains("(max 16.0)"),
        "{m}"
    );
}
