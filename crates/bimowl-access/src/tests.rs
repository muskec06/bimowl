// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

/// Two floors of 12 x 8 m on a plot with a street in the south: an office, a wc behind a door of 800,
/// a stair; `site` says what lies before the entrance, `core` what else leads up.
fn model(site: &str, core: &str) -> (Project, Geometry) {
    let text = format!(
        "building \"B\"\ngrid x A..C every 6000\ngrid y 1..2 every 8000\n{site}site street south width 7000\n\
         type slab S20 thickness 200 material concrete\ntype wall W20 thickness 200 material masonry\n\
         type door D90 size 900x2100\ntype door D80 size 800x2100\n\
         type lift P8 size 1100x1400 door D90 persons 8 speed 1.0\n\
         level L00 at 0 use t\nlevel L01 at 3000 use t\nlevel RF at 6000\n{core}\
         template t\n  slab S20 within A/1 .. C/2\n  wall W20 loop A/1 .. C/2 as out\n  wall W20 along B from 1 to 2\n\
         \x20 door D90 on B between 1 and 2 at 2000 as in\n\
         \x20 wall W20 from B/1+(3000,0) to B/2+(3000,0) as w\n  door D80 in w at 2000 as narrow\n\
         \x20 space office within A/1 .. B/2 as office\n  space hall within B/1 .. B/2+(3000,0) as hall\n\
         \x20 space wc within B/1+(3000,0) .. C/2 as wc\n\
         override L00\n  door D90 on 1 between A and B as front\n  stair width 1000 from A/2+(600,-500) to A/2+(5000,-500) as st\n\
         override L01\n  void within A/2+(500,-1100) .. A/2+(5100,-100) as well\n"
    );
    let l = load_sources(
        "m.bimowl",
        &MemLoader([("m.bimowl".to_string(), text)].into()),
    );
    assert!(l.project.is_some(), "{:?}", l.diags);
    let p = l.project.expect("a project");
    let g = bimowl_geom::build(&p);
    (p, g)
}

fn house(site: &str, core: &str) -> Vec<String> {
    let (p, g) = model(site, core);
    let a = access(&p, &g);
    a.bars()
        .into_iter()
        .map(|(b, all)| {
            let names: Vec<&str> = all.iter().map(|x| x.name.as_str()).collect();
            format!("{}: {}", names.join(", "), told(&p, &a, b).0)
        })
        .collect()
}

const FLAT: &str = "site ground 5000 at 0\n";
const LIFT: &str = "region well within A/1+(3500,200) .. A/1+(5500,2200)\nshaft lift within well levels L00..L01 cars P8 doors north\n";

#[test]
fn a_narrow_door_a_stair_and_a_step_are_told() {
    let narrow =
        |l: &str| format!("{l}/space/wc: {l}/door/narrow is 800 wide: 700 clear, needs 800");
    assert_eq!(
        house(FLAT, ""),
        [
            "L01/space/office, L01/space/hall, L01/space/wc: only L00/stair/st leads there"
                .to_string(),
            narrow("L00"),
            narrow("L01"),
        ]
    );
    assert_eq!(house(FLAT, LIFT), [narrow("L00"), narrow("L01")]);
    let step = house("site ground 5000 at -150\n", LIFT);
    assert_eq!(step[1..], [narrow("L00"), narrow("L01")]);
    assert!(
        step[0].starts_with("L00/space/office, L00/space/hall, L00/space/wc, L01/space/office")
    );
    assert!(step[0].ends_with("a step of 150 mm, 20 at most, before L00/door/front"));
}

/// Paving at the level of the floor: with steps it does not help, with a long drive it does.
#[test]
fn a_drive_takes_the_step_away() {
    let low = "site ground 5000 at -150\n";
    let paved = |way: &str| format!("{low}site paving south size 6000x2000 at 0 level 0 {way}\n");
    let barred = |way: &str| {
        let said = house(&paved(way), LIFT);
        said.iter().any(|x| x.contains("L00/space/office"))
    };
    assert!(barred("steps south to street"));
    assert!(barred("drive south width 1500"));
    assert!(!barred("drive south width 1500 to street"));
}

/// Only a model that asks is warned, and only for the uses it names.
#[test]
fn a_model_asks_for_it() {
    for (rule, n) in [
        ("", 0),
        ("rule room step max 20\n", 1),
        ("rule room step max 20 for office\n", 0),
        ("rule room step max 200\n", 1),
    ] {
        let (p, g) = model(FLAT, &format!("{LIFT}{rule}"));
        let origins = vec![("m.bimowl".to_string(), 1, 1); p.elements.len()];
        let all = warnings(&p, &g, &origins);
        assert_eq!(all.len(), 2 * n, "{rule}: {all:?}");
        assert!(all.iter().all(|d| d.code == "W0628"));
    }
}
