// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What rooms take by the `demand` lines, what a shaft carries of it and how fast it goes in a
//! run. Everything at once: no diversity, no pressure loss, no value of bimowl's own (D-150).
//!
//! - W0552 a run in which it goes faster than `rule duct speed max` or `rule pipe speed max`

use crate::{Room, SHARED};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Kind, Per, Project, Section, unit};
use bimowl_geom::poly::shared;
use bimowl_geom::{Geometry, Profile, runs};

/// What a room takes of one medium, or how many of a device it has.
#[derive(Debug, Clone, PartialEq)]
pub struct Take {
    /// Index in `Project::elements`.
    pub room: usize,
    pub of: String,
    pub amount: f64,
}

/// What goes through a run.
#[derive(Debug, Clone, PartialEq)]
pub struct Flow {
    /// Index in `Project::elements`.
    pub run: usize,
    /// In the unit of its medium.
    pub amount: f64,
    /// In m/s, for ducts and pipes.
    pub speed: Option<f64>,
    /// What the rules allow.
    pub max: Option<f64>,
}

/// Every room and what it takes, in the order of the model and of the lines.
pub fn takes(p: &Project, g: &Geometry) -> Vec<Take> {
    let mut out: Vec<Take> = Vec::new();
    if p.demand.is_empty() {
        return out;
    }
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        if s.massing {
            continue;
        }
        let from = out.len();
        for d in p.demand.iter().filter(|d| d.uses.contains(&s.usage)) {
            let area = match g.items[i].solids.first().map(|s| &s.profile) {
                Some(Profile::Polygon { outer, .. }) => shared(outer, outer) / 1e6,
                _ => 0.0,
            };
            let n = match &d.per {
                Per::Room => 1.0,
                Per::Area => area,
                Per::Person => p.persons(&s.usage, area).unwrap_or(0.0),
                Per::Piece(shape) => {
                    let is = |x: &&bimowl_core::model::Element| match &x.data {
                        ElementData::Piece(y) => {
                            let t = p.types.piece(&y.piece_type);
                            let same = t.is_some_and(|t| t.shape == shape);
                            same && x.level == e.level && y.room == e.name
                        }
                        _ => false,
                    };
                    p.elements.iter().filter(is).count() as f64
                }
            };
            let amount = d.each * n;
            match out[from..].iter_mut().find(|t| t.of == d.medium) {
                Some(t) => t.amount += amount,
                None => out.push(Take {
                    room: i,
                    of: d.medium.clone(),
                    amount,
                }),
            }
        }
        // half a socket is one
        for t in &mut out[from..] {
            if unit(&t.of).is_none() {
                t.amount = (t.amount - 1e-9).ceil().max(0.0);
            }
        }
    }
    out
}

/// What each shaft carries of a medium, by level: shaft, medium, and the amount of every level
/// with rooms on it.
pub type Carried = (usize, String, Vec<(String, f64)>);

pub fn carried(p: &Project, rooms: &[Room], takes: &[Take]) -> Vec<Carried> {
    let mut out: Vec<Carried> = Vec::new();
    for r in rooms {
        for l in &r.links {
            let take = takes
                .iter()
                .find(|t| t.room == r.element && t.of == l.medium);
            let (Some(t), Some((shaft, _))) = (take, l.shaft) else {
                continue;
            };
            let level = &p.elements[r.element].level;
            let at = out.iter().position(|c| c.0 == shaft && c.1 == l.medium);
            let at = at.unwrap_or_else(|| {
                out.push((shaft, l.medium.clone(), Vec::new()));
                out.len() - 1
            });
            match out[at].2.iter_mut().find(|x| x.0 == *level) {
                Some(x) => x.1 += t.amount,
                None => out[at].2.push((level.clone(), t.amount)),
            }
        }
    }
    out.sort_by_key(|c| c.0);
    out
}

/// Ducts, pipes and trays, with what the rooms they come into take.
pub fn flows(p: &Project, g: &Geometry, takes: &[Take]) -> Vec<Flow> {
    let mut out = Vec::new();
    if takes.is_empty() {
        return out;
    }
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Run(r) = &e.data else {
            continue;
        };
        let Some(t) = p.types.run.get(&(r.kind, r.run_type.clone())) else {
            continue;
        };
        let width = t.size().0;
        let plans = runs::plans(&runs::lines(p, r), width);
        let into = |t: &&Take| {
            let Some(Profile::Polygon { outer, .. }) =
                g.items[t.room].solids.first().map(|s| &s.profile)
            else {
                return false;
            };
            let over: f64 = plans.iter().map(|q| shared(q, outer)).sum();
            over > SHARED.min(width * width)
        };
        let here = |t: &&Take| t.of == t_medium(p, i) && p.elements[t.room].level == e.level;
        let amount: f64 = takes
            .iter()
            .filter(here)
            .filter(into)
            .map(|t| t.amount)
            .sum();
        if amount <= 0.0 {
            continue;
        }
        let area = match t.section {
            Section::Rect { width, depth } => width * depth,
            Section::Circle { diameter } => diameter * diameter * std::f64::consts::PI / 4.0,
        } / 1e6;
        // m3/s
        let volume = match unit(&t.medium) {
            Some("m3/h") => Some(amount / 3600.0),
            Some("l/s") => Some(amount / 1000.0),
            _ => None,
        };
        let speed = volume
            .filter(|_| r.kind != Kind::Tray)
            .map(|v| v / area.max(1e-9));
        let rules = || {
            let rules = p.rules.iter();
            rules.filter(|x| x.kind == r.kind && x.measure == "speed")
        };
        let own = rules().find(|x| x.types.contains(&r.run_type));
        let rule = own.or_else(|| rules().find(|x| x.types.is_empty()));
        out.push(Flow {
            run: i,
            amount,
            speed,
            max: rule.and_then(|x| x.max),
        });
    }
    out
}

/// The medium of a run.
fn t_medium(p: &Project, i: usize) -> &str {
    match &p.elements[i].data {
        ElementData::Run(r) => {
            let t = p.types.run.get(&(r.kind, r.run_type.clone()));
            t.map_or("", |t| &t.medium)
        }
        _ => "",
    }
}

/// Runs of a type that are too small, one line for each type: they are changed in one place.
pub fn warnings(p: &Project, flows: &[Flow], origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut worst: Vec<(&Flow, usize)> = Vec::new();
    let key = |f: &Flow| match &p.elements[f.run].data {
        ElementData::Run(r) => (r.kind, r.run_type.as_str()),
        _ => unreachable!("a flow is of a run"),
    };
    let fast = |f: &&Flow| matches!((f.speed, f.max), (Some(v), Some(m)) if v > m + 0.005);
    for f in flows.iter().filter(fast) {
        match worst.iter_mut().find(|w| key(w.0) == key(f)) {
            Some(w) => {
                w.1 += 1;
                if f.speed > w.0.speed {
                    w.0 = f;
                }
            }
            None => worst.push((f, 1)),
        }
    }
    let line = |(f, n): (&Flow, usize)| {
        let (kind, name) = key(f);
        let e = &p.elements[f.run];
        let (v, max) = (f.speed.unwrap_or(0.0), f.max.unwrap_or(0.0));
        let medium = t_medium(p, f.run);
        let msg = format!(
            "{medium} goes at {v:.1} m/s in {} ({kind} {name}, max {max}): {} {}{}",
            e.id(),
            say(f.amount),
            unit(medium).unwrap_or(""),
            match n {
                1 => String::new(),
                n => format!("; {n} runs of the type are too small"),
            }
        );
        let need = f.amount
            / match unit(medium) {
                Some("m3/h") => 3600.0,
                _ => 1000.0,
            }
            / max.max(1e-9);
        let hint = format!(
            "a section of {need:.3} m2 is enough: a larger type, or a second run for some of the rooms"
        );
        let (file, l, c) = origins.get(f.run).cloned().unwrap_or_default();
        Diagnostic::warning(file, l, c, "W0552", msg).with_hint(hint)
    };
    worst.into_iter().map(line).collect()
}

/// An amount as it is read: `12,960`, `4.5`, `0.35`.
pub fn say(v: f64) -> String {
    match v.abs() {
        a if a >= 99.95 => bimowl_core::resolve::thousands(v.round() as usize),
        a if a >= 9.995 => trim(format!("{v:.1}")),
        _ => trim(format!("{v:.2}")),
    }
}

fn trim(s: String) -> String {
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}
