// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `railing R11 round flight as guard`: a guard round a hole that leaves open where a stair arrives or starts, and
//! where a wall or another guard stands.

use super::elements::{Body, Draft, numbered};
use crate::math::Exact;
use crate::model::{Anchor, ElementData, Mm, Point2, Project, Stair, WallPath};

/// So near an edge a wall guards it: from its middle.
const WALL: Mm = 350.0;
/// What is lower is no guard.
const LOW: Mm = 850.0;
/// So far inside a hole a flight may end: a last tread is a part of the floor.
const INSIDE: Mm = 900.0;
/// Shorter pieces are left out.
const LEAST: Mm = 200.0;

/// An edge of a hole: its ends, its way and how long it is.
struct Edge {
    a: Point2,
    d: Point2,
    long: Mm,
}

impl Edge {
    fn of(a: Point2, b: Point2) -> Edge {
        let long = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
        let d = Point2::new((b.x - a.x) / long, (b.y - a.y) / long);
        Edge { a, d, long }
    }

    /// Along the edge and beside it.
    fn local(&self, q: Point2) -> (Mm, Mm) {
        let (x, y) = (q.x - self.a.x, q.y - self.a.y);
        (
            x * self.d.x + y * self.d.y,
            (x * self.d.y - y * self.d.x).abs(),
        )
    }

    fn at(&self, u: Mm) -> Point2 {
        Point2::new(self.a.x + self.d.x * u, self.a.y + self.d.y * u)
    }

    /// The part of the edge beside the stretch from `p` to `q`, if that runs along it no more than `near` off.
    fn beside(&self, p: Point2, q: Point2, near: Mm) -> Option<(Mm, Mm)> {
        let ((u0, v0), (u1, v1)) = (self.local(p), self.local(q));
        let level = (v0 - v1).abs() < 0.05 * (u1 - u0).abs();
        (level && v0.max(v1) <= near).then_some((u0.min(u1), u0.max(u1)))
    }
}

/// Across a flight where one steps on or off it.
type Step = (Point2, Point2);

/// The line on which one steps on a stair, and that on which one leaves it above.
fn steps(s: &Stair, (a, b): (Point2, Point2), rise: Mm) -> [Step; 2] {
    let e = Edge::of(a, b);
    let half = s.width / 2.0;
    let right = Point2::new(e.d.y, -e.d.x);
    let across = |ahead: Mm, beside: Mm| {
        let q = e.at(ahead);
        let side = |v: Mm| Point2::new(q.x + right.x * (beside + v), q.y + right.y * (beside + v));
        (side(-half), side(half))
    };
    let off = match &s.back {
        None => across(e.long, 0.0),
        Some(back) => {
            let risers = Stair::risers(rise, s.riser);
            let first = Stair::first(risers).max(2);
            let tread = e.long / (first - 1) as Mm;
            let end = e.long - (risers - first).saturating_sub(1) as Mm * tread;
            across(end, back.beside)
        }
    };
    [across(0.0, 0.0), off]
}

/// What is left of `0..long` without `cut`.
fn rest(long: Mm, mut cut: Vec<(Mm, Mm)>) -> Vec<(Mm, Mm)> {
    cut.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut out, mut from) = (Vec::new(), 0.0);
    for (a, b) in cut.into_iter().chain([(long, long)]) {
        if a.min(long) - from > LEAST {
            out.push((from, a.min(long)));
        }
        from = f64::max(from, b);
    }
    out
}

/// Takes out of the guards round holes what needs none.
pub(super) fn trim(p: &Project, names: &[String], levels: &[Mm], drafts: &mut Vec<Draft>) {
    let point = |a: &Anchor| p.grid.resolve(a);
    let mut new: Vec<(usize, Vec<(Point2, Point2)>)> = Vec::new();
    for (i, d) in drafts.iter().enumerate().filter(|(_, d)| d.round) {
        let Body::Ready(ElementData::Railing(r)) = &d.body else {
            continue;
        };
        let WallPath::Between { start, end } = &r.path else {
            continue;
        };
        let (Some(a), Some(b)) = (point(start), point(end)) else {
            continue;
        };
        let edge = Edge::of(a, b);
        let mut cut: Vec<(Mm, Mm)> = Vec::new();
        for (k, o) in numbered(drafts, d.level) {
            let (path, near) = match &o.body {
                Body::Ready(ElementData::Wall(w)) if w.height.is_none_or(|h| h > LOW) => {
                    (&w.path, WALL)
                }
                Body::Ready(ElementData::Railing(x)) if !o.round && x.foot.is_none() => {
                    (&x.path, WALL)
                }
                Body::Ready(ElementData::Stair(s)) => {
                    let (Some(a), Some(b)) = (point(&s.start), point(&s.end)) else {
                        continue;
                    };
                    let rise = levels.get(o.level + 1).map_or(0.0, |z| z - levels[o.level]);
                    let [on, _] = steps(s, (a, b), rise);
                    cut.extend(edge.beside(on.0, on.1, INSIDE));
                    continue;
                }
                _ => continue,
            };
            debug_assert!(k != i);
            if let Some(line) = p.wall_track(path).filter(|t| t.arc.is_none()) {
                let (q, r) = (line.at(0.0, 0.0).0, line.at(line.length(), 0.0).0);
                cut.extend(edge.beside(q, r, near));
            }
        }
        for o in drafts.iter().take_while(|o| o.level < d.level) {
            let Body::Ready(ElementData::Stair(s)) = &o.body else {
                continue;
            };
            let (Some(a), Some(b)) = (point(&s.start), point(&s.end)) else {
                continue;
            };
            if names.get(d.level) != Some(&s.to_level) {
                continue;
            }
            let [_, off] = steps(s, (a, b), levels[d.level] - levels[o.level]);
            cut.extend(edge.beside(off.0, off.1, INSIDE));
        }
        let left = rest(edge.long, cut);
        new.push((
            i,
            left.iter()
                .map(|(u, v)| (edge.at(*u), edge.at(*v)))
                .collect(),
        ));
    }
    for (i, left) in new.into_iter().rev() {
        let d = drafts.remove(i);
        let Body::Ready(ElementData::Railing(r)) = &d.body else {
            continue;
        };
        for (k, (a, b)) in left.iter().enumerate().rev() {
            let mut r = r.clone();
            let near = |q: &Point2| super::routes::anchor(p, *q);
            let (Some(start), Some(end)) = (near(a), near(b)) else {
                continue;
            };
            r.path = WallPath::Between { start, end };
            let name = match k {
                0 => d.name.clone(),
                _ => format!("{}.{}", d.name, k + 1),
            };
            drafts.insert(i, d.with(name, Body::Ready(ElementData::Railing(r))));
        }
    }
}
