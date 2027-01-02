// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `edit`: lines of one or several files replaced in one call, all or none, a type renamed wherever it is
//! written, and what of the warnings after it stood there before.

use crate::{check, lints, load, test, write_out};
use bimowl_core::diag::Severity;
use bimowl_core::resolve::swap_words;
use std::collections::BTreeMap;
use std::process::ExitCode;

/// One replacement of `edit`: the text as it stands, by the text to come. The line is where the
/// caller saw it.
struct Swap<'a> {
    file: &'a str,
    line: Option<usize>,
    old: &'a str,
    new: &'a str,
}

/// A place another command changes: the lines as they stand there, and what comes for them.
pub struct Place {
    pub file: String,
    pub line: usize,
    pub old: String,
    pub new: String,
}

fn swaps(all: &[Place]) -> Vec<Swap<'_>> {
    all.iter()
        .map(|p| Swap {
            file: &p.file,
            line: Some(p.line),
            old: &p.old,
            new: &p.new,
        })
        .collect()
}

/// Replaces them, all or none, and runs `check`.
pub fn replace_all(places: &[Place], model: &str) -> ExitCode {
    edit(&Asked {
        swaps: swaps(places),
        model: Some(model),
        ..Asked::default()
    })
}

/// What one call asks for.
#[derive(Default)]
struct Asked<'a> {
    swaps: Vec<Swap<'a>>,
    names: Vec<(String, String)>,
    model: Option<&'a str>,
    last: bool,
}

/// `<file> --line N --old A --new B`, as often as wanted, each file before its own places; `None` when one
/// of a pair is missing.
fn asked(args: &[String]) -> Option<Asked<'_>> {
    let mut all = Asked::default();
    let (mut file, mut line, mut old) = (None, None, None);
    let mut i = 1;
    while i < args.len() {
        let word = args[i].as_str();
        if word == "--final" {
            all.last = true;
            i += 1;
            continue;
        }
        if !word.starts_with('-') {
            if line.is_some() || old.is_some() {
                return None;
            }
            file = Some(word);
            i += 1;
            continue;
        }
        let value = args.get(i + 1)?;
        match word {
            "--line" if line.is_none() => line = Some(value.parse::<usize>().ok()?),
            "--old" if old.is_none() => old = Some(value.as_str()),
            "--new" => all.swaps.push(Swap {
                file: file?,
                line: line.take(),
                old: old.take()?,
                new: value,
            }),
            "--rename" => {
                all.names.push((value.clone(), args.get(i + 2)?.clone()));
                i += 1;
            }
            "--check" => all.model = Some(value),
            "--also" => {}
            _ => return None,
        }
        i += 2;
    }
    // `edit . --rename S22 S20`: the model is the one named
    if all.model.is_none() && !all.names.is_empty() && all.swaps.is_empty() {
        all.model = file;
    }
    let some = !all.swaps.is_empty() || !all.names.is_empty();
    (line.is_none() && old.is_none() && some).then_some(all)
}

pub fn run(args: &[String]) -> ExitCode {
    match asked(args) {
        Some(a) => edit(&a),
        None => {
            eprintln!(
                "bimowl edit: needs <file> --line N --old <text> --new <text>, as often as there are places\n  hint: bimowl edit main.bimowl --line 29 --old '  column C60 at */*' --new '  column C70 at */*' --check ."
            );
            ExitCode::from(2)
        }
    }
}

/// The lines without their ends; one line end after the last line is not one more line.
fn lines_of(text: &str) -> Vec<&str> {
    text.strip_suffix('\n').unwrap_or(text).lines().collect()
}

/// How far a line may have moved from where `edit` looks for it.
const MOVED: usize = 15;

/// Where `old` stands in `lines` (from 0): at the line given, else at the only place that reads so.
fn place(lines: &[&str], s: &Swap) -> Result<usize, String> {
    let old = match lines_of(s.old) {
        v if v.is_empty() => vec![""],
        v => v,
    };
    let reads = |at: usize| {
        lines.get(at..at + old.len()).is_some_and(|l| {
            l.iter()
                .zip(&old)
                .all(|(a, b)| a.trim_end() == b.trim_end())
        })
    };
    if let Some(n) = s.line
        && n > 0
        && reads(n - 1)
    {
        return Ok(n - 1);
    }
    let all: Vec<usize> = (0..lines.len()).filter(|&i| reads(i)).collect();
    match (all.as_slice(), s.line) {
        ([one], None) => Ok(*one),
        // moved by edits before this one; farther off it is more likely a line of another floor
        ([one], Some(n)) if one.abs_diff(n) <= MOVED && !s.old.trim().is_empty() => Ok(*one),
        (all, Some(n)) if n == 0 || n > lines.len() => {
            let there = match all {
                [one] => format!("\n  hint: line {} reads so: --line {}", one + 1, one + 1),
                _ => String::new(),
            };
            Err(format!(
                "{n}:1 error E0902 no line {n} (file has {} lines){there}",
                lines.len()
            ))
        }
        ([], Some(n)) => Err(format!(
            "{n}:1 error E0903 line {n} reads \"{}\", not the --old text, which stands nowhere in the file\n  hint: copy the line as it is, indentation included",
            lines[n - 1]
        )),
        ([one], Some(n)) => Err(format!(
            "{n}:1 error E0903 line {n} reads \"{}\", not the --old text\n  hint: line {} reads so: --line {}, if you mean that one",
            lines[n - 1],
            one + 1,
            one + 1
        )),
        ([], None) => {
            let near = lines.iter().position(|l| l.trim() == old[0].trim());
            let hint = match near {
                Some(i) => format!("line {} reads \"{}\"", i + 1, lines[i]),
                None => "copy the line as it is, indentation included".to_string(),
            };
            Err(format!(
                "1:1 error E0903 the --old text \"{}\" stands nowhere in the file\n  hint: {hint}",
                old[0]
            ))
        }
        (many, _) => Err(format!(
            "{}:1 error E0903 the --old text \"{}\" stands on lines {}\n  hint: say which: --line {}",
            many[0] + 1,
            old[0],
            many.iter()
                .map(|i| (i + 1).to_string())
                .collect::<Vec<_>>()
                .join(", "),
            many[0] + 1
        )),
    }
}

/// A file with its places replaced, and what is told of each. `Err`: the places that do not fit.
fn replaced(file: &str, src: &str, swaps: &[&Swap]) -> Result<(String, Vec<String>), Vec<String>> {
    let lines: Vec<&str> = src.lines().collect();
    let mut places: Vec<(usize, usize, &Swap)> = vec![];
    let mut bad = vec![];
    for &s in swaps {
        match place(&lines, s) {
            Ok(at) => places.push((at, lines_of(s.old).len().max(1), s)),
            Err(e) => bad.push(format!("{file}:{e}")),
        }
    }
    places.sort_by_key(|p| p.0);
    for w in places.windows(2) {
        if w[0].0 + w[0].1 > w[1].0 {
            let at = w[1].0 + 1;
            bad.push(format!("{file}:{at}:1 error E0903 two edits of one line"));
        }
    }
    if !bad.is_empty() {
        return Err(bad);
    }
    let (mut out, mut from) = (String::new(), 0);
    let mut raw = src.split_inclusive('\n');
    for (at, n, s) in &places {
        out.extend(raw.by_ref().take(at - from));
        let gone: Vec<&str> = raw.by_ref().take(*n).collect();
        let end = |l: &str| l[l.trim_end_matches(['\r', '\n']).len()..].to_string();
        let (first, close) = (end(gone[0]), end(gone[gone.len() - 1]));
        let between = if first.is_empty() { "\n" } else { &first };
        out += &lines_of(s.new).join(between);
        out += &close;
        from = at + n;
    }
    out.extend(raw);
    let mut told = vec![];
    for (at, n, s) in &places {
        let moved = match s.line {
            Some(l) if l != at + 1 => format!(" (not at {l}, where it was looked for)"),
            _ => String::new(),
        };
        told.push(match (*n, lines_of(s.new).len().max(1)) {
            (a, b) if a == b => format!("edit: {file}:{} replaced{moved}", at + 1),
            (_, b) => format!(
                "edit: {file}:{} replaced{moved} by {b} lines; later lines moved {} by {}",
                at + 1,
                if b > *n { "down" } else { "up" },
                b.abs_diff(*n)
            ),
        });
    }
    Ok((out, told))
}

/// Whether a name can be given to a type: it is one, and the new name is free.
fn renamable(texts: &BTreeMap<String, String>, old: &str, new: &str) -> Result<(), String> {
    let words = |l: &str| -> Vec<String> {
        let all = l.split_whitespace().take_while(|w| !w.starts_with('#'));
        all.map(str::to_string).collect()
    };
    let names = |name: &str| {
        let lines = texts.values().flat_map(|t| t.lines()).map(words);
        let mut typed = lines.filter(|w| w.len() > 2 && w[0] == "type" && w[2] == name);
        typed.next().is_some()
    };
    if !names(old) {
        return Err(format!("no `type … {old}` in the model"));
    }
    if names(new) {
        return Err(format!("there is a `type … {new}` already"));
    }
    let fits = |c: char| c.is_alphanumeric() || "_-.".contains(c);
    if new.is_empty() || !new.chars().all(fits) {
        return Err(format!("\"{new}\" is no name"));
    }
    // a region, a level or an axis of the same name would go with it
    let other = ["region", "level", "grid", "template", "let", "room"];
    let mut lines = texts.values().flat_map(|t| t.lines()).map(words);
    if let Some(w) = lines.find(|w| {
        w.first().is_some_and(|k| other.contains(&k.as_str())) && w[1..].iter().any(|x| x == old)
    }) {
        return Err(format!("`{}` also says {old}", w.join(" ")));
    }
    Ok(())
}

/// The types of a model with other names, in the files that say them.
fn rename(
    texts: &mut BTreeMap<String, String>,
    names: &[(String, String)],
) -> Result<Vec<String>, String> {
    let mut told = vec![];
    for (old, new) in names {
        renamable(texts, old, new)?;
        let pair = [(old.clone(), new.clone())];
        for (file, text) in texts.iter_mut() {
            let mut at = vec![];
            let mut out = String::with_capacity(text.len());
            for (i, l) in text.split_inclusive('\n').enumerate() {
                let (l, any) = swap_words(l, &pair);
                out += &l;
                if any {
                    at.push((i + 1).to_string());
                }
            }
            if !at.is_empty() {
                *text = out;
                told.push(format!("edit: {old} is {new} in {file}:{}", at.join(",")));
            }
        }
    }
    Ok(told)
}

/// How often each warning stands in a model, without its place, which an edit moves.
fn warned(model: &str) -> Option<BTreeMap<(String, String), usize>> {
    let mut m = load::model(model);
    let p = m.project.take()?;
    let g = m.geometry(&p);
    let mut all = BTreeMap::new();
    let read = std::mem::take(&mut m.diags);
    let said = read.into_iter().chain(lints(&p, &g, &m.origins));
    for d in said.filter(|d| d.severity == Severity::Warning) {
        *all.entry((d.code.to_string(), d.message)).or_insert(0) += 1;
    }
    Some(all)
}

/// Which warnings an edit made, and which stood there before it.
fn told_apart(model: &str, before: &BTreeMap<(String, String), usize>) {
    let Some(after) = warned(model) else { return };
    let (mut old, mut new) = (0, BTreeMap::new());
    for (k, n) in &after {
        let had = before.get(k).copied().unwrap_or(0).min(*n);
        old += had;
        if *n > had {
            *new.entry(k.0.as_str()).or_insert(0) += n - had;
        }
    }
    if old == 0 {
        return;
    }
    let new: Vec<String> = new.iter().map(|(c, n)| format!("{n} {c}")).collect();
    let new = match new.is_empty() {
        true => "none is new".to_string(),
        false => format!("new or said otherwise: {}", new.join(", ")),
    };
    println!("of these warnings {old} stood there before this edit; {new}");
}

/// Replaces lines and names, all or none, then runs `check` or `test --final`.
fn edit(a: &Asked) -> ExitCode {
    let mut by: BTreeMap<&str, Vec<&Swap>> = BTreeMap::new();
    for s in &a.swaps {
        by.entry(s.file).or_default().push(s);
    }
    if a.model.is_none() && !a.names.is_empty() {
        println!("bimowl edit: --rename needs the model it is in\n  hint: --check .");
        return ExitCode::from(2);
    }
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut files: Vec<String> = by.keys().map(ToString::to_string).collect();
    let same = |x: &str, y: &str| x.trim_start_matches("./") == y.trim_start_matches("./");
    if let (Some(m), false) = (a.model, a.names.is_empty()) {
        if load::refuse_ifc("edit", m) {
            return ExitCode::from(1);
        }
        for (f, _) in load::model(m).files {
            if !files.iter().any(|x| same(x, &f)) {
                files.push(f);
            }
        }
    }
    for f in files {
        if load::refuse_ifc("edit", &f) {
            return ExitCode::from(1);
        }
        match std::fs::read_to_string(&f) {
            Ok(s) => texts.insert(f, s),
            Err(e) => {
                println!("{f}:1:1 error E0115 cannot read file: {e}");
                return ExitCode::from(1);
            }
        };
    }
    let as_read = texts.clone();
    let (mut told, mut bad) = (vec![], vec![]);
    for (file, swaps) in &by {
        match replaced(file, &as_read[*file], swaps) {
            Ok((text, t)) => {
                texts.insert((*file).to_string(), text);
                told.extend(t);
            }
            Err(e) => bad.extend(e),
        }
    }
    if !bad.is_empty() {
        bad.iter().for_each(|b| println!("{b}"));
        if a.swaps.len() > 1 {
            let (n, all) = (bad.len(), a.swaps.len());
            println!("edit: nothing replaced, {n} of {all} do not fit");
        }
        return ExitCode::from(1);
    }
    match rename(&mut texts, &a.names) {
        Ok(t) => told.extend(t),
        Err(e) => {
            println!("bimowl edit: {e}\n  hint: nothing replaced");
            return ExitCode::from(1);
        }
    }
    let before = a.model.and_then(warned);
    for (file, text) in &texts {
        if as_read[file] != *text && !write_out(file, text.as_bytes()) {
            return ExitCode::from(1);
        }
    }
    told.iter().for_each(|t| println!("{t}"));
    let Some(m) = a.model else {
        return ExitCode::SUCCESS;
    };
    let code = match a.last {
        true => test(m, None, false, true),
        false => check(m, true),
    };
    if let Some(b) = before {
        told_apart(m, &b);
    }
    code
}
