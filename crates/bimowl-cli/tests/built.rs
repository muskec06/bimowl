// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl areas`: the parts of a level never add up to more than the level.

use std::process::Command;

fn run(model: &str) -> String {
    let at = format!("{}/../../examples/{model}", env!("CARGO_MANIFEST_DIR"));
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(["areas", &at, "--json"])
        .output();
    String::from_utf8(out.expect("bimowl runs").stdout).expect("text")
}

#[test]
fn parts_fit_in_their_level() {
    for model in ["house", "villa", "office", "school", "podium-tower"] {
        let text = run(model);
        let left: Vec<f64> = text
            .split("\"nameless_m2\":")
            .skip(1)
            .filter_map(|x| x.split(',').next()?.parse().ok())
            .collect();
        assert!(!left.is_empty(), "{model}: {text}");
        assert!(left.iter().all(|a| *a > -0.5), "{model}: {left:?}");
    }
}
