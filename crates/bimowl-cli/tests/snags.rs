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

    fn file(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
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
    // that of a home is for one at a time, however large; h.wc has 1.7 x 1.9 m, h.bed-1 22 m2
    let set = |room: &str| at.run(&["furnish", ".", room, "--as", "wc", "--for", "4"]);
    let (small, large) = (set("h.wc"), set("h.bed-1"));
    assert!(small.contains("(wc for 4): toilet, basin\n"), "{small}");
    assert!(large.contains("(wc for 4): toilet, basin\n"), "{large}");
    let shop = Place::new("shop", &HOUSE.replace(" as h.bed-1", " as staff"));
    let large = shop.run(&["furnish", ".", "staff", "--as", "wc", "--for", "4"]);
    assert!(
        large.contains("(wc for 4): toilet x4, basin x2\n"),
        "{large}"
    );
    let said = at.run(&["furnish", ".", "h.nowhere"]);
    assert!(said.contains("bimowl furnish . h.living"), "{said}");
}

/// A home eats at one table: the kitchen has none if the living room has it, unless one asks.
#[test]
fn one_table_in_a_home() {
    let kitchen = HOUSE.replace(" as h.bed-1", " as h.kitchen");
    let kitchen = kitchen.replace("space bedroom within west", "space kitchen within west");
    let at = Place::new("table", &kitchen);
    let run = |more: &[&str]| at.run(&[&["furnish", ".", "h.kitchen"], more].concat());
    assert!(run(&[]).contains("table"), "{}", run(&[]));
    let both = run(&["h.living", "--as", "living,dining"]);
    assert!(both.contains("(kitchen, no table): kitchen\n"), "{both}");
    at.run(&[
        "furnish",
        ".",
        "h.living",
        "--as",
        "living,dining",
        "--write",
    ]);
    let said = run(&[]);
    assert!(said.contains("(kitchen, no table): kitchen\n"), "{said}");
    assert!(run(&["--for", "4"]).contains("table"));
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

/// The stair of a house is inside it, with or without a room of its own; `heat` names the hole over it.
#[test]
fn the_stair_of_a_house_is_its_own() {
    let stair = "rules tr
region flight within east.sw+(100,100) .. east.sw+(2200,3700)
override L00
  stair within flight from north turn right width 1000 as st
override L01
  void within flight
";
    let limits = |model: &str| {
        let at = Place::new("inner", model);
        let said = at.run(&["check", "."]);
        assert!(said.contains(" stair"), "{said}");
        said.contains("width 1000 mm (min 1200)")
    };
    assert!(!limits(&format!("{HOUSE}{stair}")));
    // with an office beside it the stair may be of both
    let shared = HOUSE.replace(
        "space bedroom within east as h.bed-2",
        "space office within east as work",
    );
    let shared = shared.replace("space hall outline", "space corridor outline");
    let shared = shared
        .replace("as h.hall", "as way")
        .replace("between h.hall", "between way");
    assert!(limits(&format!("{shared}{stair}")));
}

/// In a long room one looks at a screen on the wall beside, not across a table 8 m away.
#[test]
fn a_long_living_room() {
    let model = "building \"L\"
grid x A B at 0 9300
grid y 1 2 at 0 4500
level L00 at 0
level RF at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D100 size 1000x2150
type window F24 size 2400x2200
override L00..RF
  slab S20 within A/1 .. B/2
override L00
  wall W20 along *
  door D100 on 2 between A and B at 4200
  window F24 on 1 between A and B at 600
  window F24 on 1 between A and B at 6200 as second
  space living within A/1 .. B/2 as h.living
";
    let at = Place::new("long", model);
    let said = at.run(&[
        "furnish",
        ".",
        "living",
        "--as",
        "living,dining",
        "--for",
        "4",
    ]);
    let side = |piece: &str| {
        let (_, rest) = said.split_once(&format!("{piece} on ")).unwrap();
        rest.split([' ', ',', '\n']).next().unwrap().to_string()
    };
    let (sofa, low) = (side("sofa"), side("lowboard"));
    let ends = ["east", "west"];
    let far = ends.contains(&sofa.as_str()) && ends.contains(&low.as_str());
    assert!(!far, "{said}");
    assert!(said.contains("chair x4"), "{said}");
}

/// Two models asked for 20 and 14 pictures one by one (`garden-new`, phase 47).
#[test]
fn all_pictures_come_in_one_call() {
    let more =
        "site ground 5000 at -100\nsite latitude 41 longitude 29 zone 3\nshot street from s\n";
    let at = Place::new("looks", &format!("{HOUSE}{more}"));
    let said = at.run(&["shots", ".", "-o", "pics"]);
    for f in ["shot-street", "site", "L00", "L01", "north", "west"] {
        assert!(at.0.join(format!("pics/{f}.png")).exists(), "{f}: {said}");
    }
    assert_eq!(
        at.run(&["shots", ".", "street", "L00", "-o", "two"])
            .lines()
            .count(),
        2
    );
    let said = at.run(&["shots", ".", "cellar", "-o", "two"]);
    assert!(
        said.contains("nothing is called \"cellar\"") && said.contains("one of street, site, L00"),
        "{said}"
    );
}

/// Who may not open a picture reads what is in it; and a shot over a pool shows the pool (`villa-new`,
/// phase 50).
#[test]
fn a_picture_is_told_in_words() {
    let more = "site ground 9000 south 16000 at -100\nsite paving south size 8000x3000\n\
                site pool south gap 4500 size 7000x3500\nshot garden from s\nshot near from s distance 2000\n";
    let at = Place::new("told", &format!("{HOUSE}{more}"));
    let said = at.run(&["shots", "."]);
    let of = |name: &str| {
        let mut lines = said
            .lines()
            .skip_while(|l| !l.trim_start().starts_with(name));
        lines.nth(1).unwrap_or_default().to_string()
    };
    let garden = of("garden");
    for word in ["shows building ", "pool ", "terrace "] {
        assert!(garden.contains(word), "{said}");
    }
    assert!(!garden.contains("not in it"), "{said}");
    assert!(of("near").ends_with("; not in it: pool"), "{said}");
}

/// What four runs of phase 50 found out by a failed round: a stair well that is too small in both ways, a door
/// into the region of a stair, where the styles are, how far a piece has to move.
#[test]
fn what_is_missing_is_said_at_once() {
    let model = |more: &str| {
        format!(
            "building \"T\"\ngrid x A B C at 0 4000 9000\ngrid y 1 2 at 0 5000\nlevel L00 at 0 use g\n\
             level L01 at 3000 use r\ntype wall W20 thickness 200 material masonry\n\
             type slab S20 thickness 200 material concrete\ntype door D90 size 900x2100\n\
             region well within A/1 .. B/2\ntemplate g\n  slab S20 within A/1 .. C/2\n  \
             wall W20 along 1, 2\n  wall W20 along A, B, C\n  space hall within B/1 .. C/2 as hall\n  \
             door D90 on B between 1 and 2 at 300 into well\n  door D90 on 1 between B and C at 300\n\
             {more}template r\n  slab S20 within A/1 .. C/2\n"
        )
    };
    let small =
        "  stair width 1200 within B/1+(200,200) .. B/1+(2200,3200) from south turn right as st\n";
    let said = Place::new("well", &model(small)).run(&["check", "."]);
    assert!(
        said.contains("needs a well 2400 wide and 3440 long, this is 2000 x 3000"),
        "{said}"
    );
    assert!(!said.contains("E0111"), "{said}");
    let near = "  furnish hall: wardrobe on east from south 50, desk on south from east 300 as d\n";
    let at = Place::new("near", &model(near));
    let said = at.run(&["check", "."]);
    assert!(
        said.contains("stands in L00/piece/hall.wardrobe, by 300 mm"),
        "{said}"
    );
    let said = at.run(&["forms", "styles"]);
    for word in [
        "office-calm: floor sage-carpet",
        "corridor, lobby",
        "desk 1400x700x740",
    ] {
        assert!(said.contains(word), "{said}");
    }
}

/// Two runs of phase 51 put a door into `drum`, which is four walls.
#[test]
fn a_door_finds_its_side_of_a_round_wall() {
    let model = |doors: &str| {
        format!(
            "building \"T\"\ngrid x A B C at 0 6000 12000\ngrid y 1 2 3 at 0 6000 12000\n\
             level L00 at 0 use g\nlevel L01 at 3000 use r\ntype wall W20 thickness 200 material concrete\n\
             type slab S20 thickness 200 material concrete\ntype door D90 size 900x2100\n\
             template g\n  slab S20 within A/1 .. C/3\n  wall W20 loop A/1 .. C/3 as box\n  \
             wall W20 circle B/2 radius 4000 as drum\n  space hall within A/1 .. C/3 as hall\n  \
             space cinema circle B/2 radius 4000 as film\n{doors}template r\n  slab S20 within A/1 .. C/3\n"
        )
    };
    let two = "  door D90 in box facing s\n  door D90 in drum facing east\n";
    let at = Place::new("drum", &model(two));
    let said = at.run(&["draw", ".", "--level", "L00", "--tell"]);
    assert!(said.contains("east: hall (door 900)"), "{said}");
    assert!(said.contains("holds film"), "{said}");
    let said = at.run(&["show", ".", "L00/wall/box.1"]);
    assert!(said.contains("net_side_area 34.710"), "{said}");
    let wrong = [
        (
            "in drum",
            "\"drum\" is in parts on L00: drum.1 (ne), drum.2 (nw), drum.3 (sw), drum.4 (se)",
        ),
        ("in box facing ne", "no part of \"box\" faces ne on L00"),
        ("in none facing ne", "no wall \"none\" on L00"),
        ("in box facing s at 300", "`facing` goes with `in <wall>`"),
    ];
    for (door, what) in wrong {
        let said =
            Place::new("drums", &model(&format!("  door D90 {door}\n"))).run(&["check", "."]);
        assert!(said.contains(what), "{said}");
    }
}

/// Two runs of phase 51 worked out by hand where the heads of leaning columns are.
#[test]
fn beams_find_the_heads_of_columns_that_lean() {
    let model = |wall: &str, beams: &str| {
        format!(
            "building \"T\"\ngrid x A B C D at 0 6000 12000 18000\ngrid y 1 2 at 0 6000\n\
             level L00 at 0 use g\nlevel L01 at 3000 use r\ntype wall W20 {wall}\n\
             type slab S20 thickness 220 material concrete\ntype column C40 section 400x400 material concrete\n\
             type beam B40 section 300x500 material concrete\ntemplate g\n  slab S20 within A/1 .. D/2\n  \
             wall W20 along A, D\n  wall W20 along 2\n  column C40 at B/1 lean 1000 south as leg-1\n  \
             column C40 at C/1+(0,-300) lean 900 south as leg-2\ntemplate r\n  slab S20 within A/1 .. D/2\n{beams}"
        )
    };
    let solid = "thickness 200 material concrete";
    let named = "  beam B40 from A/1 to leg-1 to leg-2 to D/1 as edge\n";
    let at = Place::new("heads", &model(solid, named));
    let said = at.run(&["check", "."]);
    assert!(!said.contains("W0515"), "{said}");
    let said = at.run(&["show", ".", "L01/beam/edge.2"]);
    assert!(said.contains("length 6.003 m"), "{said}");
    // the point of a grid is enough where the foot is on it
    let along = "  beam B40 along 1 from A to B\n  beam B40 along C\n";
    let at = Place::new("heads-2", &model(solid, along));
    let said = at.run(&["show", ".", "L01/beam/1.A-B"]);
    assert!(said.contains("length 6.083 m"), "{said}");
    let said = at.run(&["check", "."]);
    assert!(
        said.contains("beam L01/beam/C.1-2 ends on nothing at C/1"),
        "{said}"
    );
    assert!(said.contains("as in `from leg-2 to …`"), "{said}");
    // a wall that does not carry is named
    let said =
        Place::new("heads-3", &model("thickness 200 material masonry", named)).run(&["check", "."]);
    assert!(said.contains("say `bears` on type W20"), "{said}");
    let said = Place::new(
        "heads-4",
        &model(solid, "  beam B40 from A/1 to leg-9 as x\n"),
    )
    .run(&["check", "."]);
    assert!(
        said.contains("no column \"leg-9\" under this beam"),
        "{said}"
    );
}

/// A run of phase 51 found two areas for one hall: the round room in it was counted twice.
#[test]
fn a_room_that_stands_in_another_is_not_part_of_it() {
    let model = |radius: u32| {
        format!(
            "building \"T\"\ngrid x A B C at 0 10000 20000\ngrid y 1 2 3 at 0 10000 20000\n\
             level L00 at 0 use g\nlevel RF at 4000 use r\ntype wall W20 thickness 200 material concrete\n\
             type slab S20 thickness 300 material concrete\ntemplate g\n  slab S20 within A/1 .. C/3\n  \
             wall W20 loop A/1 .. C/3 as box\n  wall W20 circle B/2 radius {radius} as drum\n  \
             space hall within A/1 .. C/3 as hall\n  space cinema circle B/2 radius {radius} as film\n\
             template r\n  slab S20 within A/1 .. C/3 fall 30 south as roof\n"
        )
    };
    let at = Place::new("inner", &model(4000));
    // 400 less 16 pi; between walls 19.8 squared less 4.1 squared pi
    let said = at.run(&["show", ".", "L00/space/hall"]);
    assert!(said.contains("area 349.735 m2, net_area 339.2"), "{said}");
    let svg = at.0.join("hall.svg");
    at.run(&[
        "draw",
        ".",
        "--level",
        "L00",
        "--colour",
        "-o",
        svg.to_str().unwrap(),
    ]);
    let said = std::fs::read_to_string(&svg).unwrap();
    assert!(said.contains(">Hall<") && said.contains("339.2 m²"));
    let brief = "require height <= 9 m\nrequire space type hall area >= 300 m2\n";
    std::fs::write(at.0.join("brief.req"), brief).unwrap();
    let said = at.run(&["test", ".", "--final"]);
    assert!(
        said.contains("height 4 m (<= 9 m; to the top level, the roof goes up to 10."),
        "{said}"
    );
    assert!(
        said.contains("(>= 300 m2; as drawn, between walls 339.2 m2)"),
        "{said}"
    );
    // what stands in it is most of it: a flat and its rooms
    let said = Place::new("inner-2", &model(8500)).run(&["show", ".", "L00/space/hall"]);
    assert!(said.contains("area 400.000 m2"), "{said}");
}

/// Both runs of phase 51 turned the counter to the entrance by hand, and asked `furnish` once for each room.
#[test]
fn a_reception_looks_at_its_entrance() {
    let start = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../evals/tasks/office-interior/start/main.bimowl"
    );
    let at = Place::new("office", &std::fs::read_to_string(start).unwrap());
    let ask = [
        "furnish",
        ".",
        "reception",
        "open",
        "--for",
        "14",
        "cafe",
        "--for",
        "8",
    ];
    let said = at.run(&ask);
    // the entrance is in the south, doors to other rooms in the east and north
    assert!(said.contains("COUNTER on south "), "{said}");
    assert!(
        said.contains("desk x14 ") && said.contains("(cafe for 8)"),
        "{said}"
    );
    // fourteen work in the office, they do not wait here
    assert!(said.contains("(reception for 5)"), "{said}");
    let said = at.run(&["furnish", ".", "open", "--for", "14", "--for", "8"]);
    assert!(said.contains("--for 8 has no room before it"), "{said}");
    at.run(&[&ask[..], &["--dressed", "--write"]].concat());
    let said = at.run(&["check", "."]);
    assert!(!said.contains("W054"), "{said}");
    // where a desk stands that is at no wall, and how far the ceiling hangs
    let text = std::fs::read_to_string(at.0.join("main.bimowl")).unwrap();
    let text = text.replacen(
        "rule room",
        "finish reception ceiling board drop 400\nrule room",
        1,
    );
    std::fs::write(at.0.join("main.bimowl"), text).unwrap();
    let said = at.run(&["draw", ".", "--room", "reception", "--tell"]);
    assert!(said.contains("ceiling board hung 400"), "{said}");
    assert!(
        said.contains("COUNTER 1800x800 (") && said.contains(" from south)"),
        "{said}"
    );
}

/// Four runs worked out by hand which half of an edge lacks a guard, and one ended its beams at a round wall.
#[test]
fn a_guard_goes_round_a_hole_by_itself() {
    let model = |rail: &str| {
        format!(
            "building \"G\"\ngrid x A B C at 0 6000 9000\ngrid y 1 2 at 0 7000\nlevel L00 at 0 use low\n\
             level L01 at 3300 use mid\nlevel L02 at 6600 use top\ntype wall W20 thickness 200 material concrete\n\
             type slab S22 thickness 240 material concrete\ntype railing R11 height 1100 infill bars\n\
             region well within B/1 .. C/2 inset 150\nregion flight of well north 3720 west 2400\n\
             template low\n  slab S22 within A/1 .. C/2\n  wall W20 loop A/1 .. C/2 as out\n  \
             space hall within A/1 .. C/2 as hall\n  stair within flight from south turn right railing R11 both as st\n\
             template mid\n  slab S22 within A/1 .. C/2\n  wall W20 loop A/1 .. C/2 as out\n  \
             space hall within A/1 .. C/2 as hall\n  void within flight as shaft\n{rail}  \
             stair within flight from south turn right railing R11 both as st\n\
             template top\n  slab S22 within A/1 .. C/2\n  wall W20 loop A/1 .. C/2 as out\n  \
             space hall within A/1 .. C/2 as hall\n  void within flight as shaft\n{rail}"
        )
    };
    let at = Place::new("round", &model("  railing R11 round flight as guard\n"));
    let said = at.run(&["check", "."]);
    assert!(!said.contains("W057") && !said.contains("error"), "{said}");
    let long = |id: &str| -> Vec<String> {
        let said = at.run(&["show", ".", &format!("{id}/railing/guard*")]);
        let all = said
            .lines()
            .filter_map(|l| l.trim().strip_prefix("length "));
        all.map(|l| l.split(' ').next().unwrap().to_string())
            .collect()
    };
    // the north is at a wall; in the south one arrives in the east and goes on in the west
    assert_eq!(long("L01"), ["3.720", "3.720"]);
    assert_eq!(long("L02"), ["1.200", "3.720", "3.720"]);
    let said = Place::new("round-2", &model("")).run(&["check", "."]);
    assert!(
        said.contains("W0572") && said.contains("railing R11 round <region"),
        "{said}"
    );
    // a beam over a round wall, as over a straight one
    let drum = "building \"D\"\ngrid x A B C at 0 5000 10000\ngrid y 1 2 3 at 0 5000 10000\nlevel L00 at 0 use g\n\
                level RF at 4000 use r\ntype wall W20 thickness 200 material concrete\n\
                type beam B40 section 300x500 material concrete\ntemplate g\n  wall W20 circle B/2 radius 3000 as drum\n\
                template r\n  beam B40 along 2\n";
    let said = Place::new("round-3", drum).run(&["clash", "."]);
    assert!(said.contains(" 0 clashes"), "{said}");
}

/// Nobody wrote a camera: `shots` takes its own, all can be drawn, and `--write` keeps them as lines.
#[test]
fn a_model_without_a_camera_shows_itself() {
    let house = "building \"H\"\ngrid x A B at 0 9000\ngrid y 1 2 at 0 7000\nlevel L00 at 0 use g\nlevel RF at 3000 use r\n\
                 type wall W20 thickness 200 material concrete\ntype slab S22 thickness 220 material concrete\n\
                 type door D100 size 1000x2100\ntype piece COUNTER shape desk size 1800x800 height 1100\ntemplate g\n  \
                 wall W20 loop A/1 B/1 B/2 A/2 as out\n  door D100 on 1 between A and B into outside\n  \
                 space hall within A/1 .. B/2 as hall\n  furnish hall: COUNTER on north gap 1500 as counter, chair before counter\n  \
                 furnish hall: sofa on east\ntemplate r\n  slab S22 within A/1 .. B/2\n";
    let at = Place::new("seen", house);
    let said = at.run(&["shots", "."]);
    // from the side of its door, and the room as one comes in
    for w in [
        "  shot street from sw\n",
        "  shot above from sw eye ",
        "  shot hall in L00/space/hall look n",
    ] {
        assert!(said.contains(w), "{w}: {said}");
    }
    let drawn = at.run(&["test", ".", "--also", "shots street hall -o pics"]);
    assert!(
        drawn.contains("shot-street.png") && drawn.contains("shot-hall.png"),
        "{drawn}"
    );
    let kept = at.run(&["shots", ".", "--write"]);
    assert!(kept.contains("wrote 3 lines to"), "{kept}");
    let again = at.run(&["shots", "."]);
    assert!(!again.contains("no `shot` line"), "{again}");
    // the same cameras, now as lines
    assert_eq!(
        said.lines()
            .filter(|l| l.contains("eye ") && l.contains(" m, "))
            .collect::<Vec<_>>(),
        again
            .lines()
            .filter(|l| l.contains("eye ") && l.contains(" m, "))
            .collect::<Vec<_>>()
    );
}

/// Two runs changed a slab in three calls, one for each file, and another wrote a name that was still used.
#[test]
fn one_edit_goes_through_all_files() {
    let at = Place::new(
        "files",
        "building \"F\"\nimport \"types.bimowl\"\ngrid x A B at 0 6000\ngrid y 1 2 at 0 5000\n\
         level L00 at 0 use f\nlevel L01 at 3000 use r\nimport \"floors.bimowl\"\n",
    );
    at.file("types.bimowl", "type slab S22 thickness 220 material concrete\ntype slab S30 thickness 300 material concrete\ntype wall W20 thickness 200 material concrete\n");
    let floors = "template f\n  slab S22 within A/1 .. B/2   # S22 of old\n  wall W20 from A/1 to B/1 as w\ntemplate r\n  slab S22 within A/1 .. B/2\n";
    at.file("floors.bimowl", floors);
    let read = |f: &str| std::fs::read_to_string(at.0.join(f)).unwrap();
    // one place that does not fit: nothing is replaced in any file
    let said = at.run(&[
        "edit",
        "types.bimowl",
        "--old",
        "type slab S30 thickness 300 material concrete",
        "--new",
        "",
        "floors.bimowl",
        "--old",
        "  slab S23 within A/1 .. B/2",
        "--new",
        "",
    ]);
    assert!(said.contains("nothing replaced, 1 of 2"), "{said}");
    assert_eq!(read("floors.bimowl"), floors);
    for (name, why) in [("S30", "already"), ("S 2", "no name")] {
        let said = at.run(&["edit", ".", "--rename", "S22", name]);
        assert!(said.contains(why), "{said}");
    }
    let said = at.run(&[
        "edit",
        "types.bimowl",
        "--line",
        "1",
        "--old",
        "type slab S22 thickness 220 material concrete",
        "--new",
        "type slab S22 thickness 200 material concrete",
        "--rename",
        "S22",
        "S20",
        "--check",
        ".",
    ]);
    assert!(
        said.contains("S22 is S20 in") && said.contains("floors.bimowl:2,5"),
        "{said}"
    );
    assert!(read("types.bimowl").starts_with("type slab S20 thickness 200 "));
    assert!(read("floors.bimowl").contains("slab S20 within A/1 .. B/2   # S22 of old"));
    // what stood there before is told apart from what the edit made
    let stands = at.run(&[
        "edit",
        "types.bimowl",
        "--old",
        "type slab S30 thickness 300 material concrete",
        "--new",
        "type slab S30 thickness 310 material concrete",
        "--check",
        ".",
    ]);
    let warned = stands.contains(" warning ");
    assert_eq!(
        stands.contains("stood there before this edit; none is new"),
        warned,
        "{stands}"
    );
    assert!(warned, "{stands}");
}

/// A straight flight needs no points: a side of its region and `straight`.
#[test]
fn a_straight_flight_goes_through_its_region() {
    let model = |stair: &str| {
        format!(
            "building \"S\"\ngrid x A B at 0 8000\ngrid y 1 2 at 0 6000\nlevel L0 at 0\nlevel L1 at 3000\n\
             region flight within A/1+(1000,1000) .. A/1+(5760,2000)\noverride L0\n  {stair}\n"
        )
    };
    let said = |name: &str, stair: &str| {
        Place::new(name, &model(stair)).run(&["qto", ".", "--by", "element"])
    };
    let points = said("points", "stair from flight.w to flight.e width 1000 as st");
    assert!(points.contains("L0/stair/st"), "{points}");
    assert_eq!(
        said("side", "stair within flight from west straight as st"),
        points
    );
    let both = Place::new(
        "both",
        &model("stair within flight from west straight turn right as st"),
    );
    let both = both.run(&["check", "."]);
    assert!(
        both.contains("E0110") && both.contains("one flight through its region"),
        "{both}"
    );
}

/// A kitchen open to a room with a table gets none of its own, and a study one desk, however many live there.
#[test]
fn a_home_has_one_table_and_one_desk() {
    let model = |table: &str| {
        format!(
            "building \"K\"\ngrid x A B C at 0 5000 12000\ngrid y 1 2 at 0 5000\nlevel L0 at 0\nlevel RF at 3000\n\
             type wall W thickness 200 material masonry\ntype slab S thickness 200 material concrete\n\
             override L0\n  slab S within A/1 .. C/2\n  wall W loop A/1 .. C/2 as out\n\
             \x20 space kitchen within A/1 .. B/2 as h.kitchen\n  space living within B/1 .. C/2 as h.living\n{table}"
        )
    };
    let furnished = |name: &str, table: &str, set: &str| {
        let at = Place::new(name, &model(table));
        at.run(&["furnish", ".", "h.kitchen", "--as", set, "--for", "4"])
    };
    let there = "  furnish h.living: table on centre\n";
    assert!(furnished("alone", "", "kitchen").contains("table"));
    let said = furnished("open", there, "kitchen");
    assert!(
        !said.contains("table") && said.contains("furnish h.kitchen:"),
        "{said}"
    );
    assert_eq!(furnished("desk", "", "study").matches("desk on").count(), 1);
}

/// The start of the task `core-mend`, and the same with a neighbour where its core would grow.
#[test]
fn a_bad_stair_gets_its_lines_or_is_told_what_it_needs() {
    let root = env!("CARGO_MANIFEST_DIR").to_string() + "/../../evals/start/residential-6/";
    let read = |f: &str| std::fs::read_to_string(root.clone() + f).unwrap();
    let place = Place::new("mend", "");
    std::fs::create_dir_all(place.0.join("floors")).unwrap();
    let files = [
        "main.bimowl",
        "types.bimowl",
        "floors/typical.bimowl",
        "floors/roof.bimowl",
    ];
    for f in files {
        place.file(f, &read(f));
    }
    let told = place.run(&["stairs", ".", "--mend"]);
    assert!(
        told.contains("its walls go 3400 further south, where nothing stands"),
        "{told}"
    );
    assert!(told.contains("6 lines to change, not written"), "{told}");
    // the door that is left has an exact hint; all in one call
    let told = place.run(&["check", ".", "--mend"]);
    assert!(
        told.contains("check: 8 of 8 warnings go, lines to change: 7"),
        "{told}"
    );
    assert!(told.contains("at 200 as flat.5 into flat.5"), "{told}");
    let told = place.run(&["stairs", ".", "--mend", "--write"]);
    assert!(
        told.contains("ok with 1 warning") && told.contains("none is new"),
        "{told}"
    );
    let told = place.run(&["check", ".", "--mend", "--write"]);
    assert!(told.contains("replaced\nok: 7 levels"), "{told}");
    let told = place.run(&["check", ".", "--mend"]);
    assert!(told.contains("nothing to mend"), "{told}");
    let told = place.run(&["stairs", "."]);
    assert!(
        told.contains("comes out on RF in a house of its own"),
        "{told}"
    );
    // walls south and north of the core leave it no place
    let close = "  wall W12 from C/2+(0,-1900) to D/2+(0,-1900) as s\n  wall W12 from C/2+(0,1900) to D/2+(0,1900) as n\n";
    let t = read("floors/typical.bimowl");
    let at = "  stair width 1100";
    place.file(
        "floors/typical.bimowl",
        &t.replacen(at, &format!("{close}{at}"), 1),
    );
    place.file("floors/roof.bimowl", &read("floors/roof.bimowl"));
    let told = place.run(&["stairs", ".", "--mend"]);
    let need = "need 2500 x 5530 between walls, 2100 x 5130 at least; its walls leave 5100 x 2200, and there is no place beside them";
    assert!(told.contains(need), "{told}");
}

/// What two runs on a core typed first.
#[test]
fn names_that_begin_alike_go_together_and_lifts_are_asked_of_people() {
    let model = "building \"R\"\ngrid x A B C at 0 5000 9000\ngrid y 1 2 at 0 6000\nlevel L00 at 0\nlevel L01 at 3000\n\
        type railing R11 height 1100 infill bars material steel\noverride L00..L01\n\
        \x20 railing R11 from A/1 to B/1 as guard\n  railing R11 from B/1 to C/1 as guard-2\n\
        \x20 railing R11 from A/2 to B/2 as edge\noverride L01\n  remove railing guard*\n";
    let place = Place::new("begin", model);
    let told = place.run(&["check", "."]);
    assert!(told.contains("4 railings"), "{told}");
    let told = place.run(&["check", ".", "--also", "lifts"]);
    assert!(told.contains("lifts are in people"), "{told}");
}

/// Four storeys round an empty core, as in the task `core-stair`; then with a core too small, and one that is full.
#[test]
fn an_empty_core_gets_stair_lift_and_lobby() {
    let root =
        env!("CARGO_MANIFEST_DIR").to_string() + "/../../evals/tasks/core-stair/start/main.bimowl";
    let model = std::fs::read_to_string(root).unwrap();
    let place = Place::new("core", &model);
    let told = place.run(&["core", ".", "core"]);
    let size = "need 5850 along the stair x 4900 between walls; core has 6300 x 6300, the lobby gets 12.8 m2";
    assert!(told.contains(size), "{told}");
    assert!(told.contains("lines to change: 3, not written"), "{told}");
    let told = place.run(&["core", ".", "core", "--write"]);
    assert!(
        told.contains("\nok: 5 levels") && told.contains("4 stairs, 29 railings, 1 lift"),
        "{told}"
    );
    let told = place.run(&["people", "."]);
    assert!(
        told.contains("core-stair: up 4 storeys, 14.4 m") && told.contains("4 stops"),
        "{told}"
    );
    let told = place.run(&["core", ".", "core"]);
    assert!(told.contains("core is not empty"), "{told}");
    // the walls in the templates of two storeys
    let (head, rest) = model.split_once("template storey").unwrap();
    let (body, tail) = rest.split_once("template roof").unwrap();
    let head = head.replace(
        "levels L01..L03 from 3600 step 3600 use storey",
        "levels L01..L02 from 3600 step 3600 use storey\nlevel L03 at 10800 use high",
    );
    let two = format!("{head}template storey{body}template high{body}template roof{tail}");
    place.file("main.bimowl", &two);
    let told = place.run(&["core", ".", "core", "--write"]);
    assert!(
        told.contains("\nok: 5 levels") && told.contains("4 stairs, 29 railings, 1 lift"),
        "{told}"
    );
    // without walls: they come with it, and a house where the stair comes out on the flat roof
    place.file(
        "main.bimowl",
        &model.replace("  wall W20 loop core as core\n", ""),
    );
    let told = place.run(&["core", ".", "core", "--write"]);
    assert!(
        told.contains("no walls stood round core: walls W20 come with it on L00..L03"),
        "{told}"
    );
    assert!(
        told.contains("comes out on RF in a house of its own"),
        "{told}"
    );
    assert!(
        told.contains("\nok: 5 levels") && told.contains("4 stairs"),
        "{told}"
    );
    let own = std::fs::read_to_string(place.0.join("main.bimowl")).unwrap();
    assert!(own.contains(" stairhead\n"), "{own}");
    // the house alone, over a stair that is right
    let open = own.split("\n# a house over").next().unwrap();
    place.file("main.bimowl", open);
    let told = place.run(&["stairs", ".", "--mend"]);
    assert!(
        told.contains("in a house of its own") && told.contains("within stairhouse margin 200"),
        "{told}"
    );
    place.file("main.bimowl", &own);
    let told = place.run(&["stairs", ".", "--mend"]);
    assert!(
        told.contains("none too steep") && !told.contains("house"),
        "{told}"
    );
    place.file(
        "main.bimowl",
        &model.replace("C/3 inset 350", "C/3 inset 1300"),
    );
    let told = place.run(&["core", ".", "core", "--persons", "13"]);
    assert!(
        told.contains("need 5850 along the stair x 5300 between walls; core has 4400 x 4400"),
        "{told}"
    );
}

/// A basement is under the ground of a picture though nobody gave the building a plot; a stair to the roof.
#[test]
fn a_building_stands_in_the_ground_and_a_stair_says_where_it_comes_out() {
    let model = "building \"G\"\ngrid x A B at 0 9000\ngrid y 1 2 at 0 9000\nlevel B1 at -3000\nlevel L00 at 0\nlevel RF at 3000\n\
        type wall W20 thickness 200 material concrete\ntype slab S30 thickness 300 material concrete\noverride B1..RF\n\
        \x20 slab S30 within A/1 .. B/2\noverride B1..L00\n  wall W20 along 1, 2\n  wall W20 along A, B\noverride L00\n\
        \x20 stair width 1000 from A/1+(1500,1000) to A/1+(6500,1000) as st\noverride RF\n  void within A/1+(1400,400) .. A/1+(6600,1600) as hole\n";
    let place = Place::new("earth", model);
    place.run(&["preview", ".", "--shot", "street", "-o", "street.svg"]);
    let svg = std::fs::read_to_string(place.0.join("street.svg")).unwrap();
    assert!(svg.contains("L00/wall/"), "{}", &svg[..400]);
    assert!(
        svg.contains("site/space/ground") && !svg.contains("B1/wall/"),
        "{}",
        &svg[..400]
    );
    let told = place.run(&["check", "."]);
    assert!(
        told.contains("note: L00/stair/st comes out on RF through an open hole"),
        "{told}"
    );
}

/// A basement with a ramp and no row: `cars --lay` writes rows a car gets into, and `check` has no more to say.
#[test]
fn a_car_park_gets_its_rows() {
    let model = "building \"P\"\ngrid x A..E every 8000\ngrid y 1..3 at 0 12000 20000\nlevel B1 at -3000\nlevel L00 at 0\nlevel L01 at 3000\n\
        type slab S25 thickness 250 material concrete\ntype wall W20 thickness 200 material concrete\n\
        type railing R11 height 1100 infill bars material steel\n\
        override B1\n  slab S25 within A/1 .. E/3\n  wall W20 loop A/1 .. E/3 as r\n\
        \x20 ramp width 3500 from D/3+(0,-2500) to A/3+(3000,-2500) ease 3000 railing R11 both as car\n\
        override L00\n  slab S25 within A/1 .. E/3\n  void within A/3+(3000,-4500) .. D/3+(0,-500) as car\n";
    let place = Place::new("lay", model);
    let wrong = place.run(&["cars", ".", "--lay", "B9"]);
    assert!(
        wrong.contains("no level \"B9\"") || wrong.is_empty(),
        "{wrong}"
    );
    let out = place.run(&["cars", ".", "--lay", "B1", "--write"]);
    assert!(out.contains(" rows on B1, a car gets into each"), "{out}");
    let told = place.run(&["cars", "."]);
    assert!(!told.contains("no car gets into"), "{told}");
    assert!(!place.run(&["check", "."]).contains("W0625"));
}

/// The same with no ramp at all: it comes along a side, with its hole, guard and gate, and the beams over it go.
#[test]
fn a_basement_gets_ramp_and_rows() {
    let model = "building \"P\"\ngrid x A..G every 8000\ngrid y 1..4 every 8000\nlevel B1 at -3000\nlevel L00 at 0\nlevel L01 at 4000\n\
        type slab S25 thickness 250 material concrete\ntype wall W20 thickness 200 material concrete\n\
        type column C60 section 600x600 material concrete\ntype beam B50 section 300x500 material concrete\n\
        override B1..L01\n  slab S25 within A/1 .. G/4\noverride B1..L00\n  column C60 at */*\n  wall W20 loop A/1 .. G/4 as out\n\
        override L00..L01\n  beam B50 along *\n";
    let place = Place::new("ramp", model);
    let count = |t: &str| t.matches(" warning ").count();
    let before = place.run(&["check", "."]);
    let out = place.run(&["cars", ".", "--lay", "B1", "--write"]);
    assert!(
        out.contains("with a ramp of its own, a drive and a gate on L00"),
        "{out}"
    );
    assert!(out.contains("2 bays of 2500; 100 narrower"), "{out}");
    let after = place.run(&["check", "."]);
    assert!(count(&after) <= count(&before), "{out}");
    assert!(!place.run(&["cars", "."]).contains("no car"), "{out}");
}

/// Slim members of all types get their sizes at once, and columns beside bays stay narrow where cars stand.
#[test]
fn slim_members_get_their_sizes_together() {
    let model = "building \"S\"\ngrid x A..D every 7600\ngrid y 1..3 every 7600\nlevel L00 at 0\nlevels L01..L06 from 3300 step 3300\n\
        type slab S16 thickness 160 material concrete   # thin\ntype beam B40 section 300x400 material concrete\n\
        type column C30 section 300x300 material concrete\nload * live 3.5 dead 1.5\noverride L00..L06\n  slab S16 within A/1 .. D/3\n\
        override L01..L06\n  beam B40 along *\noverride L00..L05\n  column C30 at */*\noverride L00\n\
        \x20 parking along 1 from A to D aisle north as front\n";
    let place = Place::new("sizes", model);
    assert!(place.run(&["check", "."]).contains("W0518"));
    let cars = |t: &str| t.split(" bays").next().map(str::to_string);
    let before = cars(&place.run(&["cars", "."]));
    let out = place.run(&["structure", ".", "--mend", "--write"]);
    assert!(
        out.contains("structure: concrete ") && out.contains("rules of thumb"),
        "{out}"
    );
    assert!(!place.run(&["check", "."]).contains("W0518"), "{out}");
    assert_eq!(before, cars(&place.run(&["cars", "."])), "{out}");
    let again = place.run(&["structure", ".", "--mend"]);
    assert!(again.contains("nothing is slim"), "{again}");
}

/// The roof of a house over the stair is a level to draw on and none that a brief counts.
#[test]
fn a_stairhead_is_no_storey() {
    let model = "building \"H\"\ngrid x A..B every 6000\ngrid y 1..2 every 8000\nlevel L00 at 0\nlevel RF at 3300\nlevel HT at 6000 stairhead\n\
        type slab S20 thickness 200 material concrete\ntype wall W20 thickness 200 material concrete\n\
        region well within A/1 .. B/2 inset 1500\noverride L00..RF\n  slab S20 within A/1 .. B/2\n\
        override L00\n  wall W20 loop A/1 .. B/2 as out\n  space hall within A/1 .. B/2 as hall\n\
        override RF\n  wall W20 loop well as house\noverride HT\n  slab S20 within well margin 200\n";
    let place = Place::new("head", model);
    place.file(
        "brief.req",
        "brief \"H\"\nrequire levels = 2\nrequire height <= 3.3 m\n",
    );
    let told = place.run(&["test", "."]);
    assert!(told.contains("2 passed") || told.contains("2/2"), "{told}");
    let told = place.run(&["stats", "."]);
    assert!(told.contains("2 levels"), "{told}");
    place.file("more.bimowl", &model.replace(" stairhead", ""));
    let told = place.run(&["compare", "main.bimowl", "more.bimowl"]);
    assert!(
        told.contains("3 (+1)") && told.contains("96 (+100.0 %)"),
        "{told}"
    );
    // without the word it is one more, and the roof under it a floor
    place.file("main.bimowl", &model.replace(" stairhead", ""));
    let told = place.run(&["test", "."]);
    assert!(told.contains("levels is 3, required = 2"), "{told}");
    place.file("main.bimowl", &model.replace("RF at 3300", "RF at 7000"));
    let told = place.run(&["check", "."]);
    assert!(
        told.contains("E0152 HT is a stairhead and not the topmost level"),
        "{told}"
    );
    place.file(
        "main.bimowl",
        &format!("{model}  space hall within well as up\n"),
    );
    let told = place.run(&["check", "."]);
    assert!(
        told.contains("E0152 HT is a stairhead, and HT/space/up is a room on it"),
        "{told}"
    );
}

/// The command that does the work is named where it is needed, once, and no more when it is done.
#[test]
fn check_names_the_command_that_does_it() {
    let model = "building \"N\"\ngrid x A..F every 8000\ngrid y 1..4 every 8000\n\
        level B1 at -3600\nlevel L00 at 0\nlevels L01..L03 from 3600 step 3600\nlevel RF at 14400\n\
        type slab S28 thickness 280 material concrete\ntype wall W25 thickness 250 material concrete\n\
        type column C30 section 300x300 material concrete\ntype column C35 section 350x350 material concrete\n\
        region core within B/2 .. C/3 inset 350\n\
        override B1..RF\n  slab S28 within A/1 .. F/4\n\
        override B1..L01\n  column C30 at */*\noverride L02..L03\n  column C35 at */*\n\
        ";
    let place = Place::new("names", model);
    let all = |told: &str| told.lines().filter(|l| l.starts_with("try: ")).count();
    let told = place.run(&["check", "."]);
    assert!(told.contains("try: `bimowl core . core --write`"), "{told}");
    assert!(
        told.contains("try: `bimowl cars . --lay B1 --write`"),
        "{told}"
    );
    assert!(
        told.contains("try: `bimowl structure . --mend --write`"),
        "{told}"
    );
    assert_eq!(all(&told), 3, "{told}");
    // each does what it is named for, and is named no more
    place.run(&["core", ".", "core", "--write"]);
    let told = place.run(&["check", "."]);
    assert!(!told.contains("bimowl core") && all(&told) == 2, "{told}");
    place.run(&["cars", ".", "--lay", "B1", "--write"]);
    let told = place.run(&["check", "."]);
    assert!(
        !told.contains("bays on B1") && told.contains("structure . --mend"),
        "{told}"
    );
    place.run(&["structure", ".", "--mend", "--write"]);
    let told = place.run(&["check", "."]);
    assert!(!told.contains("structure . --mend"), "{told}");
}

/// What the runs of phase 56 met: a stair that is to end inside, a column a little in the aisle, a block left
/// empty, and the strip of floor under the eaves that no area counted.
#[test]
fn lines_of_the_runs_of_an_attic_and_a_podium() {
    let root =
        env!("CARGO_MANIFEST_DIR").to_string() + "/../../evals/tasks/core-stair/start/main.bimowl";
    let place = Place::new("runs", &std::fs::read_to_string(root).unwrap());
    let told = place.run(&["core", ".", "core", "--no-roof", "--write"]);
    assert!(
        !told.contains("house") && told.contains("\nok: 5 levels"),
        "{told}"
    );
    assert!(
        place
            .run(&["people", "."])
            .contains("core-stair: up 3 storeys, 10.8 m")
    );
    // the page one reads before drawing says what the first check will ask
    let told = place.run(&["forms", "stairs"]);
    assert!(
        told.contains("`rules tr` asks:") && told.contains("max 160 without lift"),
        "{told}"
    );

    let park = "building \"P\"\ngrid x A..F every 8000\ngrid y 1..4 every 8000\nlevel B1 at -3600\nlevel L00 at 0\n\
        type slab S28 thickness 280 material concrete\ntype column C60 section 600x600 material concrete\n\
        override B1..L00\n  slab S28 within A/1 .. F/4\noverride B1\n  column C60 at */*\n\
        \x20 parking from A/2+(400,3250) to F/2+(-400,3250) aisle north as bays\n";
    let place = Place::new("aisle", park);
    let told = place.run(&["check", "."]);
    assert!(
        told.contains("stands 50 mm into the aisle of B1/parking/bays"),
        "{told}"
    );
    let bare = park.replace(
        "  parking from A/2+(400,3250) to F/2+(-400,3250) aisle north as bays\n",
        "",
    );
    place.file(
        "main.bimowl",
        &bare.replace("override B1\n", "override B1\n\noverride B1\n"),
    );
    let told = place.run(&["cars", ".", "--lay", "B1", "--write"]);
    assert!(
        !told.contains("W0001") && told.contains("parking rows"),
        "{told}"
    );

    let attic = "building \"A\"\ngrid x A B at 0 10000\ngrid y 1 2 at 0 8000\nlevel L00 at 0\nlevel L01 at 3000\nlevel RF at 4200\n\
        type wall W40 thickness 400 material masonry\ntype slab S20 thickness 200 material concrete\n\
        override L00..L01\n  slab S20 within A/1 .. B/2\n  space room within A/1 .. B/2\n\
        override L00\n  wall W40 loop A/1 B/1 B/2 A/2 as out\n\
        override L01\n  wall W40 along 1, 2\n  wall W40 along A, B under roof\n\
        override RF\n  slab S20 within A/1 .. B/2 fall 80 north south eaves 500 as roof\n";
    let place = Place::new("eaves", attic);
    let told = place.run(&["areas", "."]);
    // as large as the floor under it
    assert!(told.contains("L00..L01 each"), "{told}");
}

/// The grid one is told holds the bays it is said to hold, once it is drawn.
#[test]
fn a_grid_that_parks_is_told_before_drawing() {
    let park = |grid: &str| {
        format!(
            "building \"P\"\n{grid}level B1 at -3300\nlevel L00 at 0\nsite ground 6000\n\
             type slab S30 thickness 300 material concrete\ntype wall W25 thickness 250 material concrete\n\
             type column C60 section 600x600 material concrete\noverride B1..L00\n  slab S30 within A/1 .. F/5\n\
             \x20 column C60 at */*\n  wall W25 loop core as core\noverride B1\n  wall W25 loop A/1 F/1 F/5 A/5 as round\n"
        )
    };
    let place = Place::new("grid", "building \"P\"\n");
    let told = place.run(&["cars", "--grid", "28", "--within", "45x40"]);
    assert!(
        told.starts_with("cars: 30 bays and a ramp on 40.5 x 32.4 m"),
        "{told}"
    );
    let lines = told.lines().filter_map(|l| l.strip_prefix("  ")).take(3);
    let grid: String = lines.map(|l| format!("{l}\n")).collect();
    place.file("main.bimowl", &park(&grid));
    let laid = place.run(&["cars", ".", "--lay", "B1"]);
    assert!(laid.contains("cars: 30 bays in"), "{laid}");
    // a grid that holds too few is told of it by the brief
    place.file("brief.req", "brief \"P\"\nrequire parking >= 34\n");
    let laid = place.run(&["cars", ".", "--lay", "B1"]);
    assert!(
        laid.contains("the brief asks for 34: `bimowl cars --grid 34`"),
        "{laid}"
    );
    let told = place.run(&["cars", "--grid", "60", "--within", "30x30"]);
    assert!(told.contains("no grid with three cars"), "{told}");
}

/// Two stairs that come out on one roof: a house over each, both under one level; then no more is said.
#[test]
fn each_stair_to_a_roof_gets_its_house() {
    let root = env!("CARGO_MANIFEST_DIR").to_string() + "/../../examples/tower-30/";
    let read = |f: &str| std::fs::read_to_string(format!("{root}{f}")).unwrap();
    let place = Place::new("two", &read("main.bimowl"));
    let told = place.run(&["check", "."]);
    assert!(
        told.contains("L29/stair/stair-w and 1 more come out on RF through an open hole"),
        "{told}"
    );
    let told = place.run(&["stairs", ".", "--mend", "--write"]);
    assert!(
        told.contains("ok: 32 levels") && !told.contains("open hole"),
        "{told}"
    );
    let own = std::fs::read_to_string(place.0.join("main.bimowl")).unwrap();
    assert_eq!(own.matches(" stairhead\n").count(), 1);
    assert_eq!(own.matches("margin 200").count(), 2);
    // two that stand side by side share a roof, and no door leads from one into the other
    let root = env!("CARGO_MANIFEST_DIR").to_string() + "/../../examples/round-tower/main.bimowl";
    let round = std::fs::read_to_string(root).unwrap();
    let place = Place::new("side", round.split("\n# a house over").next().unwrap());
    place.run(&["stairs", ".", "--mend", "--write"]);
    let own = std::fs::read_to_string(place.0.join("main.bimowl")).unwrap();
    assert_eq!(own.matches("margin 200").count(), 1, "{own}");
    assert!(
        !own.contains(" in stairhouse.1 ") && !own.contains(" in stairhouse2.3 "),
        "{own}"
    );
    assert!(place.run(&["clash", "."]).contains(" 0 clashes"));
}

/// `--for 3` is a household, also in a house whose rooms have no dots: one toilet, one table, one double bed.
#[test]
fn a_household_is_furnished_not_each_room_for_all() {
    let house = HOUSE
        .replace(" as h.", " as ")
        .replace("between h.hall and h.wc", "between hall and wc");
    let house = house.replace("h.bed", "bed");
    let at = Place::new("three", &house);
    let all = [
        "furnish", ".", "living", "wc", "bed-1", "bed-2", "--for", "3",
    ];
    let set = ["--as", "living,dining,wc,bedroom,child"];
    let said = at.run(&[&all[..], &set[..]].concat());
    assert!(said.contains("(wc for 3): toilet, basin\n"), "{said}");
    assert_eq!(said.matches("(bedroom for 2)").count(), 1, "{said}");
    assert_eq!(said.matches("(child for 1)").count(), 1, "{said}");
    assert!(said.contains("chair x3"), "{said}");
}
