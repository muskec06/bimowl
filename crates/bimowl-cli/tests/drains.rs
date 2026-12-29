// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `drain R100 on house`: gutters and downpipes of a roof, from the model to IFC and back.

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

/// A model of its own from a shed of 12 x 8 m; `more` goes to the level of the roof.
fn shed(name: &str, head: &str, wall: &str, roof: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("drains");
    std::fs::create_dir_all(&dir).expect("a folder");
    let file = dir.join(format!("{name}.bimowl"));
    let text = format!(
        "building \"Shed\"
grid x A..C at 0 6000 12000
grid y 1..2 at 0 8000
level L00 at 0
level RF at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type window F18 size 1800x1200 sill 900
rule slab span/thickness max 45
type door D90 size 900x2100
type drain R100 diameter 100 material zinc
{head}
override L00
  slab S20 within A/1 .. C/2 as floor
  wall W20 loop A/1 .. C/2 as shell
  door D90 on A between 1 and 2
{wall}
override RF
{roof}
"
    );
    std::fs::write(&file, text).expect("a model");
    file
}

const ROOF: &str = "  slab S20 within A/1 .. C/2 fall 30 north south eaves 400 as house\n";

fn shown(file: &Path) -> Vec<String> {
    let all = run(&["show", file.to_str().unwrap(), "*/drain/*"]);
    let ids = all.lines().filter(|l| l.starts_with("RF/drain/"));
    ids.map(|l| l.split(' ').next().unwrap()[9..].to_string())
        .collect()
}

#[test]
fn as_many_as_the_water_needs() {
    let one = shed("one", "", "", &format!("{ROOF}  drain R100 on house"));
    let ids = [
        "house.gutter-north",
        "house.pipe-north-1",
        "house.gutter-south",
        "house.pipe-south-1",
    ];
    assert_eq!(shown(&one), ids);
    assert!(run(&["check", one.to_str().unwrap()]).starts_with("ok: "));
    // twice the rain, twice the pipes
    let rule = "rule drain rain max 0.09";
    let two = shed("two", rule, "", &format!("{ROOF}  drain R100 on house"));
    assert_eq!(shown(&two).len(), 6);
    // the axis said once is not enough then
    let at = format!("{ROOF}  drain R100 on house at A");
    let few = run(&["check", shed("few", rule, "", &at).to_str().unwrap()]);
    // on both sides
    assert!(few.contains("to a gutter that takes 4.2 (×2)"), "{few}");
}

#[test]
fn clear_of_what_opens() {
    let wall = "  window F18 on 1 between A and B at 100\n";
    let auto = shed("auto", "", wall, &format!("{ROOF}  drain R100 on house"));
    let said = run(&["check", auto.to_str().unwrap()]);
    assert!(!said.contains("W0580"), "{said}");
    let wall = "  window F18 on 1 between A and C\n";
    let at = format!("{ROOF}  drain R100 on house at B");
    let said = run(&["check", shed("before", "", wall, &at).to_str().unwrap()]);
    let want = "W0580 RF/drain/house.pipe-south-B runs before L00/window/1.A-C";
    assert!(said.contains(want), "{said}");
}

#[test]
fn says_what_is_wrong() {
    let check = |name: &str, roof: &str| {
        let f = shed(name, "", "", roof);
        run(&["check", f.to_str().unwrap()])
    };
    let on = |line: &str| format!("{ROOF}  {line}");
    let said = check("no-roof", &on("drain R100 on hose"));
    assert!(said.contains("E0111 no slab \"hose\" on RF"), "{said}");
    let said = check("no-type", &on("drain R80 on house"));
    assert!(said.contains("E0104 unknown drain type \"R80\""), "{said}");
    let said = check("no-axis", &on("drain R100 on house at 1"));
    assert!(said.contains("E0110 1 crosses no gutter"), "{said}");
    let said = check("twice", &on("drain R100 on house\n  drain R100 on house"));
    assert!(said.contains("E0105 the water of house"), "{said}");
    let flat = "  slab S20 within A/1 .. C/2 as plate\n  drain R100 on plate";
    let said = check("flat", flat);
    assert!(said.contains("E0110 plate is flat"), "{said}");
    let dome = "  slab S20 within A/1 .. C/2 dome 2000 as cap\n  drain R100 on cap";
    let said = check("dome", dome);
    assert!(said.contains("E0110 cap has a low side"), "{said}");
}

#[test]
fn a_system_in_the_ifc() {
    let model = shed(
        "ifc",
        "",
        "",
        &format!("{ROOF}  drain R100 on house at A, C"),
    );
    let ifc = model.with_extension("ifc");
    run(&[
        "build",
        model.to_str().unwrap(),
        "-o",
        ifc.to_str().unwrap(),
    ]);
    let text = std::fs::read_to_string(&ifc).expect("an IFC");
    let count = |w: &str| text.matches(w).count();
    assert_eq!(count("=IFCPIPESEGMENT("), 6);
    // two of them and their type
    assert_eq!(count(".GUTTER."), 3);
    assert_eq!(count(".STORMWATER."), 1);
    let said = run(&["import", ifc.to_str().unwrap()]);
    assert!(
        said.starts_with("ok: ") && said.contains("6 drains"),
        "{said}"
    );
    let back = run(&["qto", ifc.to_str().unwrap()]);
    let qto = run(&["qto", model.to_str().unwrap()]);
    let row = qto.lines().find(|l| l.starts_with("drain R100"));
    assert!(row.is_some_and(|l| l.contains("count 6")), "{qto}");
    assert_eq!(
        back.lines().find(|l| l.starts_with("drain R100")),
        row,
        "{back}"
    );
}

const FLAT: &str =
    "  slab S20 within A/1 .. C/2 as plate\n  wall W20 loop A/1 .. C/2 height 500 as parapet\n";

#[test]
fn flat_over_an_edge() {
    let model = |name: &str, line: &str| shed(name, "", "", &format!("{FLAT}{line}"));
    let ok = model("flat-ok", "  drain R100 on plate to north fall 2");
    let ids = [
        "plate.outlet-north-1",
        "plate.pipe-north-1",
        "plate.overflow-north",
    ];
    assert_eq!(shown(&ok), ids);
    let text = run(&["check", ok.to_str().unwrap()]);
    assert!(text.starts_with("ok: "), "{text}");
    let both = "  drain R100 on plate to north, south at A, C overflow east";
    let both = shown(&model("flat-both", both));
    assert_eq!(both.len(), 9, "{both:?}");
    assert_eq!(both[8], "plate.overflow-east");
    // twice the rain, twice the outlets
    let rain = "rule drain rain max 0.09";
    let line = format!("{FLAT}  drain R100 on plate to north");
    let two = shown(&shed("flat-rain", rain, "", &line));
    assert_eq!(two.len(), 5, "{two:?}");
}

#[test]
fn flat_down_a_shaft() {
    let head = "region riser within A/1+(3000,3000) .. A/1+(3600,3600)\nshaft riser within riser levels L00..RF for drain";
    let line = format!("{FLAT}  drain R100 on plate into riser overflow south");
    let file = shed("flat-shaft", head, "", &line);
    let ids = [
        "plate.outlet-riser",
        "plate.pipe-riser",
        "plate.overflow-south",
    ];
    assert_eq!(shown(&file), ids);
    let clash = run(&["clash", file.to_str().unwrap()]);
    assert!(clash.contains(" 0 clashes"), "{clash}");
}

#[test]
fn flat_and_not_drained() {
    let says = |name: &str, line: &str, want: &str| {
        let file = shed(name, "", "", &format!("{FLAT}{line}"));
        let text = run(&["check", file.to_str().unwrap()]);
        assert!(text.contains(want), "{want}: {text}");
    };
    says(
        "f1",
        "  drain R100 on plate",
        "plate is flat: say where its water goes",
    );
    says(
        "f2",
        "  drain R100 on plate into riser",
        "no shaft \"riser\"",
    );
    says(
        "f3",
        "  drain R100 on plate to north at 2",
        "2 crosses no drained edge of plate",
    );
    let line = format!("{ROOF}  drain R100 on house to north");
    let text = run(&["check", shed("f4", "", "", &line).to_str().unwrap()]);
    assert!(
        text.contains("house falls to its gutters already"),
        "{text}"
    );
    // a model that says where the water of one roof goes is asked about the others
    let head = "level TOP at 6000";
    let line = "  slab S20 within A/1 .. B/2 as low\n  wall W20 loop A/1 .. B/2 height 500 as rim\n  slab S20 within B/1+(500,0) .. C/2 fall 30 east as shed\n  drain R100 on shed\n";
    let text = run(&["check", shed("f5", head, "", line).to_str().unwrap()]);
    assert!(
        text.contains("W0581 RF/slab/low lies in a parapet"),
        "{text}"
    );
}
