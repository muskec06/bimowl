// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What a plan of access shows of one level: the ways, the circles and the rooms not reached.

use crate::{Bay, Turn, Way, asked, bays, ground, left_out, turns};
use bimowl_core::model::{ElementData, Mm, Point2, Project};
use bimowl_geom::Geometry;

pub struct Sheet {
    /// From where the level is entered into each room reached, and its element.
    pub ways: Vec<(usize, Vec<Point2>)>,
    /// Rooms one does not get into.
    pub lost: Vec<usize>,
    /// The circles asked for on this level.
    pub turns: Vec<Turn>,
    /// Bays with room for a chair, and their ways to a lift.
    pub bays: Vec<Bay>,
    /// The step got over.
    pub step: Mm,
}

/// The sheet of a level; `None` without rooms.
pub fn sheet(p: &Project, g: &Geometry, level: &str) -> Option<Sheet> {
    let l = p.levels.iter().position(|x| x.name == level)?;
    let rooms: Vec<usize> = p
        .numbered_on(level)
        .filter(|(_, e)| match &e.data {
            ElementData::Space(s) => !s.massing && !left_out(&s.usage),
            _ => false,
        })
        .map(|(i, _)| i)
        .collect();
    if rooms.is_empty() {
        return None;
    }
    let step = asked(p).and_then(|r| r.max).unwrap_or(crate::STEP);
    let found = ground::ways(p, g, step);
    let (got, lost) = (rooms.iter().copied()).partition(|i| found.room(l, *i) == Way::Free);
    let got: Vec<usize> = got;
    let mut all = bays::bays(p, g, &found);
    all.retain(|b| p.elements[b.row].level == level);
    Some(Sheet {
        ways: found.rooms_from_entry(l, &got),
        lost,
        turns: turns(p, g).into_iter().filter(|t| t.level == l).collect(),
        bays: all,
        step,
    })
}
