// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The lamps of a building by their type, for the list one orders from.

use crate::rooms;
use bimowl_core::model::{COVE, Lamp, Project};
use bimowl_geom::Geometry;

/// One type of lamp.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// `None`: lights without a type.
    pub name: Option<String>,
    pub lamp: Option<Lamp>,
    pub count: u32,
    /// Of the light in borders, in m.
    pub metres: f64,
    /// Rooms in the order of the model, by their place in `Project::elements`.
    pub rooms: Vec<(usize, u32)>,
}

impl Entry {
    /// Pieces, or metres of a line.
    pub fn many(&self) -> f64 {
        f64::from(self.count) + self.metres
    }
}

/// All types that hang somewhere, by name, those without one last.
pub fn list(p: &Project, g: &Geometry) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    let mut add = |name: Option<&str>, room: usize, count: u32, metres: f64| {
        let k = out.iter().position(|e| e.name.as_deref() == name);
        let k = k.unwrap_or_else(|| {
            out.push(Entry {
                name: name.map(str::to_string),
                lamp: name.and_then(|n| p.types.lamps.get(n)).copied(),
                count: 0,
                metres: 0.0,
                rooms: Vec::new(),
            });
            out.len() - 1
        });
        let e = &mut out[k];
        e.count += count;
        e.metres += metres;
        match e.rooms.last_mut().filter(|r| r.0 == room) {
            Some(r) => r.1 += count,
            None => e.rooms.push((room, count)),
        }
    };
    for x in &bimowl_points::points(p, g).points {
        if x.sort == "light" && !x.id.ends_with(".cove") {
            let name = bimowl_points::lamp(p, x).map(|l| l.0);
            add(name, x.room, x.count, 0.0);
        }
    }
    if p.types.lamps.contains_key(COVE) {
        for r in rooms(p, g).iter().filter(|r| r.line > 0.0) {
            add(Some(COVE), r.room, 0, r.line);
        }
    }
    out.sort_by(|a, b| (a.name.is_none(), &a.name).cmp(&(b.name.is_none(), &b.name)));
    out
}
