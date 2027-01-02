// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Clash detection: structural elements (walls, slabs, columns, beams, stairs, ramps) and ducts,
//! pipes and trays whose prisms
//! overlap by more than 1 mm in every direction, after removing the contacts a building is
//! made of: wall joins (D-027) and wall overlaps (lint W0501), slabs bearing on walls and
//! columns and resting on beams, columns built into the wall on their line, beams framing
//! into columns, walls and other beams at their ends or bearing on a wall along their line,
//! walls built round a beam that crosses over them, and
//! runs that cross a wall, which get a hole (W0535 is for bearing walls); one along a wall is a clash.
//! Doors, windows, openings and spaces are never clashes (they live in voids or are air).

use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project, Track};
use bimowl_geom::passes::along;
use bimowl_geom::{Geometry, Item, Prism, Profile};
use std::collections::{BTreeSet, HashMap};

const TOL: Mm = 1.0;
const CELL: Mm = 4000.0;
/// Lines that pass each other closer than this meet, as in the load path.
const BESIDE: Mm = 50.0;
const CIRCLE: usize = 24;

/// One clash: two element indices (`a` before `b` in model order) and the overlap volume.
#[derive(Debug, Clone, PartialEq)]
pub struct Clash {
    pub a: usize,
    pub b: usize,
    /// m3
    pub volume: f64,
    /// A beam crosses over a wall: the height at which the wall would end under it (mm).
    pub under: Option<Mm>,
}

fn outline(p: &Profile) -> Vec<Point2> {
    match p {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, radius } => (0..CIRCLE)
            .map(|i| {
                let t = i as f64 / CIRCLE as f64 * std::f64::consts::TAU;
                Point2::new(center.x + radius * t.cosine(), center.y + radius * t.sine())
            })
            .collect(),
    }
}

fn area(p: &[Point2]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|i| p[i].x * p[(i + 1) % n].y - p[(i + 1) % n].x * p[i].y)
        .sum::<f64>()
        / 2.0
}

fn ccw(mut p: Vec<Point2>) -> Vec<Point2> {
    if area(&p) < 0.0 {
        p.reverse();
    }
    p
}

fn convex(p: &[Point2]) -> bool {
    let n = p.len();
    (0..n).all(|i| {
        let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
        (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x) >= -1e-6
    })
}

/// Sutherland–Hodgman: `subject` clipped by the convex counter-clockwise `clip`.
fn clip(subject: &[Point2], clip: &[Point2]) -> Vec<Point2> {
    let mut out = subject.to_vec();
    for i in 0..clip.len() {
        let (a, b) = (clip[i], clip[(i + 1) % clip.len()]);
        let side = |p: Point2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        let input = std::mem::take(&mut out);
        for j in 0..input.len() {
            let (p, q) = (input[j], input[(j + 1) % input.len()]);
            let (sp, sq) = (side(p), side(q));
            if sp >= 0.0 {
                out.push(p);
            }
            if (sp >= 0.0) != (sq >= 0.0) {
                let t = sp / (sp - sq);
                out.push(Point2::new(p.x + (q.x - p.x) * t, p.y + (q.y - p.y) * t));
            }
        }
        if out.is_empty() {
            break;
        }
    }
    out
}

fn holes(p: &Profile) -> &[Vec<Point2>] {
    match p {
        Profile::Polygon { holes, .. } => holes,
        Profile::Circle { .. } => &[],
    }
}

fn clipped_area(subject: &[Point2], by: &[Point2]) -> f64 {
    let c = clip(&ccw(subject.to_vec()), by);
    if c.len() < 3 { 0.0 } else { area(&c).abs() }
}

/// Plan overlap area of two prisms: the convex one clips the other's outline, minus its
/// holes (a slab's openings). `None` when neither outline is convex.
fn plan_overlap(a: &Prism, b: &Prism) -> Option<f64> {
    let (pa, pb) = (ccw(outline(&a.profile)), ccw(outline(&b.profile)));
    let (subj, sp, by) = if convex(&pb) {
        (pa, &a.profile, pb)
    } else if convex(&pa) {
        (pb, &b.profile, pa)
    } else {
        return None;
    };
    let whole = clipped_area(&subj, &by);
    let cut: f64 = holes(sp).iter().map(|h| clipped_area(h, &by)).sum();
    Some((whole - cut).max(0.0))
}

fn bbox(it: &Item) -> Option<(f64, f64, f64, f64)> {
    let pts: Vec<Point2> = it.solids.iter().flat_map(|s| outline(&s.profile)).collect();
    if pts.is_empty() {
        return None;
    }
    Some(pts.iter().fold(
        (f64::MAX, f64::MAX, f64::MIN, f64::MIN),
        |(a, b, c, d), p| (a.min(p.x), b.min(p.y), c.max(p.x), d.max(p.y)),
    ))
}

/// Lowest and highest point.
fn heights(it: &Item) -> (f64, f64) {
    let ends = it.solids.iter().map(|s| (s.z0, s.z1));
    ends.fold((f64::MAX, f64::MIN), |z, s| (z.0.min(s.0), z.1.max(s.1)))
}

/// Distance of `p` from a line, and the way along it (mm).
fn on_line(p: Point2, line: &Track) -> (f64, f64) {
    let (u, v) = line.local(p);
    (v.abs(), u)
}

/// Centre line of a wall or beam, or foot and head of a column.
enum Shape {
    Line(Track),
    Post([Point2; 2]),
    Other,
}

fn shape(p: &Project, i: usize) -> Shape {
    let e = &p.elements[i];
    let r = |a| p.grid.resolve(a);
    match &e.data {
        ElementData::Wall(w) => p.wall_track(&w.path).map_or(Shape::Other, Shape::Line),
        ElementData::Beam(b) => p.beam_track(b).map_or(Shape::Other, Shape::Line),
        ElementData::Ramp(x) => p.ramp_track(x).map_or(Shape::Other, Shape::Line),
        ElementData::Column(c) => r(&c.at).map_or(Shape::Other, |q| {
            Shape::Post([q, Point2::new(q.x + c.lean.x, q.y + c.lean.y)])
        }),
        _ => Shape::Other,
    }
}

/// Whether the contact of elements `i` and `j` is part of how the building is made.
fn expected(p: &Project, g: &Geometry, i: usize, j: usize) -> bool {
    // the roof of a dormer lies against the one it comes out of
    let out_of = |a: usize, b: usize| match &p.elements[a].data {
        ElementData::Slab(s) => (s.dormer.as_ref()).is_some_and(|d| {
            d.roof == p.elements[b].name && p.elements[a].level == p.elements[b].level
        }),
        _ => false,
    };
    if out_of(i, j) || out_of(j, i) {
        return true;
    }
    use Kind::*;
    let (ki, kj) = (p.elements[i].kind(), p.elements[j].kind());
    let (i, j, ki, kj) = if (ki as usize) <= (kj as usize) {
        (i, j, ki, kj)
    } else {
        (j, i, kj, ki)
    };
    let (si, sj) = (shape(p, i), shape(p, j));
    // How far from a line or point an end still meets it. Our own lines end on grid axes;
    // the lines of an imported file end where the bodies do, up to half a width away (D-049).
    // An arc through the heads of some columns seldom meets them to the millimetre.
    let meet = if crate::free(p) {
        TOL + (crate::width(p, i) + crate::width(p, j)) / 2.0
    } else {
        BESIDE
    };
    match (ki, kj) {
        (Wall, Wall)
        | (Wall, Slab)
        | (Slab, Column)
        | (Slab, Beam)
        | (Slab, Stair)
        | (Slab, Ramp)
        // footings that meet at an angle are cast as one
        | (Footing, Footing) => true,
        // a ramp rests on what runs across its foot or head
        (Wall | Beam, Ramp) => match (si, sj) {
            (Shape::Line(w), Shape::Line(r)) => {
                let reach = crate::width(p, i) / 2.0 + TOL;
                [r.a, r.b].into_iter().any(|q| {
                    let (dq, s) = on_line(q, &w);
                    dq < reach && s > -reach && s < w.length() + reach
                })
            }
            _ => false,
        },
        (Wall, Column) => match (si, sj) {
            // a column on the wall's line is built into it
            // or a wall ending in (or at the corner of) the column
            (Shape::Line(w), Shape::Post(ends)) => {
                let reach = crate::width(p, i) / 2.0 + TOL;
                let ends_in = |q: Point2| {
                    bbox(&g.items[j]).is_some_and(|(x0, y0, x1, y1)| {
                        q.x > x0 - reach && q.x < x1 + reach && q.y > y0 - reach && q.y < y1 + reach
                    })
                };
                let on = |c: Point2| {
                    let (d, s) = on_line(c, &w);
                    d < TOL && s > -TOL && s < w.length() + TOL
                };
                ends.into_iter().any(on) || ends_in(w.a) || ends_in(w.b)
            }
            _ => false,
        },
        (Wall, Beam) => match (si, sj) {
            // bearing along the wall, or framing into it at an end
            (Shape::Line(w), Shape::Line(b)) => {
                let along = w.arc.is_some() == b.arc.is_some()
                    && [b.a, b.at(b.length() / 2.0, 0.0).0, b.b]
                        .iter()
                        .all(|q| on_line(*q, &w).0 < TOL);
                let on = |q: Point2, line: &Track| {
                    let (dq, s) = on_line(q, line);
                    dq < meet && s > -meet && s < line.length() + meet
                };
                // or a wall that ends under the beam
                let ends = on(b.a, &w) || on(b.b, &w) || on(w.a, &b) || on(w.b, &b);
                along || ends || (across(&w, &b) && under(g, i, j).is_some())
            }
            _ => false,
        },
        // the arms of a V start from one foot, those of an A meet at one head
        (Column, Column) => match (si, sj) {
            (Shape::Post(a), Shape::Post(b)) => {
                let leans = |x: [Point2; 2]| x[0] != x[1];
                let meet = |k: usize| (a[k].x - b[k].x).hypotenuse(a[k].y - b[k].y) < TOL;
                leans(a) && leans(b) && (meet(0) || meet(1))
            }
            _ => false,
        },
        (Column, Beam) => match (si, sj) {
            // at its ends, or cast together where the beam runs through or carries the column
            (Shape::Post(ends), Shape::Line(b)) => ends.into_iter().any(|c| {
                let (d, s) = on_line(c, &b);
                d < meet && s > -meet && s < b.length() + meet
            }),
            _ => false,
        },
        (Beam, Beam) => match (si, sj) {
            (Shape::Line(x), Shape::Line(y)) => {
                let on = |q: Point2, line: &Track| {
                    let (dq, s) = on_line(q, line);
                    dq < meet && s > -meet && s < line.length() + meet
                };
                on(y.a, &x) || on(y.b, &x) || on(x.a, &y) || on(x.b, &y)
            }
            _ => false,
        },
        _ => false,
    }
}

/// A wall that a straight beam crosses at 30 degrees or more: it is built round the beam over it (D-307), a round
/// one too.
fn across(w: &Track, b: &Track) -> bool {
    if b.arc.is_some() {
        return false;
    }
    if w.arc.is_some() {
        let at = |k: i32| w.at(w.length() * f64::from(k) / f64::from(BITS), 0.0).0;
        // pieces that overlap, also with the next quarter: a beam may run through the end of one
        return (-1..BITS).any(|k| across(&Track::line(at(k), at(k + 2)), b));
    }
    let turn =
        |o: Point2, p: Point2, q: Point2| (p.x - o.x) * (q.y - o.y) - (p.y - o.y) * (q.x - o.x);
    let apart = |a: Point2, c: Point2, l: &Track| turn(l.a, l.b, a) * turn(l.a, l.b, c) < 0.0;
    let (u, v) = (
        (w.b.x - w.a.x, w.b.y - w.a.y),
        (b.b.x - b.a.x, b.b.y - b.a.y),
    );
    let sine = (u.0 * v.1 - u.1 * v.0).abs() / (w.length() * b.length()).max(1.0);
    sine > 0.499 && apart(w.a, w.b, b) && apart(b.a, b.b, w)
}

/// Straight pieces of a round wall: under 8 degrees each of a quarter, two by two.
const BITS: i32 = 24;

/// Height from the foot of a wall to the underside of the beam it runs into.
fn under(g: &Geometry, i: usize, j: usize) -> Option<Mm> {
    let (wall, beam) = match (g.items[i].kind, g.items[j].kind) {
        (Kind::Wall, Kind::Beam) => (i, j),
        (Kind::Beam, Kind::Wall) => (j, i),
        _ => return None,
    };
    let (foot, low) = (heights(&g.items[wall]).0, heights(&g.items[beam]).0);
    // too low to pass under is another problem
    (low - foot >= 2000.0).then(|| (low - foot).floor())
}

/// All clashes of `p` (`g`: `bimowl_geom::build(p)` or an import), in model order.
pub fn clashes(p: &Project, g: &Geometry) -> Vec<Clash> {
    let solid = |k: Kind| {
        matches!(
            k,
            Kind::Wall
                | Kind::Slab
                | Kind::Column
                | Kind::Beam
                | Kind::Stair
                | Kind::Ramp
                | Kind::Footing
        ) || k.is_run()
    };
    let mut cells: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    let mut boxes: Vec<Option<(f64, f64, f64, f64)>> = vec![None; g.items.len()];
    for (i, it) in g.items.iter().enumerate() {
        if !solid(it.kind) {
            continue;
        }
        let Some(b) = bbox(it) else { continue };
        boxes[i] = Some(b);
        let c = |v: f64| (v / CELL).floor() as i64;
        for x in c(b.0)..=c(b.2) {
            for y in c(b.1)..=c(b.3) {
                cells.entry((x, y)).or_default().push(i);
            }
        }
    }
    let tall: Vec<(f64, f64)> = g.items.iter().map(heights).collect();
    let mut pairs = BTreeSet::new();
    for v in cells.values() {
        for (k, &i) in v.iter().enumerate() {
            for &j in &v[k + 1..] {
                // most of what shares a square of the plan is on another storey
                if tall[i].1.min(tall[j].1) - tall[i].0.max(tall[j].0) <= TOL {
                    continue;
                }
                let (a, b) = (boxes[i].unwrap_or_default(), boxes[j].unwrap_or_default());
                if a.0 < b.2 - TOL && b.0 < a.2 - TOL && a.1 < b.3 - TOL && b.1 < a.3 - TOL {
                    pairs.insert((i.min(j), i.max(j)));
                }
            }
        }
    }
    let mut out = Vec::new();
    for (i, j) in pairs {
        if expected(p, g, i, j) {
            continue;
        }
        let mut vol = 0.0;
        // a run may cross a wall, not lie in it
        let wall = match (shape(p, i), shape(p, j)) {
            (Shape::Line(l), _) if g.items[i].kind == Kind::Wall && g.items[j].kind.is_run() => {
                Some((l, false))
            }
            (_, Shape::Line(l)) if g.items[j].kind == Kind::Wall && g.items[i].kind.is_run() => {
                Some((l, true))
            }
            _ => None,
        };
        for a in &g.items[i].solids {
            for b in &g.items[j].solids {
                let run = |first: bool| if first { a } else { b };
                if wall
                    .as_ref()
                    .is_some_and(|(l, first)| !along(run(*first), l))
                {
                    continue;
                }
                let dz = a.z1.min(b.z1) - a.z0.max(b.z0);
                if dz <= TOL {
                    continue;
                }
                let ar = plan_overlap(a, b).unwrap_or(0.0);
                if ar > TOL * TOL * 100.0 {
                    vol += ar * dz;
                }
            }
        }
        if vol > 0.0 {
            out.push(Clash {
                a: i,
                b: j,
                volume: vol / 1e9,
                under: under(g, i, j),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipping_two_squares() {
        let sq = |x: f64, y: f64, s: f64| Prism {
            profile: Profile::Polygon {
                outer: vec![
                    Point2::new(x, y),
                    Point2::new(x + s, y),
                    Point2::new(x + s, y + s),
                    Point2::new(x, y + s),
                ],
                holes: vec![],
            },
            z0: 0.0,
            z1: 1.0,
        };
        let a = plan_overlap(&sq(0.0, 0.0, 10.0), &sq(5.0, 5.0, 10.0)).unwrap();
        assert!((a - 25.0).abs() < 1e-9);
        assert_eq!(
            plan_overlap(&sq(0.0, 0.0, 10.0), &sq(10.0, 0.0, 10.0)),
            Some(0.0)
        );
    }
}
