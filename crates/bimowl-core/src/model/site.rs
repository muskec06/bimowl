// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What the building stands on: the plot, streets, neighbours and the place on earth. Everything
//! is measured from the outer axes or from the edge of the plot, never by coordinates, and none
//! of it is a building element (no takeoff, no cost).

use super::{Look, Mm, Point2, Project};

/// Place on earth in degrees, and where true north is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// North is positive.
    pub latitude: f64,
    /// East is positive.
    pub longitude: f64,
    /// True north, in degrees clockwise from plan north (+y).
    pub north: f64,
    /// Hours the clocks are ahead of UTC; `None`: what the longitude suggests.
    pub ahead: Option<f64>,
}

impl Place {
    pub fn zone(&self) -> f64 {
        self.ahead.unwrap_or((self.longitude / 15.0).round())
    }
}

/// The plot: the rectangle of the outer axes plus a margin per side.
#[derive(Debug, Clone, PartialEq)]
pub struct Ground {
    /// In the order of [`Look::ALL`].
    pub margins: [Mm; 4],
    /// Top of the ground above project zero.
    pub elevation: Mm,
    pub look: String,
}

/// A street along one side of the plot.
#[derive(Debug, Clone, PartialEq)]
pub struct Street {
    pub side: Look,
    pub width: Mm,
    pub look: String,
}

/// A building next door as a plain mass.
#[derive(Debug, Clone, PartialEq)]
pub struct Neighbour {
    pub side: Look,
    /// Distance from the plot, or from the far side of the street there.
    pub gap: Mm,
    /// Along the side and away from it.
    pub size: (Mm, Mm),
    pub height: Mm,
    /// From the west or south end of the plot's side; `None`: in its middle.
    pub at: Option<Mm>,
    pub look: String,
}

/// A row of trees along one side, inside the plot.
#[derive(Debug, Clone, PartialEq)]
pub struct Trees {
    pub side: Look,
    /// Distance between two trees; the row is centred on the side.
    pub every: Mm,
    pub height: Mm,
    /// From the edge of the plot to the trunks.
    pub gap: Mm,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Site {
    pub place: Option<Place>,
    pub ground: Option<Ground>,
    /// At most one per side.
    pub streets: Vec<Street>,
    pub neighbours: Vec<Neighbour>,
    pub trees: Vec<Trees>,
}

impl Project {
    /// South-west and north-east corner of the plot; `None` without ground or grid.
    pub fn plot(&self) -> Option<(Point2, Point2)> {
        let g = self.site.ground.as_ref()?;
        let ends = |v: &[f64]| {
            let v = v.iter().copied();
            let ends = v.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
            (ends.0 <= ends.1).then_some(ends)
        };
        let of = |v: &[super::Axis]| v.iter().map(|a| a.position).collect::<Vec<_>>();
        let (mut x, mut y) = (of(&self.grid.x), of(&self.grid.y));
        if x.is_empty() || y.is_empty() {
            return None;
        }
        // parts at an angle by the corners of their axes
        for t in &self.grid.turned {
            for u in &t.x {
                for v in &t.y {
                    let q = t.place(Point2::new(u.position, v.position));
                    x.push(q.x);
                    y.push(q.y);
                }
            }
        }
        let ((x0, x1), (y0, y1)) = (ends(&x)?, ends(&y)?);
        let m = |l: Look| g.margins[l as usize];
        Some((
            Point2::new(x0 - m(Look::West), y0 - m(Look::South)),
            Point2::new(x1 + m(Look::East), y1 + m(Look::North)),
        ))
    }
}
