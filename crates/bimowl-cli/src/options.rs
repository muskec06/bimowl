// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! An option the help of a command does not name is a mistake, not a wish to pass over.

use crate::{SWITCHES, help_of};

/// Those of every command.
const ALWAYS: [&str; 8] = [
    "--set",
    "--option",
    "--before",
    "--style",
    "-h",
    "--help",
    "-V",
    "--version",
];

/// The options a text names: `--level`, `-o`.
fn named(text: &str) -> Vec<&str> {
    let ends = |c: char| !(c.is_ascii_lowercase() || c == '-');
    let words = text.split(ends).filter(|w| {
        let word = w.trim_start_matches('-');
        !word.is_empty() && w.starts_with('-') && (w.starts_with("--") || word.len() == 1)
    });
    words.collect()
}

/// What is wrong with the options of a command line, in two lines.
pub fn unknown(args: &[String]) -> Option<String> {
    let command = args.first()?;
    let help = help_of(command)?;
    let known: Vec<&str> = named(&help).into_iter().chain(ALWAYS).collect();
    let mut it = args.iter().skip(1).peekable();
    while let Some(a) = it.next() {
        // `-5` is a number
        let is = a.starts_with('-') && a.trim_start_matches('-').starts_with(char::is_alphabetic);
        if !is {
            continue;
        }
        if known.contains(&a.as_str()) {
            let text = ["--old", "--new"].contains(&a.as_str());
            let value = !SWITCHES.contains(&a.as_str());
            if text || (value && it.peek().is_some_and(|v| !v.starts_with("--"))) {
                it.next();
            }
            continue;
        }
        let all = known.iter().copied();
        let hint = match bimowl_core::lang::near(a, all.clone()) {
            _ if a == "--furniture" && command == "draw" => {
                "furniture is on every plan; --room <name> has one room with its sides".to_string()
            }
            _ if a == "--view" && command == "draw" => {
                "a side of the building is --elevation south".to_string()
            }
            Some(n) => format!("did you mean {n}?"),
            None => {
                let mut all: Vec<&str> = all.filter(|w| !ALWAYS.contains(w)).collect();
                all.sort_unstable();
                all.dedup();
                match all.is_empty() {
                    true => format!("bimowl {command} --help"),
                    false => format!("it knows {}", all.join(", ")),
                }
            }
        };
        return Some(format!(
            "bimowl {command}: unknown option {a}\n  hint: {hint}"
        ));
    }
    None
}
