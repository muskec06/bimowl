// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The project: levels, grid, types and elements, plus the queries later steps need.

use super::{AxisDir, Element, ElementId, Grid, Kind, Mm, Point2, Types, WallPath};

#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    pub name: String,
    /// Top of the structural floor above project zero.
    pub elevation: Mm,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Project {
    pub name: String,
    /// Sorted by elevation.
    pub levels: Vec<Level>,
    pub grid: Grid,
    pub types: Types,
    /// In definition order, which is deterministic for a given input.
    pub elements: Vec<Element>,
}

impl Project {
    pub fn level(&self, name: &str) -> Option<&Level> {
        self.levels.iter().find(|l| l.name == name)
    }

    /// The level directly above, if any.
    pub fn level_above(&self, name: &str) -> Option<&Level> {
        let i = self.levels.iter().position(|l| l.name == name)?;
        self.levels.get(i + 1)
    }

    /// Distance to the next level; `None` for the top level or an unknown name.
    pub fn storey_height(&self, name: &str) -> Option<Mm> {
        Some(self.level_above(name)?.elevation - self.level(name)?.elevation)
    }

    pub fn element(&self, id: &ElementId) -> Option<&Element> {
        self.elements.iter().find(|e| e.id() == *id)
    }

    pub fn elements_on<'a>(&'a self, level: &'a str) -> impl Iterator<Item = &'a Element> + 'a {
        self.elements.iter().filter(move |e| e.level == level)
    }

    pub fn elements_of(&self, kind: Kind) -> impl Iterator<Item = &Element> + '_ {
        self.elements.iter().filter(move |e| e.kind() == kind)
    }

    /// Number of elements of each kind, in [`Kind::ALL`] order, kinds with none left out.
    pub fn count_by_kind(&self) -> Vec<(Kind, usize)> {
        Kind::ALL
            .into_iter()
            .map(|k| (k, self.elements_of(k).count()))
            .filter(|&(_, n)| n > 0)
            .collect()
    }

    /// Plan start and end of a wall path, or `None` if an axis is unknown or an `Along` path
    /// names axes of the wrong set.
    pub fn wall_endpoints(&self, path: &WallPath) -> Option<(Point2, Point2)> {
        match path {
            WallPath::Between { start, end } => {
                Some((self.grid.resolve(start)?, self.grid.resolve(end)?))
            }
            WallPath::Along {
                axis,
                from,
                to,
                offset,
            } => {
                let (dir, a) = self.grid.axis(axis)?;
                let cross = |n: &str| {
                    let (d, c) = self.grid.axis(n)?;
                    (d != dir).then_some(c.position)
                };
                let (f, t) = (cross(from)?, cross(to)?);
                let p = a.position + offset;
                Some(match dir {
                    AxisDir::X => (Point2::new(p, f), Point2::new(p, t)),
                    AxisDir::Y => (Point2::new(f, p), Point2::new(t, p)),
                })
            }
        }
    }
}
