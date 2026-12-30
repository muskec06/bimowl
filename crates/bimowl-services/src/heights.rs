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

/// The foot of the ceiling of a room; with a lower border or strip that of the part over most of it.
fn ceiling(p: &Project, g: &Geometry, it: &Item) -> Option<Mm> {
    let area = |r: &[Point2]| bimowl_geom::poly::signed(r).abs();
    match &it.parts.first()?.solids[..] {
        [field, band, ..] => {
            let all = area(&bimowl_geom::furniture::clear(p, &g.items, it));
            let low = area(ring(field)) < all / 2.0;
            Some(if low { band.z0 } else { field.z0 })
        }
        one => one.first().map(|s| s.z0),
    }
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
        let mut low = match ceiling(p, g, it) {
            Some(z) => (z, Top::Ceiling),
            // its highest place; how much of it is high enough is a matter of its area
            None if !it.loft.is_empty() => (it.top(), Top::Slab),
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
            // where an opening takes the run there is no pass
            let holes = g.passes.iter().filter(|x| x.runs.contains(&i));
            let mut through: Vec<usize> = holes.map(|x| x.wall).collect();
            through.retain(|w| bearing.binary_search(w).is_ok());
            through.dedup();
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
        return bimowl_core::resolve::finish_diags(out); // once for all levels of a template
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
        let by = p.by("room height", &s.usage);
        let hint = format!("raise the ceiling or the run, or give the level more height{by}");
        warn(c.room, "W0534", msg, &hint);
    }
    bimowl_core::resolve::finish_diags(out)
}

/// Holes for runs in the walls of one type.
#[derive(Debug, Clone, PartialEq)]
pub struct Holes {
    pub wall_type: String,
    pub bearing: bool,
    pub count: usize,
    /// m², seen from the side.
    pub area: f64,
}

/// The holes `passes` cut, bearing walls first, then by type.
pub fn holes(p: &Project, g: &Geometry) -> Vec<Holes> {
    let bearing = bimowl_structure::bearing_walls(p);
    let mut by: BTreeMap<(bool, &str), (usize, f64)> = BTreeMap::new();
    for x in &g.passes {
        let ty = p.elements[x.wall].type_name().unwrap_or_default();
        let thickness = p.types.wall.get(ty).map_or(0.0, |t| t.thickness);
        let free = bearing.binary_search(&x.wall).is_err();
        let sum = by.entry((free, ty)).or_default();
        sum.0 += 1;
        let volume: f64 = x.bodies.iter().map(Prism::volume).sum();
        sum.1 += volume / thickness.max(1.0) / 1e6;
    }
    let row = |((free, ty), (count, area)): ((bool, &str), (usize, f64))| Holes {
        wall_type: ty.to_string(),
        bearing: !free,
        count,
        area,
    };
    by.into_iter().map(row).collect()
}
