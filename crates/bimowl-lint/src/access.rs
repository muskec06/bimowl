// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! W0539: rooms nobody can enter. Each level is walked on a raster: walls stop, doors and
//! openings down to the floor let through, and the way out is a stair, a ramp, a stair well or
//! lift, or the ground outside. Rooms with no wall between them are one room by themselves.
//! In doubt it stays quiet: a level without walls, or without floors, is open.

use crate::free;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Level, Mm, OpeningHost, Point2, Project, Track};
use bimowl_geom::{Geometry, Prism, Profile};
use std::collections::BTreeMap;
use std::ops::Range;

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

pub(crate) const SHUT: u8 = 0;
const FREE: u8 = 1;
pub(crate) const OUT: u8 = 2;

/// The number of the region of each cell, and which regions have a way out.
type Regions = (Vec<u32>, Vec<bool>);

#[derive(Clone, PartialEq)]
pub(crate) struct Raster {
    x: Mm,
    y: Mm,
    pub cell: Mm,
    pub nx: usize,
    pub ny: usize,
    pub v: Vec<u8>,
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

    /// The middle of a cell.
    pub fn middle(&self, c: usize) -> Point2 {
        let (i, j) = ((c % self.nx) as f64 + 0.5, (c / self.nx) as f64 + 0.5);
        Point2::new(self.x + i * self.cell, self.y + j * self.cell)
    }

    /// Nothing shut nearer than `off`.
    pub fn clear(&self, c: usize, off: Mm) -> bool {
        let n = (off / self.cell).ceil() as usize;
        let (i, j) = (c % self.nx, c / self.nx);
        let (x, y) = (
            i.saturating_sub(n)..=(i + n).min(self.nx - 1),
            j.saturating_sub(n)..=(j + n).min(self.ny - 1),
        );
        y.into_iter()
            .all(|y| x.clone().all(|x| self.v[y * self.nx + x] != SHUT))
    }

    pub fn at(&self, p: Point2) -> Option<usize> {
        let (i, j) = ((p.x - self.x) / self.cell, (p.y - self.y) / self.cell);
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.nx && (j as usize) < self.ny)
            .then(|| j as usize * self.nx + i as usize)
    }

    /// Cells whose middle lies in `ring`, row by row.
    pub fn within(&self, ring: &[Point2]) -> Vec<usize> {
        self.runs(ring).into_iter().flatten().collect()
    }

    fn fill(&mut self, ring: &[Point2], to: u8) {
        for run in self.runs(ring) {
            self.v[run].fill(to);
        }
    }

    /// The same as runs of cells in a row.
    fn runs(&self, ring: &[Point2]) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        let mut cut: Vec<Mm> = Vec::new();
        let column = |x: Mm| ((x - self.x) / self.cell - 0.5).ceil().max(0.0) as usize;
        let ys = || ring.iter().map(|q| (q.y - self.y) / self.cell);
        let from = ys().fold(Mm::MAX, Mm::min).max(1.0) as usize - 1;
        let to = ys().fold(0.0, Mm::max) as usize + 2;
        for j in from..to.min(self.ny) {
            let y = self.y + (j as f64 + 0.5) * self.cell;
            cut.clear();
            for k in 0..ring.len() {
                let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                if (a.y > y) != (b.y > y) {
                    cut.push(a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x));
                }
            }
            cut.sort_by(f64::total_cmp);
            for [a, b] in cut.as_chunks::<2>().0 {
                let (i0, i1) = (column(*a), column(*b).min(self.nx));
                if i0 < i1 {
                    out.push(j * self.nx + i0..j * self.nx + i1);
                }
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
        let place = line.places();
        (0..=n as usize)
            .filter_map(|k| self.at(place(u0 + (u1 - u0) * k as f64 / n, v)))
            .collect()
    }

    /// The number of the region of each free cell, from 1, and which of them have a way out.
    pub fn regions(&self) -> Regions {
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

pub(crate) fn ring(s: &Prism) -> Vec<Point2> {
    match &s.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, radius } => (0..24)
            .map(|i| f64::from(i) * std::f64::consts::PI / 12.0)
            .map(|t| Point2::new(center.x + radius * t.cosine(), center.y + radius * t.sine()))
            .collect(),
    }
}

/// Levels with their rooms and their raster, for `access` and `rooms`.
pub(crate) type Painted<'a> = Vec<(&'a Level, Vec<usize>, Raster)>;

pub(crate) fn painted<'a>(p: &'a Project, g: &Geometry) -> Painted<'a> {
    if free(p) {
        return Vec::new();
    }
    let mut rooms: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        if matches!(&e.data, ElementData::Space(s) if !s.massing) && !g.items[i].solids.is_empty() {
            rooms.entry(e.level.as_str()).or_default().push(i);
        }
    }
    let one = |l: &'a Level| {
        let rooms = rooms.remove(l.name.as_str())?;
        let r = paint(p, g, &l.name, l.elevation, &rooms, false)?;
        Some((l, rooms, r))
    };
    p.levels.iter().filter_map(one).collect()
}

pub(crate) fn access(p: &Project, g: &Geometry, painted: &Painted, warn: &mut Warn) {
    // storeys alike have the same regions
    let mut last: Option<(&Raster, Regions)> = None;
    for (l, rooms, r) in painted {
        let regions = match last.take() {
            Some((x, regions)) if x == r => regions,
            _ => r.regions(),
        };
        level(p, g, &l.name, rooms, (r, &regions), warn);
        last = Some((r, regions));
    }
}

/// The raster of a level: walls shut, doors free. Stairs, ramps, lifts and stair wells are ways
/// out; with `walk` nobody walks over them, a railing or a hole in the floor, and only what lies
/// beside the floors is out. `None` for a level without walls or floors.
pub(crate) fn paint(
    p: &Project,
    g: &Geometry,
    name: &str,
    z: Mm,
    rooms: &[usize],
    walk: bool,
) -> Option<Raster> {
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
        return None;
    }
    let plan = |i: usize| g.items[i].solids.iter().map(ring);
    let mut floors: Vec<Vec<Point2>> = rooms.iter().flat_map(|i| plan(*i)).collect();
    for (i, e) in p.numbered_on(name) {
        if e.kind() == Kind::Slab {
            floors.extend(plan(i));
        }
    }
    // a flight to a half storey beside these floors
    let part = |l: &str| p.level(l).map(|l| &l.part);
    for (i, e) in p.elements.iter().enumerate() {
        if let ElementData::Stair(s) = &e.data
            && (e.level == name || s.to_level == name)
            && part(&e.level) != part(&s.to_level)
        {
            floors.extend(plan(i));
        }
    }
    let all: Vec<&[Point2]> = floors.iter().map(Vec::as_slice).collect();
    let mut r = Raster::over(&all)?;
    let out = if walk { OUT } else { FREE };
    match p.lie() {
        None if (z - p.earth(Point2::default())).abs() <= STEP => {
            r.v.fill(out);
            r.v[0] = OUT;
        }
        // where the ground is at this height, and the way round the building to the rest of it
        Some(_) => {
            let near: Vec<usize> = (0..r.v.len())
                .filter(|c| (z - p.earth_at(r.middle(*c))).abs() <= STEP)
                .collect();
            if !near.is_empty() {
                let (nx, ny) = (r.nx, r.ny);
                let edge = |c: &usize| {
                    let (i, j) = (c % nx, c / nx);
                    i == 0 || j == 0 || i + 1 == nx || j + 1 == ny
                };
                let round: Vec<usize> = (0..r.v.len()).filter(edge).collect();
                r.set(&near, out);
                r.set(&round, out);
                r.v[0] = OUT;
            }
        }
        None => {}
    }
    for f in &floors {
        r.fill(f, FREE);
    }
    let up = if walk { SHUT } else { OUT };
    if walk {
        for (e, it) in p.elements.iter().zip(&g.items) {
            if e.level != name || e.kind() != Kind::Slab {
                continue;
            }
            for s in &it.solids {
                let Profile::Polygon { holes, .. } = &s.profile else {
                    continue;
                };
                for h in holes {
                    r.fill(h, SHUT);
                }
            }
        }
    }
    // ways up and down, before the walls: they stay where a wall crosses them
    for s in &p.shafts {
        if s.media.is_empty() && s.levels.iter().any(|x| x == name) {
            r.fill(&s.outline(p), up);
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
                r.fill(&ring(s), up);
            }
            if let Some(s) = &it.slope {
                let c = r.along(&s.line, (0.0, s.length()), 0.0);
                r.set(&c, up);
            }
        }
    }
    for (i, line) in &walls {
        for s in g.items[*i].solids.iter().filter(|s| stops(s)) {
            r.fill(&ring(s), SHUT);
        }
        let c = r.along(line, (0.0, line.length()), 0.0);
        r.set(&c, SHUT);
    }
    // nobody climbs over a railing, say to the balcony of the next flat
    for (_, e) in p.numbered_on(name).filter(|_| walk) {
        if let ElementData::Railing(x) = &e.data
            && let Some(line) = p.wall_track(&x.path)
        {
            let c = r.along(&line, (0.0, line.length()), 0.0);
            r.set(&c, SHUT);
        }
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
        let shut = |s: &Prism| s.z0 > z + SILL || s.z1 < z + HEAD;
        if it.solids.iter().all(shut) {
            continue;
        }
        let Some((w, line)) = walls
            .iter()
            .find(|(w, _)| p.elements[*w].name == *host && p.elements[*w].level == e.level)
        else {
            continue;
        };
        for s in &it.solids {
            if shut(s) {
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
    Some(r)
}

/// Uses of rooms nobody should have to cross on the way to a corridor. A hall, a living room or
/// an open office may well lie before one.
const OWN: [&str; 9] = [
    "bath",
    "bedroom",
    "classroom",
    "kitchen",
    "meeting",
    "office",
    "store",
    "study",
    "wc",
];

/// W0553: a corridor with no way out but through somebody's room.
fn through<I: Iterator<Item = Vec<Point2>>>(
    p: &Project,
    r: &Raster,
    plan: &impl Fn(usize) -> I,
    own: &[(usize, u32)],
    out: &[bool],
    warn: &mut Warn,
) {
    let usage = |i: usize| match &p.elements[i].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    };
    let halls: Vec<_> = own
        .iter()
        .filter(|(i, k)| ["corridor", "hallway"].contains(&usage(*i)) && out[*k as usize])
        .collect();
    if halls.is_empty() {
        return;
    }
    let cells = |i: usize| plan(i).flat_map(|f| r.within(&f)).collect::<Vec<_>>();
    let mut shut = Raster {
        v: r.v.clone(),
        ..*r
    };
    let rooms = own.iter().filter(|(i, _)| OWN.contains(&usage(*i)));
    let rooms: Vec<(usize, Vec<usize>)> = rooms.map(|(i, _)| (*i, cells(*i))).collect();
    for (_, c) in &rooms {
        // a way out inside a room is no way out of the corridor
        shut.set(c, SHUT);
    }
    let (of, free) = shut.regions();
    let leads = |i: usize| cells(i).iter().any(|c| free[of[*c] as usize]);
    for (i, _) in halls {
        if leads(*i) {
            continue;
        }
        // the room which alone would do
        let by = rooms.iter().find(|(_, c)| {
            let mut one = Raster {
                v: shut.v.clone(),
                ..*r
            };
            for k in c {
                one.v[*k] = r.v[*k];
            }
            let (of, free) = one.regions();
            cells(*i).iter().any(|c| free[of[*c] as usize])
        });
        let by = by.map_or("other rooms".to_string(), |(k, _)| {
            p.elements[*k].id().to_string()
        });
        let msg = format!("{} is reached only through {by}", p.elements[*i].id());
        let hint =
            "a door from the corridor to a stair, a hall or outside; or move the wall between";
        warn(*i, "W0553", msg, hint);
    }
}

/// The cell before the first step of a stair, or past its last one, on a level it touches.
pub(crate) fn foot(p: &Project, r: &Raster, stair: usize, level: &str) -> Option<usize> {
    let e = &p.elements[stair];
    let ElementData::Stair(s) = &e.data else {
        return None;
    };
    let c = p.climb(&e.level, s)?;
    let n = c.walk.len();
    let (at, inner) = match (e.level == level, s.to_level == level) {
        (true, _) => (c.walk[0], c.walk[1]),
        (_, true) => (c.walk[n - 1], c.walk[n - 2]),
        _ => return None,
    };
    let l = (at.x - inner.x).hypotenuse(at.y - inner.y).max(1e-9);
    let by = |a: Mm, b: Mm| a + (a - b) / l * r.cell * 1.5;
    r.at(Point2::new(by(at.x, inner.x), by(at.y, inner.y)))
}

fn level(
    p: &Project,
    g: &Geometry,
    name: &str,
    rooms: &[usize],
    (r, regions): (&Raster, &Regions),
    warn: &mut Warn,
) {
    let plan = |i: usize| g.items[i].solids.iter().map(ring);
    let (of, mut out) = (&regions.0, regions.1.clone());
    // the region most of a room lies in
    let mut size: BTreeMap<u32, usize> = BTreeMap::new();
    let mut own: Vec<(usize, u32)> = Vec::new();
    for i in rooms {
        let mut n: BTreeMap<u32, usize> = BTreeMap::new();
        for f in plan(*i) {
            // neighbours are mostly of one region
            let cells = r.within(&f);
            for run in cells.chunk_by(|a, b| of[*a] == of[*b]) {
                if of[run[0]] != 0 {
                    *n.entry(of[run[0]]).or_default() += run.len();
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
    // a stair behind walls without a door
    for (i, e) in p.elements.iter().enumerate() {
        if e.kind() != Kind::Stair {
            continue;
        }
        let Some(k) = foot(p, r, i, name).map(|c| of[c]).filter(|k| *k != 0) else {
            continue;
        };
        if !own.is_empty() && own.iter().all(|(_, x)| *x != k) {
            let msg = format!("no door leads to stair {} on {name}", e.id());
            let hint = "`door <type> in <wall> at 500` in the walls round it, on this level too";
            warn(i, "W0548", msg, hint);
        }
    }
    through(p, r, &plan, &own, &out, warn);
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
