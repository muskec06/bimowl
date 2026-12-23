// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What is left between floor and ceiling: runs that come through a ceiling (W0533), rooms lower
//! than the project's own rule (W0534), and runs through bearing walls (W0535).

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::layers::Slabs;
use bimowl_geom::poly::shared;
use bimowl_geom::{Geometry, Item, Prism, Profile};
use std::collections::BTreeMap;

/// Less than this over each other (mm²) is touching.
const OVER: f64 = 5_000.0;
const TOL: Mm = 1.0;

/// The lowest thing over a room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Top {
    Ceiling,
    /// A duct, pipe or tray (index in `Project.elements`).
    Run(usize),
    /// The slab above, or the next level where there is none.
    Slab,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clear {
    /// The room, as index in `Project.elements`.
    pub room: usize,
    pub height: Mm,
    pub top: Top,
}

fn ring(s: &Prism) -> &[Point2] {
    match &s.profile {
        Profile::Polygon { outer, .. } => outer,
        Profile::Circle { .. } => &[],
    }
}

fn over(a: &Prism, b: &Prism) -> bool {
    shared(ring(a), ring(b)) > OVER
}

/// Elements of some kinds by level.
fn by_level(p: &Project, keep: impl Fn(usize) -> bool) -> BTreeMap<&str, Vec<usize>> {
    let mut out: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate().filter(|(i, _)| keep(*i)) {
        out.entry(&e.level).or_default().push(i);
    }
    out
}

/// From the floor of a room to its foot.
fn ceiling(it: &Item) -> Option<Mm> {
    let all = it.parts.iter().flat_map(|c| &c.solids);
    all.map(|s| s.z0).reduce(f64::min)
}

/// The clear height of every room, in the order of the model: from its floor to the ceiling, the
/// slab, or a run that hangs lower. Beams are not counted.
pub fn clear(p: &Project, g: &Geometry) -> Vec<Clear> {
    let slabs = Slabs::new(p, &g.items);
    let runs = by_level(p, |i| p.elements[i].kind().is_run());
    let mut out = Vec::new();
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        let (ElementData::Space(s), Some(body)) = (&e.data, it.solids.first()) else {
            continue;
        };
        if s.massing {
            continue;
        }
        let mut low = match ceiling(it) {
            Some(z) => (z, Top::Ceiling),
            None => (body.z0 + slabs.headroom(&e.level, it), Top::Slab),
        };
        for &k in runs.get(e.level.as_str()).into_iter().flatten() {
            for s in &g.items[k].solids {
                if s.z0 < low.0 - TOL && over(s, body) {
                    low = (s.z0, Top::Run(k));
                }
            }
        }
        out.push(Clear {
            room: i,
            height: low.0 - body.z0,
            top: low.1,
        });
    }
    out
}

/// Whether an opening of the wall takes the whole run.
fn opened(wall: &Item, run: &Prism) -> bool {
    let own = wall.solids.iter().map(|w| shared(ring(w), ring(run)));
    let own: f64 = own.fold(0.0, f64::max);
    wall.voids.iter().any(|v| {
        let high = v.z0 <= run.z0 + TOL && v.z1 >= run.z1 - TOL;
        high && shared(ring(v), ring(run)) >= own * 0.99
    })
}

pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut warn = |i: usize, code: &'static str, msg: String, hint: &str| {
        let (f, l, c) = origins.get(i).cloned().unwrap_or_default();
        out.push(Diagnostic::warning(f, l, c, code, msg).with_hint(hint));
    };
    let id = |i: usize| p.elements[i].id();
    if p.elements.iter().any(|e| e.kind().is_run()) {
        let rooms = by_level(p, |i| {
            p.elements[i].kind() == Kind::Space && !g.items[i].parts.is_empty()
        });
        let bearing = bimowl_structure::bearing_walls(p);
        let bearing = by_level(p, |i| bearing.binary_search(&i).is_ok());
        for (i, e) in p.elements.iter().enumerate() {
            if !e.kind().is_run() {
                continue;
            }
            let own = &g.items[i].solids;
            // the ceiling it comes through most
            let mut worst: Option<(Mm, usize)> = None;
            for &k in rooms.get(e.level.as_str()).into_iter().flatten() {
                for c in g.items[k].parts.iter().flat_map(|c| &c.solids) {
                    for s in own {
                        let by = c.z1 - s.z0;
                        if by > TOL && worst.is_none_or(|w| by > w.0) && over(s, c) {
                            worst = Some((by, k));
                        }
                    }
                }
            }
            if let Some((by, k)) = worst.map(|w| (w.0.ceil(), w.1)) {
                let msg = format!(
                    "{} reaches {by:.0} mm below the top of the ceiling of {}",
                    id(i),
                    id(k)
                );
                let hint = "a larger `drop` in its `finish`, a smaller `gap`, or another way";
                warn(i, "W0533", msg, hint);
            }
            let through: Vec<usize> = bearing
                .get(e.level.as_str())
                .into_iter()
                .flatten()
                .copied()
                .filter(|&w| {
                    let wall = &g.items[w];
                    own.iter().any(|s| {
                        let meets = |b: &Prism| b.z1.min(s.z1) - b.z0.max(s.z0) > TOL && over(s, b);
                        wall.solids.iter().any(meets) && !opened(wall, s)
                    })
                })
                .collect();
            if let Some(first) = through.first() {
                let msg = match through.len() {
                    1 => format!("{} goes through bearing wall {}", id(i), id(*first)),
                    n => format!(
                        "{} goes through {n} bearing walls, first {}",
                        id(i),
                        id(*first)
                    ),
                };
                let hint = "lead it through a door head or an `opening` in the wall, or round it";
                warn(i, "W0535", msg, hint);
            }
        }
    }
    if p.services.height.is_empty() {
        return out;
    }
    for c in clear(p, g) {
        let ElementData::Space(s) = &p.elements[c.room].data else {
            continue;
        };
        let Some(min) = p.services.height(&s.usage).filter(|m| c.height < m - 0.5) else {
            continue;
        };
        let what = match c.top {
            Top::Ceiling => "its ceiling".to_string(),
            Top::Run(i) => id(i).to_string(),
            Top::Slab => "the slab".to_string(),
        };
        let (room, height) = (id(c.room), c.height);
        let msg = format!("{room} has {height:.0} mm clear under {what} (min {min:.0})");
        let hint = "raise the ceiling or the run, or give the level more height";
        warn(c.room, "W0534", msg, hint);
    }
    out
}
