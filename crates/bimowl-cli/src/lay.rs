// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `cars <model> --lay <level>`: rows of bays between the columns and walls of a level, as `parking` lines
//! on axes, and before them a ramp where no car comes to the level. The way with most bays a car gets into and nothing new for `check` to say is told, or with
//! `--write` written.

use crate::hints::{self, Lines};
use crate::{down, load};
use bimowl_cars::lay::{Line, Plan, lay};
use bimowl_core::model::{Axis, Kind, Mm, Project};
use bimowl_geom::Geometry;
use std::process::ExitCode;

/// A bay lost is worth it if `check` has so much less to say.
const WARNING: usize = 3;

pub fn near(axes: &[Axis], at: Mm) -> Option<&Axis> {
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
    match new.bare(entry, &block[1]) {
        // rows that were there left their block behind
        Some(n) => new.add(entry, n, &block[2..]),
        None => new.add(entry, new.len(entry)?, &block),
    }
    Some(new)
}

/// Columns so little too wide for one bay more between them are worth a word.
const NEARLY: Mm = 400.0;

/// What columns cost that stand a little too near for one bay more, for each way the rows run.
fn narrow(g: &Geometry, level: &str, plan: &Plan) -> Vec<String> {
    let on = format!("{level}/");
    let columns =
        (g.items.iter()).filter(|i| i.kind == Kind::Column && i.id.as_str().starts_with(&on));
    // west, east, south, north
    let boxes: Vec<[Mm; 4]> = columns
        .map(|i| {
            let all = i.solids.iter().flat_map(|s| bimowl_cars::ring(&s.profile));
            let out = [Mm::MAX, Mm::MIN, Mm::MAX, Mm::MIN];
            all.fold(out, |b, q| {
                [b[0].min(q.x), b[1].max(q.x), b[2].min(q.y), b[3].max(q.y)]
            })
        })
        .collect();
    let mut out = vec![];
    for (x, name) in [(true, "x"), (false, "y")] {
        let Some(row) = plan.rows.iter().find(|r| r.x == x) else {
            continue;
        };
        let wide = row.bay.0;
        // from, to along the row, and the middle across it
        let mut all: Vec<(Mm, Mm, Mm)> = (boxes.iter())
            .map(|b| match x {
                true => (b[0], b[1], (b[2] + b[3]) / 2.0),
                false => (b[2], b[3], (b[0] + b[1]) / 2.0),
            })
            .collect();
        all.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.total_cmp(&b.0)));
        let pairs = all.windows(2).filter(|w| (w[0].2 - w[1].2).abs() < 1.0);
        let gaps = pairs.filter_map(|w| {
            let free = w[1].0 - w[0].1;
            let (n, over) = ((free / wide).floor(), free % wide);
            (n >= 1.0 && wide - over <= NEARLY && over > 0.0).then_some((n, free))
        });
        let gaps: Vec<(f64, Mm)> = gaps.collect();
        if let Some((n, free)) = gaps.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1)) {
            out.push(format!(
                "columns leave {free:.0} along {name} at {} places, {n:.0} bays of {wide:.0}; {:.0} narrower along {name} they leave {:.0} (`section <x>x<y>`, deeper the other way)",
                gaps.len(),
                (n + 1.0) * wide - free,
                n + 1.0
            ));
        }
    }
    out
}

/// A way to put the rows, and the ramp they lie round if it is new.
struct Try {
    plan: Plan,
    base: Lines,
    down: Option<down::Down>,
}

/// The ways for each new ramp, looked for side by side.
fn with_ramps(
    path: &str,
    level: &str,
    first: &Lines,
    entry: &str,
    all: Vec<down::Down>,
) -> Vec<Try> {
    let one = |d: down::Down| -> Vec<Try> {
        let mut base = first.clone();
        let Some(n) = base.len(entry) else {
            return vec![];
        };
        base.add(entry, n, &[vec![String::new()], d.plan.clone()].concat());
        base.add(
            entry,
            n,
            &[vec![format!("override {}", d.above)], d.high.clone()].concat(),
        );
        base.add(
            entry,
            n,
            &[vec![format!("override {level}")], d.low.clone()].concat(),
        );
        let mut m = hints::model(path, &base);
        let Some(p) = m.project.take() else {
            return vec![];
        };
        let plans = lay(&p, &m.geometry(&p), level);
        // one way for each ramp is enough
        let best = plans.into_iter().next().map(|plan| Try {
            plan,
            base,
            down: Some(d),
        });
        best.into_iter().collect()
    };
    if std::thread::available_parallelism().map_or(1, usize::from) == 1 {
        return all.into_iter().flat_map(one).collect();
    }
    std::thread::scope(|s| {
        let parts: Vec<_> = all.into_iter().map(|d| s.spawn(|| one(d))).collect();
        let done = parts.into_iter().map(|p| p.join().unwrap_or_default());
        done.flatten().collect()
    })
}

/// The most bays a level without a way down may have round a new ramp, and how many of them are hard to get into.
pub fn most(first: &Lines, file: &str, level: &str) -> Option<(usize, usize)> {
    let mut m = hints::model(file, first);
    let p = m.project.take()?;
    let g = m.geometry(&p);
    let all = with_ramps(file, level, first, file, down::ways(&p, &g, level));
    let all = all.iter().map(|t| (t.plan.bays, t.plan.hard));
    all.max_by_key(|(n, hard)| 2 * n - hard)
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
    let new_ramp = !down::has_way(&p, level);
    let mut tries: Vec<Try> = if new_ramp {
        with_ramps(path, level, &first, &entry, down::ways(&p, &g, level))
    } else {
        let all = lay(&p, &g, level).into_iter();
        let old = all.map(|plan| Try {
            plan,
            base: first.clone(),
            down: None,
        });
        old.collect()
    };
    let most = |t: &Try| 2 * t.plan.bays - t.plan.hard;
    tries.sort_by_key(|t| std::cmp::Reverse(most(t)));
    // a way, its lines, what `check` has to say more, and what it is worth with that
    let mut best: Option<(&Try, Lines, usize, usize)> = None;
    for t in &tries {
        if best.as_ref().is_some_and(|b| b.3 >= most(t)) {
            break;
        }
        let tried = put(&p, &t.plan, level, &t.base, &entry)
            .and_then(|lines| Some((hints::warnings(path, &lines)?.len(), lines)));
        let Some((n, lines)) = tried else { continue };
        let new = n.saturating_sub(before.len());
        let worth = most(t).saturating_sub(2 * WARNING * new);
        if best.as_ref().is_none_or(|b| worth > b.3) {
            best = Some((t, lines, new, worth));
        }
    }
    let Some((Try { plan, down, .. }, lines, new, _)) = best else {
        println!("cars: no row of bays fits on {level} where a car gets into it");
        println!(
            "  hint: {}",
            match new_ramp {
                true =>
                    "no straight ramp fits along a side either: it needs 4200 wide and, for 3000 up at 15 %, 36 m with the room before its ends, clear of columns on both storeys; one of your own: `forms cars`",
                false =>
                    "it comes down a `ramp` or through a gate 2300 wide: `forms cars`; free between columns: 5000 for a bay and 6000 before it",
            }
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
    for t in narrow(&g, level, plan) {
        println!("cars: {t}");
    }
    // the brief beside it asks for more
    let brief = bimowl_core::resolve::join(&entry, "brief.req");
    let asked = std::fs::read_to_string(brief).ok().and_then(|t| {
        let mut n = t
            .lines()
            .filter_map(|l| l.trim().strip_prefix("require parking >= "));
        n.next()?.split_whitespace().next()?.parse::<usize>().ok()
    });
    let others = |e: &bimowl_core::model::Element| e.kind() == Kind::Parking && e.level != level;
    if let Some(n) = asked.filter(|n| *n > plan.bays && !p.elements.iter().any(others)) {
        println!(
            "cars: the brief asks for {n}: `bimowl cars --grid {n}` tells the grids that hold them"
        );
    }
    if let Some(d) = down {
        println!(
            "cars: with a ramp of its own, a drive and a gate on {}",
            d.above
        );
        if !d.beams.is_empty() {
            println!(
                "cars: taken out, for they hang over it: beams {}",
                d.beams.join(", ")
            );
        }
        if !d.rooms.is_empty() {
            println!(
                "cars: its hole and drive run into {} there: give them walls and a room of their own",
                d.rooms.join(", ")
            );
        }
    }
    if new > 0 {
        println!("cars: `check` has {new} warnings more with them");
    }
    hints::told("cars", path, &first, &lines, write, "")
}
