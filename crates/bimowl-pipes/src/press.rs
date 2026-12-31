// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What pressure a heating asks of its pump: friction along the way to each radiator and back, by the size
//! and the flow of every piece, more for bends, and what valve, radiator and boiler take (docs/PIPES.md).

use crate::{COOLS, Leg, Medium, Net, SIZES, Source};
use bimowl_core::model::{Mm, Point2};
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

/// Every radiator of a heating, what takes most first.
pub fn ways(n: &Net) -> Vec<Way> {
    let Source::Piece(boiler) = n.source else {
        return Vec::new();
    };
    if n.medium != Medium::Heating {
        return Vec::new();
    }
    let pa = |size: usize, watts: f64, mm: Mm| {
        // more than bimowl has a size for: the widest stands for it
        let (outside, wall) = SIZES[size.min(SIZES.len() - 1)];
        let one = friction(
            (outside - 2.0 * wall) / 1000.0,
            flow(watts),
            (DENSITY, VISCOSITY),
        );
        one * mm / 1000.0 * 2.0 * (1.0 + BENDS)
    };
    let along = |l: &Leg, mm: Mm| pa(l.size(n.medium), l.watts, mm);
    let mut out = Vec::new();
    // Pa at the foot of the riser, on the level of the boiler
    let mut foot = 0.0;
    let ground = n.risers.first().map(|r| r.from.clone());
    for (k, level) in n.levels.iter().enumerate() {
        let home = ground.as_ref().map_or(k == 0, |g| *g == level.level);
        let root = match home {
            true => 0.0,
            false => foot + up(n, &level.level, &pa),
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
            match b.to == boiler {
                true => foot = at,
                false => out.push(Way {
                    to: b.to,
                    pipes: at,
                }),
            }
        }
    }
    out.sort_by(|a, b| b.pipes.total_cmp(&a.pipes).then(a.to.cmp(&b.to)));
    out
}

/// Pa of the riser from the level of the boiler to another.
fn up(n: &Net, to: &str, pa: &dyn Fn(usize, f64, Mm) -> f64) -> f64 {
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
