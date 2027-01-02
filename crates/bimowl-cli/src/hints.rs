// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `check <model> --mend`: the hints that are an exact change, put in. Each is tried on the model in memory
//! and kept only if warnings go and none comes; then they are told, or with `--write` written.

use crate::edit::{Place, replace_all};
use crate::{lints, load, mend};
use bimowl_core::diag::{Diagnostic, Severity};
use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

/// The files of a model as lines; a line stays at its place whatever becomes of it, be it several lines.
#[derive(Clone, Default)]
pub struct Lines(BTreeMap<String, Vec<String>>);

impl Lines {
    /// Those of a model as its files read.
    pub fn read(m: &load::Model) -> Lines {
        let mut all = Lines::default();
        for (f, _) in &m.files {
            // a file that is not of lines of text is none to change
            if let Ok(t) = std::fs::read_to_string(f) {
                all.0
                    .insert(f.clone(), t.lines().map(str::to_string).collect());
            }
        }
        all
    }

    /// One file that is nowhere yet.
    pub fn of(file: &str, text: &str) -> Lines {
        Lines([(file.to_string(), text.lines().map(str::to_string).collect())].into())
    }

    pub fn len(&self, file: &str) -> Option<usize> {
        self.0.get(file).map(Vec::len)
    }

    /// Lines after one, counted from 1.
    pub fn add(&mut self, file: &str, line: usize, more: &[String]) {
        if let Some(l) = self.0.get_mut(file).and_then(|f| f.get_mut(line - 1)) {
            more.iter().for_each(|m| *l = format!("{l}\n{m}"));
        }
    }

    /// A line that opens a block with nothing in it, counted from 1.
    pub fn bare(&self, file: &str, head: &str) -> Option<usize> {
        let all = self.0.get(file)?;
        let said = |l: &String| !l.trim().is_empty() && !l.trim().starts_with('#');
        let nothing = |i: usize| {
            let next = all[i + 1..].iter().find(|l| said(l));
            next.is_none_or(|l| !l.starts_with(' '))
        };
        let i = (0..all.len()).find(|i| all[*i].trim_end() == head && nothing(*i))?;
        Some(i + 1)
    }

    /// Another text for the first line that is meant; whether there is one and it took it.
    pub fn swap(
        &mut self,
        meant: impl Fn(&str) -> bool,
        new: impl Fn(&str) -> Option<String>,
    ) -> bool {
        let all = self.0.values_mut().flatten();
        for l in all {
            let mut parts: Vec<String> = l.split('\n').map(str::to_string).collect();
            if let Some(p) = parts.iter_mut().find(|p| meant(p)) {
                let Some(n) = new(p) else { return false };
                let other = *p != n;
                *p = n;
                *l = parts.join("\n");
                return other;
            }
        }
        false
    }

    pub fn texts(&self) -> BTreeMap<String, String> {
        let of = |v: &Vec<String>| v.join("\n") + "\n";
        self.0.iter().map(|(f, v)| (f.clone(), of(v))).collect()
    }

    /// The line of the text as it is now: which of the first lines it came from, and which part of it.
    fn place(&self, file: &str, line: usize) -> Option<(usize, usize)> {
        let mut n = line.checked_sub(1)?;
        for (i, l) in self.0.get(file)?.iter().enumerate() {
            let parts = l.split('\n').count();
            if n < parts {
                return Some((i, n));
            }
            n -= parts;
        }
        None
    }

    /// The line, counted from 1, a line of the text as it is now came from or was put after.
    pub fn first_line(&self, file: &str, line: usize) -> Option<usize> {
        self.place(file, line).map(|at| at.0 + 1)
    }

    fn part(&self, file: &str, (i, k): (usize, usize)) -> Option<&str> {
        self.0.get(file)?.get(i)?.split('\n').nth(k)
    }

    fn put(&mut self, file: &str, (i, k): (usize, usize), new: &str) {
        let Some(l) = self.0.get_mut(file).and_then(|f| f.get_mut(i)) else {
            return;
        };
        let mut parts: Vec<&str> = l.split('\n').collect();
        parts[k] = new;
        *l = parts.join("\n");
    }
}

/// A model as its files would read.
pub fn model(path: &str, lines: &Lines) -> load::Model {
    load::overlaid(path, &lines.texts())
}

/// The warnings of a model as its files read now; `None` if it has errors.
pub fn warnings(path: &str, lines: &Lines) -> Option<Vec<Diagnostic>> {
    let mut m = load::overlaid(path, &lines.texts());
    let p = m.project.take()?;
    let g = m.geometry(&p);
    let read = std::mem::take(&mut m.diags);
    let all = read.into_iter().chain(lints(&p, &g, &m.origins));
    Some(all.filter(|d| d.severity == Severity::Warning).collect())
}

/// The same for several ways to change a model, as many at once as there are processors.
pub fn all_warnings(path: &str, ways: &[Lines]) -> Vec<Option<Vec<Diagnostic>>> {
    let n = std::thread::available_parallelism().map_or(1, usize::from);
    if n == 1 {
        // in a web page there are no threads at all
        return ways.iter().map(|l| warnings(path, l)).collect();
    }
    let size = ways.len().div_ceil(n).max(1);
    std::thread::scope(|s| {
        let parts: Vec<_> = ways
            .chunks(size)
            .map(|c| s.spawn(move || c.iter().map(|l| warnings(path, l)).collect::<Vec<_>>()))
            .collect();
        // in the order of the ways, whoever is done first
        let done = parts.into_iter().zip(ways.chunks(size));
        done.flat_map(|(p, c)| p.join().unwrap_or_else(|_| vec![None; c.len()]))
            .collect()
    })
}

/// The first error of a model as its files would read.
pub fn error(path: &str, lines: &Lines) -> Option<String> {
    let all = load::overlaid(path, &lines.texts()).diags;
    let first = all.into_iter().find(|d| d.severity == Severity::Error)?;
    let line = lines.place(&first.file, first.line as usize);
    let line = line
        .and_then(|at| lines.part(&first.file, at))
        .unwrap_or("");
    Some(format!("{}: `{}`", first.message, line.trim()))
}

/// Whether warnings went and none of any code came.
fn better(before: &[Diagnostic], after: &[Diagnostic]) -> bool {
    let count = |v: &[Diagnostic]| {
        let mut n: BTreeMap<String, usize> = BTreeMap::new();
        v.iter()
            .for_each(|d| *n.entry(d.code.to_string()).or_insert(0) += 1);
        n
    };
    let (b, a) = (count(before), count(after));
    after.len() < before.len() && a.iter().all(|(c, n)| b.get(c).is_some_and(|m| n <= m))
}

/// What stands between backticks.
fn quoted(hint: &str) -> Vec<&str> {
    hint.split('`').skip(1).step_by(2).collect()
}

/// A statement with a clause of a word and a value: in place of the one it has, or after all others.
fn with_clause(line: &str, clause: &str) -> Option<String> {
    let (word, value) = clause.split_once(' ')?;
    let (body, note) = match line.find(" #") {
        Some(i) => line.split_at(i),
        None => (line, ""),
    };
    let key = format!(" {word} ");
    let new = match body.find(&key) {
        Some(i) => {
            let from = i + key.len();
            let end = body[from..].find(' ').map_or(body.len(), |e| from + e);
            format!("{}{value}{}", &body[..from], &body[end..])
        }
        None => format!(
            "{} {clause}{}",
            body.trim_end(),
            &body[body.trim_end().len()..]
        ),
    };
    Some(new + note)
}

/// What a hint may mean for its line; more than one where it names a side of the compass.
fn meant(line: &str, hint: &str) -> Vec<String> {
    let door = line.trim_start().starts_with("door ");
    if let Some(words) = hint.strip_prefix("the door is free ") {
        if !door {
            return vec![];
        }
        if words.starts_with("with ") {
            let mut all = quoted(words).into_iter();
            return all
                .try_fold(line.to_string(), |l, c| with_clause(&l, c))
                .into_iter()
                .collect();
        }
        // so many millimetres further: along the wall or against it, which the checks tell
        let by = words.split(' ').next().and_then(|n| n.parse::<f64>().ok());
        let at = line
            .split_once(" at ")
            .and_then(|x| x.1.split(' ').next()?.parse::<f64>().ok());
        let (Some(by), Some(at)) = (by, at) else {
            return vec![];
        };
        let to = [at + by, at - by].into_iter().filter(|n| *n >= 0.0);
        return to
            .filter_map(|n| with_clause(line, &format!("at {n}")))
            .collect();
    }
    // one clause with a number the line has already, and no choice beside it
    let all = quoted(hint);
    let [clause] = all[..] else { return vec![] };
    let number = clause
        .split_once(' ')
        .filter(|c| c.1.parse::<f64>().is_ok());
    match number {
        Some((word, _)) if !hint.contains(" or ") && line.contains(&format!(" {word} ")) => {
            with_clause(line, clause).into_iter().collect()
        }
        _ => vec![],
    }
}

pub fn run(path: &str, write: bool) -> ExitCode {
    let m = load::model(path);
    if m.project.is_none() {
        return m.fail();
    }
    let mut lines = Lines::read(&m);
    let first = lines.clone();
    let Some(begun) = warnings(path, &lines) else {
        return m.fail();
    };
    let mut now = begun.clone();
    let mut said = vec![];
    // the stairs first: their doors and guards go with them
    if let Some(p) = &m.project {
        for (what, places) in mend::proposed(p, &bimowl_geom::build(p), &m, &now) {
            let mut new = lines.clone();
            for q in &places {
                new.put(&q.file, (q.line - 1, 0), &q.new);
            }
            match warnings(path, &new) {
                Some(w) if !places.is_empty() && better(&now, &w) => {
                    (lines, now) = (new, w);
                    said.push(what);
                }
                _ => {}
            }
        }
    }
    let (lines, now) = helped(path, lines, now, &[]);
    let (n, left) = (begun.len(), now.len());
    if lines.0 == first.0 {
        match n {
            0 => println!("check: no warnings, nothing to mend"),
            _ => println!(
                "check: {n} of {n} warnings left, no hint is an exact change that helps; `check` tells them"
            ),
        }
        return ExitCode::SUCCESS;
    }
    said.iter().for_each(|t| println!("{t}"));
    let what = format!("{} of {n} warnings go, ", n - left);
    told("check", path, &first, &lines, write, &what)
}

/// The model after all hints that help, and the warnings left. Those said before in the same words are
/// not touched.
pub fn helped(
    path: &str,
    mut lines: Lines,
    mut now: Vec<Diagnostic>,
    before: &[Diagnostic],
) -> (Lines, Vec<Diagnostic>) {
    let said: BTreeSet<&str> = before.iter().map(|d| d.message.as_str()).collect();
    let mut tried = BTreeSet::new();
    while let Some((new, w)) = next(path, &lines, &now, (&said, &mut tried)) {
        (lines, now) = (new, w);
    }
    (lines, now)
}

/// Writes what changed between the two, or tells it.
pub fn told(
    command: &str,
    path: &str,
    first: &Lines,
    lines: &Lines,
    write: bool,
    what: &str,
) -> ExitCode {
    let mut places = vec![];
    for (file, was) in &first.0 {
        for (i, (old, new)) in was.iter().zip(&lines.0[file]).enumerate() {
            if old != new {
                let (file, old, new) = (file.clone(), old.clone(), new.clone());
                places.push(Place {
                    file,
                    line: i + 1,
                    old,
                    new,
                });
            }
        }
    }
    if write {
        return replace_all(&places, path);
    }
    for q in &places {
        println!("{}:{}: {}", q.file, q.line, q.old);
        q.new.lines().for_each(|l| println!("  -> {l}"));
    }
    println!(
        "{command}: {what}lines to change: {}, not written; --write puts them in",
        places.len()
    );
    ExitCode::SUCCESS
}

/// The next change that helps, and the warnings after it.
fn next(
    path: &str,
    lines: &Lines,
    now: &[Diagnostic],
    (said, tried): (&BTreeSet<&str>, &mut BTreeSet<String>),
) -> Option<(Lines, Vec<Diagnostic>)> {
    for d in now.iter().filter(|d| !said.contains(d.message.as_str())) {
        let Some(hint) = &d.hint else { continue };
        let Some(at) = lines.place(&d.file, d.line as usize) else {
            continue;
        };
        let Some(line) = lines.part(&d.file, at) else {
            continue;
        };
        for new in meant(line, hint) {
            if new == line || !tried.insert(format!("{}:{}:{new}", d.file, at.0)) {
                continue;
            }
            let mut to = lines.clone();
            to.put(&d.file, at, &new);
            if let Some(w) = warnings(path, &to).filter(|w| better(now, w)) {
                return Some((to, w));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hint_becomes_a_clause() {
        let free = |line: &str, hint: &str| meant(line, hint).join(" | ");
        let line = "  door D90 on D between 2 and 3 at 200 as d   # out";
        assert_eq!(
            free(line, "the door is free with `into flat.5` and `hinge west`"),
            "  door D90 on D between 2 and 3 at 200 as d into flat.5 hinge west   # out"
        );
        assert_eq!(
            free(line, "the door is free 300 mm further north"),
            "  door D90 on D between 2 and 3 at 500 as d   # out"
        );
        assert_eq!(
            free("  tree oak gap 500", "trees with `gap 900` stand behind it"),
            "  tree oak gap 900"
        );
        assert_eq!(
            free("  tree oak gap 500", "`gap 900` or a smaller `height`"),
            ""
        );
        assert_eq!(
            free("  furnish bath: wc", "the door is free with `into hall`"),
            ""
        );
    }
}
