// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

//! The outline of bodies that lie against each other: a stair is made of many, and one sees only
//! the lines around them.

use bimowl_core::math::Exact;
use bimowl_core::model::Point2;

/// Lines closer than this lie on each other.
const NEAR: f64 = 0.5;
/// No line shorter than this is drawn.
const SHORT: f64 = 2.0;

/// Edges on one line: its way and a point of it, and along it those that go one way and the other.
struct Line {
    way: Point2,
    on: Point2,
    there: Vec<(f64, f64)>,
    back: Vec<(f64, f64)>,
}

/// The edges of `all` that no other of them lies against. The corners of each go the same way
/// round.
pub(crate) fn outline(all: &[Vec<Point2>]) -> Vec<(Point2, Point2)> {
    let mut lines: Vec<Line> = Vec::new();
    for ring in all {
        for (i, a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            let l = (b.x - a.x).hypotenuse(b.y - a.y);
            if l < SHORT {
                continue;
            }
            let way = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
            let on_it = |n: &Line| {
                let off = |q: &Point2| (q.x - n.on.x) * n.way.y - (q.y - n.on.y) * n.way.x;
                off(a).abs() < NEAR && off(&b).abs() < NEAR
            };
            let n = lines.iter().position(on_it).unwrap_or_else(|| {
                lines.push(Line {
                    way,
                    on: *a,
                    there: Vec::new(),
                    back: Vec::new(),
                });
                lines.len() - 1
            });
            let n = &mut lines[n];
            let at = |q: &Point2| q.x * n.way.x + q.y * n.way.y;
            let (s, e) = (at(a), at(&b));
            match s < e {
                true => n.there.push((s, e)),
                false => n.back.push((e, s)),
            }
        }
    }
    let mut out = Vec::new();
    for l in &lines {
        let from = l.on.x * l.way.x + l.on.y * l.way.y;
        let point = |s: f64| {
            let k = s - from;
            Point2::new(l.on.x + l.way.x * k, l.on.y + l.way.y * k)
        };
        let (a, b) = (joined(&l.there), joined(&l.back));
        let mut rest = less(&a, &b);
        rest.extend(less(&b, &a));
        for (s, e) in joined(&rest) {
            out.push((point(s), point(e)));
        }
    }
    out
}

/// The same lengths, those that touch as one.
fn joined(all: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut all = all.to_vec();
    all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (s, e) in all {
        match out.last_mut() {
            Some(l) if s <= l.1 + NEAR => l.1 = l.1.max(e),
            _ => out.push((s, e)),
        }
    }
    out
}

/// What of `a` is not in `b`; both are joined.
fn less(a: &[(f64, f64)], b: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for &(start, e) in a {
        let mut s = start;
        for &(from, to) in b.iter().filter(|x| x.1 > start && x.0 < e) {
            out.push((s, from));
            s = s.max(to);
        }
        out.push((s, e));
    }
    out.retain(|x| x.1 - x.0 > SHORT);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_lies_against_another_has_no_line() {
        let q = |x: f64, y: f64| Point2::new(x, y);
        let one = vec![q(0.0, 0.0), q(300.0, 0.0), q(300.0, 170.0), q(0.0, 170.0)];
        let next = vec![
            q(300.0, 0.0),
            q(600.0, 0.0),
            q(600.0, 340.0),
            q(300.0, 340.0),
        ];
        let all = outline(&[one, next]);
        let long: f64 = (all.iter())
            .map(|(a, b)| (b.x - a.x).hypotenuse(b.y - a.y))
            .sum();
        // the foot is one line, and of the joint only what is above the lower one is left
        assert_eq!(all.len(), 6, "{all:?}");
        assert!((long - 1880.0).abs() < 1.0, "{long}");
    }
}
