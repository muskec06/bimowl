// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Roof slabs that fall to one or more sides, and the walls that reach up to them (D-088).
//! Both are pieces with a level or parallel foot under a plane that falls; everything that only
//! knows upright prisms works with [`Pitched::slices`], which have the same volume.

use crate::{Mm, Point2, Prism, Profile, ccw};
use bimowl_core::math::Exact;
use bimowl_core::model::{Pitch, Track};

/// A slice climbs at most this much.
const STEP: Mm = 50.0;
/// What is smaller than this (mm, mm²) is left out.
const SMALL: Mm = 1.0;

/// Where a piece ends below.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Foot {
    /// So much under its top, measured upright.
    Under(Mm),
    /// At one height.
    Level(Mm),
}

/// A convex piece under one plane.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    /// Plan, counter-clockwise.
    pub ring: Vec<Point2>,
    /// The top is at height `z` over this point …
    pub at: Point2,
    pub z: Mm,
    /// … and climbs by so much per millimetre to the east and to the north.
    pub climb: Point2,
    pub foot: Foot,
}

/// The exact body of a roof slab or of a wall under one.
#[derive(Debug, Clone, PartialEq)]
pub struct Pitched {
    /// Plan of the whole.
    pub plan: Profile,
    pub faces: Vec<Face>,
    /// The faces of a slab as far as its outline, without the eaves.
    pub inner: Vec<Face>,
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

/// The part of a convex ring where `keep` is not below 0; `keep` is linear.
fn clip(ring: &[Point2], keep: impl Fn(Point2) -> f64) -> Vec<Point2> {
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

fn area(ring: &[Point2]) -> Mm {
    if ring.len() < 3 {
        return 0.0;
    }
    crate::signed_area(ring).abs()
}

/// Centre of area of a ring.
fn centre(ring: &[Point2]) -> Point2 {
    // measured from its first corner, so that far-away sites lose no digits
    let o = ring[0];
    let (mut a, mut x, mut y) = (0.0, 0.0, 0.0);
    for i in 0..ring.len() {
        let (p, q) = (sub(ring[i], o), sub(ring[(i + 1) % ring.len()], o));
        let w = p.x * q.y - q.x * p.y;
        a += w;
        x += w * (p.x + q.x) / 3.0;
        y += w * (p.y + q.y) / 3.0;
    }
    if a.abs() < 1e-9 {
        return o;
    }
    Point2::new(o.x + x / a, o.y + y / a)
}

/// A convex ring with every side moved out by `d`.
fn wider(ring: &[Point2], d: Mm) -> Vec<Point2> {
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

/// The planes of a roof's top: over an outline with `z` at its lowest side.
struct Planes {
    /// Unit way down, how far the outline reaches that way, and its farthest corner.
    sides: Vec<(Point2, Mm, Point2)>,
    slope: f64,
    z: Mm,
}

impl Planes {
    fn new(outline: &[Point2], pitch: &Pitch, z: Mm) -> Planes {
        let far = |d: Point2| {
            let by = |a: &&Point2, b: &&Point2| dot(**a, d).total_cmp(&dot(**b, d));
            let q = outline.iter().max_by(by).copied().unwrap_or_default();
            (d, dot(q, d), q)
        };
        Planes {
            sides: pitch.to.iter().map(|l| far(l.dir())).collect(),
            slope: pitch.percent / 100.0,
            z,
        }
    }

    /// Height over the outline's lowest side by plane `i`.
    fn up(&self, i: usize, q: Point2) -> Mm {
        self.slope * (self.sides[i].1 - dot(q, self.sides[i].0))
    }

    /// The lowest plane over `q`.
    fn over(&self, q: Point2) -> usize {
        let by = |a: &usize, b: &usize| self.up(*a, q).total_cmp(&self.up(*b, q));
        (0..self.sides.len()).min_by(by).unwrap_or(0)
    }

    fn faces(&self, plan: &[Point2], foot: Foot) -> Vec<Face> {
        let n = self.sides.len();
        (0..n)
            .filter_map(|i| {
                let mut ring = plan.to_vec();
                for j in (0..n).filter(|j| *j != i) {
                    ring = clip(&ring, |q| self.up(j, q) - self.up(i, q));
                }
                let (d, _, at) = self.sides[i];
                (area(&ring) > SMALL).then(|| Face {
                    ring,
                    at,
                    z: self.z,
                    climb: Point2::new(-d.x * self.slope, -d.y * self.slope),
                    foot,
                })
            })
            .collect()
    }
}

/// A roof slab as walls under it see it.
pub struct Roof {
    planes: Planes,
    /// Upright thickness.
    under: Mm,
    slab: Pitched,
}

impl Roof {
    /// `outline` is convex; `z` the height of the underside at its lowest side, `thickness` measured
    /// square to the faces.
    pub fn new(outline: Vec<Point2>, pitch: &Pitch, thickness: Mm, z: Mm) -> Roof {
        let outline = ccw(outline);
        let under = thickness * (pitch.percent / 100.0).hypotenuse(1.0);
        let planes = Planes::new(&outline, pitch, z + under);
        let plan = wider(&outline, pitch.eaves);
        let slab = Pitched {
            faces: planes.faces(&plan, Foot::Under(under)),
            inner: planes.faces(&outline, Foot::Under(under)),
            plan: Profile::poly(plan),
        };
        Roof {
            planes,
            under,
            slab,
        }
    }

    pub fn slab(&self) -> &Pitched {
        &self.slab
    }

    /// Whether `q` lies under the roof or on its edge.
    pub fn covers(&self, q: Point2) -> bool {
        match &self.slab.plan {
            Profile::Polygon { outer, .. } => crate::poly::covers(outer, &[q]),
            Profile::Circle { .. } => false,
        }
    }

    /// Height of the underside at `q`.
    pub fn underside(&self, q: Point2) -> Mm {
        self.planes.z + self.planes.up(self.planes.over(q), q) - self.under
    }

    /// The highest the underside gets along a line.
    pub fn highest(&self, line: &Track) -> Mm {
        let at = |u: &Mm| self.underside(line.at(*u, 0.0).0);
        let all = self.breaks(line, 0.0, line.length(), f64::MIN);
        all.iter().map(at).fold(f64::MIN, f64::max)
    }

    /// Where along a straight line the plane above changes or meets the height `z0`.
    fn breaks(&self, line: &Track, u0: Mm, u1: Mm, z0: Mm) -> Vec<Mm> {
        let (p, q) = (line.at(u0, 0.0).0, line.at(u1, 0.0).0);
        let floor = z0 + self.under - self.planes.z;
        let mut out = vec![u0, u1];
        let mut cross = |a: f64, b: f64| {
            // a linear value that is `a` at u0 and `b` at u1
            if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
                out.push(u0 + (u1 - u0) * a / (a - b));
            }
        };
        for i in 0..self.planes.sides.len() {
            let (a, b) = (self.planes.up(i, p), self.planes.up(i, q));
            cross(a - floor, b - floor);
            for j in i + 1..self.planes.sides.len() {
                cross(a - self.planes.up(j, p), b - self.planes.up(j, q));
            }
        }
        out.sort_by(f64::total_cmp);
        out.dedup_by(|a, b| (*a - *b).abs() < SMALL);
        out
    }

    /// A straight wall from `z0` up to the roof, in the given pieces along its line; `None` if
    /// there is no room for one.
    pub fn wall(&self, line: &Track, half: Mm, spans: &[(Mm, Mm)], z0: Mm) -> Option<Pitched> {
        let mut faces = Vec::new();
        for &(u0, u1) in spans {
            for w in self.breaks(line, u0, u1, z0).windows(2) {
                let (mid, dir) = line.at((w[0] + w[1]) / 2.0, 0.0);
                if self.underside(mid) - z0 < SMALL {
                    continue;
                }
                let i = self.planes.over(mid);
                let way = self.planes.sides[i].0;
                // its top is level across the wall
                let k = -self.planes.slope * dot(way, dir);
                let at = line.at(w[0], 0.0).0;
                faces.push(Face {
                    ring: ccw(line.strip((-half, half), w[0], w[1]).0),
                    at,
                    z: self.planes.z + self.planes.up(i, at) - self.under,
                    climb: Point2::new(dir.x * k, dir.y * k),
                    foot: Foot::Level(z0),
                });
            }
        }
        let (a, b) = (spans.first()?.0, spans.last()?.1);
        (!faces.is_empty()).then(|| Pitched {
            plan: Profile::poly(line.strip((-half, half), a, b).0),
            faces,
            inner: Vec::new(),
        })
    }
}

impl Face {
    /// Height of the top at `q`.
    pub fn top(&self, q: Point2) -> Mm {
        self.z + dot(self.climb, sub(q, self.at))
    }

    pub fn bottom(&self, q: Point2) -> Mm {
        match self.foot {
            Foot::Under(t) => self.top(q) - t,
            Foot::Level(z) => z,
        }
    }

    /// Climb by 100 along the plan.
    pub fn percent(&self) -> f64 {
        self.climb.x.hypotenuse(self.climb.y) * 100.0
    }

    /// Centre of its plan.
    pub fn centre(&self) -> Point2 {
        centre(&self.ring)
    }

    /// The same body as upright prisms in small steps.
    fn slices(&self) -> Vec<Prism> {
        let up = |q: &Point2| dot(self.climb, sub(*q, self.at));
        let lo = self.ring.iter().map(up).fold(f64::MAX, f64::min);
        let hi = self.ring.iter().map(up).fold(f64::MIN, f64::max);
        let n = ((hi - lo) / STEP - 1e-9).ceil().max(1.0) as usize;
        let at = |i: usize| lo + (hi - lo) * i as f64 / n as f64;
        (0..n)
            .filter_map(|i| {
                let mut ring = self.ring.clone();
                if n > 1 {
                    ring = clip(&ring, |q| up(&q) - at(i));
                    ring = clip(&ring, |q| at(i + 1) - up(&q));
                }
                let thin = area(&ring) < 1e-3;
                (!thin).then(|| {
                    let c = centre(&ring);
                    Prism {
                        z0: self.bottom(c),
                        z1: self.top(c),
                        profile: Profile::poly(ring),
                    }
                })
            })
            .collect()
    }
}

impl Pitched {
    pub fn slices(&self) -> Vec<Prism> {
        self.faces.iter().flat_map(Face::slices).collect()
    }

    /// A wall as a plan cut at `z` sees it: upright pieces that reach over `z` where it does,
    /// and others that end at or below it.
    pub fn at(&self, z: Mm) -> Vec<Prism> {
        let mut out = Vec::new();
        for f in &self.faces {
            let parts = [
                (clip(&f.ring, |q| f.top(q) - z), f64::MAX),
                (clip(&f.ring, |q| z - f.top(q)), z),
            ];
            for (ring, z1) in parts {
                if area(&ring) > SMALL {
                    let z0 = f.bottom(centre(&ring)).min(z);
                    let profile = Profile::poly(ring);
                    out.push(Prism { profile, z0, z1 });
                }
            }
        }
        out
    }

    /// Height of the underside at `q`, by the face over it or else the nearest one.
    pub fn underside(&self, q: Point2) -> Option<Mm> {
        // the faces of a roof are the lowest of their planes
        let at = self.faces.iter().map(|f| f.bottom(q));
        at.reduce(f64::min)
    }

    /// Height of the top at `q`.
    pub fn top(&self, q: Point2) -> Option<Mm> {
        self.faces.iter().map(|f| f.top(q)).reduce(f64::min)
    }

    /// Highest point of the top.
    pub fn highest(&self) -> Mm {
        let tops = |f: &Face| f.ring.iter().map(|q| f.top(*q)).fold(f64::MIN, f64::max);
        self.faces.iter().map(tops).fold(f64::MIN, f64::max)
    }
}
