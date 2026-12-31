// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Wall joins: where walls meet, one runs through and the other stops at its face, so no
//! volume is counted twice and no corner is left open. Prisms only: a join changes where a
//! wall's band starts and ends along its centre line, and a crossing cuts a gap.
//!
//! Rules (deterministic, by model order), for walls on the same level with the same base. Heights
//! are those at the point where they meet; a wall `under roof` is about as high as another when
//! the roof makes the difference within their thickness.
//! - T: a wall end on another wall's centre line (not at its ends) stops at that wall's face.
//! - L: two wall ends meet at an angle: one runs to the other's outer face, which stops at the
//!   inner face of the first. The higher one runs through, then one under a roof, then the earlier.
//! - Collinear ends (a wall continued by another) stay as they are; a third wall ending at
//!   that point is a T on the pair (the thicker of the two counts).
//! - X: two walls cross away from their ends: the one that does not run through gets a gap the
//!   width of the other.
//! - A higher wall that ends on a lower one stays as it is: over that one it would leave a hole.
//!
//! - A wall moved off its axis by `offset` takes along what ends on that axis within its thickness: that
//!   end goes on, or back, to its centre line, and the rules above hold there.
//!
//! Joins at a shallow angle (under 30°) and points where three or more walls end without a
//! collinear pair are left as they are. Openings keep their positions on the original line.

use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Mm, Point2, Project, Track, WallPath};
use std::cmp::Ordering;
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

/// A wall's centre line, thickness, and (base, top) heights.
pub type WallLine = (Track, Mm, (Mm, Mm));

struct W {
    idx: usize,
    line: Track,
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
    /// Direction of this wall's centre line at `p` if `p` lies on it strictly inside.
    fn inside(&self, p: Point2) -> Option<Point2> {
        let (u, v) = self.line.local(p);
        let on = u > TOUCH && u < self.len - TOUCH && v.abs() < TOUCH;
        on.then(|| self.line.at(u, 0.0).1)
    }

    /// Directions into the wall from its start and from its end.
    fn into(&self) -> [Point2; 2] {
        [0.0, self.len].map(|u| {
            let d = self.line.at(u, 0.0).1;
            if u > 0.0 { neg(d) } else { d }
        })
    }

    /// The other walls' ends at `p`, as (wall, direction pointing away from `p`).
    fn ends_at<'a>(&self, p: Point2, ws: &'a [W]) -> Vec<(&'a W, Point2)> {
        let near = |q: Point2| sub(q, p).x.hypotenuse(sub(q, p).y) < TOUCH;
        let mut out = Vec::new();
        for w in ws.iter().filter(|w| w.idx != self.idx && w.z.0 == self.z.0) {
            let [a, b] = w.into();
            if near(w.line.a) {
                out.push((w, a));
            } else if near(w.line.b) {
                out.push((w, b));
            }
        }
        out
    }
}

/// Height of a wall at a point: up to a roof, or the same everywhere (`None`).
pub type Over<'a> = &'a dyn Fn(usize, Point2) -> Option<Mm>;

/// Is `o` higher than `w` at `p` (`Greater`), or about as high?
fn height(o: &W, w: &W, p: Point2, over: Over) -> Ordering {
    let [a, b] = [o, w].map(|x| (over(x.idx, p), x.z.1));
    let near = match a.0.is_some() || b.0.is_some() {
        true => o.t.max(w.t),
        false => TOUCH,
    };
    let (a, b) = (a.0.unwrap_or(a.1), b.0.unwrap_or(b.1));
    match (a - b).abs() <= near {
        true => Ordering::Equal,
        false => a.total_cmp(&b),
    }
}

/// Does `w` run through where it meets `o`?
fn through(w: &W, o: &W, p: Point2, over: Over) -> bool {
    let later = |x: &W| (over(x.idx, p).is_none(), x.idx);
    match height(w, o, p, over) {
        Ordering::Equal => later(w) < later(o),
        x => x == Ordering::Greater,
    }
}

/// How far to move one end of wall `w` at point `p`, whose direction away from `p` is
/// `out`: positive extends, negative trims.
fn end_shift(w: &W, p: Point2, out: Point2, ws: &[W], over: Over) -> Mm {
    let lower = |o: &W| height(o, w, p, over) == Ordering::Less;
    // T: the end lies on another wall's centre line
    let others = ws.iter().filter(|o| o.idx != w.idx && o.z.0 == w.z.0);
    if let Some((o, d)) = others.filter_map(|o| Some((o, o.inside(p)?))).next() {
        let sin = cross(out, d).abs();
        return if sin < MIN_SIN || lower(o) {
            0.0
        } else {
            -o.t / 2.0 / sin
        };
    }
    // what is lower counts only where nothing else ends here
    let all = w.ends_at(p, ws);
    let peers: Vec<_> = all.iter().copied().filter(|(o, _)| !lower(o)).collect();
    let ends = if peers.is_empty() { all } else { peers };
    if ends.iter().any(|(_, d)| dot(out, *d) < -0.999) {
        return 0.0; // continued by a collinear wall
    }
    // a collinear pair of other walls ending here runs through
    for (i, (o1, d1)) in ends.iter().enumerate() {
        for (o2, d2) in &ends[i + 1..] {
            if dot(*d1, *d2) < -0.999 {
                let sin = cross(out, *d1).abs();
                return if sin < MIN_SIN || lower(o1) {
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
        return if through(w, o, p, over) {
            o.t / 2.0 / sin
        } else {
            -o.t / 2.0 / sin
        };
    }
    0.0
}

/// Where `o` crosses `w` away from the ends of both: the way along `w`, and |sin| of the angle.
fn crossings(w: &W, o: &W) -> Vec<(Mm, f64, Point2)> {
    let mut out: Vec<(Mm, f64, Point2)> = Vec::new();
    let (ps, qs) = (w.line.points(), o.line.points());
    for p in ps.windows(2) {
        for q in qs.windows(2) {
            let (r, d) = (sub(p[1], p[0]), sub(q[1], q[0]));
            let den = cross(r, d);
            if den.abs() < 1e-9 {
                continue;
            }
            let k = cross(sub(q[0], p[0]), d) / den;
            let m = cross(sub(q[0], p[0]), r) / den;
            if !(0.0..=1.0).contains(&k) || !(0.0..=1.0).contains(&m) {
                continue;
            }
            let at = Point2::new(p[0].x + r.x * k, p[0].y + r.y * k);
            let (s, t) = (w.line.local(at).0, o.line.local(at).0);
            let inside = |u: Mm, len: Mm| u > TOUCH && u < len - TOUCH;
            // chords meet at a point of both
            let new = out.iter().all(|x| (x.0 - s).abs() > TOUCH);
            if inside(s, w.len) && inside(t, o.len) && new {
                let sin = cross(w.line.at(s, 0.0).1, o.line.at(t, 0.0).1).abs();
                out.push((s, sin, at));
            }
        }
    }
    out
}

/// Whether a wall runs beside its axis.
pub fn moved(p: &Project, wall: usize) -> bool {
    matches!(&p.elements[wall].data, ElementData::Wall(w)
        if matches!(&w.path, WallPath::Along { offset, .. } if *offset != 0.0))
}

/// How far on `w` has to go at an end `q` to reach the centre line of a wall moved off its axis there,
/// less than 0 to go back; `sign` is 1 at its end and -1 at its start.
fn reach(p: &Project, w: &W, q: Point2, sign: f64, ws: &[W]) -> Mm {
    if w.line.arc.is_some() {
        return 0.0;
    }
    let near = ws.iter().filter(|o| o.idx != w.idx && o.z.0 == w.z.0);
    let near = near.filter(|o| o.line.arc.is_none() && moved(p, o.idx));
    let d = w.line.at(0.0, 0.0).1;
    let ways = near.filter_map(|o| {
        let (u, v) = o.line.local(q);
        let half = o.t / 2.0 + TOUCH;
        let sin = cross(o.line.at(0.0, 0.0).1, d);
        let there = v.abs() < half && u > -half && u < o.len + half;
        (there && sin.abs() >= MIN_SIN).then_some(-v / sin * sign)
    });
    ways.min_by(|a, b| a.abs().total_cmp(&b.abs()))
        .unwrap_or(0.0)
}

/// Join spans of every wall of `p`, by element index. `walls` holds, per element index,
/// the wall's centre line, thickness and base/top heights, `over` how high one is that follows a roof.
pub fn spans(p: &Project, walls: &BTreeMap<usize, WallLine>, over: Over) -> BTreeMap<usize, Span> {
    let mut by_level: BTreeMap<&str, Vec<W>> = BTreeMap::new();
    for (&idx, &(line, t, z)) in walls {
        let len = line.length();
        if len < TOUCH {
            continue;
        }
        let level = p.elements[idx].level.as_str();
        by_level.entry(level).or_default().push(W {
            idx,
            line,
            len,
            t,
            z,
        });
    }
    let mut out = BTreeMap::new();
    for old in by_level.values() {
        // the start of each on its first line, and the walls with their ends where they meet
        let (from, ws): (Vec<Mm>, Vec<W>) = (old.iter())
            .map(|w| {
                let back = reach(p, w, w.line.a, -1.0, old);
                let on = reach(p, w, w.line.b, 1.0, old);
                let line = match back == 0.0 && on == 0.0 {
                    true => w.line,
                    false => Track::line(w.line.at(-back, 0.0).0, w.line.at(w.len + on, 0.0).0),
                };
                let len = line.length();
                (-back, W { line, len, ..*w })
            })
            .unzip();
        for (w, from) in ws.iter().zip(from) {
            let mut gaps = Vec::new();
            // X: a wall that runs through, crossing this one away from both walls' ends
            for o in ws.iter().filter(|o| o.idx != w.idx && o.z.0 == w.z.0) {
                for (s, sin, at) in crossings(w, o) {
                    if sin >= MIN_SIN && through(o, w, at, over) {
                        let half = o.t / 2.0 / sin;
                        gaps.push((s - half, s + half));
                    }
                }
            }
            gaps.sort_by(|x, y| x.0.total_cmp(&y.0));
            let [a, b] = w.into();
            let u0 = -end_shift(w, w.line.a, a, &ws, over);
            let u1 = w.len + end_shift(w, w.line.b, b, &ws, over);
            let gaps = gaps.into_iter().map(|g| (g.0 + from, g.1 + from));
            out.insert(
                w.idx,
                Span {
                    u0: u0 + from,
                    u1: u1 + from,
                    gaps: gaps.collect(),
                },
            );
        }
    }
    out
}
