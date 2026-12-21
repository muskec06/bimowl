// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Golden tests for the resolver: every `tests/golden/resolve/*.bimowl` file and every
//! directory with a `main.bimowl` is resolved; the dump of the project (or nothing),
//! the diagnostics and the summary are compared with the `.out` file next to it.
//! Regenerate with `BLESS=1 cargo test -p bimowl-core --test resolve_golden`.

use bimowl_core::resolve::{self, Loader};
use std::fs;
use std::path::{Path, PathBuf};

/// Reads paths relative to the golden directory, so diagnostics show short names.
struct Rooted(PathBuf);

impl Loader for Rooted {
    fn read(&self, path: &str) -> Result<String, String> {
        fs::read_to_string(self.0.join(path)).map_err(|_| "no such file".to_string())
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden")
}

fn render(root: &Path, entry: &str) -> String {
    let (p, diags) = resolve::load(entry, &Rooted(root.to_path_buf()));
    let mut out = p.as_ref().map(resolve::dump).unwrap_or_default();
    for d in &diags {
        out += &format!("{d}\n");
    }
    out + &resolve::summary(p.as_ref(), &diags) + "\n"
}

#[test]
fn golden_files_match() {
    let dir = root().join("resolve");
    let bless = std::env::var_os("BLESS").is_some();
    let mut entries: Vec<(String, PathBuf)> = Vec::new();
    for e in fs::read_dir(&dir).expect("tests/golden/resolve exists") {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() && p.join("main.bimowl").exists() {
            entries.push((
                format!("{name}/main.bimowl"),
                dir.join(format!("{name}.out")),
            ));
        } else if p.extension().is_some_and(|x| x == "bimowl") {
            entries.push((name, p.with_extension("out")));
        }
    }
    entries.sort();
    assert!(entries.len() >= 5, "golden inputs missing");
    let mut failed = Vec::new();
    for (entry, out) in &entries {
        let got = render(&dir, entry);
        if bless {
            fs::write(out, &got).unwrap();
        } else if fs::read_to_string(out).unwrap_or_default() != got {
            failed.push(format!("{entry}:\n{got}"));
        }
    }
    assert!(
        failed.is_empty(),
        "golden mismatch (BLESS=1 to update):\n{}",
        failed.join("\n")
    );
}

#[test]
fn tower_resolves_to_expected_counts() {
    let got = render(&root(), "lang/tower-30.bimowl");
    let summary = got.lines().last().unwrap();
    assert_eq!(
        summary,
        "ok: 32 levels, 463 walls, 32 slabs, 1,464 columns, 2,460 beams, 118 openings, \
         146 doors, 10 windows, 88 spaces, 61 stairs"
    );
}
