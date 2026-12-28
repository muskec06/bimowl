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
