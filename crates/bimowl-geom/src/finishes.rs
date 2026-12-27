// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What `finish` puts on the floor and the walls of rooms, as thin coats for a 3D model. The
//! takeoff and the IFC count them by area and do not need these bodies.

use crate::layers::Slabs;
use crate::{Geometry, Mm, Part, Point2, Prism, Profile, dist, furniture};
use bimowl_core::model::{ElementData, Kind, Project};

/// Thick enough to be told from the wall behind it (mm).
const COAT: Mm = 3.0;
/// Skirting: how thick and how high (mm).
const SKIRTING: (Mm, Mm) = (12.0, 80.0);
/// How far behind a face its wall is looked for (mm).
const BEHIND: Mm = 20.0;
/// Half a window or door frame, which the coat of a hole in the wall stops at (mm).
const FRAME: Mm = 40.0;

type Span = (Mm, Mm);

/// The coats of every room that has some, by the number of its space.
pub fn coats(p: &Project, g: &Geometry) -> Vec<(usize, Vec<Part>)> {
    if p.types.finishes.is_empty() {
        return Vec::new();
    }
    let slabs = Slabs::new(p, &g.items);
    let mut out = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let (ElementData::Space(s), Some(body)) = (&e.data, g.items[i].solids.first()) else {
            continue;
        };
        let Some(finish) = p.types.finishes.get(&s.usage).filter(|_| !s.massing) else {
            continue;
        };
        let part = |material: &str, solids| Part {
            pane: false,
            glass: false,
            own: true,
            material: material.to_string(),
            look: None,
            solids,
            faces: Vec::new(),
            rakes: Vec::new(),
        };
        let mut parts = Vec::new();
        if let (Some(m), Profile::Polygon { outer, holes }) = (&finish.floor, &body.profile) {
            // up to the middle of the walls, so that it goes on in the doors
            let mut holes = holes.clone();
            holes.extend(slabs.holes(&e.level, outer));
            let profile = Profile::Polygon {
                outer: outer.clone(),
                holes,
            };
            let (z0, z1) = (body.z0, body.z0 + COAT);
            parts.push(part(m, vec![Prism { profile, z0, z1 }]));
        }
        let room = match (&finish.walls, &finish.skirting) {
            (None, None) => Vec::new(),
            _ => furniture::clear(p, &g.items, &g.items[i]),
        };
        let edges = || (0..room.len()).map(|k| (room[k], room[(k + 1) % room.len()]));
        if let Some(m) = &finish.walls {
            let ceiling = g.items[i].parts.iter().flat_map(|x| &x.solids);
            let ceiling = ceiling.map(|s| s.z0).reduce(Mm::min);
            let top = ceiling.unwrap_or(body.z0 + slabs.headroom(&e.level, &g.items[i]));
            let solids: Vec<Prism> = edges()
                .flat_map(|x| wall(p, g, &e.level, x, (body.z0, top), COAT))
                .collect();
            if !solids.is_empty() {
                parts.push(part(m, solids));
            }
        }
        if let Some(m) = &finish.skirting {
            let (thick, high) = SKIRTING;
            let z = (body.z0, body.z0 + high);
            let solids: Vec<Prism> = edges()
                .flat_map(|x| wall(p, g, &e.level, x, z, thick))
                .collect();
            if !solids.is_empty() {
                parts.push(part(m, solids));
            }
        }
        if !parts.is_empty() {
            out.push((i, parts));
        }
    }
    out
}

/// The coat on one side of a room: where a wall is behind it, less doors and windows.
fn wall(
    p: &Project,
    g: &Geometry,
    level: &str,
    (a, b): (Point2, Point2),
    z: Span,
    thickness: Mm,
) -> Vec<Prism> {
    let l = dist(a, b);
    if l < 1.0 {
        return Vec::new();
    }
    let u = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
    // the room is to the left
    let at = |x: Mm, y: Mm| Point2::new(a.x + u.x * x - u.y * y, a.y + u.y * x + u.x * y);
    let reach = |s: &Prism| {
        let Profile::Polygon { outer, .. } = &s.profile else {
            return None;
        };
        let (mut along, mut out) = ((Mm::MAX, Mm::MIN), (Mm::MAX, Mm::MIN));
        for q in outer {
            let d = Point2::new(q.x - a.x, q.y - a.y);
            let (x, y) = (d.x * u.x + d.y * u.y, d.y * u.x - d.x * u.y);
            along = (along.0.min(x), along.1.max(x));
            out = (out.0.min(y), out.1.max(y));
        }
        let behind = out.0 < -BEHIND && out.1 > -BEHIND && out.1 < 1.0;
        let on = along.0 < l - 1.0 && along.1 > 1.0;
        (behind && on).then_some(((along.0.max(0.0), along.1.min(l)), -out.0))
    };
    let mut out = Vec::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        let glass = p.types.wall.get(e.type_name().unwrap_or_default());
        let glass = glass.is_some_and(|t| t.material == "glass");
        if e.level != level || e.kind() != Kind::Wall || glass {
            continue;
        }
        for s in &it.solids {
            let Some((whole, thick)) = reach(s) else {
                continue;
            };
            let (z0, z1) = (z.0.max(s.z0), z.1.min(s.z1));
            let gaps: Vec<(Span, Span)> = it
                .voids
                .iter()
                .filter_map(|v| Some((through(v, a, u)?, (v.z0, v.z1))))
                .collect();
            let mut coat = |x: Span, y: Span, z: Span| {
                if x.1 - x.0 > 1.0 && y.1 - y.0 > 1.0 && z.1 - z.0 > 1.0 {
                    let ring = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
                    out.push(Prism {
                        profile: Profile::poly(ring.map(|(x, y)| at(x, y)).to_vec()),
                        z0: z.0,
                        z1: z.1,
                    });
                }
            };
            // the sides of doors and windows, up to the frame in the middle of the wall
            for ((x0, x1), (lo, hi)) in &gaps {
                if thickness > COAT || *x0 < whole.0 - 1.0 || *x1 > whole.1 + 1.0 || *hi > z1 {
                    continue;
                }
                let deep = (FRAME - thick / 2.0, COAT);
                let tall = (lo.max(z0), *hi);
                coat((*x0, x0 + COAT), deep, tall);
                coat((x1 - COAT, *x1), deep, tall);
                coat((x0 + COAT, x1 - COAT), deep, (hi - COAT, *hi));
                if *lo > z0 + BEHIND {
                    coat((x0 + COAT, x1 - COAT), deep, (*lo, lo + COAT));
                }
            }
            let mut cuts = vec![whole.0, whole.1];
            let ends = gaps.iter().flat_map(|x| [x.0.0, x.0.1]);
            cuts.extend(ends.filter(|x| whole.0 < *x && *x < whole.1));
            cuts.sort_by(Mm::total_cmp);
            for c in cuts.windows(2).filter(|c| c[1] - c[0] > 1.0) {
                let mid = (c[0] + c[1]) / 2.0;
                let here = gaps.iter().filter(|x| x.0.0 < mid && mid < x.0.1);
                let mut here: Vec<Span> = here.map(|x| x.1).collect();
                here.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut from = z0;
                for (lo, hi) in here.into_iter().chain([(z1, z1)]) {
                    coat((c[0], c[1]), (0.0, thickness), (from, lo.min(z1)));
                    from = from.max(hi);
                }
            }
        }
    }
    out
}

/// From where to where a hole goes along a line that starts at `a`.
fn through(v: &Prism, a: Point2, u: Point2) -> Option<Span> {
    let Profile::Polygon { outer, .. } = &v.profile else {
        return None;
    };
    let along = outer.iter().map(|q| (q.x - a.x) * u.x + (q.y - a.y) * u.y);
    Some(along.fold((Mm::MAX, Mm::MIN), |(lo, hi), x| (lo.min(x), hi.max(x))))
}
