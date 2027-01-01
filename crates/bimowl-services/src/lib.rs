// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-services: whether every room reaches a shaft with what it `needs`, and what wet rooms
//! lie over. Geometry only: no pipe is drawn or sized here, and no limit is bimowl's own (D-094).
//!
//! - W0530 no shaft with a medium on the level of a room, or one farther than `rule room shaft max`
//! - W0533 a run that comes through the ceiling of a room (`heights`)
//! - W0534 a room lower than `rule room height min`
//! - W0535 a run through a bearing wall
//! - W0532 a run with nothing over it (or no ceiling) to keep close to
//! - W0531 wet room over a room of a use that `rule wet over not` names
//!
//! The distance is the shortest one in plan between the edges of room and shaft, so no pipe can
//! be shorter.

use bimowl_core::math::Exact;
mod fresh;
mod heights;
mod loads;
pub use fresh::{Fresh, fresh, warnings as fresh_warnings};
pub use heights::{Clear, Holes, Top, clear, holes, warnings as height_warnings};
pub use loads::{Carried, Flow, Take, carried, flows, say, takes, warnings as flow_warnings};

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Hang, Mm, Point2, Project};
use bimowl_geom::poly::{inside, shared};
use bimowl_geom::{Geometry, Profile, runs};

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
    let mut out = warnings_on(p, &rooms(p, g), origins);
    out.extend(run_warnings(p, g, origins));
    out
}

/// What is wrong with runs and with the height they leave.
pub fn run_warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = loose_runs(p, g, origins);
    out.extend(heights::warnings(p, g, origins));
    out.extend(loads::warnings(p, &flows(p, g, &takes(p, g)), origins));
    out
}

/// Runs with nothing to keep close to.
pub fn loose_runs(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Run(r) = &e.data else {
            continue;
        };
        let Some(t) = p.types.run.get(&(r.kind, r.run_type.clone())) else {
            continue;
        };
        let plans = runs::plans(&runs::lines(p, r), t.size().0);
        if runs::datum(p, &g.items, &e.level, r, &plans).is_some() {
            continue;
        }
        let (what, hint) = match r.hang {
            Hang::AboveCeiling => (
                "no ceiling",
                "give its rooms one: finish <use> ceiling board drop 400, or hang it `under beams`",
            ),
            _ => (
                "no slab",
                "draw the slab above, or put the run on another level",
            ),
        };
        let msg = format!("{} has {what} over its way", e.id());
        let (f, l, c) = origins.get(i).cloned().unwrap_or_default();
        out.push(Diagnostic::warning(f, l, c, "W0532", msg).with_hint(hint));
    }
    out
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
    (a.x + t * dx - q.x).hypotenuse(a.y + t * dy - q.y)
}

#[cfg(test)]
mod tests;
