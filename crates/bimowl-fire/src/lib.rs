// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Fire a building is planned for: whether the types of its walls, floors, doors and structure say to
//! hold as long as the rules of the model ask, by what they lie between. How long a type holds is what
//! its maker had tested (`fire EI 60 by "…"`), never worked out here; that a design meets the law is
//! for those who sign it (D-009).

mod parts;
mod stairs;

pub use stairs::{Stairs, stairs};

pub use parts::{Compartment, Join, Why, asked, asked_of, compartments, open_between};

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{Fire, Kind, PartRule, Project};
use bimowl_geom::Geometry;
use bimowl_qto::Takeoff;
use bimowl_sides::Side;
use bimowl_sides::rules::Fault;

/// Too little of what a `rule … fire` asks, or nothing.
fn faults<'a>(p: &'a Project, g: &Geometry, t: &Takeoff) -> Vec<Fault<'a, Fire>> {
    let has = |key: &(Kind, String)| p.types.fire.get(key);
    bimowl_sides::rules::faults(p, g, t, &p.fires, |key, least| {
        has(key).is_some_and(|f| f.meets(least))
    })
}

/// Doors and windows between rooms in walls that hold, yet hold less themselves, and all that a rule
/// finds too weak: what a plan shows in red.
pub fn weak(p: &Project, g: &Geometry, t: &Takeoff) -> Vec<usize> {
    let mut all: Vec<usize> = (faults(p, g, t).into_iter())
        .flat_map(|f| f.elements)
        .collect();
    let least = asked(p);
    let holds = |i: usize| {
        let e = &p.elements[i];
        let own = e.type_name().map(|t| (e.kind(), t.to_string()));
        let own = own.and_then(|k| p.types.fire.get(&k));
        own.is_some_and(|f| f.meets(&asked_of(e.kind(), &least)))
    };
    for x in bimowl_sides::pieces(p, g, t) {
        let rooms = x.sides.iter().all(|s| matches!(s, Side::Room(_)));
        if rooms && x.host.is_some_and(holds) && !holds(x.element) {
            all.push(x.element);
        }
    }
    all.sort_unstable();
    all.dedup();
    all
}

/// A pack asks for minutes and no type has any: nothing to judge yet.
fn unsaid(p: &Project) -> bool {
    let pack = |r: &PartRule<Fire>| p.by(&r.measure(), "").contains(", rules ");
    p.types.fire.is_empty() && !p.fires.is_empty() && p.fires.iter().all(pack)
}

/// A line that says so; no warning, for an early design has none.
pub fn note(p: &Project) -> Option<String> {
    let r = p.fires.first().filter(|_| unsaid(p))?;
    Some(format!(
        "note: rules of fire not judged, no type says how long it holds: `type {} … fire {} by \"…\"`",
        r.kind, r.least
    ))
}

/// W0609: a type says to hold less than a `rule … fire` asks where it stands, or nothing; once for each
/// rule and type.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    if p.fires.is_empty()
        && p.compartments.iter().all(|r| r.of == "fire")
        && p.exits.iter().all(|r| r.of != "protected")
        || unsaid(p)
    {
        return Vec::new();
    }
    let t = bimowl_qto::takeoff(p, g);
    let one = |f: Fault<Fire>| {
        let (file, line, col) = origins.get(*f.elements.first()?)?;
        let (kind, ty) = (f.rule.kind, &f.type_name);
        let said = match p.types.fire.get(&(kind, ty.clone())) {
            Some(x) => format!("holds {x}"),
            None => "says no fire".into(),
        };
        let (place, n) = (f.place(), f.which(p));
        let least = &f.rule.least;
        let by = p.by(&f.rule.measure(), ty);
        let msg = format!("{kind} {ty}{place} {said} (min {least}{by}): {n}");
        let hint = format!(
            "`type {kind} {ty} … fire {least} by \"…\"` if a test of its maker says so, or a type that holds so long there"
        );
        Some(Diagnostic::warning(file, *line, *col, "W0609", msg).with_hint(&hint))
    };
    let mut out: Vec<Diagnostic> = faults(p, g, &t).into_iter().filter_map(one).collect();
    out.extend(large(p, g, &t, origins));
    out.extend(stairs::warnings(p, g, &t, origins));
    out
}

/// W0610: a compartment larger or over more levels than a `rule compartment` lets it be.
fn large(
    p: &Project,
    g: &Geometry,
    t: &Takeoff,
    origins: &[(String, u32, u32)],
) -> Vec<Diagnostic> {
    let rules = || p.compartments.iter().filter(|r| r.of != "fire");
    if rules().next().is_none() {
        return Vec::new();
    }
    let asked = asked(p);
    let mut out = Vec::new();
    for c in compartments(p, g, t, &asked) {
        let uses = c.uses(p, t);
        for r in rules() {
            let own = uses.iter().find(|u| r.uses.contains(u));
            if !r.uses.is_empty() && own.is_none() {
                continue;
            }
            let has = match r.of {
                "area" => c.area,
                _ => c.levels.len() as f64,
            };
            if has <= r.max + 1e-6 {
                continue;
            }
            let Some((file, line, col)) = c.rooms.first().and_then(|i| origins.get(*i)) else {
                continue;
            };
            let by = p.by(&format!("compartment {}", r.of), own.map_or("", |u| u));
            let what = match r.of {
                "area" => format!("is {has:.0} m2 (max {}{by})", r.max),
                _ => format!("runs over {has} levels (max {}{by})", r.max),
            };
            let first = p.elements[c.rooms[0]].id();
            let msg = format!(
                "the compartment of {first} with {} rooms {what}",
                c.rooms.len()
            );
            let why = c.why(p);
            let hint = match why.is_empty() {
                true => "part the room".into(),
                false => format!(
                    "no {asked} between its rooms: {}; `bimowl fire` tells all",
                    why[..why.len().min(2)].join("; ")
                ),
            };
            out.push(Diagnostic::warning(file, *line, *col, "W0610", msg).with_hint(&hint));
        }
    }
    out
}

#[cfg(test)]
mod tests;
