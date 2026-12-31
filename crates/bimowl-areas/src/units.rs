// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What one can own by itself (homes, and what `unit` lines name) with its areas, its part of what is
//! common, and its part of the land. The parts add up to all that is built.

use crate::{Level, What};
use bimowl_core::model::{ElementData, Project, ShareBy, UnitLine};
use bimowl_geom::Geometry;
use bimowl_homes::{Home, Size, nets};

/// Areas in m².
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Unit {
    /// `L01/flat-1`.
    pub id: String,
    /// `home`, or the use of its room.
    pub usage: String,
    pub net: f64,
    pub gross: f64,
    /// Balconies and terraces of its own.
    pub open: f64,
    /// Rooms elsewhere that go with it, net and gross.
    pub with: (f64, f64),
    /// Its part of what is common, by its [`Unit::total`].
    pub common: f64,
    /// Its part of the land, of `Project::shares`; 0 without such a line.
    pub share: u32,
}

impl Unit {
    /// Gross with balconies and what goes with it.
    pub fn total(&self) -> f64 {
        self.gross + self.open + self.with.1
    }

    /// All of that and its part of what is common.
    pub fn all(&self) -> f64 {
        self.total() + self.common
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Units {
    pub list: Vec<Unit>,
    /// What is built and nobody's own: stairs, halls, shafts, plant, what no room names.
    pub common: f64,
}

/// The line that makes a room a unit, or names a home.
fn line<'a>(p: &'a Project, name: &str, levels: &[String]) -> Option<&'a UnitLine> {
    p.units.iter().find(|u| {
        (u.levels.is_empty() || u.levels.iter().any(|l| levels.contains(l)))
            && u.names.iter().any(|n| {
                let rest = name.strip_prefix(n.as_str());
                rest.is_some_and(|r| r.is_empty() || r.starts_with('.'))
            })
    })
}

pub fn units(p: &Project, g: &Geometry, levels: &[Level], homes: &[(Home, Size)]) -> Units {
    let nets = nets(p, g, None);
    let goes = |i: usize| {
        let name = &p.elements[i].name;
        p.units.iter().any(|u| u.with.contains(name))
    };
    // the room elsewhere of a name, net and gross
    let other = |name: &str| -> (f64, f64) {
        let mut all = levels.iter().flat_map(|l| &l.parts);
        let part = all.find(|x| x.room.is_some() && x.name == name);
        part.map_or((0.0, 0.0), |x| {
            let net = x.room.and_then(|i| nets.get(&i));
            (net.copied().unwrap_or(0.0), x.gross)
        })
    };
    let with = |u: Option<&UnitLine>| {
        let all = u.iter().flat_map(|u| &u.with).map(|n| other(n));
        all.fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1))
    };
    let mut list: Vec<Unit> = Vec::new();
    let open: f64 = levels.iter().map(|l| l.open).sum();
    let theirs: f64 = homes.iter().map(|h| h.1.open).sum();
    // what a wall or a column takes of a balcony is in no level
    let scale = if theirs > open { open / theirs } else { 1.0 };
    for (k, (h, s)) in homes.iter().enumerate() {
        let parts = levels.iter().flat_map(|l| &l.parts);
        list.push(Unit {
            id: h.id(),
            usage: "home".into(),
            net: s.net,
            gross: parts.filter(|x| x.home == Some(k)).map(|x| x.gross).sum(),
            open: s.open * scale,
            with: with(line(p, &h.name, &h.levels)),
            ..Unit::default()
        });
    }
    for l in levels {
        for x in l.parts.iter().filter(|x| x.what == What::Room) {
            let Some(i) = x.room.filter(|i| !goes(*i)) else {
                continue;
            };
            let Some(u) = line(p, &x.name, std::slice::from_ref(&l.name)) else {
                continue;
            };
            // rooms of one name before the dot are one unit
            let own = u.names.iter().find(|n| x.name.starts_with(n.as_str()));
            let id = format!("{}/{}", l.name, own.unwrap_or(&x.name));
            let net = nets.get(&i).copied().unwrap_or(0.0);
            match list.iter_mut().find(|y| y.id == id) {
                Some(y) => (y.net, y.gross) = (y.net + net, y.gross + x.gross),
                None => {
                    let usage = match &p.elements[i].data {
                        ElementData::Space(s) => s.usage.clone(),
                        _ => String::new(),
                    };
                    list.push(Unit {
                        id,
                        usage,
                        net,
                        gross: x.gross,
                        with: with(Some(u)),
                        ..Unit::default()
                    });
                }
            }
        }
    }
    // from below, as a deed numbers them
    let rank = |u: &Unit| {
        p.levels
            .iter()
            .position(|l| u.id.split(['.', '/']).next() == Some(&l.name))
    };
    list.sort_by_key(rank);
    let built: f64 = levels.iter().map(Level::built).sum();
    let own: f64 = list.iter().map(Unit::total).sum();
    let common = (built - own).max(0.0);
    for u in &mut list {
        u.common = if own > 0.0 {
            common * u.total() / own
        } else {
            0.0
        };
    }
    if let Some((of, by)) = p.shares {
        let of_one = |u: &Unit| match by {
            ShareBy::Gross => u.total(),
            ShareBy::Net => u.net + u.with.0,
            ShareBy::Equal => 1.0,
        };
        let weights: Vec<f64> = list.iter().map(of_one).collect();
        for (u, n) in list.iter_mut().zip(shared_out(of, &weights)) {
            u.share = n;
        }
    }
    Units { list, common }
}

/// `of` whole parts by weight: rounded down, then one more for those that lost most, the first first. Weights
/// that look the same on paper (to 0.05) are the same.
pub fn shared_out(of: u32, weights: &[f64]) -> Vec<u32> {
    let round: Vec<f64> = weights.iter().map(|w| (w * 10.0).round()).collect();
    let sum: f64 = round.iter().sum();
    if sum <= 0.0 {
        return vec![0; weights.len()];
    }
    let exact: Vec<f64> = round.iter().map(|w| f64::from(of) * w / sum).collect();
    let mut out: Vec<u32> = exact.iter().map(|x| x.floor() as u32).collect();
    let mut order: Vec<usize> = (0..out.len()).collect();
    let lost = |i: usize| exact[i] - exact[i].floor();
    order.sort_by(|a, b| lost(*b).total_cmp(&lost(*a)).then(a.cmp(b)));
    let left = of.saturating_sub(out.iter().sum());
    for i in order.into_iter().take(left as usize) {
        out[i] += 1;
    }
    out
}
