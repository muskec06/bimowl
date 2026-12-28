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
    // on the jamb the model names
    let along = |q: Point2| (q.x - o.x) * d.x + (q.y - o.y) * d.y;
    if !two && door.hinge.is_some_and(|q| along(q) > (u.0 + u.1) / 2.0) {
        return vec![leaf(u.1, Point2::new(-d.x, -d.y), w)];
    }
    let mut out = vec![leaf(u.0, d, w)];
    if two {
        out.push(leaf(u.1, Point2::new(-d.x, -d.y), w));
    }
    out
}

/// How a door turns, for a file that says it by a place of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hung {
    /// One leaf, its hinges on the left as one walks the way it opens.
    Left,
    Right,
    Two,
}

/// The place of a door: one walks along `open` as it opens; `corner` is its near left corner then.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    pub corner: Point2,
    pub open: Point2,
    pub hung: Hung,
}

/// The swing of a door, in a wall that leans by its foot; `None` if it slides or lies under a slope.
pub fn swing(t: &Types, door: &Door, it: &Item) -> Option<Swing> {
    if it.pitched.is_some() || it.parts.iter().any(|x| !x.faces.is_empty()) {
        return None;
    }
    let all = leaves(t, door, it);
    let open = all.first()?.open;
    let left = (all.iter()).find(|l| l.shut.x * open.y - l.shut.y * open.x > 0.0);
    let hung = match (all.len(), left) {
        (1, Some(_)) => Hung::Left,
        (1, None) => Hung::Right,
        _ => Hung::Two,
    };
    let l = left.unwrap_or(&all[0]);
    let back = if left.is_some() { 0.0 } else { l.width };
    let jamb = Point2::new(l.hinge.x + l.shut.x * back, l.hinge.y + l.shut.y * back);
    let Profile::Polygon { outer, .. } = &it.solids.first()?.profile else {
        return None;
    };
    let on = |q: &Point2| (q.x - jamb.x) * open.x + (q.y - jamb.y) * open.y;
    let near = outer.iter().map(on).fold(Mm::MAX, Mm::min);
    let corner = Point2::new(jamb.x + open.x * near, jamb.y + open.y * near);
    Some(Swing { corner, open, hung })
}

impl Swing {
    /// `it` as seen from the corner: `y` the way it opens, `x` to the right.
    pub fn local(&self, it: &Item) -> Item {
        let round = |v: Mm| (v * 1e6).round() / 1e6 + 0.0;
        let to = |q: &mut Point2| {
            let (x, y) = (q.x - self.corner.x, q.y - self.corner.y);
            *q = Point2::new(
                round(x * self.open.y - y * self.open.x),
                round(x * self.open.x + y * self.open.y),
            );
        };
        let profile = |x: &mut Profile| match x {
            Profile::Polygon { outer, holes } => {
                let holes = holes.iter_mut().flatten();
                outer.iter_mut().chain(holes).for_each(to);
            }
            Profile::Circle { center, .. } => to(center),
        };
        let mut it = it.clone();
        let parts = it.parts.iter_mut().flat_map(|x| &mut x.solids);
        let solids = it.solids.iter_mut().chain(parts);
        solids.for_each(|s| profile(&mut s.profile));
        let leaning = it.parts.iter_mut().flat_map(|x| &mut x.rakes);
        for r in it.rake.iter_mut().chain(leaning) {
            profile(&mut r.foot);
            r.head.iter_mut().flatten().for_each(to);
            let (x, y) = (r.lean.x, r.lean.y);
            let across = round(x * self.open.y - y * self.open.x);
            r.lean = Point2::new(across, round(x * self.open.x + y * self.open.y));
        }
        for a in &mut it.arcs {
            [&mut a.a, &mut a.mid, &mut a.b].into_iter().for_each(to);
        }
        it
    }
}
