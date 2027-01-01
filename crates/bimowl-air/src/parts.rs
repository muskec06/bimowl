// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The ducts of extract as parts one can order: one size on a level to one shaft, each with its lines.
//! 3D, IFC, takeoff and cost have the same parts, so their metres are the same.

use crate::{Floor, Leg, Sort, Ways, passed, ways};
use bimowl_core::model::{ElementId, Kind, Mm, Project};
use bimowl_geom::Geometry;
use bimowl_geom::layers::Slabs;
use bimowl_pipes::{Line, OUT};
use std::collections::BTreeMap;

/// Between the slab and a duct (mm).
const UNDER: Mm = 25.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub id: ElementId,
    pub level: String,
    /// As a place in `Project::shafts`.
    pub shaft: usize,
    pub sort: Sort,
    /// `extract-160`, `supply-160` or `return-160`
    pub type_name: String,
    /// Outside, in mm.
    pub diameter: Mm,
    /// Straight pieces, heights over the level.
    pub lines: Vec<Line>,
    pub length: Mm,
    /// The most that goes through any of them (m³ an hour).
    pub flow: f64,
    /// Goes up in the shaft.
    pub up: bool,
}

/// Every duct found, by shaft and level, the thin ones first, then what goes up. What needs more than the
/// largest size has that one: W0599 says so.
pub fn parts(p: &Project, g: &Geometry) -> Vec<Part> {
    parts_of(p, g, &ways(p, g))
}

/// The same of ways one has already.
pub fn parts_of(p: &Project, g: &Geometry, w: &Ways) -> Vec<Part> {
    let largest = crate::ROUND[crate::ROUND.len() - 1];
    let size = |flow: f64| w.size(flow).unwrap_or(largest);
    let new = |level: &str, (shaft, sort): (usize, Sort), d: Mm, up: bool| {
        let word = if up { "up-" } else { "" };
        let of = sort.word();
        let name = format!("{}.{word}{of}-{d}", p.shafts[shaft].name);
        Part {
            id: ElementId::new(level, Kind::Duct, &name),
            level: level.to_string(),
            shaft,
            sort,
            type_name: format!("{of}-{d}"),
            diameter: d,
            lines: Vec::new(),
            length: 0.0,
            flow: 0.0,
            up,
        }
    };
    let slabs = Slabs::new(p, &g.items);
    let mut out = Vec::new();
    // where the ducts of a level come into the shaft, over the level
    let mut meets: BTreeMap<(usize, Sort, &str), Mm> = BTreeMap::new();
    for f in &w.floors {
        let most = f.legs.iter().map(|l| size(l.flow)).fold(0.0, Mm::max);
        let rooms = passed(p, g, w, f);
        let clear = rooms
            .iter()
            .map(|x| slabs.headroom(&f.level, &g.items[x.room]));
        let clear = clear.reduce(Mm::min).unwrap_or(2800.0);
        let z = clear - UNDER - most / 2.0 - under(w, f, &size);
        meets.insert((f.shaft, f.sort, &f.level), z);
        let mut all: BTreeMap<u64, Part> = BTreeMap::new();
        for l in &f.legs {
            let d = size(l.flow);
            let part = all.entry(d as u64);
            let part = part.or_insert_with(|| new(&f.level, (f.shaft, f.sort), d, false));
            part.lines.push([(l.a, z), (l.b, z)]);
            part.length += Leg::length(l);
            part.flow = part.flow.max(l.flow);
        }
        out.extend(all.into_values());
    }
    for s in &w.stacks {
        let at = s.at;
        for (i, (level, high, flow)) in s.up.iter().enumerate() {
            let own = |l: &str| meets.get(&(s.shaft, s.sort, l)).copied();
            // the lowest piece begins where the first ducts come in
            let low = if i == 0 {
                own(level).unwrap_or(0.0)
            } else {
                0.0
            };
            let mut part = new(level, (s.shaft, s.sort), size(*flow), true);
            part.lines.push([(at, low), (at, high.max(low + OUT))]);
            part.length = high.max(low + OUT) - low;
            part.flow = *flow;
            out.push(part);
        }
    }
    out
}

/// How much lower ducts hang where they meet others on their level: supply goes under extract, what goes back under both.
fn under(w: &Ways, f: &Floor, size: &impl Fn(f64) -> Mm) -> Mm {
    let meet = |a: &Leg, b: &Leg| {
        let room = (size(a.flow) + size(b.flow)) / 2.0;
        let apart = |a: (Mm, Mm), b: (Mm, Mm)| {
            a.0.min(a.1) - b.0.max(b.1) >= room || b.0.min(b.1) - a.0.max(a.1) >= room
        };
        !apart((a.a.x, a.b.x), (b.a.x, b.b.x)) && !apart((a.a.y, a.b.y), (b.a.y, b.b.y))
    };
    let others = (w.floors.iter()).filter(|o| o.sort < f.sort && o.level == f.level);
    let low = others.map(|o| {
        let hit = o.legs.iter().filter(|o| f.legs.iter().any(|l| meet(l, o)));
        let most = hit.map(|o| size(o.flow)).reduce(Mm::max);
        most.map_or(0.0, |d| d + UNDER + under(w, o, size))
    });
    low.fold(0.0, Mm::max)
}
