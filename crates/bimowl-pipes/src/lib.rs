// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pipes for the radiators: a `boiler` that stands in a room leads flow and return to every radiator of
//! its home, or of all homes without one if it stands in none. Nobody writes the way: it is found
//! on the floor along the walls and through the doors (`way.rs`), square to the axes, and up by a
//! shaft `for heating` or over the boiler itself. Sizes follow from the watts by [`size`]. A first
//! estimate, no design of a heating. W0589: a radiator no way leads to. W0590: a floor that does
//! not cover them. Cold and hot water go the same kind of way (`water.rs`), W0591.

mod crossing;
pub mod floors;
mod parts;
pub mod press;
mod stack;
mod stood;
mod waste;
mod water;
mod way;

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::Mm;
use bimowl_core::model::{ElementData, Kind, Point2, Project, Strip};
use bimowl_geom::{Geometry, furniture};
use bimowl_homes::{home_of, homes};
use std::collections::{BTreeMap, BTreeSet};
use way::{BESIDE, Floor};

pub use crossing::{Crossed, crossed};
pub use parts::{HALF, Line, Part, bare, parts, parts_of, straight};
pub use stack::{OUT, STACK, STACKS, cover_at};
pub use waste::{
    FALL, Seen, Steep, Through, UNITS, USUAL, WASTE, cover, covers, enough, least, loose, may,
    seen, steep, tens, through,
};
pub use water::{RUNS, TAPS, water, water_on};
pub use way::{Cables, Wired};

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
    called(&SIZES, size)
}

fn called(all: &[(f64, f64)], size: usize) -> String {
    let say = |(outside, wall): (f64, f64)| format!("{outside}x{wall}");
    match all.get(size) {
        Some(s) => say(*s),
        None => format!("over {}", say(all[all.len() - 1])),
    }
}

/// What runs in a pipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Medium {
    /// Flow and return, in W.
    Heating,
    /// One pipe, in l/s of all taps behind it.
    Cold,
    Hot,
    /// One pipe with a fall, in units of all points behind it.
    Waste,
    /// Upright in a shaft, for waste of all levels, and its vent over the roof.
    Stack,
}

impl Medium {
    pub fn word(self) -> &'static str {
        match self {
            Medium::Heating => "heating",
            Medium::Cold => "cold",
            Medium::Hot => "hot",
            Medium::Waste => "waste",
            Medium::Stack => "stack",
        }
    }

    /// The smallest pipe for a load, by its place in [`Medium::sizes`]; their number if none is enough.
    pub fn size(self, load: f64) -> usize {
        match self {
            Medium::Heating => size(load),
            Medium::Waste => waste::size(load),
            Medium::Stack => stack::size(load),
            _ => water::size(load),
        }
    }

    /// Outside and wall of its pipes.
    pub fn sizes(self) -> &'static [(f64, f64)] {
        match self {
            Medium::Waste => &WASTE,
            Medium::Stack => &STACK,
            _ => &SIZES,
        }
    }

    /// `20x2`, `110x2.7`
    pub fn name(self, size: usize) -> String {
        called(self.sizes(), size)
    }

    /// Pipes side by side.
    pub fn pipes(self) -> f64 {
        if self == Medium::Heating { 2.0 } else { 1.0 }
    }

    /// Its line so far from a wall.
    fn beside(self) -> Mm {
        match self {
            Medium::Heating => BESIDE,
            Medium::Cold => 200.0,
            Medium::Hot => 260.0,
            Medium::Waste | Medium::Stack => 150.0,
        }
    }
}

/// Where pipes begin.
#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    /// A boiler or a meter, by its element.
    Piece(usize),
    /// A shaft by its place in the project, and the home it feeds.
    Shaft(usize, Option<String>),
    /// A written pipe that ends in the home, by its element.
    Run(usize, Option<String>),
}

impl Source {
    pub fn piece(&self) -> Option<usize> {
        match self {
            Source::Piece(i) => Some(*i),
            _ => None,
        }
    }

    /// `L00/piece/laundry.boiler`, `shaft riser for flat-1`
    pub fn label(&self, p: &Project) -> String {
        let (from, home) = match self {
            Source::Piece(i) => (p.elements[*i].id().to_string(), &None),
            Source::Run(i, h) => (p.elements[*i].id().to_string(), h),
            Source::Shaft(k, h) => (format!("shaft {}", p.shafts[*k].name), h),
        };
        match home {
            Some(h) => format!("{from} for {h}"),
            None => from,
        }
    }
}

/// A straight piece of flow and return side by side; the line is the middle between them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    pub a: Point2,
    pub b: Point2,
    pub watts: f64,
    /// The size of the pipe that lies there already, in works.
    pub has: Option<usize>,
}

impl Leg {
    /// The place in the sizes of its medium; what stands and is wide enough stays.
    pub fn size(&self, m: Medium) -> usize {
        m.size(self.watts).max(self.has.unwrap_or(0))
    }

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
    /// From the floor up to a tap.
    pub up: Mm,
    /// Waste that would come in lower than what stands: a pipe of its own to the shaft.
    pub apart: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OnLevel {
    pub level: String,
    pub branches: Vec<Branch>,
    /// Walls it goes through where there is no door.
    pub holes: usize,
    /// How far below the floor pipes for waste hang.
    pub depth: Mm,
    /// Of waste that stands: how far off its foot the farthest point is or was, so that it keeps its fall.
    pub stood: Mm,
}

/// Up or down from the level of the boiler to the next one.
#[derive(Debug, Clone, PartialEq)]
pub struct Riser {
    pub at: Point2,
    pub from: String,
    /// The same as `from` for the end of a vent.
    pub to: String,
    /// How far under the lower level it begins.
    pub low: Mm,
    pub height: Mm,
    pub watts: f64,
    /// The size of what goes up there already, in works.
    pub has: Option<usize>,
}

impl Riser {
    /// As [`Leg::size`].
    pub fn size(&self, m: Medium) -> usize {
        m.size(self.watts).max(self.has.unwrap_or(0))
    }
}

/// What one boiler, meter or shaft feeds.
#[derive(Debug, Clone, PartialEq)]
pub struct Net {
    pub medium: Medium,
    pub source: Source,
    pub levels: Vec<OnLevel>,
    pub risers: Vec<Riser>,
    /// Radiators and how far they are from the boiler, as the pipe runs.
    pub fed: Vec<(usize, Mm)>,
    /// Radiators no way leads to.
    pub lost: Vec<usize>,
    pub watts: f64,
    /// Of a stack that would end over a room: the shaft it goes on in.
    pub onto: Option<usize>,
}

impl Net {
    /// Metres of pipe by size, flow and return together: on a level, or in all with the risers.
    pub fn metres(&self, level: Option<&str>) -> BTreeMap<usize, f64> {
        let mut out = BTreeMap::new();
        let mut add = |k: usize, mm: Mm| {
            *out.entry(k).or_insert(0.0) += self.medium.pipes() * mm / 1000.0;
        };
        for l in &self.levels {
            if level.is_none_or(|n| n == l.level) {
                let legs = l.branches.iter().flat_map(|b| &b.legs);
                legs.for_each(|x| add(x.size(self.medium), x.length()));
                for b in l.branches.iter().filter(|b| b.up > 0.0) {
                    add(b.legs.last().map_or(0, |x| x.size(self.medium)), b.up);
                }
            }
        }
        if level.is_none() {
            self.risers
                .iter()
                .for_each(|r| add(r.size(self.medium), r.height));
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
    let homes_of: Vec<_> = boilers.iter().map(|(i, _)| home(*i)).collect();
    let own: BTreeSet<_> = homes_of.iter().copied().flatten().collect();
    let its: Vec<_> = stand.iter().map(|(i, _)| home(*i)).collect();
    let stood = stood::before(p, nets);
    // a manifold takes what the floors on it give
    let floors = floors::watts(p, g);
    let mut out = Vec::new();
    for ((boiler, frame), of) in boilers.iter().copied().zip(homes_of.iter().copied()) {
        // of several in a home each feeds what is nearest to it
        let rivals = boilers.iter().zip(&homes_of).filter(|x| *x.1 == of);
        let rivals: Vec<_> = rivals.map(|((i, f), _)| (*i, foot(f, false))).collect();
        let mut heaters = Heaters::new();
        for ((i, f), its) in stand.iter().zip(its.iter().copied()) {
            let radiator = named(*i).and_then(|n| p.types.heats(n)).map(|h| h.0);
            let Some(watts) = radiator.or(floors.get(i).copied()) else {
                continue;
            };
            let mine = match of {
                Some(_) => its == of,
                None => its.is_none_or(|h| !own.contains(&h)),
            };
            let level = p.levels.iter().position(|l| l.name == p.elements[*i].level);
            if let (true, Some(l)) = (mine, level) {
                let to = (*i, foot(f, true), watts);
                if nearest(p, &rivals, *i, to.1) != Some(*boiler) {
                    continue;
                }
                heaters.entry(l).or_default().push(to);
            }
        }
        let of = Of {
            medium: Medium::Heating,
            piece: *boiler,
            at: foot(frame, false),
        };
        out.push(net(p, g, &of, &p.elements[*boiler].level, &heaters, &stood));
    }
    out
}

/// Which of some pieces is nearest to another, as pipes run: a storey between them counts five times.
fn nearest(p: &Project, all: &[(usize, Point2)], i: usize, at: Point2) -> Option<usize> {
    let up = |i: usize| (p.level(&p.elements[i].level)).map_or(0.0, |l| l.elevation);
    let far = |x: &&(usize, Point2)| {
        (x.1.x - at.x).abs() + (x.1.y - at.y).abs() + 5.0 * (up(x.0) - up(i)).abs()
    };
    let least = all.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
    least.map(|x| x.0)
}

/// The piece pipes begin at.
struct Of {
    medium: Medium,
    piece: usize,
    at: Point2,
}

fn net(p: &Project, g: &Geometry, of: &Of, on: &str, heaters: &Heaters, stood: &[Net]) -> Net {
    let (boiler, at) = (of.piece, of.at);
    let shaft_for = match of.medium {
        Medium::Heating => "heating",
        _ => "water",
    };
    let level = |i: usize| p.levels[i].name.clone();
    let ground = p.levels.iter().position(|l| l.name == on).unwrap_or(0);
    let mut net = Net {
        medium: of.medium,
        source: Source::Piece(boiler),
        levels: Vec::new(),
        risers: Vec::new(),
        fed: Vec::new(),
        lost: Vec::new(),
        onto: None,
        watts: 0.0,
    };
    let sum = |l: &usize| heaters[l].iter().map(|h| h.2).sum::<f64>();
    net.watts = heaters.keys().map(sum).sum();
    let away: Vec<usize> = heaters.keys().copied().filter(|l| *l != ground).collect();
    // up a shaft for heating that opens all these levels, else over the boiler
    let shaft = p.shafts.iter().find(|s| {
        let opens = |l: usize| s.levels.contains(&p.levels[l].name);
        s.media.iter().any(|m| m == shaft_for) && opens(ground) && away.iter().all(|l| opens(*l))
    });
    let shaft = shaft.map(|s| water::middle(&s.outline(p)));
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
        let mut floor = Floor::of(p, g, &name, root, &to, of.medium, stood);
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
                    low: 0.0,
                    height: (p.levels[w[1]].elevation - p.levels[w[0]].elevation).abs(),
                    watts,
                    has: None,
                });
            }
        }
    }
    stood::risers(&mut net, stood);
    net
}

/// The drop that hides all over a room, and a strip along one wall that would do too.
pub type Drops = BTreeMap<usize, (Mm, Option<Strip>)>;

/// W0589, W0590, W0591, W0592, W0593, W0594
pub fn warnings(
    p: &Project,
    g: &Geometry,
    origins: &[(String, u32, u32)],
    drops: &Drops,
) -> Vec<Diagnostic> {
    let mut out = floors::warnings(p, g, origins);
    // once for each type of floor
    let mut told: Vec<String> = Vec::new();
    for n in nets(p, g).into_iter().chain(water(p, g)) {
        // from a shaft they may as well hang under the ceiling
        let floors = n.source.piece().map(|_| bare(p, g, &n));
        for (level, slab, mm) in floors.unwrap_or_default() {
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
                "{}: slab {slab} has no single layer of {mm:.0} mm on top for the pipes of {}",
                p.elements[i].id(),
                n.source.label(p)
            );
            let hint = format!("type slab {slab} layers screed {mm:.0}, concrete …");
            out.push(Diagnostic::warning(file, line, col, "W0590", msg).with_hint(&hint));
            told.push(slab);
        }
        for x in steep(p, g, &n) {
            let (file, line, col) = origins.get(x.who).cloned().unwrap_or_default();
            let msg = format!(
                "waste of {} falls {:.0} mm on {:.1} m to {} and needs {:.0} mm under the slab, {}",
                p.elements[x.who].id(),
                FALL * x.far,
                x.far / 1000.0,
                n.source.label(p),
                x.needs,
                x.there()
            );
            // one ceiling hides what else is there too
            let all = x.under.iter().filter_map(|r| drops.get(r));
            let drop = all.clone().map(|d| d.0).fold(x.needs, Mm::max);
            // where a strip hides the rest, the field has only to hide this
            let fits = |mm: Mm| {
                x.under
                    .iter()
                    .all(|r| may(p, g, *r).is_none_or(|m| m + 0.5 >= mm))
            };
            let drop = if fits(drop) || !fits(x.needs) {
                drop
            } else {
                x.needs
            };
            let hint = covers(p, g, &x.under, drop, all.map(|d| d.1).next().flatten());
            out.push(Diagnostic::warning(file, line, col, "W0592", msg).with_hint(&hint));
        }
        for x in through(p, g, &n) {
            let (file, line, col) = origins.get(x.beam).cloned().unwrap_or_default();
            let msg = format!(
                "waste to {} on {} goes through {}, {:.0} mm deep under the slab",
                n.source.label(p),
                x.level,
                p.elements[x.beam].id(),
                x.deep
            );
            let hint = format!(
                "a shaft `for drain` on this side of the beam, the taps along it, or a ceiling of {:.0} mm below it to pass under",
                x.needs
            );
            out.push(Diagnostic::warning(file, line, col, "W0594", msg).with_hint(&hint));
        }
        if let Some((over, i)) = stack::ends(p, g, &n) {
            let (file, line, col) = origins.get(i).cloned().unwrap_or_default();
            let msg = format!(
                "the stack of {} ends on {over} over {}",
                n.source.label(p),
                p.elements[i].id()
            );
            let hint = "`levels` of the shaft down to the lowest one, or another shaft `for drain` beside it that opens this level too and goes down";
            out.push(Diagnostic::warning(file, line, col, "W0593", msg).with_hint(hint));
        }
        let Some(i) = n.lost.first() else { continue };
        let (file, line, col) = origins.get(*i).cloned().unwrap_or_default();
        let more = match n.lost.len() - 1 {
            0 => String::new(),
            k => format!(" and {k} more"),
        };
        let msg = format!(
            "no way for {} from {} to {}{more}",
            match n.medium {
                Medium::Heating => "pipes".to_string(),
                m => format!("{} water", m.word()),
            },
            n.source.label(p),
            p.elements[*i].id()
        );
        let code = match n.medium {
            Medium::Heating => "W0589",
            _ => "W0591",
        };
        let hint = "pipes lie on the floor of rooms, along walls and through doors, and go up where they begin or in a shaft `for heating` or `for water`";
        out.push(Diagnostic::warning(file, line, col, code, msg).with_hint(hint));
    }
    out
}

#[cfg(test)]
mod tests;
