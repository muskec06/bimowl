// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The air from outside that a house is given by ducts, and what it takes to bring it to the warmth of
//! the rooms. By the `demand … air` lines: what is brought to rooms for people, and what is taken out of
//! rooms one washes or cooks in. What goes out has come in, so the larger of both is warmed. A first
//! estimate (D-009): no moisture, no heat that a fan adds.
//!
//! - W0624 units that move less air than their rooms are brought

use crate::{Room, Take};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{Element, ElementData, Kind, Project};
use bimowl_geom::Geometry;
use std::collections::BTreeMap;

/// What air is called in `demand … air`, `shaft … for` and `type duct … medium`.
const AIR: &str = "air";
/// The shape of a unit that brings it.
const UNIT: &str = "air-unit";
/// What warms a cubic metre of air by a degree, in Wh.
const HEAT_OF_AIR: f64 = 0.34;
/// Uses whose air goes out; a use with a `rule room extract` is one too.
const OUT: [&str; 7] = [
    "bath", "shower", "ensuite", "wc", "toilet", "kitchen", "laundry",
];

/// Air that ducts bring and take, in m³ an hour.
#[derive(Debug, Clone, PartialEq)]
pub struct Fresh {
    /// Rooms it is brought to (places in `Project::elements`) and how much.
    pub rooms: Vec<(usize, f64)>,
    /// Taken out of the others.
    pub out: f64,
    /// The pieces `air-unit` of the model (places in `Project::elements`).
    pub units: Vec<usize>,
    /// m³ an hour they move together; `None` where one does not say.
    pub moves: Option<f64>,
    /// The share of heat they get back from what goes out through them.
    pub back: f64,
}

impl Fresh {
    /// Brought to all rooms.
    pub fn brought(&self) -> f64 {
        self.rooms.iter().map(|r| r.1).sum()
    }

    /// From outside: what goes out has come in.
    pub fn outside(&self) -> f64 {
        self.brought().max(self.out)
    }

    /// W that bring it from `at` to `inside` °C; cooling where it is hotter outside. As much goes back
    /// through the units as they bring; what fans take out besides gives nothing back.
    pub fn watts(&self, at: f64, inside: f64) -> f64 {
        (self.outside() - self.brought() * self.back) * HEAT_OF_AIR * (inside - at).abs()
    }

    /// m³ an hour that are brought beyond what the units move.
    pub fn short(&self) -> Option<f64> {
        let short = self.brought() - self.moves?;
        (short > 0.5).then_some(short)
    }

    /// The share that goes to some of the rooms.
    pub fn share(&self, of: impl Fn(usize) -> bool) -> f64 {
        let here: f64 = self.rooms.iter().filter(|r| of(r.0)).map(|r| r.1).sum();
        here / self.brought().max(1e-9)
    }
}

/// `None` where no room is brought air: a demand alone is none, a shaft for air within reach or a duct
/// into the room makes it one. `rooms` and `takes` are those of this crate.
pub fn fresh(p: &Project, g: &Geometry, rooms: &[Room], takes: &[Take]) -> Option<Fresh> {
    let mut all = Fresh {
        rooms: Vec::new(),
        out: 0.0,
        units: Vec::new(),
        moves: None,
        back: 0.0,
    };
    for t in takes.iter().filter(|t| t.of == AIR && t.amount > 0.0) {
        let ElementData::Space(s) = &p.elements[t.room].data else {
            continue;
        };
        let links = rooms.iter().filter(|r| r.element == t.room);
        let mut links = links.flat_map(|r| &r.links).filter(|l| l.medium == AIR);
        let by_shaft = links.any(|l| l.shaft.is_some() && !l.too_far());
        if !by_shaft && crate::flows(p, g, std::slice::from_ref(t)).is_empty() {
            continue;
        }
        if OUT.contains(&s.usage.as_str()) || p.least("extract", &s.usage).is_some() {
            all.out += t.amount;
        } else {
            all.rooms.push((t.room, t.amount));
        }
    }
    if all.rooms.is_empty() {
        return None;
    }
    let is = |e: &Element| {
        let t = e.type_name().filter(|_| e.kind() == Kind::Piece);
        t.and_then(|t| p.types.piece(t))
            .is_some_and(|t| t.shape == UNIT)
    };
    let each = p.elements.iter().enumerate().filter(|(_, e)| is(e));
    all.units = each.map(|(i, _)| i).collect();
    let says = |of: &BTreeMap<String, f64>, i: usize| of.get(p.elements[i].type_name()?).copied();
    let moves: Vec<Option<f64>> = all.units.iter().map(|i| says(&p.types.moves, *i)).collect();
    if !moves.is_empty() {
        all.moves = moves.iter().copied().sum();
    }
    // each counts by the air it moves, alike where one does not say
    let (mut back, mut of) = (0.0, 0.0);
    for (i, m) in all.units.iter().zip(&moves) {
        let m = m.filter(|_| all.moves.is_some()).unwrap_or(1.0);
        back += m * says(&p.types.recovers, *i).unwrap_or(0.0);
        of += m;
    }
    all.back = if of > 0.0 { back / of } else { 0.0 };
    Some(all)
}

/// W0624: units that move less air than their rooms are brought.
pub fn warnings(p: &Project, f: &Fresh, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let (Some(short), Some(moves), Some(first)) = (f.short(), f.moves, f.units.first()) else {
        return Vec::new();
    };
    let (file, line, col) = origins.get(*first).cloned().unwrap_or_default();
    let who = match f.units.len() {
        1 => p.elements[*first].id().to_string(),
        n => format!("{} and {} more", p.elements[*first].id(), n - 1),
    };
    let msg = format!(
        "{who}: {} m3/h are moved, {} are asked for by the rooms it brings air to",
        crate::say(moves),
        crate::say(f.brought())
    );
    let hint = format!(
        "`air {:.0}` on its type, or one more",
        ((moves + short) / 50.0).ceil() * 50.0
    );
    vec![Diagnostic::warning(file, line, col, "W0624", msg).with_hint(hint)]
}
