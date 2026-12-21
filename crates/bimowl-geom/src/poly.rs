// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Containment of plan outlines, shared by the lint and the takeoff.

use bimowl_core::model::{Mm, Point2};

/// Distances under this (mm) count as touching.
const TOUCH: Mm = 1.0;

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

fn cross(a: Point2, b: Point2) -> f64 {
    a.x * b.y - a.y * b.x
}

fn len(a: Point2) -> f64 {
    a.x.hypot(a.y)
}

/// Whether `inner` lies in `outer`; edges may touch.
pub fn covers(outer: &[Point2], inner: &[Point2]) -> bool {
    inner
        .iter()
        .all(|p| on_edge(*p, outer) || inside(*p, outer))
}

fn on_edge(p: Point2, poly: &[Point2]) -> bool {
    let n = poly.len();
    (0..n).any(|i| {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let ab = sub(b, a);
        let l = len(ab);
        l > 0.0
            && (cross(ab, sub(p, a)) / l).abs() < TOUCH
            && (-1e-9..=1.0 + 1e-9).contains(&(dot(sub(p, a), ab) / (l * l)))
    })
}

/// Strictly inside a polygon (points on the boundary are not inside).
pub fn inside(p: Point2, poly: &[Point2]) -> bool {
    if on_edge(p, poly) {
        return false;
    }
    let n = poly.len();
    let mut c = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            c = !c;
        }
    }
    c
}
