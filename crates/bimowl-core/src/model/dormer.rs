// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A dormer: a small roof with a front and two cheeks that comes out of a roof that falls. Its
//! plan follows from its width, the height of its front and both slopes: it goes back to where the
//! tops of the two roofs meet.

use super::{Anchor, Look, Mm, Pitch, Point2, Track};

/// What the roof slab of a dormer knows besides its fall.
#[derive(Debug, Clone, PartialEq)]
pub struct Dormer {
    /// The slab it comes out of, on the same level.
    pub roof: String,
    /// Where one looks out of it.
    pub side: Look,
    /// The middle of the line of its front.
    pub at: Anchor,
    /// Over both cheeks.
    pub width: Mm,
    /// Its front over the underside of the roof there, at its low side.
    pub height: Mm,
    /// It falls to both sides instead of over its front.
    pub gable: bool,
    /// How thick its walls are.
    pub wall: Mm,
}

/// The measures of a dormer, seen from inside: `u` to the side from its middle, `v` back from the
/// line of its front, heights over the underside of the roof at that line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    pub at: Point2,
    pub along: Point2,
    pub back: Point2,
    pub half: Mm,
    pub wall: Mm,
    pub height: Mm,
    pub eaves: Mm,
    /// How steep the roof is that it comes out of.
    pub slope: f64,
    /// How steep its own is.
    pub fall: f64,
    pub gable: bool,
    /// Upright thickness of the roof and of its own.
    pub thick: [Mm; 2],
}

impl Shape {
    /// `thick`: of the roof and of the dormer's own, upright.
    pub fn new(d: &Dormer, own: &Pitch, slope: f64, thick: [Mm; 2], at: Point2) -> Shape {
        let out = d.side.dir();
        Shape {
            at,
            along: Point2::new(-out.y, out.x),
            back: Point2::new(-out.x, -out.y),
            half: d.width / 2.0,
            wall: d.wall,
            height: d.height,
            eaves: own.eaves,
            slope,
            fall: own.percent / 100.0,
            gable: d.gable,
            thick,
        }
    }

    pub fn point(&self, u: Mm, v: Mm) -> Point2 {
        Point2::new(
            self.at.x + self.along.x * u + self.back.x * v,
            self.at.y + self.along.y * u + self.back.y * v,
        )
    }

    /// Whether a line runs back, as those of its cheeks do.
    pub fn is_cheek(&self, line: &Track) -> bool {
        let (a, b) = (line.at(0.0, 0.0).0, line.at(line.length(), 0.0).0);
        let on = |w: Point2| ((b.x - a.x) * w.x + (b.y - a.y) * w.y).abs();
        on(self.back) > on(self.along)
    }

    /// Its underside.
    pub fn under(&self, u: Mm, v: Mm) -> Mm {
        self.height
            + self.fall
                * match self.gable {
                    true => self.half - u.abs(),
                    false => v,
                }
    }

    /// How far back it gets `lift` over the underside of the roof at `u`.
    fn meets(&self, u: Mm, lift: Mm) -> Mm {
        let steeper = match self.gable {
            true => self.slope,
            false => self.slope - self.fall,
        };
        (self.under(u, 0.0) - lift) / steeper.max(1e-6)
    }

    /// Where its top comes out of that of the roof.
    pub fn top(&self, u: Mm) -> Mm {
        self.meets(u, self.thick[0] - self.thick[1])
    }

    /// Where its eaves beside the cheeks would go into the roof.
    pub fn rim(&self, u: Mm) -> Mm {
        self.meets(u, self.thick[0])
    }

    /// Where its cheeks end.
    pub fn cheek(&self) -> Mm {
        let inner = self.half - self.wall / 2.0;
        self.meets(inner, 0.0).min(self.top(self.half))
    }

    /// The hole in the roof, whole millimetres, as corners with `u` and `v`.
    pub fn hole(&self) -> Vec<Point2> {
        let (h, v) = (self.half, -self.wall / 2.0);
        let mut all = vec![(-h, v), (h, v), (h, self.top(h))];
        if self.gable {
            all.push((0.0, self.top(0.0)));
        }
        all.push((-h, self.top(h)));
        let whole = |(u, v): (Mm, Mm)| {
            let q = self.point(u, v);
            Point2::new(q.x.round(), q.y.round())
        };
        all.into_iter().map(whole).collect()
    }
}
