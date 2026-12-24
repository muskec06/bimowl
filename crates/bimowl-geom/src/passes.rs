// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Holes that ducts, pipes and trays need in the walls they pass (D-105). A hole is as wide and
//! high as the run and its `sleeve`, as deep as the wall. Holes that meet are one; what an
//! opening or a door takes already is not cut twice. No hole: where a run ends inside a wall or
//! lies along it, in curtain walls and in walls under a roof.

use crate::{Item, Prism, Profile};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Mm, Point2, Project, Track};
use std::collections::BTreeMap;

const TOL: Mm = 1.0;

/// A hole in a wall, for one run or more.
#[derive(Debug, Clone, PartialEq)]
pub struct Pass {
    /// Index of the wall in `Project.elements`.
    pub wall: usize,
    /// Indices of the runs.
    pub runs: Vec<usize>,
    /// Bodies beside or over each other.
    pub bodies: Vec<Prism>,
}

/// Along the wall and up: u0, z0, u1, z1.
type Rect = (Mm, Mm, Mm, Mm);

fn meet(a: Rect, b: Rect) -> Option<Rect> {
    let r = (a.0.max(b.0), a.1.max(b.1), a.2.min(b.2), a.3.min(b.3));
    (r.2 - r.0 > TOL && r.3 - r.1 > TOL).then_some(r)
}

/// `r` less `h`, as rectangles that do not meet.
fn less(r: Rect, h: Rect) -> Vec<Rect> {
    let Some(m) = meet(r, h) else {
        return vec![r];
    };
    let all = [
        (r.0, r.1, m.0, r.3),
        (m.2, r.1, r.2, r.3),
        (m.0, r.1, m.2, m.1),
        (m.0, m.3, m.2, r.3),
    ];
    let some = |x: &Rect| x.2 - x.0 > TOL && x.3 - x.1 > TOL;
    all.into_iter().filter(some).collect()
}

fn ring(s: &Prism) -> &[Point2] {
    match &s.profile {
        Profile::Polygon { outer, .. } => outer,
        Profile::Circle { .. } => &[],
    }
}

/// Whether a piece of a run goes the way of the wall, within some 6 degrees.
pub fn along(run: &Prism, wall: &Track) -> bool {
    let [a, b, c, ..] = ring(run) else {
        return false;
    };
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let mid = Point2::new((a.x + c.x) / 2.0, (a.y + c.y) / 2.0);
    let way = wall.at(wall.local(mid).0.clamp(0.0, wall.length()), 0.0).1;
    (way.x * dy - way.y * dx).abs() < 0.1 * dx.hypotenuse(dy)
}

/// Where a run is inside a wall of thickness `th`: its extent along the wall and across it.
fn within(run: &Prism, wall: &Track, th: Mm) -> Option<((Mm, Mm), (Mm, Mm))> {
    let half = th / 2.0;
    let ring = ring(run);
    // a straight wall needs the points where an edge crosses its faces; round ones many
    let steps = if wall.arc.is_some() { 400 } else { 1 };
    let mut pts: Vec<(Mm, Mm)> = Vec::new();
    for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let at = |k: usize| {
            let t = k as f64 / steps as f64;
            wall.local(Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t))
        };
        for k in 0..steps {
            let (p, q) = (at(k), at(k + 1));
            if p.1.abs() <= half + 1e-6 {
                pts.push(p);
            }
            for face in [-half, half] {
                if (p.1 > face) != (q.1 > face) {
                    let t = (face - p.1) / (q.1 - p.1);
                    pts.push((p.0 + (q.0 - p.0) * t, face));
                }
            }
        }
    }
    let span = |f: fn(&(Mm, Mm)) -> Mm| {
        let all = pts.iter().map(f);
        all.fold((Mm::MAX, Mm::MIN), |s, v| (s.0.min(v), s.1.max(v)))
    };
    let (u, v) = (span(|p| p.0), span(|p| p.1));
    (u.1 - u.0 > TOL && v.1 - v.0 > TOL).then_some((u, v))
}

/// Whether a point is in a shaft, a rectangle along the axes, or at its edge.
fn touches(q: Point2, shaft: &[Point2]) -> bool {
    let within = |f: fn(&Point2) -> Mm| {
        let all = || shaft.iter().map(f);
        let v = f(&q);
        all().any(|x| x <= v + TOL) && all().any(|x| x >= v - TOL)
    };
    within(|p| p.x) && within(|p| p.y)
}

/// Extent of a body along the wall, and its heights.
fn seen(s: &Prism, wall: &Track) -> Rect {
    let us = ring(s).iter().map(|q| wall.local(*q).0);
    let (a, b) = us.fold((Mm::MAX, Mm::MIN), |x, u| (x.0.min(u), x.1.max(u)));
    (a, s.z0, b, s.z1)
}

/// The holes of all runs; `walls` has the line and thickness of each wall by element.
pub(crate) fn passes(
    p: &Project,
    items: &[Item],
    walls: &BTreeMap<usize, (Track, Mm, (Mm, Mm))>,
) -> Vec<Pass> {
    let mut on: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for &i in walls.keys() {
        let ElementData::Wall(w) = &p.elements[i].data else {
            continue;
        };
        let glass = p.types.wall.get(&w.wall_type);
        if items[i].pitched.is_none() && glass.is_some_and(|t| t.curtain.is_none()) {
            on.entry(&p.elements[i].level).or_default().push(i);
        }
    }
    let mut holes: BTreeMap<usize, Vec<(Rect, Vec<usize>)>> = BTreeMap::new();
    for (k, e) in p.elements.iter().enumerate() {
        let ElementData::Run(r) = &e.data else {
            continue;
        };
        let ty = p.types.run.get(&(r.kind, r.run_type.clone()));
        let sleeve = ty.map_or(0.0, |t| t.sleeve);
        let shaft = r.shaft.as_ref();
        let shaft = shaft.and_then(|n| p.shafts.iter().find(|s| s.name == *n));
        let shaft = shaft.map(|s| s.outline(p)).unwrap_or_default();
        for &w in on.get(e.level.as_str()).into_iter().flatten() {
            let (line, th, high) = &walls[&w];
            for s in &items[k].solids {
                if s.z0 >= high.1 - TOL || s.z1 <= high.0 + TOL {
                    continue;
                }
                let Some((u, v)) = within(s, line, *th) else {
                    continue;
                };
                // it goes on beyond both faces, or comes out of its shaft inside the wall
                let half = th / 2.0 - TOL;
                let through = v.0 <= -half && v.1 >= half;
                let out = || {
                    let on = |q: &Point2| touches(*q, &shaft);
                    ring(s)
                        .iter()
                        .any(|q| on(q) && line.local(*q).1.abs() < th / 2.0)
                };
                if along(s, line) || !(through || out()) {
                    continue;
                }
                let own = (u.0, s.z0, u.1, s.z1);
                let taken = |v: &Prism| {
                    let v = seen(v, line);
                    v.0 <= own.0 + TOL
                        && v.1 <= own.1 + TOL
                        && v.2 >= own.2 - TOL
                        && v.3 >= own.3 - TOL
                };
                if items[w].voids.iter().any(taken) {
                    continue;
                }
                let wide = (
                    own.0 - sleeve,
                    own.1 - sleeve,
                    own.2 + sleeve,
                    own.3 + sleeve,
                );
                holes.entry(w).or_default().push((wide, vec![k]));
            }
        }
    }
    let mut out = Vec::new();
    for (w, mut all) in holes {
        // holes that meet are one
        let mut k = 0;
        while k < all.len() {
            let hit = (k + 1..all.len()).find(|&j| meet(all[k].0, all[j].0).is_some());
            let Some(j) = hit else {
                k += 1;
                continue;
            };
            let (b, runs) = all.remove(j);
            let a = &mut all[k];
            a.0 = (
                a.0.0.min(b.0),
                a.0.1.min(b.1),
                a.0.2.max(b.2),
                a.0.3.max(b.3),
            );
            for r in runs {
                if !a.1.contains(&r) {
                    a.1.push(r);
                }
            }
            k = 0;
        }
        let (line, th, _) = &walls[&w];
        let there: Vec<Rect> = items[w].voids.iter().map(|v| seen(v, line)).collect();
        let solid: Vec<Rect> = items[w].solids.iter().map(|v| seen(v, line)).collect();
        for (hole, runs) in all {
            let mut rest: Vec<Rect> = solid.iter().filter_map(|s| meet(hole, *s)).collect();
            for t in &there {
                rest = rest.into_iter().flat_map(|r| less(r, *t)).collect();
            }
            let body = |r: Rect| Prism {
                profile: Profile::poly(line.strip((-th / 2.0, th / 2.0), r.0, r.2).0),
                z0: r.1,
                z1: r.3,
            };
            if !rest.is_empty() {
                out.push(Pass {
                    wall: w,
                    runs,
                    bodies: rest.into_iter().map(body).collect(),
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hole_less_a_door() {
        // 4 x 3, a door takes the lower left quarter
        let left = less((0.0, 0.0, 40.0, 30.0), (-10.0, -5.0, 20.0, 15.0));
        let area: Mm = left.iter().map(|r| (r.2 - r.0) * (r.3 - r.1)).sum();
        assert_eq!(area, 1200.0 - 300.0);
        assert_eq!(less((0.0, 0.0, 9.0, 9.0), (9.0, 0.0, 20.0, 9.0)).len(), 1);
    }
}
