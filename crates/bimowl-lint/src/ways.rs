// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Ways to an exit: how far one walks from the farthest point of each room to the nearest stair
//! or to the outside, on the raster of `access`, round walls, stairs and holes in the floor.
//! Furniture is not in the way, a door is a gap in its wall. A length, no judgement of an escape
//! way: smoke, fire doors and protected stairs are not looked at (D-009).

use crate::access::{OUT, Raster, SHUT, paint};
use bimowl_core::math::Exact;
use bimowl_core::model::{Element, ElementData, Mm, Point2, Project, Stair};
use bimowl_geom::Geometry;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// The farthest point of a room is taken this far from the walls.
const OFF: Mm = 400.0;

/// The way out of one room.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    /// Index of the space in `Project::elements`.
    pub room: usize,
    /// Length from its farthest point, where that is, and what it leads to; `None`: no way.
    pub far: Option<(Mm, Point2, String)>,
    /// Stairs and the outside that can be reached from the room.
    pub exits: usize,
}

/// A way out of a level: its name and the line one steps over.
pub(crate) struct Exit {
    pub name: String,
    pub cells: Vec<usize>,
}

pub fn ways(p: &Project, g: &Geometry) -> Vec<Way> {
    let mut all = Vec::new();
    // storeys are often alike: walk each plan once
    let mut last: Option<(Raster, Vec<Vec<usize>>, Vec<Walked>)> = None;
    for l in &p.levels {
        let rooms: Vec<usize> = (p.elements.iter().enumerate())
            .filter(|(i, e)| {
                e.level == l.name
                    && !g.items[*i].solids.is_empty()
                    && matches!(&e.data, ElementData::Space(s) if !s.massing)
            })
            .map(|(i, _)| i)
            .collect();
        let Some(r) = paint(p, g, &l.name, l.elevation, &rooms, true) else {
            continue;
        };
        let exits = exits(p, &l.name, &r);
        let lines: Vec<Vec<usize>> = exits.iter().map(|e| e.cells.clone()).collect();
        let walked = match last.take() {
            Some((a, b, walked)) if a.v == r.v && a.nx == r.nx && b == lines => walked,
            _ => walk(&r, &lines),
        };
        let (of, _) = r.regions();
        for i in rooms {
            let cells: Vec<usize> = (g.items[i].solids.iter())
                .flat_map(|s| r.within(&crate::access::ring(s)))
                .filter(|c| !matches!(r.v[*c], SHUT | OUT))
                .collect();
            // the farthest first: most of them need no look at the walls round them
            let mut cells: Vec<usize> = cells
                .into_iter()
                .filter(|c| walked[*c].exit != usize::MAX)
                .collect();
            cells.sort_by(|a, b| walked[*b].far.total_cmp(&walked[*a].far).then(a.cmp(b)));
            let most = cells.iter().find(|c| r.clear(**c, OFF)).or(cells.first());
            let far = most.map(|c| {
                let w = &walked[*c];
                (w.far, r.middle(*c), exits[w.exit].name.clone())
            });
            let here = most.map_or(0, |c| of[*c]);
            let near = exits
                .iter()
                .filter(|e| e.cells.iter().any(|c| of[*c] == here));
            all.push(Way {
                room: i,
                far,
                exits: if here == 0 { 0 } else { near.count() },
            });
        }
        last = Some((r, lines, walked));
    }
    all
}

/// The cells before the first step of a stair and past its last one, on a level it touches.
pub(crate) fn foots(p: &Project, e: &Element, s: &Stair, level: &str, r: &Raster) -> Vec<usize> {
    let Some(c) = p.climb(&e.level, s) else {
        return Vec::new();
    };
    let n = c.walk.len();
    let step = |at: Point2, inner: Point2| {
        let l = (at.x - inner.x).hypotenuse(at.y - inner.y).max(1e-9);
        let u = Point2::new((at.x - inner.x) / l, (at.y - inner.y) / l);
        let half = s.width / 2.0 - r.cell / 2.0;
        let k = (s.width / r.cell * 2.0).ceil() as i32;
        let mut cells: Vec<usize> = (0..=k)
            .filter_map(|i| {
                let v = half * (2.0 * f64::from(i) / f64::from(k) - 1.0);
                let x = at.x + u.x * r.cell * 0.75 - u.y * v;
                r.at(Point2::new(x, at.y + u.y * r.cell * 0.75 + u.x * v))
            })
            .filter(|c| r.v[*c] != SHUT)
            .collect();
        cells.sort_unstable();
        cells.dedup();
        cells
    };
    let mut out = Vec::new();
    if e.level == level {
        out.extend(step(c.walk[0], c.walk[1]));
    }
    if s.to_level == level {
        out.extend(step(c.walk[n - 1], c.walk[n - 2]));
    }
    out
}

/// The foot of each stair that goes up, the head of each that comes from below, the outside.
fn exits(p: &Project, level: &str, r: &Raster) -> Vec<Exit> {
    let mut out: Vec<Exit> = Vec::new();
    for e in &p.elements {
        let ElementData::Stair(s) = &e.data else {
            continue;
        };
        let cells = foots(p, e, s, level, r);
        if cells.is_empty() {
            continue;
        }
        let name = e.name.clone();
        match out.iter_mut().find(|x| x.name == name) {
            Some(x) => x.cells.extend(cells),
            None => out.push(Exit { name, cells }),
        }
    }
    let cells: Vec<usize> = (0..r.v.len()).filter(|c| r.v[*c] == OUT).collect();
    if !cells.is_empty() {
        let name = "outside".to_string();
        out.push(Exit { name, cells });
    }
    out
}

#[derive(Clone)]
pub(crate) struct Walked {
    pub far: Mm,
    /// The corner one walks straight to from here.
    pub by: usize,
    exit: usize,
}

/// Shortest ways from the exits to every cell, straight wherever nothing stands between: the
/// next corner is the one the neighbour walks to, if it can be seen from here.
pub(crate) fn walk(r: &Raster, exits: &[Vec<usize>]) -> Vec<Walked> {
    let none = Walked {
        far: Mm::MAX,
        by: usize::MAX,
        exit: usize::MAX,
    };
    let mut w = vec![none; r.v.len()];
    let mut done = vec![false; r.v.len()];
    let mut todo = BinaryHeap::new();
    for (k, cells) in exits.iter().enumerate() {
        for &c in cells {
            if w[c].exit == usize::MAX {
                w[c] = Walked {
                    far: 0.0,
                    by: c,
                    exit: k,
                };
                todo.push((Reverse(0u64), Reverse(c)));
            }
        }
    }
    let apart = |a: usize, b: usize| {
        let (i, j) = ((a % r.nx).abs_diff(b % r.nx), (a / r.nx).abs_diff(b / r.nx));
        (i as f64).hypotenuse(j as f64) * r.cell
    };
    while let Some((Reverse(d), Reverse(c))) = todo.pop() {
        let here = w[c].clone();
        if done[c] || d != key(here.far) {
            continue;
        }
        done[c] = true;
        let (i, j) = ((c % r.nx) as i64, (c / r.nx) as i64);
        for (di, dj) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let (x, y) = (i + di, j + dj);
            if x < 0 || y < 0 || x >= r.nx as i64 || y >= r.ny as i64 {
                continue;
            }
            let t = y as usize * r.nx + x as usize;
            if r.v[t] == SHUT || done[t] {
                continue;
            }
            // not through the corner between two walls
            let beside = [
                j as usize * r.nx + x as usize,
                y as usize * r.nx + i as usize,
            ];
            if di != 0 && dj != 0 && beside.iter().any(|b| r.v[*b] == SHUT) {
                continue;
            }
            let straight = w[here.by].far + apart(here.by, t);
            let (far, by) = if straight < w[t].far && sees(r, here.by, t) {
                (straight, here.by)
            } else {
                (here.far + apart(c, t), c)
            };
            if far + 1e-6 < w[t].far {
                w[t] = Walked {
                    far,
                    by,
                    exit: here.exit,
                };
                todo.push((Reverse(key(far)), Reverse(t)));
            }
        }
    }
    w
}

/// Tenths of a millimetre: an order that does not hang on the last bits.
fn key(far: Mm) -> u64 {
    (far * 10.0).round() as u64
}

fn sees(r: &Raster, a: usize, b: usize) -> bool {
    let (x0, y0) = ((a % r.nx) as f64, (a / r.nx) as f64);
    let (x1, y1) = ((b % r.nx) as f64, (b / r.nx) as f64);
    let n = ((x1 - x0).abs().max((y1 - y0).abs())).ceil().max(1.0);
    (1..n as usize).all(|k| {
        let t = k as f64 / n;
        let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
        r.v[y.round() as usize * r.nx + x.round() as usize] != SHUT
    })
}
