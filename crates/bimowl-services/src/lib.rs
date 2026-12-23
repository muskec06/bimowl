// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-services: whether every room reaches a shaft with what it `needs`, and what wet rooms
//! lie over. Geometry only: no pipe is drawn or sized here, and no limit is bimowl's own (D-094).
//!
//! - W0530 no shaft with a medium on the level of a room, or one farther than `rule room shaft max`
//! - W0531 wet room over a room of a use that `rule wet over not` names
//!
//! The distance is the shortest one in plan between the edges of room and shaft, so no pipe can
//! be shorter.

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile};

/// Two rooms that share less than this in plan (mm²) do not lie over each other.
const SHARED: f64 = 50_000.0;

/// How a room gets one medium.
#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub medium: String,
    /// The nearest shaft with it on the level (index in `Project.shafts`) and its distance.
    pub shaft: Option<(usize, Mm)>,
    /// What `rule room shaft max` allows.
    pub max: Option<Mm>,
}

impl Link {
    pub fn too_far(&self) -> bool {
        matches!((self.shaft, self.max), (Some((_, d)), Some(m)) if d > m + 0.5)
    }
}

/// A room whose use needs something.
#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    /// Index in `Project.elements`.
    pub element: usize,
    pub links: Vec<Link>,
    /// Needs water or a drain.
    pub wet: bool,
    /// Wet, above the lowest wet level, and no wet room under it.
    pub unstacked: bool,
    /// The first room under it that a wet room must not lie over.
    pub over: Option<usize>,
}

struct Plan<'a> {
    element: usize,
    level: usize,
    usage: &'a str,
    ring: &'a [Point2],
}

/// Every room that needs something, in the order of the model.
pub fn rooms(p: &Project, g: &Geometry) -> Vec<Room> {
    if p.services.needs.is_empty() {
        return Vec::new();
    }
    let mut plans: Vec<Plan> = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let level = p.levels.iter().position(|l| l.name == e.level);
        let solid = g.items[i].solids.first().map(|s| &s.profile);
        if let (false, Some(level), Some(Profile::Polygon { outer, .. })) =
            (s.massing, level, solid)
        {
            plans.push(Plan {
                element: i,
                level,
                usage: &s.usage,
                ring: outer,
            });
        }
    }
    let is_wet = |r: &Plan| p.services.wet(r.usage);
    let lowest = plans.iter().filter(|r| is_wet(r)).map(|r| r.level).min();
    let shafts: Vec<Vec<Point2>> = p.shafts.iter().map(|s| s.outline(p)).collect();
    let mut out = Vec::new();
    for r in &plans {
        let media = p.services.of(r.usage);
        if media.is_empty() {
            continue;
        }
        let level = &p.levels[r.level].name;
        let link = |medium: &str| {
            let near = p.shafts.iter().enumerate();
            let near = near
                .filter(|(_, s)| s.media.iter().any(|m| m == medium) && s.levels.contains(level))
                .map(|(i, _)| (i, distance(r.ring, &shafts[i])))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            Link {
                medium: medium.to_string(),
                shaft: near,
                max: p.services.reach(medium),
            }
        };
        let wet = is_wet(r);
        let under = |keep: &dyn Fn(&Plan) -> bool| {
            plans
                .iter()
                .filter(|b| b.level + 1 == r.level && keep(b))
                .find(|b| shared(r.ring, b.ring) > SHARED)
                .map(|b| b.element)
        };
        out.push(Room {
            element: r.element,
            links: media.iter().map(|m| link(m)).collect(),
            wet,
            unstacked: wet && lowest.is_some_and(|l| r.level > l) && under(&is_wet).is_none(),
            over: match wet {
                true => under(&|b: &Plan| p.services.dry.iter().any(|d| d == b.usage)),
                false => None,
            },
        });
    }
    out
}

/// What `check` says about services; `origins` is the source position of each element.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    warnings_on(p, &rooms(p, g), origins)
}

/// [`warnings`] on rooms already looked at.
pub fn warnings_on(p: &Project, rooms: &[Room], origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut warn = |i: usize, code: &'static str, msg: String, hint: &str| {
        let (f, l, c) = origins.get(i).cloned().unwrap_or_default();
        out.push(Diagnostic::warning(f, l, c, code, msg).with_hint(hint));
    };
    // a medium no shaft has is one cause, however many rooms need it
    let (mut absent, mut first, mut n) = (Vec::<&str>::new(), None, 0);
    for r in rooms {
        let mut hit = false;
        for l in &r.links {
            let has = |s: &bimowl_core::model::Shaft| s.media.contains(&l.medium);
            if !p.shafts.iter().any(has) {
                hit = true;
                if !absent.contains(&l.medium.as_str()) {
                    absent.push(&l.medium);
                }
            }
        }
        if hit {
            first = first.or(Some(r.element));
            n += 1;
        }
    }
    if let Some(i) = first {
        let msg = match n {
            1 => format!(
                "no shaft for {}: {} needs it",
                absent.join(", "),
                p.elements[i].id()
            ),
            _ => format!(
                "no shaft for {}: {n} rooms need it, first {}",
                absent.join(", "),
                p.elements[i].id()
            ),
        };
        let hint = format!(
            "e.g. shaft riser within <region> levels {}..{} for {}",
            p.levels.first().map_or("", |l| &l.name),
            p.levels.last().map_or("", |l| &l.name),
            absent.join(", ")
        );
        warn(i, "W0530", msg, &hint);
    }
    for r in rooms {
        let e = &p.elements[r.element];
        let none: Vec<&str> = r
            .links
            .iter()
            .filter(|l| l.shaft.is_none() && !absent.contains(&l.medium.as_str()))
            .map(|l| l.medium.as_str())
            .collect();
        let far: Vec<&Link> = r.links.iter().filter(|l| l.too_far()).collect();
        if !none.is_empty() {
            let msg = format!(
                "no shaft for {} on {}: {} needs it",
                none.join(", "),
                e.level,
                e.id()
            );
            let hint = "extend the `levels` of a shaft";
            warn(r.element, "W0530", msg, hint);
        } else if let Some(((s, d), max)) = far
            .iter()
            .filter_map(|l| l.shaft.zip(l.max))
            .max_by(|a, b| (a.0.1 - a.1).total_cmp(&(b.0.1 - b.1)))
        {
            let media: Vec<&str> = far.iter().map(|l| l.medium.as_str()).collect();
            let msg = format!(
                "{} is {d:.0} mm from {}, the nearest shaft for {} (max {max:.0})",
                e.id(),
                p.shafts[s].name,
                media.join(", ")
            );
            let hint = "move the room or add a shaft beside it";
            warn(r.element, "W0530", msg, hint);
        }
        if let Some(under) = r.over {
            let msg = format!("wet room {} lies over {}", e.id(), p.elements[under].id());
            let hint = "put wet rooms over wet rooms, corridors or storage";
            warn(r.element, "W0531", msg, hint);
        }
    }
    out
}

/// Shortest distance between two outlines; 0 where they touch or overlap.
pub fn distance(a: &[Point2], b: &[Point2]) -> Mm {
    if a.iter().any(|q| inside(*q, b)) || b.iter().any(|q| inside(*q, a)) {
        return 0.0;
    }
    let sides = |v: &[Point2]| -> Vec<(Point2, Point2)> {
        (0..v.len()).map(|i| (v[i], v[(i + 1) % v.len()])).collect()
    };
    let mut d = f64::MAX;
    for (p, q) in sides(a) {
        for (r, s) in sides(b) {
            let turn = |a: Point2, b: Point2, c: Point2| {
                (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
            };
            if turn(p, q, r) * turn(p, q, s) < 0.0 && turn(r, s, p) * turn(r, s, q) < 0.0 {
                return 0.0;
            }
            for x in [to(p, r, s), to(q, r, s), to(r, p, q), to(s, p, q)] {
                d = d.min(x);
            }
        }
    }
    d
}

/// Distance of a point to a stretch of a line.
fn to(q: Point2, a: Point2, b: Point2) -> Mm {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    let t = match l2 > 0.0 {
        true => (((q.x - a.x) * dx + (q.y - a.y) * dy) / l2).clamp(0.0, 1.0),
        false => 0.0,
    };
    (a.x + t * dx - q.x).hypot(a.y + t * dy - q.y)
}

/// Area (mm²) two outlines have in common: the signed triangles from a corner of each, clipped
/// in pairs. Right for any simple polygon.
pub fn shared(a: &[Point2], b: &[Point2]) -> f64 {
    let fan = |v: &[Point2]| -> Vec<([Point2; 3], f64)> {
        let v = v.to_vec();
        (1..v.len().saturating_sub(1))
            .map(|i| {
                let (o, p, q) = (v[0], v[i], v[i + 1]);
                match area(&[o, p, q]) {
                    s if s < 0.0 => ([o, q, p], -1.0),
                    _ => ([o, p, q], 1.0),
                }
            })
            .collect()
    };
    let others = fan(b);
    let mut sum = 0.0;
    for (t, s) in fan(a) {
        for (u, r) in &others {
            let mut poly = t.to_vec();
            for k in 0..3 {
                poly = left_of(&poly, u[k], u[(k + 1) % 3]);
            }
            sum += s * r * area(&poly);
        }
    }
    sum.abs()
}

fn area(v: &[Point2]) -> f64 {
    let n = v.len();
    let two: f64 = (0..n)
        .map(|i| (v[i], v[(i + 1) % n]))
        .map(|(p, q)| p.x * q.y - q.x * p.y)
        .sum();
    two / 2.0
}

/// The part of a convex polygon on the left of the line from `a` to `b`.
fn left_of(v: &[Point2], a: Point2, b: Point2) -> Vec<Point2> {
    let side = |p: Point2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    let mut out = Vec::new();
    for i in 0..v.len() {
        let (p, q) = (v[i], v[(i + 1) % v.len()]);
        let (s, t) = (side(p), side(q));
        if s >= 0.0 {
            out.push(p);
        }
        if (s > 0.0 && t < 0.0) || (s < 0.0 && t > 0.0) {
            let k = s / (s - t);
            out.push(Point2::new(p.x + k * (q.x - p.x), p.y + k * (q.y - p.y)));
        }
    }
    out
}

#[cfg(test)]
mod tests;
