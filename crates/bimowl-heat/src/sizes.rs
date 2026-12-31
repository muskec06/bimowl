// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Radiators that fit what a room needs: which of the types a model has, how many and under which
//! windows, or how long a new one would have to be.

use crate::{Heat, Need};
use bimowl_core::model::{Mm, PieceType, Project};
use bimowl_geom::{Geometry, furniture};

/// More than so many times what a room needs is too much, if it is also so many W.
const MUCH: f64 = 1.5;
const SPARE: f64 = 300.0;
/// Radiators come in steps of 100 mm, from this length on.
const SHORT: Mm = 400.0;
const LONG: Mm = 3000.0;

/// A room whose radiators do not fit, and what would.
#[derive(Debug, Clone, PartialEq)]
pub struct Fit {
    pub room: usize,
    pub has: Option<f64>,
    pub needs: f64,
    /// `R9 under south-1`, `2 of R9 (1,800 W)`, `size 700x100 height 600 (1,134 W)`
    pub would: String,
}

/// W a warm floor leaves to radiators.
fn left(n: &Need) -> f64 {
    n.watts() - n.floor.as_ref().map_or(0.0, crate::Warm::watts)
}

/// Rooms with too little, with much too much, and those with none beside others that have some.
pub fn fits(p: &Project, g: &Geometry, h: &Heat) -> Vec<Fit> {
    if h.rooms.iter().all(|n| n.has.is_none()) {
        return Vec::new();
    }
    let all = h.rooms.iter().filter_map(|n| {
        let needs = left(n);
        let (would, gives) = would(p, g, n)?;
        let off = match n.has {
            None => needs >= SPARE,
            Some(has) if has <= needs * 0.995 => true,
            // no smaller one is no fault
            Some(has) => has > needs * MUCH && has - needs.max(gives) > SPARE,
        };
        off.then_some(Fit {
            room: n.room,
            has: n.has,
            needs,
            would,
        })
    });
    all.collect()
}

/// What would do for a room and how much it gives.
pub(crate) fn would(p: &Project, g: &Geometry, n: &Need) -> Option<(String, f64)> {
    let needs = left(n);
    if needs <= 0.0 {
        return None;
    }
    let mut windows = furniture::windows(p, &g.items, n.room);
    // under the widest first
    windows.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let there = p.pieces_in(n.room).filter_map(|i| {
        let name = p.elements[i].type_name()?;
        p.types.heats(name).map(|w| (name, w.0))
    });
    let there: Vec<(&str, f64)> = there.collect();
    let most = there.len().max(windows.len()).max(1);
    // one under a window is as long as the window at most
    let widest = |k: usize| windows.get(k - 1).map_or(LONG, |w| w.1);
    let own = p.types.pieces.iter().filter_map(|(name, t)| {
        let (watts, _) = p.types.heats(name)?;
        Some((name.as_str(), *t, watts))
    });
    let own: Vec<(&str, PieceType, f64)> = own.collect();
    let mut best: Option<(f64, usize, &str)> = None;
    for k in 1..=most {
        for (name, t, watts) in &own {
            let sum = *watts * k as f64;
            let fits = t.width <= widest(k) + 1.0 || there.iter().any(|x| x.0 == *name);
            if sum >= needs * 0.995 && fits && best.is_none_or(|b| sum < b.0 - 1.0) {
                best = Some((sum, k, name));
            }
        }
    }
    let names: Vec<&str> = windows
        .iter()
        .map(|w| p.elements[w.0].name.as_str())
        .collect();
    let under = |k: usize| match names.get(..k) {
        Some(all) => format!(" under {}", all.join(", ")),
        None => String::new(),
    };
    if let Some((sum, k, name)) = best.filter(|b| b.0 <= needs * MUCH || b.0 - needs <= SPARE) {
        let count = if k > 1 {
            format!("{k} of ")
        } else {
            String::new()
        };
        return Some((format!("{count}{name}{} ({sum:.0} W)", under(k)), sum));
    }
    // a new one of the kind that is there
    let kind = there.first().map(|x| x.0).or(own.first().map(|x| x.0));
    let kind = kind.and_then(|name| Some((p.types.piece(name)?, p.types.heats(name)?.0)));
    // there is one somewhere, or nobody would ask
    let (t, watts) = kind?;
    let (depth, height, each) = (t.depth, t.height, watts / t.width);
    let long = |k: usize| {
        (needs / each / k as f64 / 100.0 - 1e-6)
            .ceil()
            .max(SHORT / 100.0)
            * 100.0
    };
    let k = (1..=most)
        .find(|k| long(*k) <= widest(*k) + 1.0)
        .unwrap_or(most);
    let sum = long(k) * each * k as f64;
    let count = if k > 1 {
        format!("{k} of ")
    } else {
        "one of ".into()
    };
    let would = format!(
        "{count}`shape radiator size {:.0}x{depth:.0} height {height:.0}`{} ({sum:.0} W)",
        long(k),
        under(k)
    );
    Some((would, sum))
}
