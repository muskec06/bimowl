// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The `bimowl` command. Commands are added phase by phase (docs/PROJECT.md §5).

use std::process::ExitCode;

const USAGE: &str = "\
bimowl — BIM as code, built for AI agents

Usage: bimowl <command> [options]

Commands:
  check <file|dir>   Parse and resolve a model; print diagnostics and a summary.
                     A directory means <dir>/main.bimowl. Exit code 1 on errors.

Options:
  -h, --help       Print this help
  -V, --version    Print the version";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help" | "help") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some("-V" | "--version") => {
            println!("bimowl {}", bimowl_core::VERSION);
            ExitCode::SUCCESS
        }
        Some("check") => match args.get(1) {
            Some(path) => check(path),
            None => {
                eprintln!("bimowl check: missing <file|dir>\n  hint: bimowl check tower.bimowl");
                ExitCode::from(2)
            }
        },
        Some(other) => {
            eprintln!("bimowl: unknown command \"{other}\"\n  hint: run `bimowl --help`");
            ExitCode::from(2)
        }
    }
}

/// The file to load for `path`: the path itself, or `<dir>/main.bimowl` for a directory.
fn entry(path: &str) -> String {
    if std::path::Path::new(path).is_dir() {
        format!("{}/main.bimowl", path.trim_end_matches('/'))
    } else {
        path.to_string()
    }
}

fn check(path: &str) -> ExitCode {
    use bimowl_core::resolve;
    let (project, diags) = resolve::load(&entry(path), &resolve::FsLoader);
    for d in &diags {
        println!("{d}");
    }
    println!("{}", resolve::summary(project.as_ref(), &diags));
    if project.is_some() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
