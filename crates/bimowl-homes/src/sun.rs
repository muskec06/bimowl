// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Hours of sun in the living rooms, by geometry alone: a clear sky, an open horizon, and in the
//! way the building itself and its neighbours. A room has sun while the middle of one metre of its
//! glass has it, at the inner face of the wall, 1.2 m over the floor or 0.3 m over the sill, much as
//! EN 17037 looks at sunlight (which takes one point for an opening). A skylight is looked at from the
//! middle of its pane. A high sun that only falls on
//! the floor behind the glass is not in it. Trees, railings and sun screens are left out.

use crate::{Home, LIVING, Light, Size, ring};
use bimowl_core::math::Exact;
use bimowl_core::model::{Element, ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::shots::YEAR;
use bimowl_geom::sun::position;
use bimowl_geom::{Geometry, Prism, Profile};

/// The days asked for: month, day.
pub const DAYS: [(u32, u32); 3] = [(12, 21), (3, 21), (6, 21)];
/// Minutes between two looks at the sun.
pub const STEP: u32 = 5;
const EYE: Mm = 1200.0;
const OVER_SILL: Mm = 300.0;
/// Over the pane of a skylight.
const CLEAR: Mm = 60.0;
/// What rises so little out of the face of a wall, by how far off it is, takes no sky one could tell of.
const SLIVER: f64 = 0.03;

/// Whether light comes through a door, a window or a wall.
pub(crate) fn clear(p: &Project, e: &Element, material: &str) -> bool {
    match &e.data {
        ElementData::Window(_) => true,
        ElementData::Door(d) => p
            .types
            .door
            .get(&d.door_type)
            .is_some_and(|t| t.frame.glass),
        ElementData::Wall(_) => material == "glass" || p.types.screen(&e.data),
        _ => false,
    }
}

/// Straight out of a light: in the plan, and upward.
type Way = (Point2, f64);

/// What the sun does not come through, with the box around it.
struct Block {
    /// The element, or the neighbour.
    of: Result<usize, String>,
    solids: Vec<Solid>,
    voids: Vec<Solid>,
}

struct Solid {
    /// Lowest and highest of x, y and z.
    lo: [Mm; 3],
    hi: [Mm; 3],
    ring: Vec<Point2>,
    holes: Vec<Vec<Point2>>,
}

impl Solid {
    fn new(s: &Prism) -> Solid {
        let ring = ring(s);
        let holes = match &s.profile {
            Profile::Polygon { holes, .. } => holes.clone(),
            Profile::Circle { .. } => Vec::new(),
        };
        let of = |f: fn(&Point2) -> Mm, by: fn(Mm, Mm) -> Mm, from: Mm| {
            ring.iter().map(f).fold(from, by)
        };
        let lo = [
            of(|q| q.x, f64::min, f64::MAX),
            of(|q| q.y, f64::min, f64::MAX),
            s.z0,
        ];
        let hi = [
            of(|q| q.x, f64::max, f64::MIN),
            of(|q| q.y, f64::max, f64::MIN),
            s.z1,
        ];
        Solid {
            lo,
            hi,
            ring,
            holes,
        }
    }

    /// Whether any of it lies out of the wall or over the roof, and higher than the eye.
    fn before(&self, eye: [Mm; 3], (out, up): Way) -> bool {
        let high = (self.hi[2] - eye[2]) * up;
        let far = |q: &Point2| (q.x - eye[0]) * out.x + (q.y - eye[1]) * out.y + high;
        self.hi[2] > eye[2] && self.ring.iter().any(|q| far(q) > 1.0)
    }

    /// How far it comes out of the plane of a light, by how far it is from its middle, at least.
    fn rises(&self, at: [Mm; 3], (out, up): Way) -> f64 {
        let gap = |k: usize| (self.lo[k] - at[k]).max(at[k] - self.hi[k]).max(0.0);
        let far = gap(0).hypotenuse(gap(1)).hypotenuse(gap(2));
        let high = (self.hi[2] - at[2]) * up;
        let out = |q: &Point2| (q.x - at[0]) * out.x + (q.y - at[1]) * out.y + high;
        self.ring.iter().map(out).fold(0.0, f64::max) / far.max(1.0)
    }

    /// The stretches of a ray that lie in it.
    fn along(&self, eye: [Mm; 3], d: [f64; 3], out: &mut Vec<(f64, f64)>) {
        let (mut from, mut to) = (0.0f64, f64::MAX);
        for k in 0..3 {
            if d[k].abs() < 1e-12 {
                if eye[k] <= self.lo[k] || eye[k] >= self.hi[k] {
                    return;
                }
                continue;
            }
            let (a, b) = ((self.lo[k] - eye[k]) / d[k], (self.hi[k] - eye[k]) / d[k]);
            from = from.max(a.min(b));
            to = to.min(a.max(b));
        }
        if from >= to {
            return;
        }
        let mut cuts = vec![from, to];
        for v in std::iter::once(&self.ring).chain(&self.holes) {
            for (i, a) in v.iter().enumerate() {
                let b = v[(i + 1) % v.len()];
                let (ex, ey) = (b.x - a.x, b.y - a.y);
                let by = d[0] * ey - d[1] * ex;
                if by.abs() < 1e-9 {
                    continue;
                }
                let (ax, ay) = (a.x - eye[0], a.y - eye[1]);
                let (t, s) = ((ax * ey - ay * ex) / by, (ax * d[1] - ay * d[0]) / by);
                if from < t && t < to && (-1e-9..=1.0 + 1e-9).contains(&s) {
                    cuts.push(t);
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        for w in cuts.windows(2).filter(|w| w[1] - w[0] > 1e-6) {
            let t = (w[0] + w[1]) / 2.0;
            let q = Point2::new(eye[0] + d[0] * t, eye[1] + d[1] * t);
            let is = |v: &[Point2]| bimowl_geom::poly::inside(q, v);
            if is(&self.ring) && !self.holes.iter().any(|h| is(h)) {
                out.push((w[0], w[1]));
            }
        }
    }
}

impl Block {
    fn stops(&self, eye: [Mm; 3], d: [f64; 3]) -> bool {
        self.before(eye, d, f64::MAX)
    }

    /// Whether it lies on the way, no farther than `to`.
    fn before(&self, eye: [Mm; 3], d: [f64; 3], to: f64) -> bool {
        let mut within = Vec::new();
        self.solids
            .iter()
            .for_each(|s| s.along(eye, d, &mut within));
        if within.is_empty() {
            return false;
        }
        let mut free = Vec::new();
        self.voids.iter().for_each(|s| s.along(eye, d, &mut free));
        free.sort_by(|a, b| a.0.total_cmp(&b.0));
        // a millimetre of what is left counts
        let near = within.iter().map(|(a, b)| (*a, b.min(to)));
        near.filter(|(a, _)| *a < to).any(|(a, b)| {
            let mut at = a;
            for (c, e) in &free {
                if c - at > 1.0 {
                    break;
                }
                at = at.max(*e);
            }
            b - at > 1.0
        })
    }
}

fn blocks(p: &Project, g: &Geometry) -> Vec<Block> {
    let solid = |k: Kind| {
        use Kind::*;
        matches!(k, Wall | Slab | Column | Beam | Door | Stair | Ramp)
    };
    let of = |v: &[Prism]| v.iter().map(Solid::new).collect();
    let own = p.elements.iter().zip(&g.items).enumerate();
    let own = own
        .filter(|(_, (e, i))| solid(e.kind()) && !clear(p, e, &i.material))
        .map(|(k, (_, i))| Block {
            of: Ok(k),
            solids: of(&i.solids),
            voids: of(&i.voids),
        });
    let around = bimowl_geom::site::site(p, g).into_iter();
    let around = around
        .filter(|b| b.name.starts_with("neighbour."))
        .map(|b| Block {
            of: Err(b.name.clone()),
            solids: vec![Solid::new(&b.solid)],
            voids: Vec::new(),
        });
    own.chain(around).collect()
}

/// What stands in the way of light: the building, without what is clear, and its neighbours.
pub struct Shade(Vec<Block>);

/// What of it can stand between the places of a room and the sky in one window.
pub struct Near<'a>(Vec<&'a Block>);

impl Shade {
    pub fn new(p: &Project, g: &Geometry) -> Shade {
        Shade(blocks(p, g))
    }

    /// For looks upward from height `z` in the room with outline `ring`, out through a window: what stands
    /// in the room and its walls no higher than the window, and what is before the outer face.
    pub fn near(&self, ring: &[Point2], z: Mm, l: &Light) -> Near<'_> {
        let of = |f: fn(&Point2) -> Mm, by: fn(Mm, Mm) -> Mm, from: Mm| {
            ring.iter().map(f).fold(from, by)
        };
        let by = l.deep + 1.0;
        let lo = [
            of(|q| q.x, f64::min, f64::MAX) - by,
            of(|q| q.y, f64::min, f64::MAX) - by,
        ];
        let hi = [
            of(|q| q.x, f64::max, f64::MIN) + by,
            of(|q| q.y, f64::max, f64::MIN) + by,
        ];
        let eye = [l.at.x + l.out.x * l.deep, l.at.y + l.out.y * l.deep, z];
        let from = [eye[0], eye[1], (l.z0 + l.z1) / 2.0];
        let near = |s: &Solid| {
            let inside = (0..2).all(|k| s.lo[k] < hi[k] && s.hi[k] > lo[k]);
            s.hi[2] > z
                && ((inside && s.lo[2] < l.z1)
                    || s.before(eye, (l.out, l.up)) && s.rises(from, (l.out, l.up)) > SLIVER)
        };
        Near(
            self.0
                .iter()
                .filter(|b| b.solids.iter().any(near))
                .collect(),
        )
    }
}

impl Near<'_> {
    /// Whether something stops the light that comes to `eye` from `d`, no farther than `to`.
    pub fn stops(&self, eye: [Mm; 3], d: [f64; 3], to: f64) -> bool {
        self.0.iter().any(|b| b.before(eye, d, to))
    }

    /// Whether what one sees first that way is seen from below.
    pub fn under(&self, eye: [Mm; 3], d: [f64; 3]) -> bool {
        let mut first = (f64::MAX, false);
        let mut within = Vec::new();
        for s in self.0.iter().flat_map(|b| &b.solids) {
            within.clear();
            s.along(eye, d, &mut within);
            let from = within.iter().map(|x| x.0).fold(f64::MAX, f64::min);
            if from < first.0 {
                let high = eye[2] + d[2] * from;
                first = (from, d[2] > 0.0 && (high - s.lo[2]).abs() < 1.0);
            }
        }
        first.1
    }
}

/// A look at the sun: minutes after midnight, and the way to it.
pub type Look = (u32, [f64; 3]);

/// The looks at the sun of a day (month, day) while it is up; `None` without `site latitude … longitude …`.
pub fn looks(p: &Project, (month, day): (u32, u32)) -> Option<Vec<Look>> {
    let at = p.site.place?;
    let looks = (0..24 * 60 / STEP).filter_map(|i| {
        let hours = f64::from(i * STEP) / 60.0 + f64::from(STEP) / 120.0;
        let s = position(
            (YEAR, month, day),
            hours,
            at.zone(),
            (at.latitude, at.longitude),
        );
        let (up, flat) = s.altitude.to_radians().sine_cosine();
        let (x, y) = (s.azimuth + at.north).to_radians().sine_cosine();
        (s.altitude > 0.0).then_some((i * STEP, [x * flat, y * flat, up]))
    });
    Some(looks.collect())
}

/// A place the sun is looked at from, and what may stand in its way there.
pub struct Eye<'a> {
    at: [Mm; 3],
    way: Way,
    near: Vec<&'a Block>,
}

/// The sun of one day at some places together.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sun {
    pub hours: f64,
    /// So long it would have with nothing in the way.
    pub faces: f64,
    /// From and to, in minutes after midnight.
    pub when: Vec<(u32, u32)>,
    /// What is in the way for the longest time.
    pub by: Option<String>,
}

impl Shade {
    /// The places from which the sun is looked at through these lights.
    pub fn eyes<'a>(&self, p: &Project, lights: impl Iterator<Item = &'a Light>) -> Vec<Eye<'_>> {
        let of = |l: &Light| self.eye(eye(p, l), (l.out, l.up));
        lights.map(of).collect()
    }

    /// A place in the open.
    pub fn open(&self, at: [Mm; 3]) -> Eye<'_> {
        self.eye(at, (Point2::new(0.0, 0.0), 1.0))
    }

    fn eye(&self, at: [Mm; 3], way: Way) -> Eye<'_> {
        let near = |b: &&Block| b.solids.iter().any(|s| s.before(at, way));
        Eye {
            at,
            way,
            near: self.0.iter().filter(near).collect(),
        }
    }

    /// The sun at any of the places.
    pub fn sun(&self, p: &Project, eyes: &[Eye], looks: &[Look]) -> Sun {
        let mut out = Sun::default();
        let (mut sunny, mut faces) = (0, 0);
        let mut by: Vec<(&Result<usize, String>, u32)> = Vec::new();
        for (at, d) in looks {
            let mut stop = None;
            let mut shines = false;
            for e in eyes {
                let (out, up) = e.way;
                if d[0] * out.x + d[1] * out.y + d[2] * up <= 0.0 {
                    continue;
                }
                match e.near.iter().find(|b| b.stops(e.at, *d)) {
                    Some(b) => stop = stop.or(Some(&b.of)),
                    None => {
                        shines = true;
                        break;
                    }
                }
            }
            faces += u32::from(shines || stop.is_some());
            if shines {
                sunny += 1;
                match out.when.last_mut() {
                    Some(w) if w.1 == *at => w.1 = at + STEP,
                    _ => out.when.push((*at, at + STEP)),
                }
            } else if let Some(b) = stop {
                match by.iter_mut().find(|x| x.0 == b) {
                    Some(x) => x.1 += 1,
                    None => by.push((b, 1)),
                }
            }
        }
        let most = by.iter().map(|x| x.1).max();
        let most = by.iter().find(|x| Some(x.1) == most);
        out.by = most.map(|x| match x.0 {
            Ok(i) => p.elements[*i].id().to_string(),
            Err(n) => n.clone(),
        });
        out.hours = f64::from(sunny * STEP) / 60.0;
        out.faces = f64::from(faces * STEP) / 60.0;
        out
    }
}

/// Hours of sun on `DAYS` in the living rooms of each home; `None` for one that has none yet.
/// Nothing at all without a `site latitude … longitude …`.
pub fn hours(p: &Project, g: &Geometry, homes: &[(Home, Size)]) -> Option<Vec<Option<[f64; 3]>>> {
    let days: Vec<Vec<Look>> = DAYS.iter().map(|d| looks(p, *d)).collect::<Option<_>>()?;
    let shade = Shade::new(p, g);
    let living = |i: &usize| matches!(&p.elements[*i].data, ElementData::Space(s) if LIVING.contains(&s.usage.as_str()));
    let one = |(h, s): &(Home, Size)| {
        if !h.rooms.iter().any(living) {
            return None;
        }
        let eyes = shade.eyes(p, s.lights.iter().filter(|l| l.glass && living(&l.room)));
        Some([0, 1, 2].map(|k| shade.sun(p, &eyes, &days[k]).hours))
    };
    Some(homes.iter().map(one).collect())
}

/// Where the sun is looked at from.
fn eye(p: &Project, l: &Light) -> [Mm; 3] {
    // on a skylight itself, clear of the steps a roof that falls is made of here
    if l.up > 0.0 {
        return [l.at.x, l.at.y, l.z1 + CLEAR];
    }
    let floor = p.level(&p.elements[l.room].level);
    let z = (floor.map_or(l.z0, |f| f.elevation) + EYE).max(l.z0 + OVER_SILL);
    let z = if z < l.z1 { z } else { (l.z0 + l.z1) / 2.0 };
    [l.at.x, l.at.y, z]
}
