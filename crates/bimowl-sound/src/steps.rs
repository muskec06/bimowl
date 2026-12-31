// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Steps on a floor, heard in the room under it, by the simplified method of EN 12354-2 as a German
//! brick makers' book prints it (docs/SOUND.md): the bare floor, less what lies on it, more what goes
//! down by the walls, by the air of the room.

use crate::rooms::Rooms;
use bimowl_core::math::Exact;
use bimowl_core::model::{Kind, Project};
use bimowl_sides::Side;
use std::collections::BTreeMap;

/// A floor between a room where one walks and the room under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// Places in `Project::elements`: where one walks, and the room under it.
    pub rooms: [usize; 2],
    pub element: usize,
    pub type_name: String,
    /// Ln,w of the bare floor.
    pub lnw: Option<i32>,
    /// What lies on it takes away so much, and what it is: the covering of the room, else the type.
    pub takes: Option<(i32, String)>,
    /// What goes down by the walls below; `None` for a light floor, for which this is not known.
    pub walls: Option<f64>,
    /// m³ of the room below.
    pub volume: f64,
}

impl Step {
    /// L'nT,w: how loud it is below; less is better. With a light floor it is this at least.
    pub fn level(&self) -> Option<f64> {
        let takes = self.takes.as_ref().map_or(0, |t| t.0);
        Some(heard(
            f64::from(self.lnw? - takes) + self.walls.unwrap_or(0.0),
            self.volume,
        ))
    }
}

/// `L'nT,w = L'n,w - 10 lg(0.032 V)`: a big room takes more of it.
pub fn heard(level: f64, volume: f64) -> f64 {
    level - 10.0 * (0.032 * volume).decades()
}

/// `K = 0.6 + 5.5 lg(m of the floor / mean m of the walls under it)`, none where the walls are heavier.
pub fn by_walls(floor: f64, walls: f64) -> f64 {
    if walls <= 0.0 || walls > floor {
        return 0.0;
    }
    0.6 + 5.5 * (floor / walls).decades()
}

/// Every room with a room over it, by the loudest floor between the two.
pub(crate) fn steps(p: &Project, of: &Rooms) -> Vec<Step> {
    let mut out: BTreeMap<[usize; 2], Step> = BTreeMap::new();
    for x in &of.pieces {
        let e = &p.elements[x.element];
        let (Kind::Slab, [Side::Room(below), Side::Room(above)]) = (e.kind(), x.sides) else {
            continue;
        };
        let volume = of.volumes.get(&below).copied().unwrap_or(0.0);
        if below == above || volume <= 0.0 {
            continue;
        }
        let type_name = e.type_name().unwrap_or("-").to_string();
        let sound = p.types.sound.get(&(Kind::Slab, type_name.clone()));
        let own = sound.and_then(|s| Some((s.dlw?, format!("slab {type_name}"))));
        let worn = p.worn(&p.elements[above]);
        let worn = worn.and_then(|f| Some((f.takes?, f.floor.clone()?)));
        // of a soft covering on a floating floor only the better counts
        let takes = match (own, worn) {
            (Some(a), Some(b)) => Some(if b.0 > a.0 { b } else { a }),
            (a, b) => a.or(b),
        };
        let lnw = sound.and_then(|s| s.lnw);
        let step = Step {
            rooms: [above, below],
            element: x.element,
            walls: lnw.and_then(|_| of.shell.under(x.element, [below, above])),
            type_name,
            lnw,
            takes,
            volume,
        };
        let loud = |s: &Step| s.level().unwrap_or(f64::INFINITY);
        match out.get_mut(&[above, below]) {
            Some(o) if loud(o) >= loud(&step) => {}
            _ => {
                out.insert([above, below], step);
            }
        }
    }
    out.into_values().collect()
}
