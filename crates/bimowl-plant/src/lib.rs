// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What stands behind the pipes: kW of a boiler from the coldest day and from hot water, litres of hot water by
//! persons, the vessel by the water in pipes and radiators and the height over it (docs/PIPES.md). A first
//! estimate, no design (D-009). W0618: a boiler too small. W0619: too little hot water kept. W0620: too little
//! cold water kept, by a rule of the model.

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Project};
use bimowl_geom::Geometry;
use bimowl_heat::{envelope, need};
use bimowl_homes::homes;
use bimowl_pipes::press::at_once;
use bimowl_pipes::{Medium, Net, SIZES, Source};
use bimowl_services::{Fresh, fresh, takes};
use std::collections::BTreeSet;
use std::f64::consts::PI;

/// Litres of 60 °C a person takes in a day, where no rule says it.
pub const PERSON: f64 = 40.0;
/// Hours in which a tank is warm again, from 10 to 60 °C.
pub const HOURS: f64 = 3.0;
/// l/s of a shower, one at a time in each home, and how much it is warmed as it runs: from 10 to 45 °C.
const SHOWER: f64 = 0.15;
const WARMER: f64 = 35.0;
/// Litres in radiators of panels for each kW they give.
const PANELS: f64 = 3.5;
/// Litres in a boiler.
const INSIDE: f64 = 3.0;
/// How much water grows from 10 to 70 °C, as a share.
const GROWS: f64 = 0.0227;
/// Kept in the vessel for what is lost in a year: a share of all, and litres at least.
const SPARE: (f64, f64) = (0.005, 3.0);
/// Bar: over the height of the water, at least before filling, and where the valve of 3 bar still holds.
const OVER: f64 = 0.3;
const LEAST: f64 = 0.7;
const MOST: f64 = 2.5;
/// Litres of vessels and of tanks one can buy.
const VESSELS: [f64; 13] = [
    8.0, 12.0, 18.0, 25.0, 35.0, 50.0, 80.0, 100.0, 140.0, 200.0, 300.0, 400.0, 500.0,
];
const TANKS: [f64; 12] = [
    80.0, 100.0, 120.0, 150.0, 200.0, 300.0, 400.0, 500.0, 800.0, 1000.0, 1500.0, 2000.0,
];

/// What one boiler has to do.
#[derive(Debug, Clone, PartialEq)]
pub struct Plant {
    pub boiler: usize,
    /// W its homes need on the coldest day; `None` without `site cold`.
    pub coldest: Option<f64>,
    /// W that warm the air ducts bring to those rooms, on the same day.
    pub air: f64,
    /// Persons that have hot water from it; 0 if no tap has.
    pub persons: usize,
    /// Litres of it for each of them in a day.
    pub each: f64,
    /// Homes with such taps.
    pub homes: usize,
    /// Litres of water in pipes, radiators and boiler, and metres from it to the highest radiator.
    pub water: f64,
    pub high: f64,
}

/// A vessel: litres it has to have, and bar in it before water comes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vessel {
    pub litres: f64,
    pub bar: f64,
}

/// The least one can buy, or as many of the largest as it takes: `18 l`, `2 of 500 l`.
fn buy(litres: f64, all: &[f64]) -> (usize, f64) {
    let most = all[all.len() - 1];
    let n = (litres / most).ceil().max(1.0);
    let each = all.iter().find(|x| **x * n >= litres - 1e-9);
    (n as usize, *each.unwrap_or(&most))
}

fn name((n, each): (usize, f64)) -> String {
    match n {
        1 => format!("{each} l"),
        _ => format!("{n} of {each} l"),
    }
}

impl Plant {
    /// By what the water grows, what is kept for losses and the bar between empty and full; `None` where the
    /// water stands too high for a valve of 3 bar.
    pub fn vessel(&self) -> Option<Vessel> {
        let bar = (self.high / 10.0 + OVER).max(LEAST);
        let takes = self.water * GROWS + (self.water * SPARE.0).max(SPARE.1);
        (bar < MOST - 0.3).then_some(Vessel {
            litres: takes * (MOST + 1.0) / (MOST - bar),
            bar,
        })
    }

    /// The vessel one can buy.
    pub fn vessel_name(&self) -> Option<String> {
        self.vessel().map(|v| name(buy(v.litres, &VESSELS)))
    }

    /// Litres of hot water for a day.
    pub fn hot(&self) -> f64 {
        self.persons as f64 * self.each
    }

    pub fn tank_name(&self) -> String {
        name(buy(self.hot(), &TANKS))
    }

    /// W that warm so many litres in [`HOURS`].
    pub fn warms(&self) -> f64 {
        self.hot() * 50.0 * 4180.0 / (HOURS * 3600.0)
    }

    /// W for hot water without a tank: a shower in each home, as many as run at once.
    pub fn runs(&self) -> f64 {
        at_once(self.homes as f64 * SHOWER) * WARMER * 4180.0
    }

    /// W the boiler has to give: hot water goes before the radiators, so the larger of both.
    pub fn needs(&self, tank: bool) -> f64 {
        let hot = match (self.persons, tank) {
            (0, _) => 0.0,
            (_, true) => self.warms(),
            _ => self.runs(),
        };
        (self.coldest.unwrap_or(0.0) + self.air).max(hot)
    }
}

/// Litres in the pipes of a net, there and back.
fn holds(n: &Net) -> f64 {
    let each = n.metres(None).into_iter();
    each.map(|(k, m)| {
        let (outside, wall) = SIZES[k.min(SIZES.len() - 1)];
        let inside = (outside - 2.0 * wall) / 100.0;
        PI / 4.0 * inside * inside * m * 10.0
    })
    .sum()
}

/// `rule piece litres min 100 for tank`: litres kept for each person in pieces of this shape.
fn rule(p: &Project, shape: &str) -> Option<f64> {
    let mut all = p.rules.iter().filter(|r| r.measure == "litres");
    all.find(|r| r.types.iter().any(|t| t == shape))?.min
}

/// Cold water the tanks of a building keep.
#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    /// Tanks and their litres.
    pub tanks: Vec<(usize, f64)>,
    /// Persons in all homes.
    pub persons: usize,
    /// Litres each of them is to have, by the rule.
    pub least: Option<f64>,
}

impl Kept {
    pub fn litres(&self) -> f64 {
        self.tanks.iter().map(|t| t.1).sum()
    }

    /// Litres that are missing.
    pub fn short(&self) -> Option<f64> {
        let asked = self.least? * self.persons as f64;
        Some(asked - self.litres()).filter(|l| *l > 0.5)
    }
}

/// Every tank, and what the rule asks for all persons; `None` where there is neither.
pub fn kept(p: &Project, g: &Geometry) -> Option<Kept> {
    let each = p.elements.iter().enumerate();
    let tanks: Vec<_> = each
        .filter_map(|(i, e)| match &e.data {
            ElementData::Piece(x) => Some((i, p.types.keeps(&x.piece_type)?.0)),
            _ => None,
        })
        .collect();
    let least = rule(p, "tank");
    if tanks.is_empty() && least.is_none() {
        return None;
    }
    // one in each bedroom and one more
    let of = homes(p, g).into_iter().filter_map(|h| h.mix);
    Some(Kept {
        tanks,
        persons: of.map(|m| m.0 + 1).sum(),
        least,
    })
}

/// Every boiler that feeds radiators, by the heating and the water that were found.
pub fn plants(p: &Project, g: &Geometry, heating: &[Net], water: &[Net]) -> Vec<Plant> {
    if heating.is_empty() {
        return Vec::new();
    }
    let all = homes(p, g);
    let stands = |piece: usize| {
        let ElementData::Piece(x) = &p.elements[piece].data else {
            return None;
        };
        let level = &p.elements[piece].level;
        let mut here = p.numbered_on(level);
        let room =
            here.find(|(_, e)| e.name == x.room && matches!(e.data, ElementData::Space(_)))?;
        Some(room.0)
    };
    let in_home = |room: usize| all.iter().position(|h| h.rooms.contains(&room));
    let home = |piece: usize| in_home(stands(piece)?);
    // an office has rooms and no home: one boiler heats all of them, several what each has pieces in
    let aside = |n: &Net| -> BTreeSet<usize> {
        let rooms = n.fed.iter().filter_map(|f| stands(f.0));
        rooms.filter(|r| in_home(*r).is_none()).collect()
    };
    let alone = heating.iter().filter(|n| !aside(n).is_empty()).count() == 1;
    let cold = p.site.cold;
    let cold = cold.map(|at| need(p, g, &envelope(p, g), at, |_| 0.0).rooms);
    let fresh = warmed(p, g);
    let floor = |i: usize| p.level(&p.elements[i].level).map_or(0.0, |l| l.elevation);
    let mut out = Vec::new();
    for n in heating {
        let Source::Piece(boiler) = n.source else {
            continue;
        };
        if n.fed.is_empty() {
            continue;
        }
        let own: BTreeSet<usize> = n.fed.iter().filter_map(|f| home(f.0)).collect();
        let more = aside(n);
        let rooms = |i: usize| match in_home(i) {
            Some(h) => own.contains(&h),
            None => more.contains(&i) || (alone && !more.is_empty()),
        };
        let hot = water
            .iter()
            .filter(|w| w.medium == Medium::Hot && w.source == n.source);
        // a point for water that no piece has is one of its room
        let with: BTreeSet<usize> = hot
            .flat_map(|w| &w.fed)
            .filter_map(|f| home(f.0).or_else(|| all.iter().position(|h| h.rooms.contains(&f.0))))
            .collect();
        // one in each bedroom and one more
        let persons = with
            .iter()
            .map(|h| all[*h].mix.map_or(1, |m| m.0 + 1))
            .sum();
        let top = n
            .fed
            .iter()
            .map(|f| floor(f.0) - floor(boiler))
            .fold(0.0, f64::max);
        out.push(Plant {
            boiler,
            coldest: cold.as_ref().map(|all| {
                let here = all.iter().filter(|r| rooms(r.room));
                here.map(bimowl_heat::Need::watts).sum()
            }),
            air: fresh.as_ref().map_or(0.0, |(f, w)| w * f.share(rooms)),
            persons,
            each: rule(p, "boiler").unwrap_or(PERSON),
            homes: with.len(),
            water: holds(n) + n.watts / 1000.0 * PANELS + INSIDE,
            high: top / 1000.0 + 1.0,
        });
    }
    out
}

/// The air ducts bring, and W that warm it on the coldest day.
fn warmed(p: &Project, g: &Geometry) -> Option<(Fresh, f64)> {
    let f = fresh(p, g, &bimowl_services::rooms(p, g), &takes(p, g))?;
    let watts = f.watts(p.site.cold?, bimowl_heat::WARM);
    Some((f, watts))
}

/// What the type of a boiler says it gives and keeps, against what its homes need.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if let Some(k) = kept(p, g)
        && let Some(short) = k.short()
    {
        let first = k.tanks.first().and_then(|t| origins.get(t.0));
        let (file, line, col) = first.or(origins.first()).cloned().unwrap_or_default();
        let msg = format!(
            "{:.0} l of cold water kept for {} persons; the rule asks for {:.0} l, {:.0} l for each",
            k.litres(),
            k.persons,
            k.litres() + short,
            k.least.unwrap_or_default()
        );
        let hint = format!(
            "{short:.0} l more, e.g. type piece T shape tank litres {short:.0}, then furnish <room>: T on north"
        );
        out.push(Diagnostic::warning(file, line, col, "W0620", msg).with_hint(hint));
    }
    let says = |i: usize| {
        let name = p.elements[i].type_name()?;
        let (w, l) = (p.types.watts.get(name), p.types.litres.get(name));
        let boiler = p.types.piece(name).is_some_and(|t| t.shape == "boiler");
        (boiler && (w.is_some() || l.is_some())).then_some((w.copied(), l.copied()))
    };
    if !(0..p.elements.len()).any(|i| says(i).is_some()) {
        return out;
    }
    let water = bimowl_pipes::water(p, g);
    for x in plants(p, g, &bimowl_pipes::nets(p, g), &water) {
        let Some((watts, litres)) = says(x.boiler) else {
            continue;
        };
        let (file, line, col) = origins.get(x.boiler).cloned().unwrap_or_default();
        let id = p.elements[x.boiler].id();
        let needs = x.needs(litres.is_some());
        if let Some(w) = watts.filter(|w| *w < needs * 0.995) {
            let why = match x.coldest {
                Some(c) if c >= needs => "its homes on the coldest day",
                Some(c) if x.air > 0.0 && c + x.air >= needs => {
                    "its rooms with the air that ducts bring, on the coldest day,"
                }
                _ if litres.is_some() => "its tank",
                _ => "a shower it warms as it runs",
            };
            let msg =
                format!("{id} gives {w:.0} W and {why} asks for {needs:.0} W, a first estimate");
            let hint = match why.starts_with("a shower") {
                true => format!(
                    "a larger one, or one that keeps `litres {}`",
                    buy(x.hot(), &TANKS).1
                ),
                false => "a larger one, or less that goes out: `bimowl heat`".to_string(),
            };
            out.push(Diagnostic::warning(file.clone(), line, col, "W0618", msg).with_hint(hint));
        }
        if let Some(l) = litres.filter(|l| *l < x.hot() * 0.995) {
            let msg = format!(
                "{id} keeps {l:.0} l of hot water and {} persons take {:.0} l a day, a first estimate",
                x.persons,
                x.hot()
            );
            let hint = format!("a tank of {}", x.tank_name());
            out.push(Diagnostic::warning(file, line, col, "W0619", msg).with_hint(hint));
        }
    }
    out
}

#[cfg(test)]
mod tests;
