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
