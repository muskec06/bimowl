// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A window that lies in a roof: its hole goes upright through the slab, its frame and its panes
//! are square to the slope and stand a little out of it (D-167).

use crate::frames::DEPTH;
use crate::roof::{Face, Foot, Pitched, Roof};
use crate::{Mm, Point2, Profile, ccw};
use bimowl_core::math::Exact;

/// So far the frame stands out of the roof.
const OUT: Mm = 40.0;

pub(crate) struct Skylight {
    /// Its middle, on top of the roof.
    at: Point2,
    z: Mm,
    climb: Point2,
    /// Level, along the roof.
    pub width: Mm,
    /// Up the slope.
    pub height: Mm,
}

impl Skylight {
    /// In the face over `at`, or in a flat slab whose top is at `z`.
    pub fn new(roof: Option<&Roof>, at: Point2, z: Mm, (width, height): (Mm, Mm)) -> Skylight {
        let face = roof.and_then(|r| r.face(at));
        Skylight {
            at,
            z: face.map_or(z, |f| f.top(at)),
            climb: face.map_or(Point2::default(), |f| f.climb),
            width,
            height,
        }
    }

    /// A millimetre along the slope, in the plan, and one square to it, upright: 1 over it.
    fn steep(&self) -> f64 {
        self.climb.x.hypotenuse(self.climb.y).hypotenuse(1.0)
    }

    /// Plan between two places across and two places up, counter-clockwise.
    fn ring(&self, (u0, u1): (Mm, Mm), (v0, v1): (Mm, Mm)) -> Vec<Point2> {
        let g = self.climb.x.hypotenuse(self.climb.y);
        let up = match g > 1e-9 {
            true => Point2::new(self.climb.x / g, self.climb.y / g),
            false => Point2::new(0.0, 1.0),
        };
        let at = |(u, v): (Mm, Mm)| {
            let (u, v) = (u - self.width / 2.0, (v - self.height / 2.0) / self.steep());
            Point2::new(
                self.at.x + up.y * u + up.x * v,
                self.at.y - up.x * u + up.y * v,
            )
        };
        ccw([(u0, v0), (u1, v0), (u1, v1), (u0, v1)].map(at).to_vec())
    }

    pub fn hole(&self) -> Vec<Point2> {
        self.ring((0.0, self.width), (0.0, self.height))
    }

    /// A piece of it, `depth` thick; the middle of all of them is that of the frame.
    pub fn piece(&self, depth: Mm, u: (Mm, Mm), v: (Mm, Mm)) -> Face {
        let steep = self.steep();
        Face {
            ring: self.ring(u, v),
            at: self.at,
            z: self.z + (OUT + (depth - DEPTH) / 2.0) * steep,
            climb: self.climb,
            foot: Foot::Under(depth * steep),
        }
    }

    pub fn body(&self) -> Pitched {
        Pitched {
            plan: Profile::poly(self.hole()),
            faces: vec![self.piece(DEPTH, (0.0, self.width), (0.0, self.height))],
            inner: Vec::new(),
            curved: false,
            uncut: Vec::new(),
        }
    }
}
