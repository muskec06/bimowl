// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What each room needs on the day heating is sized for (`site cold -12`): what goes out through its
//! share of the envelope, to rooms nobody heats, to the ground and with the air it changes. A first
//! estimate (D-009): no thermal bridges, no heating up after a cold night, rooms that are heated count as
//! equally warm to each other.

use crate::{COLD, Envelope, Line, Part, area, parts_of};
use bimowl_core::model::{ElementData, Point2, Project};
use bimowl_geom::poly::covers;
use bimowl_geom::{Geometry, Item};

/// °C in a room, and in one where people wash; `rule room temperature min 22 for bedroom` goes before.
pub const WARM: f64 = 20.0;
const WASH: f64 = 24.0;
/// Uses where people wash.
pub(crate) const BATHS: [&str; 3] = ["bath", "shower", "ensuite"];
/// °C under a floor and behind a wall in the ground.
pub const GROUND: f64 = 10.0;
/// Volumes of air an hour that a room changes; `rule room air min 1 for kitchen` goes before.
pub const AIR: f64 = 0.5;
/// What warms a cubic metre of air by a degree, in Wh.
const HEAT_OF_AIR: f64 = 0.34;
/// What a room needs, in W.
#[derive(Debug, Clone, PartialEq)]
pub struct Need {
    /// Its place in `Project::elements`.
    pub room: usize,
    /// °C.
    pub inside: f64,
    /// m² between its walls and m³ in it.
    pub area: f64,
    pub volume: f64,
    /// W/K of its share of the envelope.
    pub loss: f64,
    pub outside: f64,
    pub ground: f64,
    /// To rooms nobody heats.
    pub cold: f64,
    pub air: f64,
    changes: f64,
    /// What its radiators give, in W; `None` without one.
    pub has: Option<f64>,
    /// Its warm floor.
    pub floor: Option<crate::Warm>,
    /// What loses most, and how much of it.
    pub most: Option<(Part, String, f64)>,
}

impl Need {
    /// W of radiators and floor together; `None` without either.
    pub fn gives(&self) -> Option<f64> {
        match (self.has, &self.floor) {
            (has, Some(f)) => Some(has.unwrap_or(0.0) + f.watts()),
            (has, None) => has,
        }
    }

    /// Volumes of air an hour.
    pub fn changes(&self) -> f64 {
        self.changes
    }

    pub fn watts(&self) -> f64 {
        self.outside + self.ground + self.cold + self.air
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Heat {
    /// °C outside.
    pub at: f64,
    /// In the order of the model.
    pub rooms: Vec<Need>,
}

impl Heat {
    pub fn watts(&self) -> f64 {
        self.rooms.iter().map(Need::watts).sum()
    }
}

/// Heated rooms with what is left of them (share of the volume) without rooms drawn in them.
fn own(p: &Project, g: &Geometry) -> Vec<(usize, f64)> {
    let warm: Vec<(usize, &[Point2], &Item, f64)> = (p.elements.iter().zip(&g.items))
        .enumerate()
        .filter_map(|(i, (e, it))| {
            let ElementData::Space(s) = &e.data else {
                return None;
            };
            let (ring, _) = parts_of(&it.solids.first()?.profile)?;
            (!COLD.contains(&s.usage.as_str())).then(|| (i, ring, it, area(ring)))
        })
        .collect();
    let low = |it: &Item| it.solids.first().map_or(0.0, |s| s.z0);
    let mut out = Vec::new();
    for (i, ring, it, size) in &warm {
        let mut inner = 0.0;
        for (k, other, there, small) in &warm {
            let same = (low(it) - low(there)).abs() < 1.0;
            let less = *small < size * 0.999 || (*small < size * 1.001 && k > i);
            if k != i && same && less && covers(ring, other) {
                inner += small;
            }
        }
        out.push((*i, (1.0 - inner / size.max(1e-9)).max(0.0)));
    }
    out
}

/// W of the radiators in a room that have a place there.
fn gives(p: &Project, g: &Geometry, room: usize) -> Option<f64> {
    let all = p.pieces_in(room).filter(|i| !g.items[*i].parts.is_empty());
    let each = all.filter_map(|i| Some(p.types.heats(p.elements[i].type_name()?)?.0));
    each.fold(None, |a, w| Some(a.unwrap_or(0.0) + w))
}

/// What the rooms need at `at` °C outside; `net` are m² between walls (`bimowl_homes::nets`).
pub fn need(p: &Project, g: &Geometry, e: &Envelope, at: f64, net: impl Fn(usize) -> f64) -> Heat {
    let usage = |i: usize| match &p.elements[i].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    };
    let mut rooms = Vec::new();
    for (room, left) in own(p, g) {
        let word = usage(room);
        let usual = if BATHS.contains(&word) { WASH } else { WARM };
        let warm = p.least("temperature", word).unwrap_or(usual);
        let air = p.least("air", word).unwrap_or(AIR);
        let volume = g.items[room].net_volume() / 1e9 * left;
        let mut n = Need {
            room,
            inside: warm,
            area: net(room) * left,
            volume,
            loss: 0.0,
            outside: 0.0,
            ground: 0.0,
            cold: 0.0,
            changes: air,
            air: volume * air * HEAT_OF_AIR * (warm - at).max(0.0),
            has: gives(p, g, room),
            floor: crate::warm::of(p, g, room, net(room) * left, warm),
            most: None,
        };
        let share = |l: &Line| l.rooms.iter().find(|r| r.0 == room).map(|r| r.1);
        let most = |n: &mut Need, l: &Line, watts: f64| {
            if n.most.as_ref().is_none_or(|m| m.2 < watts) && watts > 0.0 {
                n.most = Some((l.part, l.type_name.clone(), watts));
            }
        };
        for l in &e.lines {
            let (Some(m2), Ok((u, _))) = (share(l), &l.u) else {
                continue;
            };
            n.loss += m2 * u;
            let ground = matches!(l.part, Part::Floor | Part::Buried);
            let there = if ground { GROUND.max(at) } else { at };
            let watts = m2 * u * (warm - there).max(0.0);
            *(if ground {
                &mut n.ground
            } else {
                &mut n.outside
            }) += watts;
            most(&mut n, l, watts);
        }
        let halfway = f64::midpoint(WARM, at);
        for (all, there) in [(&e.between, halfway), (&e.beside, at)] {
            for l in all {
                let (Some(m2), Ok((u, _))) = (share(l), &l.u) else {
                    continue;
                };
                let watts = m2 * u * (warm - there).max(0.0);
                n.cold += watts;
                most(&mut n, l, watts);
            }
        }
        // the flat round its rooms
        if left > 0.05 || n.outside + n.ground + n.cold > 0.5 {
            rooms.push(n);
        }
    }
    Heat { at, rooms }
}
