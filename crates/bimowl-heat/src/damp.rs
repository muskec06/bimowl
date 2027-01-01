// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Whether water gathers inside a wall or roof in winter, and whether it dries in summer: vapour pressures
//! from layer to layer with the two periods of DIN 4108-3 (Glaser), as ubakus.de tells them. A first look,
//! no simulation.

use crate::matter::{self, Stuff};
use crate::{Envelope, Line, Part};
use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::kin;
use bimowl_core::model::{Layer, Project, Vapour};

/// Of the wet period: degrees inside and outside, and the pressure of vapour there in Pa.
const INSIDE: (f64, f64) = (20.0, 1168.0);
const OUTSIDE: (f64, f64) = (-5.0, 321.0);
/// Of the dry one: the pressure on both sides, and where the water is, in a wall and under a roof.
const DRY: f64 = 1200.0;
const WET_WALL: f64 = 1700.0;
const WET_ROOF: f64 = 2000.0;
/// Of each period.
pub const DAYS: f64 = 90.0;
const DAY: f64 = 86_400.0;
/// What passes through a metre of air: kg/(m s Pa).
const AIR: f64 = 2.0e-10;
/// m²K/W of the inner and outer surface, for damp.
const SURFACES: (f64, f64) = (0.25, 0.04);
/// Layers that resist more warmth than this are looked at in slices.
const SLICE: f64 = 0.25;
/// kg/m² that may gather; where the layer beside it takes up no water, half of it.
pub const MOST: f64 = 1.0;
pub const LEAST: f64 = 0.5;
/// Degrees of the inner face under which mould can grow, in rooms of 20 at -5 outside: DIN 4108-2 asks for a
/// share of 0.7 of the way from outside to inside.
pub const MOULD: f64 = 12.6;
/// Less than this, in kg/m², is nothing.
const NOTHING: f64 = 0.001;

/// Mu of a material word, the least and the most: ISO 10456 as the German Wikipedia prints it, the membrane as in
/// an example of DIN 4108-3. Foils, tiles and paints differ too much to guess.
pub fn usual(word: &str) -> Option<(f64, f64)> {
    Some(match kin(word) {
        "concrete" => (80.0, 130.0),
        "masonry" | "brick" => (10.0, 16.0),
        "gypsum" => (4.0, 10.0),
        "plaster" => (10.0, 20.0),
        "render" => (10.0, 20.0),
        "screed" => (10.0, 20.0),
        "timber" => (20.0, 50.0),
        "board" => (30.0, 50.0),
        "stone" => (200.0, 250.0),
        "clay" => (10.0, 16.0),
        "wool" => (1.0, 1.0),
        "eps" => (60.0, 60.0),
        "xps" => (150.0, 150.0),
        "membrane" => (100_000.0, 100_000.0),
        "glass" | "steel" | "aluminium" | "aluminum" => (1.0e6, 1.0e6),
        "air" | "stud" => (1.0, 1.0),
        "gravel" | "grass" | "soil" | "sand" => (1.0, 50.0),
        _ => return None,
    })
}

/// Whether a material takes up water, so that a film of it does not run down.
fn drinks(word: &str) -> bool {
    matches!(
        kin(word),
        "concrete"
            | "masonry"
            | "brick"
            | "gypsum"
            | "plaster"
            | "render"
            | "screed"
            | "timber"
            | "board"
            | "clay"
            | "stone"
    )
}

/// Pa of vapour that air of so many degrees can hold.
pub fn holds(t: f64) -> f64 {
    let (a, b) = if t >= 0.0 {
        (17.269, 237.3)
    } else {
        (21.875, 265.5)
    };
    610.5 * (a * t / (b + t)).exponential()
}

/// A layer as vapour sees it: m²K/W, and metres of air, the least and the most.
#[derive(Debug, Clone, PartialEq)]
struct Sheet {
    word: String,
    r: f64,
    sd: [f64; 2],
}

/// Where water gathers, and how much.
#[derive(Debug, Clone, PartialEq)]
pub struct Wet {
    /// The materials on both sides, from outside; the same twice inside a layer.
    pub between: [String; 2],
    /// kg/m² of a winter.
    pub gathers: f64,
    /// Days until it is dry again, of the 90 warm ones; endless if vapour gets out on neither side.
    pub days: f64,
    /// kg/m² that may gather there.
    pub most: f64,
}

impl Wet {
    pub fn fine(&self) -> bool {
        self.gathers <= self.most && self.days <= DAYS
    }
}

/// Of one type in one place of the envelope: `Ok(None)` stays dry; the material nobody knows.
#[derive(Debug, Clone, PartialEq)]
pub struct Damp {
    pub part: Part,
    pub type_name: String,
    pub wet: Result<Option<Wet>, String>,
    /// Degrees of its inner face on a day of -5: under [`MOULD`] mould grows, long before it is wet.
    pub face: Option<f64>,
}

impl Damp {
    pub fn cold(&self) -> bool {
        self.face.is_some_and(|t| t < MOULD)
    }

    pub fn fine(&self) -> bool {
        !self.cold() && !matches!(&self.wet, Ok(Some(w)) if !w.fine())
    }
}

/// The layers from outside to inside.
fn sheets(p: &Project, layers: &[Layer]) -> Result<Vec<Sheet>, String> {
    let one = |l: &Layer| {
        let word = l.fill.as_deref().unwrap_or(&l.material);
        let long = l.total() / 1000.0;
        let r = match matter::of(p, word) {
            Some(Stuff::Conducts(v)) => long / v,
            Some(Stuff::Resists(r)) => r,
            None => return Err(word.to_string()),
        };
        let sd = match (p.types.vapour.get(word), usual(word)) {
            (Some(Vapour::Sd(v)), _) => [*v; 2],
            (Some(Vapour::Mu(v)), _) => [v * long; 2],
            (None, Some((a, b))) => [a * long, b * long],
            (None, None) => return Err(word.to_string()),
        };
        // still air is no thicker for vapour than for a hand
        let word = word.to_string();
        Ok(Sheet {
            word,
            r,
            sd: sd.map(|v| v.max(1e-6)),
        })
    };
    layers.iter().map(one).collect()
}

/// A place between two slices: which layers lie on both sides, metres of air from outside, degrees.
struct Node {
    beside: [usize; 2],
    sd: f64,
    pressure: f64,
}

/// Days until all of it is dry. `wet`: metres of air from outside, and kg/m²; `all`: to the room; `pull`: kg/m²
/// that go through a metre of air in a day. Between two wet places nothing moves.
fn drying(mut wet: Vec<(f64, f64)>, all: f64, pull: f64) -> f64 {
    let mut days = 0.0;
    while let [first, ..] = wet[..] {
        let n = wet.len();
        let rate = |i: usize| {
            let out = if i == 0 { 1.0 / first.0.max(1e-6) } else { 0.0 };
            let inward = match i + 1 == n {
                true => 1.0 / (all - wet[i].0).max(1e-6),
                false => 0.0,
            };
            pull * (out + inward)
        };
        let ends = [0, n - 1];
        let next = ends.map(|i| wet[i].1 / rate(i).max(1e-12));
        let step = next[0].min(next[1]);
        let gone: Vec<f64> = (0..n).map(|i| rate(i) * step).collect();
        days += step;
        for (w, g) in wet.iter_mut().zip(gone) {
            w.1 -= g;
        }
        wet.retain(|w| w.1 > 1e-9);
    }
    days
}

/// Water in a wall whose layers are as tight as `sd` says.
fn gathers(all: &[Sheet], sd: &[f64], roof: bool) -> Option<Wet> {
    let resist = SURFACES.0 + SURFACES.1 + all.iter().map(|s| s.r).sum::<f64>();
    let degrees = |r: f64| OUTSIDE.0 + (INSIDE.0 - OUTSIDE.0) * r / resist;
    let mut nodes = vec![Node {
        beside: [0, 0],
        sd: 0.0,
        pressure: OUTSIDE.1,
    }];
    let (mut r, mut x) = (SURFACES.1, 0.0);
    for (i, s) in all.iter().enumerate() {
        let n = (s.r / SLICE).ceil().max(1.0) as usize;
        for k in 1..=n {
            let last = k == n;
            r += s.r / n as f64;
            x += sd[i] / n as f64;
            let next = if last { (i + 1).min(all.len() - 1) } else { i };
            nodes.push(Node {
                beside: [i, next],
                sd: x,
                pressure: holds(degrees(r)),
            });
        }
    }
    let end = nodes.last_mut()?;
    end.pressure = INSIDE.1.min(end.pressure);
    // the pressure is a string pulled tight under what the air can hold: where it bends water stays
    let mut tight: Vec<usize> = Vec::new();
    let slope = |a: usize, b: usize| {
        (nodes[b].pressure - nodes[a].pressure) / (nodes[b].sd - nodes[a].sd).max(1e-12)
    };
    for i in 0..nodes.len() {
        while let [.., a, b] = tight[..] {
            if slope(a, b) < slope(b, i) {
                break;
            }
            tight.pop();
        }
        tight.push(i);
    }
    let bends = tight.windows(3).map(|w| {
        let more = slope(w[1], w[2]) - slope(w[0], w[1]);
        (w[1], AIR * DAYS * DAY * more)
    });
    let bends: Vec<(usize, f64)> = bends.collect();
    let sum: f64 = bends.iter().map(|b| b.1).sum();
    let worst = bends.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
    if sum < NOTHING {
        return None;
    }
    let wet = if roof { WET_ROOF } else { WET_WALL };
    let left: Vec<(f64, f64)> = bends.iter().map(|b| (nodes[b.0].sd, b.1)).collect();
    let days = drying(left, x, AIR * DAY * (wet - DRY));
    let between = nodes[worst.0].beside.map(|i| all[i].word.clone());
    let most = match between.iter().all(|w| !drinks(w)) {
        true => LEAST,
        false => MOST,
    };
    Some(Wet {
        between,
        gathers: sum,
        days,
        most,
    })
}

/// Degrees of the inner face.
fn face(p: &Project, layers: &[Layer]) -> Option<f64> {
    let r: f64 = sheets(p, layers).ok()?.iter().map(|s| s.r).sum();
    let share = SURFACES.0 / (SURFACES.0 + r + SURFACES.1);
    Some(INSIDE.0 - (INSIDE.0 - OUTSIDE.0) * share)
}

/// The layers from outside to inside, tight outside and loose inside of one of them as is worst.
pub fn wet(p: &Project, layers: &[Layer], roof: bool) -> Result<Option<Wet>, String> {
    let all = sheets(p, layers)?;
    let tries = (0..=all.len()).filter_map(|k| {
        let sd: Vec<f64> = (all.iter().enumerate())
            .map(|(i, s)| s.sd[usize::from(i < k)])
            .collect();
        gathers(&all, &sd, roof)
    });
    // what does not dry before what gathers most
    Ok(tries.reduce(|a, b| {
        let key = |w: &Wet| (w.days > DAYS, w.gathers);
        if key(&b) > key(&a) { b } else { a }
    }))
}

/// Whether some type of layers would be too wet as an outer wall, a roof or a floor: worth looking where it stands.
pub(crate) fn suspect(p: &Project) -> bool {
    let walls = p.types.wall.values().map(|t| &t.layers);
    let slabs = p.types.slab.values().map(|t| &t.layers);
    let bad = |l: &[Layer], roof| matches!(wet(p, l, roof), Ok(Some(w)) if !w.fine());
    let turned = |l: &[Layer]| l.iter().rev().cloned().collect::<Vec<Layer>>();
    let mut all = walls.chain(slabs).filter(|l| l.len() > 1);
    all.any(|l| bad(l, false) || bad(l, true) || bad(&turned(l), false))
}

/// W0616: water gathers inside a wall, roof or floor, more than it may or than dries in summer.
pub(crate) fn warnings(
    p: &Project,
    e: &Envelope,
    origins: &[(String, u32, u32)],
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for d in damp(p, e) {
        let Ok(Some(w)) = &d.wet else { continue };
        let line = (e.lines.iter()).find(|l| l.part == d.part && l.type_name == d.type_name);
        let first = line.and_then(|l| l.elements.first());
        if w.fine() {
            continue;
        }
        let Some((file, line, col)) = first.and_then(|i| origins.get(*i)) else {
            continue;
        };
        let dry = match w.days {
            d if d <= 365.0 => format!("dry again after {d:.0} days (max {DAYS})"),
            _ => "never dry again".into(),
        };
        let at = match w.between[0] == w.between[1] {
            true => format!("inside the {}", w.between[0]),
            false => format!("between {} and {}", w.between[0], w.between[1]),
        };
        let msg = format!(
            "{} {} gathers {:.2} kg/m2 of water in a winter {at} (max {:.1}), {dry}, a first look",
            d.part.name(),
            d.type_name,
            w.gathers,
            w.most
        );
        let hint = "a foil on the warm side (a layer, and `vapour foil sd 100`), the insulation farther out, or a looser layer outside; `heat --damp`";
        out.push(Diagnostic::warning(file, *line, *col, "W0616", msg).with_hint(hint));
    }
    out
}

/// Outer walls, roofs and floors over open air, the worst first. What lies in the ground is not looked at.
pub fn damp(p: &Project, e: &Envelope) -> Vec<Damp> {
    let one = |l: &Line| {
        let of = |material: &str, thickness: f64, layers: &[Layer]| match layers {
            [] => vec![Layer {
                material: material.to_string(),
                thickness,
                count: 1,
                fill: None,
                studs: None,
            }],
            some => some.to_vec(),
        };
        let name = &l.type_name;
        let layers = match l.part {
            Part::Wall => p
                .types
                .wall
                .get(name)
                .map(|t| of(&t.material, t.thickness, &t.layers))?,
            Part::Roof | Part::Over => p
                .types
                .slab
                .get(name)
                .map(|t| of(&t.material, t.thickness, &t.layers))?,
            _ => return None,
        };
        let layers: Vec<Layer> = match l.part {
            // a floor over open air has the open air under it
            Part::Over => layers.into_iter().rev().collect(),
            _ => layers,
        };
        Some(Damp {
            part: l.part,
            type_name: name.clone(),
            wet: wet(p, &layers, l.part == Part::Roof),
            face: face(p, &layers),
        })
    };
    let mut all: Vec<Damp> = e.lines.iter().filter_map(one).collect();
    let key = |d: &Damp| match &d.wet {
        Ok(Some(w)) => (!w.fine() || d.cold(), w.gathers),
        _ => (d.cold(), 0.0),
    };
    all.sort_by(|a, b| {
        let (a, b) = (key(a), key(b));
        b.0.cmp(&a.0).then(b.1.total_cmp(&a.1))
    });
    all
}
