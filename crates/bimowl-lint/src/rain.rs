// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where the water of a roof goes.
//!
//! - W0579: more of it comes to a gutter or a downpipe than that takes
//! - W0580: a downpipe before a door, a window or an opening
//!
//! What they take is in `bimowl_core::model::drain`, the rain in `rule drain rain max`.

use bimowl_core::math::Exact;
use bimowl_core::model::drain::{RAIN, eaves, serve, takes};
use bimowl_core::model::{DrainPart, Element, ElementData, Kind, Mm, Point2, Project};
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
                    && d.side == eave.side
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
    for (i, e, _) in &pipes {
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
