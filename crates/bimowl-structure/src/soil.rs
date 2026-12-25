// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What footings press on the soil with: the load of the columns and bearing walls on them and
//! their own weight over their area, evenly. No moment, no settlement, no buoyancy (D-009).

use crate::loads::weight;
use crate::{Body, TakeDown, body};
use bimowl_core::model::{Base, Element, ElementData, Kind, Point2, Project};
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
    /// Its own weight, in kN.
    pub own: f64,
    /// In m².
    pub area: f64,
}

impl Pressed {
    /// In kN/m².
    pub fn pressure(&self) -> f64 {
        (self.load + self.own) / self.area.max(1e-9)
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
            own: weight(p, i, it, &mut unknown),
            area: it
                .solids
                .iter()
                .map(|s: &Prism| s.profile.area())
                .sum::<f64>()
                / 1e6,
        });
    }
    out
}

/// Whether a footing is under a point.
fn covers(it: &Item, q: Point2) -> bool {
    it.solids.iter().any(|s| match &s.profile {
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
