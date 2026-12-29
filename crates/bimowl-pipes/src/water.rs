// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Cold and hot water. Cold comes from a `meter` that stands in the home, or in no home for all
//! that have none; without one from the written `pipe` of a medium `water` that ends in the home,
//! or from the nearest `shaft … for water` that opens the level. Hot comes from the boiler of the
//! home, or the one for all, or a pipe of a medium `hot`. It goes to every point for water that
//! `bimowl-points` finds or a `points` line writes, on the floor and up the wall.

use crate::way::{Floor, Laid};
use crate::{Heaters, Medium, Net, Of, SIZES, Source, foot, net};
use bimowl_core::model::{ElementData, Kind, Point2, Project};
use bimowl_geom::{Geometry, furniture};
use bimowl_homes::{home_of, homes};
use std::collections::{BTreeMap, HashMap};

/// m/s at most.
pub const RUNS: f64 = 2.0;

/// The l/s of all taps behind a pipe that each of [`SIZES`] is enough for at [`RUNS`]. Not all run
/// at once: 1.48 sum^0.19 - 0.94 l/s do, the curve handbooks have for homes from DIN 1988-300,
/// or all of them where that is less.
pub const TAPS: [f64; 7] = [0.29, 0.6, 1.36, 4.9, 21.4, 126.0, 1020.0];

/// l/s of a tap, the usual ones of handbooks.
fn takes(shape: Option<&str>) -> f64 {
    match shape {
        Some("basin" | "kitchen" | "corner-kitchen") => 0.07,
        Some("toilet") => 0.13,
        _ => 0.15,
    }
}

pub(crate) fn size(load: f64) -> usize {
    let enough = TAPS.iter().position(|t| load <= t + 1e-9);
    enough.unwrap_or(SIZES.len())
}

/// A tap: its piece or room, where it is, how high, l/s, its home and level.
pub(crate) struct Tap {
    pub(crate) who: usize,
    pub(crate) at: Point2,
    pub(crate) z: f64,
    pub(crate) load: f64,
    pub(crate) home: Option<usize>,
    pub(crate) level: usize,
}

/// The homes of a project, asked by room.
pub(crate) struct Homes<'a> {
    p: &'a Project,
    all: Vec<bimowl_homes::Home>,
}

impl<'a> Homes<'a> {
    pub(crate) fn of(p: &'a Project, g: &Geometry) -> Homes<'a> {
        let all = homes(p, g);
        Homes { p, all }
    }

    pub(crate) fn at(&self, room: usize) -> Option<usize> {
        let e = &self.p.elements[room];
        let ElementData::Space(s) = &e.data else {
            return None;
        };
        let of = home_of(&e.name, &s.usage).unwrap_or(bimowl_homes::HOUSE);
        self.all
            .iter()
            .position(|h| h.name == of && h.levels.contains(&e.level))
    }

    pub(crate) fn name(&self, h: Option<usize>) -> Option<String> {
        h.map(|h| self.all[h].name.clone())
    }

    /// A point as a tap with the load of its shape.
    pub(crate) fn tap(
        &self,
        x: &bimowl_points::Point,
        load: fn(Option<&str>) -> f64,
    ) -> Option<Tap> {
        let p = self.p;
        let level = p
            .levels
            .iter()
            .position(|l| l.name == p.elements[x.room].level)?;
        // before the wall, where a pipe comes up
        let out = x.out.unwrap_or_default();
        let shape = x.of.and_then(|i| p.types.piece(p.elements[i].type_name()?));
        Some(Tap {
            who: x.of.unwrap_or(x.room),
            at: Point2::new(x.at.x + 20.0 * out.x, x.at.y + 20.0 * out.y),
            z: x.z.max(0.0),
            load: load(shape.map(|t| t.shape)) * f64::from(x.count),
            home: self.at(x.room),
            level,
        })
    }
}

/// Every net of cold, then of hot water, then of waste; no water without a meter or a shaft `for water`,
/// no waste without a shaft `for drain`.
pub fn water(p: &Project, g: &Geometry) -> Vec<Net> {
    water_on(p, g, None)
}

/// Only what matters for one level: nets that feed each level by itself are left out on others.
pub fn water_on(p: &Project, g: &Geometry, only: Option<&str>) -> Vec<Net> {
    if p.shafts.is_empty() && !p.elements.iter().any(|e| e.kind() == Kind::Piece) {
        return Vec::new();
    }
    let stood = crate::stood::before(p, |p, g| water_on(p, g, only));
    let mut out = supply(p, g, only, &stood);
    out.extend(crate::waste::waste(p, g, only, &stood));
    out
}

fn supply(p: &Project, g: &Geometry, only: Option<&str>, stood: &[Net]) -> Vec<Net> {
    let shape = |i: usize| {
        let t = p.elements[i].type_name().and_then(|n| p.types.piece(n));
        t.map(|t| t.shape)
    };
    let pieces = || {
        let all = p.elements.iter().enumerate();
        all.filter(|(_, e)| e.kind() == Kind::Piece).map(|x| x.0)
    };
    let shafts: Vec<usize> = (0..p.shafts.len())
        .filter(|k| p.shafts[*k].media.iter().any(|m| m == "water"))
        .collect();
    if pieces().next().is_none()
        || shafts.is_empty() && !pieces().any(|i| shape(i) == Some("meter"))
    {
        return Vec::new();
    }
    let homes = Homes::of(p, g);
    let home = |room: usize| homes.at(room);
    let level = |i: usize| p.levels.iter().position(|l| l.name == p.elements[i].level);
    let (mut cold, mut hot) = (Vec::new(), Vec::new());
    for x in bimowl_points::points(p, g).points {
        let to = match x.sort {
            "water" => &mut cold,
            "hot" => &mut hot,
            _ => continue,
        };
        to.extend(homes.tap(&x, takes));
    }
    // boilers and meters, each with its home
    let frames = furniture::frames(p, &g.items);
    let stand: Vec<(usize, Point2, Option<usize>)> = frames
        .into_iter()
        .filter(|(i, _)| matches!(shape(*i), Some("boiler" | "meter")))
        .filter_map(|(i, f)| {
            let ElementData::Piece(x) = &p.elements[i].data else {
                return None;
            };
            let mut rooms = p.numbered_on(&p.elements[i].level);
            let room = rooms.find(|(_, e)| e.kind() == Kind::Space && e.name == x.room)?;
            Some((i, foot(&f.ok()?, false), home(room.0)))
        })
        .collect();
    // the nearest of the home, else of those that stand in none
    let source = |of: &str, t: &Tap| {
        let all = stand.iter().filter(|s| shape(s.0) == Some(of));
        let of = |h: Option<usize>| -> Vec<(usize, Point2)> {
            let here = all.clone().filter(|s| s.2 == h);
            here.map(|s| (s.0, s.1)).collect()
        };
        let own = if t.home.is_some() {
            of(t.home)
        } else {
            Vec::new()
        };
        let near = |v: &[(usize, Point2)]| crate::nearest(p, v, t.who, t.at);
        near(&own).or_else(|| near(&of(None)))
    };
    // the boiler makes hot water of cold
    let mut makes: BTreeMap<usize, f64> = BTreeMap::new();
    for t in &hot {
        if let Some(b) = source("boiler", t) {
            *makes.entry(b).or_insert(0.0) += t.load;
        }
    }
    for (b, load) in makes {
        let (Some(s), Some(level)) = (stand.iter().find(|s| s.0 == b), level(b)) else {
            continue;
        };
        cold.push(Tap {
            who: b,
            at: s.1,
            z: 0.0,
            load,
            home: s.2,
            level,
        });
    }
    let ends = ends(p, &home);
    let mut out = Vec::new();
    let mut wet = false;
    let mut known = Known::new();
    for (medium, taps, of) in [
        (Medium::Cold, &cold, "meter"),
        (Medium::Hot, &hot, "boiler"),
    ] {
        // no hot water where no cold one comes in
        if medium == Medium::Hot && !wet {
            break;
        }
        let mut each: BTreeMap<usize, Vec<&Tap>> = BTreeMap::new();
        // by home, then by shaft or by end of a pipe
        let mut up: BTreeMap<(Option<usize>, bool, usize), Vec<&Tap>> = BTreeMap::new();
        for t in taps {
            if let Some(s) = source(of, t) {
                each.entry(s).or_default().push(t);
            } else if only.is_some_and(|l| l != p.levels[t.level].name) {
                // nothing to draw here; there is cold water all the same
                wet = true;
            } else if let Some(k) = ends.iter().position(|e| {
                e.medium == medium && e.home == t.home && e.home.is_some() && e.level == t.level
            }) {
                up.entry((t.home, true, k)).or_default().push(t);
            } else if medium == Medium::Cold
                && let Some(k) = nearest(p, &shafts, t)
            {
                up.entry((t.home, false, k)).or_default().push(t);
            }
        }
        for (piece, taps) in each {
            let Some(s) = stand.iter().find(|s| s.0 == piece) else {
                continue;
            };
            let mut to = Heaters::new();
            for (i, t) in taps.iter().enumerate() {
                to.entry(t.level).or_default().push((i, t.at, t.load));
            }
            let of = Of {
                medium,
                piece: usize::MAX,
                at: s.1,
            };
            let on = &p.elements[piece].level;
            out.push(told(
                net(p, g, &of, on, &to, stood),
                Source::Piece(piece),
                &taps,
            ));
        }
        for ((h, run, k), taps) in up {
            let who = homes.name(h);
            let (source, root) = match run {
                true => (Source::Run(ends[k].run, who), ends[k].at),
                false => (Source::Shaft(k, who), middle(&p.shafts[k].outline(p))),
            };
            out.push(by_level(
                p,
                g,
                medium,
                (source, root),
                &taps,
                (stood, &mut known),
            ));
        }
        wet |= !out.is_empty();
    }
    out
}

/// Where a written pipe for water ends in a home.
struct End {
    medium: Medium,
    run: usize,
    at: Point2,
    home: Option<usize>,
    level: usize,
}

fn ends(p: &Project, home: &dyn Fn(usize) -> Option<usize>) -> Vec<End> {
    let mut out = Vec::new();
    for (run, e) in p.elements.iter().enumerate() {
        let ElementData::Run(r) = &e.data else {
            continue;
        };
        let medium =
            match (p.types.run.get(&(r.kind, r.run_type.clone()))).map(|t| t.medium.as_str()) {
                Some("water" | "cold") => Medium::Cold,
                Some("hot") => Medium::Hot,
                _ => continue,
            };
        let Some(level) = p.levels.iter().position(|l| l.name == e.level) else {
            continue;
        };
        for t in bimowl_geom::runs::lines(p, r) {
            for at in [t.b, t.a] {
                let mut rooms = p.numbered_on(&e.level).filter(|(_, e)| {
                    matches!(&e.data, ElementData::Space(s) if {
                        let ring: Vec<Point2> = s.boundary.iter().filter_map(|a| p.grid.resolve(a)).collect();
                        bimowl_geom::poly::inside(at, &ring)
                    })
                });
                let home = rooms.find_map(|(i, _)| home(i));
                if home.is_some() {
                    out.push(End {
                        medium,
                        run,
                        at,
                        home,
                        level,
                    });
                }
            }
        }
    }
    out
}

/// The shaft that opens the level of a tap next to it.
pub(crate) fn nearest(p: &Project, shafts: &[usize], t: &Tap) -> Option<usize> {
    let name = &p.levels[t.level].name;
    let far = |k: &usize| {
        let c = middle(&p.shafts[*k].outline(p));
        (c.x - t.at.x).abs() + (c.y - t.at.y).abs()
    };
    let here = shafts
        .iter()
        .filter(|k| p.shafts[**k].levels.contains(name));
    here.min_by(|a, b| far(a).total_cmp(&far(b))).copied()
}

pub(crate) fn middle(o: &[Point2]) -> Point2 {
    let n = o.len().max(1) as f64;
    let sum = |f: fn(&Point2) -> f64| o.iter().map(f).sum::<f64>() / n;
    Point2::new(sum(|q| q.x), sum(|q| q.y))
}

/// Its taps by number become the pieces they are for, with the way up to each.
fn told(mut n: Net, source: Source, taps: &[&Tap]) -> Net {
    n.source = source;
    let name = |i: usize| taps.get(i).map_or(i, |t| t.who);
    for b in n.levels.iter_mut().flat_map(|l| &mut l.branches) {
        b.up = taps.get(b.to).map_or(0.0, |t| t.z);
        b.to = name(b.to);
    }
    n.fed.iter_mut().for_each(|f| f.0 = name(f.0));
    n.lost.iter_mut().for_each(|f| *f = name(*f));
    n
}

/// Floors that were laid already.
pub(crate) type Known = HashMap<Vec<u64>, Laid>;

/// A shaft opens each level by itself: what runs up in it is not of the home.
pub(crate) fn by_level(
    p: &Project,
    g: &Geometry,
    medium: Medium,
    (source, root): (Source, Point2),
    taps: &[&Tap],
    (stood, known): (&[Net], &mut Known),
) -> Net {
    let mut n = Net {
        medium,
        source: source.clone(),
        levels: Vec::new(),
        risers: Vec::new(),
        fed: Vec::new(),
        lost: Vec::new(),
        onto: None,
        watts: taps.iter().map(|t| t.load).sum(),
    };
    for l in 0..p.levels.len() {
        let here = taps.iter().enumerate().filter(|(_, t)| t.level == l);
        let who: Vec<usize> = here.map(|(i, _)| i).collect();
        let to = who.iter().map(|i| (taps[*i].at, taps[*i].load));
        let to: Vec<_> = (to.enumerate()).map(|(k, (at, w))| (k, at, w)).collect();
        if to.is_empty() {
            continue;
        }
        let name = &p.levels[l].name;
        let mut floor = Floor::of(p, g, name, root, &to, n.medium, stood);
        // storeys are often alike: their ways are found once
        let mut key = floor.key();
        let ends = to.iter().flat_map(|t| [t.1.x, t.1.y, t.2]);
        key.extend([root.x, root.y].into_iter().chain(ends).map(f64::to_bits));
        let laid = known.entry(key).or_insert_with(|| floor.lay(root, &to));
        let (mut on, fed, lost) = laid.clone();
        on.level.clone_from(name);
        on.branches.iter_mut().for_each(|b| b.to = who[b.to]);
        n.fed.extend(fed.into_iter().map(|(k, far)| (who[k], far)));
        n.lost.extend(lost.into_iter().map(|k| who[k]));
        if !on.branches.is_empty() {
            n.levels.push(on);
        }
    }
    told(n, source, taps)
}
