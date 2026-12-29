// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The way of the cable of each circuit: from the board up to [`UNDER`] below the ceiling, along the
//! walls and over the doors on the lattice the pipes go on, and square down or up to each point. On
//! other levels it begins over the board, or in a shaft `for power`. Metres to order by, no design.

use crate::{Board, Circuit, Found, Sort};
use bimowl_core::model::{Mm, Point2, Project};
use bimowl_geom::layers::Slabs;
use bimowl_geom::{Geometry, furniture};
use bimowl_pipes::{Cables, Wired};
use std::collections::HashMap;

/// Cables along a wall lie so far under the ceiling (mm).
pub const UNDER: Mm = 300.0;
/// Cables lie so far before the face of a wall in plan (mm), as pipes for heating do.
const BESIDE: Mm = 100.0;
/// Where a cable comes into a machine that has no point (mm over the floor).
const INTO: Mm = 1500.0;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Way {
    /// Down to each point, by its place in [`Found::points`]; none for a machine without a point.
    pub drops: Vec<(Option<usize>, Mm)>,
    /// All its pieces, those up and down with them (mm).
    pub length: Mm,
    /// To the farthest point (mm).
    pub far: Mm,
    /// The level of the board first.
    pub on: Vec<On>,
    /// How many points no way leads to.
    pub lost: usize,
}

/// Off the face of a wall, to the line cables lie on: at the face itself they would slip along the ends
/// of walls.
fn off(q: Point2, out: Point2) -> Point2 {
    Point2::new(q.x + out.x * BESIDE, q.y + out.y * BESIDE)
}

/// What lies on one level.
#[derive(Debug, Clone, PartialEq)]
pub struct On {
    pub level: String,
    /// Straight pieces in plan.
    pub branches: Vec<Vec<(Point2, Point2)>>,
    /// With what goes down to the points, and here from the level before (mm).
    pub length: Mm,
}

/// An end of a cable: its room, its level, where, how high over the floor.
struct End {
    point: Option<usize>,
    room: Option<usize>,
    level: usize,
    at: Point2,
    z: Mm,
}

/// Ways of all circuits, board by board; none for a board nobody has written.
pub fn ways(p: &Project, g: &Geometry, f: &Found) -> Vec<Vec<Way>> {
    if f.boards.iter().all(|b| b.at.is_none()) {
        return vec![Vec::new(); f.boards.len()];
    }
    let frames = furniture::frames(p, &g.items);
    let back = |i: usize| -> Option<Point2> {
        let of = frames.iter().find(|x| x.0 == i)?;
        of.1.as_ref().ok().map(|x| off(x.back, x.front))
    };
    // storeys are often alike: their ways are found once
    let mut known = Known::new();
    let slabs = Slabs::new(p, &g.items);
    let of = |b: &Board| match b.at.and_then(|i| Some((i, back(i)?))) {
        Some((board, at)) => {
            let ends = b.circuits.iter().map(|c| ends(p, f, c, &back));
            of_board(
                p,
                g,
                &slabs,
                (board, at),
                &ends.collect::<Vec<_>>(),
                &mut known,
            )
        }
        None => Vec::new(),
    };
    f.boards.iter().map(of).collect()
}

type Known = HashMap<Vec<u64>, Vec<Wired>>;

fn number(p: &Project, i: usize) -> usize {
    let on = &p.elements[i].level;
    p.levels.iter().position(|l| l.name == *on).unwrap_or(0)
}

/// What a circuit leads to: its points, the switches of its lights, or its machine.
fn ends(p: &Project, f: &Found, c: &Circuit, back: &dyn Fn(usize) -> Option<Point2>) -> Vec<End> {
    let point = |i: usize| {
        let x = &f.points[i];
        End {
            point: Some(i),
            room: Some(x.room),
            level: number(p, x.room),
            at: x.out.map_or(x.at, |out| off(x.at, out)),
            z: x.z,
        }
    };
    let mut out: Vec<End> = c.points.iter().map(|i| point(*i)).collect();
    if c.sort == Sort::Lights {
        let on = |i: &usize| f.points[*i].sort == "switch" && c.rooms.contains(&f.points[*i].room);
        out.extend((0..f.points.len()).filter(on).map(point));
    }
    let machine = c.of.filter(|_| c.points.is_empty());
    out.extend(machine.and_then(|i| {
        Some(End {
            point: None,
            room: None,
            level: number(p, i),
            at: back(i)?,
            z: INTO,
        })
    }));
    out
}

/// How high over the floor the cables of a level lie: under the lowest ceiling they pass.
fn height(p: &Project, g: &Geometry, slabs: &Slabs, level: usize, ends: &[Vec<End>]) -> Mm {
    let here = ends.iter().flatten().filter(|e| e.level == level);
    let clear = here.filter_map(|e| {
        let i = e.room?;
        let e = &p.elements[i];
        Some(slabs.headroom(&e.level, &g.items[i]) - p.worn(e).map_or(0.0, |f| f.drop))
    });
    let least = clear.fold(Mm::MAX, Mm::min);
    let storey = if least < Mm::MAX { least } else { 2600.0 };
    storey - UNDER
}

fn of_board(
    p: &Project,
    g: &Geometry,
    slabs: &Slabs,
    (board, at): (usize, Point2),
    ends: &[Vec<End>],
    known: &mut Known,
) -> Vec<Way> {
    let home = number(p, board);
    let floor = p.levels[home].elevation;
    let top = g.items[board].solids.iter().map(|s| s.z1 - floor);
    let top = top.fold(0.0, Mm::max);
    let foot = riser(p, home, ends).unwrap_or(at);
    let run = height(p, g, slabs, home, ends);
    let mut out = vec![Way::default(); ends.len()];
    // how far the foot of the way to other levels is, for each circuit
    let mut before = vec![0.0; ends.len()];
    let used = |l: &usize| *l == home || ends.iter().flatten().any(|e| e.level == *l);
    // its own level first, then up, then down: each next one goes on from the one before
    let above: Vec<usize> = (home + 1..p.levels.len()).filter(used).collect();
    let below: Vec<usize> = (0..home).rev().filter(used).collect();
    let mut last = vec![floor + run; ends.len()];
    for l in [home].into_iter().chain(above).chain(below) {
        if l < home && last.iter().any(|z| *z > floor + run) {
            last.fill(floor + run);
        }
        let name = &p.levels[l].name;
        let (own, z) = (l == home, height(p, g, slabs, l, ends));
        let here: Vec<Vec<&End>> = (ends.iter())
            .map(|v| v.iter().filter(|e| e.level == l).collect())
            .collect();
        let to: Vec<Vec<Point2>> = (ends.iter().zip(&here))
            .map(|(all, v)| {
                let on = own && foot != at && all.iter().any(|e| e.level != home);
                v.iter().map(|e| e.at).chain(on.then_some(foot)).collect()
            })
            .collect();
        let root = if own { at } else { foot };
        let laid = lay(p, g, name, root, &to, known);
        for (k, w) in laid.iter().enumerate() {
            let way = &mut out[k];
            let goes = own || !here[k].is_empty();
            if !goes || ends[k].is_empty() {
                continue;
            }
            let flat = w.branches.iter().flatten();
            let mut length: Mm = flat
                .map(|(a, b)| (a.x - b.x).abs() + (a.y - b.y).abs())
                .sum();
            // up from the board, or on from the level before
            let abs = p.levels[l].elevation + z;
            let rise = if own {
                (run - top).abs()
            } else {
                (abs - last[k]).abs()
            };
            last[k] = abs;
            length += rise;
            let so_far = match own {
                true => rise,
                false => (run - top).abs() + before[k] + (abs - floor - run).abs(),
            };
            for (e, far) in here[k].iter().zip(&w.far) {
                let Some(far) = far else {
                    way.lost += 1;
                    continue;
                };
                let drop = (z - e.z).abs();
                length += drop;
                way.drops.push((e.point, drop));
                way.far = way.far.max(so_far + far + drop);
            }
            if own && to[k].len() > here[k].len() {
                before[k] = w.far.last().copied().flatten().unwrap_or(0.0);
            }
            way.length += length;
            way.on.push(On {
                level: name.clone(),
                branches: w.branches.clone(),
                length,
            });
        }
    }
    out
}

fn lay(
    p: &Project,
    g: &Geometry,
    level: &str,
    root: Point2,
    to: &[Vec<Point2>],
    known: &mut Known,
) -> Vec<Wired> {
    if to.iter().all(Vec::is_empty) {
        return vec![Wired::default(); to.len()];
    }
    let mut floor = Cables::new(p, g, level, root, &to.concat());
    let mut key = floor.key();
    key.extend([root.x.to_bits(), root.y.to_bits()]);
    for v in to {
        key.push(v.len() as u64);
        key.extend(v.iter().flat_map(|q| [q.x.to_bits(), q.y.to_bits()]));
    }
    let laid = known.entry(key).or_insert_with(|| {
        let each = to.iter().map(|v| match v.is_empty() {
            true => Wired::default(),
            false => floor.lay(root, v),
        });
        each.collect()
    });
    laid.clone()
}

/// A shaft `for power` that opens all levels they go to.
fn riser(p: &Project, home: usize, ends: &[Vec<End>]) -> Option<Point2> {
    let opens = |s: &bimowl_core::model::Shaft, l: usize| s.levels.contains(&p.levels[l].name);
    let shaft = p.shafts.iter().find(|s| {
        s.media.iter().any(|m| m == "power")
            && opens(s, home)
            && ends.iter().flatten().all(|e| opens(s, e.level))
    })?;
    let ring = shaft.outline(p);
    let of = |f: fn(&Point2) -> Mm| {
        let all = || ring.iter().map(f);
        f64::midpoint(all().fold(Mm::MAX, Mm::min), all().fold(Mm::MIN, Mm::max))
    };
    Some(Point2::new(of(|q| q.x), of(|q| q.y)))
}
