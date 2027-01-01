// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Curves of equal light through a net of points.

use bimowl_core::model::{Mm, Point2};
use std::collections::BTreeMap;

/// Even rows of points with the light there; none where nothing can stand.
#[derive(Debug, Clone, PartialEq)]
pub struct Net {
    pub corner: Point2,
    /// From one to the next, east and north.
    pub step: (Mm, Mm),
    pub across: usize,
    /// Row by row from the south.
    pub lux: Vec<Option<f64>>,
}

/// Lux one draws a curve for.
pub const ROUND: [f64; 17] = [
    5.0, 10.0, 20.0, 30.0, 50.0, 75.0, 100.0, 150.0, 200.0, 300.0, 400.0, 500.0, 750.0, 1000.0,
    1500.0, 2000.0, 3000.0,
];

/// The side of a cell: of the point it begins at, and whether it goes north.
type Side = (usize, usize, bool);

impl Net {
    pub fn at(&self, i: usize, j: usize) -> Point2 {
        let (x, y) = (i as f64 * self.step.0, j as f64 * self.step.1);
        Point2::new(self.corner.x + x, self.corner.y + y)
    }

    fn rows(&self) -> usize {
        self.lux.len() / self.across.max(1)
    }

    fn get(&self, i: usize, j: usize) -> Option<f64> {
        self.lux[j * self.across + i]
    }

    /// Where it is just `level` bright: lines, closed if they end where they begin.
    pub fn curves(&self, level: f64) -> Vec<Vec<Point2>> {
        let mut ways: BTreeMap<Side, Vec<Side>> = BTreeMap::new();
        for j in 1..self.rows() {
            for i in 1..self.across {
                let (a, b) = (i - 1, j - 1);
                let corners = [
                    self.get(a, b),
                    self.get(i, b),
                    self.get(i, j),
                    self.get(a, j),
                ];
                let [Some(sw), Some(se), Some(ne), Some(nw)] = corners else {
                    continue;
                };
                let over = [sw, se, ne, nw].map(|v| v >= level);
                let sides: [Side; 4] = [(a, b, false), (i, b, true), (a, j, false), (a, b, true)];
                let cut: Vec<usize> = (0..4).filter(|k| over[*k] != over[(k + 1) % 4]).collect();
                let pairs = match cut[..] {
                    [p, q] => vec![(p, q)],
                    // a saddle: the middle says which corners belong together
                    [_, _, _, _] => match ((sw + se + ne + nw) / 4.0 >= level) == over[0] {
                        true => vec![(0, 1), (2, 3)],
                        false => vec![(3, 0), (1, 2)],
                    },
                    _ => continue,
                };
                for (p, q) in pairs {
                    ways.entry(sides[p]).or_default().push(sides[q]);
                    ways.entry(sides[q]).or_default().push(sides[p]);
                }
            }
        }
        let place = |(i, j, north): Side| {
            let (k, l) = if north { (i, j + 1) } else { (i + 1, j) };
            let (a, b) = (self.at(i, j), self.at(k, l));
            let (u, v) = (
                self.get(i, j).unwrap_or(level),
                self.get(k, l).unwrap_or(level),
            );
            let t = if u == v { 0.5 } else { (level - u) / (v - u) };
            Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
        };
        let mut out = Vec::new();
        // those with ends first, then the closed ones
        while let Some(start) = (ways.iter().find(|w| w.1.len() == 1))
            .or_else(|| ways.iter().next())
            .map(|w| *w.0)
        {
            let (mut at, mut line) = (start, vec![place(start)]);
            while let Some(next) = ways.get(&at).and_then(|w| w.first().copied()) {
                for (from, to) in [(at, next), (next, at)] {
                    if let Some(w) = ways.get_mut(&from) {
                        if let Some(k) = w.iter().position(|x| *x == to) {
                            w.remove(k);
                        }
                        if w.is_empty() {
                            ways.remove(&from);
                        }
                    }
                }
                at = next;
                line.push(place(at));
            }
            out.push(line);
        }
        out
    }

    /// The round numbers with a curve in here, so many that one can read them.
    pub fn levels(&self) -> Vec<f64> {
        self.within(&ROUND)
    }

    /// Those of the numbers that have a curve in here.
    pub fn within(&self, round: &[f64]) -> Vec<f64> {
        let all = || self.lux.iter().flatten().copied();
        let (low, high) = (
            all().fold(f64::INFINITY, f64::min),
            all().fold(0.0, f64::max),
        );
        round
            .iter()
            .copied()
            .filter(|v| *v > low && *v < high)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::math::Exact;

    /// A hill of light: rings round its top, open lines where they leave the net.
    #[test]
    fn rings_round_a_hill() {
        let n = 41;
        let far = |i: usize, j: usize| (i as f64 - 20.0).hypotenuse(j as f64 - 20.0) * 100.0;
        let lux = (0..n * n).map(|k| Some(3000.0 - far(k % n, k / n)));
        let mut net = Net {
            corner: Point2::new(-2000.0, -2000.0),
            step: (100.0, 100.0),
            across: n,
            lux: lux.collect(),
        };
        let ring = net.curves(1500.0);
        assert_eq!(ring.len(), 1);
        assert_eq!(ring[0].first(), ring[0].last());
        for q in &ring[0] {
            assert!((q.x.hypotenuse(q.y) - 1500.0).abs() < 5.0, "{q:?}");
        }
        // farther than the sides, nearer than the corners
        assert_eq!(net.curves(600.0).len(), 4);
        // where nothing is known the line ends
        net.lux[20 * n + 35] = None;
        let ring = net.curves(1500.0);
        assert!(ring.len() == 1 && ring[0].first() != ring[0].last());
        assert_eq!(
            net.levels(),
            [200.0, 300.0, 400.0, 500.0, 750.0, 1000.0, 1500.0, 2000.0]
        );
    }
}
