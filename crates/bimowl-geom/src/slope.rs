// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A slab that leans along a line: the exact body of a ramp (D-081). Everything that only
//! knows upright prisms works with [`Slope::slices`], which have the same volume.

use crate::{Mm, Point2, Prism, Profile, band, dist};

/// A slice climbs at most this much.
const STEP: Mm = 50.0;

/// The top runs from `a` at `za` up to `b` at `zb`, flat across; the body hangs under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Slope {
    pub a: Point2,
    pub b: Point2,
    pub width: Mm,
    pub za: Mm,
    pub zb: Mm,
    /// Measured upright.
    pub thickness: Mm,
}

impl Slope {
    /// Length in plan.
    pub fn length(&self) -> Mm {
        dist(self.a, self.b)
    }

    /// Climb by 100 along the plan.
    pub fn percent(&self) -> f64 {
        (self.zb - self.za) / self.length().max(1e-9) * 100.0
    }

    /// Rise per millimetre to the east and to the north.
    pub fn lean(&self) -> Point2 {
        let l = self.length().max(1e-9);
        let k = (self.zb - self.za) / l / l;
        Point2::new((self.b.x - self.a.x) * k, (self.b.y - self.a.y) * k)
    }

    /// Height of the top at `q`, on the plane of the ramp.
    pub fn top(&self, q: Point2) -> Mm {
        let g = self.lean();
        self.za + g.x * (q.x - self.a.x) + g.y * (q.y - self.a.y)
    }

    /// The body in plan, counter-clockwise.
    pub fn outline(&self) -> Vec<Point2> {
        let Profile::Polygon { outer, .. } =
            Profile::poly(band(self.a, self.b, self.width, 0.0, self.length()))
        else {
            return Vec::new();
        };
        outer
    }

    /// The same body as upright prisms in small steps.
    pub fn slices(&self) -> Vec<Prism> {
        let n = ((self.zb - self.za).abs() / STEP).ceil().max(1.0) as usize;
        let going = self.length() / n as Mm;
        let slice = |i: usize| {
            let u = i as Mm * going;
            let z1 = self.za + (self.zb - self.za) * (i as Mm + 0.5) / n as Mm;
            Prism {
                profile: Profile::poly(band(self.a, self.b, self.width, u, u + going)),
                z0: z1 - self.thickness,
                z1,
            }
        };
        (0..n).map(slice).collect()
    }
}
