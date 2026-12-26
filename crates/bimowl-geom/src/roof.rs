// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Roof slabs that fall to one or more sides, and the walls that reach up to them (D-088).
//! Both are pieces with a level or parallel foot under a plane that falls; everything that only
//! knows upright prisms works with [`Pitched::slices`], which have the same volume.

use crate::{Mm, Point2, Prism, Profile, ccw};
use bimowl_core::math::Exact;
use bimowl_core::model::{Curve, Pitch, Track};

/// A slice climbs at most this much.
const STEP: Mm = 50.0;
/// The same on a round roof, which has many faces.
const ROUND: Mm = 200.0;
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
    /// A dome or a vault: its faces stand for a round one.
    pub curved: bool,
    /// The faces before holes were cut in them; empty without any. See [`Pitched::whole`].
    pub uncut: Vec<Face>,
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

/// The part of a convex ring where `keep` is not below 0; `keep` is linear.
pub(crate) fn clip(ring: &[Point2], keep: impl Fn(Point2) -> f64) -> Vec<Point2> {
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

/// One plane of a roof's top.
struct Plane {
    /// Unit way down.
    way: Point2,
    slope: f64,
    /// Height over the outline's lowest side where this is.
    at: Point2,
    up: Mm,
}

/// The planes of a roof's top: over an outline with `z` at its lowest side. The lowest of them
/// counts, so a round roof is many planes, each on a strip of it.
struct Planes {
    planes: Vec<Plane>,
    z: Mm,
}

/// A round roof turns by at most this much from one strip to the next, in radians.
const TURN: f64 = std::f64::consts::PI / 18.0;

impl Planes {
    fn new(outline: &[Point2], pitch: &Pitch, z: Mm) -> Planes {
        let far = |d: Point2| {
            let by = |a: &&Point2, b: &&Point2| dot(**a, d).total_cmp(&dot(**b, d));
            outline.iter().max_by(by).copied().unwrap_or_default()
        };
        let mut planes: Vec<Plane> = Vec::new();
        if let Some(curve) = pitch.curve {
            let wide = |of: fn(&Point2) -> f64| {
                let lo = outline.iter().map(of).fold(f64::MAX, f64::min);
                f64::midpoint(lo, outline.iter().map(of).fold(f64::MIN, f64::max))
            };
            let mid = Point2::new(wide(|q| q.x), wide(|q| q.y));
            let ways: Vec<Point2> = match curve {
                Curve::Vault { along_x: true, .. } => vec![(0.0, -1.0), (0.0, 1.0)],
                Curve::Vault { .. } => vec![(-1.0, 0.0), (1.0, 0.0)],
                Curve::Dome { .. } => {
                    let side = |i: usize| {
                        let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
                        let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
                        ((b.y - a.y) / l, -(b.x - a.x) / l)
                    };
                    (0..outline.len()).map(side).collect()
                }
            }
            .into_iter()
            .map(|(x, y)| Point2::new(x, y))
            .collect();
            for d in ways {
                let half = dot(sub(far(d), mid), d);
                for (r0, r1, up, slope) in strips(half, curve.rise()) {
                    planes.push(Plane {
                        way: d,
                        slope,
                        at: Point2::new(mid.x + d.x * r0, mid.y + d.y * r0),
                        up,
                    });
                    debug_assert!(r1 < r0);
                }
            }
        } else {
            let slope = pitch.percent / 100.0;
            planes.extend(pitch.to.iter().map(|l| Plane {
                way: l.dir(),
                slope,
                at: far(l.dir()),
                up: 0.0,
            }));
        }
        Planes { planes, z }
    }

    /// Height over the outline's lowest side by plane `i`.
    fn up(&self, i: usize, q: Point2) -> Mm {
        let p = &self.planes[i];
        p.up - p.slope * dot(sub(q, p.at), p.way)
    }

    /// The lowest plane over `q`.
    fn over(&self, q: Point2) -> usize {
        let by = |a: &usize, b: &usize| self.up(*a, q).total_cmp(&self.up(*b, q));
        (0..self.planes.len()).min_by(by).unwrap_or(0)
    }

    fn faces(&self, plan: &[Point2], foot: Foot) -> Vec<Face> {
        let n = self.planes.len();
        (0..n)
            .filter_map(|i| {
                let mut ring = plan.to_vec();
                for j in (0..n).filter(|j| *j != i) {
                    ring = clip(&ring, |q| self.up(j, q) - self.up(i, q));
                }
                // where many strips meet, corners all but fall together
                let short = |a: Point2, b: Point2| (a.x - b.x).hypotenuse(a.y - b.y) < SMALL;
                ring.dedup_by(|a, b| short(*a, *b));
                while ring.len() > 1 && short(ring[0], ring[ring.len() - 1]) {
                    ring.pop();
                }
                let Plane { way, slope, at, up } = self.planes[i];
                (area(&ring) > SMALL).then(|| Face {
                    ring,
                    at,
                    z: self.z + up,
                    climb: Point2::new(-way.x * slope, -way.y * slope),
                    foot,
                })
            })
            .collect()
    }
}

/// A round roof from its foot to its crown, as strips that rise straight: the distance of both ends
/// of each from the middle, how high it starts and how steep it is.
fn strips(half: Mm, rise: Mm) -> Vec<(Mm, Mm, Mm, f64)> {
    let r = (half * half + rise * rise) / (2.0 * rise);
    let turn = 2.0 * (rise / half).arctangent();
    let n = (turn / TURN - 1e-9).ceil().max(2.0) as usize;
    let at = |i: usize| {
        let (sin, cos) = (turn * (n - i) as f64 / n as f64).sine_cosine();
        (r * sin, r * cos - (r - rise))
    };
    (0..n)
        .map(|i| {
            let ((r0, h0), (r1, h1)) = (at(i), at(i + 1));
            (r0, r1, h0, (h1 - h0) / (r0 - r1))
        })
        .collect()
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
        // a round roof is as thick upright everywhere, so that its strips meet below too
        let under = thickness * (pitch.percent / 100.0).hypotenuse(1.0);
        let planes = Planes::new(&outline, pitch, z + under);
        let plan = wider(&outline, pitch.eaves);
        let slab = Pitched {
            faces: planes.faces(&plan, Foot::Under(under)),
            inner: planes.faces(&outline, Foot::Under(under)),
            curved: pitch.curve.is_some(),
            uncut: Vec::new(),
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

    /// See [`Pitched::cut`].
    pub fn cut(&mut self, hole: &[Point2]) -> Option<(Mm, Mm)> {
        self.slab.cut(hole)
    }

    /// The face over `q`, also where a hole has taken it.
    pub fn face(&self, q: Point2) -> Option<&Face> {
        let by = |a: &&Face, b: &&Face| a.top(q).total_cmp(&b.top(q));
        self.slab.whole().iter().min_by(by)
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
        for i in 0..self.planes.planes.len() {
            let (a, b) = (self.planes.up(i, p), self.planes.up(i, q));
            cross(a - floor, b - floor);
            for j in i + 1..self.planes.planes.len() {
                cross(a - self.planes.up(j, p), b - self.planes.up(j, q));
            }
        }
        out.sort_by(f64::total_cmp);
        out.dedup_by(|a, b| (*a - *b).abs() < SMALL);
        // planes also cross where another one is lower: no break in the roof
        let over = |a: Mm, b: Mm| self.planes.over(line.at((a + b) / 2.0, 0.0).0);
        let lies = |u: Mm| (self.underside(line.at(u, 0.0).0) - z0).abs() < SMALL;
        let mut kept = vec![out[0]];
        for w in out.windows(3) {
            if lies(w[1]) || over(w[0], w[1]) != over(w[1], w[2]) {
                kept.push(w[1]);
            }
        }
        kept.extend(out.last().filter(|_| out.len() > 1));
        kept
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
                let Plane { way, slope, .. } = self.planes.planes[i];
                // its top is level across the wall
                let k = -slope * dot(way, dir);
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
            curved: false,
            uncut: Vec::new(),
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
    fn slices(&self, step: Mm) -> Vec<Prism> {
        let up = |q: &Point2| dot(self.climb, sub(*q, self.at));
        let lo = self.ring.iter().map(up).fold(f64::MAX, f64::min);
        let hi = self.ring.iter().map(up).fold(f64::MIN, f64::max);
        let n = ((hi - lo) / step - 1e-9).ceil().max(1.0) as usize;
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

/// A convex ring without what lies in a convex hole, as convex pieces, and what the hole takes.
fn less(ring: &[Point2], hole: &[Point2]) -> (Vec<Vec<Point2>>, Vec<Point2>) {
    let mut left = Vec::new();
    let mut rest = ring.to_vec();
    for (i, a) in hole.iter().enumerate() {
        let b = hole[(i + 1) % hole.len()];
        let inward = Point2::new(a.y - b.y, b.x - a.x);
        let past = |q: Point2| -dot(sub(q, *a), inward);
        let out = clip(&rest, past);
        if area(&out) > 1e-3 {
            left.push(out);
        }
        rest = clip(&rest, |q| -past(q));
        if area(&rest) < 1e-3 {
            return (vec![ring.to_vec()], Vec::new());
        }
    }
    (left, rest)
}

impl Pitched {
    /// Takes a convex hole, counter-clockwise, out of the faces, upright. Says how low and how
    /// high they reach there; `None` if it is beside them.
    pub fn cut(&mut self, hole: &[Point2]) -> Option<(Mm, Mm)> {
        let mut reach: Option<(Mm, Mm)> = None;
        let whole = self.whole().to_vec();
        for f in &whole {
            for q in less(&f.ring, hole).1 {
                let (a, b) = reach.unwrap_or((Mm::MAX, Mm::MIN));
                reach = Some((a.min(f.bottom(q)), b.max(f.top(q))));
            }
        }
        reach?;
        let pieces = |all: &[Face]| -> Vec<Face> {
            let of = |f: &Face| {
                let left = less(&f.ring, hole).0.into_iter();
                let f = f.clone();
                left.map(move |ring| Face { ring, ..f.clone() })
            };
            all.iter().flat_map(of).collect()
        };
        (self.faces, self.inner) = (pieces(&self.faces), pieces(&self.inner));
        self.uncut = whole;
        if let Profile::Polygon { holes, .. } = &mut self.plan {
            holes.push(hole.to_vec());
        }
        reach
    }

    /// The faces as if there were no holes.
    pub fn whole(&self) -> &[Face] {
        match self.uncut.is_empty() {
            true => &self.faces,
            false => &self.uncut,
        }
    }

    pub fn slices(&self) -> Vec<Prism> {
        let step = if self.curved { ROUND } else { STEP };
        self.faces.iter().flat_map(|f| f.slices(step)).collect()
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
        let at = self.whole().iter().map(|f| f.bottom(q));
        at.reduce(f64::min)
    }

    /// Height of the top at `q`.
    pub fn top(&self, q: Point2) -> Option<Mm> {
        self.whole().iter().map(|f| f.top(q)).reduce(f64::min)
    }

    /// Area of the faces along their slope.
    pub fn surface(&self) -> f64 {
        let face = |f: &Face| area(&f.ring) * (f.percent() / 100.0).hypotenuse(1.0);
        self.faces.iter().map(face).sum()
    }

    /// Highest point of the top.
    pub fn highest(&self) -> Mm {
        let tops = |f: &Face| f.ring.iter().map(|q| f.top(*q)).fold(f64::MIN, f64::max);
        self.faces.iter().map(tops).fold(f64::MIN, f64::max)
    }
}
