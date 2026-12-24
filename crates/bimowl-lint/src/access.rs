// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! W0539: rooms nobody can enter. Each level is walked on a raster: walls stop, doors and
//! openings down to the floor let through, and the way out is a stair, a ramp, a stair well or
//! lift, or the ground outside. Rooms with no wall between them are one room by themselves.
//! In doubt it stays quiet: a level without walls, or without floors, is open.

use crate::free;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, OpeningHost, Point2, Project, Track};
use bimowl_geom::{Geometry, Prism, Profile};
use std::collections::BTreeMap;

/// Raster (mm), wider on a level with more than `CELLS` of them; still under half a door.
const CELL: Mm = 100.0;
const CELLS: f64 = 400_000.0;
/// A door may stand this much above the floor, and a level this far from the ground outside.
const SILL: Mm = 300.0;
const STEP: Mm = 1500.0;
/// What is lower than this over the floor can be stepped over or is only a screen.
const HEAD: Mm = 1800.0;
/// Free ground kept round the building.
const MARGIN: Mm = 1000.0;

type Warn<'a> = dyn FnMut(usize, &'static str, String, &str) + 'a;

const SHUT: u8 = 0;
const FREE: u8 = 1;
const OUT: u8 = 2;

struct Raster {
    x: Mm,
    y: Mm,
    cell: Mm,
    nx: usize,
    ny: usize,
    v: Vec<u8>,
}

impl Raster {
    fn over(ring: &[&[Point2]]) -> Option<Raster> {
        let all = || ring.iter().flat_map(|r| r.iter());
        let end = |f: fn(f64, f64) -> f64, k: fn(&Point2) -> f64| all().map(k).reduce(f);
        let (x0, x1) = (end(f64::min, |q| q.x)?, end(f64::max, |q| q.x)?);
        let (y0, y1) = (end(f64::min, |q| q.y)?, end(f64::max, |q| q.y)?);
        let (w, d) = (x1 - x0 + 2.0 * MARGIN, y1 - y0 + 2.0 * MARGIN);
        let cell = CELL.max((w * d / CELLS).sqrt());
        let (nx, ny) = ((w / cell).ceil() as usize, (d / cell).ceil() as usize);
        Some(Raster {
            x: x0 - MARGIN,
            y: y0 - MARGIN,
            cell,
            nx,
            ny,
            v: vec![SHUT; nx * ny],
        })
    }

    fn at(&self, p: Point2) -> Option<usize> {
        let (i, j) = ((p.x - self.x) / self.cell, (p.y - self.y) / self.cell);
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.nx && (j as usize) < self.ny)
            .then(|| j as usize * self.nx + i as usize)
    }

    /// Cells whose middle lies in `ring`, row by row.
    fn within(&self, ring: &[Point2]) -> Vec<usize> {
        let mut out = Vec::new();
        let column = |x: Mm| ((x - self.x) / self.cell - 0.5).ceil().max(0.0) as usize;
        for j in 0..self.ny {
            let y = self.y + (j as f64 + 0.5) * self.cell;
            let mut cut: Vec<Mm> = Vec::new();
            for k in 0..ring.len() {
                let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                if (a.y > y) != (b.y > y) {
                    cut.push(a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x));
                }
            }
            cut.sort_by(f64::total_cmp);
            for [a, b] in cut.as_chunks::<2>().0 {
                let (i0, i1) = (column(*a), column(*b).min(self.nx));
                out.extend((i0..i1).map(|i| j * self.nx + i));
            }
        }
        out
    }

    fn set(&mut self, cells: &[usize], to: u8) {
        for c in cells {
            self.v[*c] = to;
        }
    }

    /// Cells along a line, `v` beside it, between `u0` and `u1`: no gap between neighbours.
    fn along(&self, line: &Track, (u0, u1): (Mm, Mm), v: Mm) -> Vec<usize> {
        let n = ((u1 - u0) / (self.cell / 4.0)).ceil().max(1.0);
        (0..=n as usize)
            .filter_map(|k| self.at(line.at(u0 + (u1 - u0) * k as f64 / n, v).0))
            .collect()
    }

    /// The number of the region of each free cell, from 1, and which of them have a way out.
    fn regions(&self) -> (Vec<u32>, Vec<bool>) {
        let (mut of, mut out) = (vec![0u32; self.v.len()], vec![false]);
        let mut todo = Vec::new();
        for s in 0..self.v.len() {
            if self.v[s] == SHUT || of[s] != 0 {
                continue;
            }
            let n = out.len() as u32;
            out.push(false);
            of[s] = n;
            todo.push(s);
            while let Some(c) = todo.pop() {
                out[n as usize] |= self.v[c] == OUT;
                let (i, j) = (c % self.nx, c / self.nx);
                let next = [
                    (i > 0).then(|| c - 1),
                    (i + 1 < self.nx).then(|| c + 1),
                    (j > 0).then(|| c - self.nx),
                    (j + 1 < self.ny).then(|| c + self.nx),
                ];
                for t in next.into_iter().flatten() {
                    if self.v[t] != SHUT && of[t] == 0 {
                        of[t] = n;
                        todo.push(t);
                    }
                }
            }
        }
        (of, out)
    }
}

fn ring(s: &Prism) -> Vec<Point2> {
    match &s.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, radius } => (0..24)
            .map(|i| f64::from(i) * std::f64::consts::PI / 12.0)
            .map(|t| Point2::new(center.x + radius * t.cosine(), center.y + radius * t.sine()))
            .collect(),
    }
}

pub(crate) fn access(p: &Project, g: &Geometry, warn: &mut Warn) {
    if free(p) {
        return;
    }
    let mut rooms: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        if matches!(&e.data, ElementData::Space(s) if !s.massing) && !g.items[i].solids.is_empty() {
            rooms.entry(e.level.as_str()).or_default().push(i);
        }
    }
    for l in &p.levels {
        if let Some(r) = rooms.get(l.name.as_str()) {
            level(p, g, &l.name, l.elevation, r, warn);
        }
    }
}

fn level(p: &Project, g: &Geometry, name: &str, z: Mm, rooms: &[usize], warn: &mut Warn) {
    let stops = |s: &Prism| s.z0 <= z + CELL * 10.0 && s.z1 >= z + HEAD;
    // walls of this level, and those that come up through it
    let walls: Vec<(usize, Track)> = (p.elements.iter().enumerate())
        .filter(|(i, _)| g.items[*i].solids.iter().any(stops))
        .filter_map(|(i, e)| match &e.data {
            ElementData::Wall(w) => Some((i, p.wall_track(&w.path)?)),
            _ => None,
        })
        .collect();
    if walls.is_empty() {
        return;
    }
    let plan = |i: usize| g.items[i].solids.iter().map(ring);
    let mut floors: Vec<Vec<Point2>> = rooms.iter().flat_map(|i| plan(*i)).collect();
    for (i, e) in p.elements.iter().enumerate() {
        if e.level == name && e.kind() == Kind::Slab {
            floors.extend(plan(i));
        }
    }
    let all: Vec<&[Point2]> = floors.iter().map(Vec::as_slice).collect();
    let Some(mut r) = Raster::over(&all) else {
        return;
    };
    let ground = p.site.ground.as_ref().map_or(0.0, |x| x.elevation);
    if (z - ground).abs() <= STEP {
        r.v.fill(FREE);
        r.v[0] = OUT;
    }
    for f in &floors {
        let c = r.within(f);
        r.set(&c, FREE);
    }
    // ways up and down, before the walls: they stay where a wall crosses them
    for s in &p.shafts {
        if s.media.is_empty() && s.levels.iter().any(|x| x == name) {
            let c = r.within(&s.outline(p));
            r.set(&c, OUT);
        }
    }
    for (e, it) in p.elements.iter().zip(&g.items) {
        let to = match &e.data {
            ElementData::Stair(s) => &s.to_level,
            ElementData::Ramp(s) => &s.to_level,
            _ => continue,
        };
        if e.level == name || to == name {
            for s in &it.solids {
                let c = r.within(&ring(s));
                r.set(&c, OUT);
            }
            if let Some(s) = &it.slope {
                let c = r.along(&s.line, (0.0, s.length()), 0.0);
                r.set(&c, OUT);
            }
        }
    }
    for (i, line) in &walls {
        for s in g.items[*i].solids.iter().filter(|s| stops(s)) {
            let c = r.within(&ring(s));
            r.set(&c, SHUT);
        }
        let c = r.along(line, (0.0, line.length()), 0.0);
        r.set(&c, SHUT);
    }
    for (e, it) in p.elements.iter().zip(&g.items) {
        let host = match &e.data {
            ElementData::Door(d) => &d.wall,
            ElementData::Opening(o) => match &o.host {
                OpeningHost::Wall { wall, .. } => wall,
                OpeningHost::Slab { .. } => continue,
            },
            _ => continue,
        };
        let Some((w, line)) = walls
            .iter()
            .find(|(w, _)| p.elements[*w].name == *host && p.elements[*w].level == e.level)
        else {
            continue;
        };
        for s in &it.solids {
            if s.z0 > z + SILL || s.z1 < z + HEAD {
                continue;
            }
            let u: Vec<Mm> = ring(s).iter().map(|q| line.local(*q).0).collect();
            let (u0, u1) = u
                .iter()
                .fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
            let inset = ((u1 - u0) / 4.0).min(r.cell);
            let reach = crate::width(p, *w) / 2.0 + 1.5 * r.cell;
            let n = (2.0 * reach / (r.cell / 2.0)).ceil();
            for k in 0..=n as usize {
                let v = -reach + 2.0 * reach * k as f64 / n;
                let c = r.along(line, (u0 + inset, u1 - inset), v);
                let c: Vec<usize> = c.into_iter().filter(|c| r.v[*c] == SHUT).collect();
                r.set(&c, FREE);
            }
        }
    }
    let (of, mut out) = r.regions();
    // the region most of a room lies in
    let mut size: BTreeMap<u32, usize> = BTreeMap::new();
    let mut own: Vec<(usize, u32)> = Vec::new();
    for i in rooms {
        let mut n: BTreeMap<u32, usize> = BTreeMap::new();
        for f in plan(*i) {
            for c in r.within(&f) {
                if of[c] != 0 {
                    *n.entry(of[c]).or_default() += 1;
                }
            }
        }
        if let Some((k, _)) = n.iter().max_by_key(|(k, n)| (**n, std::cmp::Reverse(**k))) {
            own.push((*i, *k));
        }
        for (k, n) in n {
            *size.entry(k).or_default() += n;
        }
    }
    // no stair yet: the largest part is where people will be
    if !out.iter().any(|x| *x)
        && let Some((k, _)) = size
            .iter()
            .max_by_key(|(k, n)| (**n, std::cmp::Reverse(**k)))
    {
        out[*k as usize] = true;
    }
    let mut shut: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (i, k) in own {
        if !out[k as usize] {
            shut.entry(k).or_default().push(i);
        }
    }
    let mut shut: Vec<Vec<usize>> = shut.into_values().collect();
    shut.sort();
    for v in shut {
        let id = p.elements[v[0]].id();
        let more = match v.len() - 1 {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        let msg = format!("{id}{more} cannot be entered from a stair, a ramp or outside");
        warn(
            v[0],
            "W0539",
            msg,
            "`door <type> in <wall> at 500` between it and the way there; the walls round a stair or lift need one too",
        );
    }
}
