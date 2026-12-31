// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `fire`: which rooms burn together, and why.

use crate::load;
use bimowl_core::model::{Fire, Kind, MINUTES, Project};
use bimowl_fire::Compartment;
use std::process::ExitCode;

const LINES: usize = 12;

/// Writes the shell as input for FDS.
pub fn hand_over(path: &str, to: &str, level: Option<&str>, cell: Option<&str>) -> ExitCode {
    let cell: f64 = match cell.map_or(Ok(200.0), str::parse) {
        Ok(c) if (20.0..=1000.0).contains(&c) => c,
        _ => {
            eprintln!("bimowl fire: cells go from 20 to 1000 mm\n  hint: --cell 200");
            return ExitCode::from(2);
        }
    };
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    if let Some(l) = level.filter(|l| p.level(l).is_none()) {
        let all: Vec<&str> = p.levels.iter().map(|l| l.name.as_str()).collect();
        eprintln!("bimowl fire: no level {l}\n  hint: {}", all.join(", "));
        return ExitCode::from(1);
    }
    let g = loaded.geometry(p);
    let name = std::path::Path::new(to).file_stem();
    let name = name.map_or("model".into(), |n| n.to_string_lossy());
    let Some((text, n)) = bimowl_fds::file(p, &g, level, cell, &name) else {
        eprintln!("bimowl fire: no wall, floor or column to write");
        return ExitCode::from(1);
    };
    if let Err(e) = std::fs::write(to, text) {
        eprintln!("bimowl fire: cannot write {to}: {e}");
        return ExitCode::from(1);
    }
    println!(
        "wrote {to}: {} boxes, {} holes, {} cells of {cell} mm; the shell only, no fire (docs/FIRE.md)",
        n.boxes, n.holes, n.cells
    );
    if level.is_none() && n.cells > 5_000_000 {
        println!("  hint: --level L00 for one storey, or larger cells: --cell 400");
    }
    ExitCode::SUCCESS
}

pub fn run(path: &str, minutes: Option<&str>, all: bool, json: bool) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let mut asked = bimowl_fire::asked(p);
    if let Some(m) = minutes {
        let Some(m) = m.parse().ok().filter(|m| MINUTES.contains(m)) else {
            let known: Vec<String> = MINUTES.iter().map(u32::to_string).collect();
            eprintln!(
                "bimowl fire: no class of {m} minutes\n  hint: {}",
                known.join(", ")
            );
            return ExitCode::from(2);
        };
        asked = Fire {
            minutes: m,
            ..asked
        };
    }
    let g = loaded.geometry(p);
    let t = bimowl_qto::takeoff(p, &g);
    let of = bimowl_fire::compartments(p, &g, &t, &asked);
    if json {
        let one = |c: &Compartment| {
            let ids = |v: &[usize]| {
                let v: Vec<String> = v
                    .iter()
                    .map(|i| format!("\"{}\"", p.elements[*i].id()))
                    .collect();
                v.join(",")
            };
            let words = |v: &[String]| {
                let v: Vec<String> = v.iter().map(|w| format!("\"{w}\"")).collect();
                v.join(",")
            };
            format!(
                "{{\"area\":{:.3},\"levels\":[{}],\"rooms\":[{}],\"why\":[{}]}}",
                c.area,
                words(&c.levels),
                ids(&c.rooms),
                words(&c.why(p))
            )
        };
        let rows: Vec<String> = of.iter().map(one).collect();
        println!(
            "{{\"asked\":\"{asked}\",\"compartments\":[{}]}}",
            rows.join(",")
        );
        return ExitCode::SUCCESS;
    }
    let door = bimowl_fire::asked_of(Kind::Door, &asked);
    let doors = match door == asked {
        true => String::new(),
        false => format!(" (doors {door})"),
    };
    let plural = if of.len() == 1 { "" } else { "s" };
    println!(
        "{}: {} compartment{plural} where borders hold {asked}{doors}",
        p.name,
        of.len()
    );
    if p.types.fire.is_empty() {
        println!("no type says how long it holds: `type wall W20 … fire EI 60 by \"its test\"`");
    }
    for line in same(p, &t, &of)
        .iter()
        .take(if all { usize::MAX } else { LINES })
    {
        println!("{line}");
    }
    let n = same(p, &t, &of).len();
    if n > LINES && !all {
        println!("… {} more lines, --all", n - LINES);
    }
    println!(
        "rooms as drawn, by what types say; no smoke, no sprinklers, nothing round pipes (docs/RULES.md)"
    );
    ExitCode::SUCCESS
}

/// A line for each compartment with what joins its rooms; those alike share one.
fn same(p: &Project, t: &bimowl_qto::Takeoff, of: &[Compartment]) -> Vec<String> {
    let mut out: Vec<(String, usize, String)> = Vec::new();
    for c in of {
        let uses = c.uses(p, t);
        let more = match uses.len() {
            0..=4 => String::new(),
            n => format!(" and {} uses more", n - 4),
        };
        let levels = match (c.levels.first(), c.levels.last()) {
            (Some(a), Some(b)) if a != b => format!("{a}..{b}"),
            (a, _) => a.cloned().unwrap_or_default(),
        };
        let n = c.rooms.len();
        let rooms = if n == 1 { "room" } else { "rooms" };
        let uses = uses[..uses.len().min(4)].join(", ");
        // alike: as large, with the same rooms
        let key = format!("{:.1} m2, {n} {rooms}: {uses}{more}", c.area);
        let why = c.why(p);
        let mut text = format!(", {levels}");
        // of a compartment of one storey with weak walls only, that is all there is to say
        for w in why {
            text += &format!("\n  {w}");
        }
        match out.iter_mut().find(|x| x.0 == key) {
            Some(x) => x.1 += 1,
            None => out.push((key, 1, text)),
        }
    }
    let line = |(key, n, text): (String, usize, String)| match n {
        1 => format!("{key}{text}"),
        n => {
            let (first, rest) = text.split_once('\n').unwrap_or((text.as_str(), ""));
            let rest = if rest.is_empty() {
                String::new()
            } else {
                format!("\n{rest}")
            };
            format!("{n} x {key}, first{}{rest}", first.trim_start_matches(','))
        }
    };
    out.into_iter().map(line).collect()
}
