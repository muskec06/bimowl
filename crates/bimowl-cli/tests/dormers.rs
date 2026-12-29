// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `dormer W15 on house to south at B …`: its parts, where it ends, and what cannot be.

use std::path::{Path, PathBuf};
use std::process::Command;

fn run(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(args)
        .output();
    let out = out.expect("bimowl runs");
    let text = [out.stdout, out.stderr].concat();
    String::from_utf8_lossy(&text).into_owned()
}

/// A gable of 8 x 9 m with 80 %, 200 thick, over a knee wall; `line` is on its level.
fn house(name: &str, line: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dormers");
    std::fs::create_dir_all(&dir).expect("a folder");
    let file = dir.join(format!("{name}.bimowl"));
    let text = format!(
        "building \"Attic\"
grid x A..C at 0 4000 8000
grid y 1..2 at 0 9000
level L00 at 0
level RF at 1000
type wall W25 thickness 250 material masonry
type wall W15 thickness 150 material wood
type wall GL thickness 100 material glass mullion 50 every 1200
type slab S20 thickness 200 material concrete
type window F12 size 1200x1200 sill 900
rule slab span/thickness max 60
override L00
  slab S20 within A/1 .. C/2 as floor
  wall W25 loop A/1 .. C/2 height 1000 as knee
override RF
  slab S20 within A/1 .. C/2 fall 80 north south eaves 500 as house
  wall W25 along A, C from 1 to 2 under roof
{line}
"
    );
    std::fs::write(&file, text).expect("a model");
    file
}

const ONE: &str = "  dormer W15 on house to south at B width 2000 height 1800 window F12";

#[test]
fn all_from_one_line() {
    let file = house("one", ONE);
    let file = file.to_str().unwrap();
    let text = run(&["check", file]);
    assert!(text.starts_with("ok: "), "{text}");
    let shown = run(&["show", file, "RF/*/house.dormer-B*"]);
    for part in [
        "RF/slab/house.dormer-B.roof slab S20",
        "RF/opening/house.dormer-B.hole",
        "RF/wall/house.dormer-B.front wall W15",
        "RF/wall/house.dormer-B.east wall W15",
        "RF/wall/house.dormer-B.west wall W15",
        "RF/window/house.dormer-B.window window F12",
    ] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    // a front of 2.0 x 1.8; a cheek runs from 0.075 to where the tops of both roofs meet,
    // (1800 + 201.0 - 256.1) / 0.7 = 2492.7 back, and is 1800 - 0.7 v high, so
    // 2.418 x (1.748 + 0.055) / 2 = 2.179 m2
    let all = run(&["qto", file, "--by", "element"]);
    let row = |id: &str| {
        let mut of = all.lines().filter(|l| l.contains(id));
        of.next().unwrap_or_default().to_string()
    };
    let front = row("house.dormer-B.front");
    assert!(front.contains("gross_side_area 3.600 m2"), "{front}");
    assert!(front.contains("net_side_area 2.160 m2"), "{front}");
    for cheek in ["house.dormer-B.east", "house.dormer-B.west"] {
        let text = row(cheek);
        assert!(text.contains("length 2.418 m"), "{text}");
        assert!(text.contains("gross_side_area 2.179 m2"), "{text}");
    }
    assert!(run(&["clash", file]).contains(" 0 clashes"));
}

#[test]
fn with_a_gable_and_two_at_once() {
    let line = "  dormer W15 on house to north at A, B offset 2000 width 1900 height 1700 inset 300 window F12 gable 60 as nook";
    let file = house("two", line);
    let file = file.to_str().unwrap();
    assert!(run(&["check", file]).starts_with("ok: "));
    assert!(run(&["clash", file]).contains(" 0 clashes"));
    let ids = run(&["show", file, "RF/slab/nook*"]);
    assert!(
        ids.contains("nook-A.roof") && ids.contains("nook-B.roof"),
        "{ids}"
    );
    let ifc = Path::new(file).with_extension("ifc");
    run(&["build", file, "-o", ifc.to_str().unwrap()]);
    let back = run(&["import", ifc.to_str().unwrap()]);
    assert!(
        back.contains("ok: 2 levels, 12 walls, 4 slabs, 2 openings, 2 windows"),
        "{back}"
    );
}

/// A room of 8 x 9 m between the axes under that roof: from the floor at 0 up to 1000 at the sides
/// and 4600 in the middle.
const ROOM: &str = "override L00
  space living within A/1 .. C/2 as flat.living
  window F12 on 1 between A and C sill 100 at 500";

#[test]
fn a_room_under_the_slope() {
    let file = house("room", ROOM);
    let file = file.to_str().unwrap();
    let rows = run(&["qto", file, "--by", "element"]);
    let room = rows.lines().find(|l| l.contains("flat.living")).unwrap();
    // 8 x (9 x 1 + 9 x 3.6 / 2) = 201.6 m3; the net area is 7.75 x 8.75 m, and from 1.8 m on,
    // which the slope of 80 % has 1.0 m from the axis, it is 8 - 0.25 by 9 - 2 m
    for part in [
        " area 72.000 m2",
        "net_area 67.812 m2",
        "high_area 54.250 m2",
        "volume 201.600 m3",
    ] {
        assert!(room.contains(part), "{part}: {room}");
    }
    // another height by a rule: 2.0 m is 1.25 m from the axis
    let more = house(
        "rule",
        &format!("rule room headroom min 2000 for living\n{ROOM}"),
    );
    let rows = run(&["qto", more.to_str().unwrap(), "--by", "element"]);
    assert!(rows.contains("high_area 50.375 m2"), "{rows}");
    // what `rule room area` counts
    let small = house(
        "small",
        &format!("rule room area min 60 for living\n{ROOM}"),
    );
    let text = run(&["check", small.to_str().unwrap()]);
    let want = "net area over 1.80 m high 54.25 m2 (min 60)";
    assert!(text.contains(want), "{text}");
    let homes = run(&["homes", file]);
    assert!(
        homes.contains("net 67.8 (13.6 of it too low under a slope)"),
        "{homes}"
    );
}

/// A wall between two attic rooms reaches the roof of the level over it: 9 x 1 + 9 x 3.6 / 2 = 25.2 m2,
/// less 2 x 0.125 x (1 + 0.05) in the knee walls it ends on.
#[test]
fn a_wall_between_attic_rooms() {
    let file = house("between", ROOM);
    let text = std::fs::read_to_string(&file).unwrap().replace(
        "override RF",
        "  wall W15 along B from 1 to 2 under roof as split\noverride RF",
    );
    std::fs::write(&file, text).unwrap();
    let file = file.to_str().unwrap();
    let rows = run(&["qto", file, "--by", "element"]);
    let wall = rows.lines().find(|l| l.contains("wall/split")).unwrap();
    for part in ["height 4.600 m", "gross_side_area 24.938 m2"] {
        assert!(wall.contains(part), "{part}: {wall}");
    }
    let clash = run(&["clash", file]);
    assert!(clash.contains(" 0 clashes"), "{clash}");
}

/// Gables go through the corners to the outer faces, the lower walls under the eaves stop at them; a
/// low wall stops at a high one, which goes on over a low one.
#[test]
fn walls_of_unequal_height_meet() {
    let at = std::env::temp_dir().join("bimowl-corners");
    std::fs::create_dir_all(&at).unwrap();
    let file = at.join("main.bimowl");
    let text = "building \"Corners\"
grid x A..B every 8000
grid y 1..2 every 6000
level L00 at 0 use t
level RF at 1200 use r
type wall W thickness 200 material brick
type slab S thickness 200 material concrete
template t
  wall W along 1, 2
  wall W along A, B under roof
  wall W from A/1+(3000,0) to A/2+(3000,0) height 900 as low
  wall W from A/1+(3000,2000) to B/1+(0,2000) height 1200 as high
template r
  slab S within A/1 .. B/2 fall 70 north south eaves 500 as roof
";
    std::fs::write(&file, text).unwrap();
    let rows = run(&["qto", file.to_str().unwrap(), "--by", "element"]);
    // a gable: 6.2 x 1.2 + (3 x 2.1) less what the roof takes of its two outer ends
    let want = [
        ("1.A-B", "length 7.800 m"),
        ("A.1-2", "length 6.200 m"),
        ("A.1-2", "gross_side_area 13.733 m2"),
        // between the two knee walls, and a gap where the higher wall ends on it: none
        ("low", "length 5.800 m"),
        // from the middle of the low one to the inner face of the gable
        ("high", "length 4.900 m"),
    ];
    for (id, part) in want {
        let of = format!("wall/{id}");
        let wall = rows.lines().find(|l| l.contains(&of)).unwrap();
        assert!(wall.contains(part), "{part}: {wall}");
    }
}

#[test]
fn a_dormer_belongs_to_the_room_below() {
    let text = format!("{ONE}\n{ROOM}");
    let file = house("below", &text);
    let file = file.to_str().unwrap();
    let homes = run(&["homes", file]);
    assert!(homes.contains("looks s"), "{homes}");
    let heat = run(&["heat", file]);
    let row = |word: &str| {
        let mut of = heat.lines().filter(|l| l.contains(word));
        of.next().unwrap_or_default().to_string()
    };
    // two gables of 9 x 3.6 / 2 and the walls round it of 34 x 1 m less the window
    assert!(row(" W25 ").contains(" 65.0 "), "{heat}");
    // its front less the window, and both cheeks: 2.16 + 2 x 2.179
    assert!(row(" W15 ").contains(" 6.5 "), "{heat}");
    assert!(row(" F12 ").contains(" 2.9 "), "{heat}");
    // the roof along its slope less what the dormer takes, and its own: that hole is 2.0 x 2.493
    // of 1.2806, its roof the same plan of 1.005
    assert!(row(" S20 ").contains(" 90.8 "), "{heat}");
}

#[test]
fn what_cannot_be() {
    let says = |name: &str, line: &str, want: &str| {
        let text = run(&["check", house(name, line).to_str().unwrap()]);
        assert!(text.contains(want), "{want}: {text}");
    };
    let with = |a: &str, b: &str| ONE.replace(a, b);
    says(
        "e1",
        &with("south", "east"),
        "E0110 house does not fall to the east",
    );
    says("e2", &with("on house", "on hut"), "E0111 no slab \"hut\"");
    says("e3", &with("at B", "at 1"), "E0110 1 does not run across");
    says("e4", &with("1800", "1300"), "too low for F12");
    says("e5", &with("2000", "1400"), "1000 is free between");
    says("e6", &with("1800", "3500"), "past its face of house");
    says("e7", &with("at B", "at A"), "past its face of house");
    says("e8", &format!("{ONE} fall 78"), "never meets a roof");
    says("e9", &with("W15", "GL"), "no curtain wall");
    says("e10", &with("F12", "F13"), "E0104 unknown window type");
    says(
        "e11",
        &with("at B width", "at B, B width"),
        "runs into the one before it",
    );
    let other = with("at B", "at A offset 2000").replace("F12", "F12 as low");
    says(
        "e14",
        &format!("{ONE}\n{other}"),
        "runs into the one before it",
    );
    says(
        "e12",
        &format!("{ONE} fall 10 gable 60"),
        "`fall` (over its front) or",
    );
    says("e13", &with("at B ", ""), "E0020 dormer needs `at`");
}

/// Its window is on the level of the roof; the room it lights is under it.
#[test]
fn a_radiator_under_its_window() {
    let file = house("warm", ONE);
    let text = std::fs::read_to_string(&file).unwrap();
    let with = |window: &str| {
        let room = format!(
            "  space room within A/1 .. C/2 as attic\n  furnish attic: radiator under {window}\noverride RF\n"
        );
        std::fs::write(&file, text.replacen("override RF\n", &room, 1)).unwrap();
        run(&["check", file.to_str().unwrap()])
    };
    let said = with("house.dormer-B.window");
    assert!(said.contains("1 piece"), "{said}");
    let said = with("house.dormer-A.window");
    assert!(said.contains("E0142"), "{said}");
    assert!(
        said.contains("windows there: house.dormer-B.window"),
        "{said}"
    );
}

#[test]
fn a_place_beside_an_axis() {
    for (n, wrong) in ["at B+1300", "between B and C"].iter().enumerate() {
        let file = house(&format!("beside-{n}"), &ONE.replace("at B", wrong));
        let said = run(&["check", file.to_str().unwrap()]);
        assert!(said.contains("offset 1"), "{said}");
    }
    let file = house("beside", &ONE.replace("at B", "at B offset 700"));
    let said = run(&["check", file.to_str().unwrap()]);
    assert!(said.starts_with("ok"), "{said}");
}

/// The wall with the dormer is as high as the dormer: 1000 + 1800, with its
/// window; it says from where to where the room goes. The low ends of the slope are at the inside of the wall, 125 in:
/// 1000 + 0.8 x (125 + 20) = 1116 (20 before the wall), the ridge is 1000 + 0.8 x 4500 = 4600 high.
#[test]
fn a_room_and_its_plan() {
    let file = house("plan", ONE);
    let text = std::fs::read_to_string(&file).unwrap();
    let layered = text
        .replace(
            "thickness 250 material masonry",
            "layers plaster 20, wool 80, masonry 150",
        )
        .replacen(
            "override RF\n",
            "  space room within A/1 .. C/2 as attic\noverride RF\n",
            1,
        );
    std::fs::write(&file, layered).unwrap();
    let path = file.to_str().unwrap();
    let said = run(&["draw", path, "--room", "attic", "--tell"]);
    assert!(said.contains(", 1000 to 4600 high"), "{said}");
    let south = said
        .lines()
        .find(|l| l.contains(" south, "))
        .unwrap_or_default();
    assert!(south.contains("window F12, 1200 high at 1500"), "{said}");
    let north = said
        .lines()
        .find(|l| l.contains(" north, "))
        .unwrap_or_default();
    assert!(north.contains(" 1116 high"), "{said}");
}
