// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The pipes as parts one can order: flow and return of one size on a level, each with its lines.
//! IFC, takeoff and cost have the same parts, so their metres are the same.

use crate::{Branch, FALL, Leg, Medium, Net, SIZES, Source, nets, water};
use bimowl_core::model::{ElementId, Kind, Mm, Point2, Project, Works};
use bimowl_geom::Geometry;
use std::collections::BTreeMap;

/// Half the distance between flow and return.
pub const HALF: Mm = 35.0;
/// What covers a pipe in the floor.
pub const COVER: Mm = 30.0;

/// A straight piece: its ends, with their heights over the level.
pub type Line = [(Point2, Mm); 2];

#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub id: ElementId,
    pub level: String,
    pub medium: Medium,
    pub source: Source,
    /// `heating-16x2`, `cold-20x2`
    pub type_name: String,
    /// Outside, in mm.
    pub diameter: Mm,
    /// Back to the boiler.
    pub back: bool,
    /// Of works, and not there before.
    pub new: bool,
    pub lines: Vec<Line>,
    /// As the middle between flow and return runs.
    pub length: Mm,
}

fn way(l: &Leg) -> Point2 {
    let long = l.length().max(1.0);
    Point2::new((l.b.x - l.a.x) / long, (l.b.y - l.a.y) / long)
}

impl Branch {
    /// The middle, for a pipe alone.
    pub fn middle(&self) -> Vec<Point2> {
        let last = self.legs.last().map(|l| l.b);
        self.legs.iter().map(|l| l.a).chain(last).collect()
    }

    /// Flow (left of the way) or return of a branch: a corner for each end of its legs.
    pub fn line(&self, back: bool) -> Vec<Point2> {
        let by = if back { -HALF } else { HALF };
        let ways: Vec<Point2> = self.legs.iter().map(way).collect();
        let left = |d: Point2| Point2::new(-d.y * by, d.x * by);
        let mut out = Vec::new();
        for (i, l) in self.legs.iter().enumerate() {
            let n = left(ways[i]);
            // where it leaves another one it begins on the line of its kind there
            let before = match i {
                0 => self.off.map_or(Point2::default(), left),
                _ => left(ways[i - 1]),
            };
            let turns = (before.x * n.x + before.y * n.y).abs() < 1e-6;
            let m = if turns { before } else { Point2::default() };
            out.push(Point2::new(l.a.x + n.x + m.x, l.a.y + n.y + m.y));
        }
        if let (Some(l), Some(d)) = (self.legs.last(), ways.last()) {
            let n = left(*d);
            out.push(Point2::new(l.b.x + n.x, l.b.y + n.y));
        }
        out
    }
}

/// Every part of all boilers, then of all water: by level, flow before return, the thin ones first, then the risers. What needs
/// more than the largest size has that one: `heat --pipes` says so.
pub fn parts(p: &Project, g: &Geometry) -> Vec<Part> {
    let mut all = nets(p, g);
    all.extend(water(p, g));
    let mut out = parts_of(p, &all);
    out.extend(crate::floors::parts(p, &crate::floors::floors(p, g)));
    out
}

/// The same of nets one has already.
pub fn parts_of(p: &Project, all: &[Net]) -> Vec<Part> {
    let mut all = straight(p, all);
    crate::crossing::cross(&mut all);
    all
}

/// The same with every pipe straight, also where it crosses another one: so works compare them.
pub fn straight(p: &Project, all: &[Net]) -> Vec<Part> {
    all.iter().flat_map(|n| of(p, n)).collect()
}

fn of(p: &Project, n: &Net) -> Vec<Part> {
    // the boiler of another level has its own name on this one
    let home = |level: &str| match &n.source {
        Source::Piece(i) => {
            let e = &p.elements[*i];
            match e.level == level {
                true => e.name.clone(),
                false => format!("{}.{}", e.level, e.name),
            }
        }
        Source::Shaft(_, h) | Source::Run(_, h) => {
            let from = match n.source {
                Source::Shaft(k, _) => &p.shafts[k].name,
                Source::Run(i, _) | Source::Piece(i) => &p.elements[i].name,
            };
            let h = h.as_ref().map_or(String::new(), |h| format!("{h}."));
            format!("{h}{from}")
        }
    };
    let both: &[bool] = match n.medium {
        Medium::Heating => &[false, true],
        _ => &[false],
    };
    let largest = n.medium.sizes().len() - 1;
    // in works what is new is a part of its own beside what stands
    let works = matches!(p.works.as_deref(), Some(Works::Before(_)));
    let fresh = |k: usize, has: Option<usize>| works && has != Some(k);
    let new = |level: &str, k: usize, back: bool, up: &str, fresh: bool| {
        let (d, wall) = n.medium.sizes()[k.min(largest)];
        let word = match (n.medium, back) {
            (Medium::Heating, false) => "flow",
            (Medium::Heating, true) => "return",
            (m, _) => m.word(),
        };
        let is = if fresh { "-new" } else { "" };
        let name = format!("{}.{up}{word}-{d}x{wall}{is}", home(level));
        Part {
            id: ElementId::new(level, Kind::Pipe, &name),
            level: level.to_string(),
            medium: n.medium,
            source: n.source.clone(),
            type_name: match n.medium {
                // the same pipe, upright
                Medium::Stack => format!("waste-{d}x{wall}"),
                m => format!("{}-{d}x{wall}", m.word()),
            },
            diameter: d,
            back,
            new: fresh,
            lines: Vec::new(),
            length: 0.0,
        }
    };
    let mut out = Vec::new();
    for l in &n.levels {
        let mut all: BTreeMap<(bool, usize, bool), Part> = BTreeMap::new();
        for (b, (far, most)) in l.branches.iter().zip(l.far()) {
            for back in both.iter().copied() {
                let line = match n.medium {
                    Medium::Heating => b.line(back),
                    _ => b.middle(),
                };
                for (i, (leg, w)) in b.legs.iter().zip(line.windows(2)).enumerate() {
                    let k = leg.size(n.medium).min(largest);
                    let fresh = fresh(k, leg.has);
                    let part = all.entry((back, k, fresh));
                    let part = part.or_insert_with(|| new(&l.level, k, back, "", fresh));
                    let r = part.diameter / 2.0;
                    let z = |i: usize| match n.medium {
                        // it falls to the shaft
                        Medium::Waste => -l.depth - r - FALL * (most - far[i]),
                        _ => -COVER - r,
                    };
                    part.lines.push([(w[0], z(i)), (w[1], z(i + 1))]);
                    part.length += leg.length();
                    if b.up > 0.0 && i + 1 == b.legs.len() {
                        let (z, over) = (
                            z(i + 1),
                            if n.medium == Medium::Waste {
                                r
                            } else {
                                COVER + r
                            },
                        );
                        part.lines.push([(w[1], z), (w[1], z + over + b.up)]);
                        part.length += b.up;
                    }
                }
            }
        }
        out.extend(all.into_values());
    }
    for r in &n.risers {
        let z = |name: &str| p.level(name).map_or(0.0, |l| l.elevation);
        let low = match z(&r.from) <= z(&r.to) {
            true => &r.from,
            false => &r.to,
        };
        for back in both.iter().copied() {
            let k = r.size(n.medium);
            let mut part = new(low, k, back, "riser-", fresh(k, r.has));
            let x = match n.medium {
                Medium::Heating => {
                    if back {
                        HALF
                    } else {
                        -HALF
                    }
                }
                // beside each other where both begin at one place
                Medium::Cold => -3.0 * HALF,
                Medium::Hot => 3.0 * HALF,
                // each level has its own way into the shaft
                Medium::Waste | Medium::Stack => 0.0,
            };
            let at = Point2::new(r.at.x + x, r.at.y);
            part.lines.push([(at, -r.low), (at, r.height - r.low)]);
            part.length = r.height;
            out.push(part);
        }
    }
    out
}

/// Thinner layers on a floor are what one walks on, not what takes pipes.
const THICK: Mm = 30.0;

/// Floors with pipes in them and no layer over their core thick enough to cover them: level, type of
/// the slab and what would do, in mm.
pub fn bare(p: &Project, g: &Geometry, n: &Net) -> Vec<(String, String, Mm)> {
    use bimowl_core::model::ElementData;
    let mut out: Vec<(String, String, Mm)> = Vec::new();
    for l in &n.levels {
        let legs = || l.branches.iter().flat_map(|b| &b.legs);
        for (i, e) in p.numbered_on(&l.level) {
            let ElementData::Slab(s) = &e.data else {
                continue;
            };
            let on = |q: Point2| {
                g.items[i].solids.iter().any(|x| match &x.profile {
                    bimowl_geom::Profile::Polygon { outer, .. } => {
                        bimowl_geom::poly::inside(q, outer)
                    }
                    _ => false,
                })
            };
            let here =
                legs().filter(|x| on(Point2::new((x.a.x + x.b.x) / 2.0, (x.a.y + x.b.y) / 2.0)));
            let most = here.map(|x| SIZES[x.size(n.medium).min(SIZES.len() - 1)].0);
            let Some(most) = most.reduce(Mm::max) else {
                continue;
            };
            let first = p.types.slab.get(&s.slab_type).and_then(|t| {
                let over = &t.layers[..bimowl_core::model::core(&t.layers)?];
                let one = |l: &bimowl_core::model::Layer| l.thickness * f64::from(l.count);
                over.iter().map(one).find(|mm| *mm >= THICK)
            });
            // tiles over it are thin: the first thick layer counts
            let needs = ((most + COVER) / 10.0).ceil() * 10.0;
            if first.unwrap_or(0.0) < needs {
                let found = (l.level.clone(), s.slab_type.clone(), needs);
                if !out.contains(&found) {
                    out.push(found);
                }
            }
        }
    }
    out
}
