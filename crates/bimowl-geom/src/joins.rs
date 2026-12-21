// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Wall joins: where walls meet, one runs through and the other stops at its face, so no
//! volume is counted twice and no corner is left open. Prisms only: a join changes where a
//! wall's band starts and ends along its centre line, and a crossing cuts a gap.
//!
//! Rules (deterministic, by model order), for walls on the same level with the same base
//! and top:
//! - T: a wall end on another wall's centre line (not at its ends) stops at that wall's face.
//! - L: two wall ends meet at an angle: the earlier wall runs to the later wall's outer face,
//!   the later wall stops at the earlier wall's inner face.
//! - Collinear ends (a wall continued by another) stay as they are; a third wall ending at
//!   that point is a T on the pair (the thicker of the two counts).
//! - X: two walls cross away from their ends: the later wall gets a gap the width of the
//!   earlier one.
//!
//! Joins at a shallow angle (under 30°) and points where three or more walls end without a
//! collinear pair are left as they are. Openings keep their positions on the original line.

use bimowl_core::model::{Mm, Point2, Project};
use std::collections::BTreeMap;

/// Ends closer than this (mm) meet; a point closer than this to a centre line is on it.
const TOUCH: Mm = 1.0;
/// Smallest |sin| of the angle between two walls that still joins them (30°).
const MIN_SIN: f64 = 0.5;

/// Band of a wall along its centre line: from `u0` to `u1` (mm from the start point; `u0`
/// below 0 or `u1` above the length extend the wall) minus the `gaps`.
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub u0: Mm,
    pub u1: Mm,
    pub gaps: Vec<(Mm, Mm)>,
}

impl Span {
    /// Pieces of the band, in order, without the gaps.
    pub fn pieces(&self) -> Vec<(Mm, Mm)> {
        let mut out = Vec::new();
        let mut cursor = self.u0;
        for &(g0, g1) in &self.gaps {
            if g0 > cursor {
                out.push((cursor, g0.min(self.u1)));
            }
            cursor = cursor.max(g1);
        }
        if self.u1 > cursor {
            out.push((cursor, self.u1));
        }
        out
    }
}

/// A wall's centre line start and end, thickness, and (base, top) heights.
pub type WallLine = (Point2, Point2, Mm, (Mm, Mm));

struct W {
    idx: usize,
    a: Point2,
    b: Point2,
    dir: Point2,
    len: Mm,
    t: Mm,
    z: (Mm, Mm),
}

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

fn cross(a: Point2, b: Point2) -> f64 {
    a.x * b.y - a.y * b.x
}

fn neg(a: Point2) -> Point2 {
    Point2::new(-a.x, -a.y)
}

impl W {
    /// Parameter of `p` along this wall's centre line if `p` lies on it strictly inside.
    fn inside(&self, p: Point2) -> Option<Mm> {
        let d = sub(p, self.a);
        let s = dot(d, self.dir);
        (s > TOUCH && s < self.len - TOUCH && cross(self.dir, d).abs() < TOUCH).then_some(s)
    }

    /// The other walls' ends at `p`, as (wall, direction pointing away from `p`).
    fn ends_at<'a>(&self, p: Point2, ws: &'a [W]) -> Vec<(&'a W, Point2)> {
        let near = |q: Point2| sub(q, p).x.hypot(sub(q, p).y) < TOUCH;
        let mut out = Vec::new();
        for w in ws.iter().filter(|w| w.idx != self.idx && w.z == self.z) {
            if near(w.a) {
                out.push((w, w.dir));
            } else if near(w.b) {
                out.push((w, neg(w.dir)));
            }
        }
        out
    }
}

/// How far to move one end of wall `w` at point `p`, whose direction away from `p` is
/// `out`: positive extends, negative trims.
fn end_shift(w: &W, p: Point2, out: Point2, ws: &[W]) -> Mm {
    // T: the end lies on another wall's centre line
    if let Some(o) = ws
        .iter()
        .find(|o| o.idx != w.idx && o.z == w.z && o.inside(p).is_some())
    {
        let sin = cross(out, o.dir).abs();
        return if sin < MIN_SIN { 0.0 } else { -o.t / 2.0 / sin };
    }
    let ends = w.ends_at(p, ws);
    if ends.iter().any(|(_, d)| dot(out, *d) < -0.999) {
        return 0.0; // continued by a collinear wall
    }
    // a collinear pair of other walls ending here runs through
    for (i, (o1, d1)) in ends.iter().enumerate() {
        for (o2, d2) in &ends[i + 1..] {
            if dot(*d1, *d2) < -0.999 {
                let sin = cross(out, *d1).abs();
                return if sin < MIN_SIN {
                    0.0
                } else {
                    -o1.t.max(o2.t) / 2.0 / sin
                };
            }
        }
    }
    // L
    if let [(o, d)] = ends[..] {
        let sin = cross(out, d).abs();
        if sin < MIN_SIN {
            return 0.0;
        }
        return if w.idx < o.idx {
            o.t / 2.0 / sin
        } else {
            -o.t / 2.0 / sin
        };
    }
    0.0
}

/// Join spans of every wall of `p`, by element index. `walls` holds, per element index,
/// the wall's centre line, thickness and base/top heights.
pub fn spans(p: &Project, walls: &BTreeMap<usize, WallLine>) -> BTreeMap<usize, Span> {
    let mut by_level: BTreeMap<&str, Vec<W>> = BTreeMap::new();
    for (&idx, &(a, b, t, z)) in walls {
        let len = sub(b, a).x.hypot(sub(b, a).y);
        if len < TOUCH {
            continue;
        }
        let dir = Point2::new((b.x - a.x) / len, (b.y - a.y) / len);
        let level = p.elements[idx].level.as_str();
        by_level.entry(level).or_default().push(W {
            idx,
            a,
            b,
            dir,
            len,
            t,
            z,
        });
    }
    let mut out = BTreeMap::new();
    for ws in by_level.values() {
        for w in ws {
            let mut gaps = Vec::new();
            // X: an earlier wall crossing this one away from both walls' ends
            for o in ws.iter().filter(|o| o.idx < w.idx && o.z == w.z) {
                let den = cross(w.dir, o.dir);
                if den.abs() < MIN_SIN {
                    continue;
                }
                let d = sub(o.a, w.a);
                let s = cross(d, o.dir) / den; // along w
                let r = cross(d, w.dir) / den; // along o
                if s > TOUCH && s < w.len - TOUCH && r > TOUCH && r < o.len - TOUCH {
                    let half = o.t / 2.0 / den.abs();
                    gaps.push((s - half, s + half));
                }
            }
            gaps.sort_by(|x, y| x.0.total_cmp(&y.0));
            let u0 = -end_shift(w, w.a, w.dir, ws);
            let u1 = w.len + end_shift(w, w.b, neg(w.dir), ws);
            out.insert(w.idx, Span { u0, u1, gaps });
        }
    }
    out
}
