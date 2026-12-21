// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Golden tests for the parser: every `tests/golden/lang/*.bimowl` is parsed and its AST
//! summary plus diagnostics are compared with the `.out` file next to it.
//! Regenerate with `BLESS=1 cargo test -p bimowl-core --test lang_golden`.

use bimowl_core::lang::parse;
use std::fs;
use std::path::Path;

fn render(name: &str, src: &str) -> String {
    let (file, diags) = parse(name, src);
    let mut out = file.summary();
    if !diags.is_empty() {
        out += "--- diagnostics\n";
        for d in &diags {
            out += &format!("{d}\n");
        }
    }
    out
}

#[test]
fn golden_files_match() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden/lang");
    let bless = std::env::var_os("BLESS").is_some();
    let mut inputs: Vec<_> = fs::read_dir(&dir)
        .expect("tests/golden/lang exists")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "bimowl"))
        .collect();
    inputs.sort();
    assert!(inputs.len() >= 5, "golden inputs missing");
    let mut failed = Vec::new();
    for input in &inputs {
        let name = input.file_name().unwrap().to_string_lossy().into_owned();
        let src = fs::read_to_string(input).unwrap();
        let got = render(&name, &src);
        let expected_path = input.with_extension("out");
        if bless {
            fs::write(&expected_path, &got).unwrap();
            continue;
        }
        let expected = fs::read_to_string(&expected_path).unwrap_or_default();
        if got != expected {
            failed.push(format!("{name}:\n{got}"));
        }
    }
    assert!(
        failed.is_empty(),
        "golden mismatch (BLESS=1 to update):\n{}",
        failed.join("\n")
    );
}
