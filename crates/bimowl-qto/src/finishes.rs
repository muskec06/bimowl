// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What rooms wear: floor and ceiling have the area of the room without openings in the slab; walls are counted where a
//! solid wall stands at its edge, from the floor to the ceiling, less doors, windows and openings;
//! skirting is as long as these walls at the floor. Under a slope the ceiling is as large as that, and the walls
//! go up to it, with the fronts and cheeks of dormers.

use crate::{Face, M2, Measure, Row};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Mm, Point2, Project};
use bimowl_geom::layers::Slabs;
use bimowl_geom::{Geometry, Item, Profile};
use std::collections::BTreeMap;

/// How far beside the face of a wall the edge of a room may lie and still be at that wall.
const BESIDE: Mm = 100.0;
const AT: (Mm, Mm) = (-BESIDE, BESIDE);

/// The walls of each level with their thickness.
fn walls<'a>(p: &'a Project, g: &'a Geometry) -> BTreeMap<&'a str, Vec<(&'a Item, Mm)>> {
    let mut all: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        match &e.data {
            ElementData::Wall(w) if it.parts.is_empty() => {
                let th = p.types.wall.get(&w.wall_type).map_or(0.0, |t| t.thickness);
                all.entry(&e.level).or_default().push((it, th));
            }
            _ => {}
        }
    }
    all
}

fn ring_of(x: &Profile) -> &[Point2] {
    match x {
        Profile::Polygon { outer, .. } => outer,
        Profile::Circle { .. } => &[],
    }
}

fn outline(it: &Item) -> &[Point2] {
    it.solids.first().map_or(&[], |s| ring_of(&s.profile))
}

/// Where along the edge `a`-`b` a body in plan is, looking at the strip `from..to` to the left of
/// the edge.
fn along(a: Point2, b: Point2, ring: &[Point2], (from, to): (Mm, Mm)) -> Option<(Mm, Mm)> {
    let len = (b.x - a.x).hypotenuse(b.y - a.y);
    if len < 1.0 || ring.is_empty() {
        return None;
    }
    let u = Point2::new((b.x - a.x) / len, (b.y - a.y) / len);
    // the body cut to the strip beside the edge
    let mut at: Vec<(Mm, Mm)> = ring
        .iter()
        .map(|q| {
            let d = Point2::new(q.x - a.x, q.y - a.y);
            (d.x * u.x + d.y * u.y, d.y * u.x - d.x * u.y)
        })
        .collect();
    for (side, limit) in [(1.0, to), (-1.0, -from)] {
        let far = |q: (Mm, Mm)| limit - side * q.1;
        let mut cut = Vec::new();
        for (i, &q) in at.iter().enumerate() {
            let r = at[(i + 1) % at.len()];
            if far(q) >= 0.0 {
                cut.push(q);
            }
            if far(q) * far(r) < 0.0 {
                let k = far(q) / (far(q) - far(r));
                cut.push((q.0 + (r.0 - q.0) * k, q.1 + (r.1 - q.1) * k));
            }
        }
        at = cut;
    }
    let lo = at.iter().map(|q| q.0).fold(Mm::MAX, Mm::min).max(0.0);
    let hi = at.iter().map(|q| q.0).fold(Mm::MIN, Mm::max).min(len);
    (hi > lo).then_some((lo, hi))
}

/// What of `lo..hi` on an edge the walls that meet it there stand in front of, seen from the room.
fn hidden(edge: (Point2, Point2), run: (Mm, Mm), strip: (Mm, Mm), around: &[(&Item, Mm)]) -> Mm {
    let solids = around.iter().flat_map(|x| &x.0.solids);
    let mut all: Vec<(Mm, Mm)> = solids
        .filter_map(|s| along(edge.0, edge.1, ring_of(&s.profile), strip))
        .collect();
    all.sort_by(|x, y| x.0.total_cmp(&y.0));
    let (mut done, mut sum) = (run.0, 0.0);
    for (lo, hi) in all {
        sum += (hi.min(run.1) - lo.max(done)).max(0.0);
        done = f64::max(done, hi);
    }
    sum
}

/// Area of the walls around a room, in mm2.
fn sides(room: &Item, around: &[(&Item, Mm)], height: Mm) -> f64 {
    let z = room.solids.first().map_or(0.0, |s| s.z0);
    let ring = outline(room);
    let turn: Mm = (0..ring.len())
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    let mut sum = 0.0;
    for (k, &a) in ring.iter().enumerate() {
        let b = ring[(k + 1) % ring.len()];
        let edge = (b.x - a.x).hypotenuse(b.y - a.y);
        let mut runs: Vec<(Mm, Mm, Mm, Mm)> = Vec::new();
        for (it, th) in around {
            // one that only ends at the edge or crosses it is not a wall of this side
            let least = (th + 2.0 * BESIDE).min(edge - 1.0);
            for s in &it.solids {
                let Some((lo, hi)) = along(a, b, ring_of(&s.profile), AT) else {
                    continue;
                };
                if hi - lo <= least {
                    continue;
                }
                let top = (s.z1 - z).min(height).max(0.0);
                runs.push((lo, hi, top, *th));
                for v in &it.voids {
                    if let Some((u0, u1)) = along(a, b, ring_of(&v.profile), AT) {
                        let (z0, z1) = ((v.z0 - z).max(0.0), (v.z1 - z).min(top));
                        let wide = u1.min(hi) - u0.max(lo);
                        sum -= wide.max(0.0) * (z1 - z0).max(0.0);
                    }
                }
            }
        }
        // two walls over one another count once
        runs.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut done = 0.0;
        for (lo, hi, top, th) in runs {
            let lo = f64::max(lo, done);
            if hi > lo {
                // just in front of the face, on the side of the room
                let (near, far) = (th / 2.0 + 1.0, th / 2.0 + BESIDE);
                let strip = if turn > 0.0 {
                    (near, far)
                } else {
                    (-far, -near)
                };
                sum += (hi - lo - hidden((a, b), (lo, hi), strip, around)) * top;
            }
            done = f64::max(done, hi);
        }
    }
    sum.max(0.0)
}

/// How long a line of a border is.
fn long(e: &bimowl_geom::layers::Edge, line: &[Point2]) -> Mm {
    let all = e.pieces(line).into_iter();
    all.map(|(a, b)| (b.x - a.x).hypotenuse(b.y - a.y)).sum()
}

pub(crate) fn rows(p: &Project, g: &Geometry, rows: &[Row], out: &mut Vec<(Face, Row)>) {
    if !p.finished() {
        return;
    }
    let (on, slabs) = (walls(p, g), Slabs::new(p, &g.items));
    for (i, ((e, it), row)) in p.elements.iter().zip(&g.items).zip(rows).enumerate() {
        let ElementData::Space(_) = &e.data else {
            continue;
        };
        let Some(f) = p.worn(e) else {
            continue;
        };
        let area = row.get(Measure::Area).unwrap_or(0.0);
        let around = on.get(e.level.as_str()).map_or(&[][..], |x| x);
        let high = (slabs.headroom(&e.level, it) - f.drop).max(0.0);
        let hole = |h: &Vec<Point2>| {
            let profile = Profile::Polygon {
                outer: h.clone(),
                holes: Vec::new(),
            };
            profile.area() * M2
        };
        // stairwells are neither floor nor ceiling
        let open: f64 = slabs.holes(&e.level, outline(it)).iter().map(hole).sum();
        // with the upright edge of a border
        let ceiling = it.parts.first().filter(|x| !x.solids.is_empty());
        let ceiling = ceiling.map(|x| {
            let flat: f64 = x.solids.iter().map(|s| s.profile.area()).sum();
            let edge = bimowl_geom::layers::border(x).map_or(0.0, |e| match &e.trough {
                // the back of the trough and the lip before it
                Some((back, lip)) => long(&e, back) * e.high + long(&e, &e.line) * lip,
                None => long(&e, &e.line) * e.high,
            });
            (flat + edge) * M2
        });
        let strip = it.parts.first().and_then(bimowl_geom::layers::border);
        if let Some((e, (back, _))) = strip.as_ref().and_then(|e| Some((e, e.trough.as_ref()?))) {
            let row = Row {
                material: "light-strip".into(),
                q: vec![(Measure::Length, long(e, back) / 1000.0)],
                ..row.clone()
            };
            out.push((Face::Ceiling, row));
        }
        // under a slope: along that, and the walls up to it
        let inside = g.lining(p, i);
        let ceiling = inside.as_ref().map_or(ceiling, |l| Some(l.over() * M2));
        let floor = it.solids.first().map_or(0.0, |s| s.z0);
        let foot = |l: &bimowl_geom::lining::Lining| {
            let all = l.foot(floor, 1.0);
            all.iter().map(|s| s.length()).sum::<Mm>() / 1000.0
        };
        let each = [
            (Face::Floor, &f.floor, Measure::Area, area - open),
            (
                Face::Walls,
                &f.walls,
                Measure::Area,
                match &inside {
                    Some(l) => l.around() * M2,
                    None => sides(it, around, high) * M2,
                },
            ),
            (
                Face::Ceiling,
                &f.ceiling,
                Measure::Area,
                ceiling.unwrap_or(area),
            ),
            (Face::Skirting, &f.skirting, Measure::Length, {
                // a strip of the walls a millimetre high, in metres
                let flat = || sides(it, around, 1.0) / 1000.0;
                inside.as_ref().map_or_else(flat, foot)
            }),
        ];
        for (face, material, measure, much) in each {
            if let Some(m) = material {
                let row = Row {
                    material: m.clone(),
                    q: vec![(measure, much)],
                    ..row.clone()
                };
                out.push((face, row));
            }
        }
    }
}
