// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The few areas and volumes by which two variants of a building are compared.

use crate::{Measure, Takeoff};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile};
use std::collections::BTreeMap;

/// Areas in m2, volume in m3.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Summary {
    pub levels: usize,
    /// Floor slabs without their shafts and stair wells, or the massing of a level that is still one. The top
    /// level counts only if it has spaces: otherwise its slab is the roof.
    pub gross: f64,
    /// Spaces, each area once; massing is not counted.
    pub net: f64,
    /// Outside of the walls above the ground that have floor on one side only, openings
    /// included, and of the massing.
    pub facade: f64,
    pub concrete: f64,
    /// Balcony slabs; not part of `gross`.
    pub balcony: f64,
}

/// Points looked at along a wall or an edge.
const SAMPLES: usize = 20;
/// How far beside a face the floor is looked for (mm).
const BESIDE: Mm = 50.0;

type Polygons<'a> = Vec<&'a [Point2]>;

/// Share of the line from `a` to `b` that has floor on exactly one side, `off` mm away.
fn exposed(a: Point2, b: Point2, off: Mm, floor: &Polygons) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l = dx.hypotenuse(dy);
    if l <= 0.0 {
        return 0.0;
    }
    let (nx, ny) = (-dy / l * off, dx / l * off);
    let on = |x: Mm, y: Mm| floor.iter().any(|f| inside(Point2::new(x, y), f));
    let hit = (0..SAMPLES).filter(|i| {
        let t = (*i as f64 + 0.5) / SAMPLES as f64;
        let (x, y) = (a.x + dx * t, a.y + dy * t);
        on(x + nx, y + ny) != on(x - nx, y - ny)
    });
    hit.count() as f64 / SAMPLES as f64
}

/// The numbers of one model. `g` is the geometry `t` was taken from.
pub fn summary(p: &Project, g: &Geometry, t: &Takeoff) -> Summary {
    let balcony = |i: usize| matches!(&p.elements[i].data, ElementData::Slab(s) if s.balcony);
    let massing = |i: usize| matches!(&p.elements[i].data, ElementData::Space(s) if s.massing);
    // floor outlines per level: slabs and massing
    let mut slabs: BTreeMap<&str, Polygons> = BTreeMap::new();
    let mut masses: BTreeMap<&str, Polygons> = BTreeMap::new();
    for (i, it) in g.items.iter().enumerate() {
        let level = p.elements[i].level.as_str();
        let to = match it.kind {
            Kind::Slab if !balcony(i) => slabs.entry(level).or_default(),
            Kind::Space if massing(i) => masses.entry(level).or_default(),
            _ => continue,
        };
        to.extend(it.solids.iter().filter_map(|s| match &s.profile {
            Profile::Polygon { outer, .. } => Some(outer.as_slice()),
            Profile::Circle { .. } => None,
        }));
    }
    let area = |r: &crate::Row| r.get(Measure::Area).unwrap_or(0.0);
    let slab_area = |outside: bool, level: Option<&str>| -> f64 {
        let rows = t.rows.iter().enumerate();
        rows.filter(|(i, r)| r.kind == Kind::Slab && balcony(*i) == outside)
            .filter(|(_, r)| level.is_none_or(|l| r.level == l))
            .map(|(_, r)| area(r))
            .sum()
    };
    let mass_area = |level: &str| -> f64 {
        let rows = t.outer(|r| r.kind == Kind::Space);
        rows.filter(|r| r.level == level).map(area).sum()
    };
    let mut s = Summary {
        levels: p.own_levels().count(),
        balcony: slab_area(true, None),
        ..Summary::default()
    };
    for (i, l) in p.own_levels().enumerate() {
        let spaces = p.elements_on(&l.name).any(|e| e.kind() == Kind::Space);
        if i + 1 == s.levels && i > 0 && !spaces {
            continue;
        }
        s.gross += match slabs.contains_key(l.name.as_str()) {
            true => slab_area(false, Some(&l.name)),
            false if masses.contains_key(l.name.as_str()) => mass_area(&l.name),
            false => 0.0,
        };
    }
    let open = |r: &crate::Row| masses.contains_key(r.level.as_str());
    s.net = t
        .outer(|r| r.kind == Kind::Space)
        .filter(|r| !open(r))
        .filter_map(|r| r.get(Measure::Area))
        .sum();
    s.concrete = t
        .rows
        .iter()
        .filter(|r| r.material == "concrete")
        .filter_map(|r| r.of_material(Measure::Volume))
        .sum();
    for (i, e) in p.elements.iter().enumerate() {
        let top = g.items[i]
            .solids
            .iter()
            .map(|x| x.z1)
            .fold(Mm::MIN, Mm::max);
        if top <= 0.0 {
            continue;
        }
        match &e.data {
            ElementData::Wall(w) => {
                let li = p.levels.iter().position(|l| l.name == e.level);
                let above = li.and_then(|i| p.levels.get(i + 1));
                // a ground floor without a slab: the floor above has the same walls
                let floor = slabs
                    .get(e.level.as_str())
                    .or_else(|| slabs.get(above?.name.as_str()));
                let th = p.types.wall.get(&w.wall_type).map_or(0.0, |x| x.thickness);
                if let (Some(floor), Some(way)) = (floor, p.wall_track(&w.path)) {
                    let side = t.rows[i].get(Measure::GrossSideArea).unwrap_or(0.0);
                    let turns = way.points();
                    let each = turns.windows(2);
                    let out: f64 = each
                        .map(|q| exposed(q[0], q[1], th / 2.0 + BESIDE, floor))
                        .sum();
                    s.facade += side * out / (turns.len() - 1) as f64;
                }
            }
            ElementData::Space(_) if massing(i) => {
                let floor = &masses[e.level.as_str()];
                for x in &g.items[i].solids {
                    let Profile::Polygon { outer, .. } = &x.profile else {
                        continue;
                    };
                    for k in 0..outer.len() {
                        let (a, b) = (outer[k], outer[(k + 1) % outer.len()]);
                        let l = (b.x - a.x).hypotenuse(b.y - a.y);
                        s.facade += l * (x.z1 - x.z0) * 1e-6 * exposed(a, b, BESIDE, floor);
                    }
                }
            }
            _ => {}
        }
    }
    s
}
