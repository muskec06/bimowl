// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Fire a building is planned for: whether the types of its walls, floors, doors and structure say to
//! hold as long as the rules of the model ask, by what they lie between. How long a type holds is what
//! its maker had tested (`fire EI 60 by "…"`), never worked out here; that a design meets the law is
//! for those who sign it (D-009).

mod parts;
mod stairs;

pub use stairs::{Stairs, stairs};

pub use parts::{Compartment, Join, Why, asked, asked_of, compartments};

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, FireRule, Project};
use bimowl_geom::Geometry;
use bimowl_qto::Takeoff;
use bimowl_sides::{Names, Piece, Side};

/// Whether a piece lies between the two things a rule names.
fn lies(p: &Project, names: &Names, sides: [Side; 2], between: &[Vec<String>; 2]) -> bool {
    let [a, b] = between;
    let turned = [sides[1], sides[0]];
    a.iter()
        .flat_map(|a| b.iter().map(move |b| (a, b)))
        .any(|(a, b)| fits(p, names, sides, a, b) || fits(p, names, turned, a, b))
}

fn fits(p: &Project, names: &Names, [x, y]: [Side; 2], a: &str, b: &str) -> bool {
    let usage = |r: usize| match &p.elements[r].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    };
    let is = |side: Side, word: &str| match (side, word) {
        (Side::Out, "outside") => true,
        (Side::Room(r), "home") => names.home(r).is_some(),
        // of what comes below
        (Side::Room(_), "others") => true,
        (Side::Room(r), w) => usage(r) == w,
        _ => false,
    };
    if !is(x, a) || !is(y, b) {
        return false;
    }
    let (Side::Room(r), Side::Room(q)) = (x, y) else {
        return true;
    };
    match (a, b) {
        ("home", "home" | "others") | ("others", "home") => names.home(r) != names.home(q),
        ("others", _) | (_, "others") => usage(r) != usage(q),
        _ => r != q,
    }
}

/// What the rules find: a line of the model, its type and the elements that say too little.
struct Fault<'a> {
    rule: &'a FireRule,
    type_name: String,
    elements: Vec<usize>,
}

fn faults<'a>(p: &'a Project, g: &Geometry, t: &Takeoff) -> Vec<Fault<'a>> {
    let asks = p.fires.iter().any(|r| r.between.is_some());
    let pieces: Vec<Piece> = match asks {
        true => bimowl_sides::pieces(p, g, t),
        false => Vec::new(),
    };
    let names = Names::of(p, g, &bimowl_homes::homes(p, g));
    let mut out: Vec<Fault> = Vec::new();
    for rule in &p.fires {
        let own = out.len();
        let mut say = |i: usize| {
            let e = &p.elements[i];
            let Some(ty) = e.type_name().filter(|_| e.kind() == rule.kind) else {
                return;
            };
            if !rule.types.is_empty() && !rule.types.iter().any(|x| x == ty) {
                return;
            }
            let has = p.types.fire.get(&(rule.kind, ty.to_string()));
            if has.is_some_and(|f| f.meets(&rule.least)) {
                return;
            }
            match out[own..].iter_mut().find(|f| f.type_name == ty) {
                Some(f) if f.elements.contains(&i) => {}
                Some(f) => f.elements.push(i),
                None => out.push(Fault {
                    rule,
                    type_name: ty.to_string(),
                    elements: vec![i],
                }),
            }
        };
        match &rule.between {
            None => (0..p.elements.len()).for_each(say),
            Some(b) => {
                let there = pieces.iter().filter(|x| lies(p, &names, x.sides, b));
                there.for_each(|x| say(x.element));
            }
        }
    }
    out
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
    let pack = |r: &FireRule| p.by(&r.measure(), "").contains(", rules ");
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
    let one = |f: Fault| {
        let (file, line, col) = origins.get(*f.elements.first()?)?;
        let (kind, ty) = (f.rule.kind, &f.type_name);
        let said = match p.types.fire.get(&(kind, ty.clone())) {
            Some(x) => format!("holds {x}"),
            None => "says no fire".into(),
        };
        let place = match &f.rule.between {
            Some([a, b]) => format!(" between {} and {}", a.join(", "), b.join(", ")),
            None => String::new(),
        };
        let n = match f.elements.len() {
            1 => p.elements[f.elements[0]].id().to_string(),
            n => format!("{n}, first {}", p.elements[f.elements[0]].id()),
        };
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
