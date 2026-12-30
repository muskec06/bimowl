// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Containment of plan outlines, shared by the lint and the takeoff.

use bimowl_core::math::Exact;
use bimowl_core::model::{Mm, Point2};

/// Distances under this (mm) count as touching.
const TOUCH: Mm = 1.0;

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

fn cross(a: Point2, b: Point2) -> f64 {
    a.x * b.y - a.y * b.x
}

fn len(a: Point2) -> f64 {
    a.x.hypotenuse(a.y)
}

/// Whether `inner` lies in `outer`; edges may touch.
pub fn covers(outer: &[Point2], inner: &[Point2]) -> bool {
    inner
        .iter()
        .all(|p| on_edge(*p, outer) || inside(*p, outer))
}

fn on_edge(p: Point2, poly: &[Point2]) -> bool {
    let n = poly.len();
    (0..n).any(|i| {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let ab = sub(b, a);
        let l = len(ab);
        l > 0.0
            && (cross(ab, sub(p, a)) / l).abs() < TOUCH
            && (-1e-9..=1.0 + 1e-9).contains(&(dot(sub(p, a), ab) / (l * l)))
    })
}

/// The ring `d` within a polygon, its edges parallel to those of that; `None` where there is no room for it.
pub fn inset(ring: &[Point2], d: Mm) -> Option<Vec<Point2>> {
    let n = ring.len();
    if n < 3 {
        return None;
    }
    let turn = signed(ring).signum();
    let way = |a: Point2, b: Point2| {
        let long = (b.x - a.x).hypotenuse(b.y - a.y);
        ((b.x - a.x) / long, (b.y - a.y) / long)
    };
    let mut out = Vec::new();
    for k in 0..n {
        let (a, b, c) = (ring[(k + n - 1) % n], ring[k], ring[(k + 1) % n]);
        let (u, v) = (way(a, b), way(b, c));
        // both edges moved by d meet on the line that halves the corner
        let half = 1.0 + u.0 * v.0 + u.1 * v.1;
        if half < 0.05 {
            return None;
        }
        let to = (-(u.1 + v.1) * turn, (u.0 + v.0) * turn);
        out.push(Point2::new(b.x + to.0 * d / half, b.y + to.1 * d / half));
    }
    // no edge is turned round, and no corner is nearer to an edge than it should be
    let kept = (0..n).all(|k| {
        let (a, b) = (ring[k], ring[(k + 1) % n]);
        let (p, q) = (out[k], out[(k + 1) % n]);
        (b.x - a.x) * (q.x - p.x) + (b.y - a.y) * (q.y - p.y) > 1.0
    });
    let clear = |p: &Point2| {
        let edges = (0..n).map(|k| (ring[k], ring[(k + 1) % n]));
        inside(*p, ring) && edges.map(|(a, b)| away(*p, a, b)).all(|x| x > d - 0.5)
    };
    (kept && out.iter().all(clear)).then_some(out)
}

/// From a point to the nearest one of a line between two others.
fn away(p: Point2, a: Point2, b: Point2) -> Mm {
    let (x, y) = (b.x - a.x, b.y - a.y);
    let t = ((p.x - a.x) * x + (p.y - a.y) * y) / (x * x + y * y).max(f64::MIN_POSITIVE);
    let t = t.clamp(0.0, 1.0);
    (p.x - a.x - x * t).hypotenuse(p.y - a.y - y * t)
}

/// Strictly inside a polygon (points on the boundary are not inside).
pub fn inside(p: Point2, poly: &[Point2]) -> bool {
    // most points are nowhere near
    let (mut left, mut right, mut below, mut above) = (true, true, true, true);
    for q in poly {
        left &= p.x < q.x - TOUCH;
        right &= p.x > q.x + TOUCH;
        below &= p.y < q.y - TOUCH;
        above &= p.y > q.y + TOUCH;
    }
    if left || right || below || above {
        return false;
    }
    if on_edge(p, poly) {
        return false;
    }
    let n = poly.len();
    let mut c = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            c = !c;
        }
    }
    c
}

/// Area (mm²) two outlines have in common: the signed triangles from a corner of each, clipped
/// in pairs. Right for any simple polygon.
pub fn shared(a: &[Point2], b: &[Point2]) -> f64 {
    let fan = |v: &[Point2]| -> Vec<([Point2; 3], f64)> {
        let v = v.to_vec();
        (1..v.len().saturating_sub(1))
            .map(|i| {
                let (o, p, q) = (v[0], v[i], v[i + 1]);
                match signed(&[o, p, q]) {
                    s if s < 0.0 => ([o, q, p], -1.0),
                    _ => ([o, p, q], 1.0),
                }
            })
            .collect()
    };
    let others = fan(b);
    let mut sum = 0.0;
    for (t, s) in fan(a) {
        for (u, r) in &others {
            let mut poly = t.to_vec();
            for k in 0..3 {
                poly = left_of(&poly, u[k], u[(k + 1) % 3]);
            }
            sum += s * r * signed(&poly);
        }
    }
    sum.abs()
}

/// Area of a ring, above zero where it runs counter-clockwise.
pub fn signed(v: &[Point2]) -> f64 {
    let n = v.len();
    let two: f64 = (0..n)
        .map(|i| (v[i], v[(i + 1) % n]))
        .map(|(p, q)| p.x * q.y - q.x * p.y)
        .sum();
    two / 2.0
}

/// The part of a convex polygon on the left of the line from `a` to `b`.
pub(crate) fn left_of(v: &[Point2], a: Point2, b: Point2) -> Vec<Point2> {
    let side = |p: Point2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    let mut out = Vec::new();
    for i in 0..v.len() {
        let (p, q) = (v[i], v[(i + 1) % v.len()]);
        let (s, t) = (side(p), side(q));
        if s >= 0.0 {
            out.push(p);
        }
        if (s > 0.0 && t < 0.0) || (s < 0.0 && t > 0.0) {
            let k = s / (s - t);
            out.push(Point2::new(p.x + k * (q.x - p.x), p.y + k * (q.y - p.y)));
        }
    }
    out
}

/// What two convex polygons have in common, counter-clockwise; empty if nothing.
pub fn both(a: &[Point2], b: &[Point2]) -> Vec<Point2> {
    let up = |v: &[Point2]| -> Vec<Point2> {
        match signed(v) < 0.0 {
            true => v.iter().rev().copied().collect(),
            false => v.to_vec(),
        }
    };
    let (mut rest, b) = (up(a), up(b));
    for i in 0..b.len() {
        rest = left_of(&rest, b[i], b[(i + 1) % b.len()]);
    }
    rest
}

/// What is left of a convex polygon without another convex one, in convex pieces; both
/// counter-clockwise.
pub fn without(a: &[Point2], b: &[Point2]) -> Vec<Vec<Point2>> {
    let (mut rest, mut out) = (a.to_vec(), Vec::new());
    for i in 0..b.len() {
        let (p, q) = (b[i], b[(i + 1) % b.len()]);
        let off = left_of(&rest, q, p);
        if off.len() > 2 && signed(&off).abs() > 1.0 {
            out.push(off);
        }
        rest = left_of(&rest, p, q);
        if rest.len() < 3 || signed(&rest).abs() <= 1.0 {
            // they do not meet: whole, not in the pieces it was tried in
            return vec![a.to_vec()];
        }
    }
    out
}

/// Outer outlines of what the polygons cover together, counter-clockwise; courts inside are left
/// out. `None` if their edges run too close to each other to say.
pub fn union(polys: &[&[Point2]]) -> Option<Vec<Vec<Point2>>> {
    let turned = |p: &&[Point2]| {
        let mut p = p.to_vec();
        if area2(&p) < 0.0 {
            p.reverse();
        }
        p
    };
    let polys: Vec<Vec<Point2>> = polys.iter().map(turned).collect();
    let edges = |p: &[Point2]| -> Vec<(Point2, Point2)> {
        (0..p.len())
            .map(|i| (p[i], p[(i + 1) % p.len()]))
            .filter(|(a, b)| len(sub(*b, *a)) > TOUCH)
            .collect()
    };
    let all: Vec<_> = polys.iter().flat_map(|p| edges(p)).collect();
    let same = |a: Point2, b: Point2| len(sub(a, b)) < 2.0 * TOUCH;
    // every edge in pieces between the points where others meet it, without what lies inside
    let mut pieces: Vec<(Point2, Point2)> = Vec::new();
    for &(a, b) in &all {
        let (d, l) = (sub(b, a), len(sub(b, a)));
        let mut cuts = vec![0.0, 1.0];
        for &(c, e) in &all {
            let f = sub(e, c);
            let by = cross(d, f);
            if by.abs() > 1e-9 * l * len(f) {
                let (t, u) = (cross(sub(c, a), f) / by, cross(sub(c, a), d) / by);
                if (0.0..=1.0).contains(&t) && (-1e-9..=1.0 + 1e-9).contains(&u) {
                    cuts.push(t);
                }
            }
            for q in [c, e] {
                let t = dot(sub(q, a), d) / (l * l);
                if (cross(d, sub(q, a)) / l).abs() < TOUCH && (0.0..=1.0).contains(&t) {
                    cuts.push(t);
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup_by(|x, y| (*x - *y).abs() * l < TOUCH);
        let at = |t: f64| Point2::new(a.x + d.x * t, a.y + d.y * t);
        for w in cuts.windows(2) {
            let (p, q, mid) = (at(w[0]), at(w[1]), at((w[0] + w[1]) / 2.0));
            let known = pieces.iter().any(|(x, y)| same(*x, p) && same(*y, q));
            if !known && !polys.iter().any(|o| inside(mid, o)) {
                pieces.push((p, q));
            }
        }
    }
    // an edge two polygons share runs both ways
    let both = |(a, b): &(Point2, Point2)| pieces.iter().any(|(x, y)| same(*x, *b) && same(*y, *a));
    let mut left: Vec<_> = pieces.iter().filter(|e| !both(e)).copied().collect();
    let mut rings = Vec::new();
    while let Some((start, mut end)) = left.pop() {
        let mut ring = vec![start];
        while !same(end, start) {
            let from = sub(end, ring[ring.len() - 1]);
            // where rings touch in a point, the way farthest to the left stays on this one
            let turn = |(a, b): &(Point2, Point2)| {
                let to = sub(*b, *a);
                cross(from, to).arctangent2(dot(from, to))
            };
            let next = (0..left.len())
                .filter(|i| same(left[*i].0, end))
                .max_by(|i, j| turn(&left[*i]).total_cmp(&turn(&left[*j])))?;
            let (a, b) = left.swap_remove(next);
            ring.push(a);
            end = b;
        }
        if area2(&ring) > 0.0 {
            // corners only
            let n = ring.len();
            let bent = |i: &usize| {
                let (a, b) = (ring[(i + n - 1) % n], ring[(i + 1) % n]);
                let d = sub(b, a);
                (cross(d, sub(ring[*i], a)) / len(d).max(1.0)).abs() > 1e-6
            };
            rings.push((0..n).filter(bent).map(|i| ring[i]).collect());
        }
    }
    Some(rings)
}

/// Twice the area, positive counter-clockwise.
fn area2(p: &[Point2]) -> f64 {
    (0..p.len())
        .map(|i| cross(p[i], p[(i + 1) % p.len()]))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(a: Mm, b: Mm, c: Mm, d: Mm) -> Vec<Point2> {
        [(a, b), (c, b), (c, d), (a, d)]
            .map(|q| Point2::new(q.0, q.1))
            .to_vec()
    }

    #[test]
    fn what_does_not_meet_stays_whole() {
        let square = |x: f64| {
            [(0.0, 0.0), (900.0, 0.0), (900.0, 900.0), (0.0, 900.0)]
                .map(|(a, b)| Point2::new(a + x, b))
        };
        assert_eq!(
            without(&square(0.0), &square(2000.0)),
            [square(0.0).to_vec()]
        );
        assert_eq!(without(&square(0.0), &square(300.0)).len(), 1);
    }

    #[test]
    fn what_outlines_cover_together() {
        let sum = |p: &[Vec<Point2>]| {
            let of: Vec<&[Point2]> = p.iter().map(Vec::as_slice).collect();
            let mut r = union(&of).unwrap();
            r.sort_by_key(Vec::len);
            r.iter()
                .map(|r| (r.len(), area2(r) / 2.0))
                .collect::<Vec<_>>()
        };
        let one = rect(0.0, 0.0, 100.0, 100.0);
        assert_eq!(
            sum(&[one.clone(), one.clone()]),
            [(4, 1e4)],
            "the same twice"
        );
        let l = [rect(0.0, 0.0, 100.0, 50.0), rect(0.0, 50.0, 40.0, 100.0)];
        assert_eq!(sum(&l), [(6, 7000.0)], "side by side");
        let l = [rect(0.0, 0.0, 100.0, 50.0), rect(0.0, 0.0, 40.0, 100.0)];
        assert_eq!(sum(&l), [(6, 7000.0)], "one over the other");
        let x = [rect(0.0, 40.0, 100.0, 60.0), rect(40.0, 0.0, 60.0, 100.0)];
        assert_eq!(sum(&x), [(12, 3600.0)], "crossed");
        let two = [one.clone(), rect(200.0, 0.0, 300.0, 50.0)];
        assert_eq!(sum(&two), [(4, 5000.0), (4, 1e4)], "apart");
        assert_eq!(
            sum(&[one.clone(), rect(20.0, 20.0, 30.0, 30.0)]),
            [(4, 1e4)],
            "inside"
        );
        let mut back = one.clone();
        back.reverse();
        assert_eq!(
            sum(&[back, rect(100.0, 100.0, 200.0, 200.0)]).len(),
            2,
            "a corner"
        );
        let court = [
            rect(0.0, 0.0, 100.0, 20.0),
            rect(0.0, 80.0, 100.0, 100.0),
            rect(0.0, 0.0, 20.0, 100.0),
            rect(80.0, 0.0, 100.0, 100.0),
        ];
        assert_eq!(sum(&court), [(4, 1e4)], "round a court");
    }

    #[test]
    fn what_two_outlines_have_in_common() {
        let a = rect(0.0, 0.0, 100.0, 100.0);
        let mut b = rect(60.0, 20.0, 160.0, 60.0);
        assert_eq!(signed(&both(&a, &b)).abs(), 40.0 * 40.0);
        b.reverse();
        assert_eq!(signed(&both(&a, &b)).abs(), 40.0 * 40.0);
        let far = rect(300.0, 0.0, 400.0, 100.0);
        assert!(signed(&both(&a, &far)).abs() < 1e-9);
    }
}
