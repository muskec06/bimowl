// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The `bimowl` command. Commands are added phase by phase (docs/PROJECT.md §5).

use std::process::ExitCode;

const USAGE: &str = "\
bimowl — BIM as code, built for AI agents

Usage: bimowl <command> [options]

Commands:
  (none yet; `check` and `stats` arrive in phase 0)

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
        Some(other) => {
            eprintln!("bimowl: unknown command \"{other}\"\n  hint: run `bimowl --help`");
            ExitCode::from(2)
        }
    }
}
