// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Waste water: from every point for it to the next `shaft … for drain` that opens the level, under
//! the slab, the shortest way with a fall and never through a column. What the pipe falls has to fit
//! between the slab and the ceiling below.

use crate::water::{Homes, Known, Tap, by_level, middle, nearest};
use crate::way::beside_columns;
use crate::{Medium, Net, OnLevel, Source};
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project, Strip};
use bimowl_geom::{Geometry, Prism};
use std::collections::BTreeMap;

/// Pipes of plastic: outside and wall.
pub const WASTE: [(f64, f64); 4] = [(50.0, 1.8), (75.0, 1.9), (110.0, 2.7), (160.0, 3.9)];
/// The units of all points behind a pipe that each of [`WASTE`] is enough for. A toilet alone is
/// 2.0 and needs 110.
pub const UNITS: [f64; 4] = [1.5, 1.9, 25.0, 250.0];
/// Millimetres down for each along.
pub const FALL: f64 = 0.02;
/// Every so far one looks which room a pipe is over; and what is shorter is only a stub at a wall.
const EVERY: Mm = 100.0;
const STUB: Mm = 300.0;
/// A ceiling may hang so much lower than its pipes need before one says so.
const LOOSE: Mm = 50.0;
/// Room below a slab where no `finish … ceiling` says how far the ceiling hangs.
pub const USUAL: Mm = 400.0;

/// Units of a point, as handbooks have them from EN 12056-2.
fn gives(shape: Option<&str>) -> f64 {
    match shape {
        Some("toilet") => 2.0,
        Some("basin") => 0.5,
        Some("shower") => 0.6,
        _ => 0.8,
    }
}

pub(crate) fn size(load: f64) -> usize {
    let enough = UNITS.iter().position(|t| load <= t + 1e-9);
    enough.unwrap_or(WASTE.len())
}

/// The thickest slab of a level: pipes hang under it.
fn depth(p: &Project, level: &str) -> Mm {
    let all = p.numbered_on(level).filter_map(|(_, e)| match &e.data {
        ElementData::Slab(s) => p.types.slab.get(&s.slab_type).map(|t| t.thickness),
        _ => None,
    });
    all.fold(0.0, Mm::max)
}

/// Stacks that end over a room and go on in another shaft: the foot of each is a point for waste of the
/// other one, on the level where they meet, with all that comes down.
fn feet(p: &Project, g: &Geometry, shafts: &[usize], taps: &[Tap]) -> Vec<(usize, Tap)> {
    let mut on: Vec<(usize, usize, usize)> = (shafts.iter())
        .filter_map(|k| {
            let (to, level) = crate::stack::aside(p, g, *k)?;
            Some((*k, to, level))
        })
        .collect();
    // from the top down: one may take another before it moves aside itself
    on.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    let mut out: Vec<(usize, Tap)> = Vec::new();
    for (k, to, level) in on {
        let here = taps.iter().filter(|t| nearest(p, shafts, t) == Some(k));
        let here = here.chain(out.iter().filter(|x| x.0 == k).map(|x| &x.1));
        let (mut load, mut who) = (0.0, None);
        for t in here {
            load += t.load;
            who = who.or(Some(t.who));
        }
        let Some(who) = who else { continue };
        let at = middle(&p.shafts[k].outline(p));
        let room = crate::stack::room(p, g, level, at);
        let foot = Tap {
            who: room.unwrap_or(who),
            at,
            z: 0.0,
            load,
            home: None,
            level,
        };
        out.push((to, foot));
    }
    out
}

/// A net for each home and shaft; with `only` no more than that level needs.
pub(crate) fn waste(p: &Project, g: &Geometry, only: Option<&str>, stood: &[Net]) -> Vec<Net> {
    let shafts: Vec<usize> = (0..p.shafts.len())
        .filter(|k| (p.shafts[*k].media.iter()).any(|m| m == "drain" || m == "waste"))
        .collect();
    if shafts.is_empty() {
        return Vec::new();
    }
    let homes = Homes::of(p, g);
    let mut taps = Vec::new();
    for x in bimowl_points::points(p, g).points {
        if x.sort == "waste" {
            taps.extend(homes.tap(&x, gives));
        }
    }
    let feet = feet(p, g, &shafts, &taps);
    let mut each: BTreeMap<(Option<usize>, usize), Vec<&Tap>> = BTreeMap::new();
    // a stack takes them from all levels
    let mut down: BTreeMap<usize, Vec<&Tap>> = BTreeMap::new();
    let own = taps.iter().map(|t| (nearest(p, &shafts, t), t));
    for (k, t) in own.chain(feet.iter().map(|(k, t)| (Some(*k), t))) {
        let Some(k) = k else {
            continue;
        };
        down.entry(k).or_default().push(t);
        if only.is_none_or(|l| l == p.levels[t.level].name) {
            each.entry((t.home, k)).or_default().push(t);
        }
    }
    let mut known = Known::new();
    let nets = each.into_iter().map(|((h, k), taps)| {
        let source = Source::Shaft(k, homes.name(h));
        let root = middle(&p.shafts[k].outline(p));
        let mut n = by_level(
            p,
            g,
            Medium::Waste,
            (source, root),
            &taps,
            (stood, &mut known),
        );
        for l in &mut n.levels {
            l.depth = depth(p, &l.level);
            // down through the slab, and the farther the pipe has come the deeper
            let all = l.far();
            for (b, (far, most)) in l.branches.iter_mut().zip(all) {
                let end = far.last().copied().unwrap_or_default();
                b.up += l.depth + FALL * (most - end);
            }
        }
        n
    });
    let mut nets: Vec<Net> = nets.collect();
    let stacks = down.into_iter();
    let stacks = stacks.filter_map(|(k, t)| crate::stack::stack(p, g, k, &t, |l| depth(p, l)));
    nets.extend(stacks.map(|mut n| {
        crate::stood::risers(&mut n, stood);
        n
    }));
    nets
}

/// A fall that does not fit: level, the point farthest from the shaft, how far that is, what the
/// pipe needs under the slab and what there is.
#[derive(Debug, Clone, PartialEq)]
pub struct Steep {
    pub level: String,
    pub who: usize,
    pub far: Mm,
    pub needs: Mm,
    pub has: Mm,
    /// The rooms below whose written ceilings hang too high for it, one for each use.
    pub under: Vec<usize>,
}

impl Steep {
    /// What there is, in words.
    pub fn there(&self) -> String {
        match self.has > 0.0 {
            true => format!("there are {:.0}", self.has),
            false => "where the ceiling below lies right against it".into(),
        }
    }
}

/// A room without a ceiling in which waste pipes of the level above would be seen, one for each use.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    /// The level of the pipes.
    pub level: String,
    pub room: usize,
    /// What the pipes of that level need under the slab.
    pub needs: Mm,
    /// So much pipe is seen in the room, and the room above most of it.
    pub long: Mm,
    pub from: Option<usize>,
}

fn usage(p: &Project, room: usize) -> &str {
    match &p.elements[room].data {
        ElementData::Space(s) => &s.usage,
        _ => "",
    }
}

/// How far a ceiling may hang in a room, where a `rule room height` says how high it must be.
pub fn may(p: &Project, g: &Geometry, room: usize) -> Option<Mm> {
    let e = &p.elements[room];
    let ElementData::Space(s) = &e.data else {
        return None;
    };
    let min = p.services.height(&s.usage)?;
    let high = bimowl_geom::layers::Slabs::new(p, &g.items).headroom(&e.level, &g.items[room]);
    Some((high - min).max(0.0))
}

/// How far from its shaft the pipe of a toilet still fits into a ceiling that hangs so much lower.
pub fn enough(may: Mm) -> String {
    let pipe = WASTE
        .iter()
        .map(|x| x.0)
        .find(|d| *d >= 100.0)
        .unwrap_or(110.0);
    let far = ((may / 10.0 + 1e-6).floor() * 10.0 - pipe) / FALL;
    match far > 0.0 {
        true => format!(
            ", enough for a toilet up to {:.1} m of pipe from its shaft",
            far / 1000.0
        ),
        false => ", too little for the pipe of any toilet".into(),
    }
}

/// What to write for a ceiling that hides pipes which need so much; another way for them where the
/// room would get too low.
pub fn cover(p: &Project, g: &Geometry, room: usize, needs: Mm, strip: Option<Strip>) -> String {
    let e = &p.elements[room];
    let usage = usage(p, room);
    if let Some((side, width)) = strip {
        let f = p.worn(e);
        let drop = f.map(|f| f.drop).filter(|d| *d > 0.0);
        return format!(
            "finish {usage} levels {} ceiling {}{} border {} {width:.0} drop {needs:.0}, a strip along one wall",
            e.level,
            f.and_then(|f| f.ceiling.as_deref()).unwrap_or("board"),
            drop.map_or(String::new(), |d| format!(" drop {d}")),
            side.word()
        );
    }
    let edge = p.worn(e).and_then(|f| f.border).map(|b| {
        let side = b.side.map_or(String::new(), |s| format!(" {}", s.word()));
        format!(" border{side} {:.0} drop {:.0}", b.width, b.drop)
    });
    let edge = edge.unwrap_or_default();
    match may(p, g, room) {
        Some(m) if m + 0.5 < needs => format!(
            "no ceiling hides it: {usage} may lose {m:.0} mm (rule room height){}; a shaft nearer, or other places for the taps: `bimowl furnish <model> <room above> --pipes`",
            enough(m)
        ),
        _ => format!(
            "finish {usage} levels {} ceiling board drop {needs:.0}{edge}, or a shaft nearer to it (`finish` stands outside all blocks)",
            e.level
        ),
    }
}

/// The same for all rooms whose ceilings hang too high for one pipe: one line for each, or why there is
/// none.
pub fn covers(
    p: &Project,
    g: &Geometry,
    rooms: &[usize],
    needs: Mm,
    strip: Option<Strip>,
) -> String {
    let fits = |i: usize| may(p, g, i).is_none_or(|m| m + 0.5 >= needs);
    let Some(first) = rooms.iter().find(|i| !fits(**i)).or(rooms.first()) else {
        return "a shaft `for drain` nearer to it".into();
    };
    let one = cover(p, g, *first, needs, strip.filter(|_| rooms.len() == 1));
    if !fits(*first) || rooms.len() < 2 {
        return one;
    }
    let others: Vec<&str> = rooms[1..].iter().map(|i| usage(p, *i)).collect();
    let line = one.split(',').next().unwrap_or_default();
    format!("{line}, and the same for {}", others.join(", "))
}

/// What the pipes of a level need under its slab: the least `drop` of a ceiling that hides them all.
pub fn least(p: &Project, n: &Net, l: &OnLevel) -> Option<Mm> {
    (n.medium == Medium::Waste).then(|| needs(p, n, l).map(|x| x.2))?
}

/// Rooms of a level and the outlines of their floors.
fn spaces<'a>(p: &'a Project, g: &'a Geometry, level: &str) -> Vec<(usize, &'a [Prism])> {
    let all = p.numbered_on(level);
    let rooms = all.filter(|(_, e)| matches!(e.data, ElementData::Space(_)));
    rooms.map(|(i, _)| (i, &g.items[i].solids[..])).collect()
}

fn room(rooms: &[(usize, &[Prism])], q: Point2) -> Option<usize> {
    let has = |x: &Prism| match &x.profile {
        bimowl_geom::Profile::Polygon { outer, .. } => bimowl_geom::poly::inside(q, outer),
        _ => false,
    };
    let there = rooms.iter().find(|(_, solids)| solids.iter().any(has));
    there.map(|x| x.0)
}

/// Rooms below the pipes of a level: how long pipes are over each, and the room above most of them.
/// One in which hardly a stub comes out of the wall is left out.
fn under(p: &Project, g: &Geometry, l: &OnLevel) -> Vec<(usize, Mm, Option<usize>)> {
    let below = p.levels.iter().position(|x| x.name == l.level);
    let Some(below) = below.and_then(|k| k.checked_sub(1)) else {
        return Vec::new();
    };
    let (rooms, over) = (spaces(p, g, &p.levels[below].name), spaces(p, g, &l.level));
    // over each room below: how long, and from which rooms
    type From = Vec<(Option<usize>, Mm)>;
    let mut out: Vec<(usize, Mm, From)> = Vec::new();
    for x in l.branches.iter().flat_map(|b| &b.legs) {
        let n = (x.length() / EVERY).ceil().max(1.0) as usize;
        let long = x.length() / n as f64;
        for i in 0..n {
            let t = (i as f64 + 0.5) / n as f64;
            let q = Point2::new(x.a.x + (x.b.x - x.a.x) * t, x.a.y + (x.b.y - x.a.y) * t);
            let Some(r) = room(&rooms, q) else { continue };
            let k = out.iter().position(|o| o.0 == r).unwrap_or(out.len());
            if k == out.len() {
                out.push((r, 0.0, Vec::new()));
            }
            out[k].1 += long;
            let from = room(&over, q);
            match out[k].2.iter_mut().find(|o| o.0 == from) {
                Some(o) => o.1 += long,
                None => out[k].2.push((from, long)),
            }
        }
    }
    let rooms = out.into_iter().filter(|x| x.1 >= STUB);
    rooms
        .map(|(r, long, from)| {
            let most = from.into_iter().filter(|x| x.0.is_some());
            let most = most.max_by(|a, b| a.1.total_cmp(&b.1));
            (r, long, most.and_then(|x| x.0))
        })
        .collect()
}

/// A place on a waste pipe of a level: half its width, and the least `drop` of a ceiling that hides it there.
/// Near the shaft it is deepest.
struct Hangs {
    at: Point2,
    half: Mm,
    deep: Mm,
}

fn hanging(l: &OnLevel) -> Vec<Hangs> {
    let mut out = Vec::new();
    for (b, (far, most)) in l.branches.iter().zip(l.far()) {
        for (i, x) in b.legs.iter().enumerate() {
            let pipe = WASTE[x.size(Medium::Waste).min(WASTE.len() - 1)].0;
            let n = (x.length() / EVERY).ceil().max(1.0) as usize;
            for k in 0..n {
                let t = (k as f64 + 0.5) / n as f64;
                // the end of it that is nearer to the shaft
                let way = far[i] + (far[i + 1] - far[i]) * (k as f64 / n as f64);
                out.push(Hangs {
                    at: Point2::new(x.a.x + (x.b.x - x.a.x) * t, x.a.y + (x.b.y - x.a.y) * t),
                    half: pipe / 2.0,
                    deep: tens(pipe + FALL * (most - way)),
                });
            }
        }
    }
    out
}

/// What a pipe needs, in steps one builds in.
pub fn tens(deep: Mm) -> Mm {
    ((deep - 1e-6) / 10.0).ceil() * 10.0
}

/// Where the waste over a room fits least: what it needs there, and what its ceiling leaves it.
fn worst(p: &Project, g: &Geometry, all: &[Hangs], room: usize) -> Option<(Mm, Mm)> {
    let it = &g.items[room];
    let worn = p.worn(&p.elements[room]).filter(|f| f.ceiling.is_some());
    let over = all.iter().filter(|x| {
        it.solids.iter().any(|s| match &s.profile {
            bimowl_geom::Profile::Polygon { outer, .. } => bimowl_geom::poly::inside(x.at, outer),
            _ => false,
        })
    });
    let each = over.map(|x| {
        let has = worn.map_or(USUAL, |f| bimowl_geom::layers::drop_at(f, it, x.at, x.half));
        (x.deep, has)
    });
    each.reduce(|a, b| if b.0 - b.1 > a.0 - a.1 { b } else { a })
}

/// Rooms in which waste pipes from the level above would be seen.
pub fn seen(p: &Project, g: &Geometry, n: &Net) -> Vec<Seen> {
    let mut out: Vec<Seen> = Vec::new();
    for l in n.levels.iter().filter(|_| n.medium == Medium::Waste) {
        let all = hanging(l);
        for (room, long, from) in under(p, g, l) {
            let hung = p
                .worn(&p.elements[room])
                .is_some_and(|f| f.ceiling.is_some());
            let told = |x: &Seen| x.level == l.level && usage(p, x.room) == usage(p, room);
            if !hung && !out.iter().any(told) {
                out.push(Seen {
                    level: l.level.clone(),
                    room,
                    needs: worst(p, g, &all, room).map_or(0.0, |x| x.0),
                    long,
                    from,
                });
            }
        }
    }
    out
}

/// Rooms with a ceiling that hangs much lower than the waste over it needs, where no duct or tray is
/// over it too: the room, its drop and the one that would do.
pub fn loose(p: &Project, g: &Geometry, n: &Net) -> Vec<(usize, Mm, Mm)> {
    let mut out: Vec<(usize, Mm, Mm)> = Vec::new();
    for l in n.levels.iter().filter(|_| n.medium == Medium::Waste) {
        let all = hanging(l);
        for (room, ..) in under(p, g, l) {
            let level = &p.elements[room].level;
            let worn = p.worn(&p.elements[room]);
            let hung = worn.is_some_and(|f| f.ceiling.is_some());
            let Some((needs, drop)) = worst(p, g, &all, room).filter(|_| hung) else {
                continue;
            };
            let run = p.numbered_on(level).any(|(_, e)| e.kind().is_run());
            let told = |x: &(usize, Mm, Mm)| usage(p, x.0) == usage(p, room);
            if !run && drop > needs + LOOSE && !out.iter().any(told) {
                out.push((room, drop, needs));
            }
        }
    }
    out
}

/// The tap of a level farthest from the shaft, how far that is, and what its pipe needs under the
/// slab.
fn needs(p: &Project, n: &Net, l: &OnLevel) -> Option<(usize, Mm, Mm)> {
    let far = n.fed.iter().filter(|f| p.elements[f.0].level == l.level);
    let (who, far) = far.max_by(|a, b| a.1.total_cmp(&b.1)).copied()?;
    let legs = l.branches.iter().flat_map(|b| &b.legs);
    let most = legs.map(|x| x.size(Medium::Waste)).max();
    let pipe = WASTE[most.unwrap_or(0).min(WASTE.len() - 1)].0;
    Some((who, far, tens(pipe + FALL * far)))
}

/// Worst first on each level of a net. Under a floor with no room below there is room enough.
pub fn steep(p: &Project, g: &Geometry, n: &Net) -> Vec<Steep> {
    if n.medium != Medium::Waste {
        return Vec::new();
    }
    let mut out = Vec::new();
    for l in &n.levels {
        let all = hanging(l);
        let mut least: Option<(Mm, Mm)> = None;
        // the rooms with a ceiling that hides it not, the worst of each use
        let mut hung: Vec<(Mm, usize)> = Vec::new();
        for (room, ..) in under(p, g, l) {
            let Some((needs, has)) = worst(p, g, &all, room).filter(|x| x.0 > x.1) else {
                continue;
            };
            let short = needs - has;
            if least.is_none_or(|x| short > x.0 - x.1) {
                least = Some((needs, has));
            }
            let worn = p.worn(&p.elements[room]);
            if worn.is_some_and(|f| f.ceiling.is_some()) {
                match hung.iter_mut().find(|x| usage(p, x.1) == usage(p, room)) {
                    Some(x) if short > x.0 => *x = (short, room),
                    Some(_) => {}
                    None => hung.push((short, room)),
                }
            }
        }
        let (Some((needs, has)), Some((who, far, _))) = (least, needs(p, n, l)) else {
            continue;
        };
        out.push(Steep {
            level: l.level.clone(),
            who,
            far,
            needs,
            has,
            under: hung.iter().map(|x| x.1).collect(),
        });
    }
    out
}

/// Columns of the level below stand in the way as those of the level itself do.
pub(crate) fn columns(p: &Project, g: &Geometry, level: &str) -> Vec<Vec<Point2>> {
    let k = p.levels.iter().position(|l| l.name == level);
    let mut out = Vec::new();
    if let Some(k) = k.and_then(|k| k.checked_sub(1)) {
        for (i, e) in p.numbered_on(&p.levels[k].name) {
            if e.kind() == Kind::Column {
                out.extend(beside_columns(&g.items[i].solids));
            }
        }
    }
    out
}

/// Outlines of the beams that reach under the slab of a level, where waste hangs.
pub(crate) fn beams(p: &Project, g: &Geometry, level: &str) -> Vec<Vec<Point2>> {
    let floor = p.level(level).map_or(0.0, |l| l.elevation);
    let under = floor - depth(p, level);
    let all = g.items.iter().filter(|x| x.kind == Kind::Beam);
    let all = all.flat_map(|x| &x.solids);
    let all = all.filter(|s| s.z0 < under - 1.0 && s.z1 > under - USUAL);
    beside_columns(&all.cloned().collect::<Vec<_>>())
}

/// A waste pipe that would go through a beam.
#[derive(Debug, Clone, PartialEq)]
pub struct Through {
    pub level: String,
    pub beam: usize,
    /// How deep under the slab the beam reaches.
    pub deep: Mm,
    /// How deep the ceiling below hangs for the pipe to pass under it.
    pub needs: Mm,
}

/// Beams in the way of the waste pipes of a net, each once. A pipe that passes under one, or beside
/// it, is not told.
pub fn through(p: &Project, g: &Geometry, n: &Net) -> Vec<Through> {
    let mut out: Vec<Through> = Vec::new();
    if n.medium != Medium::Waste {
        return out;
    }
    let beams: Vec<(usize, &bimowl_geom::Prism, &[Point2])> = (g.items.iter().enumerate())
        .filter(|(_, x)| x.kind == Kind::Beam)
        .flat_map(|(i, x)| x.solids.iter().map(move |s| (i, s)))
        .filter_map(|(i, s)| match &s.profile {
            bimowl_geom::Profile::Polygon { outer, .. } => Some((i, s, &outer[..])),
            _ => None,
        })
        .collect();
    if beams.is_empty() {
        return out;
    }
    for x in crate::parts_of(p, std::slice::from_ref(n)) {
        let floor = p.level(&x.level).map_or(0.0, |l| l.elevation);
        let under = floor - depth(p, &x.level);
        let r = x.diameter / 2.0;
        for [(a, za), (b, zb)] in &x.lines {
            // what goes up beside a beam goes up through the slab
            if (a.x - b.x).abs() + (a.y - b.y).abs() < 1.0 {
                continue;
            }
            let (low, high) = (floor + za.min(*zb) - r, floor + za.max(*zb) + r);
            for (i, s, ring) in &beams {
                let meets = low < s.z1 - 1.0 && high > s.z0 + 1.0;
                if !meets || out.iter().any(|t| t.beam == *i) || !cuts(ring, *a, *b) {
                    continue;
                }
                let deep = under - s.z0;
                out.push(Through {
                    level: x.level.clone(),
                    beam: *i,
                    deep,
                    needs: ((deep + x.diameter) / 10.0).ceil() * 10.0,
                });
            }
        }
    }
    out
}

/// Whether a line goes through an outline.
fn cuts(ring: &[Point2], a: Point2, b: Point2) -> bool {
    let side = |o: Point2, d: Point2, q: Point2| {
        (d.x - o.x) * (q.y - o.y) - (d.y - o.y) * (q.x - o.x) > 0.0
    };
    let sides = (0..ring.len()).any(|k| {
        let (c, d) = (ring[k], ring[(k + 1) % ring.len()]);
        side(a, b, c) != side(a, b, d) && side(c, d, a) != side(c, d, b)
    });
    sides || bimowl_geom::poly::inside(a, ring)
}
