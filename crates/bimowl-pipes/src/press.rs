// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What pressure a heating asks of its pump, and the taps of a home of its meter: friction along the way to each radiator and back, by the size
//! and the flow of every piece, more for bends, and what valve, radiator and boiler take (docs/PIPES.md).

use crate::{COOLS, Leg, Medium, Net, SIZES, Source};
use bimowl_core::math::Exact;
use bimowl_core::model::{Mm, Point2, Project};
use std::f64::consts::PI;

/// Water of 50 °C: kg/m³ and m²/s.
pub const DENSITY: f64 = 988.0;
pub const VISCOSITY: f64 = 0.554e-6;
/// J/kgK of water.
const HOLDS: f64 = 4180.0;
/// Bends and tees, as a share of the friction.
pub const BENDS: f64 = 0.5;
/// Pa a radiator takes with its valve half shut, so that near ones do not take the water of far ones.
pub const VALVE: f64 = 5000.0;
/// Pa a boiler takes with its filter.
pub const BOILER: f64 = 10_000.0;
/// How near the start of a branch is to the leg it leaves (mm).
const ON: Mm = 1.0;

/// kg/s that bring so many watts.
pub fn flow(watts: f64) -> f64 {
    watts / (HOLDS * COOLS)
}

/// The same in m³/h.
pub fn cubic(watts: f64) -> f64 {
    flow(watts) / DENSITY * 3600.0
}

/// Pa for each metre of a smooth pipe with so much water of `kinds` (density, viscosity): Darcy and Weisbach,
/// with 64/Re where it runs quietly and Blasius beyond.
pub fn friction(inside: f64, kg: f64, (density, viscosity): (f64, f64)) -> f64 {
    if inside <= 0.0 || kg <= 0.0 {
        return 0.0;
    }
    let speed = kg / density / (PI / 4.0 * inside * inside);
    let re = speed * inside / viscosity;
    let rough = match re < 2320.0 {
        true => 64.0 / re,
        false => 0.3164 / re.sqrt().sqrt(),
    };
    rough / inside * density / 2.0 * speed * speed
}

/// The way to one radiator.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    pub to: usize,
    /// Pa of the pipes there and back, with bends.
    pub pipes: f64,
}

impl Way {
    /// Pa the pump has to give for it.
    pub fn all(&self) -> f64 {
        self.pipes + VALVE + BOILER
    }
}

type Pa<'a> = &'a dyn Fn(usize, f64, Mm) -> f64;

/// Every end of a net with the Pa of the pipes to it; `foot` is the end that is no radiator or tap but where
/// it goes to other levels.
fn walk(n: &Net, foot: usize, pa: Pa) -> Vec<(usize, f64)> {
    let along = |l: &Leg, mm: Mm| pa(l.size(n.medium), l.watts, mm);
    let mut out = Vec::new();
    // Pa at the foot of the riser, on the level the net begins on
    let mut below = 0.0;
    let ground = n.risers.first().map(|r| r.from.clone());
    for (k, level) in n.levels.iter().enumerate() {
        let home = ground.as_ref().map_or(k == 0, |g| *g == level.level);
        let root = match home {
            true => 0.0,
            false => below + up(n, &level.level, pa),
        };
        // legs that lie already, with the Pa at their start
        let mut laid: Vec<(Leg, f64)> = Vec::new();
        for b in &level.branches {
            let start = b.legs.first().map(|l| l.a);
            let mut at = start.and_then(|q| there(&laid, q, &along)).unwrap_or(root);
            for l in &b.legs {
                laid.push((*l, at));
                at += along(l, l.length());
            }
            if let Some(l) = b.legs.last() {
                at += along(l, b.up);
            }
            match b.to == foot {
                true => below = at,
                false => out.push((b.to, at)),
            }
        }
    }
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

/// Every radiator of a heating, what takes most first.
pub fn ways(n: &Net) -> Vec<Way> {
    let Source::Piece(boiler) = n.source else {
        return Vec::new();
    };
    if n.medium != Medium::Heating {
        return Vec::new();
    }
    let pa = |size: usize, watts: f64, mm: Mm| {
        let one = friction(inside(size), flow(watts), (DENSITY, VISCOSITY));
        one * mm / 1000.0 * 2.0 * (1.0 + BENDS)
    };
    let all = walk(n, boiler, &pa).into_iter();
    all.map(|(to, pipes)| Way { to, pipes }).collect()
}

/// Metres inside; more than bimowl has a size for: the widest stands for it.
fn inside(size: usize) -> f64 {
    let (outside, wall) = SIZES[size.min(SIZES.len() - 1)];
    (outside - 2.0 * wall) / 1000.0
}

/// Water of 10 °C, and of 60: kg/m³ and m²/s.
const COLD: (f64, f64) = (999.7, 1.307e-6);
const HOT: (f64, f64) = (983.2, 0.474e-6);
/// Pa that a metre of height takes.
const METRE: f64 = 9810.0;
/// Pa before a tap, so that it runs as it should.
pub const TAP: f64 = 100_000.0;
/// Pa a meter with its filter takes, and a boiler that warms the water as it runs.
pub const METER: f64 = 50_000.0;
pub const HEATER: f64 = 50_000.0;

/// What a tap asks for where its net begins.
#[derive(Debug, Clone, PartialEq)]
pub struct Tap {
    pub to: usize,
    /// Pa of the pipes to it, with bends.
    pub pipes: f64,
    /// Metres it is over the floor its net begins on; over its own if a shaft feeds each level by itself.
    pub high: f64,
}

impl Tap {
    /// Pa behind the meter, or in the shaft.
    pub fn all(&self) -> f64 {
        self.pipes + self.high * METRE + TAP
    }
}

/// l/s that run at once of so many in all (see [`crate::TAPS`]). The curve is one for 0.2 l/s and more: of less
/// all run, up to the one shower it gives there.
pub fn at_once(all: f64) -> f64 {
    let curve = 1.48 * (0.19 * all.max(0.2).logarithm()).exponential() - 0.94;
    curve.max(0.15).min(all.max(0.0))
}

/// Every tap of cold or hot water, what asks most first.
pub fn taps(p: &Project, n: &Net) -> Vec<Tap> {
    let water = match n.medium {
        Medium::Cold => COLD,
        Medium::Hot => HOT,
        _ => return Vec::new(),
    };
    let pa = |size: usize, load: f64, mm: Mm| {
        let kg = at_once(load) * water.0 / 1000.0;
        friction(inside(size), kg, water) * mm / 1000.0 * (1.0 + BENDS)
    };
    let floor = |level: &str| p.level(level).map_or(0.0, |l| l.elevation);
    let from = match n.source {
        Source::Piece(i) => Some(floor(&p.elements[i].level)),
        _ => None,
    };
    let mut out: Vec<Tap> = (walk(n, usize::MAX, &pa).into_iter())
        .map(|(to, pipes)| {
            let level = &p.elements[to].level;
            let ends = n.levels.iter().filter(|l| l.level == *level);
            let up = ends.flat_map(|l| &l.branches).filter(|b| b.to == to);
            let up = up.map(|b| b.up).fold(0.0, f64::max);
            let high = (from.map_or(0.0, |f| floor(level) - f) + up) / 1000.0;
            Tap { to, pipes, high }
        })
        .collect();
    out.sort_by(|a, b| b.all().total_cmp(&a.all()).then(a.to.cmp(&b.to)));
    out
}

/// Pa of the riser from the level of the boiler to another.
fn up(n: &Net, to: &str, pa: Pa) -> f64 {
    let mut at = to;
    let mut sum = 0.0;
    // from there back to where it begins
    while let Some(r) = n.risers.iter().find(|r| r.to == at) {
        sum += pa(r.size(n.medium), r.watts, r.height);
        at = &r.from;
    }
    sum
}

/// Pa at a point of what lies already.
fn there(laid: &[(Leg, f64)], q: Point2, along: &dyn Fn(&Leg, Mm) -> f64) -> Option<f64> {
    laid.iter().find_map(|(l, at)| {
        let far = |a: Point2| (a.x - q.x).abs() + (a.y - q.y).abs();
        let on = far(l.a) + far(l.b) <= l.length() + ON;
        on.then(|| at + along(l, far(l.a)))
    })
}
