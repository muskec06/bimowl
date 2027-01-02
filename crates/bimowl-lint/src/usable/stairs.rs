// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! - W0566 no free floor before the first step of a stair, or after its last one
//! - W0567 a wall that ends at the glass of a window
//! - W0568 a stair too steep to walk

use super::{Level, SKIN, WALK, Warn, extent, go, near};
use crate::access::ring;
use crate::overlap;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile};

/// Free floor at the end of a stair (mm): as deep as it is wide is good, and less than a person
/// needs to stand and turn is none.
const TURN: Mm = 800.0;
/// Steps to look for what is in the way (mm).
const PACE: Mm = 50.0;
/// What stands this much beside the way onto a stair is no matter.
const SIDE: Mm = 150.0;

/// W0566.
pub(super) fn ends(p: &Project, g: &Geometry, on: &Level, name: &str, warn: &mut Warn) {
    let id = |i: usize| p.elements[i].id();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Stair(s) = &e.data else {
            continue;
        };
        let up = e.level == name;
        if !up && s.to_level != name {
            continue;
        }
        let Some(c) = p.climb(&e.level, s) else {
            continue;
        };
        let n = c.walk.len();
        let (at, from) = match up {
            true => (c.walk[0], c.walk[1]),
            false => (c.walk[n - 1], c.walk[n - 2]),
        };
        let l = (at.x - from.x).hypotenuse(at.y - from.y).max(1e-9);
        let d = Point2::new((at.x - from.x) / l, (at.y - from.y) / l);
        let across = Point2::new(-d.y, d.x);
        let half = (s.width / 2.0 - SIDE).max(PACE);
        let want = TURN.min(s.width);
        // what stands anywhere near, for all the steps
        let zone = 2.0 * (want + half);
        let zone = [at.x - zone, at.y - zone, at.x + zone, at.y + zone];
        let close = |r: &[Point2]| near(&zone, &extent(r));
        let built: Vec<_> = on.built.iter().filter(|b| close(&b.ring)).collect();
        let stairs: Vec<_> = on.stairs.iter().filter(|b| close(&b.ring)).collect();
        let rails: Vec<(usize, Vec<Vec<Point2>>)> = p
            .numbered_on(name)
            .filter(|(_, e)| e.kind() == Kind::Railing)
            .map(|(i, _)| (i, g.items[i].solids.iter().map(ring)))
            .map(|(i, all)| (i, all.filter(|r| close(r)).collect()))
            .collect();
        let free = |deep: Mm| {
            let to = |u: Mm, v: Mm| go(go(at, d, u), across, v);
            let strip = [
                to(SKIN, -half),
                to(deep, -half),
                to(deep, half),
                to(SKIN, half),
            ];
            let hit = built.iter().find(|b| overlap(&b.ring, &strip));
            // a flight that goes on from here is the way itself
            let goes_on = |of: usize| match &p.elements[of].data {
                ElementData::Stair(x) => {
                    (p.climb(name, x)).is_some_and(|c| inside(c.walk[0], &strip) || c.walk[0] == at)
                }
                _ => false,
            };
            let stairs = stairs.iter().filter(|b| b.of != i && !goes_on(b.of));
            let mut stairs = stairs.filter(|b| overlap(&b.ring, &strip));
            let hit = hit.or_else(|| stairs.next()).map(|b| b.of);
            // a guard on the wrong side of the well
            let crosses = |r: &&(usize, Vec<Vec<Point2>>)| r.1.iter().any(|r| overlap(r, &strip));
            hit.or_else(|| rails.iter().find(crosses).map(|r| r.0))
        };
        let paces = (want / PACE) as usize;
        let Some((k, of)) = (1..=paces).find_map(|k| Some((k, free(k as Mm * PACE)?))) else {
            hole(p, g, name, (i, up), (at, d), want, warn);
            continue;
        };
        let (deep, end) = ((k - 1) as Mm * PACE, side(up));
        let msg = format!(
            "{} has {deep} mm of floor {end} step on {name}: {} is there",
            id(i),
            id(of)
        );
        warn(i, "W0566", msg, HINT);
    }
}

const HINT: &str = "end the flight a stair's width from the wall: a shorter region (`inset`), or `from` the other side; in a core of walls `bimowl stairs <model> --mend` says the lines";

fn side(up: bool) -> &'static str {
    if up {
        "before its first"
    } else {
        "after its last"
    }
}

/// The same with a hole in the floor or its edge in place of something that stands there.
fn hole(
    p: &Project,
    g: &Geometry,
    name: &str,
    (i, up): (usize, bool),
    (at, d): (Point2, Point2),
    want: Mm,
    warn: &mut Warn,
) {
    let floors = p.elements_on(name).any(|e| e.kind() == Kind::Slab);
    let on = |q: Point2| {
        p.numbered_on(name).any(|(i, e)| {
            let it = &g.items[i];
            if !matches!(e.kind(), Kind::Slab | Kind::Stair | Kind::Ramp) {
                return false;
            }
            it.solids.iter().any(|s| match &s.profile {
                Profile::Polygon { outer, holes } => {
                    inside(q, outer) && !holes.iter().any(|h| inside(q, h))
                }
                Profile::Circle { center, radius } => {
                    (q.x - center.x).hypotenuse(q.y - center.y) < *radius
                }
            })
        })
    };
    let paces = (want / PACE) as usize;
    let gone = (1..=paces).find(|k| !on(go(at, d, *k as Mm * PACE)));
    let z = p.level(name).map_or(0.0, |l| l.elevation);
    // a level without floors, and a stair down to the garden
    let ground = (z - p.earth_at(at)).abs() <= 1500.0;
    let Some(k) = gone.filter(|_| floors && !ground) else {
        return;
    };
    // a well a little longer than its flight
    let deep = (k - 1) as Mm * PACE;
    let beyond = (k..=paces).any(|k| on(go(at, d, k as Mm * PACE)));
    if deep < 1.0 && beyond {
        return;
    }
    let msg = format!(
        "{} has {deep} mm of floor {} step on {name}: the floor ends there",
        p.elements[i].id(),
        side(up)
    );
    warn(i, "W0566", msg, HINT);
}

/// Steeper than this is a ladder (mm); a `rule stair riser` or `tread` takes its place.
const RISER: Mm = 220.0;
const TREAD: Mm = 200.0;

/// W0568.
pub(super) fn steep(p: &Project, warn: &mut Warn) {
    let ruled = |m: &str| {
        let mut rules = p.rules.iter();
        rules.any(|r| r.kind == Kind::Stair && r.measure == m)
    };
    let (riser, tread) = (ruled("riser"), ruled("tread"));
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Stair(s) = &e.data else {
            continue;
        };
        let Some(c) = p.climb(&e.level, s) else {
            continue;
        };
        let bad = c.riser > RISER + 0.5 && !riser || c.tread < TREAD - 0.5 && !tread;
        if bad {
            let msg = format!(
                "{} is too steep to walk: steps {:.0} high and {:.0} deep",
                e.id(),
                c.riser,
                c.tread
            );
            let hint = "a longer flight, or two and a landing: `within <region> from <side> turn left`, steps of 175 x 280 are easy; `bimowl stairs <model> --mend` says the lines";
            warn(i, "W0568", msg, hint);
        }
    }
}

/// W0567. A wall may meet a window at its frame.
pub(super) fn glass(p: &Project, on: &Level, warn: &mut Warn) {
    const FRAME: Mm = 100.0;
    for h in &on.holes {
        if p.elements[h.of].kind() != Kind::Window {
            continue;
        }
        // a strip of many panes has a post to end at
        let kind = p.elements[h.of]
            .type_name()
            .and_then(|n| p.types.window.get(n));
        if kind.is_some_and(|t| t.frame.panes.0 > 2) {
            continue;
        }
        let w = h.wide() - FRAME;
        if w < WALK / 4.0 {
            continue;
        }
        let strip = h.strip(2.0 * SKIN, (-w, w));
        let walls = on.built.iter().filter(|b| {
            let e = &p.elements[b.of];
            e.kind() == Kind::Wall
                && !matches!(&p.elements[h.of].data, ElementData::Window(x) if x.wall == e.name)
        });
        let mut walls = walls.filter(|b| overlap(&b.ring, &strip));
        if let Some(b) = walls.next() {
            let msg = format!(
                "{} ends at the glass of {}",
                p.elements[b.of].id(),
                p.elements[h.of].id()
            );
            let hint = "move the window (`at <mm>`) or the wall; or two windows, one for each room";
            warn(h.of, "W0567", msg, hint);
        }
    }
}
