// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A scripted MCP session against the real binary (tests/golden/mcp/session.in → .out):
//! every tool on examples/house plus protocol and path errors. Times are replaced by `<t>`.
//! `BLESS=1` regenerates.

use std::io::Write;
use std::process::{Command, Stdio};

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

/// Replaces the number before every ` ms` (resolve and run times) and the words of Windows for a file that is not there.
fn mask(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find(" ms") {
        let head = &rest[..i];
        let keep = head.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
        if keep.len() < head.len() {
            out.push_str(keep);
            out.push_str("<t>");
        } else {
            out.push_str(head);
        }
        out.push_str(" ms");
        rest = &rest[i + 3..];
    }
    out.push_str(rest);
    out.replace(
        "The system cannot find the file specified.",
        "No such file or directory",
    )
}

#[test]
fn golden_session() {
    let dir = format!("{}/tests/golden/mcp", root());
    let input = std::fs::read_to_string(format!("{dir}/session.in")).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(["mcp", "--root", &root()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let got = mask(&String::from_utf8(out.stdout).unwrap());
    let want_file = format!("{dir}/session.out");
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&want_file, &got).unwrap();
    }
    let want = std::fs::read_to_string(&want_file).unwrap_or_default();
    for (g, w) in got.lines().zip(want.lines()) {
        assert_eq!(g, w, "BLESS=1 to update tests/golden/mcp/session.out");
    }
    assert_eq!(got, want, "BLESS=1 to update tests/golden/mcp/session.out");
}
