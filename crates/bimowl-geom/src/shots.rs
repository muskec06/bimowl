// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Cameras of the shots of a model, in model coordinates (mm).

use crate::sun::{self, Sun};
use crate::{Geometry, Prism, Profile, poly};
use bimowl_core::math::Exact;
use bimowl_core::model::{Kind, Lens, Look, Mm, Mood, Point2, Project, Shot, Stand};

/// Width of the picture behind the lens.
const FILM: Mm = 36.0;
/// Share of the picture a building may fill when the distance is not given.
const FILL: f64 = 0.86;
/// A camera stands this far behind a pool it looks over.
const BANK: Mm = 1500.0;
/// How far a camera in a room keeps from its walls.
const OFF_WALL: Mm = 400.0;
/// Under a slope so much is over the camera (mm).
const OVER: Mm = 250.0;
/// A camera in a door is this far past the wall (mm).
const PAST: Mm = 150.0;
/// Lens of a room that names none: what shows a room this many times as deep, within limits (mm).
const DEEP: Mm = 250.0;
const LENSES: (Mm, Mm) = (18.0, 32.0);
/// The year of sun positions: a shot names none, and the difference is under 0.3 degrees.
pub const YEAR: i32 = 2026;

pub type P3 = [f64; 3];

/// A pinhole camera. Verticals stay vertical unless it looks down from above the building.
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    pub name: String,
    pub eye: P3,
    /// Unit vectors: where it looks, and what is up in the picture.
    pub forward: P3,
    pub up: P3,
    /// Focal length for a picture 36 mm wide.
    pub focal: Mm,
    /// How far the middle of the picture lies above the axis, in picture widths.
    pub shift: f64,
    /// Pixels.
    pub size: (u32, u32),
    /// Its azimuth is turned to the plan: clockwise from +y.
    pub sun: Option<Sun>,
    pub mood: Mood,
}

fn dot3(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Camera {
    pub fn right(&self) -> P3 {
        let (f, u) = (self.forward, self.up);
        [
            f[1] * u[2] - f[2] * u[1],
            f[2] * u[0] - f[0] * u[2],
            f[0] * u[1] - f[1] * u[0],
        ]
    }

    /// Right and up from the middle of the picture in picture widths, and the depth, which is
    /// positive in front of the camera.
    pub fn project(&self, p: P3) -> (f64, f64, f64) {
        let v = [p[0] - self.eye[0], p[1] - self.eye[1], p[2] - self.eye[2]];
        let depth = dot3(v, self.forward);
        let k = self.focal / FILM / depth;
        (
            dot3(v, self.right()) * k,
            dot3(v, self.up) * k - self.shift,
            depth,
        )
    }

    /// Height of the picture in picture widths.
    pub fn aspect(&self) -> f64 {
        f64::from(self.size.1) / f64::from(self.size.0)
    }

    pub fn sees(&self, p: P3) -> bool {
        let (x, y, depth) = self.project(p);
        depth > 0.0 && x.abs() <= 0.5 && y.abs() <= self.aspect() / 2.0
    }
}

/// Lowest and highest corner of the building above the ground.
pub(crate) fn bounds(p: &Project, g: &Geometry) -> Option<(P3, P3)> {
    let mut b = ([f64::MAX; 3], [f64::MIN; 3]);
    let kinds = [Kind::Space, Kind::Opening];
    let massing = |k: Kind, m: &str| k == Kind::Space && m == "massing";
    let items = g.items.iter();
    let solids = items
        .filter(|i| !kinds.contains(&i.kind) || massing(i.kind, &i.material))
        .flat_map(|i| &i.solids);
    for s in solids {
        for q in corners(s) {
            for (k, v) in [q.x, q.y].into_iter().enumerate() {
                b.0[k] = b.0[k].min(v);
                b.1[k] = b.1[k].max(v);
            }
        }
        b.0[2] = b.0[2].min(s.z0);
        b.1[2] = b.1[2].max(s.z1);
    }
    b.0[2] = b.0[2].max(ground(p));
    (b.0[0] <= b.1[0] && b.0[2] < b.1[2]).then_some(b)
}

/// A camera that sees one side of the building straight on, from the ground to the top, so far away
/// that nothing is larger for being nearer (20 m of depth: 0.1 %); and the width and height of what
/// it sees.
pub fn straight(
    p: &Project,
    g: &Geometry,
    from: bimowl_core::model::Look,
) -> Option<(Camera, Mm, Mm)> {
    const FAR: Mm = 2e7;
    const ROUND: Mm = 300.0;
    let (lo, hi) = bounds(p, g)?;
    let d = from.dir();
    let mid = |k: usize| (lo[k] + hi[k]) / 2.0;
    let wide = if d.x == 0.0 {
        hi[0] - lo[0]
    } else {
        hi[1] - lo[1]
    } + 2.0 * ROUND;
    let high = hi[2] - lo[2] + ROUND;
    let camera = Camera {
        name: from.name().to_string(),
        eye: [mid(0) + d.x * FAR, mid(1) + d.y * FAR, lo[2] + high / 2.0],
        forward: [-d.x, -d.y, 0.0],
        up: [0.0, 0.0, 1.0],
        focal: FILM * FAR / wide,
        shift: 0.0,
        size: (2400, (2400.0 * high / wide).round() as u32),
        sun: None,
        mood: Mood::default(),
    };
    Some((camera, wide, high))
}

pub(crate) fn corners(s: &Prism) -> Vec<Point2> {
    match &s.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center: c, radius } => vec![
            Point2::new(c.x - radius, c.y - radius),
            Point2::new(c.x + radius, c.y + radius),
        ],
    }
}

/// Height of the lowest ground around the building.
pub fn ground(p: &Project) -> Mm {
    p.earth_ends().0
}

/// Camera outside at `distance` from the building in the box `b`.
fn around(shot: &Shot, dir: Point2, distance: Mm, b: &(P3, P3), p: &Project) -> Camera {
    let mid = |k: usize| (b.0[k] + b.1[k]) / 2.0;
    let half = |k: usize| (b.1[k] - b.0[k]) / 2.0;
    let off = half(0) * dir.x.abs() + half(1) * dir.y.abs() + distance;
    let at = Point2::new(mid(0) + dir.x * off, mid(1) + dir.y * off);
    let eye = [at.x, at.y, p.earth(at) + shot.lens.eye];
    let mut c = level(shot, eye, Point2::new(-dir.x, -dir.y));
    if eye[2] > b.1[2] {
        // from above: look at the middle of the building
        let down = mid(2) - eye[2];
        let l = off.hypotenuse(down);
        let (h, v) = (off / l, down / l);
        c.forward = [-dir.x * h, -dir.y * h, v];
        c.up = [-dir.x * -v, -dir.y * -v, h];
        return c;
    }
    let mut ys = box_corners(b).map(|q| c.project(q).1).to_vec();
    if matches!(shot.stand, Stand::Around { distance: None, .. }) {
        let water = pools(p, dir, b).0.into_iter().map(|q| c.project(q));
        ys.extend(water.filter(|q| q.2 > 0.0).map(|q| q.1));
    }
    let (lo, hi) = ends(&ys);
    let frame = c.aspect();
    c.shift = if hi - lo <= frame {
        (lo + hi) / 2.0
    } else {
        // too near for all of it: keep the ground in the picture
        lo + frame * 0.4
    };
    c
}

fn ends(v: &[f64]) -> (f64, f64) {
    v.iter()
        .fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(*x), b.max(*x)))
}

fn box_corners(b: &(P3, P3)) -> [P3; 8] {
    std::array::from_fn(|i| {
        let at = |k: usize| if i >> k & 1 == 0 { b.0[k] } else { b.1[k] };
        [at(0), at(1), at(2)]
    })
}

/// Camera that looks level towards `dir`.
fn level(shot: &Shot, eye: P3, dir: Point2) -> Camera {
    let Lens { focal, size, .. } = shot.lens;
    let focal = focal.unwrap_or(LENSES.0);
    Camera {
        name: shot.name.clone(),
        eye,
        forward: [dir.x, dir.y, 0.0],
        up: [0.0, 0.0, 1.0],
        focal,
        shift: 0.0,
        size,
        sun: None,
        mood: shot.lens.mood,
    }
}

/// The pools before the side of the building that a camera in the direction `dir` looks at, as the ends
/// of the middle half of each, and how far their far edge is from the building.
fn pools(p: &Project, dir: Point2, b: &(P3, P3)) -> (Vec<P3>, Mm) {
    let (mut ends, mut far) = (Vec::new(), 0.0_f64);
    for x in p.site.patches.iter().filter(|x| x.rim.is_some()) {
        let side = x.side.dir();
        let (Some((lo, hi)), true) = (p.patch(x), side.x * dir.x + side.y * dir.y > 0.7) else {
            continue;
        };
        let z = p.patch_top(x).unwrap_or(b.0[2]);
        let (mx, my) = (f64::midpoint(lo.x, hi.x), f64::midpoint(lo.y, hi.y));
        ends.extend(match side.x == 0.0 {
            true => [
                [mx - (hi.x - lo.x) / 4.0, my, z],
                [mx + (hi.x - lo.x) / 4.0, my, z],
            ],
            false => [
                [mx, my - (hi.y - lo.y) / 4.0, z],
                [mx, my + (hi.y - lo.y) / 4.0, z],
            ],
        });
        far = far.max(match x.side {
            Look::South => b.0[1] - lo.y,
            Look::North => hi.y - b.1[1],
            Look::West => b.0[0] - lo.x,
            Look::East => hi.x - b.1[0],
        });
    }
    (ends, far)
}

/// The shortest distance from which the whole building is in the picture, and most of a
/// pool before it.
fn fitting(shot: &Shot, dir: Point2, b: &(P3, P3), p: &Project) -> Mm {
    let (water, far) = pools(p, dir, b);
    let fits = |d: Mm| {
        if d < far + BANK && !water.is_empty() {
            return false;
        }
        let c = around(shot, dir, d, b, p);
        let seen = box_corners(b).map(|q| c.project(q));
        let wide = FILL / 2.0;
        let high = c.aspect() * wide;
        let within = |(x, y, z): (f64, f64, f64)| z > 0.0 && x.abs() <= wide && y.abs() <= high;
        let pool = water.iter().map(|q| c.project(*q));
        let high = c.aspect() / 2.0;
        let whole = |(x, y, z): (f64, f64, f64)| z > 0.0 && x.abs() <= 0.5 && y.abs() <= high;
        seen.into_iter().all(within) && pool.into_iter().all(whole)
    };
    let (mut near, mut far) = (0.0, 1000.0);
    while !fits(far) && far < 1e8 {
        near = far;
        far *= 2.0;
    }
    while far - near > 100.0 {
        let m = (near + far) / 2.0;
        if fits(m) { far = m } else { near = m }
    }
    (far / 100.0).ceil() * 100.0
}

/// The sun of a shot; `None` if it names no time or the model has no place.
fn sun_of(p: &Project, shot: &Shot) -> Option<Sun> {
    let (t, at) = (shot.lens.sun?, p.site.place?);
    let hours = f64::from(t.hour) + f64::from(t.minute) / 60.0;
    let place = (at.latitude, at.longitude);
    let date = (YEAR, t.month, t.day);
    let s = sun::position(date, hours, at.zone(), place);
    Some(Sun {
        azimuth: (s.azimuth + at.north).rem_euclid(360.0),
        ..s
    })
}

type Extent = (Mm, (Mm, Mm), (Mm, Mm));

/// Floor, middle and half the size in x and y of an element.
fn extent(g: &Geometry, id: &str) -> Option<Extent> {
    let body = g
        .items
        .iter()
        .find(|i| i.id.as_str() == id)?
        .solids
        .first()?;
    let q = corners(body);
    let (x0, x1) = ends(&q.iter().map(|q| q.x).collect::<Vec<_>>());
    let (y0, y1) = ends(&q.iter().map(|q| q.y).collect::<Vec<_>>());
    let middle = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    Some((body.z0, middle, ((x1 - x0) / 2.0, (y1 - y0) / 2.0)))
}

/// A lens for a view as deep as this, unless the shot names one.
fn suited(mut c: Camera, shot: &Shot, deep: Mm) -> Camera {
    if shot.lens.focal.is_none() {
        c.focal = (deep / DEEP).clamp(LENSES.0, LENSES.1).round();
    }
    c
}

/// The camera of `shot`; `None` if there is nothing to look at.
pub fn camera(p: &Project, g: &Geometry, shot: &Shot) -> Option<Camera> {
    let mut c = match &shot.stand {
        Stand::Around { from, distance } => {
            let (b, dir) = (bounds(p, g)?, from.dir());
            let d = distance.unwrap_or_else(|| fitting(shot, dir, &b, p));
            around(shot, dir, d, &b, p)
        }
        Stand::Room { space, look } => {
            let (z, (mx, my), (dx, dy)) = extent(g, space)?;
            let (sx, sy) = look.steps();
            let l = (sx * dx).hypotenuse(sy * dy).max(1e-9);
            let mut eye = [
                mx - sx * (dx - OFF_WALL).max(0.0),
                my - sy * (dy - OFF_WALL).max(0.0),
                z + shot.lens.eye,
            ];
            let way = Point2::new(sx * dx / l, sy * dy / l);
            // under a slope as far forward as one can sit there
            let room = g.items.iter().find(|i| i.id.as_str() == space);
            let room = room.filter(|i| !i.loft.is_empty());
            let low = |eye: &P3| {
                let over = room.and_then(|i| i.over(Point2::new(eye[0], eye[1])));
                room.is_some() && over.is_none_or(|top| top < eye[2] + OVER)
            };
            let mut gone = 0.0;
            while low(&eye) && gone < l {
                (eye[0], eye[1]) = (eye[0] + way.x * PAST, eye[1] + way.y * PAST);
                gone += PAST;
            }
            let deep = 2.0 * l - gone;
            let c = suited(level(shot, eye, way), shot, deep);
            match g.items.iter().find(|i| i.id.as_str() == space) {
                Some(room) if room.loft.is_empty() => well_placed(g, room, c, deep),
                _ => c,
            }
        }
        Stand::Door { space, door } => {
            let (z, (mx, my), _) = extent(g, space)?;
            let (_, (x, y), (dx, dy)) = extent(g, door)?;
            // through the wall, which a door is wider than thick in
            let (nx, ny) = match dx < dy {
                true => ((mx - x).signum(), 0.0),
                false => (0.0, (my - y).signum()),
            };
            let past = dx.min(dy) + PAST;
            let eye = [x + nx * past, y + ny * past, z + shot.lens.eye];
            let (ax, ay) = (mx - eye[0], my - eye[1]);
            let l = ax.hypotenuse(ay).max(1.0);
            suited(level(shot, eye, Point2::new(ax / l, ay / l)), shot, 2.0 * l)
        }
        Stand::Grid { at, level: l, look } => {
            let (q, z) = (p.grid.resolve(at)?, p.level(l)?.elevation);
            level(shot, [q.x, q.y, z + shot.lens.eye], look.dir())
        }
    };
    c.sun = sun_of(p, shot);
    Some(c)
}

/// What is nearer than this to a camera, and higher than it, fills a side of its picture (mm).
const NEAR: Mm = 1800.0;
/// So much of a picture may be behind what is near.
const SPOILT: f64 = 0.04;
/// So much of a picture of a room may be its ceiling.
const LID: f64 = 1.0 / 3.0;
/// The ways of a picture that are looked at, across and up.
const RAYS: (usize, usize) = (24, 14);

/// The ways from the eye through a picture, one unit deep.
fn rays(c: &Camera) -> Vec<P3> {
    let (r, k) = (c.right(), FILM / c.focal);
    let part = |i: usize, n: usize| (i as f64 + 0.5) / n as f64 - 0.5;
    let all = (0..RAYS.0).flat_map(|i| (0..RAYS.1).map(move |j| (i, j)));
    all.map(|(i, j)| {
        let x = part(i, RAYS.0) * k;
        let y = (part(j, RAYS.1) * c.aspect() + c.shift) * k;
        std::array::from_fn(|a| c.forward[a] + r[a] * x + c.up[a] * y)
    })
    .collect()
}

/// How far along `way`, in its lengths, the side of an upright body is met from `eye`.
fn met(s: &Prism, eye: &P3, way: &P3) -> Option<f64> {
    let ring = match &s.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { .. } => {
            let q = corners(s);
            crate::site::rect(q[0], q[1])
        }
    };
    let hit = |k: usize| {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        let (ex, ey) = (b.x - a.x, b.y - a.y);
        let det = way[0] * ey - way[1] * ex;
        if det.abs() < 1e-9 {
            return None;
        }
        let (px, py) = (a.x - eye[0], a.y - eye[1]);
        let t = (px * ey - py * ex) / det;
        let u = (px * way[1] - py * way[0]) / det;
        let z = eye[2] + way[2] * t;
        ((0.0..=1.0).contains(&u) && t > 0.0 && s.z0 <= z && z <= s.z1).then_some(t)
    };
    (0..ring.len())
        .filter_map(hit)
        .min_by(|a, b| a.total_cmp(b))
}

/// Share of the picture behind high furniture that stands right before the camera, and the piece most of it is
/// behind.
pub fn spoilt<'a>(g: &'a Geometry, c: &Camera) -> (f64, Option<&'a crate::Item>) {
    let by = |i: &&crate::Item| {
        i.kind == Kind::Piece
            && i.solids.iter().any(|s| {
                let q = corners(s);
                let (x, y) = (
                    ends(&q.iter().map(|q| q.x).collect::<Vec<_>>()),
                    ends(&q.iter().map(|q| q.y).collect::<Vec<_>>()),
                );
                let off = |v: f64, (a, b): (f64, f64)| (a - v).max(v - b).max(0.0);
                let high = s.z0 < c.eye[2] && c.eye[2] < s.z1;
                high && off(c.eye[0], x).hypotenuse(off(c.eye[1], y)) < NEAR
            })
    };
    let near: Vec<&crate::Item> = g.items.iter().filter(by).collect();
    if near.is_empty() {
        return (0.0, None);
    }
    let mut hits = vec![0_usize; near.len()];
    for way in rays(c) {
        let first = near.iter().enumerate().filter_map(|(k, i)| {
            let all = i.solids.iter().filter_map(|s| met(s, &c.eye, &way));
            all.min_by(|a, b| a.total_cmp(b)).map(|t| (t, k))
        });
        if let Some((t, k)) = first.min_by(|a, b| a.0.total_cmp(&b.0))
            && t < NEAR
        {
            hits[k] += 1;
        }
    }
    let most = (0..near.len()).max_by_key(|k| hits[*k]);
    let share = hits.iter().sum::<usize>() as f64 / (RAYS.0 * RAYS.1) as f64;
    (share, most.map(|k| near[k]))
}

/// The camera moved within its corner to where no furniture fills a side of the picture, still looking at
/// the same place, and its picture down until the ceiling is no more than a third of it.
fn well_placed(g: &Geometry, room: &crate::Item, c: Camera, deep: Mm) -> Camera {
    const STEP: Mm = 250.0;
    const STEPS: i32 = 6;
    let aim = [
        c.eye[0] + c.forward[0] * deep,
        c.eye[1] + c.forward[1] * deep,
    ];
    let free = |eye: &P3| {
        let round = [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (0.0, 0.0),
        ];
        round.iter().all(|(x, y)| {
            let q = Point2::new(eye[0] + 200.0 * x, eye[1] + 200.0 * y);
            let over = |s: &Prism| match &s.profile {
                Profile::Polygon { outer, .. } => poly::inside(q, outer),
                Profile::Circle { center, radius } => crate::dist(q, *center) < *radius,
            };
            let solid = |i: &&crate::Item| !matches!(i.kind, Kind::Space | Kind::Opening);
            let bodies = g.items.iter().filter(solid).flat_map(|i| &i.solids);
            let mut high = bodies.filter(|s| s.z0 < eye[2] && eye[2] < s.z1);
            room.solids.iter().any(over) && !high.any(over)
        })
    };
    let mut best = c.clone();
    let mut least = spoilt(g, &c).0;
    if least > SPOILT {
        // the way it looks, as steps along x and y
        let way = |k: usize| match c.forward[k].abs() < 0.2 {
            true => vec![0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6, -6],
            false => (0..=STEPS)
                .map(|n| n * c.forward[k].signum() as i32)
                .collect(),
        };
        let ys = way(1);
        let mut all: Vec<(i32, i32)> = way(0)
            .into_iter()
            .flat_map(|x| ys.iter().map(move |y| (x, *y)))
            .collect();
        all.sort_by_key(|(x, y)| x * x + y * y);
        for (x, y) in all {
            let eye = [
                c.eye[0] + f64::from(x) * STEP,
                c.eye[1] + f64::from(y) * STEP,
                c.eye[2],
            ];
            let (ax, ay) = (aim[0] - eye[0], aim[1] - eye[1]);
            let l = ax.hypotenuse(ay);
            if l < deep / 2.0 || !free(&eye) {
                continue;
            }
            let moved = Camera {
                eye,
                forward: [ax / l, ay / l, 0.0],
                ..c.clone()
            };
            let share = spoilt(g, &moved).0;
            if share < least - 0.01 {
                (best, least) = (moved, share);
            }
            if least <= SPOILT {
                break;
            }
        }
    }
    while lid(room, &best) > LID && best.shift > -0.2 {
        best.shift -= 0.01;
    }
    best
}

/// Share of the picture that the ceiling of a room takes.
fn lid(room: &crate::Item, c: &Camera) -> f64 {
    let Some(body) = room.solids.first() else {
        return 0.0;
    };
    let up = |way: &P3| {
        let t = (body.z1 - c.eye[2]) / way[2].max(1e-9);
        let side = Prism {
            z0: f64::MIN,
            z1: f64::MAX,
            ..body.clone()
        };
        way[2] > 0.0 && met(&side, &c.eye, way).is_none_or(|wall| t < wall)
    };
    let all = rays(c);
    all.iter().filter(|w| up(w)).count() as f64 / all.len() as f64
}

/// Whether it looks at the building from outside: from around it, or from a point of the grid that no
/// floor lies over or under.
pub fn outside(p: &Project, g: &Geometry, shot: &Shot) -> bool {
    let Stand::Grid { at, .. } = &shot.stand else {
        return matches!(shot.stand, Stand::Around { .. });
    };
    let Some(q) = p.grid.resolve(at) else {
        return false;
    };
    let floors = g.items.iter().filter(|i| i.kind == Kind::Slab);
    let over = |s: &Prism| match &s.profile {
        Profile::Polygon { outer, .. } => poly::inside(q, outer),
        Profile::Circle { center, radius } => crate::dist(q, *center) < *radius,
    };
    !floors.flat_map(|i| &i.solids).any(over)
}

/// Whether the camera stands where nobody can: inside something solid, or outside its room.
pub fn blocked(g: &Geometry, shot: &Shot, c: &Camera) -> Option<String> {
    let q = Point2::new(c.eye[0], c.eye[1]);
    let within = |s: &Prism| {
        let plan = match &s.profile {
            Profile::Polygon { outer, holes } => {
                poly::inside(q, outer) && !holes.iter().any(|h| poly::inside(q, h))
            }
            Profile::Circle { center, radius } => crate::dist(q, *center) < *radius,
        };
        plan && s.z0 < c.eye[2] && c.eye[2] < s.z1
    };
    if let Stand::Room { space, .. } | Stand::Door { space, .. } = &shot.stand {
        let room = g.items.iter().find(|i| i.id.as_str() == space)?;
        let under = |i: &crate::Item| i.over(q).is_some_and(|top| c.eye[2] < top);
        let held = match room.loft.is_empty() {
            true => room.solids.iter().any(within),
            false => under(room),
        };
        if !held {
            return Some(format!("outside {space}"));
        }
    }
    let solid = |k: Kind| !matches!(k, Kind::Space | Kind::Opening);
    let hit = g
        .items
        .iter()
        .find(|i| solid(i.kind) && i.solids.iter().any(within) && !i.voids.iter().any(within))?;
    Some(format!("inside {}", hit.id))
}

/// Whether any part of the building is in the picture.
pub fn sees_building(p: &Project, g: &Geometry, c: &Camera) -> bool {
    let Some(b) = bounds(p, g) else { return false };
    if (0..3).all(|k| b.0[k] <= c.eye[k] && c.eye[k] <= b.1[k]) {
        return true;
    }
    const N: usize = 8;
    let at = |k: usize, i: usize| b.0[k] + (b.1[k] - b.0[k]) * i as f64 / N as f64;
    (0..=N).any(|i| (0..=N).any(|j| (0..=N).any(|k| c.sees([at(0, i), at(1, j), at(2, k)]))))
}

/// Whether the crown of a tree is between the camera and a point.
fn crowned(c: &Camera, t: &crate::site::Tree, q: P3) -> bool {
    // a crown is an egg; the way from the eye to a point, measured in its radii
    let (wide, tall) = (t.crown(), (t.z + t.height - t.stem()) / 2.0);
    let middle = [t.at.x, t.at.y, t.stem() + tall];
    let size = [wide, wide, tall];
    let from: P3 = std::array::from_fn(|k| (c.eye[k] - middle[k]) / size[k]);
    let way: P3 = std::array::from_fn(|k| (q[k] - c.eye[k]) / size[k]);
    let along = (-dot3(from, way) / dot3(way, way).max(1e-9)).clamp(0.0, 1.0);
    let near: P3 = std::array::from_fn(|k| from[k] + way[k] * along);
    dot3(near, near) < 1.0
}

/// How much of what a camera sees of the building stands behind trees, hedges and fences of the plot: 0 to 1.
pub fn behind_trees(p: &Project, g: &Geometry, c: &Camera) -> f64 {
    let Some(b) = bounds(p, g) else { return 0.0 };
    let (trees, rows) = (crate::site::trees(p), crate::borders::blocks(p));
    if trees.is_empty() && rows.is_empty() {
        return 0.0;
    }
    const N: usize = 8;
    let at = |k: usize, i: usize| b.0[k] + (b.1[k] - b.0[k]) * i as f64 / N as f64;
    let all = (0..=N).flat_map(|i| (0..=N).flat_map(move |j| (0..=N).map(move |k| (i, j, k))));
    let seen: Vec<P3> = all
        .map(|(i, j, k)| [at(0, i), at(1, j), at(2, k)])
        .filter(|q| c.sees(*q))
        .collect();
    let hidden = seen.iter().filter(|q| {
        trees.iter().any(|t| crowned(c, t, **q)) || rows.iter().any(|x| through(c, x, **q))
    });
    hidden.count() as f64 / seen.len().max(1) as f64
}

/// How much of the pool or terrace before the building that is hidden most stands behind trees and hedges: 0 to 1.
pub fn behind_hedges(p: &Project, g: &Geometry, c: &Camera) -> f64 {
    let Some(b) = bounds(p, g) else { return 0.0 };
    let (trees, hedges) = (crate::site::trees(p), crate::borders::hedges(p));
    if trees.is_empty() && hedges.is_empty() {
        return 0.0;
    }
    let mut most: f64 = 0.0;
    for x in &p.site.patches {
        if p.site.streets.iter().any(|s| s.side == x.side) {
            continue;
        }
        let Some((lo, hi)) = p.patch(x) else { continue };
        // on the side one looks from
        let d = x.side.dir();
        let (k, out) = if d.x == 0.0 { (1, d.y) } else { (0, d.x) };
        let wall = if out > 0.0 { b.1[k] } else { b.0[k] };
        if (c.eye[k] - wall) * out <= 0.0 {
            continue;
        }
        let all = (0..25).map(|n| (n % 5, n / 5)).map(|(i, j)| {
            let at = |a: f64, b: f64, i: i32| a + (b - a) * (f64::from(i) + 0.5) / 5.0;
            let q = Point2::new(at(lo.x, hi.x, i), at(lo.y, hi.y, j));
            [q.x, q.y, p.earth(q)]
        });
        most = most.max(hidden(c, &all.collect::<Vec<_>>(), &trees, &hedges));
    }
    most
}

/// The same of the door to the street, if one looks at its side.
pub fn behind_rows(p: &Project, _: &Geometry, c: &Camera) -> f64 {
    let (trees, rows) = (crate::site::trees(p), crate::borders::blocks(p));
    let mut least: Option<f64> = None;
    for e in &p.elements {
        let bimowl_core::model::ElementData::Door(d) = &e.data else {
            continue;
        };
        let Some((at, side)) = p.leads_out(e) else {
            continue;
        };
        let out = side.dir();
        let before = (c.eye[0] - at.x) * out.x + (c.eye[1] - at.y) * out.y > 0.0;
        let street = p.site.streets.iter().any(|s| s.side == side);
        let (Some(t), Some(l)) = (p.types.door.get(&d.door_type), p.level(&e.level)) else {
            continue;
        };
        if !(before && street) {
            continue;
        }
        let all = (0..12).map(|n| (n % 3, n / 3)).map(|(i, j)| {
            let u = t.width * f64::from(i - 1) / 3.0;
            let z = l.elevation + t.height * (f64::from(j) + 0.5) / 4.0;
            [at.x + out.y * u, at.y + out.x * u, z]
        });
        let much = hidden(c, &all.collect::<Vec<_>>(), &trees, &rows);
        least = Some(least.map_or(much, |l| l.min(much)));
    }
    least.unwrap_or(0.0)
}

/// How many of these points a camera does not see for trees and rows; 0 if most are out of its picture.
fn hidden(c: &Camera, all: &[P3], trees: &[crate::site::Tree], rows: &[(P3, P3)]) -> f64 {
    let seen: Vec<P3> = all.iter().copied().filter(|q| c.sees(*q)).collect();
    if seen.len() * 2 < all.len() {
        return 0.0;
    }
    let behind = |q: &&P3| {
        trees.iter().any(|t| crowned(c, t, **q)) || rows.iter().any(|x| through(c, x, **q))
    };
    seen.iter().filter(behind).count() as f64 / seen.len() as f64
}

/// How much of the building stands behind its neighbours: 0 to 1.
pub(crate) fn behind_neighbours(p: &Project, g: &Geometry, c: &Camera) -> f64 {
    let Some(b) = bounds(p, g) else { return 0.0 };
    let site = crate::site::site(p, g);
    let beside = site.iter().filter(|x| x.name.starts_with("neighbour"));
    let boxes: Vec<(P3, P3)> = beside
        .map(|x| {
            let q = corners(&x.solid);
            let (x0, x1) = ends(&q.iter().map(|q| q.x).collect::<Vec<_>>());
            let (y0, y1) = ends(&q.iter().map(|q| q.y).collect::<Vec<_>>());
            ([x0, y0, x.solid.z0], [x1, y1, x.solid.z1])
        })
        .collect();
    let all = box_corners(&b);
    // the corners of a box and the middles between them
    let all: Vec<P3> = (0..8)
        .flat_map(|i| (i..8).map(move |k| (i, k)))
        .map(|(i, k)| std::array::from_fn(|a| f64::midpoint(all[i][a], all[k][a])))
        .collect();
    let behind = all
        .iter()
        .filter(|q| boxes.iter().any(|x| through(c, x, **q)));
    behind.count() as f64 / all.len() as f64
}

/// The way from the eye to a point goes through a box.
fn through(c: &Camera, (a, b): &(P3, P3), q: P3) -> bool {
    let mut part: (f64, f64) = (0.0, 1.0);
    for k in 0..3 {
        let way = q[k] - c.eye[k];
        let (s, e) = (a[k] - c.eye[k], b[k] - c.eye[k]);
        if way.abs() < 1e-9 {
            if s > 0.0 || e < 0.0 {
                return false;
            }
            continue;
        }
        let (s, e) = (s / way, e / way);
        part = (part.0.max(s.min(e)), part.1.min(s.max(e)));
    }
    part.0 < part.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    fn cameras(shots: &str) -> (Project, Geometry, Vec<Camera>) {
        let src = format!(
            "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nsite latitude 41 longitude 29 zone 3 north 30\n{shots}\n\
             type wall W thickness 200 material concrete\ntype door D size 1000x2100\ntemplate t\n  \
             wall W along * height 9000\n  space living within A/1 .. B/2 as living\n  \
             door D on 1 between A and B at 1500 as entry\n"
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = crate::build(&p);
        let c = p.shots.iter().map(|s| camera(&p, &g, s).unwrap()).collect();
        (p, g, c)
    }

    #[test]
    fn a_point_beside_the_floors_is_outside() {
        let src = "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
                   shot a at A/1+(-4000,-4000) level L look ne\nshot b at B/1+(0,2000) level L look n\n\
                   shot c from s\ntype slab S thickness 200 material concrete\n\
                   template t\n  slab S within A/1 .. C/2\n";
        let l = MemLoader([("t.bimowl".to_string(), src.to_string())].into());
        let p = load("t.bimowl", &l).0.unwrap();
        let g = crate::build(&p);
        let all: Vec<bool> = p.shots.iter().map(|s| outside(&p, &g, s)).collect();
        assert_eq!(all, [true, false, true]);
    }

    #[test]
    fn a_room_is_seen_from_a_corner_or_a_door_with_a_lens_that_suits_it() {
        let (_, _, c) = cameras(
            "shot a in L/space/living look ne\n\
             shot b in L/space/living from entry\nshot c in L/space/living look n lens 50",
        );
        // 5.8 x 4.8 m of floor: from corner to corner 7.8 m
        assert_eq!((c[0].focal, c[0].eye[2]), (31.0, 1200.0), "{:?}", c[0]);
        assert_eq!(c[2].focal, 50.0);
        // just inside the door in the wall on 1, looking at the middle of the room
        let b = &c[1];
        assert!(b.eye[1] > 100.0 && b.eye[1] < 400.0, "{b:?}");
        assert!(b.forward[1] > 0.5 && b.up == [0.0, 0.0, 1.0], "{b:?}");
        assert!((18.0..=32.0).contains(&b.focal));
    }

    #[test]
    fn a_shot_from_outside_fits_the_building_and_keeps_verticals() {
        let (p, g, cs) =
            cameras("shot a from s\nshot b from ne eye 40000\nshot c from w distance 20000");
        for c in &cs[..2] {
            let b = bounds(&p, &g).unwrap();
            assert!(box_corners(&b).iter().all(|q| c.sees(*q)), "{c:?}");
        }
        let c = &cs[0];
        assert!(
            (c.eye[0] - 6000.0).abs() < 1e-6 && c.eye[1] < -5000.0,
            "{c:?}"
        );
        assert_eq!((c.forward, c.up), ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]));
        // the foot and the head of a corner are above each other in the picture
        let (x0, y0, _) = c.project([0.0, 0.0, 0.0]);
        let (x1, y1, _) = c.project([0.0, 0.0, 9000.0]);
        assert!((x0 - x1).abs() < 1e-9 && y0 < y1 && x0 < 0.0);
        // from above it looks down, level across the picture
        let c = &cs[1];
        assert!(c.forward[2] < 0.0 && c.up[2] > 0.0 && c.right()[2].abs() < 1e-9);
        assert!((dot3(c.forward, c.up)).abs() < 1e-9);
        // true south lies 30 degrees west of the plan's south
        let (_, _, noon) = cameras("shot a from s sun 06-21 13:06");
        assert!(
            (noon[0].sun.unwrap().azimuth - 210.0).abs() < 1.0,
            "{noon:?}"
        );
        // 20 m from the outer face of the wall on A
        assert!((cs[2].eye[0] - -20100.0).abs() < 1e-6, "{:?}", cs[2].eye);
    }

    #[test]
    fn a_shot_over_a_pool_stands_behind_it() {
        let water = "site ground 20000\nsite pool south gap 4000 size 8000x4000\n";
        let all = "shot a from s\nshot b from n\nshot c from s distance 6000";
        let (_, _, bare) = cameras(all);
        let (p, g, cs) = cameras(&format!("{water}{all}"));
        let (ends, far) = pools(&p, Look::South.dir(), &bounds(&p, &g).unwrap());
        assert!((far - 8000.0).abs() < 400.0, "{far}");
        assert!(ends.iter().all(|q| cs[0].sees(*q)), "{:?}", cs[0]);
        assert!(cs[0].eye[1] < -far - BANK + 200.0);
        assert_eq!((&cs[1], &cs[2]), (&bare[1], &bare[2]));
    }

    #[test]
    fn a_shot_in_a_room_stands_at_its_far_side() {
        let (p, g, cs) = cameras(
            "shot a in L/space/living look e\nshot b at A/1 level L look n\nshot c at A/1+(-3000,0) level L look w",
        );
        assert_eq!(cs[0].eye, [400.0, 2500.0, 1200.0]);
        assert_eq!(blocked(&g, &p.shots[0], &cs[0]), None);
        let inside = blocked(&g, &p.shots[1], &cs[1]).unwrap();
        assert!(inside.starts_with("inside L/wall/"), "{inside}");
        assert!(sees_building(&p, &g, &cs[0]));
        assert!(!sees_building(&p, &g, &cs[2]));
    }

    /// A wardrobe in the corner: the camera steps beside it, and the far corner stays in the picture.
    #[test]
    fn a_shot_in_a_room_steps_beside_a_wardrobe() {
        let room = |size: u32, more: &str| {
            let src = format!(
                "grid x A..B every {size}\ngrid y 1..2 every {size}\nlevel L at 0 use t\nlevel R at 2800\n\
                 shot a in L/space/bedroom look nw\nshot b in L/space/bedroom look nw eye 600 lens 18\n\
                 type wall W thickness 200 material concrete\n\
                 template t\n  wall W along *\n  space bedroom within A/1 .. B/2 as bedroom\n{more}"
            );
            let l = MemLoader([("t.bimowl".to_string(), src)].into());
            let (p, d) = load("t.bimowl", &l);
            let p = p.unwrap_or_else(|| panic!("{d:?}"));
            let g = crate::build(&p);
            let all: Vec<Camera> = p.shots.iter().map(|s| camera(&p, &g, s).unwrap()).collect();
            (g, all)
        };
        let (_, bare) = room(4000, "");
        let (g, full) = room(4000, "  furnish bedroom: wardrobe on east from south 0\n");
        for (a, b) in bare.iter().zip(&full) {
            assert!(spoilt(&g, a).0 > 0.1, "{:?}", spoilt(&g, a).0);
            assert!(spoilt(&g, b).0 <= SPOILT, "{b:?}");
            assert!(
                crate::dist(
                    Point2::new(a.eye[0], a.eye[1]),
                    Point2::new(b.eye[0], b.eye[1])
                ) < 2000.0
            );
            assert_eq!(a.eye[2], b.eye[2]);
            assert!(b.sees([200.0, 3800.0, b.eye[2]]));
        }
        // in a wide room it looks a little down, or the ceiling takes more than a third
        let (g, wide) = room(14000, "");
        let item = g.items.iter().find(|i| i.kind == Kind::Space).unwrap();
        assert!(bare[0].shift == 0.0 && wide[1].shift < 0.0, "{wide:?}");
        assert!(wide.iter().all(|c| lid(item, c) <= LID));
    }

    /// In a corner under a slope nobody sits: the camera comes forward to where it is high enough.
    #[test]
    fn a_shot_under_a_slope_stands_in_the_room() {
        let src = include_str!("../../../tests/fixtures/dormers/main.bimowl");
        let src = format!("{src}\nshot a in L01/space/attic.bath look s\n");
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = crate::build(&p);
        let c = camera(&p, &g, &p.shots[0]).unwrap();
        // 1200 + 250 over the floor is 562 from the axis of the wall under the eaves
        assert!(c.eye[1] < 9000.0 - 562.0 && c.eye[1] > 8200.0, "{c:?}");
        assert_eq!(blocked(&g, &p.shots[0], &c), None);
    }
}
