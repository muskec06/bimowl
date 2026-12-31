// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Stairs that are protected: those in a compartment of their own, with nothing in it but rooms of
//! stairs. Lobbies, smoke and the air pressed into a stairwell are not looked at.

use crate::{asked, compartments};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Fire, Kind, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile};
use bimowl_lint::flow;
use bimowl_qto::Takeoff;
use std::collections::{BTreeMap, BTreeSet};

/// A stair of one storey and what keeps it from being protected.
#[derive(Debug, Clone, PartialEq)]
pub struct Stairs {
    /// Its place in `Project::elements`.
    pub stair: usize,
    /// `None`: it is protected.
    pub why: Option<String>,
}

/// Each stair with whether walls, floors and doors of `asked` part it from all other rooms.
pub fn stairs(p: &Project, g: &Geometry, t: &Takeoff, asked: &Fire) -> Vec<Stairs> {
    let all = compartments(p, g, t, asked);
    // rooms by the stair that stands in them
    let mut of: BTreeMap<usize, usize> = BTreeMap::new();
    let mut rooms: BTreeSet<usize> = BTreeSet::new();
    let mut found: Vec<usize> = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Stair(s) = &e.data else {
            continue;
        };
        found.push(i);
        let Some(walk) = p.climb(&e.level, s).map(|c| c.walk) else {
            continue;
        };
        let mid = walk.len() / 2;
        // in the middle of the first run, off its foot
        let q = bimowl_core::model::Point2::new(
            f64::midpoint(walk[0].x, walk[mid].x),
            f64::midpoint(walk[0].y, walk[mid].y),
        );
        for (level, first) in [(&e.level, true), (&s.to_level, false)] {
            let here = p.numbered_on(level).filter(|(k, x)| {
                let ring = g.items[*k].solids.first().map(|s| &s.profile);
                let Some(Profile::Polygon { outer, .. }) = ring else {
                    return false;
                };
                x.kind() == Kind::Space && inside(q, outer)
            });
            for (k, _) in here {
                rooms.insert(k);
                if first {
                    of.insert(i, k);
                }
            }
        }
    }
    let one = |i: usize| {
        let why = match of.get(&i) {
            None => Some("it stands in no room".to_string()),
            Some(r) => all.iter().find(|c| c.rooms.contains(r)).and_then(|c| {
                let other = c.rooms.iter().find(|x| !rooms.contains(x))?;
                Some(format!(
                    "it burns together with {}",
                    p.elements[*other].id()
                ))
            }),
        };
        Stairs { stair: i, why }
    };
    found.into_iter().map(one).collect()
}

/// W0612: a level with fewer protected stairs than `rule exit protected` asks for; levels alike once.
pub(crate) fn warnings(
    p: &Project,
    g: &Geometry,
    t: &Takeoff,
    origins: &[(String, u32, u32)],
) -> Vec<Diagnostic> {
    if p.exits.iter().all(|r| r.of != "protected") {
        return Vec::new();
    }
    let all = stairs(p, g, t, &asked(p));
    let ground = p.ground().map_or(0.0, |l| l.elevation);
    // message without its level, hint, first stair, levels
    let mut out: Vec<(String, String, usize, Vec<&str>)> = Vec::new();
    for l in p.levels.iter().filter(|l| l.elevation != ground) {
        let uses = flow::uses(p, &l.name);
        let own: Vec<&Stairs> = (all.iter())
            .filter(|s| {
                let e = &p.elements[s.stair];
                match &e.data {
                    ElementData::Stair(x) if l.elevation > ground => x.to_level == l.name,
                    _ => e.level == l.name,
                }
            })
            .collect();
        let persons: f64 = (p.numbered_on(&l.name))
            .filter_map(|(i, e)| match &e.data {
                ElementData::Space(s) => bimowl_lint::people::persons(p, g, i, &s.usage),
                _ => None,
            })
            .sum();
        let Some((min, by)) = flow::rule(p, "protected", &uses, persons) else {
            continue;
        };
        let good = own.iter().filter(|s| s.why.is_none()).count();
        let Some(bad) = own.iter().find(|s| s.why.is_some()) else {
            continue;
        };
        if uses.is_empty() || good as f64 >= min {
            continue;
        }
        let msg = format!(
            "{good} of {} stairs protected (min {min}{by}): {} not",
            own.len(),
            p.elements[bad.stair].name
        );
        match out.iter_mut().find(|x| x.0 == msg) {
            Some(x) => x.3.push(&l.name),
            None => {
                let why = bad.why.clone().unwrap_or_default();
                let hint = format!(
                    "{why}: `space stairwell` between walls and doors that hold {}",
                    asked(p)
                );
                out.push((msg, hint, bad.stair, vec![&l.name]));
            }
        }
    }
    let one = |(msg, hint, at, on): (String, String, usize, Vec<&str>)| {
        let (file, line, col) = origins.get(at)?;
        let more = match on.len() {
            1 => String::new(),
            n => format!(" (x{n})"),
        };
        let msg = format!("{}: {msg}{more}", on[0]);
        Some(Diagnostic::warning(file, *line, *col, "W0612", msg).with_hint(&hint))
    };
    out.into_iter().filter_map(one).collect()
}
