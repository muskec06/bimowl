// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Gutters along the low side of a roof and downpipes from them to what is below: the ground, or
//! the roof the water falls on.

use crate::poly::covers;
use crate::{Item, Mm, Point2, Prism, Profile, Roof};
use bimowl_core::math::Exact;
use bimowl_core::model::{Drain, DrainPart, DrainType, Element, ElementData, Look, Project};

/// How thick the sheet of a gutter is drawn.
const SHEET: Mm = 5.0;
/// The rim of a gutter is so far below the edge of the roof.
const LIP: Mm = 10.0;
/// The head over a downpipe at a flat roof reaches so far below the roof.
const HEAD: Mm = 150.0;
/// An overflow sticks out so far.
const SPOUT: Mm = 100.0;

fn along(a: Point2, d: Point2, k: Mm) -> Point2 {
    Point2::new(a.x + d.x * k, a.y + d.y * k)
}

fn less(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

fn near(a: Point2, b: Point2) -> bool {
    let d = less(a, b);
    d.x.hypotenuse(d.y) < 1.0
}

/// The body of a part; `items` has the slabs already, `roof` is one that falls, `z` the top of a
/// flat one.
pub(crate) fn solids(
    p: &Project,
    items: &[Item],
    e: &Element,
    x: &Drain,
    (roof, z): (Option<&Roof>, Mm),
) -> Vec<Prism> {
    let Some(t) = p.types.drain.get(&x.drain_type) else {
        return Vec::new();
    };
    let [Some(a), Some(b)] = [0, 1].map(|i| p.grid.resolve(&x.ends[i])) else {
        return Vec::new();
    };
    let r = t.diameter / 2.0;
    let round = |center: Point2, radius: Mm, z0: Mm, z1: Mm| Prism {
        profile: Profile::Circle { center, radius },
        z0,
        z1,
    };
    let Some(roof) = roof else {
        let Some(side) = x.side else {
            return down(p, items, x, t, [a, b], z);
        };
        let out = side.dir();
        // the head a pipe hangs on: as deep as the pipe stands off the wall
        let half = r + 30.0;
        let (sole, top) = (z, z + t.diameter);
        return match x.part {
            DrainPart::Pipe => vec![round(a, r, foot(p, items, a, z - 500.0), sole - HEAD)],
            DrainPart::Overflow => {
                let (from, to) = (along(a, out, -20.0), along(b, out, SPOUT));
                vec![bar(from, to, 150.0, z + 50.0, z + 150.0)]
            }
            _ => {
                let (from, to) = (along(b, out, -half), along(b, out, half));
                vec![
                    bar(along(a, out, -20.0), from, r, sole, top),
                    bar(from, to, half, sole - HEAD, top),
                ]
            }
        };
    };
    let Some(side) = x.side else {
        return Vec::new();
    };
    let edge = match x.part {
        DrainPart::Gutter => a,
        _ => b,
    };
    let Some(face) = roof.face(edge) else {
        return Vec::new();
    };
    let rim = face.top(edge) - LIP;
    let (wide, deep) = t.gutter;
    if x.part == DrainPart::Gutter {
        return gutter(p, e, (x, side), [a, b], rim, t);
    }
    let spout = along(b, side.dir(), wide / 2.0);
    let sole = rim - deep;
    let foot = foot(p, items, a, sole);
    if near(spout, a) {
        return vec![round(a, r, foot, sole)];
    }
    // under the eaves to the wall
    let top = sole.min(face.bottom(edge));
    let low = top - t.diameter;
    let mut all = vec![round(a, r, foot, low), neck(spout, a, r, low, top)];
    if sole - top > 1.0 {
        all.push(round(spout, r, top, sole));
    }
    all
}

/// A level box from `a` to `b`, `half` to both sides.
fn bar(a: Point2, b: Point2, half: Mm, z0: Mm, z1: Mm) -> Prism {
    let d = less(b, a);
    let l = d.x.hypotenuse(d.y).max(1e-9);
    let left = Point2::new(-d.y / l * half, d.x / l * half);
    Prism {
        profile: Profile::poly(vec![
            along(a, left, -1.0),
            along(b, left, -1.0),
            along(b, left, 1.0),
            along(a, left, 1.0),
        ]),
        z0,
        z1,
    }
}

/// The same between two upright pipes, as far as their outer sides.
fn neck(a: Point2, b: Point2, r: Mm, z0: Mm, z1: Mm) -> Prism {
    let d = less(b, a);
    let l = d.x.hypotenuse(d.y).max(1e-9);
    let d = Point2::new(d.x / l * r, d.y / l * r);
    bar(along(a, d, -1.0), along(b, d, 1.0), r, z0, z1)
}

/// An outlet through a flat roof at `z`, or the pipe from it into a shaft and down to its foot.
fn down(
    p: &Project,
    items: &[Item],
    x: &Drain,
    t: &DrainType,
    [a, b]: [Point2; 2],
    z: Mm,
) -> Vec<Prism> {
    let r = t.diameter / 2.0;
    let round = |center: Point2, radius: Mm, z0: Mm, z1: Mm| Prism {
        profile: Profile::Circle { center, radius },
        z0,
        z1,
    };
    if x.part == DrainPart::Outlet {
        return vec![round(a, r + 40.0, z, z + 40.0)];
    }
    let slab = p.elements.iter().zip(items).find(|(e, it)| {
        let on = |s: &Prism| (s.z1 - z).abs() < 1.0;
        e.name == x.roof && matches!(e.data, ElementData::Slab(_)) && it.solids.iter().any(on)
    });
    let under = slab
        .and_then(|(_, it)| it.solids.first())
        .map_or(z, |s| s.z0);
    let (low, top) = (under - 50.0 - t.diameter, under - 50.0);
    let shaft = p.shafts.iter().find(|s| covers(&s.outline(p), &[a]));
    let foot = shaft.and_then(|s| p.level(s.levels.first()?));
    let foot = foot.map_or(p.earth_at(a), |l| l.elevation);
    vec![
        round(a, r, foot.min(low), low),
        neck(b, a, r, low, top),
        round(b, r, top, z),
    ]
}

fn gutter(
    p: &Project,
    e: &Element,
    (x, side): (&Drain, Look),
    [a, b]: [Point2; 2],
    rim: Mm,
    t: &DrainType,
) -> Vec<Prism> {
    let (wide, deep) = t.gutter;
    let d = less(b, a);
    let l = d.x.hypotenuse(d.y).max(1e-9);
    let (d, out) = (Point2::new(d.x / l, d.y / l), side.dir());
    // round the corner of a hipped roof: one of the two goes on to the outer edge of the other
    let on = |q: Point2| {
        side.dir().y != 0.0
            && p.elements_on(&e.level).any(|o| match &o.data {
                ElementData::Drain(o) => {
                    let end = |k: usize| p.grid.resolve(&o.ends[k]).is_some_and(|c| near(c, q));
                    let beside = o.side.is_some_and(|s| s.dir().y == 0.0) && o.roof == x.roof;
                    beside && o.part == DrainPart::Gutter && (end(0) || end(1))
                }
                _ => false,
            })
    };
    let a = if on(a) { along(a, d, -wide) } else { a };
    let b = if on(b) { along(b, d, wide) } else { b };
    let plate = |v0: Mm, v1: Mm, z0: Mm, z1: Mm| Prism {
        profile: Profile::poly(vec![
            along(a, out, v0),
            along(b, out, v0),
            along(b, out, v1),
            along(a, out, v1),
        ]),
        z0,
        z1,
    };
    let sole = rim - deep;
    vec![
        plate(0.0, wide, sole, sole + SHEET),
        plate(0.0, SHEET, sole + SHEET, rim),
        plate(wide - SHEET, wide, sole + SHEET, rim),
    ]
}

/// Where a pipe at `q` from `z` down ends: on the highest floor or roof below, else on the ground.
fn foot(p: &Project, items: &[Item], q: Point2, z: Mm) -> Mm {
    let tops = p.elements.iter().zip(items).filter_map(|(e, it)| {
        let ElementData::Slab(s) = &e.data else {
            return None;
        };
        if let Some(x) = &it.pitched {
            let mut on = x.faces.iter().filter(|f| covers(&f.ring, &[q]));
            return on.next().map(|f| f.top(q));
        }
        let on = |s: &Prism| match &s.profile {
            Profile::Polygon { outer, .. } => covers(outer, &[q]),
            Profile::Circle { center, radius } => {
                let d = less(q, *center);
                d.x.hypotenuse(d.y) < *radius
            }
        };
        let mut on = it.solids.iter().filter(|x| !s.balcony && on(x));
        on.next().map(|s| s.z1)
    });
    let under = tops.filter(|t| *t < z).fold(Mm::MIN, Mm::max);
    under.max(p.earth_at(q).min(z))
}
