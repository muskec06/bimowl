// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A wall that leans: its line moves sideways on the way up. Its thickness is measured square to
//! its faces, so the level cut is thicker. Where two walls meet at an angle, each goes on or
//! stops short at the head by as much as the corner moves.

use crate::{Mm, Point2, Profile, Rake};
use bimowl_core::math::Exact;
use bimowl_core::model::{Arc, ElementData, Project, Track};
use std::collections::BTreeMap;

/// Ends closer than this meet.
const TOUCH: Mm = 1.0;
/// Smallest |sin| of the angle at a corner that moves with its walls.
const MIN_SIN: f64 = 0.5;

/// To the right of a way.
fn right(d: Point2) -> Point2 {
    Point2::new(d.y, -d.x)
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

/// How much further along its line wall `i` starts and ends at its head than at its foot.
pub(crate) fn ends(
    p: &Project,
    walls: &BTreeMap<usize, crate::joins::WallLine>,
    i: usize,
) -> (Mm, Mm) {
    let lean = |k: usize| match &p.elements[k].data {
        ElementData::Wall(w) => w.lean,
        _ => 0.0,
    };
    let (line, _, z) = &walls[&i];
    let level = &p.elements[i].level;
    let shift = |u: Mm| {
        let (q, d) = line.at(u, 0.0);
        let others = walls
            .iter()
            .filter(|(k, o)| **k != i && p.elements[**k].level == *level && o.2 == *z);
        others
            .filter_map(|(k, (o, ..))| {
                let (s, v) = o.local(q);
                let on = v.abs() < TOUCH && s > -TOUCH && s < o.length() + TOUCH;
                let r = right(o.at(s.clamp(0.0, o.length()), 0.0).1);
                let sin = dot(d, r);
                (on && sin.abs() > MIN_SIN).then(|| (lean(*k) - lean(i) * dot(right(d), r)) / sin)
            })
            .next()
            .unwrap_or(0.0)
    };
    (shift(0.0), shift(line.length()))
}

/// The body of a wall along `line` from the start of its first piece to the end of its last one,
/// and the true curves of its foot.
pub(crate) fn wall(
    line: &Track,
    thickness: Mm,
    (z0, z1): (Mm, Mm),
    lean: Mm,
    pieces: &[(Mm, Mm)],
    (first, last): (Mm, Mm),
) -> (Rake, Vec<Arc>) {
    let half = thickness / 2.0 * (lean / (z1 - z0).max(1e-9)).hypotenuse(1.0);
    let u0 = pieces.first().map_or(0.0, |x| x.0);
    let u1 = pieces.last().map_or(line.length(), |x| x.1);
    let (foot, arcs) = line.strip((-half, half), u0, u1);
    let over = |q: &Point2| {
        let (u, v) = line.local(*q);
        let k = ((u - u0) / (u1 - u0).max(1e-9)).clamp(0.0, 1.0);
        // to the right is below 0 across a line
        line.at(u + first * (1.0 - k) + last * k, v - lean).0
    };
    let head = foot.iter().map(over).collect();
    let body = Rake {
        foot: Profile::poly(foot),
        lean: Point2::default(),
        head: Some(head),
        z0,
        z1,
    };
    (body, arcs)
}

/// A straight wall that leans, for what stands in its holes: foot and head of a hole are level,
/// its sides are square to the wall (D-168).
pub(crate) struct Tilt {
    pub line: Track,
    pub thickness: Mm,
    /// Foot and head of the wall.
    pub z: (Mm, Mm),
    /// How far the head is to the right of the foot.
    pub lean: Mm,
}

impl Tilt {
    /// A millimetre up the wall is a millimetre upright times this.
    pub fn steep(&self) -> f64 {
        (self.lean / (self.z.1 - self.z.0).max(1e-9)).hypotenuse(1.0)
    }

    /// A piece `depth` thick, square to the faces, in the middle of the wall: from one height to
    /// another and between two places along it.
    pub fn piece(&self, depth: Mm, (u0, u1): (Mm, Mm), (z0, z1): (Mm, Mm)) -> Rake {
        let half = depth.min(self.thickness) / 2.0 * self.steep();
        let ring = |z: Mm| {
            let v = -self.lean * (z - self.z.0) / (self.z.1 - self.z.0).max(1e-9);
            self.line.strip((v - half, v + half), u0, u1).0
        };
        Rake {
            foot: Profile::poly(ring(z0)),
            lean: Point2::default(),
            head: Some(ring(z1)),
            z0,
            z1,
        }
    }
}

/// A straight leaning wall less its holes, as pieces of the same kind.
pub fn less(whole: &Rake, holes: &[Rake]) -> Vec<Rake> {
    let edges = whole.edges();
    let n = edges.len();
    let side = |i: usize| {
        let (a, b) = (edges[i].0, edges[(i + 1) % n].0);
        (
            Point2::new(b.x - a.x, b.y - a.y),
            (b.x - a.x).hypotenuse(b.y - a.y),
        )
    };
    let longest = (0..n).map(side).max_by(|a, b| a.1.total_cmp(&b.1));
    let Some((d, l)) = longest.filter(|x| x.1 > 0.0 && !holes.is_empty()) else {
        return vec![whole.clone()];
    };
    let o = edges[0].0;
    let u = Point2::new(d.x / l, d.y / l);
    let left = Point2::new(-u.y, u.x);
    let from = |q: Point2| Point2::new(q.x - o.x, q.y - o.y);
    // a level cut as a box: along the wall and across it
    let cut = |r: &Rake, z: Mm| -> ((Mm, Mm), (Mm, Mm)) {
        let Profile::Polygon { outer, .. } = r.at(z) else {
            return ((0.0, 0.0), (0.0, 0.0));
        };
        let of = |v: Point2| {
            let all = outer.iter().map(|q| dot(from(*q), v));
            all.fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(x), b.max(x)))
        };
        (of(u), of(left))
    };
    let mut stops = vec![whole.z0, whole.z1];
    let ends = holes.iter().flat_map(|h| [h.z0, h.z1]);
    stops.extend(ends.filter(|z| *z > whole.z0 && *z < whole.z1));
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    let mut out = Vec::new();
    for w in stops.windows(2) {
        let (z0, z1) = (w[0], w[1]);
        let mid = (z0 + z1) / 2.0;
        let ((low, across0), (high, across1)) = (cut(whole, z0), cut(whole, z1));
        let mut gaps: Vec<(Mm, Mm)> = holes
            .iter()
            .filter(|h| h.z0 < mid && h.z1 > mid)
            .map(|h| cut(h, mid).0)
            .collect();
        gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut piece = |a: (Mm, Mm), b: (Mm, Mm)| {
            if b.0 - a.0 < 1e-3 && b.1 - a.1 < 1e-3 {
                return;
            }
            let ring = |(a, b): (Mm, Mm), (v0, v1): (Mm, Mm)| -> Vec<Point2> {
                let at = |(s, t): (Mm, Mm)| {
                    Point2::new(o.x + u.x * s + left.x * t, o.y + u.y * s + left.y * t)
                };
                [(a, v0), (b, v0), (b, v1), (a, v1)].map(at).to_vec()
            };
            out.push(Rake {
                foot: Profile::poly(ring((a.0, b.0.max(a.0)), across0)),
                lean: Point2::default(),
                head: Some(ring((a.1, b.1.max(a.1)), across1)),
                z0,
                z1,
            });
        };
        let mut at = (low.0, high.0);
        for g in gaps {
            piece(at, (g.0, g.0));
            at = (at.0.max(g.1), at.1.max(g.1));
        }
        piece(at, (low.1, high.1));
    }
    out
}
