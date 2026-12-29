// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The ducts of extract as parts one can order: one size on a level to one shaft, each with its lines.
//! 3D, IFC, takeoff and cost have the same parts, so their metres are the same.

use crate::{Leg, Ways, passed, ways};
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
    /// `extract-160`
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
/// largest size has that one: W0599 says so. None in works: nobody can tell yet which of them are there.
pub fn parts(p: &Project, g: &Geometry) -> Vec<Part> {
    if p.works.is_some() {
        return Vec::new();
    }
    parts_of(p, g, &ways(p, g))
}

/// The same of ways one has already.
pub fn parts_of(p: &Project, g: &Geometry, w: &Ways) -> Vec<Part> {
    let largest = crate::ROUND[crate::ROUND.len() - 1];
    let size = |flow: f64| w.size(flow).unwrap_or(largest);
    let new = |level: &str, shaft: usize, d: Mm, up: bool| {
        let word = if up { "up-" } else { "" };
        let name = format!("{}.{word}extract-{d}", p.shafts[shaft].name);
        Part {
            id: ElementId::new(level, Kind::Duct, &name),
            level: level.to_string(),
            shaft,
            type_name: format!("extract-{d}"),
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
    let mut meets: BTreeMap<(usize, &str), Mm> = BTreeMap::new();
    for f in &w.floors {
        let most = f.legs.iter().map(|l| size(l.flow)).fold(0.0, Mm::max);
        let rooms = passed(p, g, w, f);
        let clear = rooms
            .iter()
            .map(|x| slabs.headroom(&f.level, &g.items[x.room]));
        let clear = clear.reduce(Mm::min).unwrap_or(2800.0);
        let z = clear - UNDER - most / 2.0;
        meets.insert((f.shaft, &f.level), z);
        let mut all: BTreeMap<u64, Part> = BTreeMap::new();
        for l in &f.legs {
            let d = size(l.flow);
            let part = all.entry(d as u64);
            let part = part.or_insert_with(|| new(&f.level, f.shaft, d, false));
            part.lines.push([(l.a, z), (l.b, z)]);
            part.length += Leg::length(l);
            part.flow = part.flow.max(l.flow);
        }
        out.extend(all.into_values());
    }
    for s in &w.stacks {
        let at = crate::ways::middle(&p.shafts[s.shaft].outline(p));
        for (i, (level, high, flow)) in s.up.iter().enumerate() {
            let own = |l: &str| meets.get(&(s.shaft, l)).copied();
            // the lowest piece begins where the first ducts come in
            let low = if i == 0 {
                own(level).unwrap_or(0.0)
            } else {
                0.0
            };
            let mut part = new(level, s.shaft, size(*flow), true);
            part.lines.push([(at, low), (at, high.max(low + OUT))]);
            part.length = high.max(low + OUT) - low;
            part.flow = *flow;
            out.push(part);
        }
    }
    out
}
