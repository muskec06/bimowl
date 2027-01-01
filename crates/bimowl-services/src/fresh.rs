// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The air from outside that a house is given by ducts, and what it takes to bring it to the warmth of
//! the rooms. By the `demand … air` lines: what is brought to rooms for people, and what is taken out of
//! rooms one washes or cooks in. What goes out has come in, so the larger of both is warmed. A first
//! estimate (D-009): no moisture, no heat that a fan adds.

use crate::{Room, Take};
use bimowl_core::model::{ElementData, Project};
use bimowl_geom::Geometry;

/// What air is called in `demand … air`, `shaft … for` and `type duct … medium`.
const AIR: &str = "air";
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

    /// W that bring it from `at` to `inside` °C; cooling where it is hotter outside.
    pub fn watts(&self, at: f64, inside: f64) -> f64 {
        self.outside() * HEAT_OF_AIR * (inside - at).abs()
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
    (!all.rooms.is_empty()).then_some(all)
}
