// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl furnish <model> <room> --pipes`: of all layouts of a wet room that pass the checks the one
//! whose waste pipes hang the least under the slab, and whether that is enough for the rooms below.

use bimowl_ceilings::Over;
use bimowl_core::model::{Element, ElementData, Mm, PieceType, Project};
use bimowl_geom::Geometry;
use bimowl_layout::Layout;
use std::process::ExitCode;

/// So many layouts are looked at with their pipes, evenly from all that were found.
const LOOKED_AT: usize = 48;

/// What a layout comes to; the smaller the better, the first counting most.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Worth {
    /// Pieces no pipe leads to.
    lost: usize,
    /// Rooms that no ceiling the rules allow would hide it in, nor a strip along a wall.
    low: usize,
    /// The deepest drop a room needs that may not lose so much, and all drops together.
    deepest: Mm,
    all: Mm,
}

/// `rooms`: one room, on every level that has it as the same line makes it.
pub fn run(p: &Project, g: &Geometry, rooms: &[usize], with: &[&str]) -> ExitCode {
    let Some(room) = rooms.first().copied() else {
        return ExitCode::from(1);
    };
    let e = &p.elements[room];
    let own: Vec<(usize, &Element)> = p
        .pieces_in(room)
        .map(|i| (i, &p.elements[i]))
        .filter(|x| !heats(p, x.1))
        .collect();
    // what stands there goes with it, a shower in place of a bath too
    let mut besides: Vec<&str> = with.to_vec();
    for (_, x) in &own {
        let t = x.type_name().unwrap_or_default();
        let set = ["bath", "toilet", "basin"].contains(&t);
        if !set && !besides.contains(&t) && PieceType::built_in(t).is_some_and(|t| !t.flat()) {
            besides.push(t);
        }
    }
    let mut all = bimowl_layout::layouts(p, g, room, &besides);
    let (found, most) = (all.len(), LOOKED_AT);
    if found > most {
        let mut k = 0;
        all.retain(|_| {
            k += 1;
            (k * most) / found != ((k - 1) * most) / found
        });
    }
    let mut best: Option<(Worth, Vec<String>, Layout)> = None;
    let mut worst: Mm = 0.0;
    for l in all {
        let q = put(p, rooms, &l);
        let (w, over) = worth(&q, &bimowl_geom::build(&q));
        worst = worst.max(w.deepest);
        if best.as_ref().is_none_or(|b| w < b.0) {
            best = Some((w, told(&q, &over), l));
        }
    }
    let Some((w, bad, l)) = best else {
        let hint = match besides.contains(&"shower") {
            true => "",
            false => "\n  hint: --with shower takes less room than a bath",
        };
        println!(
            "{}: no layout found with a place for everything{hint}",
            e.id()
        );
        return ExitCode::from(1);
    };
    let (now, _) = worth(p, g);
    println!(
        "{}: {found} layouts pass the checks; waste comes to {:.0} mm under a slab with the best, {worst:.0} with the worst",
        e.id(),
        w.deepest
    );
    for t in l.text(&e.name) {
        println!("{t}");
    }
    for t in l.declarations() {
        println!("{t}");
    }
    if !own.is_empty() {
        println!(
            "  in place of what stands there, which comes to {:.0} mm{}",
            now.deepest,
            if w < now { "" } else { ": it is no better" }
        );
    }
    if w.lost > 0 {
        println!("  {} pieces have no way to a shaft", w.lost);
    }
    match bad.is_empty() {
        true => println!("  a ceiling hides it in every room, `check` says which"),
        false => println!(
            "  no layout is enough: {}\n  hint: a shaft of its own in or beside {} (`shaft <name> within … for drain`), then ask again",
            bad.join("; "),
            e.name
        ),
    }
    ExitCode::SUCCESS
}

/// Rooms that no ceiling hides it in.
fn told(p: &Project, over: &[Over]) -> Vec<String> {
    let of = |o: &Over| {
        let may = o.may.unwrap_or(0.0);
        let id = p.elements[o.room].id();
        format!(
            "{id} needs {:.0} mm and may lose {may:.0}{}",
            o.needs,
            bimowl_pipes::enough(may)
        )
    };
    over.iter().filter(|o| hopeless(o)).map(of).collect()
}

fn heats(p: &Project, e: &Element) -> bool {
    let t = e.type_name().unwrap_or_default();
    p.types.piece(t).is_some_and(|t| t.heater())
}

fn hopeless(o: &Over) -> bool {
    o.low() && o.strip.is_none()
}

fn worth(p: &Project, g: &Geometry) -> (Worth, Vec<Over>) {
    let nets = bimowl_pipes::water(p, g);
    let over = bimowl_ceilings::over(p, g);
    let waste = nets
        .iter()
        .filter(|n| n.medium == bimowl_pipes::Medium::Waste);
    let deepest = waste.clone().flat_map(|n| {
        let on = n.levels.iter();
        on.filter_map(|l| bimowl_pipes::least(p, n, l))
    });
    let w = Worth {
        lost: waste.clone().map(|n| n.lost.len()).sum(),
        low: over.iter().filter(|o| hopeless(o)).count(),
        deepest: deepest.fold(0.0, Mm::max),
        all: over.iter().map(|o| o.needs).sum(),
    };
    (w, over)
}

/// The model with this layout in place of what stands in these rooms.
fn put(p: &Project, rooms: &[usize], l: &Layout) -> Project {
    let mut q = p.clone();
    let old: Vec<usize> = rooms.iter().flat_map(|r| p.pieces_in(*r)).collect();
    let mut i = 0;
    q.elements.retain(|x| {
        i += 1;
        !old.contains(&(i - 1)) || heats(p, x)
    });
    for (n, t) in &l.types {
        q.types.pieces.insert(n.clone(), *t);
    }
    for r in rooms {
        let e = &p.elements[*r];
        for (name, x) in l.lines.iter().flatten().flat_map(|x| x.pieces(&e.name)) {
            q.elements.push(Element {
                level: e.level.clone(),
                name,
                data: ElementData::Piece(x),
                arcs: Vec::new(),
            });
        }
    }
    q
}
