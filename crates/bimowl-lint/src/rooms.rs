// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What one has to walk through. On the raster of `access` each room is a place, and so is each
//! gap between them: a door in a wall, a corridor without a name, the ground outside.
//!
//! - W0562: a stair one only gets to from outside through somebody's home, or not at all
//! - W0563: a bedroom one reaches only through another bedroom, or any room only through a bath
//!
//! A door to a balcony or a garden is no way to a room.

use crate::access::{OUT, Painted, Raster, SHUT, foot, ring};
use crate::free;
use bimowl_core::model::{ElementData, Point2, Project};
use bimowl_geom::Geometry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Warn<'a> = dyn FnMut(usize, &'static str, String, &str) + 'a;

/// Rooms with water one does not cross on the way to another.
const WET: [&str; 3] = ["bath", "wc", "shower"];
/// What may lie behind a bath.
const BEHIND: [&str; 6] = ["bath", "wc", "shower", "sauna", "plant", "dressing"];
/// Rooms that are no place to come from: they lie behind another room themselves.
const INNER: [&str; 7] = [
    "bedroom", "bath", "wc", "shower", "store", "dressing", "study",
];
/// Outside, though a space.
const OPEN: [&str; 5] = ["balcony", "terrace", "garden", "loggia", "roof-terrace"];

fn usage(p: &Project, i: usize) -> &str {
    match &p.elements[i].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    }
}

/// The places of a level and which of them touch.
#[derive(Clone)]
struct Plan {
    /// The element of each place, `None` for a gap.
    room: Vec<Option<usize>>,
    next: Vec<BTreeSet<usize>>,
    /// Places with a stair, a ramp or a lift in or beside them.
    climb: BTreeSet<usize>,
    /// The ground outside.
    outside: Option<usize>,
    of: Vec<usize>,
    r: Raster,
}

const NONE: usize = usize::MAX;

/// Outlines of the rooms and of the balconies of a level.
type Shapes = (Vec<Vec<Vec<Point2>>>, Vec<Vec<Vec<Point2>>>);

impl Plan {
    /// `last` is that of the storey before with its shapes: storeys alike have the same places.
    fn new(
        p: &Project,
        g: &Geometry,
        r: Raster,
        rooms: &[usize],
        level: &str,
        last: Option<&(Shapes, Plan)>,
    ) -> (Shapes, Plan) {
        let rings = |i: usize| g.items[i].solids.iter().map(ring);
        let balconies: Vec<usize> = (p.numbered_on(level))
            .filter(|(_, e)| matches!(&e.data, ElementData::Slab(s) if s.balcony))
            .map(|x| x.0)
            .collect();
        let of = |all: &[usize]| all.iter().map(|i| rings(*i).collect()).collect();
        let shapes = (of(rooms), of(&balconies));
        if let Some((like, plan)) = last
            && *like == shapes
            && plan.r == r
        {
            let mut plan = plan.clone();
            for (old, new) in plan.room.iter_mut().zip(rooms) {
                *old = Some(*new);
            }
            return (shapes, plan);
        }
        let mut of = vec![NONE; r.v.len()];
        let mut room = Vec::new();
        for i in rooms {
            for f in rings(*i) {
                for c in r.within(&f) {
                    if r.v[c] != SHUT && of[c] == NONE {
                        of[c] = room.len();
                    }
                }
            }
            room.push(Some(*i));
        }
        // a balcony is no way from room to room
        let mut shut = vec![false; r.v.len()];
        for f in balconies.iter().flat_map(|i| rings(*i)) {
            for c in r.within(&f) {
                shut[c] = of[c] == NONE;
            }
        }
        let near = |c: usize| {
            let (i, j) = (c % r.nx, c / r.nx);
            [
                (i > 0).then(|| c - 1),
                (i + 1 < r.nx).then(|| c + 1),
                (j > 0).then(|| c - r.nx),
                (j + 1 < r.ny).then(|| c + r.nx),
            ]
        };
        let mut todo = Vec::new();
        for s in 0..of.len() {
            if of[s] != NONE || r.v[s] == SHUT || shut[s] {
                continue;
            }
            let n = room.len();
            room.push(None);
            of[s] = n;
            todo.push(s);
            while let Some(c) = todo.pop() {
                for t in near(c).into_iter().flatten() {
                    if of[t] == NONE && r.v[t] != SHUT && !shut[t] {
                        of[t] = n;
                        todo.push(t);
                    }
                }
            }
        }
        let outside = Some(of[0]).filter(|k| *k != NONE);
        let mut next = vec![BTreeSet::new(); room.len()];
        let mut climb = BTreeSet::new();
        for c in 0..of.len() {
            let a = of[c];
            if a == NONE {
                continue;
            }
            if r.v[c] == OUT && outside != Some(a) {
                climb.insert(a);
            }
            for t in near(c).into_iter().flatten() {
                if of[t] != NONE && of[t] != a {
                    next[a].insert(of[t]);
                }
            }
        }
        let plan = Plan {
            room,
            next,
            climb,
            outside,
            of,
            r,
        };
        (shapes, plan)
    }

    /// The places one crosses from one place to the nearest that is `there`, none that is `shut`.
    fn way(
        &self,
        from: usize,
        shut: &dyn Fn(usize) -> bool,
        there: &dyn Fn(usize) -> bool,
    ) -> Option<Vec<usize>> {
        let mut back = vec![NONE; self.room.len()];
        let mut todo = VecDeque::from([from]);
        back[from] = from;
        while let Some(k) = todo.pop_front() {
            if there(k) {
                let (mut v, mut k) = (vec![k], k);
                while k != from {
                    k = back[k];
                    v.push(k);
                }
                v.reverse();
                return Some(v);
            }
            for n in &self.next[k] {
                if back[*n] == NONE && !shut(*n) {
                    back[*n] = k;
                    todo.push_back(*n);
                }
            }
        }
        None
    }
}

pub(crate) fn rooms(p: &Project, g: &Geometry, painted: Painted, warn: &mut Warn) {
    if free(p) {
        return;
    }
    let mut ground: BTreeMap<&str, Plan> = BTreeMap::new();
    let mut last = None;
    for (l, rooms, r) in painted {
        let now = Plan::new(p, g, r, &rooms, &l.name, last.as_ref());
        inner(p, &now.1, warn);
        if now.1.outside.is_some() {
            ground.insert(&l.name, now.1.clone());
        }
        last = Some(now);
    }
    entrance(p, g, &ground, warn);
}

/// W0563.
fn inner(p: &Project, plan: &Plan, warn: &mut Warn) {
    let of = |k: usize| plan.room[k].map_or("", |i| usage(p, i));
    let away = |k: usize| plan.outside == Some(k) || OPEN.contains(&of(k));
    for (k, i) in plan.room.iter().enumerate() {
        let Some(i) = i else { continue };
        let bed = of(k) == "bedroom";
        if BEHIND.contains(&of(k)) || OPEN.contains(&of(k)) {
            continue;
        }
        let own = |n: usize| WET.contains(&of(n)) || bed && of(n) == "bedroom";
        let there = |n: usize| {
            n != k && plan.room[n].is_some() && !INNER.contains(&of(n)) || plan.climb.contains(&n)
        };
        if plan.way(k, &|n| away(n) || own(n), &there).is_some() {
            continue;
        }
        // without a way at all it is a matter for W0539
        let Some(way) = plan.way(k, &away, &there) else {
            continue;
        };
        let by = way[1..].iter().find(|n| own(**n));
        let Some(through) = by.and_then(|n| plan.room[*n]).map(|n| p.elements[n].id()) else {
            continue;
        };
        let msg = format!("{} is reached only through {through}", p.elements[*i].id());
        let hint = "a door to a hall, a landing or the living room; or a hall that goes on past it";
        warn(*i, "W0563", msg, hint);
    }
}

/// W0562. Stairs join the levels near the ground: one may come in half a storey up.
fn entrance(p: &Project, g: &Geometry, ground: &BTreeMap<&str, Plan>, warn: &mut Warn) {
    let homes = bimowl_homes::homes(p, g);
    let private: BTreeSet<usize> = match homes.len() {
        // the garden door of a house will do
        0 | 1 => BTreeSet::new(),
        _ => homes.iter().flat_map(|h| h.rooms.iter().copied()).collect(),
    };
    // each stair: where it stands on the levels near the ground
    let mut stairs: Vec<(usize, Vec<(&str, usize)>)> = Vec::new();
    let mut open = BTreeSet::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Stair(s) = &e.data else {
            continue;
        };
        let mut feet = Vec::new();
        for l in [e.level.as_str(), s.to_level.as_str()] {
            if let Some((name, plan)) = ground.get_key_value(l) {
                let at = foot(p, &plan.r, i, l).map(|c| plan.of[c]);
                match at.filter(|k| *k != NONE) {
                    Some(k) => feet.push((*name, k)),
                    // in doubt
                    None => _ = open.insert(i),
                }
            }
        }
        if !feet.is_empty() {
            stairs.push((i, feet));
        }
    }
    let shut = |plan: &Plan, k: usize| plan.room[k].is_some_and(|i| private.contains(&i));
    let reach = |alone: bool| {
        let mut open = open.clone();
        loop {
            let n = open.len();
            for (i, feet) in &stairs {
                let ok = feet.iter().any(|(l, k)| {
                    let plan = &ground[l];
                    let beside = |n: usize| {
                        let on = |(m, q): &(&str, usize)| m == l && *q == n;
                        stairs
                            .iter()
                            .any(|(j, f)| j != i && open.contains(j) && f.iter().any(on))
                    };
                    let there = |n: usize| plan.outside == Some(n) || beside(n);
                    alone && shut(plan, *k)
                        || plan.way(*k, &|n| alone && shut(plan, n), &there).is_some()
                });
                if ok {
                    open.insert(*i);
                }
            }
            if open.len() == n {
                break open;
            }
        }
    };
    let (own, any) = (reach(true), reach(false));
    for (i, feet) in &stairs {
        if own.contains(i) {
            continue;
        }
        let id = p.elements[*i].id();
        let level = feet[0].0;
        let msg = match any.contains(i) {
            true => {
                format!("from outside one gets to stair {id} on {level} only through a home")
            }
            false => format!("no door leads from outside to stair {id} on {level}"),
        };
        let hint = format!(
            "the building needs an entrance: `door <type> on <outer axis> between … at …` from its stairs or hall, in `override {level}`"
        );
        warn(*i, "W0562", msg, &hint);
    }
}
