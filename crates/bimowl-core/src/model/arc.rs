// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Circular arcs in plan (D-084). An outline is a ring of points everywhere; an arc in it is a
//! run of short chords that encloses exactly the area of the true arc, so whoever only knows
//! polygons (clash, loads, quantities) works with the right area. [`Arc`] keeps the true curve
//! for the writers that can say it (IFC, DXF).

use super::{Mm, Point2};
use crate::math::Exact;

/// Largest distance between the true arc and its chords.
const SAG: Mm = 10.0;
/// Largest turn of one chord, in degrees.
const TURN: f64 = 10.0;

/// An arc edge of an outline: the points `from` ..= `from + steps` of it (the last one may be the
/// first point again) follow it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArcEdge {
    pub from: usize,
    pub steps: usize,
    /// How far the middle of the arc is outside the straight edge; negative: inside.
    pub rise: Mm,
}

/// A true arc from `a` over `mid`, its middle, to `b`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc {
    pub a: Point2,
    pub mid: Point2,
    pub b: Point2,
    pub steps: usize,
}

fn dist(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).hypotenuse(a.y - b.y)
}

/// A ring edge in the words of a writer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Edge {
    /// To the next ring point.
    Line,
    /// Over the point in the middle; the ring points on the way are left out.
    Arc(Point2),
}

impl Arc {
    /// From `a` to `b` with the middle `rise` to the right of the straight way.
    pub fn new(a: Point2, b: Point2, rise: Mm) -> Self {
        let c = dist(a, b).max(1e-9);
        let (ux, uy) = ((b.x - a.x) / c, (b.y - a.y) / c);
        let mid = Point2::new((a.x + b.x) / 2.0 + uy * rise, (a.y + b.y) / 2.0 - ux * rise);
        Self::through(a, mid, b)
    }

    pub fn through(a: Point2, mid: Point2, b: Point2) -> Self {
        let mut arc = Self {
            a,
            mid,
            b,
            steps: 1,
        };
        if arc.rise().abs() > 1e-6 {
            let turn = arc.turn().abs();
            let sag = 2.0 * (1.0 - SAG / arc.radius()).max(-1.0).arccosine();
            let one = sag.min(TURN.to_radians());
            arc.steps = ((turn / one - 1e-9).ceil() as usize).max(2);
        }
        arc
    }

    /// Of the middle over the straight way; positive to the right of it.
    pub fn rise(&self) -> Mm {
        let c = dist(self.a, self.b).max(1e-9);
        let (ux, uy) = ((self.b.x - self.a.x) / c, (self.b.y - self.a.y) / c);
        (self.mid.x - self.a.x) * uy - (self.mid.y - self.a.y) * ux
    }

    pub fn radius(&self) -> Mm {
        let (c, h) = (dist(self.a, self.b), self.rise().abs());
        (c * c / 4.0 + h * h) / (2.0 * h)
    }

    /// Signed angle in radians, positive counter-clockwise.
    pub fn turn(&self) -> f64 {
        4.0 * (2.0 * self.rise()).arctangent2(dist(self.a, self.b))
    }

    pub fn length(&self) -> Mm {
        self.radius() * self.turn().abs()
    }

    pub fn center(&self) -> Point2 {
        let k = self.radius() / self.rise().abs();
        let m = Point2::new((self.a.x + self.b.x) / 2.0, (self.a.y + self.b.y) / 2.0);
        Point2::new(
            self.mid.x + (m.x - self.mid.x) * k,
            self.mid.y + (m.y - self.mid.y) * k,
        )
    }

    /// The points between `a` and `b`: evenly turned, a hair outside the arc, so that the area
    /// under the chords is that under the arc.
    pub fn between(&self) -> Vec<Point2> {
        if self.steps < 2 {
            return Vec::new();
        }
        let (o, one) = (self.center(), self.turn() / self.steps as f64);
        // sin(one)/2 (2 r r' + (n-2) r'^2) = r^2 turn / 2, for r' = x r
        let k = self.turn() / one.sine();
        let m = self.steps as f64 - 2.0;
        let x = if m == 0.0 {
            k / 2.0
        } else {
            ((1.0 + m * k).sqrt() - 1.0) / m
        };
        let (dx, dy) = ((self.a.x - o.x) * x, (self.a.y - o.y) * x);
        (1..self.steps)
            .map(|i| {
                let (s, c) = (one * i as f64).sine_cosine();
                Point2::new(o.x + dx * c - dy * s, o.y + dx * s + dy * c)
            })
            .collect()
    }

    /// Length of the chords.
    pub fn chords(&self) -> Mm {
        let mut last = self.a;
        let mut sum = 0.0;
        for q in self.between().into_iter().chain([self.b]) {
            sum += dist(last, q);
            last = q;
        }
        sum
    }

    /// The points of `ring` that are ends of an edge, each with the edge that leaves it. An arc
    /// of `arcs` whose chords are all in the ring, in either direction, is one edge.
    pub fn edges(ring: &[Point2], arcs: &[Arc]) -> Vec<(Point2, Edge)> {
        let n = ring.len();
        let mut leaves = vec![Some(Edge::Line); n];
        for arc in arcs.iter().filter(|a| a.steps > 1 && a.steps < n) {
            let mut run = vec![arc.a];
            run.extend(arc.between());
            run.push(arc.b);
            for _ in 0..2 {
                let fits = |i: &usize| {
                    run.iter()
                        .enumerate()
                        .all(|(k, q)| dist(ring[(i + k) % n], *q) < 0.01)
                };
                if let Some(i) = (0..n).find(fits) {
                    leaves[i] = Some(Edge::Arc(arc.mid));
                    (1..arc.steps).for_each(|k| leaves[(i + k) % n] = None);
                    break;
                }
                run.reverse();
            }
        }
        // begin at a point that is one
        let from = leaves.iter().position(Option::is_some).unwrap_or(0);
        (0..n)
            .map(|k| (from + k) % n)
            .filter_map(|i| leaves[i].map(|e| (ring[i], e)))
            .collect()
    }
}

/// The line a wall or railing follows: straight or one arc. Places on it are told by `u`, the way
/// from `a`, and `v`, the distance to the left of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Track {
    pub a: Point2,
    pub b: Point2,
    pub arc: Option<Arc>,
}

impl Track {
    pub fn line(a: Point2, b: Point2) -> Self {
        Self { a, b, arc: None }
    }

    /// From `a` to `b`, its middle `rise` to the right of the straight way.
    pub fn bow(a: Point2, b: Point2, rise: Mm) -> Self {
        let arc = Arc::new(a, b, rise);
        Self {
            a,
            b,
            arc: (arc.steps > 1).then_some(arc),
        }
    }

    pub fn length(&self) -> Mm {
        self.arc.map_or(dist(self.a, self.b), |x| x.length())
    }

    /// The place `u` along and `v` to the left, and the direction there.
    pub fn at(&self, u: Mm, v: Mm) -> (Point2, Point2) {
        let Some(arc) = self.arc else {
            let l = dist(self.a, self.b).max(1e-9);
            let d = Point2::new((self.b.x - self.a.x) / l, (self.b.y - self.a.y) / l);
            let q = Point2::new(self.a.x + d.x * u - d.y * v, self.a.y + d.y * u + d.x * v);
            return (q, d);
        };
        let (o, r, way) = (arc.center(), arc.radius(), arc.turn().signum());
        let (s, c) = (way * u / r).sine_cosine();
        let out = Point2::new((self.a.x - o.x) / r, (self.a.y - o.y) / r);
        let out = Point2::new(out.x * c - out.y * s, out.x * s + out.y * c);
        // left of a way round to the left is inwards
        let r = r - way * v;
        let q = Point2::new(o.x + out.x * r, o.y + out.y * r);
        (q, Point2::new(-out.y * way, out.x * way))
    }

    /// As [`Track::at`] for many places on one line, without the direction.
    pub fn places(&self) -> impl Fn(Mm, Mm) -> Point2 + '_ {
        let (_, d) = self.at(0.0, 0.0);
        let round = self.arc.is_some();
        move |u, v| match round {
            true => self.at(u, v).0,
            false => Point2::new(self.a.x + d.x * u - d.y * v, self.a.y + d.y * u + d.x * v),
        }
    }

    /// `u` and `v` of a point.
    pub fn local(&self, p: Point2) -> (Mm, Mm) {
        let Some(arc) = self.arc else {
            let (o, d) = self.at(0.0, 0.0);
            let q = Point2::new(p.x - o.x, p.y - o.y);
            return (q.x * d.x + q.y * d.y, q.y * d.x - q.x * d.y);
        };
        let (o, r, way) = (arc.center(), arc.radius(), arc.turn().signum());
        let (m, q) = (
            Point2::new(arc.mid.x - o.x, arc.mid.y - o.y),
            Point2::new(p.x - o.x, p.y - o.y),
        );
        // from the middle, so that the ends are far from the jump
        let turn = (m.x * q.y - m.y * q.x).arctangent2(m.x * q.x + m.y * q.y);
        let u = arc.length() / 2.0 + way * turn * r;
        (u, way * (r - q.x.hypotenuse(q.y)))
    }

    /// The stretch `u0..u1` moved `v` to the left; chords even for all `v`.
    fn side(&self, v: Mm, u0: Mm, u1: Mm) -> Option<Arc> {
        self.arc?;
        let of = |v: Mm| {
            let q = [u0, (u0 + u1) / 2.0, u1].map(|u| self.at(u, v).0);
            Arc::through(q[0], q[1], q[2])
        };
        Some(Arc {
            steps: of(0.0).steps,
            ..of(v)
        })
    }

    /// The strip `u0..u1` between `right` and `left` of the line, as a ring round to the left,
    /// and the true arcs in it.
    pub fn strip(&self, (right, left): (Mm, Mm), u0: Mm, u1: Mm) -> (Vec<Point2>, Vec<Arc>) {
        let mut ring = Vec::new();
        let mut arcs = Vec::new();
        for (v, back) in [(right, false), (left, true)] {
            let mut side = vec![self.at(u0, v).0];
            if let Some(arc) = self.side(v, u0, u1) {
                side.extend(arc.between());
                arcs.push(arc);
            }
            side.push(self.at(u1, v).0);
            if back {
                side.reverse();
            }
            ring.extend(side);
        }
        (ring, arcs)
    }

    /// The line itself as points: its ends and those of its chords.
    pub fn points(&self) -> Vec<Point2> {
        let mut v = vec![self.a];
        v.extend(self.arc.iter().flat_map(Arc::between));
        v.push(self.b);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(v: &[Point2]) -> f64 {
        (0..v.len())
            .map(|i| (v[i], v[(i + 1) % v.len()]))
            .map(|(a, b)| (a.x * b.y - b.x * a.y) / 2.0)
            .sum()
    }

    #[test]
    fn chords_keep_the_area_of_the_arc() {
        let (a, b) = (Point2::new(0.0, 0.0), Point2::new(8000.0, 0.0));
        // a half circle of radius 4 m, a flat arc and one of more than half a circle
        for rise in [4000.0, 500.0, 7000.0, -1500.0] {
            let arc = Arc::new(a, b, rise);
            let (r, t) = (arc.radius(), arc.turn());
            let want = r * r * (t - t.sine()) / 2.0;
            let mut ring = vec![a];
            ring.extend(arc.between());
            ring.push(b);
            assert!((area(&ring) - want).abs() < 1.0, "{rise}: {want}");
            let far = |q: &Point2| (dist(*q, arc.center()) - r).abs();
            assert!(ring.iter().all(|q| far(q) < SAG), "{rise}");
        }
        let half = Arc::new(a, b, 4000.0);
        assert!((half.length() - 4000.0 * std::f64::consts::PI).abs() < 1e-6);
        assert!((half.mid.y + 4000.0).abs() < 1e-9);
    }

    #[test]
    fn edges_find_the_arc_either_way() {
        let (a, b) = (Point2::new(0.0, 0.0), Point2::new(8000.0, 0.0));
        let arc = Arc::new(a, b, 2000.0);
        let mut ring = arc.between();
        ring.extend([b, Point2::new(8000.0, 5000.0), Point2::new(0.0, 5000.0), a]);
        for _ in 0..2 {
            let e = Arc::edges(&ring, &[arc]);
            assert_eq!(e.len(), 4);
            let round = |x: &&(Point2, Edge)| x.1 == Edge::Arc(arc.mid);
            assert_eq!(e.iter().filter(round).count(), 1);
            ring.reverse();
        }
    }

    #[test]
    fn a_track_measures_along_the_arc() {
        let (a, b) = (Point2::new(0.0, 0.0), Point2::new(8000.0, 0.0));
        for rise in [4000.0, 900.0, -900.0, 6000.0, 0.0] {
            let t = Track::bow(a, b, rise);
            let l = t.length();
            assert!(dist(t.at(0.0, 0.0).0, a) < 1e-6 && dist(t.at(l, 0.0).0, b) < 1e-6);
            for (u, v) in [
                (100.0, 50.0),
                (l - 10.0, -80.0),
                (-60.0, 0.0),
                (l + 60.0, 9.0),
            ] {
                let (x, y) = t.local(t.at(u, v).0);
                assert!(
                    (x - u).abs() < 1e-6 && (y - v).abs() < 1e-6,
                    "{rise} {u} {v}"
                );
            }
            let (ring, arcs) = t.strip((-100.0, 100.0), 0.0, l);
            assert!((area(&ring) - 200.0 * l).abs() < 1.0, "{rise}");
            assert_eq!(arcs.len(), if rise == 0.0 { 0 } else { 2 });
        }
        // the middle is to the right of the way
        let (mid, d) = Track::bow(a, b, 1000.0).at(Track::bow(a, b, 1000.0).length() / 2.0, 0.0);
        assert!((mid.y + 1000.0).abs() < 1e-6 && d.x > 0.999);
    }
}
