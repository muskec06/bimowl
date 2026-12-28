// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Gutters along the low side of a roof and downpipes from them to what is below: the ground, or
//! the roof the water falls on.

use crate::poly::covers;
use crate::{Item, Mm, Point2, Prism, Profile, Roof};
use bimowl_core::math::Exact;
use bimowl_core::model::{Drain, DrainPart, DrainType, Element, ElementData, Project};

/// How thick the sheet of a gutter is drawn.
const SHEET: Mm = 5.0;
/// The rim of a gutter is so far below the edge of the roof.
const LIP: Mm = 10.0;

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

/// The body of a part; `items` has the slabs already.
pub(crate) fn solids(
    p: &Project,
    items: &[Item],
    e: &Element,
    x: &Drain,
    roof: &Roof,
) -> Vec<Prism> {
    let Some(t) = p.types.drain.get(&x.drain_type) else {
        return Vec::new();
    };
    let [Some(a), Some(b)] = [0, 1].map(|i| p.grid.resolve(&x.ends[i])) else {
        return Vec::new();
    };
    let edge = match x.part {
        DrainPart::Gutter => a,
        DrainPart::Pipe => b,
    };
    let Some(face) = roof.face(edge) else {
        return Vec::new();
    };
    let rim = face.top(edge) - LIP;
    let (wide, deep) = t.gutter;
    let out = x.side.dir();
    match x.part {
        DrainPart::Gutter => gutter(p, e, x, [a, b], rim, t),
        DrainPart::Pipe => {
            let r = t.diameter / 2.0;
            let round = |c: Point2, z0: Mm, z1: Mm| Prism {
                profile: Profile::Circle {
                    center: c,
                    radius: r,
                },
                z0,
                z1,
            };
            let spout = along(b, out, wide / 2.0);
            let sole = rim - deep;
            let foot = foot(p, items, a, sole);
            if near(spout, a) {
                return vec![round(a, foot, sole)];
            }
            // under the eaves to the wall
            let top = sole.min(face.bottom(edge));
            let low = top - t.diameter;
            let way = less(a, spout);
            let l = way.x.hypotenuse(way.y);
            let way = Point2::new(way.x / l, way.y / l);
            let left = Point2::new(-way.y * r, way.x * r);
            let (from, to) = (along(spout, way, -r), along(a, way, r));
            let neck = Prism {
                profile: Profile::poly(vec![
                    along(from, left, -1.0),
                    along(to, left, -1.0),
                    along(to, left, 1.0),
                    along(from, left, 1.0),
                ]),
                z0: low,
                z1: top,
            };
            let mut all = vec![round(a, foot, low), neck];
            if sole - top > 1.0 {
                all.push(round(spout, top, sole));
            }
            all
        }
    }
}

fn gutter(
    p: &Project,
    e: &Element,
    x: &Drain,
    [a, b]: [Point2; 2],
    rim: Mm,
    t: &DrainType,
) -> Vec<Prism> {
    let (wide, deep) = t.gutter;
    let d = less(b, a);
    let l = d.x.hypotenuse(d.y).max(1e-9);
    let (d, out) = (Point2::new(d.x / l, d.y / l), x.side.dir());
    // round the corner of a hipped roof: one of the two goes on to the outer edge of the other
    let on = |q: Point2| {
        x.side.dir().y != 0.0
            && p.elements_on(&e.level).any(|o| match &o.data {
                ElementData::Drain(o) => {
                    let end = |k: usize| p.grid.resolve(&o.ends[k]).is_some_and(|c| near(c, q));
                    let beside = o.side.dir().y == 0.0 && o.roof == x.roof;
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
