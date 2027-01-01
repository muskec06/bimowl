// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Golden parser tests: tests/golden/brief/*.req → *.out (canonical form, diagnostics,
//! summary), and the example briefs parse clean. `BLESS=1` regenerates.

use std::fs;
use std::path::Path;

#[test]
fn briefs_match_golden() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = root.join("tests/golden/brief");
    let mut names: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "req"))
        .collect();
    names.sort();
    assert!(!names.is_empty());
    for path in names {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let (b, d) = bimowl_brief::parse(&name, &fs::read_to_string(&path).unwrap());
        let mut got = b.to_string();
        for x in &d {
            got += &format!("{x}\n");
        }
        got += &format!("{}\n", bimowl_core::diag::summary(&d));
        let out = path.with_extension("out");
        if std::env::var_os("BLESS").is_some() {
            fs::write(&out, &got).unwrap();
        }
        assert_eq!(
            fs::read_to_string(&out).unwrap_or_default(),
            got,
            "{name}: BLESS=1 to update"
        );
    }
}

#[test]
fn example_briefs_parse_clean() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    for ex in [
        "courtyard",
        "house",
        "office",
        "bend",
        "villa",
        "timber-house",
        "podium-tower",
        "residential-6",
        "round-tower",
        "school",
        "tower-30",
    ] {
        let src = fs::read_to_string(root.join(ex).join("brief.req")).unwrap();
        let (b, d) = bimowl_brief::parse("brief.req", &src);
        assert!(d.is_empty(), "{ex}: {d:?}");
        assert!(b.reqs.len() >= 8, "{ex}");
    }
}
