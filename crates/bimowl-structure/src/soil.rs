// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What footings press on the soil with: the load of the columns and bearing walls on them and
//! their own weight over their area, evenly. No moment, no settlement, no buoyancy (D-009).

use crate::loads::weight;
use crate::{Body, TakeDown, body};
use crate::{len, sub, to_segment};
use bimowl_core::model::{Base, Element, ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Item, Prism, Profile};
use std::collections::{BTreeSet, HashMap};

/// A footing and what is on it.
#[derive(Debug, Clone, PartialEq)]
pub struct Pressed {
    /// Index in `Project::elements`.
    pub footing: usize,
    /// What stands on it, as indices too.
    pub on: Vec<usize>,
    /// From what stands on it, in kN.
    pub load: f64,
    /// From the floor and light walls that lie on a raft, in kN.
    pub floor: f64,
    /// Its own weight, in kN.
    pub own: f64,
    /// In m².
    pub area: f64,
}

impl Pressed {
    /// In kN/m².
    pub fn pressure(&self) -> f64 {
        (self.load + self.floor + self.own) / self.area.max(1e-9)
    }
}

/// Every footing, in model order.
pub fn pressed(p: &Project, g: &Geometry, down: &TakeDown) -> Vec<Pressed> {
    let mut places = HashMap::new();
    for f in &down.feet {
        let e = &p.elements[f.element];
        places.insert((e.level.as_str(), e.kind(), e.name.as_str()), f);
    }
    let mut unknown = BTreeSet::new();
    let mut out = Vec::new();
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        let ElementData::Footing(x) = &e.data else {
            continue;
        };
        let over = x.under.as_ref().and_then(|(kind, name)| {
            let k = (e.level.as_str(), *kind, name.as_str());
            places.get(&k).copied()
        });
        let mut on: Vec<_> = over.into_iter().collect();
        // a raft, or a footing of a foreign model, which does not say what it is under
        let raft = matches!(x.base, Base::Raft(_));
        if raft || x.under.is_none() {
            let of = match &x.base {
                Base::Pad { .. } => Some(Kind::Column),
                Base::Strip(_) => Some(Kind::Wall),
                Base::Raft(_) => None,
            };
            let feet = down.feet.iter().filter(|f| f.on_ground);
            on = feet
                .filter(|f| p.elements[f.element].level == e.level)
                .filter(|f| of.is_none_or(|k| p.elements[f.element].kind() == k))
                .filter(|f| middle(g, f.element).is_some_and(|q| covers(it, q)))
                .collect();
        }
        out.push(Pressed {
            footing: i,
            load: on.iter().map(|f| f.load.sum()).sum(),
            on: on.iter().map(|f| f.element).collect(),
            floor: down.on_rafts.get(&i).map_or(0.0, |w| w.sum()),
            own: weight(p, i, it, &mut unknown),
            area: it.soles().map(|s: &Prism| s.profile.area()).sum::<f64>() / 1e6,
        });
    }
    out
}

/// Whether a footing is under a point.
fn covers(it: &Item, q: Point2) -> bool {
    it.soles().any(|s| match &s.profile {
        Profile::Polygon { outer, .. } => inside(q, outer),
        Profile::Circle { .. } => false,
    })
}

fn middle(g: &Geometry, i: usize) -> Option<Point2> {
    body(i, &g.items[i]).map(|b: Body| b.mid())
}

/// Columns and bearing walls on the ground that no footing is under, in a model that has some.
pub fn bare(p: &Project, g: &Geometry, down: &TakeDown, all: &[Pressed]) -> Vec<usize> {
    if !p.elements.iter().any(|e| e.kind() == Kind::Footing) {
        return Vec::new();
    }
    let held: BTreeSet<usize> = all.iter().flat_map(|x| x.on.iter().copied()).collect();
    let feet = down.feet.iter().filter(|f| f.on_ground);
    feet.map(|f| f.element)
        .filter(|i| !held.contains(i))
        .filter(|&i| {
            let on = |(f, it): (&Element, &Item)| {
                f.kind() == Kind::Footing
                    && f.level == p.elements[i].level
                    && middle(g, i).is_some_and(|q| covers(it, q))
            };
            !p.elements.iter().zip(&g.items).any(on)
        })
        .collect()
}

/// A footing and a deeper one so near that it stands in the slope of what the upper one presses.
#[derive(Debug, Clone, PartialEq)]
pub struct Beside {
    pub upper: usize,
    pub lower: usize,
    /// How much deeper the underside of `lower` is.
    pub drop: Mm,
    /// From edge to edge in plan.
    pub away: Mm,
}

/// Up to this two footings lie at the same depth: no more than one digs too deep anyway (mm).
const LEVEL: Mm = 150.0;

/// A footing: its element, underside and top, and outlines.
type Sole<'a> = (usize, (Mm, Mm), Vec<&'a Vec<Point2>>);

/// Pairs of footings at two depths, for each upper one the steepest; not one over the other.
pub fn steps(p: &Project, g: &Geometry) -> Vec<Beside> {
    let all: Vec<Sole> = (p.elements.iter().zip(&g.items).enumerate())
        .filter(|(_, (e, _))| e.kind() == Kind::Footing)
        .filter_map(|(i, (_, it))| {
            let rings = it.soles().filter_map(|s| match &s.profile {
                Profile::Polygon { outer, .. } => Some(outer),
                Profile::Circle { .. } => None,
            });
            let sole = it.soles().next()?;
            Some((i, (sole.z0, sole.z1), rings.collect()))
        })
        .collect();
    let steep = |b: &Beside| b.drop / b.away.max(1.0);
    all.iter()
        .filter_map(|(i, z, rings)| {
            let lower = all.iter().filter(|o| o.1.0 < z.0 - LEVEL);
            let beside = lower.filter_map(|(k, low, others)| {
                let gaps = rings.iter().flat_map(|a| others.iter().map(|b| gap(a, b)));
                let away = gaps.reduce(f64::min)?;
                // a thicker one that a thinner one runs into is cast with it
                if away <= 1.0 && low.1 >= z.0 {
                    return None;
                }
                Some(Beside {
                    upper: *i,
                    lower: *k,
                    drop: z.0 - low.0,
                    away,
                })
            });
            beside.reduce(|a, b| if steep(&b) > steep(&a) { b } else { a })
        })
        .collect()
}

/// From edge to edge; 0 where they overlap.
fn gap(a: &[Point2], b: &[Point2]) -> Mm {
    let far = |a: &[Point2], b: &[Point2]| {
        let to = |q: &Point2| match inside(*q, b) {
            true => 0.0,
            false => (0..b.len())
                .map(|i| to_segment(*q, b[i], b[(i + 1) % b.len()]))
                .fold(f64::MAX, f64::min),
        };
        a.iter().map(to).fold(f64::MAX, f64::min)
    };
    // two strips that cross have no corner in each other
    let cross = (0..a.len()).any(|i| {
        let (p, q) = (a[i], a[(i + 1) % a.len()]);
        let side = |u: Point2, v: Point2, w: Point2| {
            let (d, e) = (sub(v, u), sub(w, u));
            d.x * e.y - d.y * e.x
        };
        (0..b.len()).any(|k| {
            let (r, s) = (b[k], b[(k + 1) % b.len()]);
            len(sub(p, q)) > 0.0
                && side(p, q, r) * side(p, q, s) < 0.0
                && side(r, s, p) * side(r, s, q) < 0.0
        })
    });
    if cross { 0.0 } else { far(a, b).min(far(b, a)) }
}
