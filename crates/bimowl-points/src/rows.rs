// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Lamps in even rows under a ceiling, half a step from the walls (D-255).

use super::bright::{Shape, USUAL};
use super::{Around, dot, go, lamp, nearest, sub};
use bimowl_core::math::Exact;
use bimowl_core::model::{COVE, Kind, Mm, Point2, PointItem, Rows};
use bimowl_geom::poly::{inside, signed};
use bimowl_geom::{Geometry, Profile};

/// No lamp of a row is nearer to a wall.
const EDGE: Mm = 150.0;
/// Two lamps nearer to one another hang in one place.
const NEAR: Mm = 400.0;
/// A step may be so much longer than the one across it where rows of another count are not looked for.
const EVEN: f64 = 1.6;
/// A slab further over the ceiling is of another storey.
const PLENUM: Mm = 1000.0;
/// More lamps than that in one room are no answer.
const MOST: u32 = 200;

/// Rows for one room and how uneven they are: 1 where a step is as long as the one across, twice as much
/// where one meets another lamp.
struct Grid {
    at: Vec<Point2>,
    uneven: f64,
}

/// The first of the longest edges of an outline.
fn longest(ring: &[Point2]) -> Option<Point2> {
    let k = ring.len();
    let edges = (0..k).map(|i| sub(ring[(i + 1) % k], ring[i]));
    edges.reduce(|a, b| if dot(b, b) > dot(a, a) + 1.0 { b } else { a })
}

/// Which way a long lamp lies in a room with that outline: as the room does.
pub fn way(ring: &[Point2]) -> Point2 {
    let long = longest(ring).unwrap_or(Point2::new(1.0, 0.0));
    let l = long.x.hypotenuse(long.y).max(1e-9);
    // the same whichever end one begins at
    let turn = if long.x < -1e-6 * l || (long.x < 1e-6 * l && long.y < 0.0) {
        -l
    } else {
        l
    };
    Point2::new(long.x / turn, long.y / turn)
}

/// The best rows of just `n` lamps in an outline, away from what hangs there; none where the outline has no
/// place for them.
fn grid(
    ring: &[Point2],
    open: &[Vec<Point2>],
    n: u32,
    there: &[Point2],
    beams: &[Vec<Point2>],
) -> Option<Grid> {
    // along the longest edge, or across it: the same rows
    let long = longest(ring)?;
    let l = long.x.hypotenuse(long.y);
    let u = match long.x.abs() + 1e-6 * l < long.y.abs() {
        true => Point2::new(long.y / l, -long.x / l),
        false => Point2::new(long.x / l, long.y / l),
    };
    let u = Point2::new(u.x * u.x.signum(), u.y * u.x.signum());
    let v = Point2::new(-u.y, u.x);
    let span = |w: Point2| {
        let all = ring.iter().map(|q| dot(sub(*q, ring[0]), w));
        all.fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(x), b.max(x)))
    };
    let ((u0, u1), (v0, v1)) = (span(u), span(v));
    let (wide, deep) = (u1 - u0, v1 - v0);
    let full = open.is_empty() && signed(ring).abs() > 0.995 * wide * deep;
    let mut best: Option<Grid> = None;
    for a in 1..=if full { n } else { 3 * n } {
        for b in n.div_ceil(a)..=if full { n / a } else { 3 * n / a } {
            let (du, dv) = (wide / f64::from(a), deep / f64::from(b));
            let uneven = (du / dv).max(dv / du);
            // the first of two that are alike
            if best.as_ref().is_some_and(|x| uneven > x.uneven - 1e-3) {
                continue;
            }
            let place = |i: u32, j: u32| {
                let q = go(ring[0], u, u0 + (f64::from(i) + 0.5) * du);
                go(q, v, v0 + (f64::from(j) + 0.5) * dv)
            };
            let all = (0..b).flat_map(|j| (0..a).map(move |i| place(i, j)));
            let hole = |q: Point2| {
                let near = |o: &Vec<Point2>| nearest(o, q).is_some_and(|x| x.1 < EDGE);
                open.iter().any(|o| inside(q, o) || near(o))
            };
            let fits = |q: &Point2| {
                !hole(*q)
                    && inside(*q, ring)
                    && (full || nearest(ring, *q).is_some_and(|x| x.1 > EDGE))
            };
            let at: Vec<Point2> = all.filter(fits).collect();
            if at.len() != n as usize {
                continue;
            }
            // rows that meet another lamp or a beam only where the others are far worse
            let meets = at
                .iter()
                .any(|q| there.iter().any(|x| near(*q, *x)) || by(beams, *q));
            let cost = if meets { 2.0 * uneven } else { uneven };
            if best.as_ref().is_none_or(|x| cost < x.uneven - 1e-3) {
                best = Some(Grid { at, uneven: cost });
            }
        }
    }
    best
}

/// Whether a place is under or right beside one of those outlines.
fn by(beams: &[Vec<Point2>], q: Point2) -> bool {
    let near = |o: &Vec<Point2>| nearest(o, q).is_some_and(|x| x.1 < EDGE);
    beams.iter().any(|o| inside(q, o) || near(o))
}

fn near(a: Point2, b: Point2) -> bool {
    let d = sub(a, b);
    d.x.hypotenuse(d.y) < NEAR
}

impl Around<'_> {
    /// Holes of the slab above this room, such as over a stair: no lamp of a row hangs in one.
    pub(crate) fn open(&mut self, g: &Geometry) {
        let top = self.floor + self.height;
        let slabs = (self.p.elements.iter().zip(&g.items)).filter(|(e, _)| e.kind() == Kind::Slab);
        let above = slabs.filter(|(_, i)| {
            let low = i.solids.iter().map(|s| s.z0).fold(Mm::MAX, Mm::min);
            (top - 1.0..top + PLENUM).contains(&low)
        });
        for x in above.flat_map(|(_, i)| &i.solids) {
            let Profile::Polygon { holes, .. } = &x.profile else {
                continue;
            };
            for hole in holes {
                let mut all = hole.iter().copied().chain([self.middle_of(hole)]);
                if all.any(|q| inside(q, &self.ring)) {
                    self.open.push(hole.clone());
                }
            }
        }
    }

    /// Beams that come down through the ceiling of this room.
    pub(crate) fn beams(&mut self, g: &Geometry) {
        let (low, top) = (self.floor + 1800.0, self.floor + self.height - 10.0);
        let all = self.p.elements.iter().zip(&g.items);
        let all = all.filter(|(e, _)| e.kind() == Kind::Beam);
        for x in all.flat_map(|(_, i)| &i.solids) {
            if let Profile::Polygon { outer, .. } = &x.profile
                && (low..top).contains(&x.z0)
                && x.z1 > low
            {
                self.beams.push(outer.clone());
            }
        }
    }

    pub(crate) fn rows(
        &mut self,
        many: Rows,
        name: &str,
        x: &PointItem,
    ) -> Result<(), (&'static str, String, String)> {
        let room = &self.p.elements[self.room];
        let there = self.points.iter().filter(|q| q.sort == "light");
        let hang = there.filter(|q| q.out.is_none() && !q.id.ends_with(".cove"));
        let hang: Vec<Point2> = hang.map(|q| q.at).collect();
        let of = |n: u32| match n {
            1 => Some(Grid {
                at: vec![self.middle_of(&self.field)],
                uneven: 1.0,
            }),
            n => grid(&self.field, &self.open, n, &hang, &self.beams),
        };
        let found = match many {
            Rows::Count(n) => match of(n) {
                Some(g) => g,
                None => {
                    let less = (1..n).rev().find(|n| of(*n).is_some());
                    let msg = format!("{n} lamps make no even rows in {}", room.name);
                    let hint = format!("{} do", less.unwrap_or(1));
                    return Err(("W0575", msg, hint));
                }
            },
            Rows::Lux(lux) => {
                let Some(shape) = Shape::of(self.p, room, &self.ring, self.height) else {
                    return Ok(());
                };
                let lamps = &self.p.types.lamps;
                let lights = self.points.iter().filter(|q| q.sort == "light");
                let lights = lights.filter(|q| !q.id.ends_with(".cove"));
                let each = |q: &super::Point| {
                    lamp(self.p, q).map_or(USUAL, |l| l.1.lumens) * f64::from(q.count)
                };
                let has: f64 = lights.map(each).sum();
                let up = lamps.get(COVE).map_or(0.0, |l| l.lumens * self.line);
                let one = x.lamp().unwrap_or(bimowl_core::model::LIGHT);
                let one = lamps.get(one).map_or(USUAL, |l| l.lumens);
                let more = shape.takes(lux - shape.lux(has, up)).max(0.0) / one;
                // what is there to the bit takes no lamp more
                let n = (more - 1e-6).ceil().max(0.0);
                if n > f64::from(MOST) {
                    let msg = format!(
                        "{lux} lux in {} take {n:.0} lamps of {one:.0} lm",
                        room.name
                    );
                    let hint = "brighter ones: type lamp PANEL lumens 4000 watts 32";
                    return Err(("W0575", msg, hint.into()));
                }
                let n = n as u32;
                if n == 0 {
                    return Ok(());
                }
                // a few more where so many make no even rows
                let tries = (n..=n + n / 3 + 1).filter_map(of);
                let mut best: Option<Grid> = None;
                for g in tries {
                    let done = g.uneven < EVEN;
                    if best.as_ref().is_none_or(|b| g.uneven < b.uneven - 1e-3) {
                        best = Some(g);
                    }
                    if done {
                        break;
                    }
                }
                let Some(g) = best else {
                    let msg = format!("no even rows of {n} lamps go into {}", room.name);
                    return Err(("W0575", msg, "write them by hand: light x4".into()));
                };
                g
            }
        };
        let meets = found.at.iter().any(|q| hang.iter().any(|x| near(*q, *x)));
        let under = found.at.len() > 1 && found.at.iter().any(|q| by(&self.beams, *q));
        let (n, height, who) = (found.at.len(), self.height, room.name.clone());
        for at in found.at {
            self.push_as(name, "light", 1, (at, height, None), x);
        }
        if meets {
            let msg = format!("one of the {n} lamps in rows in {who} meets another lamp there");
            return Err((
                "W0575",
                msg,
                "another count, or `no light of <piece>`".into(),
            ));
        }
        if under {
            let msg =
                format!("one of the {n} lamps in rows in {who} hangs under or right beside a beam");
            let hint =
                "another count, or a ceiling under the beams: `finish … ceiling board drop <mm>`";
            return Err(("W0575", msg, hint.into()));
        }
        Ok(())
    }
}
