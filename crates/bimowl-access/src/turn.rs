// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Room to turn: the largest circle free of walls, columns, railings, shafts and furniture, in a
//! room or before the door of a lift.

use crate::{HEAD, left_out, ring};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Piece, PieceType, Point2, Project, Rule};
use bimowl_geom::Geometry;
use bimowl_geom::poly::inside;

/// The measure of `rule room turn min 1500` and `rule lift turn min 1500`.
const TURN: &str = "turn";
/// Side of the first cells a middle is looked for in, and how exact it is found.
const CELL: Mm = 400.0;
const EXACT: Mm = 0.5;

/// Something a circle may not touch.
pub(crate) struct Body {
    /// Its element; none for a shaft.
    pub(crate) of: Option<usize>,
    pub(crate) ring: Vec<Point2>,
    lo: Point2,
    hi: Point2,
}

/// The largest circle of a place that is asked to have one.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    /// The room or the lift.
    pub of: usize,
    pub level: usize,
    pub asked: Mm,
    /// Its diameter, up to what is asked, and its middle.
    pub free: Mm,
    pub middle: Point2,
    /// The piece without which it would be larger, and how large then.
    pub without: Option<(usize, Mm)>,
}

impl Turn {
    pub fn fits(&self) -> bool {
        self.free >= self.asked - 1.0
    }
}

/// Where the middle of a circle is looked for.
struct Place<'a> {
    rings: &'a [Vec<Point2>],
    bodies: Vec<&'a Body>,
}

fn rules(p: &Project, kind: Kind) -> impl Iterator<Item = (&Rule, Mm)> {
    let all = p.rules.iter();
    all.filter(move |r| r.kind == kind && r.measure == TURN)
        .filter_map(|r| Some((r, r.min?)))
}

/// Distance from a ring: less than 0 inside.
fn away(q: Point2, r: &[Point2]) -> Mm {
    let edge = (0..r.len()).map(|i| {
        let (a, b) = (r[i], r[(i + 1) % r.len()]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let t = ((q.x - a.x) * dx + (q.y - a.y) * dy) / (dx * dx + dy * dy).max(1e-9);
        let t = t.clamp(0.0, 1.0);
        (a.x + dx * t - q.x).hypotenuse(a.y + dy * t - q.y)
    });
    let d = edge.fold(Mm::MAX, Mm::min);
    if inside(q, r) { -d } else { d }
}

fn ends(r: &[Point2]) -> (Point2, Point2) {
    let end = |f: fn(f64, f64) -> f64, from: f64| {
        r.iter().fold(Point2::new(from, from), |a, q| {
            Point2::new(f(a.x, q.x), f(a.y, q.y))
        })
    };
    (end(f64::min, f64::MAX), end(f64::max, f64::MIN))
}

/// What stands on a level.
pub(crate) fn bodies(p: &Project, g: &Geometry, level: usize) -> Vec<Body> {
    let z = p.levels[level].elevation;
    let body = |of, ring: Vec<Point2>| {
        let (lo, hi) = ends(&ring);
        Body { of, ring, lo, hi }
    };
    let mut out = Vec::new();
    for (i, it) in g.items.iter().enumerate() {
        let stands = match &p.elements[i].data {
            ElementData::Piece(x) => !flat(p, x),
            _ => matches!(
                it.kind,
                Kind::Wall | Kind::Column | Kind::Railing | Kind::Stair | Kind::Ramp
            ),
        };
        if !stands {
            continue;
        }
        let here = it
            .solids
            .iter()
            .filter(|s| s.z0 < z + HEAD && s.z1 > z + 30.0);
        out.extend(here.map(|s| body(Some(i), ring(&s.profile))));
    }
    let name = &p.levels[level].name;
    let shafts = p.shafts.iter().filter(|s| s.levels.contains(name));
    out.extend(shafts.map(|s| body(None, s.outline(p))));
    out
}

/// A rug takes no room.
fn flat(p: &Project, x: &Piece) -> bool {
    let own = p.types.pieces.get(&x.piece_type).cloned();
    (own.or_else(|| PieceType::built_in(&x.piece_type))).is_some_and(|t| t.flat())
}

/// The largest circle, by halving cells that may still hold a larger one; done once `enough`.
fn largest(at: &Place, enough: Mm) -> (Mm, Point2) {
    let all: Vec<Point2> = at.rings.iter().flatten().copied().collect();
    let (lo, hi) = ends(&all);
    let n = |a: f64, b: f64| ((b - a) / CELL).ceil().max(1.0) as usize;
    let mut half = CELL / 2.0;
    let mut cells: Vec<Point2> = (0..n(lo.y, hi.y))
        .flat_map(|j| (0..n(lo.x, hi.x)).map(move |i| (i as f64, j as f64)))
        .map(|(i, j)| Point2::new(lo.x + i * CELL + half, lo.y + j * CELL + half))
        .collect();
    let mut best = (0.0, all.first().copied().unwrap_or(Point2::new(0.0, 0.0)));
    while !cells.is_empty() && half > EXACT / 2.0 {
        let far = half * std::f64::consts::SQRT_2;
        let mut next = Vec::new();
        for q in cells {
            let out = at.rings.iter().map(|r| away(q, r)).fold(Mm::MAX, Mm::min);
            if out > far {
                continue;
            }
            let free = (at.bodies.iter())
                .filter(|b| {
                    let reach = best.0 + 2.0 * far;
                    b.lo.x < q.x + reach
                        && b.hi.x > q.x - reach
                        && b.lo.y < q.y + reach
                        && b.hi.y > q.y - reach
                })
                .map(|b| away(q, &b.ring))
                .fold(Mm::MAX, Mm::min);
            // of what stands farther than the filter looks nothing is known but that it does
            let free = free.min(best.0 + 2.0 * far);
            if out <= 0.0 && free > best.0 {
                best = (free, q);
                if 2.0 * free >= enough {
                    return (enough, q);
                }
            }
            if free + far > best.0 + EXACT {
                next.push(q);
            }
        }
        half /= 2.0;
        cells = (next.iter())
            .flat_map(|q| {
                [(-half, -half), (half, -half), (-half, half), (half, half)]
                    .map(|(x, y)| Point2::new(q.x + x, q.y + y))
            })
            .collect();
    }
    (2.0 * best.0, best.1)
}

/// The circle of a place; where it is too small, without which piece it would be larger.
fn turn(p: &Project, all: &[Body], rings: &[Vec<Point2>], of: (usize, usize), asked: Mm) -> Turn {
    let corners: Vec<Point2> = rings.iter().flatten().copied().collect();
    let (lo, hi) = ends(&corners);
    let near = |b: &&Body| {
        b.lo.x < hi.x + asked
            && b.hi.x > lo.x - asked
            && b.lo.y < hi.y + asked
            && b.hi.y > lo.y - asked
    };
    let bodies: Vec<&Body> = all.iter().filter(near).collect();
    let found = |not: Option<usize>| {
        let left = bodies.iter().filter(|b| not.is_none() || b.of != not);
        let bodies = left.copied().collect();
        largest(&Place { rings, bodies }, asked)
    };
    let (free, middle) = found(None);
    let mut without: Option<(usize, Mm)> = None;
    if free < asked - 1.0 {
        let mut pieces: Vec<usize> = (bodies.iter().filter_map(|b| b.of))
            .filter(|i| p.elements[*i].kind() == Kind::Piece)
            .collect();
        pieces.dedup();
        for i in pieces {
            let then = found(Some(i)).0;
            if then > without.map_or(free + 10.0, |w| w.1) {
                without = Some((i, then));
            }
        }
    }
    Turn {
        of: of.0,
        level: of.1,
        asked,
        free,
        middle,
        without,
    }
}

/// The circle of each room and before each lift a rule asks one of. For `for one wc` only the
/// largest of the building is told.
pub fn turns(p: &Project, g: &Geometry) -> Vec<Turn> {
    let mut out = Vec::new();
    if rules(p, Kind::Space)
        .chain(rules(p, Kind::Lift))
        .next()
        .is_none()
    {
        return out;
    }
    let levels: Vec<Vec<Body>> = (0..p.levels.len()).map(|l| bodies(p, g, l)).collect();
    for (r, asked) in rules(p, Kind::Space) {
        let mut best: Option<Turn> = None;
        for (l, level) in p.levels.iter().enumerate() {
            for (i, e) in p.numbered_on(&level.name) {
                let ElementData::Space(s) = &e.data else {
                    continue;
                };
                let meant = match r.types.is_empty() {
                    true => !left_out(&s.usage),
                    false => r.types.contains(&s.usage),
                };
                if s.massing || !meant || (r.one && best.as_ref().is_some_and(Turn::fits)) {
                    continue;
                }
                let rings: Vec<Vec<Point2>> =
                    g.items[i].solids.iter().map(|s| ring(&s.profile)).collect();
                let t = turn(p, &levels[l], &rings, (i, l), asked);
                if !r.one {
                    out.push(t);
                } else if best.as_ref().is_none_or(|b| t.free > b.free) {
                    best = Some(t);
                }
            }
        }
        out.extend(best);
    }
    for (r, asked) in rules(p, Kind::Lift) {
        for (i, e) in p.elements.iter().enumerate() {
            let ElementData::Lift(x) = &e.data else {
                continue;
            };
            let meant = r.types.is_empty() || r.types.contains(&x.lift_type);
            let (true, Some(s)) = (meant, p.shaft(x)) else {
                continue;
            };
            let Some(before) = landing(p, x, &s.outline(p), asked) else {
                continue;
            };
            for (l, level) in p.levels.iter().enumerate() {
                if s.levels.contains(&level.name) && !x.passes.contains(&level.name) {
                    out.push(turn(
                        p,
                        &levels[l],
                        std::slice::from_ref(&before),
                        (i, l),
                        asked,
                    ));
                }
            }
        }
    }
    out
}

/// Where a circle before the door of a lift has its middle: as far to each side of the door as half
/// of it, and no farther out of the shaft than it is wide.
fn landing(
    p: &Project,
    x: &bimowl_core::model::Lift,
    shaft: &[Point2],
    asked: Mm,
) -> Option<Vec<Point2>> {
    let car: Option<Vec<Point2>> = x.car.iter().map(|a| p.grid.resolve(a)).collect();
    let car = car?;
    let (a, b) = (*car.first()?, *car.get(1)?);
    let long = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-6);
    let along = Point2::new((b.x - a.x) / long, (b.y - a.y) / long);
    let door = Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let n = car.len() as f64;
    let mid = (car.iter()).fold((0.0, 0.0), |s, q| (s.0 + q.x / n, s.1 + q.y / n));
    let mut out = Point2::new(-along.y, along.x);
    if (door.x - mid.0) * out.x + (door.y - mid.1) * out.y < 0.0 {
        out = Point2::new(-out.x, -out.y);
    }
    let far = |q: &Point2| (q.x - door.x) * out.x + (q.y - door.y) * out.y;
    let edge = shaft.iter().map(far).fold(0.0, Mm::max);
    let at = |u: Mm, v: Mm| {
        Point2::new(
            door.x + along.x * u + out.x * v,
            door.y + along.y * u + out.y * v,
        )
    };
    let (w, d) = (asked / 2.0, edge + asked + 200.0);
    Some(vec![at(-w, edge), at(w, edge), at(w, d), at(-w, d)])
}
