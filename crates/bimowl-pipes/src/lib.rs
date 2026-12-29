// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pipes for the radiators: a `boiler` that stands in a room leads flow and return to every radiator of
//! its home, or of all homes without one if it stands in none. Nobody writes the way: it is found
//! on the floor along the walls and through the doors (`way.rs`), square to the axes, and up by a
//! shaft `for heating` or over the boiler itself. Sizes follow from the watts by [`size`]. A first
//! estimate, no design of a heating. W0589: a radiator no way leads to. W0590: a floor that does
//! not cover them.

mod parts;
mod way;

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::Mm;
use bimowl_core::model::{ElementData, Kind, Point2, Project};
use bimowl_geom::{Geometry, furniture};
use bimowl_homes::{home_of, homes};
use std::collections::{BTreeMap, BTreeSet};
use way::Floor;

pub use parts::{HALF, Line, Part, bare, parts};

/// Pipes of plastic with aluminium: outside, wall, and how many watts they carry when the water cools by
/// [`COOLS`] degrees and runs at [`SPEED`].
pub const SIZES: [(f64, f64); 7] = [
    (16.0, 2.0),
    (20.0, 2.0),
    (25.0, 2.5),
    (32.0, 3.0),
    (40.0, 3.5),
    (50.0, 4.0),
    (63.0, 4.5),
];
/// Degrees between flow and return.
pub const COOLS: f64 = 10.0;
/// m/s, so that nobody hears it.
pub const SPEED: f64 = 0.5;

/// What a pipe carries at most, in W: water holds 1.163 Wh for each litre and degree.
pub fn carries((outside, wall): (f64, f64)) -> f64 {
    let inside = (outside - 2.0 * wall) / 1000.0;
    let litres = std::f64::consts::PI / 4.0 * inside * inside * SPEED * 3600.0 * 1000.0;
    litres * 1.163 * COOLS
}

/// The smallest pipe for so many watts, by its place in [`SIZES`]; their number if none is enough.
pub fn size(watts: f64) -> usize {
    let enough = SIZES.iter().position(|s| carries(*s) >= watts);
    enough.unwrap_or(SIZES.len())
}

/// `20x2`, or `over 63x4.5` for more than bimowl has a size for.
pub fn name(size: usize) -> String {
    let say = |(outside, wall): (f64, f64)| format!("{outside}x{wall}");
    match SIZES.get(size) {
        Some(s) => say(*s),
        None => format!("over {}", say(SIZES[SIZES.len() - 1])),
    }
}

/// A straight piece of flow and return side by side; the line is the middle between them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    pub a: Point2,
    pub b: Point2,
    pub watts: f64,
}

impl Leg {
    pub fn length(&self) -> Mm {
        (self.a.x - self.b.x).abs() + (self.a.y - self.b.y).abs()
    }
}

/// From the boiler, or from a leg of a branch before it, to one radiator.
#[derive(Debug, Clone, PartialEq)]
pub struct Branch {
    pub to: usize,
    pub legs: Vec<Leg>,
    /// The way of the leg it starts at.
    pub off: Option<Point2>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OnLevel {
    pub level: String,
    pub branches: Vec<Branch>,
    /// Walls it goes through where there is no door.
    pub holes: usize,
}

/// Up or down from the level of the boiler to the next one.
#[derive(Debug, Clone, PartialEq)]
pub struct Riser {
    pub at: Point2,
    pub from: String,
    pub to: String,
    pub height: Mm,
    pub watts: f64,
}

/// What one boiler feeds.
#[derive(Debug, Clone, PartialEq)]
pub struct Net {
    pub boiler: usize,
    pub levels: Vec<OnLevel>,
    pub risers: Vec<Riser>,
    /// Radiators and how far they are from the boiler, as the pipe runs.
    pub fed: Vec<(usize, Mm)>,
    /// Radiators no way leads to.
    pub lost: Vec<usize>,
    pub watts: f64,
}

impl Net {
    /// Metres of pipe by size, flow and return together: on a level, or in all with the risers.
    pub fn metres(&self, level: Option<&str>) -> BTreeMap<usize, f64> {
        let mut out = BTreeMap::new();
        let mut add = |watts: f64, mm: Mm| {
            *out.entry(size(watts)).or_insert(0.0) += 2.0 * mm / 1000.0;
        };
        for l in &self.levels {
            if level.is_none_or(|n| n == l.level) {
                let legs = l.branches.iter().flat_map(|b| &b.legs);
                legs.for_each(|x| add(x.watts, x.length()));
            }
        }
        if level.is_none() {
            self.risers.iter().for_each(|r| add(r.watts, r.height));
        }
        out
    }
}

/// Where the pipes of a piece come out of the floor: below its middle, or one end of a radiator.
fn foot(f: &furniture::Frame, heater: bool) -> Point2 {
    match heater {
        true => f.at((f.width / 2.0 - 60.0).max(0.0), f.depth / 2.0),
        false => f.at(0.0, f.depth / 2.0),
    }
}

/// Radiators of one boiler by level: element, its foot, its watts.
type Heaters = BTreeMap<usize, Vec<(usize, Point2, f64)>>;

/// Every boiler with its pipes, in the order they are written.
pub fn nets(p: &Project, g: &Geometry) -> Vec<Net> {
    let named = |i: usize| p.elements[i].type_name();
    let shape = |i: usize| named(i).and_then(|n| p.types.piece(n));
    let is = |i: usize| shape(i).is_some_and(|t| t.shape == "boiler");
    let some = p.elements.iter().enumerate();
    if !some
        .filter(|(_, e)| e.kind() == Kind::Piece)
        .any(|(i, _)| is(i))
    {
        return Vec::new();
    }
    let stand = furniture::frames(p, &g.items);
    let stand = stand.into_iter().filter_map(|(i, f)| Some((i, f.ok()?)));
    let stand: Vec<_> = stand.collect();
    // the home a piece stands in: its first level and its name
    let all = homes(p, g);
    let home = |i: usize| -> Option<usize> {
        let ElementData::Piece(x) = &p.elements[i].data else {
            return None;
        };
        let level = &p.elements[i].level;
        let of = p
            .elements_on(level)
            .find_map(|e| match (&e.data, e.name == x.room) {
                (ElementData::Space(s), true) => Some(home_of(&e.name, &s.usage)),
                _ => None,
            })?;
        let of = of.unwrap_or(bimowl_homes::HOUSE);
        all.iter()
            .position(|h| h.name == of && h.levels.contains(level))
    };
    let boilers: Vec<_> = stand.iter().filter(|(i, _)| is(*i)).collect();
    let mut taken: BTreeSet<Option<usize>> = BTreeSet::new();
    let own: BTreeSet<_> = boilers.iter().filter_map(|(i, _)| home(*i)).collect();
    let mut out = Vec::new();
    for (boiler, frame) in boilers {
        let of = home(*boiler);
        // a second one in a home feeds nothing more
        if !taken.insert(of) {
            continue;
        }
        let mut heaters = Heaters::new();
        for (i, f) in &stand {
            let Some((watts, _)) = named(*i).and_then(|n| p.types.heats(n)) else {
                continue;
            };
            let its = home(*i);
            let mine = match of {
                Some(_) => its == of,
                None => its.is_none_or(|h| !own.contains(&h)),
            };
            let level = p.levels.iter().position(|l| l.name == p.elements[*i].level);
            if let (true, Some(l)) = (mine, level) {
                let to = (*i, foot(f, true), watts);
                heaters.entry(l).or_default().push(to);
            }
        }
        out.push(net(p, g, *boiler, foot(frame, false), &heaters));
    }
    out
}

fn net(p: &Project, g: &Geometry, boiler: usize, at: Point2, heaters: &Heaters) -> Net {
    let level = |i: usize| p.levels[i].name.clone();
    let on = p.elements[boiler].level.as_str();
    let ground = p.levels.iter().position(|l| l.name == on).unwrap_or(0);
    let mut net = Net {
        boiler,
        levels: Vec::new(),
        risers: Vec::new(),
        fed: Vec::new(),
        lost: Vec::new(),
        watts: 0.0,
    };
    let sum = |l: &usize| heaters[l].iter().map(|h| h.2).sum::<f64>();
    net.watts = heaters.keys().map(sum).sum();
    let away: Vec<usize> = heaters.keys().copied().filter(|l| *l != ground).collect();
    // up a shaft for heating that opens all these levels, else over the boiler
    let shaft = p.shafts.iter().find(|s| {
        let opens = |l: usize| s.levels.contains(&p.levels[l].name);
        s.media.iter().any(|m| m == "heating") && opens(ground) && away.iter().all(|l| opens(*l))
    });
    let shaft = shaft.map(|s| {
        let o = s.outline(p);
        let n = o.len().max(1) as f64;
        let sum = |f: fn(&Point2) -> Mm| o.iter().map(f).sum::<Mm>() / n;
        Point2::new(sum(|q| q.x), sum(|q| q.y))
    });
    let up = shaft.unwrap_or(at);
    // how far the foot of the riser is from the boiler
    let mut before = 0.0;
    let mut levels = vec![ground];
    levels.extend(&away);
    for l in levels {
        let mut to = heaters.get(&l).cloned().unwrap_or_default();
        let root = if l == ground { at } else { up };
        if l == ground && !away.is_empty() && shaft.is_some() {
            to.push((boiler, up, away.iter().map(sum).sum()));
        }
        let name = level(l);
        let mut floor = Floor::of(p, g, &name, root, &to);
        let (on, fed, lost) = floor.lay(root, &to);
        if l == ground {
            before = fed.iter().find(|x| x.0 == boiler).map_or(before, |x| x.1);
        }
        let rise = (p.levels[l].elevation - p.levels[ground].elevation).abs();
        let reach = if l == ground { 0.0 } else { before + rise };
        let fed = fed.into_iter().filter(|x| x.0 != boiler);
        net.fed.extend(fed.map(|(i, d)| (i, d + reach)));
        net.lost.extend(lost.into_iter().filter(|i| *i != boiler));
        if !on.branches.is_empty() {
            net.levels.push(on);
        }
    }
    // what goes on beyond a level
    for (dir, all) in [
        (1, (ground..p.levels.len()).collect::<Vec<_>>()),
        (-1, (0..=ground).rev().collect()),
    ] {
        for w in all.windows(2) {
            let beyond = |l: &&usize| (**l as i64 - w[1] as i64) * dir >= 0;
            let watts: f64 = away.iter().filter(beyond).map(sum).sum();
            if watts > 0.0 {
                net.risers.push(Riser {
                    at: up,
                    from: level(w[0]),
                    to: level(w[1]),
                    height: (p.levels[w[1]].elevation - p.levels[w[0]].elevation).abs(),
                    watts,
                });
            }
        }
    }
    net
}

/// W0589, W0590
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for n in nets(p, g) {
        // once for each boiler and type of floor
        let mut told: Vec<String> = Vec::new();
        for (level, slab, mm) in bare(p, g, &n) {
            if told.contains(&slab) {
                continue;
            }
            let of = |e: &&bimowl_core::model::Element| match &e.data {
                ElementData::Slab(s) => e.level == level && s.slab_type == slab,
                _ => false,
            };
            let Some(i) = p.elements.iter().position(|e| of(&e)) else {
                continue;
            };
            let (file, line, col) = origins.get(i).cloned().unwrap_or_default();
            let msg = format!(
                "{}: slab {slab} has no layer of {mm:.0} mm on top for the pipes of {}",
                p.elements[i].id(),
                p.elements[n.boiler].id()
            );
            let hint = format!("type slab {slab} layers screed {mm:.0}, concrete …");
            out.push(Diagnostic::warning(file, line, col, "W0590", msg).with_hint(&hint));
            told.push(slab);
        }
        let Some(i) = n.lost.first() else { continue };
        let (file, line, col) = origins.get(*i).cloned().unwrap_or_default();
        let more = match n.lost.len() - 1 {
            0 => String::new(),
            k => format!(" and {k} more"),
        };
        let msg = format!(
            "no way for pipes from {} to {}{more}",
            p.elements[n.boiler].id(),
            p.elements[*i].id()
        );
        let hint = "pipes lie on the floor of rooms, along walls and through doors, and go up over the boiler or in a shaft `for heating`";
        out.push(Diagnostic::warning(file, line, col, "W0589", msg).with_hint(hint));
    }
    out
}

#[cfg(test)]
mod tests;
