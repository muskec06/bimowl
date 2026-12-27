// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Which way the leaves of a door go: plans draw it, and nothing may stand there.

use crate::{Item, Mm, Point2, Profile, dist};
use bimowl_core::math::Exact;
use bimowl_core::model::{Arc, Door, Types};

/// One leaf of a door.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leaf {
    pub hinge: Point2,
    /// From the hinge along the shut leaf.
    pub shut: Point2,
    /// From the hinge along the open leaf, square to the wall.
    pub open: Point2,
    pub width: Mm,
}

impl Leaf {
    /// What the leaf sweeps, `inset` less at every edge.
    pub fn sweep(&self, inset: Mm) -> Vec<Point2> {
        let at = |u: Mm, v: Mm| {
            Point2::new(
                self.hinge.x + self.shut.x * u + self.open.x * v,
                self.hinge.y + self.shut.y * u + self.open.y * v,
            )
        };
        let r = self.width - 2.0 * inset;
        let bow = (0..=8).map(|k| {
            let (s, c) = (f64::from(k) * std::f64::consts::PI / 16.0).sine_cosine();
            at(inset + r * c, inset + r * s)
        });
        std::iter::once(at(inset, inset)).chain(bow).collect()
    }
}

/// The leaves of a door that turn: one, or two that meet in the middle; none if they slide.
pub fn leaves(t: &Types, door: &Door, it: &Item) -> Vec<Leaf> {
    if t.door.get(&door.door_type).is_some_and(|t| t.slides) {
        return Vec::new();
    }
    let Some(Profile::Polygon { outer, .. }) = it.solids.first().map(|s| &s.profile) else {
        return Vec::new();
    };
    let band: Vec<Point2> = (Arc::edges(outer, &it.arcs).into_iter().map(|e| e.0)).collect();
    // the longest edge is along the wall
    let edge = |i: usize| (band[i], band[(i + 1) % band.len()]);
    let l = |i: usize| dist(edge(i).0, edge(i).1);
    let long = (0..band.len()).max_by(|&i, &j| l(i).total_cmp(&l(j)).then(j.cmp(&i)));
    let Some(k) = long.filter(|k| l(*k) > 0.05) else {
        return Vec::new();
    };
    let (o, b) = edge(k);
    let d = Point2::new((b.x - o.x) / l(k), (b.y - o.y) / l(k));
    let n = Point2::new(-d.y, d.x);
    let to = |a: Point2| {
        let each = band.iter().map(|q| (q.x - o.x) * a.x + (q.y - o.y) * a.y);
        each.fold((Mm::MAX, Mm::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
    };
    let (u, v) = (to(d), to(n));
    // to the side the model names
    let other = door
        .into
        .is_some_and(|q| (q.x - o.x) * n.x + (q.y - o.y) * n.y < (v.0 + v.1) / 2.0);
    let (face, n) = match other {
        true => (v.0, Point2::new(-n.x, -n.y)),
        false => (v.1, n),
    };
    let across = if other { -face } else { face };
    let at = |u: Mm| Point2::new(o.x + d.x * u + n.x * across, o.y + d.y * u + n.y * across);
    let two = (t.door.get(&door.door_type)).is_some_and(|t| t.frame.panes.0 > 1);
    let leaf = |u: Mm, shut: Point2, width: Mm| Leaf {
        hinge: at(u),
        shut,
        open: n,
        width,
    };
    let w = (u.1 - u.0) / if two { 2.0 } else { 1.0 };
    let mut out = vec![leaf(u.0, d, w)];
    if two {
        out.push(leaf(u.1, Point2::new(-d.x, -d.y), w));
    }
    out
}
