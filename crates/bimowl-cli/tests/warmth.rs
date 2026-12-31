// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `heat --damp` and `heat --year` as one reads them (phase 36).

use std::process::Command;

const HOUSE: &str = "building \"H\"
grid x A B at 0 6000
grid y 1 2 at 0 5000
level L0 at 0
level RF at 3000
type wall EW layers concrete 200, wool 100, gypsum 13
type slab GF layers screed 50, xps 80, concrete 150
type slab RT layers membrane 5, xps 140, concrete 200
type window F size 2000x1500 sill 900 u 1.1 g 0.5
override L0
  slab GF within A/1 .. B/2
  wall EW loop A/1 .. B/2 as out
  window F on 1 between A and B at 2000
  space living within A/1 .. B/2
override RF
  slab RT within A/1 .. B/2
";

fn said(name: &str, more: &str, args: &[&str]) -> String {
    let dir = std::env::temp_dir().join(format!("bimowl-warmth-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.bimowl"), format!("{HOUSE}{more}")).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_bimowl"));
    let out = c.arg(args[0]).arg(&dir).args(&args[1..]).output().unwrap();
    String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).to_string()
}

#[test]
fn wool_inside_a_concrete_wall_gets_wet() {
    let check = said("wet", "", &["check"]);
    assert_eq!(check.matches("W0616").count(), 1, "{check}");
    let damp = said("wet", "", &["heat", "--damp"]);
    assert!(
        damp.contains("gathers between concrete and wool (max 1.0)"),
        "{damp}"
    );
    let foil = "conducts gypsum 0.25\nvapour gypsum sd 100\n";
    let check = said("foil", foil, &["check"]);
    assert!(!check.contains("W0616"), "{check}");
}

#[test]
fn a_year_needs_its_months() {
    let none = said("none", "", &["heat", "--year"]);
    assert!(none.contains("hint: site months "), "{none}");
    let months = "site months 0 1 5 11 16 20 23 23 18 13 7 2\n";
    let dark = said("dark", months, &["heat", "--year"]);
    assert!(dark.contains("no sun is in it"), "{dark}");
    let sun =
        "site latitude 40 longitude 33\nsite sun 50 70 115 145 185 200 215 190 150 100 60 45\n";
    let light = said("light", &format!("{months}{sun}"), &["heat", "--year"]);
    let kwh = |text: &str| -> f64 {
        let at = text.split("heating takes ").nth(1).unwrap();
        at.split(' ').next().unwrap().parse().unwrap()
    };
    assert!(
        kwh(&light) < kwh(&dark) && kwh(&light) > 0.5 * kwh(&dark),
        "{light}{dark}"
    );
    let bad = said("bad", "site months 1 2 3\n", &["check"]);
    assert!(
        bad.contains("`site months` has 3 numbers and needs twelve"),
        "{bad}"
    );
}

#[test]
fn files_for_other_programs() {
    let at =
        |name: &str| std::env::temp_dir().join(format!("bimowl-{}-{name}", std::process::id()));
    let (idf, xml) = (at("h.idf"), at("h.xml"));
    let args = [
        "heat",
        "--idf",
        idf.to_str().unwrap(),
        "--gbxml",
        xml.to_str().unwrap(),
    ];
    let told = said("files", "", &args);
    assert_eq!(
        told.matches(": 1 rooms, 1 of them heated, 6 faces, 1 windows")
            .count(),
        2,
        "{told}"
    );
    let idf = std::fs::read_to_string(idf).unwrap();
    assert!(
        idf.starts_with("! H: written by bimowl for EnergyPlus 24.2"),
        "{idf}"
    );
    let xml = std::fs::read_to_string(xml).unwrap();
    assert!(xml.contains("surfaceType=\"SlabOnGrade\""), "{xml}");
}

#[test]
fn what_a_certificate_asks() {
    let told = said("areas", "", &["heat", "--areas"]);
    assert!(told.contains("the climate zone: site climate 3"), "{told}");
    assert!(told.contains("not in a model: the plot"), "{told}");
    let csv = std::env::temp_dir().join(format!("bimowl-{}-areas.csv", std::process::id()));
    said(
        "areas-csv",
        "",
        &["heat", "--areas", "--csv", csv.to_str().unwrap()],
    );
    let csv = std::fs::read_to_string(csv).unwrap();
    assert!(csv.starts_with("entry,of,looks,value,unit,from\n"), "{csv}");
    assert!(csv.lines().all(|l| l.matches(',').count() == 5), "{csv}");
    assert!(csv.lines().any(|l| l.starts_with("layer,wall ")), "{csv}");
}
