// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What the fan of a shaft has to give: friction along the ducts from each grille and up the stack, a bend or
//! a branch at the end of each piece, the grille and the hood over the roof (docs/PIPES.md).

use crate::ways::{Floor, Leg, ROUND, Sort, Stack, Ways};
use bimowl_core::model::{Mm, Point2, Project};
use bimowl_pipes::press::friction;
use std::f64::consts::PI;

/// Air of 20 °C: kg/m³ and m²/s.
const AIR: (f64, f64) = (1.2, 15.1e-6);
/// Pa a grille takes with the valve that lets each room have its share.
pub const GRILLE: f64 = 40.0;
/// Pa of the hood over the roof, or the flap there.
pub const HOOD: f64 = 20.0;
/// Two points nearer than this are one (mm).
const ONE: Mm = 1.0;

/// How much of its power a small fan with its motor gives to the air: assumed.
const GIVES: f64 = 0.5;

/// The fan over one shaft, for the grille that asks most.
#[derive(Debug, Clone, PartialEq)]
pub struct Fan {
    pub shaft: usize,
    pub sort: Sort,
    /// The room of that grille.
    pub room: usize,
    /// m³ an hour of all.
    pub flow: f64,
    /// Pa of the ducts on its level, and of the stack.
    pub ducts: f64,
    pub stack: f64,
}

impl Fan {
    pub fn all(&self) -> f64 {
        self.ducts + self.stack + GRILLE + HOOD
    }

    /// W of its motor: what moving the air against that takes, over what small fans make of their power.
    pub fn watts(&self) -> f64 {
        self.flow / 3600.0 * self.all() / GIVES
    }
}

/// Pa of a piece: friction, and once the pressure of its speed for the bend or branch at its end.
fn piece(w: &Ways, flow: f64, mm: Mm) -> f64 {
    let wide = w.size(flow).unwrap_or(ROUND[ROUND.len() - 1]) / 1000.0;
    let speed = flow / 3600.0 / (PI / 4.0 * wide * wide);
    let kg = flow / 3600.0 * AIR.0;
    friction(wide, kg, AIR) * mm / 1000.0 + AIR.0 / 2.0 * speed * speed
}

/// Pa from a grille to the shaft: legs lead there one after the other, and each grille is where one begins.
fn along(w: &Ways, legs: &[Leg], from: Point2) -> f64 {
    let far = |a: Point2, b: Point2| (a.x - b.x).abs() + (a.y - b.y).abs();
    let first = legs.iter();
    let first = first.min_by(|a, b| far(a.a, from).total_cmp(&far(b.a, from)));
    let (mut next, mut sum) = (first, 0.0);
    // no way has more pieces than there are
    for _ in 0..legs.len() {
        let Some(l) = next else { break };
        sum += piece(w, l.flow, l.length());
        next = legs.iter().find(|n| far(n.a, l.b) < ONE);
    }
    sum
}

/// Pa in a shaft between a level and the roof, or the level of its unit.
fn up(p: &Project, w: &Ways, s: &Stack, level: &str) -> f64 {
    let place = |l: &str| p.levels.iter().position(|x| x.name == l).unwrap_or(0);
    let here = place(level);
    let (from, to) = match s.unit.map(|u| place(&p.elements[u].level)) {
        Some(u) => (here.min(u), here.max(u)),
        None => (here, usize::MAX),
    };
    let on = s.up.iter().filter(|x| (from..to).contains(&place(&x.0)));
    on.map(|x| piece(w, x.2, x.1)).sum()
}

/// The fan of each stack of a shaft: extract, supply and what goes back.
pub fn fans(p: &Project, w: &Ways) -> Vec<Fan> {
    let one = |s: &Stack| {
        let ours = |f: &&Floor| f.shaft == s.shaft && f.sort == s.sort;
        let unit = s.unit.map(|u| p.elements[u].level.as_str());
        // on the level of the unit, from it to the shaft
        let across = unit.and_then(|l| w.floors.iter().filter(ours).find(|f| f.level == l));
        let across = across.map_or(0.0, |f| along(w, &f.legs, s.at));
        let each = w.floors.iter().filter(ours).flat_map(|f| {
            let there = unit.is_some_and(|l| l != f.level);
            let stack = up(p, w, s, &f.level);
            f.rooms().map(move |(room, q)| Fan {
                shaft: s.shaft,
                sort: s.sort,
                room,
                flow: s.total,
                ducts: along(w, &f.legs, q) + if there { across } else { 0.0 },
                stack,
            })
        });
        // of equal ones the first
        each.reduce(|a, b| if b.all() > a.all() + 1e-9 { b } else { a })
    };
    w.stacks.iter().filter_map(one).collect()
}
