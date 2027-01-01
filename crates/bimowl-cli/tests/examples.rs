// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Golden tests: `bimowl check`, `bimowl stats`, `bimowl qto` and `bimowl cost` (with
//! examples/sample.prices) on every example in examples/.
//! The resolve time is replaced by `<t>`. Regenerate with
//! `BLESS=1 cargo test -p bimowl-cli --test examples`.

use std::fs;
use std::path::Path;
use std::process::Command;

fn run(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(args)
        .output()
        .expect("bimowl runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Replaces the number in `resolved in N ms`.
fn mask_time(s: &str) -> String {
    match (s.find("resolved in "), s.find(" ms")) {
        (Some(a), Some(b)) if b > a => format!("{}resolved in <t>{}", &s[..a], &s[b..]),
        _ => s.to_string(),
    }
}

#[test]
fn examples_check_stats_and_qto_match_golden() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let golden = root.join("tests/golden/examples");
    let bless = std::env::var_os("BLESS").is_some();
    let mut names: Vec<String> = fs::read_dir(root.join("examples"))
        .unwrap()
        .map(|e| e.unwrap())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "bend",
            "courtyard",
            "house",
            "office",
            "podium-tower",
            "residential-6",
            "round-tower",
            "school",
            "timber-house",
            "tower-30",
            "villa"
        ]
    );
    let mut failed = Vec::new();
    for name in &names {
        let dir = format!("examples/{name}");
        let dir = root.join(dir);
        let dir = dir.to_str().unwrap();
        let (ok, check) = run(&["check", dir]);
        assert!(ok, "{name}: {check}");
        // an example has none, and a golden file no path of this machine
        assert!(!check.contains(" warning "), "{name}: {check}");
        let (_, stats) = run(&["stats", dir]);
        let (ok, qto) = run(&["qto", dir]);
        assert!(ok, "{name}: {qto}");
        let prices = root.join("examples/sample.prices");
        let (ok, cost) = run(&["cost", dir, "--prices", prices.to_str().unwrap()]);
        assert!(ok, "{name}: {cost}");
        let cost = cost.replace(prices.to_str().unwrap(), "examples/sample.prices");
        let got = format!(
            "$ bimowl check\n{check}$ bimowl stats\n{}$ bimowl qto\n{qto}$ bimowl cost --prices examples/sample.prices\n{cost}",
            mask_time(&stats)
        );
        let path = golden.join(format!("{name}.out"));
        if bless {
            fs::write(&path, &got).unwrap();
        } else if fs::read_to_string(&path).unwrap_or_default() != got {
            failed.push(format!("{name}:\n{got}"));
        }
    }
    assert!(
        failed.is_empty(),
        "golden mismatch (BLESS=1 to update):\n{}",
        failed.join("\n")
    );
}

#[test]
fn tower_is_short_and_fast() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/tower-30");
    let lines = fs::read_to_string(root.join("main.bimowl"))
        .unwrap()
        .lines()
        .count();
    assert!(lines < 150, "tower-30 has {lines} lines");
    let (ok, json) = run(&["stats", root.to_str().unwrap(), "--json"]);
    assert!(ok);
    let ms: f64 = json
        .split("\"resolve_ms\":")
        .nth(1)
        .and_then(|s| s.split(',').next())
        .and_then(|s| s.parse().ok())
        .expect("resolve_ms in json");
    // debug builds are ~10x slower than release; release resolves in tens of ms
    assert!(ms < 1000.0, "tower-30 resolved in {ms} ms");
}
