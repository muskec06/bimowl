// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! W0573: no way from the street to a door.
//!
//! The plot is walked on a raster from its edge along each `site street`. Every cell has the
//! heights one can stand on: the ground or paving, floors, steps and ramps. From one cell to the
//! next one steps up or down no more than `STEP`; walls, windows, columns, railings and the guards
//! of terraces stop, doors and openings let through. Ground that falls steeply is no path, but for
//! its last metre along the street. In doubt it stays quiet: a plot without a street, a building
//! without doors to the outside.

use crate::access::ring;
use crate::falls::covers;
use crate::free;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Look, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::terraces::paths;
use bimowl_geom::{Geometry, Prism, site};

type Warn<'a> = dyn FnMut(usize, &'static str, String, &str) + 'a;

/// One step (mm), as one walks up without help.
const STEP: Mm = 200.0;
/// Raster (mm), wider on a plot with more than `CELLS` of them; still under a third of a door.
const CELL: Mm = 100.0;
const CELLS: f64 = 250_000.0;
const WIDEST: Mm = 300.0;
/// What reaches this high over the feet stops, and what starts this high does not.
const LOW: Mm = 300.0;
const HIGH: Mm = 1700.0;
/// Ground that climbs more than this per millimetre is no path.
const STEEP: f64 = 0.2;
/// But one gets over the last of it along the street (mm).
const VERGE: Mm = 1000.0;
/// A storey further from the ground than this has no door to it.
const NEAR: Mm = 1500.0;

struct Block<'a> {
    of: usize,
    body: &'a Prism,
}

pub(crate) fn street(p: &Project, g: &Geometry, warn: &mut Warn) {
    let Some((a, b)) = p.plot() else { return };
    if free(p) || p.site.streets.is_empty() {
        return;
    }
    let doors = doors(p, g);
    if doors.is_empty() {
        return;
    }
    let terraces: Vec<Prism> = (site::site(p, g).iter())
        .filter(|b| b.name.starts_with("terrace."))
        .flat_map(site::Body::slices)
        .collect();
    let walk = Walk::new(p, g, &terraces, a, b);
    let Some(walk) = walk else { return };
    // one good door is enough, but one that looks at the street ought to be reached from it
    let shut = walk.shut(&doors);
    let none = shut.len() == doors.len();
    let faces = |d: &&&Outer| p.site.streets.iter().any(|s| s.side == d.look);
    let Some(d) = shut.iter().find(faces).or(shut.first()) else {
        return;
    };
    if !none && !faces(&d) {
        return;
    }
    let e = &p.elements[d.of];
    let sides: Vec<&str> = p.site.streets.iter().map(|s| s.side.name()).collect();
    let high = walk.edge(p, d) - d.z;
    let msg = format!(
        "no way leads from the street in the {} to {} on {}{}",
        sides.join(" or the "),
        e.id(),
        e.level,
        match high.abs() > STEP {
            true => format!(
                ": the street is {:.1} m {} its floor",
                high.abs() / 1000.0,
                if high > 0.0 { "above" } else { "below" }
            ),
            false => String::new(),
        }
    );
    warn(
        d.of,
        "W0573",
        msg,
        "`site paving` before the door at its `level`, with `steps north to street` (or `drive`) where the street is higher or lower; or a stair or ramp",
    );
}

/// A door to the outside, near the ground.
struct Outer {
    of: usize,
    /// Before it, outside.
    at: Point2,
    z: Mm,
    look: Look,
}

fn doors(p: &Project, g: &Geometry) -> Vec<Outer> {
    let mut out = Vec::new();
    let (lo, hi) = p.earth_ends();
    let laid = p.site.patches.iter().filter_map(|x| x.level);
    let (lo, hi) = laid.fold((lo, hi), |(a, b), z| (a.min(z), b.max(z)));
    let low: Vec<&str> = (p.levels.iter())
        .filter(|l| l.elevation >= lo - NEAR && l.elevation <= hi + NEAR)
        .map(|l| l.name.as_str())
        .collect();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Door(d) = &e.data else {
            continue;
        };
        if !low.contains(&e.level.as_str()) || p.hatch(e) {
            continue;
        }
        let wall = p.numbered_on(&e.level).find_map(|(k, w)| match &w.data {
            ElementData::Wall(x) if w.name == d.wall => {
                Some((p.wall_track(&x.path)?, crate::width(p, k) / 2.0))
            }
            _ => None,
        });
        let (Some((line, half)), Some(s), Some(l)) =
            (wall, g.items[i].solids.first(), p.level(&e.level))
        else {
            continue;
        };
        let u: Vec<Mm> = ring(s).iter().map(|q| line.local(*q).0).collect();
        let (from, to) = u
            .iter()
            .fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
        let mid = Mm::midpoint(from, to);
        let rooms: Vec<Vec<Point2>> = (p.numbered_on(&e.level))
            .filter(|(_, x)| matches!(&x.data, ElementData::Space(s) if !s.massing))
            .flat_map(|(k, _)| g.items[k].solids.iter().map(ring))
            .collect();
        // a shaft is no room and has no slab, but it is inside
        let wells: Vec<Vec<Point2>> = (p.shafts.iter())
            .filter(|s| s.levels.contains(&e.level))
            .map(|s| s.outline(p))
            .collect();
        let floor = |q: Point2| {
            let mut on = p.numbered_on(&e.level);
            let slab = on.any(|(k, x)| {
                x.kind() == Kind::Slab && g.items[k].solids.iter().any(|s| covers(s, q))
            });
            slab || wells.iter().any(|w| inside(q, w))
        };
        for side in [-1.0, 1.0] {
            let at = |v: Mm| line.at(mid, side * (half + v)).0;
            // a room behind it, and nothing of the building before it
            let open = [300.0, 1000.0, 2000.0].map(at);
            let away = !open.iter().any(|q| rooms.iter().any(|r| inside(*q, r)));
            let back = line.at(mid, -side * (half + 300.0)).0;
            let near = (p.earth_at(at(300.0)) - l.elevation).abs() <= NEAR;
            if !away || !near || floor(at(600.0)) || !rooms.iter().any(|r| inside(back, r)) {
                continue;
            }
            let (q, r) = (at(0.0), at(1.0));
            let (x, y) = (r.x - q.x, r.y - q.y);
            let look = match (x.abs() > y.abs(), x > 0.0, y > 0.0) {
                (true, true, _) => Look::East,
                (true, false, _) => Look::West,
                (false, _, true) => Look::North,
                (false, _, false) => Look::South,
            };
            out.push(Outer {
                of: i,
                at: at(300.0),
                z: l.elevation,
                look,
            });
            break;
        }
    }
    out
}

struct Walk<'a> {
    p: &'a Project,
    from: Point2,
    to: Point2,
    cell: Mm,
    nx: usize,
    ny: usize,
    /// Height of the ground in each cell; not a number where nobody stands on it.
    earth: Vec<Mm>,
    /// Floors and steps in each cell.
    on: Vec<Vec<Mm>>,
    /// What stops, and the openings in it.
    blocks: Vec<Block<'a>>,
    here: Vec<Vec<u32>>,
    voids: Vec<Vec<&'a Prism>>,
}

impl<'a> Walk<'a> {
    fn new(
        p: &'a Project,
        g: &'a Geometry,
        terraces: &'a [Prism],
        a: Point2,
        b: Point2,
    ) -> Option<Self> {
        let (w, d) = (b.x - a.x, b.y - a.y);
        let cell = CELL.max((w * d / CELLS).sqrt());
        if cell > WIDEST {
            return None;
        }
        let (nx, ny) = ((w / cell).ceil() as usize, (d / cell).ceil() as usize);
        let (lo, hi) = p.earth_ends();
        let laid = p.site.patches.iter().filter_map(|x| x.level);
        let (lo, hi) = laid.fold((lo, hi), |(a, b), z| (a.min(z), b.max(z)));
        let mut w = Walk {
            p,
            from: a,
            to: b,
            cell,
            nx,
            ny,
            earth: vec![Mm::NAN; nx * ny],
            on: vec![Vec::new(); nx * ny],
            blocks: Vec::new(),
            here: vec![Vec::new(); nx * ny],
            voids: g.items.iter().map(|it| it.voids.iter().collect()).collect(),
        };
        w.ground();
        for (i, it) in g.items.iter().enumerate() {
            let walked = matches!(it.kind, Kind::Slab | Kind::Stair | Kind::Ramp);
            let stops = matches!(
                it.kind,
                Kind::Wall | Kind::Window | Kind::Column | Kind::Railing
            );
            if !walked && !stops {
                continue;
            }
            for s in &it.solids {
                if walked && s.z1 >= lo - NEAR && s.z1 <= hi + NEAR {
                    for c in w.within(&ring(s)) {
                        if covers(s, w.middle(c)) {
                            w.on[c].push(s.z1);
                        }
                    }
                }
                if stops && s.z0 <= hi + NEAR + HIGH && s.z1 >= lo - NEAR {
                    w.block(i, s);
                }
            }
        }
        for s in terraces {
            w.block(usize::MAX, s);
        }
        // steps and drives from a terrace, in place of the ground there
        for (_, _, path) in p.site.patches.iter().flat_map(|x| paths(p, x)) {
            // a hair more, for middles that lie on an edge
            for c in w.within(&path.ring((0.0, path.width), (-1.0, path.reach() + 1.0))) {
                let q = w.middle(c);
                let out = (q.x - path.corner.x) * path.out.x + (q.y - path.corner.y) * path.out.y;
                w.earth[c] = Mm::NAN;
                w.on[c] = vec![path.height(out)];
            }
        }
        Some(w)
    }

    /// Ground and paving; no ground where it is steep, but along the street.
    fn ground(&mut self) {
        let p = self.p;
        let steep = p.lie().is_some_and(|(_, k)| k.x.hypotenuse(k.y) > STEEP);
        let laid: Vec<_> = p
            .site
            .patches
            .iter()
            .filter_map(|x| Some((p.patch(x)?, p.patch_top(x)?, x.rim)))
            .collect();
        for c in 0..self.earth.len() {
            let q = self.middle(c);
            let hit = laid
                .iter()
                .rfind(|((a, b), ..)| q.x > a.x && q.x < b.x && q.y > a.y && q.y < b.y);
            let z = match hit {
                Some((.., Some(_))) => continue,
                Some((_, top, None)) => *top,
                None => p.earth(q),
            };
            let near = || {
                let mut all = p.site.streets.iter().map(|s| self.beside(q, s.side));
                all.any(|e| (e.x - q.x).abs() + (e.y - q.y).abs() <= VERGE)
            };
            if hit.is_some() || !steep || near() {
                self.earth[c] = z;
            }
        }
    }

    /// The point of the plot's edge on that side nearest to `q`.
    fn beside(&self, q: Point2, side: Look) -> Point2 {
        match side {
            Look::South => Point2::new(q.x, self.from.y),
            Look::North => Point2::new(q.x, self.to.y),
            Look::West => Point2::new(self.from.x, q.y),
            Look::East => Point2::new(self.to.x, q.y),
        }
    }

    /// The street nearest to a door is this high.
    fn edge(&self, p: &Project, d: &Outer) -> Mm {
        let streets = &p.site.streets;
        let s = streets.iter().find(|s| s.side == d.look);
        let side = s.or(streets.first()).map_or(d.look, |s| s.side);
        p.earth(self.beside(d.at, side))
    }

    fn block(&mut self, of: usize, body: &'a Prism) {
        let n = self.blocks.len() as u32;
        self.blocks.push(Block { of, body });
        let r = ring(body);
        let mut cells = self.within(&r);
        // thin ones may miss every middle
        for k in 0..r.len() {
            let (a, b) = (r[k], r[(k + 1) % r.len()]);
            let paces = ((b.x - a.x).hypotenuse(b.y - a.y) / (self.cell / 3.0)).ceil();
            let paces = paces.max(1.0);
            cells.extend((0..=paces as usize).filter_map(|j| {
                let t = j as f64 / paces;
                self.at(Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t))
            }));
        }
        cells.sort_unstable();
        cells.dedup();
        for c in cells {
            self.here[c].push(n);
        }
    }

    fn middle(&self, c: usize) -> Point2 {
        let (i, j) = ((c % self.nx) as f64 + 0.5, (c / self.nx) as f64 + 0.5);
        Point2::new(self.from.x + i * self.cell, self.from.y + j * self.cell)
    }

    fn at(&self, q: Point2) -> Option<usize> {
        let (i, j) = (
            (q.x - self.from.x) / self.cell,
            (q.y - self.from.y) / self.cell,
        );
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.nx && (j as usize) < self.ny)
            .then(|| j as usize * self.nx + i as usize)
    }

    fn within(&self, r: &[Point2]) -> Vec<usize> {
        let end = |f: fn(f64, f64) -> f64, k: fn(&Point2) -> f64, from: f64| {
            r.iter().map(|q| (k(q) - from) / self.cell).reduce(f)
        };
        let (Some(x0), Some(x1), Some(y0), Some(y1)) = (
            end(f64::min, |q| q.x, self.from.x),
            end(f64::max, |q| q.x, self.from.x),
            end(f64::min, |q| q.y, self.from.y),
            end(f64::max, |q| q.y, self.from.y),
        ) else {
            return Vec::new();
        };
        let span =
            |a: f64, b: f64, n: usize| a.max(0.0) as usize..(b.max(0.0).ceil() as usize).min(n);
        let (x, y) = (span(x0, x1, self.nx), span(y0, y1, self.ny));
        y.flat_map(|j| x.clone().map(move |i| j * self.nx + i))
            .filter(|c| inside(self.middle(*c), r))
            .collect()
    }

    /// Whether one can stand on height `z` in this cell.
    fn free(&self, c: usize, z: Mm) -> bool {
        let q = self.middle(c);
        self.here[c].iter().all(|n| {
            let Block { of, body } = &self.blocks[*n as usize];
            if body.z1 <= z + LOW || body.z0 >= z + HIGH {
                return true;
            }
            // through a door; its frame is a cell of the raster wide at most
            let mut voids = self.voids.get(*of).into_iter().flatten();
            voids.any(|v| v.z0 <= z + LOW && v.z1 >= z + HIGH && covers(v, q))
        })
    }

    /// Heights to stand on in a cell.
    fn heights(&self, c: usize) -> impl Iterator<Item = Mm> + '_ {
        let earth = Some(self.earth[c]).filter(|z| !z.is_nan());
        earth.into_iter().chain(self.on[c].iter().copied())
    }

    /// The doors one does not get to from the streets.
    fn shut<'d>(&self, doors: &'d [Outer]) -> Vec<&'d Outer> {
        let mut left: Vec<&Outer> = doors.iter().collect();
        // heights in the order of `heights`, one bit each: a cell has a few floors at most
        let mut seen = vec![0u64; self.on.len()];
        let mut todo = Vec::new();
        let mut visit = |c: usize, may: &dyn Fn(Mm) -> bool, todo: &mut Vec<(usize, Mm)>| {
            for (k, z) in self.heights(c).enumerate() {
                let bit = 1u64 << k.min(63);
                if seen[c] & bit == 0 && may(z) && self.free(c, z) {
                    seen[c] |= bit;
                    todo.push((c, z));
                    left.retain(|d| !self.before(d, c, z.round() as i64));
                }
            }
            !left.is_empty()
        };
        for s in &self.p.site.streets {
            let (last, up) = (self.nx * self.ny, self.nx);
            let edge: Vec<usize> = match s.side {
                Look::South => (0..up).collect(),
                Look::North => (last - up..last).collect(),
                Look::West => (0..last).step_by(up).collect(),
                Look::East => (up - 1..last).step_by(up).collect(),
            };
            for c in edge {
                let street = self.p.earth(self.beside(self.middle(c), s.side));
                if !visit(c, &|z| (z - street).abs() <= STEP, &mut todo) {
                    return Vec::new();
                }
            }
        }
        while let Some((c, z)) = todo.pop() {
            let (i, j) = (c % self.nx, c / self.nx);
            let next = [
                (i > 0).then(|| c - 1),
                (i + 1 < self.nx).then(|| c + 1),
                (j > 0).then(|| c - self.nx),
                (j + 1 < self.ny).then(|| c + self.nx),
            ];
            for n in next.into_iter().flatten() {
                if !visit(n, &|h| (h - z).abs() <= STEP, &mut todo) {
                    return Vec::new();
                }
            }
        }
        left
    }

    /// Whether this is the place before the door, a step from its floor.
    fn before(&self, d: &Outer, c: usize, z: i64) -> bool {
        let q = self.middle(c);
        (q.x - d.at.x).abs() <= self.cell
            && (q.y - d.at.y).abs() <= self.cell
            && (z as Mm - d.z).abs() <= STEP
    }
}
