// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where one falls.
//!
//! - W0571: a door with nothing to step on behind it: the hole of a stair, a court, the air
//! - W0572: an edge of a hole in the floor of a room without a wall, a railing or a flight there
//!
//! What one stands on is the highest floor, step or ramp at most `STEP` above the floor, or the
//! ground. Doors of lifts and of shafts for pipes are left alone. In doubt it stays quiet: a level
//! without floors, and edges no space lies beside.

use crate::access::ring;
use crate::{free, overlap};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, FALL, Kind, Mm, OpeningHost, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Prism, Profile};
use std::collections::BTreeMap;

type Warn<'a> = dyn FnMut(usize, &'static str, String, &str) + 'a;

/// One may step up this much (mm).
pub(crate) const STEP: Mm = 250.0;
/// A guard keeps nobody back below this height, nor one that starts above `HIGH`.
pub(crate) const LOW: Mm = 700.0;
pub(crate) const HIGH: Mm = 1150.0;
/// How far a guard may stand from the edge, on the floor or over the hole.
pub(crate) const NEAR: Mm = 500.0;
/// Floors deeper than this are not told apart (mm).
const DEEP: Mm = 15_000.0;
/// Edges are looked at every so many mm, and a gap up to `GAP` is no matter.
pub(crate) const PACE: Mm = 100.0;
pub(crate) const GAP: Mm = 400.0;

/// Whether `q` is in the plan of `s`, and not in a hole of it.
pub(crate) fn covers(s: &Prism, q: Point2) -> bool {
    match &s.profile {
        Profile::Polygon { outer, holes } => {
            inside(q, outer) && !holes.iter().any(|h| inside(q, h))
        }
        Profile::Circle { center, radius } => (q.x - center.x).hypotenuse(q.y - center.y) < *radius,
    }
}

/// A floor, a step or something that keeps one back, with its plan and the box round it.
pub(crate) struct Thing<'a> {
    pub body: &'a Prism,
    pub plan: Vec<Point2>,
    lo: Point2,
    hi: Point2,
}

impl<'a> Thing<'a> {
    pub fn new(body: &'a Prism) -> Self {
        let plan = ring(body);
        let end = |f: fn(f64, f64) -> f64, from: f64| {
            let of = |k: fn(&Point2) -> f64| plan.iter().map(k).fold(from, f);
            Point2::new(of(|q| q.x), of(|q| q.y))
        };
        let (lo, hi) = (end(f64::min, f64::MAX), end(f64::max, f64::MIN));
        Thing { body, plan, lo, hi }
    }

    pub fn near(&self, q: Point2, by: Mm) -> bool {
        q.x > self.lo.x - by && q.x < self.hi.x + by && q.y > self.lo.y - by && q.y < self.hi.y + by
    }
}

/// How far one falls from height `z` at `q`; less than nothing where a step goes up.
fn drop(p: &Project, floors: &[Thing], z: Mm, q: Point2) -> Mm {
    let tops = floors
        .iter()
        .filter(|t| t.near(q, 0.0) && covers(t.body, q));
    // the ground is what one falls on where the building has no floor below
    let top = tops.map(|t| t.body.z1).reduce(Mm::max);
    (z - top.unwrap_or_else(|| p.earth_at(q).min(z))).min(DEEP)
}

pub(crate) fn falls(p: &Project, g: &Geometry, warn: &mut Warn) {
    if free(p) {
        return;
    }
    let of = |kinds: &[Kind]| -> Vec<&Prism> {
        let items = g.items.iter().filter(|it| kinds.contains(&it.kind));
        items.flat_map(|it| &it.solids).collect()
    };
    let floors = of(&[Kind::Slab, Kind::Stair, Kind::Ramp]);
    let guards = of(&[
        Kind::Wall,
        Kind::Railing,
        Kind::Column,
        Kind::Window,
        Kind::Door,
        Kind::Stair,
        Kind::Ramp,
    ]);
    // shafts nobody walks in
    let mut closed: BTreeMap<&str, Vec<Vec<Point2>>> = BTreeMap::new();
    for s in &p.shafts {
        let stair = p.elements.iter().zip(&g.items).any(|(e, it)| {
            e.kind() == Kind::Stair
                && s.levels.contains(&e.level)
                && it.solids.iter().any(|b| overlap(&ring(b), &s.outline(p)))
        });
        if !stair {
            for l in &s.levels {
                closed.entry(l).or_default().push(s.outline(p));
            }
        }
    }
    for l in &p.levels {
        let (name, z) = (l.name.as_str(), l.elevation);
        if !p.elements_on(name).any(|e| e.kind() == Kind::Slab) {
            continue;
        }
        let near = |s: &&&Prism| s.z0 < z + HIGH && s.z1 > z + LOW;
        let guards = guards.iter().filter(near).map(|s| Thing::new(s)).collect();
        let below = |s: &&&Prism| s.z1 <= z + STEP && s.z1 > z - DEEP;
        let floors = floors.iter().filter(below).map(|s| Thing::new(s)).collect();
        let shut = closed.get(name).map_or(&[][..], Vec::as_slice);
        let on = Storey {
            p,
            g,
            floors,
            guards,
            shut,
            name,
            z,
        };
        on.doors(warn);
        on.holes(warn);
    }
}

struct Storey<'a> {
    p: &'a Project,
    g: &'a Geometry,
    floors: Vec<Thing<'a>>,
    guards: Vec<Thing<'a>>,
    shut: &'a [Vec<Point2>],
    name: &'a str,
    z: Mm,
}

impl Storey<'_> {
    /// Something keeps one back in this strip.
    fn kept(&self, strip: &[Point2]) -> bool {
        let q = strip[0];
        let mut near = self.guards.iter().filter(|t| t.near(q, 2.0 * NEAR));
        near.any(|t| overlap(&t.plan, strip))
    }

    /// W0571.
    fn doors(&self, warn: &mut Warn) {
        let (p, z) = (self.p, self.z);
        for (i, e) in p.numbered_on(self.name) {
            let host = match &e.data {
                ElementData::Door(d) => &d.wall,
                ElementData::Opening(o) => match &o.host {
                    OpeningHost::Wall { wall, .. } => wall,
                    OpeningHost::Slab { .. } => continue,
                },
                _ => continue,
            };
            let wall = p.numbered_on(self.name).find_map(|(k, w)| match &w.data {
                ElementData::Wall(x) if w.name == *host => {
                    Some((p.wall_track(&x.path)?, crate::width(p, k) / 2.0))
                }
                _ => None,
            });
            let (Some((line, half)), Some(s)) = (wall, self.g.items[i].solids.first()) else {
                continue;
            };
            // a hatch or a window without glass
            if s.z0 > z + 300.0 || s.z1 < z + 1800.0 {
                continue;
            }
            let u = ring(s).iter().map(|q| line.local(*q).0).collect::<Vec<_>>();
            let (a, b) = u
                .iter()
                .fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
            let mid = Mm::midpoint(a, b);
            for side in [-1.0, 1.0] {
                let at = |v: Mm| line.at(mid, side * (half + v)).0;
                // a slab may end at the outer face, and a well is a little larger than its flight
                let falls = [150.0, 300.0, 450.0].map(|v| drop(p, &self.floors, z, at(v)));
                let deep = falls.into_iter().fold(Mm::MAX, Mm::min);
                if deep <= FALL || self.shaft(at(300.0)) {
                    continue;
                }
                let strip = [
                    line.at(mid - 100.0, side * (half + 10.0)).0,
                    line.at(mid + 100.0, side * (half + 10.0)).0,
                    line.at(mid + 100.0, side * (half + NEAR)).0,
                    line.at(mid - 100.0, side * (half + NEAR)).0,
                ];
                if self.kept(&strip) {
                    continue;
                }
                let what = match self.hole(at(300.0)) {
                    Some(h) => format!("the hole {h}"),
                    None => "nothing".to_string(),
                };
                let msg = format!(
                    "{} on {} leads over {what}: one falls {:.1} m",
                    e.id(),
                    self.name,
                    deep / 1000.0
                );
                let hint = "move the door to where there is floor (`at` counts from the start of the wall's line), or give it a balcony or a railing";
                warn(i, "W0571", msg, hint);
                break;
            }
        }
    }

    /// Whether `q` is over a hole for a lift or pipes: no stair in it.
    fn shaft(&self, q: Point2) -> bool {
        if self.shut.iter().any(|r| inside(q, r)) {
            return true;
        }
        let (p, g) = (self.p, self.g);
        let mut voids = p.numbered_on(self.name).filter(|(_, e)| {
            matches!(&e.data, ElementData::Opening(o) if matches!(o.host, OpeningHost::Slab { .. }))
        });
        let own = voids.find_map(|(i, _)| {
            let mut all = g.items[i].solids.iter();
            all.find(|s| covers(s, q)).map(ring)
        });
        let Some(own) = own else { return false };
        let climbs = |k: Kind| matches!(k, Kind::Stair | Kind::Ramp);
        let near = |s: &Prism| s.z0 < self.z + HIGH && s.z1 > self.z - DEEP;
        let mut ways = g.items.iter().filter(|it| climbs(it.kind));
        !ways.any(|it| it.solids.iter().any(|s| near(s) && overlap(&ring(s), &own)))
    }

    /// The void or shaft at `q`.
    fn hole(&self, q: Point2) -> Option<String> {
        let voids = self.p.numbered_on(self.name).filter(|(i, e)| {
            matches!(&e.data, ElementData::Opening(o) if matches!(o.host, OpeningHost::Slab { .. }))
                && self.g.items[*i].solids.iter().any(|s| covers(s, q))
        });
        let mut names = voids.map(|(_, e)| e.id().to_string());
        let shaft = || {
            let mut all = self.p.shafts.iter();
            let s = all.find(|s| {
                s.levels.iter().any(|l| l == self.name) && inside(q, &s.outline(self.p))
            })?;
            Some(s.name.clone())
        };
        names.next().or_else(shaft)
    }

    /// W0572.
    fn holes(&self, warn: &mut Warn) {
        let p = self.p;
        let rooms: Vec<Vec<Point2>> = (p.numbered_on(self.name))
            .filter(|(_, e)| matches!(&e.data, ElementData::Space(s) if !s.massing))
            .flat_map(|(i, _)| self.g.items[i].solids.iter().map(ring))
            .collect();
        for (i, e) in p.numbered_on(self.name) {
            let ElementData::Slab(_) = &e.data else {
                continue;
            };
            for s in &self.g.items[i].solids {
                let Profile::Polygon { holes, .. } = &s.profile else {
                    continue;
                };
                for h in holes {
                    let middle = mean(h);
                    if self.shut.iter().any(|r| inside(middle, r)) {
                        continue;
                    }
                    if let Some(o) = self.edge(h, &rooms) {
                        let what = self.hole(o.at).unwrap_or_else(|| "a hole".to_string());
                        let msg = format!(
                            "{what} on {} has {:.1} m of edge without a guard, {}: one falls {:.1} m",
                            self.name,
                            o.length / 1000.0,
                            o.side,
                            o.deep / 1000.0
                        );
                        let ty = p.types.railing.keys().next();
                        let hint = format!(
                            "`railing {} from <region>.sw to <region>.se as guard` along that edge (where a stair arrives beside its flight only), or a wall there",
                            ty.map_or("<type>", String::as_str)
                        );
                        warn(i, "W0572", msg, &hint);
                    }
                }
            }
        }
    }

    /// What of the edge of a hole nobody is kept from.
    fn edge(&self, h: &[Point2], rooms: &[Vec<Point2>]) -> Option<Open> {
        let left = area(h) > 0.0;
        // the longest stretch, and all of them together
        let (mut best, mut all) = (None::<Open>, 0.0);
        for k in 0..h.len() {
            let (a, b) = (h[k], h[(k + 1) % h.len()]);
            let l = (b.x - a.x).hypotenuse(b.y - a.y);
            if l < 1.0 {
                continue;
            }
            let d = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
            // into the hole
            let n = match left {
                true => Point2::new(-d.y, d.x),
                false => Point2::new(d.y, -d.x),
            };
            let at = |u: Mm, v: Mm| Point2::new(a.x + d.x * u + n.x * v, a.y + d.y * u + n.y * v);
            let paces = (l / PACE).round().max(1.0);
            let step = l / paces;
            let open = |u: Mm| {
                let out = at(u, -100.0);
                if !rooms.iter().any(|r| inside(out, r))
                    || drop(self.p, &self.floors, self.z, out).abs() > 50.0
                {
                    return None;
                }
                // a well may be a little larger than its flight
                let over = [150.0, 350.0].map(|v| drop(self.p, &self.floors, self.z, at(u, v)));
                let deep = over[0].min(over[1]);
                let strip = [
                    at(u - 5.0, -NEAR),
                    at(u + 5.0, -NEAR),
                    at(u + 5.0, NEAR),
                    at(u - 5.0, NEAR),
                ];
                (deep > FALL && !self.kept(&strip)).then_some(deep)
            };
            let mut from: Option<(Mm, Mm)> = None;
            for j in 0..=paces as usize {
                let u = (j as Mm + 0.5) * step;
                let here = if (j as Mm) < paces { open(u) } else { None };
                match (here, from) {
                    (Some(deep), None) => from = Some((u - step / 2.0, deep)),
                    (Some(deep), Some((u0, old))) => from = Some((u0, deep.max(old))),
                    (None, Some((u0, deep))) => {
                        let u1 = u - step / 2.0;
                        all += u1 - u0;
                        if best.as_ref().is_none_or(|b| u1 - u0 > b.run) {
                            best = Some(Open {
                                run: u1 - u0,
                                length: 0.0,
                                deep,
                                at: at(Mm::midpoint(u0, u1), 150.0),
                                side: side(n),
                            });
                        }
                        from = None;
                    }
                    (None, None) => {}
                }
            }
        }
        best.filter(|_| all > GAP)
            .map(|b| Open { length: all, ..b })
    }
}

/// A stretch of an edge one can fall from.
struct Open {
    run: Mm,
    /// All stretches of the hole.
    length: Mm,
    deep: Mm,
    at: Point2,
    side: &'static str,
}

/// The side of a hole whose edge looks this way into it.
fn side(n: Point2) -> &'static str {
    match (n.x.abs() > n.y.abs(), n.x > 0.0, n.y > 0.0) {
        (true, true, _) => "mostly in the west",
        (true, false, _) => "mostly in the east",
        (false, _, true) => "mostly in the south",
        (false, _, false) => "mostly in the north",
    }
}

fn mean(r: &[Point2]) -> Point2 {
    let n = r.len() as f64;
    let sum = |f: fn(&Point2) -> Mm| r.iter().map(f).sum::<Mm>() / n;
    Point2::new(sum(|q| q.x), sum(|q| q.y))
}

fn area(r: &[Point2]) -> f64 {
    let next = |k: usize| r[(k + 1) % r.len()];
    (0..r.len())
        .map(|k| r[k].x * next(k).y - next(k).x * r[k].y)
        .sum()
}
