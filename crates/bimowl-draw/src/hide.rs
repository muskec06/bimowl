// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What stands in front of a line of an elevation (D-219). The sides of a body that look at the
//! viewer are flat pieces with a depth at every point; a line is drawn as far as none of them is
//! nearer than it.

use bimowl_core::math::Exact;
use bimowl_core::model::Point2;
use std::collections::BTreeMap;

/// Nearer by this much hides (mm): a window in its wall is not behind it.
const NEAR: f64 = 1.0;
/// Closer to the edge of what hides than this a line belongs to both.
const EDGE: f64 = 0.5;
/// How far beside a line it is looked whether something hides it.
const BESIDE: f64 = 1.0;
/// A part of a line shorter than this is a leftover (mm).
const REST: f64 = 10.0;
/// Width of the strips the pieces are sorted into.
const STRIP: f64 = 2000.0;

/// A flat piece as it is seen: its outline (x along the sheet, y up) and how far off it is.
pub(crate) struct Side {
    /// What it belongs to; it does not hide its own lines.
    pub of: usize,
    /// A rail or a beam only knows how far off it is.
    pub hides: bool,
    ring: Vec<Point2>,
    /// Depth is `d.0 + d.1 x + d.2 y`.
    d: (f64, f64, f64),
}

fn cross(o: Point2, a: Point2, b: Point2) -> f64 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

impl Side {
    /// From corners in order with the depth of each; `None` for one seen edge-on.
    pub fn new(of: usize, corners: &[(Point2, f64)]) -> Option<Side> {
        let n = corners.len();
        // the largest triangle on the first corner tells the plane best
        let (o, d0) = *corners.first()?;
        let mut best = (1.0, (d0, 0.0, 0.0));
        let mut found = false;
        for i in 1..n {
            for j in i + 1..n {
                let ((a, da), (b, db)) = (corners[i], corners[j]);
                let c = cross(o, a, b);
                if c.abs() > best.0 {
                    let (u, v) = (da - d0, db - d0);
                    let kx = (u * (b.y - o.y) - v * (a.y - o.y)) / c;
                    let ky = (v * (a.x - o.x) - u * (b.x - o.x)) / c;
                    best = (c.abs(), (d0 - kx * o.x - ky * o.y, kx, ky));
                    found = true;
                }
            }
        }
        let ring = corners.iter().map(|c| c.0).collect();
        found.then_some(Side {
            of,
            hides: true,
            ring,
            d: best.1,
        })
    }

    pub fn depth(&self, q: Point2) -> f64 {
        self.d.0 + self.d.1 * q.x + self.d.2 * q.y
    }

    fn edges(&self) -> impl Iterator<Item = (Point2, Point2)> + '_ {
        let n = self.ring.len();
        (0..n).map(move |i| (self.ring[i], self.ring[(i + 1) % n]))
    }

    /// Inside, and not on the edge.
    pub fn holds(&self, q: Point2, edge: f64) -> bool {
        let mut inside = false;
        for (a, b) in self.edges() {
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let len = dx.hypotenuse(dy);
            if len > 1e-6 {
                let t = ((q.x - a.x) * dx + (q.y - a.y) * dy) / (len * len);
                let t = t.clamp(0.0, 1.0);
                let off = (q.x - a.x - dx * t).hypotenuse(q.y - a.y - dy * t);
                if off < edge.abs() {
                    return edge < 0.0;
                }
            }
            if (a.y > q.y) != (b.y > q.y) && q.x < a.x + dx * (q.y - a.y) / dy {
                inside = !inside;
            }
        }
        inside
    }

    fn span(&self) -> (f64, f64) {
        let xs = self.ring.iter().map(|q| q.x);
        xs.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
    }

    /// The parts of a line before this piece's edges cross it, as places from 0 to 1.
    fn crossings(&self, a: Point2, b: Point2) -> Vec<f64> {
        let mut out = vec![0.0, 1.0];
        for (p, q) in self.edges() {
            let (c, d) = (cross(p, q, a), cross(p, q, b));
            if (c > 0.0) != (d > 0.0) && (c - d).abs() > 1e-9 {
                out.push(c / (c - d));
            }
        }
        out.sort_by(f64::total_cmp);
        out
    }
}

/// All pieces that hide, by strips of the sheet.
#[derive(Default)]
pub(crate) struct Sides {
    all: Vec<Side>,
    strips: BTreeMap<i64, Vec<usize>>,
    own: BTreeMap<usize, Vec<usize>>,
}

impl Sides {
    pub fn push(&mut self, side: Side) {
        let (a, b) = side.span();
        let i = self.all.len();
        for k in strip(a)..=strip(b) {
            self.strips.entry(k).or_default().push(i);
        }
        self.own.entry(side.of).or_default().push(i);
        self.all.push(side);
    }

    /// How far off the thing `of` is at `q`; `None` where it has no piece.
    pub fn at(&self, of: usize, q: Point2) -> Option<f64> {
        let own = self.own.get(&of)?.iter().map(|i| &self.all[*i]);
        let on = own.filter(|s| s.holds(q, -EDGE));
        on.map(|s| s.depth(q)).reduce(f64::min)
    }

    /// The parts of a line that nothing nearer hides. `far` is how far off its point is.
    pub fn free(
        &self,
        of: usize,
        (a, b): (Point2, Point2),
        far: &dyn Fn(Point2) -> f64,
    ) -> Vec<(Point2, Point2)> {
        let at = |t: f64| Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
        let mut near: Vec<usize> = (strip(a.x.min(b.x))..=strip(a.x.max(b.x)))
            .filter_map(|k| self.strips.get(&k))
            .flatten()
            .copied()
            .collect();
        near.sort_unstable();
        near.dedup();
        let long = (b.x - a.x).hypotenuse(b.y - a.y);
        if long < 1.0 {
            return Vec::new();
        }
        // a line where two pieces meet is behind them when both of its sides are
        let to = Point2::new((a.y - b.y) / long * BESIDE, (b.x - a.x) / long * BESIDE);
        let [left, right] = [1.0, -1.0].map(|k| {
            let by = |q: Point2| Point2::new(q.x + to.x * k, q.y + to.y * k);
            let mut hidden: Vec<(f64, f64)> = Vec::new();
            for s in near.iter().map(|i| &self.all[*i]) {
                if s.of == of || !s.hides {
                    continue;
                }
                for w in s.crossings(by(a), by(b)).windows(2) {
                    if w[1] - w[0] < 1e-9 || !s.holds(by(at((w[0] + w[1]) / 2.0)), EDGE) {
                        continue;
                    }
                    // how much nearer it is at both ends of this part
                    let inner = [0.001, 0.999].map(|k| w[0] + (w[1] - w[0]) * k);
                    let gap = inner.map(|t| far(at(t)) - s.depth(at(t)) - NEAR);
                    let (mut t0, mut t1) = (w[0], w[1]);
                    match gap.map(|x| x > 0.0) {
                        [true, true] => {}
                        [false, false] => continue,
                        [first, _] => {
                            let t = inner[0] + (inner[1] - inner[0]) * gap[0] / (gap[0] - gap[1]);
                            *(if first { &mut t1 } else { &mut t0 }) = t;
                        }
                    }
                    hidden.push((t0, t1));
                }
            }
            joined(hidden)
        });
        let mut out = Vec::new();
        let mut from = 0.0;
        let mut free = |t0: f64, t1: f64| {
            // what is left of a line where one thing ends and the next begins is none
            if (t1 - t0) * long > REST || (t0, t1) == (0.0, 1.0) {
                out.push((at(t0), at(t1)));
            }
        };
        for (t0, t1) in both(&left, &right) {
            free(from, t0);
            from = f64::max(from, t1);
        }
        free(from, 1.0);
        out
    }
}

/// Stretches in order, those that touch made one.
fn joined(mut all: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    all.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (a, b) in all {
        match out.last_mut() {
            Some(x) if a <= x.1 + 1e-9 => x.1 = x.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

/// What is in both.
fn both(x: &[(f64, f64)], y: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let all = x.iter().flat_map(|a| {
        let on = y.iter().map(move |b| (a.0.max(b.0), a.1.min(b.1)));
        on.filter(|c| c.1 > c.0)
    });
    joined(all.collect())
}

fn strip(x: f64) -> i64 {
    (x / STRIP).floor() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point2 {
        Point2::new(x, y)
    }

    /// A slope that comes down towards us: 4000 off at its foot, 8000 off at 4000 up.
    fn slope() -> Sides {
        let mut all = Sides::default();
        let ring = [
            (p(0.0, 0.0), 4000.0),
            (p(9000.0, 0.0), 4000.0),
            (p(9000.0, 4000.0), 8000.0),
            (p(0.0, 4000.0), 8000.0),
        ];
        all.push(Side::new(7, &ring).unwrap());
        all
    }

    #[test]
    fn a_slope_hides_what_is_behind_it() {
        let all = slope();
        assert_eq!(all.at(7, p(100.0, 1000.0)), Some(5000.0));
        // a wall 6000 off: seen from where the slope is as far off as it, 2000 up
        let line = (p(3000.0, 0.0), p(3000.0, 5000.0));
        let free = all.free(1, line, &|_| 6000.0);
        assert_eq!(free.len(), 1, "{free:?}");
        let (a, b) = free[0];
        assert!((a.y - 1999.0).abs() < 0.1 && b.y == 5000.0, "{free:?}");
        // its own lines stay, and so does what is in front
        assert_eq!(all.free(7, line, &|_| 9000.0), [line]);
        assert_eq!(all.free(1, line, &|_| 3000.0), [line]);
        // a line past both ends
        let line = (p(-1000.0, 1000.0), p(10000.0, 1000.0));
        let free = all.free(1, line, &|_| 9000.0);
        assert_eq!(free.len(), 2, "{free:?}");
        assert!((free[0].1.x, free[1].0.x) == (0.0, 9000.0), "{free:?}");
    }

    #[test]
    fn a_line_between_two_that_hide_is_hidden() {
        let mut all = Sides::default();
        for (of, z0, z1) in [(1, 0.0, 2800.0), (2, 2800.0, 3000.0)] {
            let ring = [(0.0, z0), (5000.0, z0), (5000.0, z1), (0.0, z1)];
            all.push(Side::new(of, &ring.map(|(x, y)| (p(x, y), 1000.0))).unwrap());
        }
        let line = (p(1000.0, 2800.0), p(2000.0, 2800.0));
        assert!(all.free(3, line, &|_| 5000.0).is_empty());
        // both of them draw it where they meet
        assert_eq!(all.free(1, line, &|_| 1000.0), [line]);
    }

    #[test]
    fn a_line_on_the_edge_belongs_to_both() {
        let line = (p(0.0, 0.0), p(9000.0, 0.0));
        assert_eq!(slope().free(1, line, &|_| 9000.0), [line]);
    }
}
