// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `structure <model> --mend`: slabs, beams, columns and walls that are slim by the rules of thumb get the
//! size their hardest-worked member asks for, all types together, again until none is left: what is thicker
//! weighs more on what is below it. Pre-sizing only, no design (D-009).

use crate::hints::{self, Lines};
use crate::load;
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{Kind, Project, Section};
use bimowl_geom::Geometry;
use bimowl_structure::{self as presize, Checked};
use std::collections::BTreeMap;
use std::process::ExitCode;

/// It settles in three or four; more often a slab and its columns drive each other up.
const ROUNDS: usize = 12;
/// A warning more is as bad as so many bays lost.
const LOST: usize = 3;
/// So many shapes of a column are held against all checks.
const CHECKED: usize = 4;
/// A column longer than this many times its other side is a wall.
const LONG: f64 = 4.0;

/// A line of a type with another size: `section 400x700`, `depth 800`, `thickness 260`, `concrete 220`.
fn sized(line: &str, clause: &str) -> Option<String> {
    let (word, size) = clause.split_once(' ')?;
    let (code, note) = line.split_at(line.find('#').unwrap_or(line.len()));
    let (word, depth_only) = match word {
        "depth" => ("section", true),
        w => (w, false),
    };
    let from = code.find(&format!(" {word} "))? + word.len() + 2;
    let old = code[from..].split([' ', ',']).next()?;
    let size = match depth_only {
        true => format!("{}x{size}", old.split_once('x')?.0),
        false => size.to_string(),
    };
    Some(format!(
        "{}{size}{}{note}",
        &code[..from],
        &code[from + old.len()..]
    ))
}

struct State {
    p: Project,
    g: Geometry,
    all: Vec<Checked>,
}

fn state(path: &str, lines: &Lines) -> Option<State> {
    let mut m = hints::model(path, lines);
    let p = m.project.take()?;
    let g = m.geometry(&p);
    let way = bimowl_structure::path(&p, &g);
    let down = bimowl_structure::take_down_on(&p, &g, &way);
    let all = presize::check(&p, &g, &way, &down);
    Some(State { p, g, all })
}

/// Cubic metres of what carries, by material.
fn volume(s: &State) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    for i in &s.g.items {
        if matches!(
            i.kind,
            Kind::Slab | Kind::Beam | Kind::Column | Kind::Wall | Kind::Footing
        ) {
            let v: f64 = i.solids.iter().map(bimowl_geom::Prism::volume).sum();
            *out.entry(i.material.clone()).or_insert(0.0) += v / 1e9;
        }
    }
    out
}

fn put(lines: &mut Lines, kind: Kind, name: &str, clause: &str) -> bool {
    let begins = format!("type {kind} {name} ");
    lines.swap(
        |l| {
            l.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .starts_with(&begins)
        },
        |l| sized(l, clause),
    )
}

/// The same section area, or a little more, as a column deeper one way or the other.
fn shapes(s: Section) -> Vec<String> {
    let Section::Rect { width: w, depth: d } = s else {
        return vec![];
    };
    let up = |v: f64| (v / 50.0 - 1e-6).ceil() * 50.0;
    let mut out = vec![];
    for k in [1.25, 1.5, 2.0, 2.5, 3.0] {
        let short = ((w * d / k).sqrt() / 50.0).round() * 50.0;
        let long = up(w * d / short.max(50.0));
        if short >= 300.0 && long <= LONG * short {
            out.push(format!("section {short:.0}x{long:.0}"));
            out.push(format!("section {long:.0}x{short:.0}"));
        }
    }
    out.dedup();
    out
}

fn bays(g: &Geometry) -> usize {
    let rows = g.items.iter().filter(|i| i.kind == Kind::Parking);
    rows.map(|r| r.solids.len()).sum()
}

/// The warnings there are not because something is slim.
fn others(w: &[Diagnostic]) -> usize {
    w.iter()
        .filter(|d| !["W0518", "W0519"].contains(&d.code))
        .count()
}

/// Levels from which up a column type could be much smaller than it is.
fn thinner(s: &State) -> Vec<String> {
    let mut need: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for c in s.all.iter().filter(|c| c.measure == "stress") {
        let (kind, name) = presize::type_name(&s.p, c.element);
        let level =
            s.p.levels
                .iter()
                .position(|l| l.name == s.p.elements[c.element].level);
        if let (Kind::Column, Some(l)) = (kind, level) {
            let all = need
                .entry(name)
                .or_insert_with(|| vec![0.0; s.p.levels.len()]);
            all[l] = f64::max(all[l], c.value / c.max);
        }
    }
    let mut out = vec![];
    for (name, by) in need {
        let used: Vec<usize> = (0..by.len()).filter(|l| by[*l] > 0.0).collect();
        // all levels from here up need less than half of it
        let from = used.iter().rposition(|l| by[*l] > 0.5).map_or(0, |k| k + 1);
        if used.len() - from < 2 || from == 0 {
            continue;
        }
        let most = used[from..].iter().map(|l| by[*l]).fold(0.0, f64::max);
        let level = &s.p.levels[used[from]].name;
        out.push(format!(
            "{name} from {level} up: {:.0} % of its section would do, a type of its own there",
            (most * 100.0).ceil()
        ));
    }
    out
}

pub fn run(path: &str, write: bool) -> ExitCode {
    let m = load::model(path);
    if m.project.is_none() {
        return m.fail();
    }
    let first = Lines::read(&m);
    let (Some(start), Some(before)) = (state(path, &first), hints::warnings(path, &first)) else {
        return m.fail();
    };
    let mut lines = first.clone();
    let mut now = None;
    let mut left = vec![];
    for _ in 0..ROUNDS {
        let s = now.as_ref().unwrap_or(&start);
        left = presize::wanted(&s.p, &s.all);
        let mut new = lines.clone();
        let mut any = false;
        for (kind, name, clause) in &left {
            any |= put(&mut new, *kind, name, clause);
        }
        if !any {
            break;
        }
        let Some(s) = state(path, &new) else { break };
        (lines, now) = (new, Some(s));
    }
    let Some(mut end) = now else {
        match left.first() {
            None => println!("structure: nothing is slim by its `rule` lines"),
            Some((k, n, c)) => println!(
                "structure: no line `type {k} {n}` takes a {c}: by hand, `bimowl structure`"
            ),
        }
        return ExitCode::SUCCESS;
    };
    // a thicker column may stand in a bay, a door or a lane: as thick the other way it may not
    let Some(w) = hints::warnings(path, &lines) else {
        return m.fail();
    };
    let parked = bays(&start.g);
    let harm = |w: &[Diagnostic], g: &Geometry| {
        LOST * others(w).saturating_sub(others(&before)) + parked.saturating_sub(bays(g))
    };
    let mut now = (harm(&w, &end.g), w.len());
    let mut others_now = others(&w);
    let columns: Vec<(String, Section)> = (end.p.types.column.iter())
        .filter(|(n, t)| {
            let old = start.p.types.column.get(*n);
            old.is_some_and(|o| o.section != t.section)
        })
        .map(|(n, t)| (n.clone(), t.section))
        .collect();
    for (name, section) in columns {
        if now.0 == 0 {
            break;
        }
        // the bays are quick to count: only the ways that leave most of them are checked
        let mut ways: Vec<(usize, Lines, Geometry)> = vec![];
        for s in shapes(section) {
            let mut new = lines.clone();
            if put(&mut new, Kind::Column, &name, &s) {
                let mut m = hints::model(path, &new);
                let Some(p) = m.project.take() else { continue };
                let g = m.geometry(&p);
                ways.push((bays(&g), new, g));
            }
        }
        ways.sort_by_key(|w| std::cmp::Reverse(w.0));
        ways.truncate(CHECKED);
        let texts: Vec<Lines> = ways.iter().map(|w| w.1.clone()).collect();
        let all = hints::all_warnings(path, &texts);
        let tried = ways.into_iter().zip(all).filter_map(|((_, l, g), v)| {
            let v = v?;
            Some(((harm(&v, &g), v.len()), others(&v), l))
        });
        if let Some((n, o, l)) = tried.min_by_key(|t| t.0).filter(|t| t.0 < now) {
            (now, others_now, lines) = (n, o, l);
        }
    }
    if let Some(s) = state(path, &lines) {
        end = s;
    }
    let (was, is) = (volume(&start), volume(&end));
    let told: Vec<String> = is
        .iter()
        .filter_map(|(k, v)| Some((k, was.get(k)?, v)))
        .filter(|(_, a, b)| (*a - *b).abs() > 0.05)
        .map(|(k, a, b)| format!("{k} {a:.1} -> {b:.1} m3 ({:+.0} %)", (b / a - 1.0) * 100.0))
        .collect();
    println!(
        "structure: {}",
        match told.is_empty() {
            true => "the same volume".to_string(),
            false => told.join(", "),
        }
    );
    let slim = presize::wanted(&end.p, &end.all);
    for (k, n, c) in &slim {
        println!("structure: {k} {n} still asks for {c}");
    }
    for t in thinner(&end) {
        println!("structure: {t}");
    }
    if bays(&end.g) < parked {
        println!(
            "structure: {} bays of {parked} are lost to larger columns: `cars --lay` on a level without rows lays them anew",
            parked - bays(&end.g)
        );
    }
    if others_now > others(&before) {
        println!(
            "structure: `check` has {} warnings more that are not of sizes: a larger member stands in the way of something",
            others_now - others(&before)
        );
    }
    println!("structure: rules of thumb, not a structural check");
    hints::told("structure", path, &first, &lines, write, "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_type_takes_another_size() {
        let s = |l: &str, c: &str| sized(l, c).unwrap_or_default();
        assert_eq!(
            s(
                "type beam B70 section 400x700 material concrete",
                "depth 850"
            ),
            "type beam B70 section 400x850 material concrete"
        );
        assert_eq!(
            s(
                "type column C50 section 500x500 material concrete   # thin",
                "section 600x600"
            ),
            "type column C50 section 600x600 material concrete   # thin"
        );
        assert_eq!(
            s(
                "type slab FL layers tile 10, screed 50, concrete 220",
                "concrete 260"
            ),
            "type slab FL layers tile 10, screed 50, concrete 260"
        );
        assert_eq!(
            s(
                "type slab S20 thickness 200 material concrete",
                "thickness 240"
            ),
            "type slab S20 thickness 240 material concrete"
        );
        assert!(sized("type beam IPE profile IPE300", "depth 400").is_none());
    }
}
