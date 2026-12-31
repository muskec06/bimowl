// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What who makes a certificate of energy would measure again: the heated area and volume, and the envelope by
//! where it looks (`bimowl heat --areas`).

use crate::{COLD, Envelope, Facing, Part, looks, need, open};
use bimowl_core::model::{ElementData, Kind, Project};
use bimowl_geom::Geometry;
use bimowl_qto::{Measure, Takeoff};
use std::collections::BTreeMap;

const EIGHTHS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

/// The eighth of the compass, `up` for what looks to the sky.
pub fn compass(to: Facing) -> &'static str {
    match to {
        Facing::Up => "up",
        Facing::To(way) => EIGHTHS[((way + 22.5) / 45.0) as usize % 8],
    }
}

/// One type of one part of the envelope that looks one way.
#[derive(Debug, Clone, PartialEq)]
pub struct Side {
    pub part: Part,
    pub type_name: String,
    /// `N` to `NW`, `up`, `down` or `earth`.
    pub looks: &'static str,
    /// m² from outside, without holes.
    pub area: f64,
    /// m² of glass in it.
    pub glass: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Areas {
    /// m² of heated rooms between walls.
    pub heated: f64,
    /// m³ about over all: floors with their walls times the height of the storey.
    pub volume: f64,
    /// Levels with heated rooms and their height in mm, from below.
    pub storeys: Vec<(String, f64)>,
    pub sides: Vec<Side>,
}

impl Areas {
    pub fn envelope(&self) -> f64 {
        self.sides.iter().map(|s| s.area).sum()
    }
}

/// `net` are m² between walls (`bimowl_homes::nets`).
pub fn areas(
    p: &Project,
    g: &Geometry,
    t: &Takeoff,
    e: &Envelope,
    net: impl Fn(usize) -> f64,
) -> Areas {
    let mut out = Areas::default();
    let warm = need(p, g, e, 0.0, &net);
    out.heated = warm.rooms.iter().map(|n| n.area).sum();
    for l in &p.levels {
        let here = || (warm.rooms.iter()).filter(|n| p.elements[n.room].level == l.name);
        let area: f64 = here().map(|n| n.area).sum();
        if area <= 0.0 {
            continue;
        }
        let high = p.storey_height(&l.name).unwrap_or_else(|| {
            let own = here().map(|n| n.volume / n.area.max(1e-9) * 1000.0);
            own.fold(0.0, f64::max)
        });
        out.storeys.push((l.name.clone(), high));
        let slab: f64 = {
            let rows = t.rows.iter().enumerate();
            rows.filter(|(i, r)| {
                let out = matches!(p.elements.get(*i).map(|x| &x.data), Some(ElementData::Slab(s)) if s.balcony);
                r.kind == Kind::Slab && r.level == l.name && !out
            })
            .filter_map(|(_, r)| r.get(Measure::Area))
            .sum()
        };
        let cold: f64 = (p.elements.iter().enumerate())
            .filter(|(_, x)| x.level == l.name)
            .filter(|(_, x)| {
                let ElementData::Space(s) = &x.data else {
                    return false;
                };
                COLD.contains(&s.usage.as_str()) && !open(&s.usage)
            })
            .map(|(i, _)| net(i))
            .sum();
        // a stair well is a hole in the slab and heated all the same
        let slabs = slab * area / (area + cold) * high / 1000.0;
        let rooms: f64 = here().map(|n| n.volume).sum();
        out.volume += slabs.max(rooms);
    }
    let rows: BTreeMap<String, _> = t.rows.iter().map(|r| (r.id.to_string(), r)).collect();
    let looks = looks(p, g);
    let mut sides: BTreeMap<(Part, &str, usize), (f64, f64)> = BTreeMap::new();
    const REST: [&str; 3] = ["up", "down", "earth"];
    let order = |w: &str| {
        EIGHTHS
            .iter()
            .chain(&REST)
            .position(|x| *x == w)
            .unwrap_or(0)
    };
    for l in &e.lines {
        for (i, _, area) in &l.each {
            let row = rows.get(&p.elements[*i].id().to_string());
            let glass = row.map_or(0.0, |row| {
                let all = row.get(Measure::Area).or(row.get(Measure::NetSideArea));
                row.get(Measure::GlassArea).unwrap_or(0.0) / all.unwrap_or(0.0).max(1e-9)
            });
            let to: Vec<(&str, f64)> = match l.part {
                Part::Roof => vec![("up", 1.0)],
                Part::Over => vec![("down", 1.0)],
                Part::Floor | Part::Buried => vec![("earth", 1.0)],
                _ => (looks(*i).into_iter())
                    .map(|(f, s)| (compass(f), s))
                    .collect(),
            };
            for (w, share) in to {
                let at = sides.entry((l.part, &l.type_name, order(w))).or_default();
                at.0 += area * share;
                at.1 += area * share * glass.min(1.0);
            }
        }
    }
    let word = |k: usize| EIGHTHS.iter().chain(&REST).nth(k).copied().unwrap_or("up");
    out.sides = (sides.into_iter())
        .filter(|(_, m)| m.0 > 0.005)
        .map(|((part, name, k), (area, glass))| Side {
            part,
            type_name: name.to_string(),
            looks: word(k),
            area,
            glass,
        })
        .collect();
    out
}
