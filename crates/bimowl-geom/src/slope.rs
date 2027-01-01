// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A slab that leans along a line or an arc: the exact body of a ramp (D-081, D-089). Everything that only
//! knows upright prisms works with [`Slope::slices`], which have the same volume.

use crate::roof::{Face, Foot, Pitched};
use crate::{Arc, Mm, Point2, Prism, Profile, Track, band};
use bimowl_core::model::{Grade, Legs};

/// A slice climbs at most this much.
const STEP: Mm = 50.0;

/// The top runs along `line` from `za` up to `zb`, level across; the body hangs under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Slope {
    pub line: Track,
    pub width: Mm,
    pub za: Mm,
    pub zb: Mm,
    /// Measured upright.
    pub thickness: Mm,
    /// So long it is half as steep at both ends.
    pub ease: Mm,
    /// One for people, with landings.
    pub people: Option<Legs>,
}

impl Slope {
    /// Length in plan, on the centre line.
    pub fn length(&self) -> Mm {
        self.line.length()
    }

    fn grade(&self) -> Grade {
        Grade {
            length: self.length(),
            up: self.zb - self.za,
            ease: self.ease,
            legs: self.people,
        }
    }

    /// Where its slope changes on the way.
    pub fn breaks(&self) -> Vec<Mm> {
        self.grade().breaks()
    }

    /// So long in plan it would climb `k` in a hundred.
    pub fn longer(&self, k: f64) -> Mm {
        self.ease + self.grade().flat() + (self.zb - self.za) / k.max(1e-9) * 100.0
    }

    /// Climb by 100 along the plan, on the centre line, where it is steepest.
    pub fn percent(&self) -> f64 {
        self.grade().steep() * 100.0
    }

    /// The largest change of the climb by 100 on the way from floor to floor.
    pub fn kink(&self) -> f64 {
        self.percent() / if self.ease > 0.0 { 2.0 } else { 1.0 }
    }

    fn height(&self, u: Mm) -> Mm {
        self.za + self.grade().height(u)
    }

    /// Rise per millimetre to the east and to the north, of a straight one.
    pub fn lean(&self) -> Point2 {
        let (a, b, l) = (self.line.a, self.line.b, self.length().max(1e-9));
        let k = (self.zb - self.za) / l / l;
        Point2::new((b.x - a.x) * k, (b.y - a.y) * k)
    }

    /// Height of the top at `q`.
    pub fn top(&self, q: Point2) -> Mm {
        let u = self.line.local(q).0;
        self.height(u)
    }

    fn strip(&self) -> (Vec<Point2>, Vec<Arc>) {
        let half = self.width / 2.0;
        let breaks = self.breaks();
        if self.line.arc.is_none() && !breaks.is_empty() {
            let mut along = vec![0.0];
            along.extend(breaks);
            along.push(self.length());
            let right = along.iter().map(|u| self.line.at(*u, -half).0);
            let left = along.iter().rev().map(|u| self.line.at(*u, half).0);
            return (right.chain(left).collect(), Vec::new());
        }
        self.line.strip((-half, half), 0.0, self.length())
    }

    /// The body in plan, counter-clockwise.
    pub fn outline(&self) -> Vec<Point2> {
        self.strip().0
    }

    /// The sides of a curved one as true arcs.
    pub fn arcs(&self) -> Vec<Arc> {
        self.strip().1
    }

    /// The right and the left edge of the top, from the foot to the head.
    pub fn sides(&self) -> [Vec<Point2>; 2] {
        let mut right = self.outline();
        let mut left = right.split_off(right.len() / 2);
        left.reverse();
        [right, left]
    }

    /// The body of a curved ramp or one whose slope changes in triangles, `None` for one that is a plane.
    pub fn winding(&self) -> Option<Pitched> {
        if self.line.arc.is_none() && self.breaks().is_empty() {
            return None;
        }
        let [right, left] = self.sides();
        let n = right.len() - 1;
        let up = |i: usize| match self.line.arc {
            Some(_) => self.height(self.length() * i as f64 / n as f64),
            None => self.top(right[i]),
        };
        let face = |p: [(Point2, Mm); 3]| {
            let d = |i: usize| (p[i].0.x - p[0].0.x, p[i].0.y - p[0].0.y, p[i].1 - p[0].1);
            let (e, f) = (d(1), d(2));
            let den = e.0 * f.1 - e.1 * f.0;
            Face {
                ring: p.iter().map(|q| q.0).collect(),
                at: p[0].0,
                z: p[0].1,
                climb: Point2::new((e.2 * f.1 - f.2 * e.1) / den, (e.0 * f.2 - f.0 * e.2) / den),
                foot: Foot::Under(self.thickness),
            }
        };
        let pair = |i: usize| {
            let (a, b) = ((right[i], up(i)), (right[i + 1], up(i + 1)));
            let (c, d) = ((left[i + 1], up(i + 1)), (left[i], up(i)));
            [face([a, b, c]), face([a, c, d])]
        };
        Some(Pitched {
            plan: Profile::poly(self.outline()),
            curved: false,
            faces: (0..n).flat_map(pair).collect(),
            inner: Vec::new(),
            uncut: Vec::new(),
        })
    }

    /// The same body as upright prisms in small steps.
    pub fn slices(&self) -> Vec<Prism> {
        if let Some(body) = self.winding() {
            return body.slices();
        }
        let (a, b) = (self.line.a, self.line.b);
        let n = ((self.zb - self.za).abs() / STEP).ceil().max(1.0) as usize;
        let going = self.length() / n as Mm;
        let slice = |i: usize| {
            let u = i as Mm * going;
            let z1 = self.za + (self.zb - self.za) * (i as Mm + 0.5) / n as Mm;
            Prism {
                profile: Profile::poly(band(a, b, self.width, u, u + going)),
                z0: z1 - self.thickness,
                z1,
            }
        };
        (0..n).map(slice).collect()
    }
}
