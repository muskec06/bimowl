// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `cars <model> --lay <level>`: rows of bays between the columns and walls of a level, as `parking` lines
//! on axes. The way with most bays a car gets into and nothing new for `check` to say is told, or with
//! `--write` written.

use crate::hints::{self, Lines};
use crate::load;
use bimowl_cars::lay::{Line, Plan, lay};
use bimowl_core::model::{Axis, Kind, Mm, Project};
use std::process::ExitCode;

/// A bay lost is worth it if `check` has so much less to say.
const WARNING: usize = 3;

fn near(axes: &[Axis], at: Mm) -> Option<&Axis> {
    let far = |a: &&Axis| (a.position - at).abs();
    axes.iter().min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// `parking along 2 from A to G aisle north offset -4000 as bays-1`, or from point to point where a row
/// does not end on axes.
fn text(p: &Project, l: &Line, name: &str) -> Option<String> {
    let (along, across) = match l.x {
        true => (&p.grid.x, &p.grid.y),
        false => (&p.grid.y, &p.grid.x),
    };
    let on = near(across, l.at)?;
    let off = (l.at - on.position).round();
    let (a, b) = (near(along, l.from)?, near(along, l.to)?);
    let (da, db) = ((l.from - a.position).round(), (l.to - b.position).round());
    let mut more = String::new();
    if l.lane != 6000.0 {
        more.push_str(&format!(" {:.0}", l.lane));
    }
    if l.bay != (2500.0, 5000.0) {
        more.push_str(&format!(" size {:.0}x{:.0}", l.bay.0, l.bay.1));
    }
    let aisle = l.aisle.name();
    Some(if da == 0.0 && db == 0.0 {
        if off != 0.0 {
            more.push_str(&format!(" offset {off:.0}"));
        }
        format!(
            "  parking along {} from {} to {} aisle {aisle}{more} as {name}",
            on.name, a.name, b.name
        )
    } else {
        let point = |e: &Axis, d: Mm| {
            let (r, (dx, dy)) = match l.x {
                true => (format!("{}/{}", e.name, on.name), (d, off)),
                false => (format!("{}/{}", on.name, e.name), (off, d)),
            };
            match dx == 0.0 && dy == 0.0 {
                true => r,
                false => format!("{r}+({dx:.0},{dy:.0})"),
            }
        };
        format!(
            "  parking from {} to {} aisle {aisle}{more} as {name}",
            point(a, da),
            point(b, db)
        )
    })
}

fn put(p: &Project, plan: &Plan, level: &str, first: &Lines, entry: &str) -> Option<Lines> {
    let taken = |n: &str| p.elements.iter().any(|e| e.level == level && e.name == n);
    let mut names = (1..).map(|k| format!("bays-{k}")).filter(|n| !taken(n));
    let mut block = vec![String::new(), format!("override {level}")];
    for l in &plan.rows {
        block.push(text(p, l, &names.next()?)?);
    }
    let mut new = first.clone();
    new.add(entry, new.len(entry)?, &block);
    Some(new)
}

pub fn run(path: &str, level: &str, write: bool) -> ExitCode {
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    if p.level(level).is_none() {
        let all: Vec<&str> = p.levels.iter().map(|l| l.name.as_str()).collect();
        eprintln!(
            "bimowl cars: no level \"{level}\"\n  hint: {}",
            all.join(", ")
        );
        return ExitCode::from(2);
    }
    let g = m.geometry(&p);
    let here = |k: Kind| p.elements.iter().any(|e| e.level == level && e.kind() == k);
    if !here(Kind::Slab) {
        println!("cars: {level} has no slab to park on");
        return ExitCode::from(1);
    }
    let first = Lines::read(&m);
    let entry = load::entry(path);
    let Some(before) = hints::warnings(path, &first) else {
        return m.fail();
    };
    let plans = lay(&p, &g, level);
    // the plan, its lines, what `check` has to say more, and what it is worth with that
    let mut best: Option<(&Plan, Lines, usize, usize)> = None;
    for plan in &plans {
        let most = 2 * plan.bays - plan.hard;
        if best.as_ref().is_some_and(|b| b.3 >= most) {
            break;
        }
        let tried = put(&p, plan, level, &first, &entry)
            .and_then(|lines| Some((hints::warnings(path, &lines)?.len(), lines)));
        let Some((n, lines)) = tried else { continue };
        let new = n.saturating_sub(before.len());
        let worth = most.saturating_sub(2 * WARNING * new);
        if best.as_ref().is_none_or(|b| worth > b.3) {
            best = Some((plan, lines, new, worth));
        }
    }
    let Some((plan, lines, new, _)) = best else {
        println!(
            "cars: no row of bays fits on {level} where a car gets into it\n  hint: it comes down a `ramp` or through a gate 2300 wide: `forms cars`; free between columns: 5000 for a bay and 6000 before it"
        );
        return ExitCode::from(1);
    };
    let lanes = plan.rows.iter().map(|r| r.lane).fold(Mm::MAX, Mm::min);
    println!(
        "cars: {} bays in {} rows on {level}, a car gets into each, lanes {lanes:.0} or wider",
        plan.bays,
        plan.rows.len()
    );
    if plan.hard > 0 {
        println!(
            "cars: into {} of them only backing up on the way there",
            plan.hard
        );
    }
    if new > 0 {
        println!("cars: `check` has {new} warnings more with them");
    }
    hints::told("cars", path, &first, &lines, write, "")
}
