// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Parking bays beside which a chair has room, and how far it is from them to a lift.

use crate::ground::{Found, ring};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project, Rule};
use bimowl_geom::Geometry;

/// A car 1800 wide and 1500 beside it to turn a chair in: bimowl's own.
pub const WIDTH: Mm = 3300.0;
/// The word of `rule parking count min 2 for chairs`.
const CHAIRS: &str = bimowl_core::model::CHAIRS;

pub struct Bay {
    /// The row it is in, and its number there from 1.
    pub row: usize,
    pub number: usize,
    /// The lift it is nearest to without a bar, and the metres of the way there. None: no way.
    pub lift: Option<(usize, f64)>,
    /// That way.
    pub path: Vec<Point2>,
}

/// How wide a bay for a chair is at least: `rule parking width min 3500 for chairs`.
pub fn wide(p: &Project) -> Mm {
    rule(p, "width").and_then(|r| r.min).unwrap_or(WIDTH)
}

/// Whether a model asks for such bays.
pub(crate) fn asked(p: &Project) -> bool {
    rule(p, "count").is_some() || rule(p, "lift").is_some()
}

fn rule<'a>(p: &'a Project, measure: &str) -> Option<&'a Rule> {
    let own = |r: &&Rule| r.kind == Kind::Parking && r.measure == measure;
    let mut all = p.rules.iter().filter(own);
    all.find(|r| r.types.iter().any(|t| t == CHAIRS))
}

/// The bays wide enough, row by row.
pub(crate) fn bays(p: &Project, g: &Geometry, found: &Found) -> Vec<Bay> {
    let need = wide(p);
    let mut out = Vec::new();
    for (l, level) in p.levels.iter().enumerate() {
        let here = || p.numbered_on(&level.name);
        let rows: Vec<(usize, Mm)> = here()
            .filter_map(|(i, e)| match &e.data {
                ElementData::Parking(x) => Some((i, x.bay.0)),
                _ => None,
            })
            .collect();
        if !rows.iter().any(|r| r.1 >= need - 1.0) {
            continue;
        }
        let all: Vec<(usize, usize, Vec<Point2>)> = (rows.iter())
            .flat_map(|(i, _)| {
                let bays = g.items[*i].solids.iter().enumerate();
                bays.map(|(k, s)| (*i, k, ring(&s.profile)))
            })
            .collect();
        let mut shut: Vec<Vec<Point2>> = all.iter().map(|b| b.2.clone()).collect();
        for (e, it) in p.elements.iter().zip(&g.items) {
            let ElementData::Ramp(x) = &e.data else {
                continue;
            };
            if x.people.is_none() && (e.level == level.name || x.to_level == level.name) {
                shut.extend(it.slope.as_ref().map(|s| s.outline()));
            }
        }
        for (k, (row, n, own)) in all.iter().enumerate() {
            if rows.iter().any(|r| r.0 == *row && r.1 >= need - 1.0) {
                let way = found.to_lift(l, own, (&shut, k));
                out.push(Bay {
                    row: *row,
                    number: n + 1,
                    lift: way.as_ref().map(|w| (w.0, w.1)),
                    path: way.map_or(Vec::new(), |w| w.2),
                });
            }
        }
    }
    out
}

/// W0631: fewer bays for chairs than asked, or none of them near enough to a lift.
pub(crate) fn short(p: &Project, bays: &[Bay], origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let (count, far) = (rule(p, "count"), rule(p, "lift"));
    let first = || {
        let mut rows = p.elements.iter();
        rows.position(|e| e.kind() == Kind::Parking)
    };
    let mut out = Vec::new();
    let mut warn = |at: usize, msg: String, hint: String| {
        if let Some((file, line, col)) = origins.get(at) {
            out.push(Diagnostic::warning(file, *line, *col, "W0631", msg).with_hint(hint));
        }
    };
    let most = far.and_then(|r| r.max);
    let near = |b: &&Bay| most.is_none_or(|m| b.lift.is_some_and(|l| l.1 * 1000.0 <= m + 1.0));
    let good = bays.iter().filter(near).count();
    if let (Some(need), Some(row)) = (count.and_then(|r| r.min), first()) {
        if (good as f64) < need {
            let at = most.map_or(String::new(), |m| {
                format!(" within {:.0} m of a lift", m / 1000.0)
            });
            warn(
                bays.first().map_or(row, |b| b.row),
                format!("bays for a chair{at}: {good}, {need:.0} asked"),
                format!(
                    "a row of its own beside the lift: parking along … size {:.0}x5000",
                    wide(p)
                ),
            );
        }
        return out;
    }
    let mut told = Vec::new();
    for b in bays.iter().filter(|b| !near(b)) {
        if told.contains(&b.row) {
            continue;
        }
        told.push(b.row);
        let (id, m) = (p.elements[b.row].id(), most.unwrap_or(0.0) / 1000.0);
        let (msg, hint) = match b.lift {
            Some((i, way)) => (
                format!(
                    "{way:.1} m from bay {} of {id} to {}, max {m:.0}",
                    b.number,
                    p.elements[i].id()
                ),
                "nearer to the lift",
            ),
            None => (
                format!("no way on wheels from bay {} of {id} to a lift", b.number),
                "a lift that stops here, and a way to it that does not cross a ramp or a bay",
            ),
        };
        warn(b.row, msg, hint.to_string());
    }
    out
}
