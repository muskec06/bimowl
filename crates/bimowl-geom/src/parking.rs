// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Rows of parking bays (D-082): as many bays as fit on the floor beside a line, between the
//! columns, walls, ramps, stairs, voids and other rows that stand there.

use crate::poly::inside;
use crate::{Geometry, Item, Mm, Point2, Prism, Profile, dist};
use bimowl_core::model::{Kind, Parking, Project};

/// Height of a bay: what stands lower or hangs higher is not in the way.
const TALL: Mm = 2000.0;
const TOL: Mm = 1.0;

/// The line of a row: `u` along it, `v` towards the aisle.
struct Line {
    o: Point2,
    u: Point2,
    v: Point2,
    length: Mm,
}

impl Line {
    fn of(p: &Project, x: &Parking) -> Option<Line> {
        let (a, b) = p.wall_endpoints(&x.path)?;
        let (length, look) = (dist(a, b), x.aisle.dir());
        if length < TOL {
            return None;
        }
        let u = Point2::new((b.x - a.x) / length, (b.y - a.y) / length);
        let n = Point2::new(-u.y, u.x);
        let k = if n.x * look.x + n.y * look.y < 0.0 {
            -1.0
        } else {
            1.0
        };
        let v = Point2::new(n.x * k, n.y * k);
        Some(Line { o: a, u, v, length })
    }

    fn to(&self, q: Point2) -> (Mm, Mm) {
        let d = Point2::new(q.x - self.o.x, q.y - self.o.y);
        (
            d.x * self.u.x + d.y * self.u.y,
            d.x * self.v.x + d.y * self.v.y,
        )
    }

    fn at(&self, u: Mm, v: Mm) -> Point2 {
        Point2::new(
            self.o.x + self.u.x * u + self.v.x * v,
            self.o.y + self.u.y * u + self.v.y * v,
        )
    }
}

/// Corners as (along, across) of the line.
type Ring = Vec<(Mm, Mm)>;

fn ring(l: &Line, p: &Profile) -> Ring {
    match p {
        Profile::Polygon { outer, .. } => outer.iter().map(|q| l.to(*q)).collect(),
        Profile::Circle { center, radius } => (0..24)
            .map(|k| {
                let t = f64::from(k) * std::f64::consts::TAU / 24.0;
                l.to(Point2::new(
                    center.x + radius * t.cos(),
                    center.y + radius * t.sin(),
                ))
            })
            .collect(),
    }
}

/// The part of `r` where `side` is positive (Sutherland and Hodgman).
fn half(r: &Ring, side: impl Fn((Mm, Mm)) -> Mm) -> Ring {
    let mut out = Vec::new();
    for i in 0..r.len() {
        let (a, b) = (r[i], r[(i + 1) % r.len()]);
        let (da, db) = (side(a), side(b));
        if da > 0.0 {
            out.push(a);
        }
        if (da > 0.0) != (db > 0.0) {
            let t = da / (da - db);
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    out
}

fn strip(r: &Ring, v0: Mm, v1: Mm) -> Ring {
    half(&half(r, |q| q.1 - v0 - TOL), |q| v1 - TOL - q.1)
}

fn range(it: impl Iterator<Item = Mm>) -> Option<(Mm, Mm)> {
    let (a, b) = it.fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(x), b.max(x)));
    (a <= b).then_some((a, b))
}

/// What stands on the floor at `z` of the level of item `me`, before item `end`.
fn standing(items: &[Item], me: usize, end: usize, z: Mm, l: &Line) -> Vec<(usize, Ring)> {
    let level = items[me].id.level();
    let mut out = Vec::new();
    for (j, it) in items.iter().enumerate() {
        let known = match it.kind {
            Kind::Wall | Kind::Column | Kind::Stair | Kind::Ramp | Kind::Opening => true,
            Kind::Parking => j < end,
            _ => false,
        };
        if !known || j == me || it.id.level() != level {
            continue;
        }
        let hole = it.kind == Kind::Opening;
        let here = |s: &&Prism| match hole {
            true => s.z0 < z && s.z1 > z - TOL,
            false => s.z0 < z + TALL && s.z1 > z + 10.0,
        };
        let solids = it.solids.iter().filter(here);
        out.extend(solids.map(|s| (j, ring(l, &s.profile))));
    }
    out
}

/// The bays of row `me`, from the start of its line to the end.
pub(crate) fn bays(p: &Project, items: &[Item], me: usize, x: &Parking, z: Mm) -> Vec<Prism> {
    let Some(l) = Line::of(p, x) else {
        return Vec::new();
    };
    let (width, depth) = x.bay;
    let near = standing(items, me, me, z, &l);
    // a line along a wall means its face
    let mut back = 0.0;
    for (j, r) in &near {
        if items[*j].kind == Kind::Wall
            && let Some((u, v)) = range(r.iter().map(|q| q.0)).zip(range(r.iter().map(|q| q.1)))
            && u.1 - u.0 > v.1 - v.0
            && v.1 - v.0 < 1000.0
            && u.1 > TOL
            && u.0 < l.length - TOL
            && v.0 <= TOL
            && v.1 > back
        {
            back = v.1;
        }
    }
    let mut taken: Vec<(Mm, Mm)> = near
        .iter()
        .filter_map(|(_, r)| range(strip(r, back, back + depth).iter().map(|q| q.0)))
        .collect();
    taken.push((l.length, l.length));
    taken.sort_by(|a, b| a.0.total_cmp(&b.0));
    let floors: Vec<&[Point2]> = items
        .iter()
        .filter(|it| it.kind == Kind::Slab && it.id.level() == items[me].id.level())
        .flat_map(|it| &it.solids)
        .filter_map(|s| match &s.profile {
            Profile::Polygon { outer, .. } => Some(outer.as_slice()),
            Profile::Circle { .. } => None,
        })
        .collect();
    let mut out = Vec::new();
    let mut free = 0.0;
    for (from, to) in taken {
        let gap = from.min(l.length) - free;
        let n = ((gap + TOL) / width).floor().max(0.0);
        // what is left over goes to both sides, for the doors
        let first = free + (gap - n * width) / 2.0;
        for k in 0..n as usize {
            let u = first + k as Mm * width;
            let on_floor = [(u, 0.0), (u + width, 0.0), (u, depth), (u + width, depth)]
                .into_iter()
                .all(|(a, v)| {
                    let a = a + if a > u { -10.0 } else { 10.0 };
                    let v = back + v + if v > 0.0 { -10.0 } else { 10.0 };
                    let q = l.at(a, v);
                    floors.is_empty() || floors.iter().any(|f| inside(q, f))
                });
            if on_floor {
                out.push(Prism {
                    profile: Profile::poly(vec![
                        l.at(u, back),
                        l.at(u + width, back),
                        l.at(u + width, back + depth),
                        l.at(u, back + depth),
                    ]),
                    z0: z,
                    z1: z + TALL,
                });
            }
        }
        free = f64::max(free, to);
    }
    out
}

/// The narrowest place of the aisle along the bays of row `me`, if something stands
/// closer than the row asks for, and what it is.
pub fn aisle(p: &Project, g: &Geometry, me: usize, x: &Parking) -> Option<(Mm, usize)> {
    let l = Line::of(p, x)?;
    let z = g.items[me].solids.first()?.z0;
    let near = standing(&g.items, me, g.items.len(), z, &l);
    // cars drive along the whole row, not only up to each bay
    let bays: Ring = g.items[me]
        .solids
        .iter()
        .flat_map(|s| ring(&l, &s.profile))
        .collect();
    let u = range(bays.iter().map(|q| q.0))?;
    let v = range(bays.iter().map(|q| q.1))?;
    let mut worst: Option<(Mm, usize)> = None;
    for (j, r) in &near {
        let r = strip(r, v.1, v.1 + x.aisle_width);
        let r = half(&half(&r, |q| q.0 - u.0 - TOL), |q| u.1 - TOL - q.0);
        if let Some((free, _)) = range(r.iter().map(|q| q.1 - v.1))
            && free < x.aisle_width - 2.0 * TOL
            && worst.is_none_or(|w| free < w.0)
        {
            worst = Some((free, *j));
        }
    }
    worst.map(|(free, j)| (if free < 2.0 * TOL { 0.0 } else { free }, j))
}
