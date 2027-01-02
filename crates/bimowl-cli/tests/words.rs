// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What one types that a command does not know, and what it says then.

use std::process::Command;

fn said(args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(args)
        .output()
        .expect("bimowl binary runs");
    let text = [out.stdout, out.stderr].concat();
    let code = out.status.code().unwrap_or(-1);
    (code, String::from_utf8_lossy(&text).into_owned())
}

fn example(name: &str) -> String {
    format!("{}/../../examples/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn an_unknown_option_is_not_passed_over() {
    let house = example("house");
    let (code, text) = said(&["heat", &house, "--pipe"]);
    assert_eq!(code, 2);
    assert_eq!(
        text,
        "bimowl heat: unknown option --pipe\n  hint: did you mean --pipes?\n"
    );
    let (code, text) = said(&["draw", &house, "--level", "L00", "--nonsense"]);
    assert_eq!(code, 2);
    assert!(text.contains("it knows --access, --all, "), "{text}");
    // a switch before the model does not take the model for its value
    let (code, text) = said(&["heat", "--rooms", &example("villa")]);
    assert_eq!(code, 0, "{text}");
    // options of every command
    let (code, text) = said(&["check", &house, "--set", "nothing=3"]);
    assert_eq!(code, 1);
    assert!(text.contains("E0027"), "{text}");
}

#[test]
fn forms_know_what_else_a_topic_is_called() {
    for word in ["water", "plumbing", "pipes", "waste"] {
        assert_eq!(said(&["forms", word]), said(&["forms", "heat"]), "{word}");
    }
    for word in ["wheelchairs", "barrier"] {
        assert_eq!(said(&["forms", word]), said(&["forms", "access"]), "{word}");
    }
    for word in ["railing", "landing"] {
        assert_eq!(said(&["forms", word]), said(&["forms", "stairs"]), "{word}");
    }
    for word in ["slabs", "facades"] {
        assert_eq!(said(&["forms", word]), said(&["forms", "layers"]), "{word}");
    }
    let (_, text) = said(&["draw", &example("house"), "--view", "south"]);
    assert!(text.contains("--elevation south"), "{text}");
}

const HOUSE: &str = "building \"T\"
grid x A B at 0 6000
grid y 1 2 3 at 0 3000 7000
level L00 at 0
type wall W20 thickness 200 material masonry
type door D90 size 900x2100
override L00
  wall W20 loop A/1 .. B/3 as out
  wall W20 from A/2 to B/2 as mid
";

#[test]
fn doors_in_a_wall() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let file = dir.join("doors-in-a-wall.bimowl");
    let file = file.to_str().expect("a path");
    let check = |more: &str| {
        std::fs::write(file, format!("{HOUSE}{more}\n")).expect("written");
        said(&["check", file]).1
    };
    // without a name it has that of its wall
    let text = check("  door D90 in mid at 500");
    assert!(text.starts_with("ok"), "{text}");
    assert!(
        said(&["show", file, "L00/door/*"])
            .1
            .contains("L00/door/mid")
    );
    // the wall goes on where the bay ends
    let text = check("  door D90 on A between 1 and 2 at 2500");
    assert!(
        text.contains("2100 at most here; the wall goes on: door … in out.4 at 3600"),
        "{text}"
    );
    let text = check("  door D90 in out.4 at 3600");
    assert!(text.starts_with("ok"), "{text}");
    let text = check("  door D90 on B between 2 and 3 at 3500");
    assert!(!text.contains("goes on"), "{text}");
}

const FLIGHT: &str = "building \"Under a flight\"
grid x A B at 0 9000
grid y 1 2 3 at 0 4000 8000
level L00 at 0
level L01 at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
type door D91 size 900x2300
region flight within A/1+(200,2900) .. A/1+(6000,3900)
override L00
  slab S20 within A/1 .. B/3
  wall W20 loop A/1 .. B/3 as out
  wall W20 along 2 as mid
  space hall within A/1 .. B/2 as hall
  space living within A/2 .. B/3 as living
  stair width 1000 from flight.w to flight.e as st
  door D91 on 2 between A and B at 4700 into hall as low
  door D90 on 2 between A and B at 7500 into hall as free
override L01
  slab S20 within A/1 .. B/3
";

/// A flight over one's head may still be lower than the leaf of a door: 1.93 m where this one opens.
#[test]
fn a_door_under_a_flight() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let file = dir.join("door-under-a-flight.bimowl");
    let file = file.to_str().expect("a path");
    let check = |at: &str| {
        let text = FLIGHT.replace("at 4700", &format!("at {at}"));
        std::fs::write(file, text).expect("written");
        said(&["check", file]).1
    };
    let hit = "W0542 L00/door/low opens against L00/stair/st";
    for (at, is) in [("4300", true), ("4500", true), ("4800", false)] {
        assert_eq!(check(at).contains(hit), is, "{at}");
    }
}

/// Lines models wrote, and what they are told: the form with their own numbers.
#[test]
fn hints_say_the_line_with_its_numbers() {
    let told = |line: &str| {
        let dir = std::env::temp_dir().join(format!("bimowl-words-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("lines.bimowl");
        std::fs::write(&file, format!("building \"T\"\n{line}\n")).unwrap();
        let text = said(&["check", file.to_str().unwrap()]).1;
        std::fs::remove_file(&file).unwrap();
        text
    };
    let text = told("rule ratio not balcony max 20 by \"the town\"");
    assert!(text.contains("`max 20 percent of home`"), "{text}");
    let text = told("rule ratio not all max 30 by \"the town\"");
    assert!(text.contains("hint: `max 30 percent`\n"), "{text}");
    let text = told("override L\n  wall W loop A/1 .. C/3 out -160 as out");
    assert!(text.contains("the loop of a region with `inset"), "{text}");
}

/// A sheet without words of its own has the report it is drawn from.
#[test]
fn sheets_are_told_by_their_reports() {
    let house = example("residential-6");
    for (sheet, report) in [
        ("--services", "services"),
        ("--fire", "fire"),
        ("--sound", "sound"),
    ] {
        let (code, text) = said(&["draw", &house, "--level", "L01", sheet, "--tell"]);
        assert_eq!(code, 0, "{text}");
        let (_, own) = said(&[report, &house]);
        assert_eq!(
            text,
            format!("in words this sheet is `bimowl {report}`:\n{own}")
        );
    }
    let (code, text) = said(&["draw", &house, "--elevation", "north", "--tell"]);
    assert_eq!(code, 2);
    assert!(text.contains("elevations: --png"), "{text}");
}
