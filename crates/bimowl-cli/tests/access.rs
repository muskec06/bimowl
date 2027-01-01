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

/// The model with other words in it, `check`ed or asked for its access.
fn changed(model: &str, name: &str, words: &[(&str, &str)], ask: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(model).join("main.bimowl"));
    let mut text = text.expect("the model");
    for (a, b) in words {
        assert!(text.contains(a), "{a}");
        text = text.replace(a, b);
    }
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&at, text).expect("written");
    run(&[ask, at.to_str().expect("a path")])
}

/// Two bays of 3700 beside the eastern lifts on both floors; from the far row it is too far, and a
/// bay of 2500 has no room beside the car.
#[test]
fn bays_for_chairs_lie_near_the_lift() {
    let tower = "examples/podium-tower";
    let said = run(&["access", tower]);
    assert!(said.contains("4 bays have room for a chair"), "{said}");
    assert!(
        said.contains("2 in B1/parking/3.F-G: 6.3 to 10.2 m to B2/lift/lift-e.1"),
        "{said}"
    );
    let near = ("lift max 15000", "lift max 8000");
    let said = changed(tower, "near.bimowl", &[near], "check");
    let want = "W0631 bays for a chair within 8 m of a lift: 2, 4 asked";
    assert!(said.contains(want), "{said}");
    let alone = ("rule parking count min 4 for chairs", "");
    let said = changed(tower, "far.bimowl", &[near, alone], "check");
    assert!(said.contains("W0631 10.2 m from bay 2 of B"), "{said}");
    let slim = ("size 3700x5000", "size 3000x5000");
    let said = changed(tower, "slim.bimowl", &[slim], "check");
    assert!(said.contains("within 15 m of a lift: 0, 4 asked"), "{said}");
    let own = (
        "rule parking count",
        "rule parking width min 3000 for chairs\nrule parking count",
    );
    let said = changed(tower, "own.bimowl", &[slim, own], "check");
    assert!(!said.contains("W0631"), "{said}");
}

/// 1100 deep is too short for a chair 1200 long.
#[test]
fn a_car_too_small_for_a_chair_is_told() {
    let small = ("size 1100x1400", "size 1000x1100");
    let said = changed("tests/fixtures/access", "car.bimowl", &[small], "access");
    let want = "has a car of 1000 x 1100 and a door of 900: a chair needs 800 x 1200 and 800";
    assert!(said.contains(want), "{said}");
}

/// What two models lost calls on: a rule for the other sort of ramp, a slope on the ramp of a paving, a room
/// split twice, a window on two lines of walls; the sheet of the plot says how steep the ramp is.
#[test]
fn what_the_access_runs_met() {
    let told = |name: &str, a: &str, b: &str, ask: &str| {
        changed("tests/fixtures/approach", name, &[(a, b)], ask)
    };
    let rule = "rule ramp slope max 6 for people";
    let cars = told("met-a.bimowl", rule, "rule ramp slope max 6", "check");
    assert!(
        cars.contains("W0005 this rule is for cars, and every ramp here is for people")
            && cars.contains("rule ramp slope max … for people"),
        "{cars}"
    );
    let way = "ramp south width 1500 at 9000";
    let steep = told("met-b.bimowl", way, &format!("{way} slope 6"), "check");
    assert!(
        steep.contains("one line sets that: `rule ramp slope max 6 for people`"),
        "{steep}"
    );
    let door = "door D90 on 1 between A and B as entrance";
    let two = told(
        "met-c.bimowl",
        door,
        "door D90 on A, C between 1 and 2",
        "check",
    );
    assert!(two.contains("a door goes on one line of walls"), "{two}");
    let split = "space hall within B/1 .. C/2 as hall";
    let rooms = "region east within B/1 .. C/2
  rooms in east along x wall W20: wash 2400, hall rest
  rooms in east.wash along y wall W20: wc 2800, store rest
  door D90 between east.wash.wc and east.hall";
    let (region, rooms) = rooms.split_once('\n').expect("two parts");
    let words = [
        (split, rooms),
        ("level L00 at 0\n", &format!("{region}\nlevel L00 at 0\n")),
    ];
    let named = changed("tests/fixtures/approach", "met-d.bimowl", &words, "check");
    assert!(named.contains("did you mean east.wc?"), "{named}");
    let plot = run(&["draw", "tests/fixtures/approach", "--site", "--tell"]);
    assert!(plot.contains("m long at 6.0 %"), "{plot}");
    let free = run(&["access", "tests/fixtures/approach"]);
    assert!(free.contains("stairs are no rooms\n"), "{free}");
}

/// The sheet has the ways, a circle and crosses; a set has it only where the model asks.
#[test]
fn a_sheet_shows_the_ways() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let sheet = |model: &str, level: &str, name: &str| {
        let to = dir.join(name);
        let to = to.to_str().expect("a path");
        run(&["draw", model, "--level", level, "--access", "-o", to]);
        std::fs::read_to_string(to).expect("the sheet")
    };
    let split = "tests/fixtures/inner-ramp";
    let free = sheet(split, "L01", "access-free.svg");
    assert!(free.contains("on wheels into 1 of 1 rooms") && free.contains("A-ACCS-WAYS"));
    assert!(!free.contains("class=\"A-ACCS-NONE"));
    let lost = sheet("tests/fixtures/access", "L01", "access-lost.dxf");
    assert!(lost.contains("into 0 of 3 rooms") && lost.contains("A-ACCS-NONE"));
    let none = run(&["draw", split, "--level", "RF", "--access"]);
    assert!(none.contains("no rooms on \"RF\""), "{none}");
    let set = dir.join("access-set");
    run(&["draw", split, "--all", "-o", set.to_str().expect("a path")]);
    let names = std::fs::read_dir(&set).expect("the set");
    let names = names.filter_map(|f| f.ok()?.file_name().into_string().ok());
    assert_eq!(names.filter(|n| n.contains("access")).count(), 2);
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
