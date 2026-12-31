// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Warm floors: `finish living floor oak warm 150`. What a floor gives by the space between its pipes and by what
//! lies on it, how warm its water has to be, and metres of pipe in loops. After the usual formula for pipes of
//! 16 mm in 45 mm of screed (EN 1264, by heart, text not read). A first estimate (D-009).

use crate::rooms::{BATHS, Heat};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Project};
use bimowl_geom::Geometry;
use bimowl_pipes::floors::COVERS;

/// W/m² a floor gives that is 9 K warmer than its room: 29 °C at 20, 33 at 24. Warmer is no comfort.
pub const MOST: f64 = 100.0;
/// °C of the water that goes in, at most: what a heat pump still gives well.
pub const WATER: f64 = 45.0;
/// K the water loses on its way through a loop.
const COOLS: f64 = 5.0;
/// Metres of the longest loop, and of its way from the manifold and back.
pub const LOOP: f64 = bimowl_pipes::floors::LONGEST;
const WAY: f64 = 10.0;
/// Share of a floor by the resistance of what lies on it (m²K/W): how the space between pipes counts.
const SPACE: [(f64, f64); 4] = [(0.0, 1.23), (0.05, 1.188), (0.1, 1.156), (0.15, 1.134)];
/// The warm floor of one room.
#[derive(Debug, Clone, PartialEq)]
pub struct Warm {
    pub room: usize,
    /// mm between pipes.
    pub every: f64,
    /// m² with pipes under them.
    pub area: f64,
    /// m²K/W of what lies on it.
    pub over: f64,
    /// °C of the room.
    pub inside: f64,
    /// Metres and loops as they are laid from a manifold.
    pub laid: Option<(f64, usize)>,
}

/// m²K/W of a floor by its word: carpet, wood, or what lets heat through.
fn over(word: &str) -> f64 {
    let has = |all: &[&str]| all.iter().any(|w| word.contains(w));
    if has(&["carpet", "cork"]) {
        0.12
    } else if has(&[
        "wood",
        "oak",
        "parquet",
        "board",
        "walnut",
        "beech",
        "herringbone",
        "laminate",
    ]) {
        0.09
    } else if has(&["vinyl", "lino"]) {
        0.02
    } else {
        0.01
    }
}

impl Warm {
    /// W/m² for each K the water is warmer than the room.
    fn each(&self) -> f64 {
        let r = self.over.clamp(0.0, 0.15);
        let at = SPACE
            .windows(2)
            .find(|w| r <= w[1].0)
            .unwrap_or(&SPACE[2..]);
        let share = (r - at[0].0) / (at[1].0 - at[0].0);
        let space = at[0].1 + (at[1].1 - at[0].1) * share;
        // 45 mm of screed that conducts 1.2 W/mK, over pipes of 16 mm
        let on = (1.0 / 10.8 + 0.045) / (1.0 / 10.8 + 0.045 / 1.2 + self.over);
        let power = 1.0 - self.every / 75.0;
        6.7 * on * (space.logarithm() * power).exponential() / 1.04
    }

    /// W/m² it gives at most: by its own warmth, or by that of the water.
    pub fn most(&self) -> f64 {
        let by = self.each() * (WATER - COOLS / 2.0 - self.inside).max(0.0);
        by.min(MOST)
    }

    pub fn watts(&self) -> f64 {
        self.most() * self.area
    }

    /// °C of the water that goes in, so that the floor gives so many W; no more than it can.
    pub fn water(&self, watts: f64) -> f64 {
        let asks = (watts / self.area.max(0.1)).min(self.most());
        self.inside + asks / self.each() + COOLS / 2.0
    }

    /// Metres of pipe under the room and in how many loops, none longer than [`LOOP`].
    pub fn pipe(&self) -> (f64, usize) {
        if let Some(laid) = self.laid {
            return laid;
        }
        let m = self.area * 1000.0 / self.every;
        let loops = (m / (LOOP - WAY)).ceil().max(1.0);
        (m + loops * WAY, loops as usize)
    }
}

/// The warm floor of a room of so many m² and °C, if its finish says one.
pub(crate) fn of(p: &Project, g: &Geometry, room: usize, area: f64, inside: f64) -> Option<Warm> {
    let f = p.worn(&p.elements[room])?;
    let every = f.warm?;
    let stands = p.pieces_in(room).filter(|i| !g.items[*i].parts.is_empty());
    let covered: f64 = stands
        .filter_map(|i| p.types.piece(p.elements[i].type_name()?))
        .filter(|t| COVERS.contains(&t.shape))
        .map(|t| match t.arm() {
            Some(a) => (t.width + t.depth - a) * a / 1e6,
            None => t.width * t.depth / 1e6,
        })
        .sum();
    let usage = match &p.elements[room].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    };
    // what no word says is as tile in a bath, else as wood
    let bare = if BATHS.contains(&usage) { 0.01 } else { 0.09 };
    Some(Warm {
        room,
        every,
        area: (area - covered).max(0.0),
        over: f.floor.as_deref().map_or(bare, over),
        inside,
        laid: None,
    })
}

/// Floors as they are laid, where a manifold feeds them: the m² with loops under them, their metres and number.
pub fn as_laid(h: &mut Heat, p: &Project, g: &Geometry) {
    if h.rooms.iter().all(|n| n.floor.is_none()) {
        return;
    }
    let all = bimowl_pipes::floors::floors(p, g).loops;
    for n in &mut h.rooms {
        let its = || all.iter().filter(|l| l.room == n.room);
        if let (Some(f), true) = (&mut n.floor, its().next().is_some()) {
            f.area = its().map(bimowl_pipes::floors::Loop::area).sum();
            f.laid = Some((
                its().map(bimowl_pipes::floors::Loop::metres).sum(),
                its().count(),
            ));
        }
    }
}
