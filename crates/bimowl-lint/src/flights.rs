// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! W0577: the side of a flight or ramp with nothing there to keep one from falling: no wall, no
//! railing, no step or floor beside it; and the same round the landing of a stair that turns.

use crate::falls::{GAP, HIGH, LOW, NEAR, PACE, STEP, Thing, covers};
use crate::{free, overlap};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, FALL, Kind, Mm, Point2, Project, Ramp, Track};
use bimowl_geom::Geometry;

type Warn<'a> = dyn FnMut(usize, &'static str, String, &str) + 'a;

/// A wall may end so much under the floor one climbs to, at its slab.
const FLOOR: Mm = 450.0;

/// A way up: its middle line, its width, and how high one stands along it.
struct Flight {
    line: Track,
    width: Mm,
    foot: Box<dyn Fn(Mm) -> Mm>,
}

fn flights_of(p: &Project, level: &str, e: &ElementData) -> Vec<Flight> {
    let Some(z) = p.level(level).map(|l| l.elevation) else {
        return Vec::new();
    };
    match e {
        ElementData::Stair(s) => {
            let Some(c) = p.climb(level, s) else {
                return Vec::new();
            };
            let (h, tread) = (c.riser, c.tread);
            let steps = move |z: Mm, n: usize| {
                move |u: Mm| z + ((u / tread).floor() + 1.0).min(n as Mm) * h
            };
            let one = |a: Point2, b: Point2, z: Mm, n: usize| {
                // the last step is the floor or the landing
                let l = (n.max(2) - 1) as Mm * tread;
                let far = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
                let to = |q: Point2, r: Point2| {
                    let t = l / far;
                    Point2::new(q.x + (r.x - q.x) * t, q.y + (r.y - q.y) * t)
                };
                Flight {
                    line: Track::line(a, to(a, b)),
                    width: s.width,
                    foot: Box::new(steps(z, n)),
                }
            };
            match (&s.back, &c.walk[..]) {
                (Some(back), [a, m, n, d]) => {
                    let first = bimowl_core::model::Stair::first(c.risers).max(2);
                    // back from the edge of the landing
                    let half = (m.x - a.x).hypotenuse(m.y - a.y).max(1e-9);
                    let t = back.landing / 2.0 / half;
                    let edge = Point2::new(n.x + (d.x - n.x) * t, n.y + (d.y - n.y) * t);
                    let mid = z + first as Mm * h;
                    vec![
                        one(*a, *m, z, first),
                        one(edge, *d, mid, c.risers.saturating_sub(first)),
                    ]
                }
                (_, [a, b]) => vec![one(*a, *b, z, c.risers)],
                _ => Vec::new(),
            }
        }
        ElementData::Ramp(r) => {
            let (Some(line), Some(top)) = (p.ramp_track(r), p.level(&r.to_level)) else {
                return Vec::new();
            };
            let of = (line.length(), top.elevation - z, r.ease);
            vec![Flight {
                line,
                width: r.width,
                foot: Box::new(move |u| z + Ramp::climb(of, u)),
            }]
        }
        _ => Vec::new(),
    }
}

/// The outer edges of the landing of a stair that turns, each a way walked with the edge on the side given:
/// on from the first flight, along the far edge, and back to the second.
fn landing(p: &Project, level: &str, e: &ElementData) -> Option<(Vec<Flight>, f64)> {
    let ElementData::Stair(s) = e else {
        return None;
    };
    let (z, back) = (p.level(level)?.elevation, s.back.as_ref()?);
    let c = p.climb(level, s)?;
    let [a, m, n, _] = c.walk[..] else {
        return None;
    };
    let foot = z + bimowl_core::model::Stair::first(c.risers).max(2) as Mm * c.riser;
    let unit = |a: Point2, b: Point2| {
        let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
        Point2::new((b.x - a.x) / l, (b.y - a.y) / l)
    };
    let go = |q: Point2, u: Point2, l: Mm| Point2::new(q.x + u.x * l, q.y + u.y * l);
    let (on, over) = (unit(a, m), unit(m, n));
    let way = |a: Point2, b: Point2, width: Mm| Flight {
        line: Track::line(a, b),
        width,
        foot: Box::new(move |_| foot),
    };
    let (half, deep) = (s.width / 2.0, back.landing / 2.0);
    let ways = vec![
        way(go(m, on, -deep), go(m, on, deep), s.width),
        way(go(m, over, -half), go(n, over, half), back.landing),
        way(go(n, on, deep), go(n, on, -deep), s.width),
    ];
    Some((ways, -back.beside.signum()))
}

/// What is open on one side: how much of it, and how deep one falls there.
#[derive(Default, Clone, Copy)]
struct Open {
    length: Mm,
    deep: Mm,
}

/// `head`: a wall that ends this high goes on to the floor one climbs to.
fn look(
    p: &Project,
    f: &Flight,
    (side, head): (f64, Mm),
    floors: &[&Thing],
    guards: &[&Thing],
) -> Open {
    let l = f.line.length();
    let paces = (l / PACE).round().max(1.0);
    let step = l / paces;
    let half = f.width / 2.0;
    let (mut all, mut run) = (Open::default(), Open::default());
    let mut close = |run: &mut Open| {
        if run.length > GAP {
            all.length += run.length;
            all.deep = all.deep.max(run.deep);
        }
        *run = Open::default();
    };
    for i in 0..paces as usize {
        let u = (i as Mm + 0.5) * step;
        let z = (f.foot)(u);
        // to the left of the line is above 0
        let at = |du: Mm, v: Mm| f.line.at(u + du, -side * (half + v)).0;
        let falls = [150.0, 350.0].map(|v| {
            let q = at(0.0, v);
            // the highest first
            let on = floors.iter().filter(|t| t.body.z1 <= z + STEP);
            let mut on = on.filter(|t| t.near(q, 0.0) && covers(t.body, q));
            let top = on.next().map(|t| t.body.z1);
            z - top.unwrap_or_else(|| p.earth_at(q).min(z))
        });
        let deep = falls[0].min(falls[1]);
        let strip = [
            at(-5.0, -100.0),
            at(5.0, -100.0),
            at(5.0, NEAR),
            at(-5.0, NEAR),
        ];
        let kept = || {
            let near = guards.iter().filter(|t| t.near(strip[0], 2.0 * NEAR));
            let mut high = near.filter(|t| t.body.z0 < z + HIGH && t.body.z1 > (z + LOW).min(head));
            high.any(|t| overlap(&t.plan, &strip))
        };
        if deep > FALL && !kept() {
            run.length += step;
            run.deep = run.deep.max(deep);
        } else {
            close(&mut run);
        }
    }
    close(&mut run);
    all
}

pub(crate) fn flights(p: &Project, g: &Geometry, warn: &mut Warn) {
    let climbs = |k: Kind| matches!(k, Kind::Stair | Kind::Ramp);
    if free(p) || !g.items.iter().any(|it| climbs(it.kind)) {
        return;
    }
    let of = |kinds: &[Kind]| -> Vec<Thing> {
        let items = g.items.iter().filter(|it| kinds.contains(&it.kind));
        items.flat_map(|it| &it.solids).map(Thing::new).collect()
    };
    let floors = of(&[Kind::Slab, Kind::Stair, Kind::Ramp]);
    let guards = of(&[
        Kind::Wall,
        Kind::Railing,
        Kind::Column,
        Kind::Window,
        Kind::Door,
    ]);
    for (i, e) in p.elements.iter().enumerate() {
        if !climbs(e.kind()) {
            continue;
        }
        let ways = flights_of(p, &e.level, &e.data);
        let Some(last) = ways.last() else {
            continue;
        };
        let head = (last.foot)(last.line.length()) - FLOOR;
        let mut open = Vec::new();
        let mut sides = vec![(&ways, -1.0, "on the left"), (&ways, 1.0, "on the right")];
        let rest = landing(p, &e.level, &e.data);
        sides.extend(rest.iter().map(|(x, side)| (x, *side, "round the landing")));
        for (ways, side, word) in sides {
            let mut sum = Open::default();
            for f in ways {
                let l = f.line.length();
                let reach = l / 2.0 + f.width + 2.0 * NEAR;
                let mid = f.line.at(l / 2.0, 0.0).0;
                let (lo, hi) = ((f.foot)(0.0), (f.foot)(l));
                let beside = |t: &&Thing| t.near(mid, reach);
                let mut floors: Vec<&Thing> = (floors.iter().filter(beside))
                    .filter(|t| t.body.z1 <= hi + STEP)
                    .collect();
                floors.sort_by(|a, b| b.body.z1.total_cmp(&a.body.z1));
                let guards: Vec<&Thing> = (guards.iter().filter(beside))
                    .filter(|t| t.body.z0 < hi + HIGH && t.body.z1 > (lo + LOW).min(head))
                    .collect();
                let one = look(p, f, (side, head), &floors, &guards);
                sum.length += one.length;
                sum.deep = sum.deep.max(one.deep);
            }
            if sum.length > 0.0 {
                open.push((word, sum));
            }
        }
        if open.is_empty() {
            continue;
        }
        let said: Vec<String> = open
            .iter()
            .map(|(w, o)| {
                let (l, d) = (o.length / 1000.0, o.deep / 1000.0);
                format!("{l:.1} m {w} (one falls {d:.1} m)")
            })
            .collect();
        let msg = format!(
            "{} has no guard along {}, as one climbs",
            e.id(),
            said.join(" and ")
        );
        let ty = p.types.railing.keys().next();
        let first = match ty {
            Some(_) => "",
            None => "`type railing R11 height 1100 infill bars material steel`, then ",
        };
        let hint = format!(
            "{first}`railing {}` in its line (`left`, `right` or `both` after it), or a wall beside it",
            ty.map_or("R11", String::as_str)
        );
        warn(i, "W0577", msg, &hint);
    }
}
