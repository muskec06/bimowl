// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Structural grid: named axes and references to their intersections.

use super::{Mm, Point2};
use crate::math::Exact;
use std::fmt;

/// Which set an axis belongs to. An `X` axis is a line `x = position` (named A, B, …);
/// a `Y` axis is a line `y = position` (named 1, 2, …).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisDir {
    X,
    Y,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Axis {
    pub name: String,
    pub position: Mm,
}

/// Named axes in x and y. Axis names are unique across both sets.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Grid {
    pub x: Vec<Axis>,
    pub y: Vec<Axis>,
    /// Parts of the building at an angle, each with axes of its own.
    pub turned: Vec<Turned>,
}

/// Axes at an angle: positions count from `at`, along directions turned to the left.
#[derive(Debug, Clone, PartialEq)]
pub struct Turned {
    pub at: Point2,
    pub degrees: f64,
    pub x: Vec<Axis>,
    pub y: Vec<Axis>,
}

impl Turned {
    /// From the axes' own coordinates to the plan.
    pub fn place(&self, q: Point2) -> Point2 {
        let d = self.turn(q);
        Point2::new(self.at.x + d.x, self.at.y + d.y)
    }

    /// From the plan to the axes' own coordinates.
    pub fn local(&self, q: Point2) -> Point2 {
        let t = self.degrees.to_radians();
        let (s, c) = (t.sine(), t.cosine());
        let (x, y) = (q.x - self.at.x, q.y - self.at.y);
        Point2::new(x * c + y * s, y * c - x * s)
    }

    /// A direction along the axes, in the plan.
    pub fn turn(&self, q: Point2) -> Point2 {
        let t = self.degrees.to_radians();
        let (s, c) = (t.sine(), t.cosine());
        Point2::new(q.x * c - q.y * s, q.x * s + q.y * c)
    }
}

/// Intersection of an x axis and a y axis, written `A/1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridRef {
    pub x: String,
    pub y: String,
}

impl GridRef {
    pub fn new(x: impl Into<String>, y: impl Into<String>) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
        }
    }

    /// Parses `A/1`. Returns `None` unless there are exactly two non-empty parts.
    pub fn parse(s: &str) -> Option<Self> {
        let (x, y) = s.split_once('/')?;
        let (x, y) = (x.trim(), y.trim());
        (!x.is_empty() && !y.is_empty() && !y.contains('/')).then(|| Self::new(x, y))
    }

    /// Name used in element IDs, where `/` separates path parts: `A/1` → `A-1`.
    pub fn id_name(&self) -> String {
        format!("{}-{}", self.x, self.y)
    }
}

impl fmt::Display for GridRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.x, self.y)
    }
}

/// A grid reference plus an optional plan offset from it (interior partitions, shafts).
#[derive(Debug, Clone, PartialEq)]
pub struct Anchor {
    pub grid: GridRef,
    pub dx: Mm,
    pub dy: Mm,
}

impl Anchor {
    pub fn at(grid: GridRef) -> Self {
        Self {
            grid,
            dx: 0.0,
            dy: 0.0,
        }
    }

    pub fn offset(mut self, dx: Mm, dy: Mm) -> Self {
        self.dx = dx;
        self.dy = dy;
        self
    }
}

impl From<GridRef> for Anchor {
    fn from(grid: GridRef) -> Self {
        Self::at(grid)
    }
}

impl Grid {
    /// Looks an axis up by name in either set.
    pub fn axis(&self, name: &str) -> Option<(AxisDir, &Axis)> {
        let of = |d, v: &'_ [Axis]| v.iter().position(|a| a.name == name).map(|i| (d, i));
        for (x, y) in self.families() {
            if let Some((d, i)) = of(AxisDir::X, x).or_else(|| of(AxisDir::Y, y)) {
                return Some((d, if d == AxisDir::X { &x[i] } else { &y[i] }));
            }
        }
        None
    }

    /// The axes of the building, then those of each part at an angle.
    fn families(&self) -> impl Iterator<Item = (&[Axis], &[Axis])> {
        let own = std::iter::once((self.x.as_slice(), self.y.as_slice()));
        own.chain(self.turned.iter().map(|t| (t.x.as_slice(), t.y.as_slice())))
    }

    /// The part at an angle an axis belongs to.
    pub fn part(&self, name: &str) -> Option<&Turned> {
        let is = |a: &Axis| a.name == name;
        self.turned.iter().find(|t| t.x.iter().chain(&t.y).any(is))
    }

    /// The axes of one direction that go together with the axis `name`.
    pub fn beside(&self, name: &str, d: AxisDir) -> &[Axis] {
        let (x, y) = match self.part(name) {
            Some(t) => (&t.x, &t.y),
            None => (&self.x, &self.y),
        };
        match d {
            AxisDir::X => x,
            AxisDir::Y => y,
        }
    }

    /// How far an axis is turned to the left, in degrees.
    pub fn degrees(&self, name: &str) -> f64 {
        self.part(name).map_or(0.0, |t| t.degrees)
    }

    /// An empty axis name is the world origin: elements read from a foreign file have no
    /// grid, only offsets (D-049). The language cannot write an empty name.
    fn position(axes: &[Axis], name: &str) -> Option<Mm> {
        if name.is_empty() {
            return Some(0.0);
        }
        axes.iter().find(|a| a.name == name).map(|a| a.position)
    }

    /// Plan point of an intersection, or `None` if an axis is unknown or the two do not go together.
    pub fn point(&self, r: &GridRef) -> Option<Point2> {
        self.resolve(&Anchor::at(r.clone()))
    }

    /// An anchor in the coordinates of its axes: those of the plan unless they are turned.
    pub fn local(&self, a: &Anchor) -> Option<Point2> {
        let r = &a.grid;
        let x = Self::position(self.beside(&r.x, AxisDir::X), &r.x)?;
        let y = Self::position(self.beside(&r.x, AxisDir::Y), &r.y)?;
        Some(Point2::new(x + a.dx, y + a.dy))
    }

    /// Plan point of an anchor: the intersection moved by its offset, along its axes.
    pub fn resolve(&self, a: &Anchor) -> Option<Point2> {
        let q = self.local(a)?;
        Some(self.part(&a.grid.x).map_or(q, |t| t.place(q)))
    }

    /// Every intersection, x axes outer, both in declaration order.
    pub fn intersections(&self) -> impl Iterator<Item = GridRef> + '_ {
        self.x
            .iter()
            .flat_map(|x| self.y.iter().map(|y| GridRef::new(&x.name, &y.name)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        let ax = |n: &str, p: Mm| Axis {
            name: n.into(),
            position: p,
        };
        Grid {
            turned: Vec::new(),
            x: vec![ax("A", 0.0), ax("B", 7500.0)],
            y: vec![ax("1", 0.0), ax("2", 6000.0)],
        }
    }

    #[test]
    fn parses_and_prints_refs() {
        let r = GridRef::parse("B/2").unwrap();
        assert_eq!(r, GridRef::new("B", "2"));
        assert_eq!(r.to_string(), "B/2");
        assert_eq!(r.id_name(), "B-2");
        for bad in ["B", "/2", "B/", "B/2/3", ""] {
            assert_eq!(GridRef::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn looks_up_points_and_offsets() {
        let g = grid();
        assert_eq!(
            g.point(&GridRef::new("B", "2")),
            Some(Point2::new(7500.0, 6000.0))
        );
        assert_eq!(g.point(&GridRef::new("C", "2")), None);
        assert_eq!(g.point(&GridRef::new("B", "A")), None);
        let a = Anchor::at(GridRef::new("A", "2")).offset(1200.0, -300.0);
        assert_eq!(g.resolve(&a), Some(Point2::new(1200.0, 5700.0)));
        let free = Anchor::at(GridRef::new("", "")).offset(10.0, 20.0);
        assert_eq!(g.resolve(&free), Some(Point2::new(10.0, 20.0)));
    }

    #[test]
    fn finds_axes_and_intersections() {
        let g = grid();
        assert_eq!(
            g.axis("2").map(|(d, a)| (d, a.position)),
            Some((AxisDir::Y, 6000.0))
        );
        assert_eq!(g.axis("A").map(|(d, _)| d), Some(AxisDir::X));
        assert!(g.axis("Z").is_none());
        let all: Vec<String> = g.intersections().map(|r| r.to_string()).collect();
        assert_eq!(all, ["A/1", "A/2", "B/1", "B/2"]);
    }
}
