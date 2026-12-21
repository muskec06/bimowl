// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! End-to-end tests that run the built `bimowl` binary.

use std::process::{Command, Output};

fn bimowl(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bimowl"))
        .args(args)
        .output()
        .expect("bimowl binary runs")
}

#[test]
fn version_prints_workspace_version() {
    let out = bimowl(&["--version"]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("bimowl {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn no_arguments_prints_help() {
    let out = bimowl(&[]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("bimowl — "));
}

#[test]
fn unknown_command_exits_2_with_hint() {
    let out = bimowl(&["frobnicate"]);
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unknown command \"frobnicate\""));
    assert!(err.contains("hint:"));
}

fn golden(rel: &str) -> String {
    format!("{}/../../tests/golden/{rel}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn check_ok_prints_summary_and_exits_0() {
    let out = bimowl(&["check", &golden("resolve/multi")]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "ok: 2 levels, 2 slabs, 8 columns\n"
    );
}

#[test]
fn check_broken_file_prints_located_diagnostics_and_exits_1() {
    let out = bimowl(&["check", &golden("resolve/err-names.bimowl")]);
    assert_eq!(out.status.code(), Some(1));
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        s.contains("err-names.bimowl:14:17 error E0101 unknown axis \"D\""),
        "{s}"
    );
    assert!(s.trim_end().ends_with("13 errors"), "{s}");
}

#[test]
fn check_without_path_exits_2() {
    let out = bimowl(&["check"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("hint:"));
}
