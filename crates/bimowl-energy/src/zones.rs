// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Rooms, faces between them and what those are made of.

use bimowl_core::model::kin;
use bimowl_core::model::{Kind, Project, density};
use bimowl_geom::Geometry;
use bimowl_heat::{COLD, Envelope, Part, Stuff, known, need, open};
use bimowl_qto::Measure;
use bimowl_sides::{Side, faces};
use std::collections::BTreeMap;

/// Faces smaller than this (m²) are left out.
const LEAST: f64 = 0.05;
/// So are those narrower than this (mm): other programs take corners so near for one.
const NARROW: f64 = 20.0;
/// A hole keeps so far from the edges of its face (mm).
const EDGE: f64 = 10.0;

/// A room.
#[derive(Debug, Clone, PartialEq)]
pub struct Zone {
    /// Its place in `Project::elements`.
    pub room: usize,
    pub id: String,
    pub usage: String,
    /// m² between walls and m³.
    pub area: f64,
    pub volume: f64,
    /// °C it is kept at, and volumes of air an hour; `None`: nobody heats it.
    pub warm: Option<(f64, f64)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beyond {
    /// Another zone, as a place in `Model::zones`.
    Zone(usize),
    Out,
    Earth,
    /// Inside the building in no room: as warm as here.
    Same,
}

/// A flat face of a zone.
#[derive(Debug, Clone, PartialEq)]
pub struct Surface {
    /// One number for both sides of a face, and which this is.
    pub face: (usize, usize),
    pub zone: usize,
    pub beyond: Beyond,
    pub part: Part,
    pub make: usize,
    /// Metres, counter-clockwise as seen from beyond, a wall from its upper left corner.
    pub corners: Vec<[f64; 3]>,
    pub holes: Vec<Hole>,
}

/// A window or door in an outer face.
#[derive(Debug, Clone, PartialEq)]
pub struct Hole {
    pub id: String,
    pub type_name: String,
    /// W/m²K.
    pub u: f64,
    /// Share of the sun that comes through all of it, frame and panes; `None` lets none in.
    pub sun: Option<f64>,
    pub corners: Vec<[f64; 3]>,
}

/// What a wall, floor or roof is made of.
#[derive(Debug, Clone, PartialEq)]
pub struct Make {
    /// `wall W20`
    pub name: String,
    /// From outside to inside, of a slab from the top down.
    pub layers: Vec<Layer>,
    /// W/m²K that its type says, which goes before the layers.
    pub u: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Layer {
    /// Metres, W/mK, kg/m³ and J/kgK.
    Solid {
        name: String,
        thick: f64,
        conducts: f64,
        weighs: f64,
        holds: f64,
    },
    /// Air, or a sheet too thin or too good a conductor to hold warmth: m²K/W.
    Thin { name: String, resists: f64 },
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Model {
    pub zones: Vec<Zone>,
    pub surfaces: Vec<Surface>,
    pub makes: Vec<Make>,
    /// Materials nobody knows: `conducts` is missing.
    pub unknown: Vec<String>,
}

/// J/kgK of a material: usual values of design (ISO 10456).
fn holds(word: &str) -> f64 {
    match kin(word) {
        "timber" | "board" => 1600.0,
        "steel" | "aluminium" | "aluminum" => 450.0,
        "eps" | "xps" => 1450.0,
        "glass" => 750.0,
        "carpet" => 1300.0,
        _ => 1000.0,
    }
}

fn word_of(kind: Kind) -> &'static str {
    if kind == Kind::Slab { "slab" } else { "wall" }
}

fn make(p: &Project, kind: Kind, name: &str, unknown: &mut Vec<String>) -> Make {
    let (material, thickness, layers) = match kind {
        Kind::Slab => match p.types.slab.get(name) {
            Some(t) => (t.material.as_str(), t.thickness, t.layers.as_slice()),
            None => ("concrete", 0.0, [].as_slice()),
        },
        _ => match p.types.wall.get(name) {
            Some(t) => (t.material.as_str(), t.thickness, t.layers.as_slice()),
            None => ("concrete", 0.0, [].as_slice()),
        },
    };
    let mut one = |word: &str, long: f64| {
        let name = format!("{word} {}", (long * 1e4).round() / 10.0);
        let v = match known(p, word) {
            Some(Stuff::Resists(r)) => return Layer::Thin { name, resists: r },
            Some(Stuff::Conducts(v)) => v,
            None => {
                if !unknown.iter().any(|w| w == word) {
                    unknown.push(word.to_string());
                }
                1.0
            }
        };
        if long < 0.003 || v > 10.0 {
            let resists = (long / v).max(0.001);
            return Layer::Thin { name, resists };
        }
        Layer::Solid {
            name,
            thick: long,
            conducts: v,
            weighs: density(word).filter(|x| *x > 0.0).unwrap_or(1500.0),
            holds: holds(word),
        }
    };
    let of: Vec<Layer> = match layers.is_empty() {
        true => vec![one(material, thickness / 1000.0)],
        false => layers
            .iter()
            .map(|l| {
                let word = l.fill.as_deref().unwrap_or(&l.material);
                let mut made = one(word, l.total() / 1000.0);
                // with the studs that stand in it
                if let (Some((studs, _)), Ok(r), Layer::Solid { name, conducts, .. }) =
                    (l.studs(), bimowl_heat::matter::resists(p, l), &mut made)
                {
                    *name = format!("{studs} stud {name}");
                    *conducts = l.total() / 1000.0 / r;
                }
                made
            })
            .collect(),
    };
    Make {
        name: format!("{} {name}", word_of(kind)),
        layers: of,
        u: p.types.u.get(&(kind, name.to_string())).copied(),
    }
}

/// Zones and faces of a model; `net` are m² between walls.
pub fn model(p: &Project, g: &Geometry, e: &Envelope, net: impl Fn(usize) -> f64) -> Model {
    let mut m = Model::default();
    let warm = need(p, g, e, 0.0, &net);
    let usage = |i: usize| match &p.elements[i].data {
        bimowl_core::model::ElementData::Space(s) => s.usage.clone(),
        _ => String::new(),
    };
    let mut at: BTreeMap<usize, usize> = BTreeMap::new();
    let faces = faces(p, g);
    let seen = |r: usize| faces.iter().any(|f| f.sides.contains(&Side::Room(r)));
    for (i, x) in p.elements.iter().enumerate() {
        let word = usage(i);
        if x.kind() != Kind::Space || open(&word) || !seen(i) {
            continue;
        }
        let own = warm.rooms.iter().find(|n| n.room == i);
        if own.is_none() && !COLD.contains(&word.as_str()) {
            continue;
        }
        let volume = g.items[i].net_volume() / 1e9;
        at.insert(i, m.zones.len());
        m.zones.push(Zone {
            room: i,
            id: x.id().to_string(),
            usage: word,
            area: own.map_or_else(|| net(i), |n| n.area),
            volume: own.map_or(volume, |n| n.volume).max(0.1),
            warm: own.map(|n| (n.inside, n.changes())),
        });
    }
    let beyond = |s: Side| match s {
        Side::Room(r) => at.get(&r).map_or(Beyond::Out, |z| Beyond::Zone(*z)),
        Side::None => Beyond::Same,
        Side::Earth => Beyond::Earth,
        Side::Out => Beyond::Out,
    };
    let rows = bimowl_qto::takeoff(p, g).rows;
    let rows: BTreeMap<String, _> = rows.iter().map(|r| (r.id.to_string(), r)).collect();
    let glass = |i: usize| {
        let row = rows.get(&p.elements[i].id().to_string())?;
        let all = row.get(Measure::Area).or(row.get(Measure::NetSideArea))?;
        Some((row.get(Measure::GlassArea)? / all.max(1e-9)).min(1.0)).filter(|x| *x > 0.0)
    };
    let hole = |i: usize, part: Part, corners: Vec<[f64; 3]>| {
        let name = p.elements[i].type_name().unwrap_or_default().to_string();
        let own = p.types.passes.get(&(part.kind(), name.clone())).copied();
        Hole {
            id: p.elements[i].id().to_string(),
            u: bimowl_heat::u(p, part, &name).map_or(1.8, |u| u.0),
            sun: glass(i).map(|x| x * own.unwrap_or(bimowl_heat::assumed::PASSES)),
            type_name: name,
            corners,
        }
    };
    for (k, f) in faces.iter().enumerate() {
        let x = &p.elements[f.element];
        if f.host.is_some()
            || f.area() < LEAST
            || f.narrowest() < NARROW
            || f.sides[0] == f.sides[1]
        {
            continue;
        }
        let kind = x.kind();
        let name = x.type_name().unwrap_or_default();
        let curtain = p.types.wall.get(name).filter(|_| kind == Kind::Wall);
        let curtain = curtain.and_then(|t| t.curtain.as_ref());
        if curtain.is_some_and(|c| c.blades.is_some()) {
            continue;
        }
        let both = f.sides.map(beyond);
        for side in 0..2 {
            let Beyond::Zone(zone) = both[side] else {
                continue;
            };
            let there = both[1 - side];
            let part = match (kind, side, there) {
                (Kind::Slab, 0, _) => Part::Roof,
                (Kind::Slab, _, Beyond::Out) => Part::Over,
                (Kind::Slab, ..) => Part::Floor,
                (_, _, Beyond::Earth) => Part::Buried,
                _ => Part::Wall,
            };
            let title = format!("{} {name}", word_of(kind));
            let of = m.makes.iter().position(|y| y.name == title);
            let of = of.unwrap_or_else(|| {
                let one = make(p, kind, name, &mut m.unknown);
                m.makes.push(one);
                m.makes.len() - 1
            });
            let turn = |v: &[[f64; 3]]| -> Vec<[f64; 3]> {
                let v = v.iter().map(|q| q.map(|c| c / 1000.0));
                match side {
                    1 => v.collect(),
                    _ => v.rev().collect(),
                }
            };
            let mut holes = Vec::new();
            if there == Beyond::Out {
                let within = faces.iter().filter(|h| h.host == Some(k));
                for h in within {
                    let part = match p.elements[h.element].kind() {
                        Kind::Door => Part::Door,
                        _ => Part::Window,
                    };
                    holes.push(hole(h.element, part, turn(&h.corners)));
                }
                if curtain.is_some() && holes.is_empty() {
                    holes.push(hole(f.element, Part::Glass, turn(&f.within(EDGE))));
                }
            }
            m.surfaces.push(Surface {
                face: (k, side),
                zone,
                beyond: there,
                part,
                make: of,
                corners: turn(&f.corners),
                holes,
            });
        }
    }
    m
}
