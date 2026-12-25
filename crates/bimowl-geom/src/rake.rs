// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A column or a wall that leans: its level cut moves sideways on the way up (D-087). Everything that only
//! knows upright prisms works with [`Rake::slices`], which have the same volume.

use crate::{Mm, Point2, Prism, Profile};
use bimowl_core::math::Exact;

/// A slice moves sideways at most this much.
const STEP: Mm = 50.0;
/// Corners that stand for a round cut.
const ROUND: usize = 24;

#[derive(Debug, Clone, PartialEq)]
pub struct Rake {
    pub foot: Profile,
    /// The way from the foot to the head in plan.
    pub lean: Point2,
    /// The head, corner for corner, where it is not the foot moved by `lean`: a wall that is
    /// round, or longer at its head than at its foot.
    pub head: Option<Vec<Point2>>,
    pub z0: Mm,
    pub z1: Mm,
}

fn add(q: Point2, d: Point2, k: f64) -> Point2 {
    Point2::new(q.x + d.x * k, q.y + d.y * k)
}

fn moved(p: &Profile, d: Point2, k: f64) -> Profile {
    let go = |r: &Vec<Point2>| r.iter().map(|q| add(*q, d, k)).collect();
    match p {
        Profile::Circle { center, radius } => Profile::Circle {
            center: add(*center, d, k),
            radius: *radius,
        },
        Profile::Polygon { outer, holes } => Profile::Polygon {
            outer: go(outer),
            holes: holes.iter().map(go).collect(),
        },
    }
}

impl Rake {
    /// The cut at this share of the height.
    fn part(&self, k: f64) -> Profile {
        let (Some(head), Profile::Polygon { outer, .. }) = (&self.head, &self.foot) else {
            return moved(&self.foot, self.lean, k);
        };
        let on =
            |(a, b): (&Point2, &Point2)| Point2::new(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k);
        Profile::poly(outer.iter().zip(head).map(on).collect())
    }

    /// The point of the head over a corner of the foot.
    pub fn over(&self, q: Point2) -> Point2 {
        let same = |e: &(Point2, Point2)| e.0 == q;
        let known = self.head.as_ref().and(self.edges().into_iter().find(same));
        known.map_or(add(q, self.lean, 1.0), |e| e.1)
    }

    /// The level cut at a height.
    pub fn at(&self, z: Mm) -> Profile {
        let h = (self.z1 - self.z0).max(1e-9);
        self.part((z - self.z0) / h)
    }

    /// Length of its axis.
    pub fn length(&self) -> Mm {
        self.lean
            .x
            .hypotenuse(self.lean.y)
            .hypotenuse(self.z1 - self.z0)
    }

    /// Its upright edges, foot and head; a round one has as many as a circle is drawn with.
    pub fn edges(&self) -> Vec<(Point2, Point2)> {
        let ring = match &self.foot {
            Profile::Polygon { outer, .. } => outer.clone(),
            Profile::Circle { center, radius } => (0..ROUND)
                .map(|i| {
                    let a = std::f64::consts::TAU * i as f64 / ROUND as f64;
                    add(*center, Point2::new(a.cosine(), a.sine()), *radius)
                })
                .collect(),
        };
        if let Some(head) = &self.head {
            return ring.into_iter().zip(head.iter().copied()).collect();
        }
        ring.iter().map(|q| (*q, add(*q, self.lean, 1.0))).collect()
    }

    /// The same body as upright prisms in small steps, from the foot up.
    pub fn slices(&self) -> Vec<Prism> {
        let far = |(a, b): (Point2, Point2)| (b.x - a.x).hypotenuse(b.y - a.y);
        let far = self.edges().into_iter().map(far).fold(0.0, f64::max);
        let n = (far / STEP).ceil().max(1.0) as usize;
        let z = |i: usize| self.z0 + (self.z1 - self.z0) * i as Mm / n as Mm;
        let slice = |i: usize| Prism {
            profile: self.part((i as Mm + 0.5) / n as Mm),
            z0: z(i),
            z1: z(i + 1),
        };
        (0..n).map(slice).collect()
    }
}
