// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Radiators (step 22/05b): under a window by its name, held against what the room needs.

use bimowl_core::resolve::{MemLoader, load_sources};
use std::path::{Path, PathBuf};
use std::process::Command;

const ROOMS: &str = "building \"R\"
grid x A..C every 5000
grid y 1 2 at 0 5000
level L0 at 0
level RF at 3000
type wall EW thickness 200 material masonry
type slab S thickness 200 material concrete u 0.3
type window F size 2000x1500 sill 900 u 1.1
type window LOW size 2000x2300 sill 300 u 1.1
type piece R12 shape radiator size 1200x100 height 600 watts 1900
site cold -12
override L0
  slab S within A/1 .. C/2
  wall EW loop A/1 .. C/2 as out
  wall EW along B from 1 to 2 as mid
  window F on 1 between A and B at 1500 as garden
  window LOW on 1 between B and C at 1500 as low
  space living within A/1 .. B/2 as living
  space study within B/1 .. C/2 as study
FURNISH
override RF
  slab S within A/1 .. C/2
";

fn file(name: &str, furnish: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bimowl-radiators-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.bimowl"), ROOMS.replace("FURNISH", furnish)).unwrap();
    dir
}

fn run(dir: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .arg(args[0])
        .arg(dir)
        .args(&args[1..])
        .output()
        .unwrap();
    let both = [out.stdout, out.stderr].concat();
    String::from_utf8_lossy(&both).to_string()
}

#[test]
fn too_few_are_noticed_and_enough_are_not() {
    let one = "  furnish living: R12 under garden as heat";
    let few = file("few", one);
    let said = run(&few, &["check"]);
    assert_eq!(said.matches("W0583").count(), 1, "{said}");
    assert!(
        said.contains("living has radiators of 1900 W and needs"),
        "{said}"
    );
    let rooms = run(&few, &["heat", "--rooms"]);
    let has = |room: &str| {
        let l = rooms.lines().find(|l| l.contains(room)).unwrap();
        l.split_whitespace().nth(8).unwrap().to_string()
    };
    // a room without any is not judged
    assert_eq!((has("living"), has("study")), ("1900".into(), "-".into()));
    // what would do stands under the table
    let line = rooms.lines().find(|l| l.contains("living: "));
    assert!(line.unwrap().contains(" W too little: "), "{rooms}");

    let more = format!("{one}, R12 on west as heat-2, R12 on north as heat-3");
    let enough = file("enough", &more);
    let said = run(&enough, &["check"]);
    assert!(!said.contains("W0583") && !said.contains("W054"), "{said}");
    let _ = std::fs::remove_dir_all(few);
    let _ = std::fs::remove_dir_all(enough);
}

#[test]
fn it_stands_in_the_middle_of_its_window() {
    let dir = file("place", "  furnish living: R12 under garden as heat");
    let ifc = dir.join("a.ifc");
    run(&dir, &["build", "-o", ifc.to_str().unwrap()]);
    let text = std::fs::read_to_string(&ifc).unwrap();
    assert!(text.contains("=IFCSPACEHEATER("), "no space heater");
    assert!(text.contains("'OutputCapacity',$,IFCPOWERMEASURE(1900.0),$"));
    // the window goes from 1500 to 3500 of the wall: the radiator from 1900 to 3100, at its inner face
    let src = std::fs::read_to_string(dir.join("main.bimowl")).unwrap();
    let of = MemLoader([("h.bimowl".to_string(), src)].into());
    let p = load_sources("h.bimowl", &of).project.unwrap();
    let g = bimowl_geom::build(&p);
    let i = p
        .elements
        .iter()
        .position(|e| e.name == "living.heat")
        .unwrap();
    let all = g.items[i].solids.iter().flat_map(|s| match &s.profile {
        bimowl_geom::Profile::Polygon { outer, .. } => outer.clone(),
        bimowl_geom::Profile::Circle { .. } => Vec::new(),
    });
    let all: Vec<_> = all.collect();
    let low =
        |f: fn(&bimowl_core::model::Point2) -> f64| all.iter().map(f).fold(f64::MAX, f64::min);
    assert_eq!(
        (low(|q| q.x).round(), low(|q| q.y).round()),
        (1900.0, 100.0)
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn what_it_goes_under_has_to_be_there_and_high_enough() {
    let low = file("low", "  furnish study: radiator under low");
    let said = run(&low, &["check"]);
    let why = "it goes up to 720 and the sill of low is at 300";
    assert!(said.contains("W0540") && said.contains(why), "{said}");
    let none = file("none", "  furnish living: radiator under gardn");
    let said = run(&none, &["check"]);
    assert!(said.contains("E0142 no window \"gardn\" on L0"), "{said}");
    assert!(said.contains("windows there: garden, low"), "{said}");
    let other = file("other", "  furnish living: radiator under low");
    let said = run(&other, &["check"]);
    assert!(
        said.contains("window low is in no wall of living"),
        "{said}"
    );
    for d in [low, none, other] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// Only radiators give heat; without `watts` they count what is usual, and the answer says so.
#[test]
fn watts_are_of_radiators() {
    let dir = file("usual", "  furnish living: radiator under garden");
    // 1.2 x 0.1 x 0.6 m, 27 kW for each m3
    let said = run(&dir, &["heat", "--rooms"]);
    assert!(
        said.contains(" 1944 ") && said.contains("counts as usual"),
        "{said}"
    );
    let wrong = ROOMS
        .replace("shape radiator", "shape sofa")
        .replace("FURNISH", "");
    std::fs::write(dir.join("main.bimowl"), wrong).unwrap();
    let said = run(&dir, &["check"]);
    assert!(
        said.contains("only a radiator or a boiler has `watts`"),
        "{said}"
    );
    let _ = std::fs::remove_dir_all(dir);
}
