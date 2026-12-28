// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What agents stumbled over in live runs (docs/EVALS.md), each with the answer that helps.

use std::path::PathBuf;
use std::process::Command;

struct Place(PathBuf);

impl Place {
    fn new(name: &str, model: &str) -> Place {
        let dir = std::env::temp_dir().join(format!("bimowl-snag-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.bimowl"), model).unwrap();
        Place(dir)
    }

    fn run(&self, args: &[&str]) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Two storeys; the hall goes round the wc.
const HOUSE: &str = "building \"H\"
grid x A B at 0 8000
grid y 1 2 at 0 6000
level L00 at 0
level L01 at 3000
level RF at 6000
type wall W20 thickness 200 material masonry
type wall W10 thickness 100 material gypsum
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
region east within A/1 .. B/2 east 4000
region west within A/1 .. B/2 west 4000
region eastn of east north 2000
region wc of eastn west 1800
override L00..RF
  slab S20 within A/1 .. B/2
override L00..L01
  wall W20 along *
  wall W20 from east.nw to east.sw as mid
override L00
  space living within west as h.living
  wall W10 from wc.sw to wc.se to wc.ne as wc
  space wc within wc as h.wc
  space hall outline A/1+(4000,0) B/1 B/2 wc.ne wc.se wc.sw as h.hall
  door D90 between h.hall and h.wc as wc
override L01
  space bedroom within west as h.bed-1
  space bedroom within east as h.bed-2
";

#[test]
fn a_door_from_a_hall_that_turns_a_corner() {
    let at = Place::new("corner", HOUSE);
    let said = at.run(&["check", "."]);
    assert!(!said.contains("E0111"), "{said}");
    assert!(said.contains("1 door"), "{said}");
}

#[test]
fn a_home_on_two_storeys_is_told_how_to_be_one() {
    let at = Place::new("joins", HOUSE);
    let brief = "brief \"B\"\nrequire home 2+1 count = 1\n";
    std::fs::write(at.0.join("brief.req"), brief).unwrap();
    let said = at.run(&["test", ".", "--brief", "brief.req"]);
    assert!(
        said.contains("(there is L00/h 0+1; `home h joins L00..L01` makes one of both storeys)"),
        "{said}"
    );
    let main = at.0.join("main.bimowl");
    std::fs::write(main, format!("{HOUSE}home h joins L00..L01\n")).unwrap();
    let said = at.run(&["test", ".", "--brief", "brief.req"]);
    assert!(said.contains("1 passed"), "{said}");
}

/// `--as living,dining` is for the living room of the call, the bedroom keeps its own set.
#[test]
fn furnish_gives_each_room_its_own_set() {
    let at = Place::new("sets", HOUSE);
    let said = at.run(&[
        "furnish",
        ".",
        "h.living",
        "h.bed-1",
        "--as",
        "living,dining",
    ]);
    let of = |room: &str| -> String {
        let l = said
            .lines()
            .filter(|l| l.contains(&format!("furnish {room}:")));
        l.collect()
    };
    assert!(of("h.living").contains("sofa"), "{said}");
    assert!(of("h.living").contains("table"), "{said}");
    assert!(of("h.bed-1").contains("bed "), "{said}");
    assert!(!of("h.bed-1").contains("sofa"), "{said}");
    // a use that none of them has is for all
    let said = at.run(&["furnish", ".", "h.bed-1", "h.bed-2", "--as", "study"]);
    assert_eq!(said.matches("desk on").count(), 2, "{said}");
}

/// Radiators are no furniture, a small wc is for one at a time, and hints name the model asked for.
#[test]
fn furnish_goes_on_beside_radiators() {
    let more = "override L00\n  furnish h.living: radiator on south\n";
    let at = Place::new("warm", &format!("{HOUSE}{more}"));
    let said = at.run(&["furnish", ".", "h.living", "--for", "4"]);
    assert!(said.contains("sofa"), "{said}");
    assert!(!said.contains("is furnished"), "{said}");
    // h.wc has 1.7 x 1.9 m, a room upstairs 22 m2
    let set = |room: &str| at.run(&["furnish", ".", room, "--as", "wc", "--for", "4"]);
    let (small, large) = (set("h.wc"), set("h.bed-1"));
    assert!(small.contains("(wc for 4): toilet, basin\n"), "{small}");
    assert!(
        large.contains("(wc for 4): toilet x4, basin x2\n"),
        "{large}"
    );
    let said = at.run(&["furnish", ".", "h.nowhere"]);
    assert!(said.contains("bimowl furnish . living"), "{said}");
}

#[test]
fn a_preview_named_png_is_a_picture() {
    let at = Place::new("png", HOUSE);
    let said = at.run(&["preview", ".", "-o", "p.png"]);
    assert!(said.contains("wrote p.png"), "{said}");
    let bytes = std::fs::read(at.0.join("p.png")).unwrap();
    assert_eq!(&bytes[1..4], b"PNG");
}

#[test]
fn a_level_takes_one_template() {
    let at = Place::new("use", "building \"H\"\nlevel L00 at 0 use a, b\n");
    let said = at.run(&["check", "."]);
    assert!(said.contains("a level takes one template"), "{said}");
    assert!(said.contains("override <level>"), "{said}");
}

/// What no text names that an agent reads costs it dozens of trials (`conducts`, D-209).
#[test]
fn every_statement_is_in_the_card_or_in_the_forms() {
    let at = Place::new("words", "nonsense\n");
    let said = at.run(&["check", "."]);
    let list = said.split("statements: ").nth(1).unwrap();
    let list = list.lines().next().unwrap();
    let texts = [
        include_str!("../../../docs/AGENT-PROMPT.md"),
        include_str!("../../../docs/FORMS.md"),
    ]
    .concat();
    let missing: Vec<&str> = (list.split(", "))
        .filter(|w| {
            let line = |l: &str| {
                let l = l.trim_start().trim_start_matches('`');
                l.strip_prefix(w)
                    .is_some_and(|r| r.is_empty() || r.starts_with(' '))
            };
            !texts.lines().any(line) && !texts.contains(&format!("`{w} "))
        })
        .collect();
    assert!(missing.is_empty(), "in no text: {missing:?}");
}
