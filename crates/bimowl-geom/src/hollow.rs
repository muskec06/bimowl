// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Rooms that stand in a larger one: a round film room in a hall. The hall goes round it, so its floor has a hole.
//! Where the rooms inside are most of the larger one, that one is their sum and has none; nor has a flat.

use crate::poly::covers;
use crate::{Item, Prism, Profile};
use bimowl_core::model::{ElementData, Point2, Project, room_group};

/// From this part of a room on what stands in it makes it a sum of rooms.
const SUM: f64 = 0.5;

fn ring(s: &Prism) -> Option<&[Point2]> {
    match &s.profile {
        Profile::Polygon { outer, .. } => Some(outer),
        Profile::Circle { .. } => None,
    }
}

/// The rooms of a level: element, outline, area.
type Here<'a> = Vec<(usize, &'a [Point2], f64)>;

/// Cuts the rooms inside a room out of its floor.
pub(crate) fn cut(p: &Project, items: &mut [Item]) {
    let mut holes: Vec<(usize, Vec<Vec<Point2>>)> = Vec::new();
    for l in &p.levels {
        let here: Here = (p.numbered_on(&l.name))
            .filter(|(_, e)| matches!(&e.data, ElementData::Space(s) if !s.massing))
            .filter_map(|(i, _)| match &items[i].solids[..] {
                [s] => Some((i, ring(s)?, s.profile.area())),
                _ => None,
            })
            .collect();
        let flat = |i: usize| match &p.elements[i].data {
            ElementData::Space(s) => room_group(&s.usage) == Some("home"),
            _ => false,
        };
        for (i, outer, area) in here.iter().filter(|x| !flat(x.0)) {
            let lies =
                |x: &&(usize, &[Point2], f64)| x.0 != *i && x.2 < *area && covers(outer, x.1);
            let all: Here = here.iter().filter(lies).copied().collect();
            // one inside another of them goes with that
            let own = |x: &&(usize, &[Point2], f64)| {
                !(all.iter()).any(|o| o.0 != x.0 && o.2 > x.2 && covers(o.1, x.1))
            };
            let own: Here = all.iter().filter(own).copied().collect();
            let sum: f64 = own.iter().map(|x| x.2).sum();
            if !own.is_empty() && sum < SUM * area {
                holes.push((*i, own.iter().map(|x| x.1.to_vec()).collect()));
            }
        }
    }
    for (i, h) in holes {
        if let Some(Profile::Polygon { holes, .. }) =
            items[i].solids.first_mut().map(|s| &mut s.profile)
        {
            *holes = h;
        }
    }
}

/// The holes in the floor of a room: the outlines of the rooms that stand in it.
pub fn holes(room: &Item) -> &[Vec<Point2>] {
    match room.solids.first().map(|s| &s.profile) {
        Some(Profile::Polygon { holes, .. }) => holes,
        _ => &[],
    }
}

/// Whether `inner` is one of the rooms cut out of `room`.
pub fn stands(room: &Item, inner: &Item) -> bool {
    let own = inner.solids.first().and_then(ring);
    own.is_some_and(|r| holes(room).iter().any(|h| h[..] == *r))
}
