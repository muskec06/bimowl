// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! One room, one area: `homes`, plans, plans in words, quantities and the IFC of the villa agree.

use std::path::Path;
use std::process::Command;

fn run(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v
}

/// Whether both hold the same numbers, each to within `by`.
fn same(what: &str, a: &[f64], b: &[f64], by: f64) {
    assert_eq!(a.len(), b.len(), "{what}: {a:?} {b:?}");
    for (x, y) in a.iter().zip(b) {
        assert!((x - y).abs() <= by, "{what}: {x} {y}");
    }
}

#[test]
fn a_room_has_one_net_area() {
    let villa = "examples/villa";
    // `  living 51.6, kitchen 25.9, …`
    let homes = run(&["homes", villa]);
    let rooms = homes.lines().find(|l| l.starts_with("  ")).unwrap();
    let homes = rooms.split(", ").map(|r| {
        let (_, n) = r.rsplit_once(' ').unwrap();
        n.parse().unwrap()
    });
    let homes = sorted(homes.collect());

    // `villa.living, 51.58 m2, …`
    let mut told = Vec::new();
    for level in ["L00", "L01"] {
        let text = run(&["draw", villa, "--level", level, "--tell"]);
        told.extend(text.lines().filter_map(|l| {
            let (_, l) = l.split_once(", ")?;
            l.split_once(" m2, ")?.0.parse::<f64>().ok()
        }));
    }
    let told = sorted(told);
    same("homes and --tell", &homes, &told, 0.0501);

    let place = std::env::temp_dir().join(format!("bimowl-areas-{}", std::process::id()));
    std::fs::create_dir_all(&place).unwrap();
    let ifc = place.join("villa.ifc");
    run(&["build", villa, "-o", ifc.to_str().unwrap()]);
    let text = std::fs::read_to_string(&ifc).unwrap();
    std::fs::remove_dir_all(&place).unwrap();
    // `IFCQUANTITYAREA('NetFloorArea',$,$,51.58,$)`
    let nets = text.split("'NetFloorArea',$,$,").skip(1);
    let nets = nets.map(|x| x.split(',').next().unwrap().parse::<f64>().unwrap());
    let mut nets = sorted(nets.collect());
    // the home as a whole
    let all = nets.pop().unwrap();
    // the two rooms of the garden are of no home
    nets.retain(|x| ![10.4, 22.0].iter().any(|y| (x - y).abs() < 0.001));
    let sum: f64 = nets.iter().sum();
    assert!((all - sum).abs() < 0.01, "{all} {sum}");
    same("--tell and the IFC", &told, &nets, 0.0051);
}
