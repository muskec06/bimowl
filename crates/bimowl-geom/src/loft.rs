// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Rooms under a slope: from their floor up to the underside of a pitched roof over them, and into
//! the dormers of that.

use crate::poly::{both, left_of, without};
use crate::roof::{Face, Foot};
use crate::{Item, Profile, signed_area};
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};

/// What a roof may leave uncovered of a room, by its area: more, and the room is not under it.
const BARE: f64 = 0.01;
/// Smaller pieces (mm2) are left out.
const CRUMB: f64 = 1.0;

/// The body of every room under a slope, in convex pieces from its floor to a plane each.
pub(crate) fn lofts(p: &Project, items: &[Item]) -> Vec<(usize, Vec<Face>)> {
    let sloped = |i: &usize| {
        matches!(p.elements[*i].data, ElementData::Slab(_))
            && items[*i].pitched.as_ref().is_some_and(|r| !r.curved)
    };
    let roofs: Vec<usize> = (0..items.len()).filter(sloped).collect();
    if roofs.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let Some(Profile::Polygon { outer, .. }) = items[i].solids.first().map(|s| &s.profile)
        else {
            continue;
        };
        let (z0, z1) = (items[i].solids[0].z0, items[i].solids[0].z1);
        // a roof on the level of the room, or one on the next with no floor under it
        let at = |k: usize| p.level(&p.elements[k].level).map(|l| l.elevation);
        let on = |k: usize, z: Mm| at(k).is_some_and(|x| (x - z).abs() < 1.0);
        let mid = middle(outer);
        let shut = (0..items.len()).any(|k| {
            let flat = items[k].kind == Kind::Slab && items[k].pitched.is_none();
            let over = |x: &crate::Prism| match &x.profile {
                Profile::Polygon { outer, .. } => crate::poly::inside(mid, outer),
                Profile::Circle { .. } => false,
            };
            flat && on(k, z1) && items[k].solids.iter().any(over)
        });
        if s.massing || outer.len() < 3 {
            continue;
        }
        let over: Vec<usize> = (roofs.iter().copied())
            .filter(|k| on(*k, z0) || !shut && on(*k, z1))
            .collect();
        let whole = signed_area(outer).abs();
        let cells = convex(outer);
        // as far as their outlines, or with the eaves if a room goes past those
        for eaves in [false, true] {
            let body = under(p, items, &over, &cells, eaves);
            let sum: f64 = body.iter().map(|f| signed_area(&f.ring).abs()).sum();
            if (sum - whole).abs() > BARE * whole {
                continue;
            }
            let body: Vec<Face> = (body.into_iter())
                .map(|f| Face {
                    ring: higher(&f, z0),
                    foot: Foot::Level(z0),
                    ..f
                })
                .filter(|f| f.ring.len() > 2)
                .collect();
            if !body.is_empty() {
                out.push((i, body));
            }
            break;
        }
    }
    out
}

/// The cells of a room under the faces of some roofs, with the underside of these as their top.
fn under(
    p: &Project,
    items: &[Item],
    roofs: &[usize],
    cells: &[Vec<Point2>],
    eaves: bool,
) -> Vec<Face> {
    let lid = |k: usize| match &p.elements[k].data {
        ElementData::Slab(s) => s.dormer.as_ref().map(|d| (d, &s.boundary)),
        _ => None,
    };
    let mut out: Vec<Face> = Vec::new();
    for &k in roofs {
        let Some(r) = &items[k].pitched else { continue };
        let own = lid(k).is_some();
        // the holes its dormers fill
        let holes: Vec<Vec<Point2>> = (roofs.iter())
            .filter(|o| p.elements[**o].level == p.elements[k].level)
            .filter_map(|o| lid(*o).filter(|(d, _)| d.roof == p.elements[k].name))
            .map(|(_, b)| crate::ccw(b.iter().filter_map(|a| p.grid.resolve(a)).collect()))
            .collect();
        for f in if eaves && !own { r.whole() } else { &r.inner } {
            for c in cells {
                let mut left = vec![both(c, &f.ring)];
                left.retain(|x| x.len() > 2 && signed_area(x).abs() > CRUMB);
                for h in &holes {
                    left = left.iter().flat_map(|x| without(x, h)).collect();
                    // `without` gives a piece back whole that lies in the hole
                    left.retain(|x| signed_area(&both(x, h)).abs() <= CRUMB * 10.0);
                }
                out.extend(left.into_iter().map(|ring| Face {
                    ring,
                    z: f.bottom(f.at),
                    ..f.clone()
                }));
            }
        }
    }
    out
}

/// The part of a face whose top is at `z` or over it.
pub fn higher(f: &Face, z: Mm) -> Vec<Point2> {
    let steep = f.climb.x * f.climb.x + f.climb.y * f.climb.y;
    if steep < 1e-12 {
        return if f.z >= z { f.ring.clone() } else { Vec::new() };
    }
    // the line on which it is at `z`; higher places are to its left
    let far = (z - f.z) / steep;
    let a = Point2::new(f.at.x + f.climb.x * far, f.at.y + f.climb.y * far);
    let b = Point2::new(a.x + f.climb.y * 1e3, a.y - f.climb.x * 1e3);
    let ring = left_of(&f.ring, a, b);
    match ring.len() > 2 && signed_area(&ring).abs() > CRUMB {
        true => ring,
        false => Vec::new(),
    }
}

/// m3 of a face over its foot.
pub(crate) fn volume(f: &Face, z0: Mm) -> f64 {
    // under a plane: by the height over the centre
    signed_area(&f.ring).abs() * (f.top(f.centre()) - z0)
}

fn middle(v: &[Point2]) -> Point2 {
    let n = v.len() as f64;
    let sum = |of: fn(&Point2) -> Mm| v.iter().map(of).sum::<Mm>() / n;
    let mid = Point2::new(sum(|q| q.x), sum(|q| q.y));
    match crate::poly::inside(mid, v) {
        true => mid,
        // of one with a corner that turns in, some place in it
        false => convex(v).first().map_or(mid, |c| middle(c)),
    }
}

/// A ring in convex pieces, counter-clockwise: itself, or ears cut from it one by one.
pub(crate) fn convex(ring: &[Point2]) -> Vec<Vec<Point2>> {
    let mut v = crate::ccw(ring.to_vec());
    let turn =
        |a: Point2, b: Point2, c: Point2| (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x);
    let straight = |v: &[Point2]| {
        let n = v.len();
        (0..n).all(|i| turn(v[i], v[(i + 1) % n], v[(i + 2) % n]) > -1.0)
    };
    let mut out: Vec<Vec<Point2>> = Vec::new();
    while v.len() > 3 && !straight(&v) {
        let n = v.len();
        let ear = (0..n).find(|&i| {
            let (a, b, c) = (v[(i + n - 1) % n], v[i], v[(i + 1) % n]);
            let clear = |q: &Point2| {
                [a, b, c].contains(q)
                    || turn(a, b, *q) < 0.0
                    || turn(b, c, *q) < 0.0
                    || turn(c, a, *q) < 0.0
            };
            turn(a, b, c) > 0.0 && v.iter().all(clear)
        });
        let Some(i) = ear else { break };
        out.push(vec![v[(i + n - 1) % n], v[i], v[(i + 1) % n]]);
        v.remove(i);
    }
    out.push(v);
    out
}
