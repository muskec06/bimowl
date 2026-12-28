// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where the water of a roof goes.
//!
//! - W0579: more of it comes to a gutter or a downpipe than that takes
//! - W0580: a downpipe before a door, a window or an opening
//! - W0581: a flat roof in a parapet without an outlet, in a model that has some
//! - W0582: one without an overflow for when its outlets are blocked
//!
//! What they take is in `bimowl_core::model::drain`, the rain in `rule drain rain max`.

use bimowl_core::math::Exact;
use bimowl_core::model::drain::{APART, PARAPET, RAIN, area, cells, eaves, serve, takes};
use bimowl_core::model::{DrainPart, Element, ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile};

type Warn<'a> = dyn FnMut(usize, &'static str, String, &str) + 'a;

/// Between a pipe and the hole in the wall behind it, at the least.
const BESIDE: Mm = 60.0;

pub(crate) fn rain(p: &Project, g: &Geometry, warn: &mut Warn) {
    let mut rules = p.rules.iter().filter(|r| r.kind == Kind::Drain);
    let rain = rules.find_map(|r| r.max).unwrap_or(RAIN);
    let pipes: Vec<(usize, &Element, [Point2; 2])> = (p.elements.iter().enumerate())
        .filter_map(|(i, e)| match &e.data {
            ElementData::Drain(x) if x.part == DrainPart::Pipe => {
                let [a, b] = [0, 1].map(|k| p.grid.resolve(&x.ends[k]));
                Some((i, e, [a?, b?]))
            }
            _ => None,
        })
        .collect();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Slab(s) = &e.data else {
            continue;
        };
        let of = |x: &&(usize, &Element, [Point2; 2])| {
            matches!(&x.1.data, ElementData::Drain(d) if d.roof == e.name) && x.1.level == e.level
        };
        let mine: Vec<_> = pipes.iter().filter(of).collect();
        let Some(pitch) = s.pitch.as_ref().filter(|_| !mine.is_empty()) else {
            continue;
        };
        let corners = s.boundary.iter();
        let ring: Vec<Point2> = corners.filter_map(|a| p.grid.resolve(a)).collect();
        for eave in eaves(&ring, pitch).into_iter().flatten() {
            let from = eave.edge[0];
            let mut places = Vec::new();
            let mut ty = None;
            for (_, x, [_, q]) in &mine {
                if let ElementData::Drain(d) = &x.data
                    && d.side == Some(eave.side)
                {
                    places.push((q.x - from.x).hypotenuse(q.y - from.y));
                    ty = p.types.drain.get(&d.drain_type);
                }
            }
            let Some(t) = ty else { continue };
            let short = serve(&eave, &places)
                .into_iter()
                .filter_map(|x| takes(t, &x, rain).map(|over| (over, x.m2())))
                .max_by(|a, b| (a.0.1 / a.0.2).total_cmp(&(b.0.1 / b.0.2)));
            if let Some(((what, comes, able), m2)) = short {
                let side = eave.side.name();
                let msg = format!(
                    "the rain of {m2:.0} m2 of {} comes to one downpipe on the {side}: {comes:.1} l/s to a {what} that takes {able:.1}",
                    e.name
                );
                let hint = match what {
                    "gutter" => "more downpipes: name more axes after `at`; or a bigger `gutter`",
                    _ => "more downpipes: name more axes after `at`; or a bigger `diameter`",
                };
                warn(i, "W0579", msg, hint);
            }
        }
    }
    flat(p, rain, warn);
    // what goes down a shaft has its own holes
    let shafts = |e: &Element| matches!(&e.data, ElementData::Drain(d) if d.side.is_none());
    for (i, e, _) in pipes.iter().filter(|x| !shafts(x.1)) {
        let Some(body) = g.items[*i].solids.first() else {
            continue;
        };
        let Profile::Circle { center, radius } = body.profile else {
            continue;
        };
        let before = g.items.iter().find(|it| {
            let opens = matches!(it.kind, Kind::Door | Kind::Window | Kind::Opening);
            opens
                && it.solids.iter().any(|s| {
                    let Profile::Polygon { outer, .. } = &s.profile else {
                        return false;
                    };
                    let high = s.z0 < body.z1 && s.z1 > body.z0;
                    high && outer.len() > 2 && gap(outer, center) < radius + BESIDE
                })
        });
        if let Some(it) = before {
            let msg = format!("{} runs before {}", e.id(), it.id);
            warn(
                *i,
                "W0580",
                msg,
                "name another axis after `at`, or move what opens",
            );
        }
    }
}

/// The flat roofs.
fn flat(p: &Project, rain: f64, warn: &mut Warn) {
    if p.elements_of(Kind::Drain).next().is_none() {
        return;
    }
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Slab(s) = &e.data else {
            continue;
        };
        if s.balcony || s.pitch.is_some() {
            continue;
        }
        let corners = s.boundary.iter();
        let ring: Vec<Point2> = corners.filter_map(|a| p.grid.resolve(a)).collect();
        let parts = |part: DrainPart| {
            let of = p.elements_on(&e.level).filter_map(move |x| match &x.data {
                ElementData::Drain(d) if d.roof == e.name && d.part == part => Some(d),
                _ => None,
            });
            of.collect::<Vec<_>>()
        };
        let outlets = parts(DrainPart::Outlet);
        let walled = in_parapet(p, &e.level, &ring);
        if outlets.is_empty() {
            if walled {
                let msg = format!("{} lies in a parapet, and no water gets out", e.id());
                let hint = format!(
                    "drain <type> on {} to north, or into <shaft for drain>",
                    e.name
                );
                warn(i, "W0581", msg, &hint);
            }
            continue;
        }
        if walled && parts(DrainPart::Overflow).is_empty() {
            let msg = format!("{} fills up if its outlets are blocked", e.id());
            warn(i, "W0582", msg, "add `overflow south` to its `drain` line");
        }
        let at = outlets.iter().filter_map(|d| p.grid.resolve(&d.ends[0]));
        let at: Vec<Point2> = at.collect();
        let takes = p.types.drain.get(&outlets[0].drain_type);
        let takes = takes.map_or(0.0, |t| t.outlet_takes());
        let cells = cells(&ring, &at);
        let most = cells.iter().map(|c| area(c) / 1e6);
        let most = most.fold(0.0, f64::max);
        let more =
            "name more axes after `at`, another side after `to` or another shaft after `into`";
        if most * rain > takes {
            let msg = format!(
                "the rain of {most:.0} m2 of {} comes to one outlet: {:.1} l/s, it takes {takes:.1}",
                e.name,
                most * rain
            );
            warn(i, "W0579", msg, more);
        }
        let next = |k: usize| {
            let others = at.iter().enumerate().filter(|x| x.0 != k);
            let far = others.map(|(_, q)| (q.x - at[k].x).hypotenuse(q.y - at[k].y));
            far.fold(Mm::MAX, Mm::min)
        };
        let apart = (0..at.len()).map(next).fold(0.0, Mm::max);
        if at.len() > 1 && apart > APART + 1.0 {
            let msg = format!(
                "outlets of {} are {:.0} m apart, more than {:.0}",
                e.name,
                apart / 1000.0,
                APART / 1000.0
            );
            warn(i, "W0579", msg, more);
        }
    }
}

/// Whether walls stand all round a slab under the sky, half of them or more low ones.
fn in_parapet(p: &Project, level: &str, ring: &[Point2]) -> bool {
    const PACE: Mm = 500.0;
    const NEAR: Mm = 300.0;
    let n = ring.len();
    if n < 3 {
        return false;
    }
    let walls: Vec<_> = (p.elements_on(level))
        .filter_map(|e| match &e.data {
            ElementData::Wall(w) => {
                let thick = p.types.wall.get(&w.wall_type)?.thickness;
                let low = w.height.is_some_and(|h| h <= PARAPET);
                Some((p.wall_track(&w.path)?, thick / 2.0 + NEAR, low))
            }
            _ => None,
        })
        .collect();
    if !walls.iter().any(|w| w.2) {
        return false;
    }
    let (mut low, mut shut, mut all) = (0, 0, 0);
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let l = (b.x - a.x).hypotenuse(b.y - a.y);
        let steps = (l / PACE).ceil().max(1.0) as usize;
        for k in 0..steps {
            let t = (k as f64 + 0.5) / steps as f64;
            let q = Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
            let mut here = walls.iter().filter(|(line, room, _)| {
                let (u, v) = line.local(q);
                v.abs() < *room && u > -room && u < line.length() + room
            });
            all += 1;
            if let Some(w) = here.next() {
                shut += 1;
                low += usize::from(w.2 || here.any(|w| w.2));
            }
        }
    }
    let mid = Point2::new(
        ring.iter().map(|q| q.x).sum::<Mm>() / n as Mm,
        ring.iter().map(|q| q.y).sum::<Mm>() / n as Mm,
    );
    let z = p.level(level).map_or(0.0, |l| l.elevation);
    let roofed = p.elements.iter().any(|e| {
        let ElementData::Slab(s) = &e.data else {
            return false;
        };
        let over = p.level(&e.level).is_some_and(|l| l.elevation > z);
        let corners = s.boundary.iter();
        over && inside(
            mid,
            &corners
                .filter_map(|a| p.grid.resolve(a))
                .collect::<Vec<_>>(),
        )
    });
    !roofed && shut * 100 >= all * 95 && low * 2 >= all
}

/// How far `q` is from a ring.
fn gap(ring: &[Point2], q: Point2) -> Mm {
    let n = ring.len();
    let one = |i: usize| {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let long = (dx * dx + dy * dy).max(1e-9);
        let t = (((q.x - a.x) * dx + (q.y - a.y) * dy) / long).clamp(0.0, 1.0);
        (q.x - a.x - dx * t).hypotenuse(q.y - a.y - dy * t)
    };
    (0..n).map(one).fold(Mm::MAX, Mm::min)
}
