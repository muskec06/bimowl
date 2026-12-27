// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What the building stands on: the plot, streets, neighbours and the place on earth. Everything
//! is measured from the outer axes or from the edge of the plot, never by coordinates, and none
//! of it is a building element (no takeoff, no cost).

use super::{Grid, Look, Mm, Point2, Project};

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
    /// Top of the ground above project zero; where it falls, along the outer axis on its high side.
    pub elevation: Mm,
    pub falls: Option<Fall>,
    pub look: String,
}

/// Ground that falls evenly from one side of the plot to the other; around the plot it goes on, level
/// above and below.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fall {
    /// From edge to edge of the plot.
    pub by: Mm,
    /// The low side.
    pub to: Look,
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

/// A pool or a paved place in the plot.
#[derive(Debug, Clone, PartialEq)]
pub struct Patch {
    pub side: Look,
    /// From the outer axis of the building.
    pub gap: Mm,
    /// Along the side and away from it.
    pub size: (Mm, Mm),
    /// From the west or south end of the building's side; `None`: before its middle.
    pub at: Option<Mm>,
    pub look: String,
    /// Width of the rim of a pool; `None`: paving.
    pub rim: Option<Mm>,
    /// From the water of a pool down to its floor; `None`: only its water is seen.
    pub depth: Option<Mm>,
    /// Height of paving; `None`: that of the ground next to the building.
    pub level: Option<Mm>,
    /// Thickness of the walls round paving where the ground beside it is higher or lower.
    pub wall: Option<Mm>,
    /// Height of the guard on these where one could fall.
    pub guard: Option<Mm>,
}

/// One can fall from here on (mm): where a guard is asked for at the edge of paving. bimowl's own
/// guess, not your code.
pub const FALL: Mm = 600.0;

/// One side of paving, and the ground just outside it: above 0 it is higher than the paving.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beside {
    pub side: Look,
    pub least: Mm,
    pub most: Mm,
}

impl Beside {
    /// How high the higher of the two is above the other, at most.
    pub fn drop(&self) -> Mm {
        self.most.max(-self.least)
    }

    /// Too much for a slope of grass at the edge.
    pub fn steps(&self) -> bool {
        self.drop() > 200.0
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Site {
    pub place: Option<Place>,
    pub ground: Option<Ground>,
    /// At most one per side.
    pub streets: Vec<Street>,
    pub neighbours: Vec<Neighbour>,
    pub trees: Vec<Trees>,
    pub patches: Vec<Patch>,
}

impl Project {
    /// South-west and north-east corner of the plot; `None` without ground or grid.
    pub fn plot(&self) -> Option<(Point2, Point2)> {
        self.site.plot(&self.grid)
    }

    /// Top of the ground at `q`; 0 without ground.
    pub fn earth(&self, q: Point2) -> Mm {
        let Some(g) = &self.site.ground else {
            return 0.0;
        };
        let (Some((at, climb)), Some((a, b))) = (self.lie(), self.plot()) else {
            return g.elevation;
        };
        let q = Point2::new(q.x.clamp(a.x, b.x), q.y.clamp(a.y, b.y));
        g.elevation + climb.x * (q.x - at.x) + climb.y * (q.y - at.y)
    }

    /// Top of the ground at `q`, or of the paving with a `level` there: what one stands on beside
    /// the building.
    pub fn earth_at(&self, q: Point2) -> Mm {
        // the outer axis is inside the wall the paving goes up to
        const EDGE: Mm = 300.0;
        let laid = self.site.patches.iter().find_map(|x| {
            let (a, b) = x.level.and_then(|_| self.patch(x))?;
            let in_x = q.x > a.x - EDGE && q.x < b.x + EDGE;
            (in_x && q.y > a.y - EDGE && q.y < b.y + EDGE).then_some(x.level?)
        });
        laid.unwrap_or_else(|| self.earth(q))
    }

    /// Height of paving, or of the edge of a pool: at the ground where it is nearest to the
    /// building, if it has none of its own.
    pub fn patch_top(&self, x: &Patch) -> Option<Mm> {
        let (c, d) = self.patch(x)?;
        let near = match x.side {
            Look::South => Point2::new(f64::midpoint(c.x, d.x), d.y),
            Look::North => Point2::new(f64::midpoint(c.x, d.x), c.y),
            Look::West => Point2::new(d.x, f64::midpoint(c.y, d.y)),
            Look::East => Point2::new(c.x, f64::midpoint(c.y, d.y)),
        };
        Some(x.level.unwrap_or_else(|| self.earth(near)))
    }

    /// The sides of paving with ground beside them; the one to a building close by has none.
    pub fn beside(&self, x: &Patch) -> Vec<Beside> {
        let (Some((c, d)), Some(top)) = (self.patch(x), self.patch_top(x)) else {
            return Vec::new();
        };
        let sides = Look::ALL.into_iter().filter(|s| {
            let (out, own) = (s.dir(), x.side.dir());
            x.gap >= 500.0 || out.x != -own.x || out.y != -own.y
        });
        let of = |side: Look| {
            let ends = match side {
                Look::South => [c, Point2::new(d.x, c.y)],
                Look::North => [Point2::new(c.x, d.y), d],
                Look::West => [c, Point2::new(c.x, d.y)],
                Look::East => [Point2::new(d.x, c.y), d],
            };
            let [a, b] = ends.map(|q| self.earth(q) - top);
            Beside {
                side,
                least: a.min(b),
                most: a.max(b),
            }
        };
        sides.map(of).collect()
    }

    /// Lowest and highest ground of the plot.
    pub fn earth_ends(&self) -> (Mm, Mm) {
        let all = self.plot().map(|(a, b)| (self.earth(a), self.earth(b)));
        let (x, y) = all.unwrap_or((self.earth(Point2::default()), self.earth(Point2::default())));
        (x.min(y), x.max(y))
    }

    /// Where ground that falls has its given height, and how much it climbs per millimetre to the
    /// east and to the north; `None` for level ground.
    pub fn lie(&self) -> Option<(Point2, Point2)> {
        let f = self.site.ground.as_ref()?.falls?;
        let ((a, b), (c, d)) = (self.plot()?, extent(&self.grid)?);
        let way = f.to.dir();
        let deep = way.x.abs() * (b.x - a.x) + way.y.abs() * (b.y - a.y);
        let k = f.by / deep.max(1.0);
        let at = Point2::new(
            if way.x < 0.0 { d.x } else { c.x },
            if way.y < 0.0 { d.y } else { c.y },
        );
        Some((at, Point2::new(-way.x * k, -way.y * k)))
    }

    /// South-west and north-east corner of a pool, without its rim, or of paving.
    pub fn patch(&self, x: &Patch) -> Option<(Point2, Point2)> {
        x.place(&self.grid)
    }
}

impl Site {
    pub(crate) fn plot(&self, grid: &Grid) -> Option<(Point2, Point2)> {
        let g = self.ground.as_ref()?;
        let (a, b) = extent(grid)?;
        let m = |l: Look| g.margins[l as usize];
        Some((
            Point2::new(a.x - m(Look::West), a.y - m(Look::South)),
            Point2::new(b.x + m(Look::East), b.y + m(Look::North)),
        ))
    }
}

impl Patch {
    pub(crate) fn place(&self, grid: &Grid) -> Option<(Point2, Point2)> {
        let (a, b) = extent(grid)?;
        let (along, deep) = self.size;
        let start = |lo: Mm, hi: Mm| self.at.map_or((lo + hi - along) / 2.0, |at| lo + at);
        let (u, v) = (start(a.x, b.x), start(a.y, b.y));
        let (from, size) = match self.side {
            Look::South => (Point2::new(u, a.y - self.gap - deep), (along, deep)),
            Look::North => (Point2::new(u, b.y + self.gap), (along, deep)),
            Look::West => (Point2::new(a.x - self.gap - deep, v), (deep, along)),
            Look::East => (Point2::new(b.x + self.gap, v), (deep, along)),
        };
        Some((from, Point2::new(from.x + size.0, from.y + size.1)))
    }
}

/// South-west and north-east corner of the grid.
fn extent(grid: &Grid) -> Option<(Point2, Point2)> {
    let ends = |v: &[f64]| {
        let v = v.iter().copied();
        let ends = v.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
        (ends.0 <= ends.1).then_some(ends)
    };
    let of = |v: &[super::Axis]| v.iter().map(|a| a.position).collect::<Vec<_>>();
    let (mut x, mut y) = (of(&grid.x), of(&grid.y));
    if x.is_empty() || y.is_empty() {
        return None;
    }
    // parts at an angle by the corners of their axes
    for t in &grid.turned {
        for u in &t.x {
            for v in &t.y {
                let q = t.place(Point2::new(u.position, v.position));
                x.push(q.x);
                y.push(q.y);
            }
        }
    }
    let ((x0, x1), (y0, y1)) = (ends(&x)?, ends(&y)?);
    Some((Point2::new(x0, y0), Point2::new(x1, y1)))
}
