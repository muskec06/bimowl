// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where the water of a roof goes: gutters along its low sides and downpipes from them, what a
//! low side has over it, and what a gutter and a pipe take. That is a check of common sense, not
//! the design of a drain (D-009); the source is named in docs/LANGUAGE.md.

use super::{Anchor, Curve, Look, Mm, Pitch, Point2};
use crate::math::Exact;

/// The heaviest rain counted with, in litres a second on a square metre, without a `rule drain
/// rain`: what the worked examples of HR Wallingford SR 620 take.
pub const RAIN: f64 = 0.041;

#[derive(Debug, Clone, PartialEq)]
pub struct DrainType {
    /// Of the downpipe.
    pub diameter: Mm,
    /// Width and depth of the gutter.
    pub gutter: (Mm, Mm),
    pub material: String,
}

impl DrainType {
    /// What a downpipe takes, in litres a second: a third full, 0.25 mm rough (SR 620, 10.1.1).
    pub fn pipe_takes(&self) -> f64 {
        // 2.5e-4 * 0.25^-0.167 * 0.33^1.667, and the diameter to the power of 8/3
        let square = self.diameter * self.diameter;
        4.963e-5 * square * cube_root(square)
    }

    /// What an outlet in a flat roof with its pipe takes, in litres a second.
    pub fn outlet_takes(&self) -> f64 {
        self.pipe_takes().min(OUTLET)
    }

    /// What a level gutter that drains `length` to one end takes, in litres a second (SR 620,
    /// 6.1.6: a box, 0.9 for what is not as on paper, less for a long one).
    pub fn gutter_takes(&self, length: Mm) -> f64 {
        let (wide, deep) = self.gutter;
        let slim = length / deep;
        let long = match slim {
            s if s <= 50.0 => 1.0,
            s if s <= 200.0 => 1.0 - 0.2 / 150.0 * (s - 50.0),
            s => (0.8 - 0.2 / 300.0 * (s - 200.0)).max(0.6),
        };
        let area = wide * deep;
        // A to the power of 1.25
        let whole = area * area.sqrt().sqrt();
        0.9 * long * 3.48e-5 * (deep / wide).sqrt().sqrt() * whole
    }
}

/// What an outlet in a flat roof takes with 35 mm of water round it, in litres a second (DN 70 to
/// 100; alwitra, Flat roof drainage, 2019, p. 26).
pub const OUTLET: f64 = 6.9;
/// Outlets of a flat roof are no farther apart (the same, p. 3).
pub const APART: Mm = 20_000.0;
/// A wall round a roof up to this height is a parapet.
pub const PARAPET: Mm = 1500.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrainPart {
    Gutter,
    /// From the gutter or outlet down, beside the wall or in a shaft.
    Pipe,
    /// Through the edge of a flat roof, or down beside a shaft.
    Outlet,
    /// A hole in the parapet for when the outlets are blocked.
    Overflow,
}

/// A part of the way of a roof's water. It belongs to the level of its roof.
#[derive(Debug, Clone, PartialEq)]
pub struct Drain {
    pub drain_type: String,
    /// The slab.
    pub roof: String,
    pub part: DrainPart,
    /// The low side it is on; `None` for what goes into a shaft.
    pub side: Option<Look>,
    /// Gutter: the edge of the roof, seen from outside from left to right. Pipe: its middle, and
    /// the edge of the roof, or the outlet, before it. Outlet: where the water goes in, and the
    /// middle of its pipe. Overflow: from inside to outside.
    pub ends: [Anchor; 2],
    /// Towards an outlet, in percent, if the model says it.
    pub fall: Option<f64>,
}

/// The longest edge of a flat roof that looks to `side`, as a low side with all of the roof.
pub fn edge(outline: &[Point2], side: Look) -> Option<Eave> {
    let mut ring = outline.to_vec();
    if twice(&ring) < 0.0 {
        ring.reverse();
    }
    let (n, d) = (ring.len(), side.dir());
    let mut best: Option<Eave> = None;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
        let one = Eave {
            side,
            edge: [a, b],
            catch: ring.clone(),
        };
        let looks = ((b.y - a.y) * d.x - (b.x - a.x) * d.y) / l > 1.0 - 1e-6;
        if looks && best.as_ref().is_none_or(|o| o.length() < l - 1.0) {
            best = Some(one);
        }
    }
    best
}

/// The part of a flat roof whose water goes to each outlet: the nearest.
pub fn cells(outline: &[Point2], outlets: &[Point2]) -> Vec<Vec<Point2>> {
    let one = |i: usize| {
        let mut ring = outline.to_vec();
        for (_, o) in outlets.iter().enumerate().filter(|x| x.0 != i) {
            let q = outlets[i];
            let mid = Point2::new(f64::midpoint(o.x, q.x), f64::midpoint(o.y, q.y));
            let way = Point2::new(q.x - o.x, q.y - o.y);
            ring = clip(&ring, |x| dot(Point2::new(x.x - mid.x, x.y - mid.y), way));
        }
        ring
    };
    (0..outlets.len()).map(one).collect()
}

/// A low side of a roof.
#[derive(Debug, Clone, PartialEq)]
pub struct Eave {
    pub side: Look,
    /// The edge of the roof, eaves and all, from left to right seen from outside.
    pub edge: [Point2; 2],
    /// The part of the roof, in plan, whose water comes to it.
    pub catch: Vec<Point2>,
}

impl Eave {
    pub fn length(&self) -> Mm {
        let [a, b] = self.edge;
        (b.x - a.x).hypotenuse(b.y - a.y)
    }

    pub fn m2(&self) -> f64 {
        area(&self.catch) / 1e6
    }
}

/// The low sides of a roof over a convex `outline`; `None` where one of them is no straight side
/// that looks that way, as with a dome.
pub fn eaves(outline: &[Point2], pitch: &Pitch) -> Option<Vec<Eave>> {
    let to = match pitch.curve {
        Some(Curve::Dome { .. }) => return None,
        Some(Curve::Vault { along_x: true, .. }) => vec![Look::South, Look::North],
        Some(Curve::Vault { .. }) => vec![Look::West, Look::East],
        None => pitch.to.clone(),
    };
    let mut ring = outline.to_vec();
    if twice(&ring) < 0.0 {
        ring.reverse();
    }
    let plan = wider(&ring, pitch.eaves);
    let far = |l: Look| {
        let of = ring.iter().map(|q| dot(*q, l.dir()));
        of.fold(Mm::MIN, Mm::max)
    };
    let n = plan.len();
    let one = |side: Look| {
        let d = side.dir();
        let edge = (0..n)
            .map(|i| (plan[i], plan[(i + 1) % n]))
            .find(|(a, b)| {
                let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
                ((b.y - a.y) * d.x - (b.x - a.x) * d.y) / l > 1.0 - 1e-6
            })?;
        let mut catch = plan.clone();
        for other in to.iter().filter(|o| **o != side) {
            let (e, f, g) = (other.dir(), far(side), far(*other));
            // nearer to this side than to the other
            catch = clip(&catch, |q| (g - dot(q, e)) - (f - dot(q, d)));
        }
        Some(Eave {
            side,
            edge: [edge.0, edge.1],
            catch,
        })
    };
    to.iter().map(|l| one(*l)).collect()
}

/// What comes to one downpipe of a low side.
#[derive(Debug, Clone, PartialEq)]
pub struct Share {
    /// How much of the gutter drains to it from the left and from the right.
    pub arms: [Mm; 2],
    /// Roof, for a metre of gutter.
    pub each: f64,
}

impl Share {
    pub fn m2(&self) -> f64 {
        (self.arms[0] + self.arms[1]) / 1000.0 * self.each
    }
}

/// Shares a low side out among downpipes at `places` along it: each point of the gutter drains to
/// the nearest.
pub fn serve(e: &Eave, places: &[Mm]) -> Vec<Share> {
    let each = e.m2() / (e.length() / 1000.0).max(1e-9);
    let mut at = places.to_vec();
    at.sort_by(f64::total_cmp);
    let one = |i: usize| {
        let left = match i {
            0 => at[0],
            _ => (at[i] - at[i - 1]) / 2.0,
        };
        let right = match at.get(i + 1) {
            Some(next) => (next - at[i]) / 2.0,
            None => e.length() - at[i],
        };
        let arms = [left.max(0.0), right.max(0.0)];
        Share { arms, each }
    };
    (0..at.len()).map(one).collect()
}

/// What is too little for its share of `rain`: what it is, what comes and what it takes, in litres
/// a second.
pub fn takes(t: &DrainType, share: &Share, rain: f64) -> Option<(&'static str, f64, f64)> {
    let water = |m: Mm| m / 1000.0 * share.each * rain;
    let long = share.arms[0].max(share.arms[1]);
    let gutter = ("gutter", water(long), t.gutter_takes(long));
    let pipe = ("pipe", share.m2() * rain, t.pipe_takes());
    [pipe, gutter].into_iter().find(|x| x.1 > x.2)
}

fn cube_root(v: f64) -> f64 {
    // from above, so that it settles without a swing
    let mut x = v.max(1.0);
    for _ in 0..80 {
        let next = (2.0 * x + v / (x * x)) / 3.0;
        if next >= x {
            break;
        }
        x = next;
    }
    x
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

/// Twice the area, above 0 if it goes round to the left.
fn twice(ring: &[Point2]) -> f64 {
    let Some(o) = ring.first() else { return 0.0 };
    let way = |i: usize| {
        let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
        (p.x - o.x) * (q.y - o.y) - (q.x - o.x) * (p.y - o.y)
    };
    (0..ring.len()).map(way).sum()
}

pub fn area(ring: &[Point2]) -> f64 {
    twice(ring).abs() / 2.0
}

/// The part of a convex ring where `keep` is not below 0; `keep` is linear.
pub fn clip(ring: &[Point2], keep: impl Fn(Point2) -> f64) -> Vec<Point2> {
    let mut out: Vec<Point2> = Vec::new();
    for (i, a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let (ka, kb) = (keep(*a), keep(b));
        if ka >= 0.0 {
            out.push(*a);
        }
        if (ka > 0.0 && kb < 0.0) || (ka < 0.0 && kb > 0.0) {
            let t = ka / (ka - kb);
            out.push(Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t));
        }
    }
    let close = |a: Point2, b: Point2| (a.x - b.x).hypotenuse(a.y - b.y) < 1e-6;
    out.dedup_by(|a, b| close(*a, *b));
    while out.len() > 1 && close(out[0], out[out.len() - 1]) {
        out.pop();
    }
    out
}

/// A convex ring that goes round to the left with every side moved out by `d`.
pub fn wider(ring: &[Point2], d: Mm) -> Vec<Point2> {
    let n = ring.len();
    let side = |i: usize| {
        let (a, b) = (ring[i % n], ring[(i + 1) % n]);
        let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
        let out = Point2::new((b.y - a.y) / l, -(b.x - a.x) / l);
        (out, dot(a, out) + d)
    };
    (0..n)
        .map(|i| {
            let ((p, c), (q, e)) = (side(i + n - 1), side(i));
            let det = p.x * q.y - p.y * q.x;
            if det.abs() < 1e-9 {
                return Point2::new(ring[i].x + q.x * d, ring[i].y + q.y * d);
            }
            Point2::new((c * q.y - e * p.y) / det, (p.x * e - q.x * c) / det)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_what_the_source_says() {
        let t = |diameter, gutter| DrainType {
            diameter,
            gutter,
            material: String::new(),
        };
        let pipe = |d| (t(d, (150.0, 100.0)).pipe_takes() * 10.0).round() / 10.0;
        assert_eq!([70.0, 80.0, 100.0, 125.0].map(pipe), [4.1, 5.9, 10.7, 19.4]);
        let g = t(100.0, (150.0, 100.0));
        assert!((g.gutter_takes(5000.0) - 4.7).abs() < 0.05);
        assert!((g.gutter_takes(20_000.0) / g.gutter_takes(5000.0) - 0.8).abs() < 1e-9);
    }

    #[test]
    fn a_hip_shares_its_water() {
        let q = |x, y| Point2::new(x, y);
        let ring = [q(0.0, 0.0), q(10e3, 0.0), q(10e3, 6e3), q(0.0, 6e3)];
        let all = |to: Vec<Look>| {
            let pitch = Pitch {
                percent: 40.0,
                to,
                eaves: 0.0,
                curve: None,
            };
            let m2 = |e: &Eave| (e.length(), e.m2().round());
            eaves(&ring, &pitch)
                .unwrap()
                .iter()
                .map(m2)
                .collect::<Vec<_>>()
        };
        use Look::*;
        assert_eq!(all(vec![East]), [(6e3, 60.0)]);
        assert_eq!(all(vec![North, South]), [(10e3, 30.0), (10e3, 30.0)]);
        let four = [(10e3, 21.0), (10e3, 21.0), (6e3, 9.0), (6e3, 9.0)];
        assert_eq!(all(vec![North, South, East, West]), four);
    }
}
