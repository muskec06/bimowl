// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl access`: which rooms one reaches on wheels.

use std::path::Path;
use std::process::Command;

fn run(args: &[&str]) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(args)
        .current_dir(root)
        .output();
    let out = out.expect("bimowl runs");
    let text = [out.stdout, out.stderr].concat();
    String::from_utf8_lossy(&text).into_owned()
}

const STEP: &str = "a step of 50 mm, 20 at most, before L00/door/entrance";
const DOOR: &str = "L01/door/narrow is 800 wide: 700 clear, needs 800";

#[test]
fn a_step_and_a_narrow_door_are_named_and_nothing_else() {
    let said = run(&["check", "tests/fixtures/access"]);
    assert_eq!(said.matches(" warning ").count(), 2, "{said}");
    assert_eq!(said.matches("W0628").count(), 2, "{said}");
    assert!(said.contains(STEP) && said.contains(DOOR), "{said}");
}

#[test]
fn the_command_says_who_is_behind_each() {
    let said = run(&["access", "tests/fixtures/access"]);
    assert!(said.contains("reaches 0 of 6 rooms"), "{said}");
    assert!(said.contains(&format!("not 6: {STEP}")), "{said}");
    assert!(
        said.contains(&format!("not 1: {DOOR}\n    L01/space/wc\n")),
        "{said}"
    );
    let json = run(&["access", "tests/fixtures/access", "--json"]);
    assert!(
        json.contains(&format!(
            "\"reached\":false,\"why\":[\"{STEP}\", \"{DOOR}\"]"
        )),
        "{json}"
    );
}

/// 600 mm up at 6 %, a rest after 300: two legs of 5 m and one landing; the IFC has it again.
#[test]
fn a_ramp_beside_the_steps_leads_to_the_door() {
    let model = "tests/fixtures/approach";
    let said = run(&["check", model]);
    assert!(said.starts_with("ok:"), "{said}");
    assert!(run(&["access", model]).contains("reaches 2 of 2 rooms"));
    let ramp = "ramp south 1.5 m wide, 11.5 m long, 6.0 %";
    assert!(run(&["stats", model]).contains(ramp));
    let ifc = Path::new(env!("CARGO_TARGET_TMPDIR")).join("approach.ifc");
    let ifc = ifc.to_str().expect("a path");
    run(&["build", model, "-o", ifc]);
    let text = std::fs::read_to_string(ifc).expect("the file");
    assert!(text.contains("'ramp.1.south.2'"));
    let [own, back] = [model, ifc].map(|m| run(&["qto", m, "--by", "element"]));
    let line = |s: &str| {
        let all = s.lines().find(|l| l.contains("ramp.1.south.2"));
        all.map(str::to_string)
    };
    assert!(line(&own).is_some(), "{own}");
    assert_eq!(line(&own), line(&back));
}

/// 800 up at 8 % with one landing of 1500 takes 11.5 m; on 10 m it is steeper, and the length is named.
#[test]
fn a_ramp_for_people_leads_to_the_floor_above() {
    let model = "tests/fixtures/inner-ramp";
    let said = run(&["check", model]);
    assert!(said.starts_with("ok:"), "{said}");
    assert!(run(&["access", model]).contains("reaches 2 of 2 rooms"));
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let ifc = dir.join("inner-ramp.ifc");
    let ifc = ifc.to_str().expect("a path");
    run(&["build", model, "-o", ifc]);
    let ramp = "L00/ramp/up -: count 1, length 11.500 m, area 17.250 m2, volume 3.450 m3";
    for of in [model, ifc] {
        let all = run(&["qto", of, "--by", "element"]);
        assert!(all.contains(ramp), "{all}");
    }
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/inner-ramp/main.bimowl"),
    );
    let text = text.expect("the fixture");
    let short = dir.join("inner-ramp.bimowl");
    std::fs::write(&short, text.replace("B/1+(10000,900)", "B/1+(8500,900)")).expect("written");
    let said = run(&["check", short.to_str().expect("a path")]);
    let want = "W0520 ramp L00/ramp/up climbs 9.4 %, max 8";
    assert!(
        said.contains(want) && said.contains("11.5 m long"),
        "{said}"
    );
}

/// An example that does not ask is not warned; the command tells it all the same.
#[test]
fn a_tower_is_told_when_asked() {
    assert!(!run(&["check", "examples/tower-30"]).contains("W0628"));
    let said = run(&["access", "examples/tower-30"]);
    assert!(said.contains("not 170: a step of 150 mm"), "{said}");
    // one line with a `ramp` at the front door, and the lifts do the rest
    let said = run(&["access", "examples/podium-tower"]);
    assert!(said.contains("reaches 76 of 76 rooms"), "{said}");
}
