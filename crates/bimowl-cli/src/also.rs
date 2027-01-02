// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `--also "areas; heat --rooms; show L01/door/*"`: what else one wants to know of the same model,
//! answered under the answer of `check`, `test` or `edit --check`. One call in place of a row of them.

use crate::{flag, load, options, positional, run};
use std::process::ExitCode;

/// The commands that can be asked so: they read the model and print.
const READ: [&str; 26] = [
    "access",
    "air",
    "areas",
    "carbon",
    "cars",
    "check",
    "circuits",
    "clash",
    "cost",
    "draw",
    "facade",
    "fire",
    "forms",
    "heat",
    "homes",
    "light",
    "people",
    "qto",
    "rules",
    "services",
    "shots",
    "show",
    "sound",
    "stats",
    "structure",
    "ways",
];
/// Those that take no model.
const BARE: [&str; 2] = ["forms", "rules"];
/// What writes a file.
const WRITES: [&str; 12] = [
    "-o",
    "--csv",
    "--xlsx",
    "--write",
    "--png",
    "--pdf",
    "--dxf",
    "--dwg",
    "--lisp",
    "--converter",
    "--also",
    "--json",
];

/// The questions of a command line, each as the arguments of its own command. `None`: none are
/// asked. `Err`: what is wrong with them.
pub fn asked(args: &[String]) -> Option<Result<Vec<Vec<String>>, String>> {
    let command = args.first()?.as_str();
    let all: Vec<&String> = (args.iter().enumerate())
        .filter(|(i, a)| *a == "--also" && !["--old", "--new"].contains(&args[i - 1].as_str()))
        .filter_map(|(i, _)| args.get(i + 1))
        .collect();
    if all.is_empty() {
        return None;
    }
    let model = match command {
        "edit" => flag(args, "--check"),
        _ => positional(args),
    };
    let Some(model) = model else {
        return Some(Err(
            "--also is about the model that is checked: with `--check <model>`".into(),
        ));
    };
    if args.iter().any(|a| a == "--json") {
        return Some(Err("--also and --json do not go together".into()));
    }
    let one = all.iter().flat_map(|t| t.split(';'));
    let one = one.map(str::trim).filter(|t| !t.is_empty());
    Some(one.map(|t| question(t, model)).collect())
}

fn question(text: &str, model: &str) -> Result<Vec<String>, String> {
    let mut words: Vec<String> = text
        .split_whitespace()
        .map(|w| w.trim_matches(['"', '\'', '`']).to_string())
        .filter(|w| w != "bimowl")
        .collect();
    let Some(command) = words.first().cloned() else {
        return Err("--also needs the name of a report".into());
    };
    if !READ.contains(&command.as_str()) {
        return Err(format!(
            "--also cannot ask \"{command}\"{}; it knows {}",
            if command.starts_with("lift") {
                " (lifts are in people)"
            } else {
                ""
            },
            READ.join(", ")
        ));
    }
    // a drawing to look at is an answer too
    let drawn = ["draw", "shots"].contains(&command.as_str()) && words.iter().any(|w| w == "-o");
    let writes = |w: &&String| WRITES.contains(&w.as_str()) && !(drawn && *w == "-o");
    if let Some(w) = words.iter().find(writes) {
        return Err(format!("--also only asks: `{text}` without {w}"));
    }
    if command == "draw" && !drawn && !words.iter().any(|w| w == "--tell") {
        words.push("--tell".into());
    }
    let named = words.get(1).is_some_and(|w| w == model);
    if !named && !BARE.contains(&command.as_str()) {
        words.insert(1, model.to_string());
    }
    Ok(words)
}

/// Answers them, each under a line with the question.
pub fn answer(asks: &[Vec<String>]) {
    let model = asks.iter().find(|a| !BARE.contains(&a[0].as_str()));
    if let Some(m) = model
        && load::model(&m[1]).project.is_none()
    {
        println!("also: not asked, the model has errors");
        return;
    }
    // the warnings of reading it stand above, once
    load::quiet();
    for a in asks {
        let skip = usize::from(!BARE.contains(&a[0].as_str()));
        let rest: Vec<&str> = a.iter().skip(1 + skip).map(String::as_str).collect();
        println!("{}", format!("\n== {} {}", a[0], rest.join(" ")).trim_end());
        match options::unknown(a) {
            Some(why) => println!("{why}"),
            None => {
                let _: ExitCode = run(a);
            }
        }
    }
}
