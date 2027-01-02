// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-glb: glTF 2.0 binary export and an axonometric SVG preview (D-016, D-024).
//! No external dependencies; output is byte-identical for the same model.
//!
//! Both start from [`shapes`]: render prisms per element, with walls split around their
//! openings (so windows and doors show) and openings and spaces left out. Massing shows as
//! boxes on levels that have nothing else.

use bimowl_core::math::Exact;
mod lamps;
pub use lamps::{is_piece, lamps};
pub mod glb;
pub mod lux;
pub mod services;
pub mod svg;
mod view;
pub mod works;

use bimowl_core::model::{ElementId, Kind, Mm, Point2, Project};
use bimowl_geom::leans::less;
use bimowl_geom::roof::{Face, Foot};
use bimowl_geom::{Geometry, Item, Part, Prism, Profile, Rake, Tube};
use std::collections::{HashMap, HashSet};

/// Half the thickness of the sheet behind the panes of a curtain wall seen from afar.
const SHEET: Mm = 3.0;
/// How far the top of a beam is under that of its floor in a picture.
const UNDER: Mm = 0.5;
/// Segments used for round columns.
pub const CIRCLE_SEGMENTS: usize = 24;

/// A drawable prism: outer ring and holes (both counter-clockwise in plan), heights.
#[derive(Debug, Clone, PartialEq)]
pub struct Solid {
    pub outer: Vec<Point2>,
    pub holes: Vec<Vec<Point2>>,
    pub z0: Mm,
    pub z1: Mm,
    /// `z0` and `z1` are the heights at this point; from there both faces rise by so much per
    /// millimetre to the east and to the north.
    pub lean: Option<(Point2, Point2)>,
    /// How far the upper face is beside the lower one.
    pub shift: Point2,
    /// The corners of the upper face, one for each of `outer`, where `shift` does not say it.
    pub head: Option<Vec<Point2>>,
    /// Only the upper face leans.
    pub level_foot: bool,
    /// Laid down: all of the above is then to the left of a way (x), up (y) and along it (z).
    pub laid: Option<Laid>,
}

/// Where a lying prism has its foot, and which way it goes from there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Laid {
    pub at: Point2,
    pub z: Mm,
    pub way: Point2,
}

impl Laid {
    fn point(&self, q: Point2, s: Mm) -> (Point2, Mm) {
        let (w, a) = (self.way, self.at);
        let (x, y) = (a.x + w.x * s - w.y * q.x, a.y + w.y * s + w.x * q.x);
        (Point2::new(x, y), self.z + q.y)
    }

    fn turn(&self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let w = self.way;
        [w.x * z - w.y * x, w.y * z + w.x * x, y]
    }
}

impl Solid {
    /// What to add to a height at `q`.
    pub fn lift(&self, q: Point2) -> Mm {
        let up = |(o, g): (Point2, Point2)| g.x * (q.x - o.x) + g.y * (q.y - o.y);
        self.lean.map_or(0.0, up)
    }

    /// The corner of the upper face over the corner `q`.
    pub fn over(&self, q: Point2) -> Point2 {
        let own = self.outer.iter().position(|c| *c == q);
        let head = self.head.as_ref().zip(own).map(|(h, i)| h[i]);
        head.unwrap_or(Point2::new(q.x + self.shift.x, q.y + self.shift.y))
    }

    /// The point of the lower face at the corner `q`.
    pub fn low(&self, q: Point2) -> (Point2, Mm) {
        let lift = if self.level_foot { 0.0 } else { self.lift(q) };
        self.placed(q, self.z0 + lift)
    }

    /// The point of the upper face over the corner `q`.
    pub fn high(&self, q: Point2) -> (Point2, Mm) {
        self.placed(self.over(q), self.z1 + self.lift(q))
    }

    fn placed(&self, q: Point2, z: Mm) -> (Point2, Mm) {
        self.laid.map_or((q, z), |l| l.point(q, z))
    }

    /// Unit normals of the lower and the upper face, outwards.
    pub fn caps(&self) -> [[f64; 3]; 2] {
        let up = match self.lean {
            Some((_, g)) => {
                let l = (g.x * g.x + g.y * g.y + 1.0).sqrt();
                [-g.x / l, -g.y / l, 1.0 / l]
            }
            None => [0.0, 0.0, 1.0],
        };
        let down = match self.level_foot {
            true => [0.0, 0.0, -1.0],
            false => up.map(|v| -v),
        };
        let turn = |n| self.laid.map_or(n, |l| l.turn(n));
        [turn(down), turn(up)]
    }

    /// Lowest corner of the box around it.
    pub fn corner(&self) -> (Point2, Mm) {
        let all = self.outer.iter();
        if self.laid.is_none() {
            let q = all.fold(Point2::new(f64::MAX, f64::MAX), |c, q| {
                Point2::new(c.x.min(q.x), c.y.min(q.y))
            });
            return (q, self.z0);
        }
        all.flat_map(|q| [self.low(*q), self.high(*q)]).fold(
            (Point2::new(f64::MAX, f64::MAX), f64::MAX),
            |c, q| {
                (
                    Point2::new(c.0.x.min(q.0.x), c.0.y.min(q.0.y)),
                    c.1.min(q.1),
                )
            },
        )
    }

    /// All that its mesh comes from, as seen from a corner: equal ones look the same.
    pub(crate) fn look(&self, o: Point2, z: Mm, key: &mut Vec<u64>) {
        // a lying one is drawn on its own cross-section
        let (c, h) = self.laid.map_or((o, z), |_| (Point2::default(), 0.0));
        let put = |key: &mut Vec<u64>, all: &[f64]| key.extend(all.iter().map(|v| v.to_bits()));
        let ring = |key: &mut Vec<u64>, r: &[Point2]| {
            key.push(r.len() as u64);
            r.iter().for_each(|q| put(key, &[q.x - c.x, q.y - c.y]));
        };
        ring(key, &self.outer);
        key.push(self.holes.len() as u64);
        self.holes.iter().for_each(|r| ring(key, r));
        ring(key, self.head.as_deref().unwrap_or_default());
        put(key, &[self.z0 - h, self.z1 - h, self.shift.x, self.shift.y]);
        key.push(u64::from(self.level_foot));
        let lean = self.lean.map(|(q, g)| [q.x - c.x, q.y - c.y, g.x, g.y]);
        let laid = (self.laid).map(|l| [l.at.x - o.x, l.at.y - o.y, l.z - z, l.way.x, l.way.y]);
        key.extend([u64::from(lean.is_some()), u64::from(laid.is_some())]);
        put(key, &lean.unwrap_or_default());
        put(key, &laid.unwrap_or_default());
    }

    /// Unit normal of the side from corner `a` on to `b`, outwards on the outer ring.
    pub fn side(&self, a: Point2, b: Point2) -> [f64; 3] {
        let len = (b.x - a.x).hypotenuse(b.y - a.y);
        let (x, y) = ((b.y - a.y) / len, -(b.x - a.x) / len);
        // the face over a side is level at its foot and its head
        let up = self.over(a);
        let z = -(x * (up.x - a.x) + y * (up.y - a.y)) / (self.z1 - self.z0).max(1e-9);
        let l = (1.0 + z * z).sqrt();
        let n = [x / l, y / l, z / l];
        self.laid.map_or(n, |t| t.turn(n))
    }
}

/// Render geometry of one element.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub id: ElementId,
    pub kind: Kind,
    /// Solids by look name or material word: the type's; for windows and doors those of
    /// the frame and the panes, or `glass`/`wood` for the whole.
    pub parts: Vec<(String, Vec<Solid>)>,
}

fn solid(p: &Prism) -> Solid {
    let (outer, holes) = match &p.profile {
        Profile::Polygon { outer, holes } => (outer.clone(), holes.clone()),
        Profile::Circle { center, radius } => {
            let ring = (0..CIRCLE_SEGMENTS)
                .map(|i| {
                    let a = std::f64::consts::TAU * i as f64 / CIRCLE_SEGMENTS as f64;
                    Point2::new(center.x + radius * a.cosine(), center.y + radius * a.sine())
                })
                .collect();
            (ring, Vec::new())
        }
    };
    Solid {
        outer,
        holes,
        z0: p.z0,
        z1: p.z1,
        lean: None,
        shift: Point2::default(),
        head: None,
        level_foot: false,
        laid: None,
    }
}

fn raked(r: &Rake) -> Solid {
    let (profile, z0, z1) = (r.foot.clone(), r.z0, r.z1);
    Solid {
        shift: r.lean,
        head: r.head.clone(),
        ..solid(&Prism { profile, z0, z1 })
    }
}

/// A round run lies: its section stands up where the tube starts.
fn tube(t: &Tube) -> Solid {
    let l = (t.to.x - t.from.x).hypotenuse(t.to.y - t.from.y).max(1e-9);
    let section = Prism {
        profile: Profile::Circle {
            center: Point2::default(),
            radius: t.radius,
        },
        z0: 0.0,
        z1: l,
    };
    Solid {
        // to the left of the way is where x grows
        lean: Some((Point2::default(), Point2::new(t.mitre, 0.0))),
        level_foot: true,
        laid: Some(Laid {
            at: t.from,
            z: t.z,
            way: Point2::new((t.to.x - t.from.x) / l, (t.to.y - t.from.y) / l),
        }),
        ..solid(&section)
    }
}

fn mid(a: Point2, b: Point2) -> Point2 {
    Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0)
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

/// The chords of a curved wall: its ring runs along one side and back along the other, as far apart
/// everywhere. `None` for any other outline.
fn chords(p: &[Point2]) -> Option<Vec<[Point2; 4]>> {
    let n = p.len();
    if n < 6 || !n.is_multiple_of(2) {
        return None;
    }
    let wide = |i: usize| (p[i].x - p[n - 1 - i].x).hypotenuse(p[i].y - p[n - 1 - i].y);
    let even = (1..n / 2).all(|i| (wide(i) - wide(0)).abs() < 1.0);
    let quad = |i: usize| [p[i], p[i + 1], p[n - 2 - i], p[n - 1 - i]];
    even.then(|| (0..n / 2 - 1).map(quad).collect())
}

/// Splits a wall around its voids into band pieces: one with 4 corners, or a curved one chord by chord.
fn wall_pieces(w: &Prism, voids: &[Prism]) -> Vec<Solid> {
    let Profile::Polygon { outer: p, .. } = &w.profile else {
        return vec![solid(w)];
    };
    if voids.is_empty() {
        return vec![solid(w)];
    }
    if let Some(all) = chords(p) {
        return all
            .iter()
            .flat_map(|q| band_pieces(w, q, true, voids))
            .collect();
    }
    match p[..] {
        [a, b, c, d] => band_pieces(w, &[a, b, c, d], false, voids),
        _ => vec![solid(w)],
    }
}

/// The part of wall `w` on four corners less its voids; `along`: the first edge runs along the wall.
fn band_pieces(w: &Prism, p: &[Point2; 4], along: bool, voids: &[Prism]) -> Vec<Solid> {
    // corners from bimowl-geom's band (made counter-clockwise): find the axis from the two
    // short edges, whichever order the corners are in
    let e01 = ((p[1].x - p[0].x).powi(2) + (p[1].y - p[0].y).powi(2)).sqrt();
    let e12 = ((p[2].x - p[1].x).powi(2) + (p[2].y - p[1].y).powi(2)).sqrt();
    let (a, b, t, [r0, r1, l1, l0]) = if along || e01 >= e12 {
        (mid(p[0], p[3]), mid(p[1], p[2]), e12, *p)
    } else {
        let turned = [p[1], p[2], p[3], p[0]];
        (mid(p[0], p[1]), mid(p[3], p[2]), e01, turned)
    };
    let len = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();
    if len < 1e-9 {
        return vec![solid(w)];
    }
    let u = Point2::new((b.x - a.x) / len, (b.y - a.y) / len);
    let n = Point2::new(-u.y, u.x);
    let band = |u0: f64, u1: f64, z0: f64, z1: f64| {
        // on the two sides of the wall, which are not as long as each other in a bend
        let on = |a: Point2, b: Point2, s: f64| {
            let k = s / len;
            Point2::new(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k)
        };
        Solid {
            outer: vec![
                on(r0, r1, u0),
                on(r0, r1, u1),
                on(l0, l1, u1),
                on(l0, l1, u0),
            ],
            holes: Vec::new(),
            z0,
            z1,
            lean: None,
            shift: Point2::default(),
            head: None,
            level_foot: false,
            laid: None,
        }
    };
    let spans: Vec<(f64, f64, f64, f64)> = voids
        .iter()
        .filter_map(|v| {
            let Profile::Polygon { outer: q, .. } = &v.profile else {
                return None;
            };
            // a void beside this prism, in another part of the same wall
            let off = |c: &Point2| dot(Point2::new(c.x - a.x, c.y - a.y), n);
            let near = q.iter().map(off).fold(f64::MAX, f64::min);
            let far = q.iter().map(off).fold(f64::MIN, f64::max);
            if near >= t / 2.0 || far <= -t / 2.0 {
                return None;
            }
            let us: Vec<f64> = q
                .iter()
                .map(|c| dot(Point2::new(c.x - a.x, c.y - a.y), u))
                .collect();
            let lo = us.iter().cloned().fold(f64::MAX, f64::min).max(0.0);
            let hi = us.iter().cloned().fold(f64::MIN, f64::max).min(len);
            let (z0, z1) = (v.z0.max(w.z0), v.z1.min(w.z1));
            (hi > lo && z1 > z0).then_some((lo, hi, z0, z1))
        })
        .collect();
    // strips between the void edges; in each, what the voids over it leave standing
    let mut stops: Vec<f64> = spans.iter().flat_map(|s| [s.0, s.1]).collect();
    stops.extend([0.0, len]);
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let mut out = Vec::new();
    for s in stops.windows(2) {
        let m = (s[0] + s[1]) / 2.0;
        let over = spans.iter().filter(|v| v.0 < m && v.1 > m);
        let mut gaps: Vec<(f64, f64)> = over.map(|v| (v.2, v.3)).collect();
        gaps.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut z = w.z0;
        for (z0, z1) in gaps {
            if z0 > z {
                out.push(band(s[0], s[1], z, z0));
            }
            z = z.max(z1);
        }
        if z < w.z1 {
            out.push(band(s[0], s[1], z, w.z1));
        }
    }
    out
}

/// A cheek of a dormer: its side, as thick as the wall.
fn on_its_side(f: &Face) -> Solid {
    let (u, side) = f.side();
    // what is to the left of the way across the wall is its length
    let way = Point2::new(u.y, -u.x);
    let across = |q: &Point2| dot(Point2::new(q.x - f.at.x, q.y - f.at.y), way);
    let lo = f.ring.iter().map(across).fold(f64::MAX, f64::min);
    let hi = f.ring.iter().map(across).fold(f64::MIN, f64::max);
    Solid {
        outer: side,
        holes: Vec::new(),
        z0: lo,
        z1: hi,
        lean: None,
        shift: Point2::default(),
        head: None,
        level_foot: false,
        laid: Some(Laid {
            at: f.at,
            z: 0.0,
            way,
        }),
    }
}

/// A piece under a plane that falls, less the holes in it.
fn under_roof(f: &Face, voids: &[Prism]) -> Vec<Solid> {
    if let Foot::Falls { .. } = f.foot {
        return vec![on_its_side(f)];
    }
    let whole = |ring: Vec<Point2>, foot: Foot| {
        let (z0, level_foot) = match foot {
            Foot::Under(t) => (f.z - t, false),
            Foot::Level(z) | Foot::Falls { z, .. } => (z, true),
        };
        Solid {
            outer: ring,
            holes: Vec::new(),
            z0,
            z1: f.z,
            lean: Some((f.at, f.climb)),
            shift: Point2::default(),
            head: None,
            level_foot,
            laid: None,
        }
    };
    let Foot::Level(z0) = f.foot else {
        return vec![whole(f.ring.clone(), f.foot)];
    };
    // the way along the wall: its longest side
    let n = f.ring.len();
    let sides = (0..n).map(|i| (f.ring[i], f.ring[(i + 1) % n]));
    let long = |s: &(Point2, Point2)| (s.1.x - s.0.x).hypotenuse(s.1.y - s.0.y);
    let Some((a, b)) = sides.max_by(|x, y| (long(x) + 1e-6).total_cmp(&long(y))) else {
        return Vec::new();
    };
    let l = long(&(a, b)).max(1e-9);
    let u = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
    let v = Point2::new(-u.y, u.x);
    let along = |q: &Point2| dot(Point2::new(q.x - a.x, q.y - a.y), u);
    let beside = |q: &Point2| dot(Point2::new(q.x - a.x, q.y - a.y), v);
    let range = |ring: &[Point2], f: &dyn Fn(&Point2) -> f64| {
        ring.iter()
            .map(f)
            .fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
    };
    let ((u0, u1), (v0, v1)) = (range(&f.ring, &along), range(&f.ring, &beside));
    let holes: Vec<(f64, f64, f64, f64)> = voids
        .iter()
        .filter_map(|x| {
            let Profile::Polygon { outer, .. } = &x.profile else {
                return None;
            };
            let (s, t) = (range(outer, &along), range(outer, &beside));
            let (a, b) = (s.0.max(u0), s.1.min(u1));
            (b - a > 1e-6 && t.1 > v0 && t.0 < v1).then_some((a, b, x.z0.max(z0), x.z1))
        })
        .collect();
    if holes.is_empty() {
        return vec![whole(f.ring.clone(), f.foot)];
    }
    let mut stops: Vec<f64> = holes.iter().flat_map(|h| [h.0, h.1]).collect();
    stops.extend([u0, u1]);
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let at = |s: f64, t: f64| Point2::new(a.x + u.x * s + v.x * t, a.y + u.y * s + v.y * t);
    let mut out = Vec::new();
    for s in stops.windows(2) {
        let ring = || vec![at(s[0], v0), at(s[1], v0), at(s[1], v1), at(s[0], v1)];
        let mid = (s[0] + s[1]) / 2.0;
        let mut gaps: Vec<(f64, f64)> = holes
            .iter()
            .filter(|h| h.0 < mid && h.1 > mid)
            .map(|h| (h.2, h.3))
            .collect();
        gaps.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut z = z0;
        for (g0, g1) in gaps {
            if g0 > z {
                let foot = whole(ring(), Foot::Level(z));
                out.push(Solid {
                    z1: g0,
                    lean: None,
                    ..foot
                });
            }
            z = z.max(g1);
        }
        if ring().iter().all(|q| f.top(*q) >= z) {
            out.push(whole(ring(), Foot::Level(z)));
        }
    }
    out
}

/// A wall pulled in towards its centre line until it is thinner than any pane.
fn sheet(w: &Prism) -> Prism {
    let mut w = w.clone();
    if let Profile::Polygon { outer: p, .. } = &mut w.profile
        && p.len() == 4
    {
        let len = |a: Point2, b: Point2| (b.x - a.x).hypotenuse(b.y - a.y);
        // the short edges are the ends of the wall
        let ends = if len(p[0], p[1]) >= len(p[1], p[2]) {
            [(1, 2), (3, 0)]
        } else {
            [(0, 1), (2, 3)]
        };
        for (i, j) in ends {
            let m = mid(p[i], p[j]);
            let half = len(p[i], p[j]).max(1e-9) / 2.0;
            for k in [i, j] {
                let f = (SHEET / half).min(1.0);
                p[k] = Point2::new(m.x + (p[k].x - m.x) * f, m.y + (p[k].y - m.y) * f);
            }
        }
    }
    w
}

fn shape(item: &Item, detail: bool) -> Option<Shape> {
    // what the type asks for instead of the material; glass in a frame stays glass
    let worn = |material: &str| {
        let look = item.worn.look.as_deref();
        look.unwrap_or(material).to_string()
    };
    let framed = |p: &Part| item.shown(p).to_string();
    let drawn = |p: &Part| {
        let laid = p.faces.iter().flat_map(|f| under_roof(f, &[]));
        let tilted = p.rakes.iter().map(raked);
        let all = p.solids.iter().map(solid).chain(laid).chain(tilted);
        (framed(p), all.collect())
    };
    if item.glazed > 0 {
        // panes in a frame: the last of its parts
        let bodies: Vec<Solid> = match &item.pitched {
            Some(p) => p.faces.iter().flat_map(|f| under_roof(f, &[])).collect(),
            None => item.solids.iter().map(solid).collect(),
        };
        let (frame, panes) = bodies.split_at(bodies.len().saturating_sub(item.glazed));
        let frame = (worn(&item.material), frame.to_vec());
        return Some(Shape {
            id: item.id.clone(),
            kind: item.kind,
            parts: vec![frame, ("glass".to_string(), panes.to_vec())],
        });
    }
    let pieces = |w: Vec<Prism>| w.iter().flat_map(|w| wall_pieces(w, &item.voids)).collect();
    let curtain = item.kind == Kind::Wall && !item.parts.is_empty();
    let parts: Vec<(String, Vec<Solid>)> = if curtain && !detail {
        // a curtain wall from afar: its panes in front of a thin sheet, which shows between
        // them as mullions
        let sheets = item.solids.iter().map(sheet).collect();
        let panes = item.parts.iter().filter(|p| p.pane).map(drawn);
        std::iter::once((worn("aluminium"), pieces(sheets)))
            .chain(panes)
            .collect()
    } else if detail && !item.parts.is_empty() {
        item.parts.iter().map(drawn).collect()
    } else if let Some(p) = &item.pitched {
        let look = match item.kind {
            Kind::Wall => item.worn.outside.clone(),
            Kind::Window => Some("glass".to_string()),
            _ => None,
        };
        let look = look.unwrap_or_else(|| worn(&item.material));
        let faces = p.faces.iter().flat_map(|f| under_roof(f, &item.voids));
        vec![(look, faces.collect())]
    } else if let (Kind::Wall, Some(r)) = (item.kind, &item.rake) {
        let look = item.worn.outside.clone();
        vec![(
            look.unwrap_or_else(|| worn(&item.material)),
            less(r, &item.holes).iter().map(raked).collect(),
        )]
    } else if item.kind == Kind::Wall {
        let all = worn(&item.material);
        let side = |look: &Option<String>| look.clone().unwrap_or_else(|| all.clone());
        let (out, inn) = (side(&item.worn.outside), side(&item.worn.inside));
        match &item.sides {
            Some(s) if out != inn && !s.inside.is_empty() => vec![
                (out, pieces(s.outside.clone())),
                (inn, pieces(s.inside.clone())),
            ],
            Some(_) => vec![(out, pieces(item.solids.clone()))],
            // a wall between rooms has two insides
            None => vec![(inn, pieces(item.solids.clone()))],
        }
    } else if let (Kind::Slab, [first, .., last], None) =
        (item.kind, &item.layers[..], &item.worn.look)
    {
        // its top from above, its lowest layer from below, the core between them
        let heart = (last.at.1, first.at.0);
        let mut parts: Vec<(String, Vec<Solid>)> = Vec::new();
        for (look, (z0, z1)) in [
            (&first.material, first.at),
            (&item.material, heart),
            (&last.material, last.at),
        ] {
            let body = item.solids.iter().filter(|_| z1 - z0 > 1e-6);
            let band = body.map(|s| Prism {
                profile: s.profile.clone(),
                z0: s.z1 + z0,
                z1: s.z1 + z1,
            });
            parts.push((worn(look), band.map(|b| solid(&b)).collect()));
        }
        parts.retain(|x| !x.1.is_empty());
        parts
    } else {
        let pane = item.parts.iter().find(|p| p.pane);
        let material = match item.kind {
            Kind::Space if item.material == "massing" => item.material.clone(),
            Kind::Opening | Kind::Space | Kind::Parking => return None,
            Kind::Door => pane.map_or_else(|| "wood".to_string(), framed),
            Kind::Window => "glass".to_string(),
            _ => worn(&item.material),
        };
        let solids = match (&item.slope, &item.rake) {
            (None, Some(r)) => vec![raked(r)],
            (Some(s), _) => vec![Solid {
                outer: s.outline(),
                holes: Vec::new(),
                z0: s.za - s.thickness,
                z1: s.za,
                lean: Some((s.line.a, s.lean())),
                shift: Point2::default(),
                head: None,
                level_foot: false,
                laid: None,
            }],
            // two faces in one plane are black in a picture: a beam ends just under its floor
            _ if detail && item.kind == Kind::Beam => {
                let under = |s: &Prism| Solid {
                    z1: s.z1 - UNDER,
                    ..solid(s)
                };
                item.solids.iter().map(under).collect()
            }
            _ if !item.tubes.is_empty() => item.tubes.iter().map(tube).collect(),
            _ => item.solids.iter().map(solid).collect(),
        };
        vec![(material, solids)]
    };
    Some(Shape {
        id: item.id.clone(),
        kind: item.kind,
        parts,
    })
}

/// What rooms wear on floor and walls, added to the shapes of their spaces.
pub fn finishes(p: &Project, g: &Geometry, shapes: &mut Vec<Shape>) {
    let mut lids: HashMap<usize, Prism> =
        bimowl_geom::finishes::overhead(p, g).into_iter().collect();
    for (i, coats) in bimowl_geom::finishes::coats(p, g) {
        let lid = lids
            .remove(&i)
            .map(|x| ("paint".to_string(), vec![solid(&x)]));
        let coats = coats.into_iter();
        let coats = coats.map(|c| {
            let sloped = c.faces.iter().flat_map(|f| under_roof(f, &[]));
            let all = c.solids.iter().map(solid).chain(sloped);
            (c.material, all.collect::<Vec<_>>())
        });
        let coats = coats.chain(lid);
        let id = &g.items[i].id;
        match shapes.iter_mut().find(|s| s.id == *id) {
            Some(s) => s.parts.extend(coats),
            None => shapes.push(Shape {
                id: id.clone(),
                kind: Kind::Space,
                parts: coats.collect(),
            }),
        }
    }
}

/// Render shapes of the site: ground, streets and neighbours.
pub fn site(p: &Project, g: &Geometry) -> Vec<Shape> {
    let bodies = bimowl_geom::site::site(p, g).into_iter();
    let shape = |b: bimowl_geom::site::Body| {
        let piece = |x: &bimowl_geom::site::Piece| Solid {
            lean: x.lean,
            level_foot: x.lean.is_some() && !x.band,
            ..solid(&x.solid)
        };
        let solids = match b.pieces.is_empty() {
            true => vec![solid(&b.solid)],
            false => b.pieces.iter().map(piece).collect(),
        };
        Shape {
            id: ElementId::new("site", Kind::Space, &b.name),
            kind: Kind::Space,
            parts: vec![(b.look, solids)],
        }
    };
    let mut out: Vec<Shape> = bodies.map(shape).collect();
    for (k, t) in bimowl_geom::site::trees(p).iter().enumerate() {
        let of = |s: &Shape, part: &str| {
            let own = s.id.name().strip_prefix(t.name.as_str());
            own.is_some_and(|x| x.strip_prefix('.') == Some(part))
        };
        out.retain(|s| !of(s, "low") && !of(s, "top"));
        if let Some(s) = out.iter_mut().find(|s| of(s, "middle")) {
            s.parts = vec![("leaves".into(), crown(t, k))];
        }
    }
    out
}

/// How far up in a crown a ring of it is, and how wide it is there.
const RINGS: [(f64, f64); 7] = [
    (0.0, 0.3),
    (0.1, 0.72),
    (0.28, 0.97),
    (0.5, 1.0),
    (0.72, 0.84),
    (0.9, 0.52),
    (1.0, 0.18),
];

/// The crown of the `k`th tree: rings one on the other, round with a few lobes, each a little beside the
/// last. No two trees in a row are the same, and every time the same.
fn crown(t: &bimowl_geom::site::Tree, k: usize) -> Vec<Solid> {
    const SIDES: usize = 9;
    let (foot, r) = (t.stem(), t.crown());
    let high = t.z + t.height - foot;
    // the golden angle turns every tree another way
    let turn = k as f64 * 2.399_963;
    let ring = |(j, (up, wide)): (usize, (f64, f64))| -> (Vec<Point2>, Mm) {
        let sway = turn + 2.1 * j as f64;
        let off = 0.06 * r * (up * (1.0 - up) * 4.0);
        let at = Point2::new(t.at.x + off * sway.cosine(), t.at.y + off * sway.sine());
        let corner = |i: usize| {
            let a = std::f64::consts::TAU * i as f64 / SIDES as f64;
            let lobes = 0.9 + 0.07 * (2.0 * a + turn).sine() + 0.05 * (3.0 * a - 2.0 * turn).sine();
            let d = 0.92 * r * wide * lobes;
            Point2::new(at.x + d * (a + turn).cosine(), at.y + d * (a + turn).sine())
        };
        ((0..SIDES).map(corner).collect(), foot + up * high)
    };
    let rings: Vec<_> = RINGS.into_iter().enumerate().map(ring).collect();
    let part = |x: &[(Vec<Point2>, Mm)]| {
        let (profile, z0) = (Profile::poly(x[0].0.clone()), x[0].1);
        Solid {
            head: Some(x[1].0.clone()),
            ..solid(&Prism {
                profile,
                z0,
                z1: x[1].1,
            })
        }
    };
    rings.windows(2).map(part).collect()
}

/// Render shapes of every visible element, in model order; `level` keeps one level only,
/// `detail` gives windows, doors and curtain walls their frames.
pub fn shapes(g: &Geometry, level: Option<&str>, detail: bool) -> Vec<Shape> {
    let built: HashSet<&str> = g
        .items
        .iter()
        .filter(|i| i.kind != Kind::Space)
        .map(|i| i.id.level())
        .collect();
    g.items
        .iter()
        .filter(|i| level.is_none_or(|l| i.id.level() == l))
        // a room shows its ceiling, but not where one looks into a single level from above
        .filter(|i| {
            let ceiling = detail && level.is_none() && !i.parts.is_empty();
            i.kind != Kind::Space || ceiling || !built.contains(i.id.level())
        })
        .filter_map(|i| shape(i, detail))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crowns_are_round_and_none_is_like_the_next() {
        let tree = |x: Mm| bimowl_geom::site::Tree {
            name: "tree.north.1".into(),
            at: Point2::new(x, 0.0),
            z: 0.0,
            height: 6000.0,
            side: bimowl_core::model::Look::North,
            plant: None,
        };
        let (a, b) = (crown(&tree(0.0), 0), crown(&tree(0.0), 1));
        assert_eq!(a, crown(&tree(0.0), 0), "every time the same");
        assert_ne!(a, b);
        assert_eq!((a[0].z0, a[5].z1), (tree(0.0).stem(), 6000.0));
        for x in &a {
            assert!(x.z0 < x.z1);
            let wide = x.outer.iter().chain(x.head.iter().flatten());
            let far = wide.map(|q| q.x.hypotenuse(q.y)).fold(0.0, f64::max);
            assert!(far < 1.05 * tree(0.0).crown(), "{far}");
        }
        // one ring stands on the other
        assert!(
            a.windows(2)
                .all(|x| x[0].head.as_ref() == Some(&x[1].outer))
        );
    }

    #[test]
    fn a_curved_wall_is_open_where_its_windows_are() {
        let p = |r: f64, d: f64| {
            let (s, c) = d.to_radians().sine_cosine();
            Point2::new(r * c, r * s)
        };
        // a quarter in three chords, 200 thick; a window over the bend at 30 degrees
        let ring = |r0: f64, r1: f64, at: &[f64]| Profile::Polygon {
            outer: at
                .iter()
                .map(|d| p(r1, *d))
                .chain(at.iter().rev().map(|d| p(r0, *d)))
                .collect(),
            holes: Vec::new(),
        };
        let prism = |profile, z0, z1| Prism { profile, z0, z1 };
        let wall = prism(ring(4900.0, 5100.0, &[0.0, 30.0, 60.0, 90.0]), 0.0, 3000.0);
        let hole = prism(ring(4900.0, 5100.0, &[20.0, 30.0, 40.0]), 1000.0, 2000.0);
        let all = wall_pieces(&wall, std::slice::from_ref(&hole));
        let volume = |s: &Solid| {
            let profile = Profile::Polygon {
                outer: s.outer.clone(),
                holes: Vec::new(),
            };
            profile.area() * (s.z1 - s.z0)
        };
        let left: f64 = all.iter().map(volume).sum();
        let want = wall.volume() - hole.volume();
        assert!((left / want - 1.0).abs() < 0.01, "{left} {want}");
        // nothing of the wall is left in the window
        let in_it = |s: &&Solid| s.z0 < 1500.0 && s.z1 > 1500.0;
        assert_eq!(all.iter().filter(in_it).count(), 3);
    }

    #[test]
    fn wall_is_split_around_a_window() {
        let band = |x0: f64, x1: f64, t: f64| Profile::Polygon {
            outer: vec![
                Point2::new(x0, -t),
                Point2::new(x1, -t),
                Point2::new(x1, t),
                Point2::new(x0, t),
            ],
            holes: Vec::new(),
        };
        let w = Prism {
            profile: band(0.0, 5000.0, 150.0),
            z0: 0.0,
            z1: 3000.0,
        };
        let v = Prism {
            profile: band(1000.0, 2000.0, 150.0),
            z0: 900.0,
            z1: 2100.0,
        };
        let pieces = wall_pieces(&w, &[v]);
        // left, below, above, right
        assert_eq!(pieces.len(), 4);
        let vol: f64 = pieces
            .iter()
            .map(|s| (s.outer[1].x - s.outer[0].x).abs() * 300.0 * (s.z1 - s.z0))
            .sum();
        assert!((vol - (5000.0 * 3000.0 - 1000.0 * 1200.0) * 300.0).abs() < 1.0);
    }
}
