// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-qto: quantity takeoff straight from the model and its geometry (bimowl-geom), net
//! of openings, after wall joins (D-027). One row per element; totals per kind and type and
//! per level. Output units are m, m2, m3 and pieces.
//!
//! Measures per kind:
//! - wall: length (centre line, after joins), height, gross_side_area (one face),
//!   net_side_area (minus doors, windows and openings), volume (net)
//! - slab: area (net of holes), perimeter, volume
//! - column, beam: count, length, volume
//! - door, window, opening: count, area (wall openings: width x height; slab: plan area)
//! - space: area, perimeter, volume
//! - stair: count, risers, length (plan length of the flight)
//! - parking: count of bays, area without the aisle
//! - piece: count
//! - ramp: count, length and area in plan, volume
//!
//! A wall or slab of layers also has `core_volume`: its other layers and the finishes of rooms
//! are rows of their own, with area and volume.

use bimowl_core::math::Exact;
pub mod facade;
mod finishes;
pub mod summary;

use bimowl_core::model::{
    COVE, DrainPart, ElementData, ElementId, Kind, Layer, Mm, Point2, Project, core,
};
use bimowl_geom::frames::{GLASS, SPANDREL};
use bimowl_geom::poly::covers;
pub use bimowl_geom::terraces::Sort;
use bimowl_geom::{Geometry, Item, Prism, Profile};
use std::collections::BTreeMap;
use std::fmt::Write;

/// A measure: name and unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Measure {
    Count,
    Length,
    Height,
    GrossSideArea,
    NetSideArea,
    Area,
    /// Of a room, between its walls.
    NetArea,
    /// What of the net area of a room under a slope is high enough to count.
    HighArea,
    /// Glass of windows, glass doors and curtain walls, without the frames.
    GlassArea,
    /// Mullions and transoms of a curtain wall.
    MullionLength,
    Perimeter,
    /// Outside of a duct or pipe along its length.
    Surface,
    Volume,
    /// Of the layer that carries, in a wall or slab of layers.
    CoreVolume,
    Risers,
    /// Of a hedge or a bed.
    Plants,
}

impl Measure {
    pub fn name(self) -> &'static str {
        match self {
            Measure::Count => "count",
            Measure::Length => "length",
            Measure::Height => "height",
            Measure::GrossSideArea => "gross_side_area",
            Measure::NetSideArea => "net_side_area",
            Measure::Area => "area",
            Measure::NetArea => "net_area",
            Measure::HighArea => "high_area",
            Measure::GlassArea => "glass_area",
            Measure::MullionLength => "mullion_length",
            Measure::Perimeter => "perimeter",
            Measure::Surface => "surface",
            Measure::Volume => "volume",
            Measure::CoreVolume => "core_volume",
            Measure::Risers => "risers",
            Measure::Plants => "plants",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Measure::Count | Measure::Risers | Measure::Plants => "pcs",
            Measure::Length | Measure::Height | Measure::Perimeter | Measure::MullionLength => "m",
            Measure::GrossSideArea
            | Measure::NetSideArea
            | Measure::Area
            | Measure::NetArea
            | Measure::HighArea
            | Measure::GlassArea
            | Measure::Surface => "m2",
            Measure::Volume | Measure::CoreVolume => "m3",
        }
    }

    /// Whether summing it over elements means something (heights do not add up).
    pub fn additive(self) -> bool {
        self != Measure::Height
    }

    pub fn parse(s: &str) -> Option<Measure> {
        ALL.into_iter().find(|m| m.name() == s)
    }

    /// The measures a kind's rows carry.
    pub fn of(kind: Kind) -> &'static [Measure] {
        use Measure::*;
        match kind {
            Kind::Wall => &[
                Length,
                Height,
                GrossSideArea,
                NetSideArea,
                Volume,
                CoreVolume,
                GlassArea,
                MullionLength,
            ],
            Kind::Slab => &[Area, Perimeter, Volume, CoreVolume],
            Kind::Space => &[Area, NetArea, HighArea, Perimeter, Volume],
            Kind::Column | Kind::Beam => &[Count, Length, Volume],
            Kind::Door | Kind::Window => &[Count, Area, GlassArea],
            Kind::Opening => &[Count, Area],
            Kind::Stair => &[Count, Risers, Length, Volume],
            Kind::Railing => &[Length, Height],
            Kind::Parking => &[Count, Area],
            Kind::Piece | Kind::Lift | Kind::Lamp => &[Count],
            Kind::Footing => &[Count, Length, Area, Volume],
            Kind::Drain => &[Count, Length],
            Kind::Duct | Kind::Pipe => &[Length, Surface],
            Kind::Tray | Kind::Cable => &[Length],
            Kind::Ramp => &[Count, Length, Area, Volume],
        }
    }
}

pub const ALL: [Measure; 16] = [
    Measure::Count,
    Measure::Length,
    Measure::Height,
    Measure::GrossSideArea,
    Measure::NetSideArea,
    Measure::Area,
    Measure::NetArea,
    Measure::HighArea,
    Measure::GlassArea,
    Measure::MullionLength,
    Measure::Perimeter,
    Measure::Surface,
    Measure::Volume,
    Measure::CoreVolume,
    Measure::Risers,
    Measure::Plants,
];

/// Quantities of one element, in output units.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub id: ElementId,
    pub kind: Kind,
    /// Type name; space usage for spaces; "-" when the kind has no type.
    pub type_name: String,
    pub level: String,
    /// Material word of the type (walls, slabs, columns, beams); empty otherwise.
    pub material: String,
    pub q: Vec<(Measure, f64)>,
    /// For a space inside a larger one of another usage (a room of a flat): its row.
    pub within: Option<usize>,
    /// It is taken down, not built.
    pub down: bool,
}

impl Row {
    pub fn get(&self, m: Measure) -> Option<f64> {
        self.q.iter().find(|x| x.0 == m).map(|x| x.1)
    }

    /// As [`Row::get`], but of what `material` names: the volume of a layered wall is its core's.
    pub fn of_material(&self, m: Measure) -> Option<f64> {
        let core = (m == Measure::Volume).then(|| self.get(Measure::CoreVolume));
        core.flatten().or_else(|| self.get(m))
    }
}

/// Sums of the additive measures of a group of rows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Total {
    pub elements: usize,
    pub q: BTreeMap<Measure, f64>,
}

impl Total {
    fn add(&mut self, r: &Row) {
        self.elements += 1;
        for &(m, v) in r.q.iter().filter(|x| x.0.additive()) {
            *self.q.entry(m).or_insert(0.0) += v;
        }
    }
}

/// What a layer or finish is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Face {
    Wall,
    Slab,
    Floor,
    Walls,
    Ceiling,
    Skirting,
    /// Named glass and other panels of curtain walls.
    Glass,
    Panel,
}

impl Face {
    pub const ALL: [Face; 8] = [
        Face::Wall,
        Face::Slab,
        Face::Floor,
        Face::Walls,
        Face::Ceiling,
        Face::Skirting,
        Face::Glass,
        Face::Panel,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Face::Wall => "wall",
            Face::Slab => "slab",
            Face::Floor => "floor",
            Face::Walls => "walls",
            Face::Ceiling => "ceiling",
            Face::Skirting => "skirting",
            Face::Glass => "glass",
            Face::Panel => "panel",
        }
    }
}

/// The takeoff of a project.
#[derive(Debug, Clone, PartialEq)]
pub struct Takeoff {
    pub rows: Vec<Row>,
    /// Layers of walls and slabs beside the core, and finishes of rooms: one row per element,
    /// face and material, with the id, type and level of the wall, slab or space.
    pub layers: Vec<(Face, Row)>,
    /// Terraces beside the building: they belong to the plot and to no storey.
    pub site: Vec<Ground>,
}

/// Quantities of a part of a terrace.
#[derive(Debug, Clone, PartialEq)]
pub struct Ground {
    /// As its body is called: `terrace.1.south`, `steps.1.east`, `terrace.1.cut`.
    pub name: String,
    pub sort: Sort,
    /// Empty for earth.
    pub material: String,
    pub q: Vec<(Measure, f64)>,
    pub down: bool,
}

impl Ground {
    /// The measures of a sort.
    pub fn measures(sort: Sort) -> &'static [Measure] {
        use Measure::*;
        match sort {
            Sort::Wall => &[Length, Volume],
            Sort::Guard | Sort::Fence => &[Length],
            Sort::Hedge => &[Length, Plants],
            Sort::Bed => &[Length, Area, Plants],
            Sort::Steps => &[Count, Risers, Length, Area],
            Sort::Drive | Sort::Ramp => &[Count, Length, Area],
            Sort::Cut | Sort::Fill => &[Volume],
            Sort::Light | Sort::Tree => &[Count],
        }
    }

    pub fn get(&self, m: Measure) -> Option<f64> {
        self.q.iter().find(|x| x.0 == m).map(|x| x.1)
    }

    /// `1` of `terrace.1.south`.
    pub fn number(&self) -> &str {
        self.name.split('.').nth(1).unwrap_or_default()
    }
}

fn ground(x: &bimowl_geom::terraces::Part) -> Ground {
    let all = Ground::measures(x.sort).iter();
    // nobody counts them unless the model says how many it takes
    let all = all.filter(|m| **m != Measure::Plants || x.plants > 0);
    let q = all.map(|m| {
        let v = match m {
            Measure::Count => 1.0,
            Measure::Risers => x.risers as f64,
            Measure::Plants => x.plants as f64,
            Measure::Length => x.length,
            Measure::Area => x.area,
            _ => x.volume,
        };
        (*m, v)
    });
    Ground {
        name: x.name.clone(),
        sort: x.sort,
        material: x.look.clone(),
        q: q.collect(),
        down: false,
    }
}

/// The layers of an element beside its core. `area` is one face of it, both in m.
fn layer_rows(layers: &[Layer], face: Face, host: &Row, area: f64, out: &mut Vec<(Face, Row)>) {
    let heart = core(layers);
    let mut add = |material: &str, area: f64, volume: f64| {
        let same = |r: &&mut (Face, Row)| r.1.id == host.id && r.1.material == material;
        let q = [(Measure::Area, area), (Measure::Volume, volume)];
        match out.iter_mut().rev().take(layers.len() * 2).find(same) {
            Some(r) => r.1.q.iter_mut().zip(q).for_each(|(a, b)| a.1 += b.1),
            None => {
                let row = Row {
                    material: material.to_string(),
                    q: q.to_vec(),
                    within: None,
                    ..host.clone()
                };
                out.push((face, row));
            }
        }
    };
    for (i, l) in layers.iter().enumerate() {
        let volume = area * l.total() * M;
        if heart != Some(i) && l.material != "air" {
            add(&l.material, area * f64::from(l.count), volume);
        }
        let (studs, part) = l.studs().unzip();
        let part = part.unwrap_or(0.0);
        if let Some(w) = studs {
            add(w, area, volume * part);
        }
        if let Some(w) = &l.fill {
            add(w, area, volume * (1.0 - part));
        }
    }
}

/// Area of the panes of a curtain wall by what they are of (mm²).
fn panes<'a>(parts: impl Iterator<Item = &'a bimowl_geom::Part>) -> Vec<(Face, &'a str, f64)> {
    let mut all: Vec<(Face, &str, f64)> = Vec::new();
    for p in parts.filter(|p| p.pane) {
        let (face, thick) = match p.glass {
            true => (Face::Glass, GLASS),
            false => (Face::Panel, SPANDREL),
        };
        let area = vol(&p.solids) / thick;
        match all.iter_mut().find(|x| x.1 == p.material) {
            Some(x) => x.2 += area,
            None => all.push((face, &p.material, area)),
        }
    }
    all
}

const M: f64 = 1e-3;
const M2: f64 = 1e-6;
const M3: f64 = 1e-9;

fn vol(ps: &[Prism]) -> Mm {
    ps.iter().map(Prism::volume).sum()
}

fn height(it: &Item) -> Mm {
    let z = |(a, b): (Mm, Mm), s: &Prism| (a.min(s.z0), b.max(s.z1));
    let (z0, z1) = it.solids.iter().fold((Mm::MAX, Mm::MIN), z);
    // the slices of a gable end half a slice below its tip
    let z1 = it.pitched.as_ref().map_or(z1, |r| r.highest());
    (z1 - z0).max(0.0)
}

/// Whether the solids stand on each other: an imported body cut into layers.
fn stacked(it: &Item) -> bool {
    let first = it.solids.first().map(|s| (s.z0, s.z1));
    it.solids.iter().any(|s| Some((s.z0, s.z1)) != first)
}

/// Plan area and outline length where they are largest, over the solids at one height: all
/// of them in our own walls, slabs and spaces.
fn plan(it: &Item) -> (Mm, Mm) {
    let at = |z: Mm| {
        let side = it.solids.iter().filter(move |s| s.z0 <= z && s.z1 > z);
        side.fold((0.0, 0.0), |(a, p), s| {
            (a + s.profile.area(), p + s.profile.perimeter())
        })
    };
    let wider = |a: (Mm, Mm), b: (Mm, Mm)| if b.0 > a.0 { b } else { a };
    let (a, p) = it.solids.iter().map(|s| at(s.z0)).fold((0.0, 0.0), wider);
    // round edges are longer than their chords
    let round: Mm = it.arcs.iter().map(|x| x.length() - x.chords()).sum();
    (a, p + round)
}

/// Plan area at the foot of an imported wall whose ends lean in evenly, like a gable's: its
/// layers are cut at half their height, so the lowest is a little too short.
fn foot(it: &Item) -> Option<Mm> {
    let mut layers: Vec<(Mm, Mm, Mm)> = Vec::new();
    for s in &it.solids {
        match layers.iter_mut().find(|l| (l.0 - s.z0).abs() < 0.01) {
            Some(l) => l.2 += s.profile.area(),
            None => layers.push((s.z0, s.z1, s.profile.area())),
        }
    }
    layers.sort_by(|a, b| a.0.total_cmp(&b.0));
    let [a, b, c, ..] = layers[..] else {
        return None;
    };
    // what a layer loses to the next, by height
    let mid = |l: (Mm, Mm, Mm)| (l.0 + l.1) / 2.0;
    let loss = |x: (Mm, Mm, Mm), y: (Mm, Mm, Mm)| (x.2 - y.2) / (mid(y) - mid(x)).max(1e-9);
    let (first, next) = (loss(a, b), loss(b, c));
    let even = first > 1e-6 && (first - next).abs() < 0.01 * first;
    even.then(|| a.2 + first * (mid(a) - a.0))
}

/// Plan area at the foot of an imported wall that leans, by its lowest and its highest layer.
fn leaning_foot(it: &Item) -> Mm {
    let by = |a: &&Prism, b: &&Prism| a.z0.total_cmp(&b.z0);
    let (low, high) = (it.solids.iter().min_by(by), it.solids.iter().max_by(by));
    let (Some(low), Some(high)) = (low, high) else {
        return 0.0;
    };
    let mid = |s: &Prism| (s.z0 + s.z1) / 2.0;
    let grows = (high.profile.area() - low.profile.area()) / (mid(high) - mid(low)).max(1.0);
    low.profile.area() - grows * (mid(low) - low.z0)
}

/// Steps of a stair, if its solids are equal steps on top of each other.
fn risers(it: &Item) -> Option<usize> {
    let rise = |i: usize| it.solids[i].z1 - it.solids[i].z0;
    let step = |i: usize| (it.solids[i].z0 - it.solids[i - 1].z1).abs() < 1.0;
    let even = |i: usize| {
        (rise(i) - rise(0)).abs() < 1.0
            && (it.solids[i].profile.area() / it.solids[0].profile.area() - 1.0).abs() < 0.01
    };
    let n = it.solids.len();
    (n > 0 && (1..n).all(|i| step(i) && even(i))).then_some(n)
}

/// Area of a wall's voids seen from the side: void volume over the wall thickness.
fn void_side_area(it: &Item, thickness: Mm) -> Mm {
    if thickness <= 0.0 {
        return 0.0;
    }
    vol(&it.voids) / thickness
}

/// Takeoff of `p`; `g` is its geometry: `bimowl_geom::build(p)`, or that of an import.
pub fn takeoff(p: &Project, g: &Geometry) -> Takeoff {
    let t = &p.types;
    let pt = |a| p.grid.resolve(a).unwrap_or_default();
    let flat = |a: bimowl_core::model::Point2, b: bimowl_core::model::Point2| {
        ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt()
    };
    let mut rows: Vec<Row> = Vec::with_capacity(p.elements.len());
    let mut layers = Vec::new();
    let nets = bimowl_homes::nets(p, g, None);
    let highs = bimowl_homes::highs(p, g, None);
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        use Measure::*;
        let mut type_name = e.type_name().unwrap_or("-").to_string();
        let q: Vec<(Measure, f64)> = match &e.data {
            ElementData::Wall(w) => {
                let wt = t.wall.get(&w.wall_type);
                let th = wt.map_or(0.0, |x| x.thickness);
                let h = height(it);
                let (length, gross) = if w.dormer.is_some() && th > 0.0 {
                    // no level cut through a cheek is as long as the cheek
                    let long = p.wall_track(&w.path).map_or(0.0, |l| l.length());
                    (long, vol(&it.solids) / th)
                } else if t.screen(&e.data) {
                    // what it covers, open or not
                    let long = p.wall_track(&w.path).map_or(0.0, |l| l.length());
                    (long, long * h)
                } else if th > 0.0 {
                    // the level cut of one that leans is thicker than the wall
                    let cut = th * (w.lean / h.max(1.0)).hypotenuse(1.0);
                    let area = match it.rake.as_ref().map(|r| r.foot.area()) {
                        Some(a) => a,
                        None if w.lean != 0.0 => leaning_foot(it),
                        None => foot(it).unwrap_or(plan(it).0),
                    };
                    (area / cut, vol(&it.solids) / th)
                } else {
                    (0.0, 0.0)
                };
                let mut q = vec![
                    (Length, length * M),
                    (Height, h * M),
                    (GrossSideArea, gross * M2),
                    (NetSideArea, (gross - void_side_area(it, th)) * M2),
                    (Volume, it.net_volume() * M3),
                ];
                let curtain = t.wall.get(&w.wall_type).and_then(|x| x.curtain.as_ref());
                if let Some(c) = curtain.filter(|c| c.blades.is_some()) {
                    let long = it.net_volume() / (c.mullion * th).max(1.0);
                    q.push((MullionLength, long * M));
                }
                if let (Some(c), false) = (curtain, it.parts.is_empty()) {
                    // members and panes have one thickness each
                    let sum = |f: &dyn Fn(&bimowl_geom::Part) -> bool| -> f64 {
                        let parts = it.parts.iter().filter(|p| f(p));
                        parts.map(|p| vol(&p.solids)).sum()
                    };
                    let glass = sum(&|p| p.glass) / GLASS;
                    let bars = sum(&|p| !p.pane) / (c.mullion * th);
                    q.extend([(GlassArea, glass * M2), (MullionLength, bars * M)]);
                }
                q
            }
            ElementData::Slab(x) => {
                let st = t.slab.get(&x.slab_type);
                let th = st.map_or(0.0, |x| x.thickness);
                if let Some(r) = it.pitched.as_ref().filter(|r| r.curved) {
                    vec![(Area, r.surface() * M2), (Volume, it.net_volume() * M3)]
                } else if stacked(it) && th > 0.0 {
                    // a pitched slab: its area along the slope; its outline is not known here
                    vec![
                        (Area, it.net_volume() / th * M2),
                        (Volume, it.net_volume() * M3),
                    ]
                } else {
                    let (area, perimeter) = plan(it);
                    vec![
                        (Area, area * M2),
                        (Perimeter, perimeter * M),
                        (Volume, it.net_volume() * M3),
                    ]
                }
            }
            ElementData::Column(c) => {
                vec![
                    (Count, 1.0),
                    (
                        Length,
                        c.lean.x.hypotenuse(c.lean.y).hypotenuse(height(it)) * M,
                    ),
                    (Volume, it.net_volume() * M3),
                ]
            }
            ElementData::Beam(b) => vec![
                (Count, 1.0),
                (Length, p.beam_track(b).map_or(0.0, |x| x.length()) * M),
                (Volume, it.net_volume() * M3),
            ],
            ElementData::Door(d) => {
                let dt = t.door.get(&d.door_type);
                let a = dt.map_or(0.0, |x| x.width * x.height);
                let glass = dt.map_or(0.0, |x| x.frame.glass_area(x.width, x.height, false));
                let mut q = vec![(Count, 1.0), (Area, a * M2)];
                if glass > 0.0 {
                    q.push((GlassArea, glass * M2));
                }
                q
            }
            ElementData::Window(w) => {
                let wt = t.window.get(&w.window_type);
                let a = wt.map_or(0.0, |x| x.width * x.height);
                let glass = wt.map_or(0.0, |x| x.frame.glass_area(x.width, x.height, true));
                let mut q = vec![(Count, 1.0), (Area, a * M2)];
                if glass > 0.0 {
                    q.push((GlassArea, glass * M2));
                }
                q
            }
            ElementData::Opening(o) => {
                let a = match &o.host {
                    bimowl_core::model::OpeningHost::Wall { width, height, .. } => width * height,
                    bimowl_core::model::OpeningHost::Slab { .. } => plan(it).0,
                };
                vec![(Count, 1.0), (Area, a * M2)]
            }
            ElementData::Space(s) => {
                type_name = s.usage.clone();
                let (area, perimeter) = plan(it);
                let mut q = vec![(Area, area * M2)];
                q.extend(nets.get(&i).map(|n| (NetArea, *n)));
                q.extend(highs.get(&i).map(|n| (HighArea, *n)));
                q.push((Perimeter, perimeter * M));
                q.push((Volume, it.net_volume() * M3));
                q
            }
            ElementData::Railing(r) => {
                let length = p.wall_track(&r.path).map_or(0.0, |x| x.length());
                // up a flight: along its slope, and as high as its type says
                let up = r.foot.map_or(0.0, |[a, b]| b - a);
                let high = match t.railing.get(&r.railing_type) {
                    Some(t) if up != 0.0 => t.height,
                    _ => height(it),
                };
                vec![(Length, length.hypotenuse(up) * M), (Height, high * M)]
            }
            ElementData::Run(r) => {
                let length: Mm = bimowl_geom::runs::lines(p, r)
                    .iter()
                    .map(|l| l.length())
                    .sum();
                let of = t.run.get(&(r.kind, r.run_type.clone()));
                let girth = of.map_or(0.0, |x| x.girth());
                let mut q = vec![(Length, length * M)];
                if r.kind != Kind::Tray {
                    q.push((Surface, length * girth * M2));
                }
                q
            }
            ElementData::Drain(x) if matches!(x.part, DrainPart::Outlet | DrainPart::Overflow) => {
                vec![(Measure::Count, 1.0)]
            }
            ElementData::Drain(x) => {
                let run = match x.part {
                    DrainPart::Gutter => flat(pt(&x.ends[0]), pt(&x.ends[1])),
                    // down, and what brings it to the wall or into the shaft
                    _ if x.side.is_none() => {
                        let up = it.solids.iter().map(|s| s.z1).fold(f64::MIN, f64::max);
                        let foot = it.solids.first().map_or(up, |s| s.z0);
                        up - foot + flat(pt(&x.ends[0]), pt(&x.ends[1]))
                    }
                    // under the eaves to the wall
                    _ if it.solids.len() > 1 => {
                        let wide = t.drain.get(&x.drain_type).map_or(0.0, |t| t.gutter.0);
                        let aside = flat(pt(&x.ends[0]), pt(&x.ends[1])) - wide / 2.0;
                        height(it) + aside.abs()
                    }
                    _ => height(it),
                };
                vec![(Count, 1.0), (Length, run * M)]
            }
            ElementData::Piece(_) | ElementData::Lift(_) => vec![(Measure::Count, 1.0)],
            ElementData::Footing(x) => {
                let area: f64 = it.soles().map(|s| s.profile.area()).sum();
                let mut q = vec![
                    (Count, 1.0),
                    (Area, area * M2),
                    (Volume, vol(&it.solids) * M3),
                ];
                let strip = t.footing.get(&x.footing_type).and_then(|t| t.width);
                if let Some(w) = strip.filter(|w| *w > 0.0) {
                    q.push((Length, area / w * M));
                }
                q
            }
            ElementData::Parking(_) => {
                vec![(Count, it.solids.len() as f64), (Area, plan(it).0 * M2)]
            }
            ElementData::Ramp(r) => {
                let length = p.ramp_track(r).map_or(0.0, |t| t.length());
                vec![
                    (Count, 1.0),
                    (Length, length * M),
                    (Area, length * r.width * M2),
                    (Volume, it.net_volume() * M3),
                ]
            }
            ElementData::Stair(s) => {
                let mut q = vec![(Measure::Count, 1.0)];
                match p.climb(&e.level, s).filter(|_| s.back.is_some()) {
                    Some(c) => q.extend([(Risers, c.risers as f64), (Length, c.length() * M)]),
                    None => {
                        q.extend(risers(it).map(|n| (Risers, n as f64)));
                        q.push((Length, flat(pt(&s.start), pt(&s.end)) * M));
                    }
                }
                if !it.parts.is_empty() {
                    let of = it.parts.iter().map(bimowl_geom::Part::volume);
                    q.push((Volume, of.sum::<f64>() * M3));
                }
                q
            }
        };
        rows.push(Row {
            id: e.id(),
            kind: e.kind(),
            type_name: if type_name.is_empty() {
                "-".into()
            } else {
                type_name
            },
            level: e.level.clone(),
            material: it.material.clone(),
            q,
            within: None,
            down: false,
        });
        let row = &rows[rows.len() - 1];
        let of = |m| row.get(m).unwrap_or(0.0);
        match &e.data {
            ElementData::Wall(w) => {
                let all = t.wall.get(&w.wall_type).map_or(&[][..], |x| &x.layers);
                layer_rows(all, Face::Wall, row, of(Measure::NetSideArea), &mut layers);
                let curtain = t.wall.get(&w.wall_type).and_then(|x| x.curtain.as_ref());
                if let Some(c) = curtain {
                    let named = |p: &&bimowl_geom::Part| {
                        p.own
                            && (c.panels.contains(&p.material)
                                || c.head.as_ref() == Some(&p.material))
                    };
                    for (face, material, area) in panes(it.parts.iter().filter(named)) {
                        let thick = if face == Face::Glass { GLASS } else { SPANDREL };
                        let q = vec![
                            (Measure::Area, area * M2),
                            (Measure::Volume, area * thick * M3),
                        ];
                        let row = Row {
                            material: material.to_string(),
                            q,
                            within: None,
                            ..row.clone()
                        };
                        layers.push((face, row));
                    }
                }
            }
            ElementData::Slab(x) => {
                let all = t.slab.get(&x.slab_type).map_or(&[][..], |x| &x.layers);
                layer_rows(all, Face::Slab, row, of(Measure::Area), &mut layers);
            }
            _ => {}
        }
        let share = match &e.data {
            ElementData::Wall(w) => t.wall.get(&w.wall_type).map(|x| (x.core(), x.thickness)),
            ElementData::Slab(x) => t.slab.get(&x.slab_type).map(|x| (x.core(), x.thickness)),
            _ => None,
        };
        if let Some((core, all)) = share.filter(|s| s.0 < s.1) {
            let v = of(Measure::Volume) * core / all;
            let i = rows.len() - 1;
            rows[i].q.push((Measure::CoreVolume, v));
        }
    }
    finishes::rows(p, g, &rows, &mut layers);
    nest(g, &mut rows);
    for i in bimowl_geom::furniture::garden(p, &g.items) {
        if rows[i].kind == Kind::Space {
            rows[i].material = PAVED.to_string();
        }
    }
    // after all elements: no line of the model asks for them (D-224)
    rows.extend(bimowl_pipes::parts(p, g).into_iter().map(|x| {
        let long = x.length * 1e-3;
        let around = std::f64::consts::PI * x.diameter * 1e-3;
        Row {
            id: x.id,
            kind: Kind::Pipe,
            type_name: x.type_name,
            level: x.level,
            material: "plastic".to_string(),
            q: vec![(Measure::Length, long), (Measure::Surface, long * around)],
            within: None,
            down: false,
        }
    }));
    rows.extend(bimowl_air::parts(p, g).into_iter().map(|x| {
        let long = x.length * 1e-3;
        let around = std::f64::consts::PI * x.diameter * 1e-3;
        Row {
            id: x.id,
            kind: Kind::Duct,
            type_name: x.type_name,
            level: x.level,
            material: "steel".to_string(),
            q: vec![(Measure::Length, long), (Measure::Surface, long * around)],
            within: None,
            down: false,
        }
    }));
    rows.extend(cables(p, g));
    rows.extend(lamps(p, g));
    Takeoff {
        rows,
        layers,
        site: g.site.iter().map(ground).collect(),
    }
}

/// Cables by circuit and level, if a board stands somewhere. In works nobody can tell yet which of them
/// are there already.
fn cables(p: &Project, g: &Geometry) -> Vec<Row> {
    if p.works.is_some() {
        return Vec::new();
    }
    let f = bimowl_power::circuits(p, g);
    let ways = bimowl_power::ways(p, g, &f);
    let mut out = Vec::new();
    for (b, ways) in f.boards.iter().zip(&ways) {
        let home = if b.home { b.name() } else { "common" };
        for (c, w) in b.circuits.iter().zip(ways) {
            out.extend(w.on.iter().filter(|x| x.length > 0.0).map(|x| Row {
                id: ElementId::new(&x.level, Kind::Cable, &format!("{home}.{}", c.name)),
                kind: Kind::Cable,
                type_name: c.sort.word().to_string(),
                level: x.level.clone(),
                material: "copper".to_string(),
                q: vec![(Measure::Length, x.length * 1e-3)],
                within: None,
                down: false,
            }));
        }
    }
    out
}

/// Lights with a type of lamp, each by itself; a line of light is a layer of its ceiling.
fn lamps(p: &Project, g: &Geometry) -> Vec<Row> {
    if p.works.is_some() || p.types.lamps.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for x in &bimowl_points::points(p, g).points {
        let Some((name, _)) = bimowl_points::lamp(p, x).filter(|l| l.0 != COVE) else {
            continue;
        };
        let (level, id) = (&p.elements[x.room].level, x.id.rsplit('/').next());
        for k in 0..x.count {
            let mut id = id.unwrap_or_default().to_string();
            if x.count > 1 {
                id += &format!(".{}", k + 1);
            }
            out.push(Row {
                id: ElementId::new(level, Kind::Lamp, &id),
                kind: Kind::Lamp,
                type_name: name.to_string(),
                level: level.clone(),
                material: String::new(),
                q: vec![(Measure::Count, 1.0)],
                within: None,
                down: false,
            });
        }
    }
    out
}

/// What a room of the garden stands on: counted with the plot, not once more as a floor.
const PAVED: &str = "paving";

/// A space on a level: its row, outline and area.
type Outline<'a> = (usize, &'a [Point2], f64);

/// Links every space to the smallest space of another usage that covers it.
fn nest(g: &Geometry, rows: &mut [Row]) {
    let mut levels: BTreeMap<&str, Vec<Outline>> = BTreeMap::new();
    let area = |r: &Row| r.get(Measure::Area).unwrap_or(0.0);
    for (i, (r, it)) in rows.iter().zip(&g.items).enumerate() {
        if r.kind == Kind::Space
            && let Some(Profile::Polygon { outer, .. }) = it.solids.first().map(|s| &s.profile)
        {
            let l = levels.entry(r.level.as_str()).or_default();
            l.push((i, outer, area(r)));
        }
    }
    let mut links = Vec::new();
    for spaces in levels.values() {
        for (i, inner, a) in spaces {
            let host = spaces
                .iter()
                .filter(|(j, outer, b)| {
                    // a room that goes round this one does not hold it
                    bimowl_geom::hollow::holes(&g.items[*j]).is_empty()
                        && b > a
                        && rows[*j].type_name != rows[*i].type_name
                        && covers(outer, inner)
                })
                .min_by(|x, y| x.2.total_cmp(&y.2));
            links.extend(host.map(|h| (*i, h.0)));
        }
    }
    for (i, h) in links {
        rows[i].within = Some(h);
    }
}

impl Takeoff {
    /// Area (m2) per space usage and level, levels in model order; a usage inside another
    /// (rooms of a flat) has its own entry, so the sum over all usages can count twice.
    pub fn by_use(&self, p: &Project) -> Vec<(String, Vec<(String, f64)>)> {
        let mut out: BTreeMap<&str, Vec<(String, f64)>> = BTreeMap::new();
        for l in &p.levels {
            for r in self
                .rows
                .iter()
                .filter(|r| r.kind == Kind::Space && r.level == l.name)
            {
                let a = r.get(Measure::Area).unwrap_or(0.0);
                let levels = out.entry(&r.type_name).or_default();
                match levels.last_mut() {
                    Some(x) if x.0 == l.name => x.1 += a,
                    _ => levels.push((l.name.clone(), a)),
                }
            }
        }
        out.into_iter().map(|(u, l)| (u.to_string(), l)).collect()
    }

    /// Whether `r` is a part of a space that `hit` accepts, or a room whose floor is the paving of the plot.
    pub fn part_of(&self, r: &Row, hit: impl Fn(&Row) -> bool) -> bool {
        if r.kind == Kind::Space && r.material == PAVED {
            return true;
        }
        let mut up = r.within;
        while let Some(i) = up {
            if hit(&self.rows[i]) {
                return true;
            }
            up = self.rows[i].within;
        }
        false
    }

    /// Rows that `hit` accepts, without those inside another accepted one: a room does not add
    /// to the area of the flat it is part of.
    pub fn outer<'a>(&'a self, hit: impl Fn(&Row) -> bool + 'a) -> impl Iterator<Item = &'a Row> {
        self.rows
            .iter()
            .filter(move |r| hit(r) && !self.part_of(r, &hit))
    }

    /// Totals per (kind, type), in kind order then type name.
    pub fn by_type(&self) -> Vec<((Kind, String), Total)> {
        let mut m: BTreeMap<(usize, String), Total> = BTreeMap::new();
        for r in &self.rows {
            let k = Kind::ALL.iter().position(|k| *k == r.kind).unwrap_or(0);
            m.entry((k, r.type_name.clone())).or_default().add(r);
        }
        m.into_iter()
            .map(|((k, t), v)| ((Kind::ALL[k], t), v))
            .collect()
    }

    /// Totals per (material, face), with the types that have it.
    pub fn by_layer(&self) -> Vec<((String, Face), Total, Vec<String>)> {
        let mut m: BTreeMap<(String, Face), (Total, Vec<String>)> = BTreeMap::new();
        for (face, r) in &self.layers {
            let e = m.entry((r.material.clone(), *face)).or_default();
            e.0.add(r);
            if !e.1.contains(&r.type_name) {
                e.1.push(r.type_name.clone());
            }
        }
        m.into_iter().map(|(k, (t, v))| (k, t, v)).collect()
    }

    /// Totals per (level, kind), in level order of `p`.
    pub fn by_level(&self, p: &Project) -> Vec<((String, Kind), Total)> {
        let mut m: BTreeMap<(usize, usize), Total> = BTreeMap::new();
        for r in &self.rows {
            let l = p.levels.iter().position(|l| l.name == r.level).unwrap_or(0);
            let k = Kind::ALL.iter().position(|k| *k == r.kind).unwrap_or(0);
            m.entry((l, k)).or_default().add(r);
        }
        m.into_iter()
            .map(|((l, k), v)| ((p.levels[l].name.clone(), Kind::ALL[k]), v))
            .collect()
    }
}

/// `12.345` with three decimals, `-0.000` written as `0.000`.
pub fn fmt3(v: f64) -> String {
    let s = format!("{v:.3}");
    if s == "-0.000" { "0.000".into() } else { s }
}

/// Measures as `name 1.234 unit, ...`; counts as whole numbers.
pub fn describe<'a>(q: impl IntoIterator<Item = (&'a Measure, &'a f64)>) -> String {
    let mut s = String::new();
    for (m, v) in q {
        if !s.is_empty() {
            s += ", ";
        }
        if m.unit() == "pcs" {
            let _ = write!(s, "{} {}", m.name(), v.round());
        } else {
            let _ = write!(s, "{} {} {}", m.name(), fmt3(*v), m.unit());
        }
    }
    s
}

#[cfg(test)]
mod tests;
