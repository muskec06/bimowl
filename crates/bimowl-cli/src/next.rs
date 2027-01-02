// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The command that does by itself what several messages ask for, named under them: by `check` and
//! `test --final`, one line each.

use crate::load::Model;
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Kind, Project};
use bimowl_geom::{Geometry, Profile};
use std::collections::BTreeSet;

/// One slim type is changed as fast by hand.
const SLIM: usize = 2;
/// So many messages on the rows of a level, and it is better laid out anew.
const CARS: usize = 3;
/// A floor under the ground smaller than this is a cellar (mm2).
const PARK: f64 = 300e6;

pub fn notes(path: &str, p: &Project, g: &Geometry, m: &Model, all: &[Diagnostic]) -> Vec<String> {
    let mut out = vec![];
    if let Some(core) = empty_core(p, m) {
        out.push(format!(
            "try: `bimowl core {path} {core} --write` puts stair, lift and lobby into the empty region {core}"
        ));
    }
    let lines = |codes: &[&str]| -> BTreeSet<(&str, u32)> {
        let of = all.iter().filter(|d| codes.contains(&d.code));
        of.map(|d| (d.file.as_str(), d.line)).collect()
    };
    // messages on a line of a template are of each level it makes: where the rows are tells it
    let bad = lines(&["W0522", "W0523", "W0624", "W0625"]);
    let rows = |l: &str| {
        let on = p
            .elements
            .iter()
            .zip(&m.origins)
            .filter(|(e, _)| e.level == l);
        let on = on.filter(|(e, o)| {
            matches!(e.kind(), Kind::Parking | Kind::Ramp) && bad.contains(&(o.0.as_str(), o.1))
        });
        on.count()
    };
    let area = |l: &str, of: Kind| -> f64 {
        let on = (g.items.iter()).filter(|i| i.kind == of && i.id.level() == l);
        on.flat_map(|i| &i.solids)
            .map(|s| match &s.profile {
                q @ Profile::Polygon { .. } => q.area(),
                Profile::Circle { .. } => 0.0,
            })
            .sum()
    };
    let floor = |l: &str| area(l, Kind::Slab);
    // no bays there, and a ramp for cars that leads to it, or most of it in no room
    let bare = |l: &str| {
        let rows = p.elements_on(l).any(|e| e.kind() == Kind::Parking);
        let ramp = p.elements.iter().any(|e| match &e.data {
            ElementData::Ramp(r) => r.people.is_none() && (e.level == l || r.to_level == l),
            _ => false,
        });
        !rows && (ramp || 2.0 * area(l, Kind::Space) < floor(l))
    };
    let (ground, _) = p.earth_ends();
    for l in p.levels.iter().filter(|l| l.elevation < ground - 1500.0) {
        let n = &l.name;
        if bare(n) && floor(n) >= PARK {
            out.push(format!(
                "try: `bimowl cars {path} --lay {n} --write` lays out bays on {n}, and a ramp where none leads there"
            ));
        } else if rows(n) >= CARS {
            out.push(format!(
                "try: without the `parking` lines of {n}, `bimowl cars {path} --lay {n} --write` lays them out anew between the columns"
            ));
        }
    }
    if lines(&["W0518"]).len() >= SLIM {
        out.push(format!(
            "try: `bimowl structure {path} --mend --write` gives all slim types their sizes at once; bays first, if there are to be any"
        ));
    }
    out
}

/// A region for a core in a building of some storeys that has no stair at all.
fn empty_core(p: &Project, m: &Model) -> Option<String> {
    let has = |k: Kind| p.elements.iter().any(|e| e.kind() == k);
    let floors: BTreeSet<&str> = (p.elements.iter())
        .filter(|e| e.kind() == Kind::Slab)
        .map(|e| e.level.as_str())
        .collect();
    if has(Kind::Stair) || floors.len() < 3 {
        return None;
    }
    m.files.iter().find_map(|(f, _)| {
        let t = std::fs::read_to_string(f).ok()?;
        let mut names = t
            .lines()
            .filter_map(|l| l.strip_prefix("region ")?.split_whitespace().next());
        names
            .find(|n| *n == "core" || n.starts_with("core-"))
            .map(str::to_string)
    })
}
