// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Centre lines, sizes and types of imported elements, worked out from their prisms, so
//! that takeoff, clash, lint and drawings find what they expect of a model (D-049). Points
//! are anchors without a grid axis: plain offsets from the world origin.

use bimowl_core::math::Exact;
use bimowl_core::model::{
    Anchor, Arc, Back, Base, Beam, BeamType, Column, ColumnType, Door, DoorType, Drain, DrainPart,
    DrainType, Element, ElementData, Footing, FootingType, Frame, Grade, GridRef, Hang, Infill,
    Kind, Layer, Legs, Level, Lies, Lift, LiftType, Look, Mm, Opening, OpeningHost, Parking, Piece,
    PiecePlace, PieceType, Point2, Product, Project, Railing, RailingType, Ramp, Run, RunType,
    Section, Slab, SlabType, Space, Spot, Stair, StairType, Track, Wall, WallPath, WallType,
    Window, WindowType, Worn,
};
use bimowl_geom::{Geometry, Item, Prism, Profile};
use std::collections::BTreeMap;

/// What the file says about an element besides its geometry.
#[derive(Debug, Clone, Default)]
pub(crate) struct Said {
    /// Type name, or the usage of a space.
    pub ty: String,
    /// Width and height attributes of a door or window.
    pub size: Option<(Mm, Mm)>,
    /// Total thickness of the material layers.
    pub layers: Option<Mm>,
    /// The material layers, if there is more than one.
    pub built: Vec<Layer>,
    /// Area of the largest flat side, if the body went through a mesh.
    pub side: Option<f64>,
    /// Index of the element this one is cut into.
    pub host: Option<usize>,
    /// A slab whose object type is `BALCONY`.
    pub balcony: bool,
    /// A footing along a wall.
    pub strip: bool,
    /// Side and width of the aisle of a parking row.
    pub aisle: Option<(Look, Mm)>,
    /// Share of glass in a window or door, if its type tells.
    pub glazing: Option<f64>,
    /// What one sees of a window or door, if its type tells.
    pub look: Option<String>,
    /// The looks the type of anything else names.
    pub worn: Option<Worn>,
    /// What the type of a stair says, without its material.
    pub stair: Option<StairType>,
    /// The way a door opens, and whether its hinges are on the left then; `None`: two leaves.
    pub swing: Option<(Point2, Option<bool>)>,
    /// A door that slides.
    pub slides: bool,
    /// Pieces, section and medium of a duct, pipe or tray.
    pub run: Option<SaidRun>,
    pub piece: Option<SaidPiece>,
    pub rain: Option<SaidRain>,
    /// The space it is contained in.
    pub room: Option<String>,
}

/// A piece of furniture: `up` is its height in the world.
#[derive(Debug, Clone)]
pub(crate) struct SaidPiece {
    pub t: PieceType,
    pub spot: Spot,
    /// What it gives, or a cooler takes out.
    pub watts: Option<f64>,
    pub litres: Option<f64>,
    /// m³ of air an hour, and the share of heat it gets back.
    pub moves: Option<f64>,
    pub recovers: Option<f64>,
    pub product: Option<Product>,
}

/// A gutter, downpipe, outlet or overflow.
#[derive(Debug, Clone)]
pub(crate) struct SaidRain {
    pub part: DrainPart,
    /// The way of the water in plan, in the middle of the gutter or pipe.
    pub line: Option<(Point2, Point2)>,
    pub side: Option<Look>,
    /// Section by its type.
    pub size: Option<Section>,
}

#[derive(Debug, Clone)]
pub(crate) struct SaidRun {
    pub lines: Vec<(Point2, Point2)>,
    pub section: Section,
    pub medium: String,
}

fn anchor(p: Point2) -> Anchor {
    Anchor::at(GridRef::new("", "")).offset(p.x, p.y)
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

/// Corner points of a profile; a circle gives its square box.
pub(crate) fn points(p: &Profile) -> Vec<Point2> {
    match p {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center: c, radius } => {
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(x, y)| Point2::new(c.x + x * radius, c.y + y * radius))
                .to_vec()
        }
    }
}

/// Box around plan points, `u` along one of its sides.
#[derive(Debug, Clone, Copy)]
struct Band {
    u: Point2,
    along: (Mm, Mm),
    across: (Mm, Mm),
}

impl Band {
    fn new(solids: &[Prism], u: Point2) -> Band {
        let v = Point2::new(-u.y, u.x);
        let (mut along, mut across) = ((f64::MAX, f64::MIN), (f64::MAX, f64::MIN));
        for q in solids.iter().flat_map(|s| points(&s.profile)) {
            let (a, b) = (dot(q, u), dot(q, v));
            along = (along.0.min(a), along.1.max(a));
            across = (across.0.min(b), across.1.max(b));
        }
        Band { u, along, across }
    }
    fn length(&self) -> Mm {
        self.along.1 - self.along.0
    }
    fn width(&self) -> Mm {
        self.across.1 - self.across.0
    }
    fn turned(self) -> Band {
        Band {
            u: Point2::new(-self.u.y, self.u.x),
            along: self.across,
            across: (-self.along.1, -self.along.0),
        }
    }
    /// Point at `a` along the middle of the band.
    fn at(&self, a: Mm) -> Point2 {
        let m = (self.across.0 + self.across.1) / 2.0;
        Point2::new(self.u.x * a - self.u.y * m, self.u.y * a + self.u.x * m)
    }
    fn ends(&self) -> (Point2, Point2) {
        (self.at(self.along.0), self.at(self.along.1))
    }
    /// The band pointing east, or north when it runs along y.
    fn eastward(self) -> Band {
        let flip = self.u.x < -1e-9 || (self.u.x.abs() <= 1e-9 && self.u.y < 0.0);
        if flip { self.turned().turned() } else { self }
    }
}

/// A circle, also one written with many corners.
fn is_round(p: &Profile) -> bool {
    let Profile::Polygon { outer, .. } = p else {
        return true;
    };
    let c = middle(outer);
    let far = |q: &Point2| (q.x - c.x).hypotenuse(q.y - c.y);
    let (lo, hi) = outer
        .iter()
        .map(far)
        .fold((f64::MAX, f64::MIN), |(a, b), r| (a.min(r), b.max(r)));
    outer.len() >= 12 && hi - lo < 1.0
}

/// Middle of the corners of a ring.
fn middle(ring: &[Point2]) -> Point2 {
    let n = ring.len().max(1) as f64;
    let sum = |f: fn(&Point2) -> f64| ring.iter().map(f).sum::<f64>() / n;
    Point2::new(sum(|q| q.x), sum(|q| q.y))
}

/// How far the head of a column cut into layers is beside its foot, in whole millimetres.
fn lean(solids: &[Prism]) -> Point2 {
    let by_z = |a: &&Prism, b: &&Prism| a.z0.total_cmp(&b.z0);
    let (Some(a), Some(b)) = (solids.iter().min_by(by_z), solids.iter().max_by(by_z)) else {
        return Point2::default();
    };
    let mid = |s: &Prism| (middle(&points(&s.profile)), (s.z0 + s.z1) / 2.0);
    let ((p, za), (q, zb)) = (mid(a), mid(b));
    if zb - za < 1.0 {
        return Point2::default();
    }
    let k = (b.z1 - a.z0) / (zb - za);
    let v = Point2::new(((q.x - p.x) * k).round(), ((q.y - p.y) * k).round());
    // what is thicker on one side only does not lean
    if v.x.hypotenuse(v.y) < 20.0 {
        Point2::default()
    } else {
        v
    }
}

/// A wall cut into layers that lie beside each other all the way up: its lowest layer, and how far
/// its head is beside its foot, to the right of the given line in it.
fn leaning(solids: &[Prism]) -> Option<(&Prism, impl Fn(&Track) -> Mm)> {
    let mut up: Vec<&Prism> = solids.iter().collect();
    up.sort_by(|a, b| a.z0.total_cmp(&b.z0));
    let level = up.windows(2).all(|w| (w[0].z1 - w[1].z0).abs() < 1.0);
    let (Some(low), Some(high), true) = (up.first().copied(), up.last().copied(), level) else {
        return None;
    };
    let wide = |s: &Prism| match bow(std::slice::from_ref(s)) {
        Some((_, t)) => t,
        None => long_band(std::slice::from_ref(s)).width(),
    };
    if up.len() < 2 || (wide(low) - wide(high)).abs() > 1.0 {
        return None;
    }
    let k = (high.z1 - low.z0) / ((high.z0 + high.z1 - low.z0 - low.z1) / 2.0);
    let of = high.clone();
    let across = move |line: &Track| {
        let q = match bow(std::slice::from_ref(&of)) {
            Some((t, _)) => t.at(t.length() / 2.0, 0.0).0,
            None => middle(&points(&of.profile)),
        };
        let to = line.local(q).1;
        ((0.0 - to) * k).round()
    };
    Some((low, across))
}

/// Box along the longest edge of the solids, its longer side along `u`.
fn long_band(solids: &[Prism]) -> Band {
    let mut best = (0.0, Point2::new(1.0, 0.0));
    for s in solids {
        let q = points(&s.profile);
        for i in 0..q.len() {
            let (a, b) = (q[i], q[(i + 1) % q.len()]);
            let l = (b.x - a.x).hypotenuse(b.y - a.y);
            if l > best.0 + 0.01 {
                best = (l, Point2::new((b.x - a.x) / l, (b.y - a.y) / l));
            }
        }
    }
    let b = Band::new(solids, best.1);
    if b.width() > b.length() + 0.01 {
        b.turned()
    } else {
        b
    }
}

/// The smallest box along an edge of the solids: a ramp comes in triangles, with edges across.
fn close_band(solids: &[Prism]) -> Band {
    let edges = solids.iter().flat_map(|s| {
        let q = points(&s.profile);
        let n = q.len();
        (0..n).map(move |i| {
            let (a, b) = (q[i], q[(i + 1) % n]);
            Point2::new(b.x - a.x, b.y - a.y)
        })
    });
    let mut best: Option<(f64, Band)> = None;
    for d in edges {
        let l = d.x.hypotenuse(d.y);
        if l < 1.0 {
            continue;
        }
        let b = Band::new(solids, Point2::new(d.x / l, d.y / l));
        let size = b.width() * b.length();
        if best.as_ref().is_none_or(|x| size < x.0 * 0.999) {
            best = Some((size, b));
        }
    }
    let Some((_, b)) = best else {
        return long_band(solids);
    };
    match b.width() > b.length() + 0.01 {
        true => b.turned(),
        false => b,
    }
}

/// Two flights and a landing, as our own export writes them: steps of one size in two rows, and
/// one larger piece half way. The first flight, its width, and the way back.
fn turning(solids: &[Prism]) -> Option<(Point2, Point2, Mm, Back)> {
    let mut all: Vec<&Prism> = solids.iter().collect();
    all.sort_by(|a, b| a.z1.total_cmp(&b.z1));
    let half = all.len() / 2;
    if all.len() < 5 || all.len().is_multiple_of(2) {
        return None;
    }
    let mid = |s: &Prism| {
        let q = points(&s.profile);
        let n = q.len().max(1) as f64;
        let (x, y) = q.iter().fold((0.0, 0.0), |(x, y), q| (x + q.x, y + q.y));
        Point2::new(x / n, y / n)
    };
    let (landing, size) = (all[half].profile.area(), all[0].profile.area());
    let steps = |i: usize| i != half;
    let even = |i: usize| (all[i].profile.area() / size - 1.0).abs() < 0.01;
    if landing < 1.5 * size || !(0..all.len()).filter(|i| steps(*i)).all(even) {
        return None;
    }
    let (a, b, c) = (mid(all[0]), mid(all[half - 1]), mid(all[half + 1]));
    let far = (b.x - a.x).hypotenuse(b.y - a.y);
    let tread = far / (half - 1) as f64;
    if tread < 1.0 {
        return None;
    }
    let u = Point2::new((b.x - a.x) / far, (b.y - a.y) / far);
    let on = |q: Point2, by: Mm| Point2::new(q.x + u.x * by, q.y + u.y * by);
    let beside = (c.x - b.x) * u.y - (c.y - b.y) * u.x;
    let width = size / tread;
    let back = Back {
        beside,
        landing: landing / (beside.abs() + width),
    };
    (beside.abs() > width - 1.0).then_some((on(a, -tread / 2.0), on(b, tread / 2.0), width, back))
}

/// The type of a stair, if our own file tells one.
fn made(all: &mut BTreeMap<String, StairType>, s: &Said, material: &str) -> String {
    let Some(own) = s.stair.as_ref().filter(|_| !s.ty.is_empty()) else {
        return String::new();
    };
    let t = StairType {
        material: material.to_string(),
        strings: match own.strings.as_str() {
            "" => material.to_string(),
            w => w.to_string(),
        },
        ..own.clone()
    };
    all.entry(s.ty.clone()).or_insert(t);
    s.ty.clone()
}

/// The most a step of the stair may have: bimowl's own unless there are more steps than that needs.
fn riser(steps: &[Prism], rise: Mm) -> Mm {
    let mut tops: Vec<Mm> = steps.iter().map(|s| s.z1).collect();
    tops.sort_by(Mm::total_cmp);
    let one = tops.windows(2).map(|w| w[1] - w[0]).find(|h| *h > 1.0);
    match one {
        Some(h) if (rise / h).round() as usize != Stair::risers(rise, Stair::MAX_RISER) => h + 0.01,
        _ => Stair::MAX_RISER,
    }
}

/// Centre band and thickness of a wall. A wall shorter than it is thick is told by its
/// layers; one that is not straight gets the thickness of a strip with its area and outline.
fn wall_band(solids: &[Prism], layers: Option<Mm>) -> (Band, Mm) {
    let mut b = long_band(solids);
    if let Some(t) = layers
        && (b.length() - t).abs() < 1.0
        && (b.width() - t).abs() > 1.0
    {
        b = b.turned();
    }
    let area: Mm = solids.iter().map(|s| s.profile.area()).sum();
    let one = solids.len() == 1;
    let t = if one && area < 0.9 * b.length() * b.width() {
        // strip of length l and thickness t: area l·t, outline 2(l + t)
        let half = solids[0].profile.perimeter() / 2.0;
        (half - (half * half - 4.0 * area).max(0.0).sqrt()) / 2.0
    } else {
        b.width()
    };
    (b.eastward(), t)
}

/// Line and thickness of a wall that is a strip along an arc: two rows of points, as many in
/// each, all across from each other at the same distance from one centre.
fn bow(solids: &[Prism]) -> Option<(Track, Mm)> {
    let [one] = solids else { return None };
    let q = points(&one.profile);
    let n = q.len() / 2;
    if !q.len().is_multiple_of(2) || n < 3 {
        return uneven(&q);
    }
    let dist = |a: Point2, b: Point2| (a.x - b.x).hypotenuse(a.y - b.y);
    let mid = |a: Point2, b: Point2| Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    (0..n)
        .find_map(|r| {
            let pair = |i: usize| (q[(r + i) % (2 * n)], q[(r + 2 * n - 1 - i) % (2 * n)]);
            let (a, z) = (pair(0), pair(n - 1));
            let width = dist(a.0, a.1);
            let even = (0..n).all(|i| (dist(pair(i).0, pair(i).1) - width).abs() < 0.02 * width);
            let long: Mm = (1..n).map(|i| dist(pair(i - 1).0, pair(i).0)).sum();
            if !even || (dist(z.0, z.1) - width).abs() > 1.0 || long < width {
                return None;
            }
            // the lines across the first two meet in the centre
            let (b0, b1) = pair(1);
            let (d, e) = (
                Point2::new(a.1.x - a.0.x, a.1.y - a.0.y),
                Point2::new(b1.x - b0.x, b1.y - b0.y),
            );
            let den = d.x * e.y - d.y * e.x;
            if den.abs() < 1e-6 * width * width {
                return None;
            }
            let k = ((b0.x - a.0.x) * e.y - (b0.y - a.0.y) * e.x) / den;
            let o = Point2::new(a.0.x + d.x * k, a.0.y + d.y * k);
            let (start, end) = (mid(a.0, a.1), mid(z.0, z.1));
            let radius = dist(o, start);
            let round = (0..n).all(|i| {
                let (x, y) = pair(i);
                (dist(o, mid(x, y)) - radius).abs() < 0.01 * radius
            });
            if !round || (dist(o, end) - radius).abs() > 1.0 {
                return None;
            }
            // the middle: half the turn of all steps from the start
            let angle = |p: Point2| (p.y - o.y).arctangent2(p.x - o.x);
            let step = |i: usize| {
                let (p, q) = (mid(pair(i - 1).0, pair(i - 1).1), mid(pair(i).0, pair(i).1));
                let t = angle(q) - angle(p);
                t - (t / std::f64::consts::TAU).round() * std::f64::consts::TAU
            };
            let half = (1..n).map(step).sum::<f64>() / 2.0;
            let (s, c) = half.sine_cosine();
            let v = Point2::new(start.x - o.x, start.y - o.y);
            let m = Point2::new(o.x + v.x * c - v.y * s, o.y + v.x * s + v.y * c);
            let rise = Arc::through(start, m, end).rise();
            Some((Track::bow(start, end, rise), width))
        })
        .or_else(|| uneven(&q))
}

/// The same for a wide strip, whose longer side is written with more points than the other.
fn uneven(q: &[Point2]) -> Option<(Track, Mm)> {
    let len = q.len();
    let dist = |a: Point2, b: Point2| (a.x - b.x).hypotenuse(a.y - b.y);
    let mid = |a: Point2, b: Point2| Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let halves = (len / 3).max(5)..=len.saturating_sub(5).min(2 * len / 3);
    halves.into_iter().find_map(|n| {
        (0..len).find_map(|r| {
            let at = |i: usize| q[(r + i) % len];
            let (a, z) = ((at(0), at(len - 1)), (at(n - 1), at(n)));
            let width = dist(a.0, a.1);
            if (dist(z.0, z.1) - width).abs() > 1.0 {
                return None;
            }
            // every step of a side turns by the same angle: take one in its middle
            let i = n / 2;
            let (p, o, s) = (at(i - 1), at(i), at(i + 1));
            let (d, e) = ((o.x - p.x, o.y - p.y), (s.x - o.x, s.y - o.y));
            let one = (d.0 * e.1 - d.1 * e.0).arctangent2(d.0 * e.0 + d.1 * e.1);
            let turn = one * (n - 1) as f64;
            let (start, end) = (mid(a.0, a.1), mid(z.0, z.1));
            let rise = dist(start, end) / 2.0 * (turn / 4.0).tangent();
            if one.abs() < 1e-6 || !(1.0..1e9).contains(&rise.abs()) {
                return None;
            }
            let arc = Arc::new(start, end, rise);
            let (o, radius) = (arc.center(), arc.radius());
            let far = dist(o, a.0) - radius;
            // inner points stand outside the circle, so that the chords keep its area
            let out = (radius * one * one / 8.0).min(0.25 * width);
            let on = |i: usize| {
                let side = if i < n { far } else { -far };
                (dist(o, at(i)) - radius - side).abs() < out.max(0.05 * width)
            };
            let strip = arc.length() > width && (far.abs() - width / 2.0).abs() < 1.0;
            (strip && (0..len).all(on)).then(|| (Track::bow(start, end, rise), width))
        })
    })
}

/// How long a ramp is half as steep at its ends, if that is no more than a third of it: the middle is steeper
/// than from end to end.
fn ease(solids: &[Prism], line: &Track, up: Mm) -> Mm {
    let length = line.length();
    // the middle of a slice and its height
    let at = |s: &Prism| {
        let q = points(&s.profile);
        let n = q.len().max(1) as f64;
        let of = |f: fn(&Point2) -> Mm| q.iter().map(f).sum::<f64>() / n;
        (line.local(Point2::new(of(|q| q.x), of(|q| q.y))).0, s.z1)
    };
    let inner = |x: &(Mm, Mm)| x.0 > length / 3.0 && x.0 < length / 1.5;
    let mut all: Vec<(Mm, Mm)> = solids.iter().map(at).filter(inner).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (Some(a), Some(b)) = (all.first(), all.last()) else {
        return 0.0;
    };
    let steep = (b.1 - a.1) / (b.0 - a.0).max(1.0);
    let ease = ((length - up / steep.max(1e-6)) / 100.0).round() * 100.0;
    if (500.0..length / 3.0).contains(&ease) {
        ease
    } else {
        0.0
    }
}

/// The legs of a ramp with landings, `None` for one without: its slices, each a band between two
/// heights, lie where such a ramp would have them. It starts at `z`.
fn legs(solids: &[Prism], line: &Track, z: Mm, up: Mm) -> Option<Legs> {
    let middle = |s: &Prism| {
        let q = points(&s.profile);
        let u = q.iter().map(|q| line.local(*q).0);
        let (a, b) = u.fold((f64::MAX, f64::MIN), |(a, b), u| (a.min(u), b.max(u)));
        (f64::midpoint(a, b), s.z1 - z)
    };
    let mut all: Vec<(Mm, Mm)> = solids.iter().map(middle).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let first = *all.first()?;
    let steep = first.1 / first.0.max(1e-9);
    let flat = line.length() - up / steep.max(1e-9);
    (2..=40usize).find_map(|n| {
        let rest = (flat / (n - 1) as Mm / 10.0).round() * 10.0;
        let legs = Legs { n, rest };
        let grade = Grade {
            length: line.length(),
            up,
            ease: 0.0,
            legs: Some(legs),
        };
        let fits = |x: &(Mm, Mm)| (grade.height(x.0) - x.1).abs() < 2.0;
        (rest > 400.0 && all.iter().all(fits)).then_some(legs)
    })
}

/// Centre line and width of a ramp that goes up along an arc: its corners lie on two circles
/// around one centre. `plan` is its area in plan.
fn winding(solids: &[Prism], plan: f64) -> Option<(Track, Mm)> {
    let dist = |a: Point2, b: Point2| (a.x - b.x).hypotenuse(a.y - b.y);
    let mut by_top: Vec<&Prism> = solids.iter().collect();
    by_top.sort_by(|a, b| a.z1.total_cmp(&b.z1));
    let middle = |s: &&Prism| {
        let q = points(&s.profile);
        let n = q.len().max(1) as f64;
        let (x, y) = q.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
        Point2::new(x / n, y / n)
    };
    let mids: Vec<Point2> = by_top.iter().map(middle).collect();
    if mids.len() < 6 {
        return None;
    }
    let first = Arc::through(mids[0], mids[mids.len() / 2], mids[mids.len() - 1]);
    // a straight ramp has no centre near by
    if !first.radius().is_finite() || first.turn().abs() < 0.05 {
        return None;
    }
    let all: Vec<Point2> = solids.iter().flat_map(|s| points(&s.profile)).collect();
    let mut o = first.center();
    let radii = |o: Point2| {
        let r = all.iter().map(|q| dist(*q, o));
        r.fold((Mm::MAX, 0.0), |(a, b): (Mm, Mm), r| (a.min(r), b.max(r)))
    };
    // from the outer half to the rim itself
    for part in [
        0.5, 0.5, 0.5, 0.2, 0.2, 0.2, 0.05, 0.05, 0.05, 0.02, 0.02, 0.02,
    ] {
        let (r0, r1) = radii(o);
        let rim: Vec<Point2> = all
            .iter()
            .copied()
            .filter(|q| dist(*q, o) > r1 - (r1 - r0) * part)
            .collect();
        o = center(&rim)?;
    }
    let (r0, r1) = radii(o);
    // everything lies on one of the two sides, but for the chords
    let on = |q: &Point2| {
        let r = dist(*q, o);
        (r - r0).min(r1 - r) < 0.05 * (r1 - r0)
    };
    let edge = all.iter().filter(|q| on(q)).count();
    if edge * 10 < all.len() * 6 {
        return None;
    }
    // the turn from the middle, where the ends are far from the jump
    let m = mids[mids.len() / 2];
    let turn = |q: &Point2| {
        let (a, b) = (
            Point2::new(m.x - o.x, m.y - o.y),
            Point2::new(q.x - o.x, q.y - o.y),
        );
        (a.x * b.y - a.y * b.x).arctangent2(a.x * b.x + a.y * b.y)
    };
    let (t0, t1) = all
        .iter()
        .map(turn)
        .fold((0.0, 0.0), |(a, b): (f64, f64), t| (a.min(t), b.max(t)));
    // the inner side as deep as the area says: its chords reach further in
    let r0 = (r1 * r1 - 2.0 * plan / (t1 - t0)).max(0.0).sqrt();
    let r = (r0 + r1) / 2.0;
    let from = (m.y - o.y).arctangent2(m.x - o.x);
    let at = |t: f64| Point2::new(o.x + r * (from + t).cosine(), o.y + r * (from + t).sine());
    let (low, high) = if first.turn() > 0.0 {
        (t0, t1)
    } else {
        (t1, t0)
    };
    let (a, b) = (at(low), at(high));
    let rise = Arc::through(a, at((t0 + t1) / 2.0), b).rise();
    Some((Track::bow(a, b, rise), r1 - r0))
}

/// The centre of the circle that points lie on, by least squares.
fn center(q: &[Point2]) -> Option<Point2> {
    let n = q.len().max(1) as f64;
    let (mx, my) = q
        .iter()
        .fold((0.0, 0.0), |s, q| (s.0 + q.x / n, s.1 + q.y / n));
    let (mut xx, mut xy, mut yy, mut xz, mut yz) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for p in q {
        let (x, y) = (p.x - mx, p.y - my);
        let z = x * x + y * y;
        xx += x * x;
        xy += x * y;
        yy += y * y;
        xz += x * z;
        yz += y * z;
    }
    let den = 2.0 * (xx * yy - xy * xy);
    (den.abs() > 1e-6).then(|| {
        Point2::new(
            mx + (xz * yy - yz * xy) / den,
            my + (yz * xx - xz * xy) / den,
        )
    })
}

/// The way of a wall or railing: its arc if it has one.
fn path_of(bent: Option<&Track>, (start, end): (Point2, Point2)) -> WallPath {
    match bent {
        Some(x) => WallPath::Arc {
            start: anchor(x.a),
            end: anchor(x.b),
            rise: x.arc.map_or(0.0, |a| a.rise()),
        },
        None => WallPath::Between {
            start: anchor(start),
            end: anchor(end),
        },
    }
}

/// The middle of thin things that stand along an arc.
fn round_strip(solids: &[Prism]) -> Option<Track> {
    let all: Vec<Point2> = solids.iter().flat_map(|s| points(&s.profile)).collect();
    let o = center(&all)?;
    let r = all.iter().map(|q| (q.x - o.x).hypotenuse(q.y - o.y));
    let (r0, r1) = r.fold((Mm::MAX, 0.0), |(a, b): (Mm, Mm), r| (a.min(r), b.max(r)));
    let r = (r0 + r1) / 2.0;
    if !r.is_finite() || r > FLAT || r1 - r0 > 0.1 * r {
        return None;
    }
    // turns from its middle, where the ends are far from the jump
    let n = all.len().max(1) as f64;
    let (x, y) = all.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
    let m = Point2::new(x / n - o.x, y / n - o.y);
    let turn = |q: &Point2| {
        let b = Point2::new(q.x - o.x, q.y - o.y);
        (m.x * b.y - m.y * b.x).arctangent2(m.x * b.x + m.y * b.y)
    };
    let (t0, t1) = all
        .iter()
        .map(turn)
        .fold((0.0, 0.0), |(a, b): (f64, f64), t| (a.min(t), b.max(t)));
    let from = m.y.arctangent2(m.x);
    let at = |t: f64| Point2::new(o.x + r * (from + t).cosine(), o.y + r * (from + t).sine());
    let (a, b) = (at(t0), at(t1));
    let bow = Arc::through(a, at((t0 + t1) / 2.0), b);
    (bow.turn().abs() > 0.05).then(|| Track::bow(a, b, bow.rise()))
}

/// A railing up a flight: its line from the lower end, its height, and how high its foot is at
/// both ends. It comes as layers: where one begins it lies on the upper side of the hand rail,
/// where one ends on the lower side of the infill or a post.
fn climbing(solids: &[Prism]) -> Option<(Track, Mm, [Mm; 2])> {
    let top = solids.iter().max_by(|a, b| a.z1.total_cmp(&b.z1))?;
    let band = long_band(solids);
    let line = round_strip(solids).unwrap_or_else(|| {
        let (a, b) = band.ends();
        Track::line(a, b)
    });
    let reach = |s: &Prism| {
        let u = points(&s.profile).into_iter().map(|q| line.local(q).0);
        u.fold((Mm::MAX, Mm::MIN), |(a, b), u| (a.min(u), b.max(u)))
    };
    let len = line.length();
    let (from, to) = reach(top);
    // the hand rail of a level one is one piece
    if to - from > 0.7 * len || len < 1.0 {
        return None;
    }
    if from + to < len {
        let back = match line.arc {
            Some(x) => Track::bow(line.b, line.a, -x.rise()),
            None => Track::line(line.b, line.a),
        };
        return climbing_on(solids, back);
    }
    climbing_on(solids, line)
}

fn climbing_on(solids: &[Prism], line: Track) -> Option<(Track, Mm, [Mm; 2])> {
    let len = line.length();
    let mut over = Vec::new();
    let mut under = Vec::new();
    for s in solids {
        let u = points(&s.profile).into_iter().map(|q| line.local(q).0);
        let (a, b) = u.fold((Mm::MAX, Mm::MIN), |(a, b), u| (a.min(u), b.max(u)));
        let z = Mm::midpoint(s.z0, s.z1);
        if a > 1.0 {
            over.push((a, z));
        }
        if b < len - 1.0 {
            under.push((b, z));
        }
    }
    let last = over.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1))?;
    let far = over.iter().filter(|x| last.0 - x.0 > 0.2 * len);
    let k = far
        .map(|x| (last.1 - x.1) / (last.0 - x.0))
        .reduce(Mm::min)
        .filter(|k| *k > 0.0)?;
    let top = last.1 - k * last.0;
    let foot = under.iter().map(|x| x.1 - k * x.0).reduce(Mm::min)?;
    Some((line, top - foot, [foot, foot + k * len]))
}

/// A prism that is a strip along an arc, as one of four sides for each chord.
pub(crate) fn slices(s: &Prism) -> Option<Vec<Prism>> {
    bow(std::slice::from_ref(s))?;
    let q = points(&s.profile);
    let (n, m) = (q.len() / 2, q.len());
    // the strip starts where its own way across is shortest and the way on is not across
    let across = |r: usize| -> Mm {
        let far = |i: usize| (q[(r + i) % m], q[(r + m - 1 - i) % m]);
        let one = |(a, b): (Point2, Point2)| (a.x - b.x).hypotenuse(a.y - b.y);
        (0..n).map(|i| one(far(i))).sum()
    };
    let r = (0..n).min_by(|a, b| across(*a).total_cmp(&across(*b)))?;
    let quad = |i: usize| {
        vec![
            q[(r + i) % m],
            q[(r + i + 1) % m],
            q[(r + m - 2 - i) % m],
            q[(r + m - 1 - i) % m],
        ]
    };
    let one = |i: usize| Prism {
        profile: Profile::Polygon {
            outer: quad(i),
            holes: Vec::new(),
        },
        ..s.clone()
    };
    Some((0..n - 1).map(one).collect())
}

fn heights(solids: &[Prism]) -> (Mm, Mm) {
    solids
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), s| (a.min(s.z0), b.max(s.z1)))
}

/// Files `t` under `name` and returns the name used: an unnamed type is called after its
/// size, and a name already taken by a type of another size gets the size appended.
fn file_type<T>(
    map: &mut BTreeMap<String, T>,
    (kind, name, size): (Kind, &str, String),
    t: T,
    same: impl Fn(&T, &T) -> bool,
) -> String {
    let own = if name.is_empty() {
        format!("{kind}-{size}")
    } else {
        name.to_string()
    };
    let key = match map.get(&own) {
        Some(old) if !same(old, &t) => format!("{own} {size}"),
        _ => own,
    };
    map.entry(key.clone()).or_insert(t);
    key
}

/// An arc of a larger radius is a straight line.
const FLAT: Mm = 1e6;

fn close(a: Mm, b: Mm) -> bool {
    (a - b).abs() <= 1.0
}

fn same_section(a: &Section, b: &Section) -> bool {
    match (a, b) {
        (Section::Rect { width: a, depth: b }, Section::Rect { width: c, depth: d }) => {
            close(*a, *c) && close(*b, *d)
        }
        (Section::Circle { diameter: a }, Section::Circle { diameter: b }) => close(*a, *b),
        _ => false,
    }
}

fn outline(solids: &[Prism]) -> Vec<Anchor> {
    // a pitched slab comes as layers: the hull of all of them
    if solids.iter().any(|s| (s.z0 - solids[0].z0).abs() > 1.0) {
        let all = solids.iter().flat_map(|s| points(&s.profile)).collect();
        return hull(all).into_iter().map(anchor).collect();
    }
    let p = solids.first().map(|s| points(&s.profile));
    p.unwrap_or_default().into_iter().map(anchor).collect()
}

/// A room under a slope comes in pieces and layers. It becomes one body on its floor, as high as it
/// is on the average, so that its area and its volume stay.
pub(crate) fn rooms(g: &mut Geometry) {
    let many = |it: &&mut Item| it.kind == Kind::Space && it.solids.len() > 1;
    for it in g.items.iter_mut().filter(many) {
        let volume: f64 = it.solids.iter().map(Prism::volume).sum();
        let (low, _) = heights(&it.solids);
        let floor = it.solids.iter().filter(|s| s.z0 < low + 1.0);
        let floor: Vec<Vec<Point2>> = floor.map(|s| points(&s.profile)).collect();
        let rings: Vec<&[Point2]> = floor.iter().map(Vec::as_slice).collect();
        let Some(Ok([ring])) = bimowl_geom::poly::union(&rings).map(<[Vec<Point2>; 1]>::try_from)
        else {
            continue;
        };
        let profile = Profile::Polygon {
            outer: straight(ring),
            holes: Vec::new(),
        };
        let z1 = low + volume / profile.area().max(1.0);
        it.solids = vec![Prism {
            profile,
            z0: low,
            z1,
        }];
    }
}

/// A ring without the points on its straight sides.
fn straight(ring: Vec<Point2>) -> Vec<Point2> {
    let n = ring.len();
    let turns = |i: &usize| {
        let (a, b, c) = (ring[(i + n - 1) % n], ring[*i], ring[(i + 1) % n]);
        let (x, y) = (c.x - a.x, c.y - a.y);
        ((b.x - a.x) * y - (b.y - a.y) * x).abs() > 0.5 * x.hypotenuse(y)
    };
    (0..n).filter(turns).map(|i| ring[i]).collect()
}

/// Convex outline around points, counter-clockwise.
pub(crate) fn hull(mut p: Vec<Point2>) -> Vec<Point2> {
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut half = |back: bool| {
        let mut h: Vec<Point2> = Vec::new();
        for q in &p {
            while let [.., a, b] = h[..] {
                if (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x) > 1.0 {
                    break;
                }
                h.pop();
            }
            h.push(*q);
        }
        if !back {
            p.reverse();
        }
        h.pop();
        h
    };
    let mut out = half(false);
    out.extend(half(true));
    out
}

/// Height of a flat slab; of a pitched one, its volume over its largest side.
fn slab_thickness(it: &Item, s: &Said) -> Mm {
    let (z0, z1) = heights(&it.solids);
    let volume: Mm = it.solids.iter().map(Prism::volume).sum();
    if let (true, Some(t)) = (it.solids.len() > 1, s.layers) {
        return t;
    }
    match s.side {
        Some(a) if it.solids.len() > 1 && a > 0.0 => (volume / a).min(z1 - z0),
        _ => z1 - z0,
    }
}

/// Types of gutters and pipes, whose sizes are said by two types of one name, or measured.
fn drains(p: &mut Project, g: &Geometry, said: &[Said]) {
    for (s, it) in said.iter().zip(&g.items) {
        let Some(x) = &s.rain else { continue };
        let name = match s.ty.as_str() {
            "" => "drain",
            ty => ty,
        };
        let t = p.types.drain.entry(name.to_string()).or_insert(DrainType {
            diameter: 100.0,
            gutter: (150.0, 100.0),
            material: it.material.clone(),
        });
        let (z0, z1) = heights(&it.solids);
        let round = it
            .solids
            .first()
            .map(|s| long_band(std::slice::from_ref(s)).width());
        match (x.part, &x.size) {
            (DrainPart::Gutter, Some(Section::Rect { width, depth })) => {
                t.gutter = (*width, *depth);
            }
            (DrainPart::Gutter, _) => t.gutter = (long_band(&it.solids).width(), z1 - z0),
            (_, Some(Section::Circle { diameter })) => t.diameter = *diameter,
            (DrainPart::Pipe, _) => t.diameter = round.unwrap_or(t.diameter),
            _ => {}
        }
    }
}

/// Rooms of the file by level: name and outline.
struct Rooms(Vec<(String, String, Vec<Point2>)>);

impl Rooms {
    fn of_file(p: &Project, g: &Geometry) -> Rooms {
        let all = p.elements.iter().zip(&g.items);
        let rooms = all.filter(|(_, it)| it.kind == Kind::Space);
        Rooms(
            rooms
                .map(|(e, it)| {
                    let ring = hull(it.solids.iter().flat_map(|s| points(&s.profile)).collect());
                    (e.level.clone(), e.name.clone(), ring)
                })
                .collect(),
        )
    }

    /// The room a piece stands in: the one the file says, the one its name begins with, or the
    /// smallest round it.
    fn of(&self, level: &str, piece: &str, said: Option<&String>, at: Point2) -> String {
        let here = || self.0.iter().filter(|r| r.0 == level);
        let named = |r: &&(String, String, Vec<Point2>)| {
            piece
                .strip_prefix(r.1.as_str())
                .is_some_and(|x| x.starts_with('.'))
        };
        let around = here().filter(|r| bimowl_geom::poly::inside(at, &r.2));
        let size = |r: &&(String, String, Vec<Point2>)| crate::mesh::signed_area(&r.2).abs();
        let hit = said
            .and_then(|s| here().find(|r| r.1 == *s))
            .or_else(|| here().filter(named).max_by_key(|r| r.1.len()))
            .or_else(|| around.min_by(|a, b| size(a).total_cmp(&size(b))));
        hit.map_or(String::new(), |r| r.1.clone())
    }
}

/// Fills in the data and the types of every element; `said` is parallel to the elements.
pub(crate) fn recover(p: &mut Project, g: &Geometry, said: &[Said]) {
    // walls first: doors and openings are measured along them
    let mut walls: BTreeMap<usize, Band> = BTreeMap::new();
    let mut bows: BTreeMap<usize, (Track, Mm)> = BTreeMap::new();
    // a millimetre up a wall that leans is less upright
    let mut steep: BTreeMap<usize, f64> = BTreeMap::new();
    for (i, it) in g.items.iter().enumerate() {
        if it.kind == Kind::Wall {
            // one that leans by its foot
            let foot = leaning(&it.solids).map(|x| std::slice::from_ref(x.0));
            let foot = foot.unwrap_or(&it.solids);
            let band = wall_band(foot, said[i].layers).0;
            if let Some((low, across)) = leaning(&it.solids) {
                let a = middle(&points(&low.profile));
                let b = Point2::new(a.x + band.u.x, a.y + band.u.y);
                let (z0, z1) = heights(&it.solids);
                let lean = across(&Track::line(a, b));
                steep.insert(i, (lean / (z1 - z0)).hypotenuse(1.0));
            }
            walls.insert(i, band);
            bows.extend(bow(foot).map(|b| (i, b)));
        }
    }
    drains(p, g, said);
    let rooms = Rooms::of_file(p, g);
    for (i, it) in g.items.iter().enumerate() {
        let s = &said[i];
        let (z0, z1) = heights(&it.solids);
        let level = p.elements[i].level.clone();
        let elevation = p.level(&level).map_or(0.0, |l| l.elevation);
        // the wall this element sits in, and where along it
        let host = s.host.and_then(|h| Some((h, walls.get(&h)?)));
        let up = (s.host.and_then(|h| steep.get(&h))).map_or(z1 - z0, |k| (z1 - z0) * k);
        let hosted = host.map(|(h, w)| {
            let own = Band::new(&it.solids, w.u);
            let e = &p.elements[h];
            let name = if e.level == level {
                e.name.as_str()
            } else {
                ""
            };
            // along a curved wall by its line
            let us = bows.get(&h).map(|(line, _)| {
                let q = it.solids.iter().flat_map(|s| points(&s.profile));
                let us = q.map(|q| line.local(q).0);
                us.fold((f64::MAX, f64::MIN), |(a, b), u| (a.min(u), b.max(u)))
            });
            let (at, long) =
                us.map_or((own.along.0 - w.along.0, own.length()), |(a, b)| (a, b - a));
            (name.to_string(), at, long)
        });
        let size = s.size.unwrap_or_else(|| {
            let along = hosted.as_ref().map(|h| h.2);
            (along.unwrap_or_else(|| long_band(&it.solids).length()), up)
        });
        let sized = format!("{:.0}x{:.0}", size.0, size.1);
        // a skylight: the slab it lies in and its middle there
        let lies = s
            .host
            .map(|h| &p.elements[h])
            .filter(|e| it.kind == Kind::Window && e.kind() == Kind::Slab && e.level == level)
            .map(|e| Lies {
                slab: e.name.clone(),
                at: {
                    let ring = hull(it.solids.iter().flat_map(|s| points(&s.profile)).collect());
                    let n = ring.len().max(1) as f64;
                    let mid = |of: fn(&Point2) -> Mm| ring.iter().map(of).sum::<Mm>() / n;
                    anchor(Point2::new(mid(|q| q.x), mid(|q| q.y)))
                },
            });
        let (wall, at) = hosted.clone().map_or_else(Default::default, |h| (h.0, h.1));
        let material = it.material.clone();
        // a point on the side it opens to, and one on the side of its hinges
        let swings = s.swing.map(|(open, left)| {
            let b = long_band(&it.solids);
            let mid = b.at((b.along.0 + b.along.1) / 2.0);
            let to = |x: Mm, y: Mm| Point2::new(mid.x + x * 1000.0, mid.y + y * 1000.0);
            let hinge = left.map(|l| match l {
                true => to(-open.y, open.x),
                false => to(open.y, -open.x),
            });
            (to(open.x, open.y), hinge)
        });
        let t = &mut p.types;
        let data = match it.kind {
            // found again from the board
            Kind::Cable | Kind::Lamp => continue,
            Kind::Wall => {
                let tilt = leaning(&it.solids);
                let foot = tilt.as_ref().map(|x| std::slice::from_ref(x.0));
                let (b, thickness) = wall_band(foot.unwrap_or(&it.solids), s.layers);
                let (start, end) = b.ends();
                let bent = bows.get(&i);
                let thickness = bent.map_or(thickness, |x| x.1);
                let line = bent.map_or(Track::line(start, end), |x| x.0);
                let lean = tilt.map_or(0.0, |x| x.1(&line));
                let lean = if lean.abs() < 20.0 { 0.0 } else { lean };
                // the cut is level, the thickness square to the faces
                let thickness = thickness / (lean / (z1 - z0).max(1.0)).hypotenuse(1.0);
                ElementData::Wall(Wall {
                    wall_type: file_type(
                        &mut t.wall,
                        (it.kind, &s.ty, format!("{thickness:.0}")),
                        WallType {
                            thickness,
                            material,
                            layers: s.built.clone(),
                            curtain: None,
                        },
                        |a, b| close(a.thickness, b.thickness),
                    ),
                    path: path_of(bent.map(|x| &x.0), (start, end)),
                    under: false,
                    lean,
                    height: Some(z1 - z0),
                    dormer: None,
                })
            }
            Kind::Slab => ElementData::Slab(Slab {
                slab_type: file_type(
                    &mut t.slab,
                    (it.kind, &s.ty, format!("{:.0}", slab_thickness(it, s))),
                    SlabType {
                        thickness: slab_thickness(it, s),
                        material,
                        layers: s.built.clone(),
                    },
                    |a, b| close(a.thickness, b.thickness),
                ),
                boundary: outline(&it.solids),
                balcony: s.balcony,
                pitch: None,
                dormer: None,
            }),
            Kind::Column => {
                // its foot: a raking column is a stack of layers
                let b = long_band(&it.solids[..1]);
                let round = it.solids.first().is_some_and(|s| is_round(&s.profile));
                let lean = lean(&it.solids);
                let (section, name) = if round {
                    let diameter = b.length();
                    (Section::Circle { diameter }, format!("d{diameter:.0}"))
                } else {
                    let (width, depth) = (b.length(), b.width());
                    (
                        Section::Rect { width, depth },
                        format!("{width:.0}x{depth:.0}"),
                    )
                };
                ElementData::Column(Column {
                    column_type: file_type(
                        &mut t.column,
                        (it.kind, &s.ty, name),
                        ColumnType { section, material },
                        |a, b| same_section(&a.section, &b.section),
                    ),
                    at: anchor({
                        // the lowest layer is cut at half its height
                        let q = b.at((b.along.0 + b.along.1) / 2.0);
                        let up = it.solids[0].z1 - it.solids[0].z0;
                        let k = up / 2.0 / (z1 - z0).max(1e-9);
                        Point2::new(q.x - lean.x * k, q.y - lean.y * k)
                    }),
                    rotation: if round {
                        0.0
                    } else {
                        b.u.y.arctangent2(b.u.x).to_degrees()
                    },
                    height: Some(z1 - z0),
                    lean,
                })
            }
            Kind::Beam => {
                let b = long_band(&it.solids).eastward();
                let bent = bow(&it.solids);
                let (start, end) = bent.map_or(b.ends(), |(x, _)| (x.a, x.b));
                let (width, depth) = (bent.map_or(b.width(), |x| x.1), z1 - z0);
                let rise = bent.and_then(|x| x.0.arc).map_or(0.0, |a| a.rise());
                ElementData::Beam(Beam {
                    beam_type: file_type(
                        &mut t.beam,
                        (it.kind, &s.ty, format!("{width:.0}x{depth:.0}")),
                        BeamType {
                            section: Section::Rect { width, depth },
                            material,
                        },
                        |a, b| same_section(&a.section, &b.section),
                    ),
                    start: anchor(start),
                    end: anchor(end),
                    top_offset: z1 - elevation,
                    rise,
                })
            }
            Kind::Door => ElementData::Door(Door {
                door_type: file_type(
                    &mut t.door,
                    (it.kind, &s.ty, sized),
                    DoorType {
                        width: size.0,
                        height: size.1,
                        frame: Frame {
                            material: it.material.clone(),
                            ..Frame::leaves(
                                (size.0, size.1),
                                s.glazing,
                                if matches!(s.swing, Some((_, None))) {
                                    2
                                } else {
                                    1
                                },
                            )
                        },
                        slides: s.slides,
                        // a threshold is none
                        sill: if z0 - elevation > 300.0 {
                            z0 - elevation
                        } else {
                            0.0
                        },
                    },
                    |a, b| {
                        close(a.width, b.width)
                            && close(a.height, b.height)
                            && close(a.sill, b.sill)
                            && (a.slides, a.frame.panes) == (b.slides, b.frame.panes)
                    },
                ),
                wall,
                at,
                into: swings.map(|x| x.0),
                hinge: swings.and_then(|x| x.1),
            }),
            Kind::Window => ElementData::Window(Window {
                window_type: file_type(
                    &mut t.window,
                    (it.kind, &s.ty, sized),
                    WindowType {
                        width: size.0,
                        height: size.1,
                        sill: z0 - elevation,
                        every: None,
                        frame: Frame {
                            material: it.material.clone(),
                            ..Frame::glazed(size.0, size.1, s.glazing, true)
                        },
                        opens: None,
                    },
                    |a, b| close(a.width, b.width) && close(a.height, b.height),
                ),
                wall,
                at,
                sill: lies.is_none().then_some(z0 - elevation),
                corner: [None; 2],
                lies,
            }),
            Kind::Opening => ElementData::Opening(Opening {
                host: match hosted {
                    Some((wall, at, width)) => OpeningHost::Wall {
                        wall,
                        at,
                        width,
                        height: up,
                        sill: z0 - elevation,
                    },
                    None => OpeningHost::Slab {
                        slab: s
                            .host
                            .map(|h| &p.elements[h])
                            .filter(|e| e.level == level)
                            .map_or(String::new(), |e| e.name.clone()),
                        boundary: outline(&it.solids),
                    },
                },
            }),
            Kind::Space => ElementData::Space(Space {
                usage: s.ty.clone(),
                boundary: outline(&it.solids),
                massing: false,
            }),
            Kind::Railing => {
                let b = long_band(&it.solids);
                let (start, end) = b.ends();
                // the hand rail tells the arc
                let one = it.solids.iter().map(std::slice::from_ref);
                let bent = one
                    .filter_map(bow)
                    .map(|x| x.0)
                    .max_by(|a, b| a.length().total_cmp(&b.length()));
                let up = climbing(&it.solids);
                let height = up.map_or(z1 - z0, |x| x.1);
                let off = z0 - elevation;
                let foot = match up {
                    Some((.., foot)) => Some(foot.map(|z| z - elevation)),
                    // on a landing
                    None => (off > 1.0).then_some([off; 2]),
                };
                let (bent, ends) = match up {
                    Some((line, ..)) => (line.arc.is_some().then_some(line), (line.a, line.b)),
                    None => (bent, (start, end)),
                };
                ElementData::Railing(Railing {
                    railing_type: file_type(
                        &mut t.railing,
                        (it.kind, &s.ty, format!("{height:.0}")),
                        // posts and infill are in the solids; the type only names them
                        RailingType {
                            height,
                            post: b.width(),
                            every: b.length(),
                            infill: Infill::Open,
                            material,
                        },
                        |a, b| (a.height - b.height).abs() < if up.is_some() { 20.0 } else { 1.0 },
                    ),
                    path: path_of(bent.as_ref(), ends),
                    foot,
                })
            }
            // by its outline, whatever it is under; a strip keeps its width for its length
            Kind::Footing => {
                // a deep one: what goes down to it is left out
                let soles: Vec<_> = it.soles().cloned().collect();
                let deep = soles.len() < it.solids.len();
                let z1 = soles.first().map_or(z1, |s| s.z1);
                let thickness = z1 - z0;
                let all: Vec<Point2> = soles.iter().flat_map(|s| points(&s.profile)).collect();
                let strip = s.strip;
                let (b, wide) = wall_band(&soles, None);
                let sized = (it.kind, &*s.ty, format!("{thickness:.0}"));
                let ty = FootingType {
                    size: None,
                    width: strip.then_some(wide),
                    thickness,
                    material,
                };
                let same = |a: &FootingType, b: &FootingType| {
                    close(a.thickness, b.thickness) && a.width.is_some() == b.width.is_some()
                };
                let (start, end) = b.ends();
                ElementData::Footing(Footing {
                    footing_type: file_type(&mut t.footing, sized, ty, same),
                    base: match strip {
                        true => Base::Strip(path_of(bows.get(&i).map(|x| &x.0), (start, end))),
                        false => Base::Raft(match all.is_empty() {
                            true => Vec::new(),
                            false => outline(&soles),
                        }),
                    },
                    under: None,
                    deep: deep.then_some(elevation - z0),
                })
            }
            Kind::Piece => {
                let Some(x) = &s.piece else { continue };
                let size = format!("{:.0}x{:.0}x{:.0}", x.t.width, x.t.depth, x.t.height);
                let same = |a: &PieceType, b: &PieceType| {
                    let near = |a: Mm, b: Mm| (a - b).abs() < 1.0;
                    a.shape == b.shape
                        && near(a.width, b.width)
                        && near(a.depth, b.depth)
                        && near(a.height, b.height)
                };
                let name = file_type(&mut t.pieces, (it.kind, &s.ty, size), x.t, same);
                if let Some(w) = x.watts {
                    let all = match x.t.cooler() {
                        true => &mut t.cools,
                        false => &mut t.watts,
                    };
                    all.insert(name.clone(), w);
                }
                if let Some(l) = x.litres {
                    t.litres.insert(name.clone(), l);
                }
                if let Some(m3) = x.moves {
                    t.moves.insert(name.clone(), m3);
                }
                if let Some(v) = x.recovers {
                    t.recovers.insert(name.clone(), v);
                }
                if let Some(x) = &x.product {
                    t.products.insert(name.clone(), x.clone());
                }
                let up = match x.t.shape {
                    "box" => x.spot.up - elevation,
                    _ => 0.0,
                };
                ElementData::Piece(Piece {
                    piece_type: name,
                    room: rooms.of(&level, &p.elements[i].name, s.room.as_ref(), x.spot.back),
                    place: PiecePlace::Free(Spot { up, ..x.spot }),
                    gap: None,
                })
            }
            Kind::Drain => {
                let Some(x) = &s.rain else { continue };
                let drain_type = match s.ty.as_str() {
                    "" => "drain",
                    ty => ty,
                };
                let wide = t.drain.get(drain_type).map_or(0.0, |t| t.gutter.0);
                // a line of ours is in the middle of the gutter, the model has the edge of the roof
                let out = x.side.map(Look::dir).unwrap_or_default();
                let edge =
                    |q: Point2| Point2::new(q.x - out.x * wide / 2.0, q.y - out.y * wide / 2.0);
                let own = x.line.unwrap_or_else(|| match x.part {
                    DrainPart::Gutter => long_band(&it.solids).ends(),
                    _ => {
                        let first = it.solids.first().map(|s| middle(&points(&s.profile)));
                        let q = first.unwrap_or_default();
                        (q, q)
                    }
                });
                let (a, b) = match (x.part, x.line) {
                    (DrainPart::Gutter, Some((a, b))) => (edge(a), edge(b)),
                    (DrainPart::Pipe, Some((a, b))) if it.solids.len() > 1 => (a, edge(b)),
                    _ => own,
                };
                let roof = p.elements[i].name.rsplit_once('.').map_or("", |x| x.0);
                let is = |e: &Element| e.level == level && e.kind() == Kind::Slab && e.name == roof;
                ElementData::Drain(Drain {
                    drain_type: drain_type.to_string(),
                    roof: match p.elements.iter().any(is) {
                        true => roof.to_string(),
                        false => String::new(),
                    },
                    part: x.part,
                    side: x.side,
                    ends: [anchor(a), anchor(b)],
                    fall: None,
                })
            }
            // the car; its shaft and what it carries are not read
            Kind::Lift => {
                let car = outline(&it.solids);
                let at: Vec<Point2> = car.iter().map(|a| Point2::new(a.dx, a.dy)).collect();
                let long = |i: usize, j: usize| match (at.get(i), at.get(j)) {
                    (Some(a), Some(b)) => (a.x - b.x).hypotenuse(a.y - b.y),
                    _ => 0.0,
                };
                let (width, depth, height) = (long(0, 1), long(1, 2), z1 - z0);
                let lift = LiftType {
                    width,
                    depth,
                    height,
                    door: String::new(),
                    persons: 0,
                    speed: 0.0,
                };
                let named = (it.kind, &*s.ty, format!("{width:.0}x{depth:.0}"));
                let same =
                    |a: &LiftType, b: &LiftType| close(a.width, b.width) && close(a.depth, b.depth);
                ElementData::Lift(Lift {
                    lift_type: file_type(&mut t.lift, named, lift, same),
                    shaft: String::new(),
                    car,
                    passes: Vec::new(),
                })
            }
            Kind::Parking => {
                let (aisle, aisle_width) = s.aisle.unwrap_or((Look::North, 0.0));
                let first = it.solids.first().map(|s| points(&s.profile));
                let q = first.unwrap_or_default();
                let to = |i: usize| {
                    let (a, b) = (q[i], q[(i + 1) % q.len()]);
                    let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
                    // outward normal of a counter-clockwise ring
                    Point2::new((b.y - a.y) / l, (a.x - b.x) / l)
                };
                let v = (0..q.len())
                    .map(to)
                    .max_by(|a, b| dot(*a, aisle.dir()).total_cmp(&dot(*b, aisle.dir())))
                    .unwrap_or(aisle.dir());
                let u = Point2::new(v.y, -v.x);
                let wide = |ps: &[Point2], d: Point2| {
                    let it = ps.iter().map(|q| dot(*q, d));
                    it.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
                };
                let all: Vec<Point2> = it.solids.iter().flat_map(|s| points(&s.profile)).collect();
                let (along, across, one) = (wide(&all, u), wide(&all, v), wide(&q, u));
                let at = |s: Mm| {
                    let back = across.0;
                    anchor(Point2::new(u.x * s + v.x * back, u.y * s + v.y * back))
                };
                ElementData::Parking(Parking {
                    path: WallPath::Between {
                        start: at(along.0),
                        end: at(along.1),
                    },
                    aisle,
                    aisle_width,
                    bay: (one.1 - one.0, across.1 - across.0),
                })
            }
            Kind::Duct | Kind::Pipe | Kind::Tray => {
                let Some(r) = s.run.clone() else { continue };
                let made = RunType {
                    section: r.section,
                    medium: r.medium,
                    material,
                    sleeve: 0.0,
                };
                t.run.entry((it.kind, s.ty.clone())).or_insert(made);
                let piece = |(a, b): &(Point2, Point2)| WallPath::Between {
                    start: anchor(*a),
                    end: anchor(*b),
                };
                ElementData::Run(Run {
                    kind: it.kind,
                    run_type: s.ty.clone(),
                    pieces: r.lines.iter().map(piece).collect(),
                    shaft: None,
                    hang: Hang::UnderSlab,
                    gap: 0.0,
                })
            }
            Kind::Stair if turning(&it.solids).is_some() => {
                let mut made = || made(&mut t.stair, s, &it.material);
                let Some((start, end, width, back)) = turning(&it.solids) else {
                    continue;
                };
                let near = |l: &&Level| (l.elevation - z1).abs();
                let above = p.levels.iter().filter(|l| l.elevation > elevation + 1.0);
                let to = above.min_by(|a, b| near(a).total_cmp(&near(b)));
                ElementData::Stair(Stair {
                    stair_type: made(),
                    start: anchor(start),
                    end: anchor(end),
                    width,
                    to_level: to.map_or(String::new(), |l| l.name.clone()),
                    riser: riser(&it.solids, to.map_or(0.0, |l| l.elevation - elevation)),
                    back: Some(back),
                })
            }
            Kind::Stair | Kind::Ramp => {
                // it climbs from its lowest step to its highest
                let mut b = match it.kind {
                    Kind::Ramp => close_band(&it.solids),
                    _ => long_band(&it.solids),
                };
                let mid = |s: &Prism| {
                    let q = points(&s.profile);
                    let n = q.len().max(1) as f64;
                    q.iter().map(|q| dot(*q, b.u)).sum::<f64>() / n
                };
                let by_top = |a: &&Prism, b: &&Prism| a.z1.total_cmp(&b.z1);
                let low = it.solids.iter().min_by(by_top).map_or(0.0, mid);
                let high = it.solids.iter().max_by(by_top).map_or(0.0, mid);
                if high < low {
                    b = b.turned().turned();
                }
                let to = p
                    .levels
                    .iter()
                    .filter(|l| l.elevation > elevation + 1.0)
                    .min_by(|a, b| {
                        (a.elevation - z1)
                            .abs()
                            .total_cmp(&(b.elevation - z1).abs())
                    });
                let to_level = to.map_or(String::new(), |l| l.name.clone());
                let (start, end) = b.ends();
                let mut made = || made(&mut t.stair, s, &it.material);
                if it.kind == Kind::Ramp {
                    let z0 = it.solids.iter().map(|s| s.z0).fold(f64::MAX, f64::min);
                    let up = to.map_or(0.0, |l| l.elevation - elevation);
                    let thickness = (z1 - z0 - up).max(0.0);
                    let area = it.net_volume() / thickness.max(1.0);
                    // one with landings is straight
                    let plain = Track::line(start, end);
                    let wound = match legs(&it.solids, &plain, elevation, up) {
                        Some(_) => None,
                        None => winding(&it.solids, area),
                    };
                    let (start, end) = wound.map_or((start, end), |(t, _)| (t.a, t.b));
                    let line = wound.map_or(Track::line(start, end), |w| w.0);
                    let people = legs(&it.solids, &line, elevation, up);
                    ElementData::Ramp(Ramp {
                        start: anchor(start),
                        end: anchor(end),
                        rise: wound.and_then(|(t, _)| t.arc).map_or(0.0, |x| x.rise()),
                        width: wound.map_or(b.width(), |w| w.1),
                        thickness,
                        ease: match people {
                            Some(_) => 0.0,
                            None => ease(&it.solids, &line, up),
                        },
                        people,
                        to_level,
                    })
                } else {
                    ElementData::Stair(Stair {
                        stair_type: made(),
                        start: anchor(start),
                        end: anchor(end),
                        width: b.width(),
                        to_level,
                        riser: riser(&it.solids, to.map_or(0.0, |l| l.elevation - elevation)),
                        back: None,
                    })
                }
            }
        };
        p.elements[i].data = data;
    }
}
