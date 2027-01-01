// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Which rooms one reaches from the street on wheels: over the plot, through doors, by lifts and ramps.
//!
//! Every way is looked for at once, and the one that meets the fewest bars counts: a room no bar lies
//! before is reached, for another the first bar on its way is told. The chair and what it gets over are
//! bimowl's own numbers, no standard's. Furniture, room to turn and the weight of doors are not looked at;
//! of a home it is enough to get into one room.

mod bays;
mod beside;
mod ground;
mod sheet;
mod turn;

pub use bays::{Bay, wide};
pub use beside::{Cramped, cramped};
pub use sheet::{Sheet, sheet};
pub use turn::{Turn, turns};

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::Geometry;
use ground::{HEAD, ring};
use std::collections::BTreeMap;

/// Width of a chair, and its length.
pub const WIDE: Mm = 700.0;
pub const LONG: Mm = 1200.0;
/// What a door has to leave free; frame and leaf take `LEAF` of its size.
pub const CLEAR: Mm = 800.0;
pub const LEAF: Mm = 100.0;
/// So high a step is got over, unless a `rule room step max` says else.
pub const STEP: Mm = 20.0;
/// A ramp, a drive or ground that climbs more (%) is not: `rule ramp slope max 6 for people`, or 8.
pub fn slope(p: &Project) -> f64 {
    p.for_people("slope", true)
        .unwrap_or(bimowl_core::model::WALKED)
}

/// What ends a way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bar {
    /// A door too narrow.
    Door(usize),
    /// A step so high, and the door nearest to it.
    Step(Mm, Option<usize>),
    Stair(usize),
    /// A lift whose car or door is too small.
    Lift(usize),
    /// A ramp too steep, in %.
    Ramp(usize, f64),
    /// Ground or the drive of a paving, in %.
    Steep(f64),
    /// A gap narrower than a chair, on a level.
    Tight(usize, Point2),
}

/// How one gets into a place.
#[derive(Debug, Clone, PartialEq)]
pub enum Way {
    Free,
    /// The bars of the way with the fewest, from the street on, each once.
    Barred(Vec<Bar>),
    /// No way at all: nothing leads there.
    Closed,
}

/// A room, or a home.
pub struct Place {
    /// `L01/space/office`, or `L01/flat-1`.
    pub name: String,
    pub level: usize,
    /// The element of the (first) room.
    pub room: usize,
    pub usage: String,
    pub way: Way,
}

pub struct Access {
    pub step: Mm,
    pub places: Vec<Place>,
    /// Whether the plot has a street; else one begins all round the building.
    pub street: bool,
    /// Bays beside which a chair has room.
    pub bays: Vec<Bay>,
}

impl Access {
    /// Bars with the places behind them, those with most first. A place behind two is with both.
    pub fn bars(&self) -> Vec<(Option<Bar>, Vec<&Place>)> {
        let mut out: Vec<(Option<Bar>, Vec<&Place>)> = Vec::new();
        for x in &self.places {
            let bars: Vec<Option<Bar>> = match &x.way {
                Way::Free => continue,
                Way::Barred(all) => all.iter().copied().map(Some).collect(),
                Way::Closed => vec![None],
            };
            for bar in bars {
                match out.iter_mut().find(|o| o.0 == bar) {
                    Some(o) => o.1.push(x),
                    None => out.push((bar, vec![x])),
                }
            }
        }
        out.sort_by_key(|o| std::cmp::Reverse(o.1.len()));
        out
    }
}

/// The step a model allows, if it asks for a way on wheels: `rule room step max 20`.
pub fn asked(p: &Project) -> Option<&bimowl_core::model::Rule> {
    let mut all = p.rules.iter();
    all.find(|r| r.kind == Kind::Space && r.measure == "step" && r.max.is_some())
}

/// Nobody has to get there on wheels.
fn left_out(usage: &str) -> bool {
    usage.starts_with("stair")
        || ["shaft", "lift", "plant", "duct", "riser", "void"].contains(&usage)
}

/// How one gets from the street into each room, or into one room of each home.
pub fn access(p: &Project, g: &Geometry) -> Access {
    let step = asked(p).and_then(|r| r.max).unwrap_or(STEP);
    let found = ground::ways(p, g, step);
    let homes = bimowl_homes::homes(p, g);
    let mut first: BTreeMap<usize, usize> = BTreeMap::new();
    let mut places: Vec<Place> = Vec::new();
    for (l, level) in p.levels.iter().enumerate() {
        for (i, e) in p.numbered_on(&level.name) {
            let ElementData::Space(s) = &e.data else {
                continue;
            };
            if s.massing || left_out(&s.usage) {
                continue;
            }
            let way = found.room(l, i);
            let home = homes.iter().position(|h| h.rooms.contains(&i));
            if let Some(k) = home.and_then(|h| first.get(&h)) {
                if better(&way, &places[*k].way) {
                    places[*k].way = way;
                }
                continue;
            }
            if let Some(h) = home {
                first.insert(h, places.len());
            }
            places.push(Place {
                name: home.map_or_else(|| e.id().to_string(), |h| homes[h].id()),
                level: l,
                room: i,
                usage: s.usage.clone(),
                way,
            });
        }
    }
    Access {
        step,
        places,
        street: !p.site.streets.is_empty(),
        bays: bays::bays(p, g, &found),
    }
}

fn better(a: &Way, b: &Way) -> bool {
    let n = |w: &Way| match w {
        Way::Free => 0,
        Way::Barred(all) => all.len(),
        Way::Closed => usize::MAX,
    };
    n(a) < n(b)
}

/// What a bar is, and what helps.
pub fn told(p: &Project, a: &Access, bar: Option<Bar>) -> (String, &'static str) {
    let id = |i: usize| p.elements[i].id().to_string();
    match bar {
        None => (
            "no way leads there".into(),
            "a door into it, and a lift or a ramp to its level",
        ),
        Some(Bar::Door(i)) => {
            let size = ground::door(p, i).unwrap_or(0.0);
            (
                format!(
                    "{} is {size:.0} wide: {:.0} clear, needs {CLEAR:.0}",
                    id(i),
                    size - LEAF
                ),
                "a door type 900 wide or more",
            )
        }
        Some(Bar::Step(z, door)) => (
            format!(
                "a step of {z:.0} mm, {:.0} at most{}",
                a.step,
                door.map_or(String::new(), |i| format!(", before {}", id(i)))
            ),
            "`site paving` before the door at the `level` of the floor, with a `ramp` down to the ground",
        ),
        Some(Bar::Stair(i)) => (
            format!("only {} leads there", id(i)),
            "a lift: `bimowl forms lifts`; or the room on a level one reaches",
        ),
        Some(Bar::Lift(i)) => {
            let size = match &p.elements[i].data {
                ElementData::Lift(x) => p.types.lift.get(&x.lift_type),
                _ => None,
            };
            let door = size.and_then(|t| p.types.door.get(&t.door));
            (
                format!(
                    "{} has a car of {:.0} x {:.0} and a door of {:.0}: a chair needs {CLEAR:.0} x {LONG:.0} and {CLEAR:.0}",
                    id(i),
                    size.map_or(0.0, |t| t.width),
                    size.map_or(0.0, |t| t.depth),
                    door.map_or(0.0, |d| d.width)
                ),
                "a larger car: type lift P8 size 1100x1400 door D90 persons 8 speed 1.0",
            )
        }
        Some(Bar::Ramp(i, k)) => (
            format!("{} climbs {k:.1} %, {:.0} at most", id(i), slope(p)),
            "a longer ramp, or a lift",
        ),
        Some(Bar::Steep(k)) => (
            format!(
                "the ground or a drive climbs {k:.1} %, {:.0} at most",
                slope(p)
            ),
            "`ramp` instead of `drive`, or paving at the level of the street",
        ),
        Some(Bar::Tight(l, q)) => {
            let near = bimowl_cars::place(p, q).map_or(String::new(), |x| format!(" near {x}"));
            (
                format!(
                    "less than {WIDE:.0} mm are free on {}{near}",
                    p.levels[l].name
                ),
                "move what stands there apart",
            )
        }
    }
}

/// W0628: rooms one does not reach on wheels, one line a bar; only for a model that asks for it.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let all = (asked(p).is_some() || bays::asked(p)).then(|| access(p, g));
    let mut out = Vec::new();
    if let Some(a) = &all {
        out.extend(reached(p, a, origins));
        out.extend(bays::short(p, &a.bays, origins));
    }
    // a line of a template is told once for all its levels
    let mut more = turned(p, g, origins);
    more.extend(beside(p, g, origins));
    out.extend(bimowl_core::resolve::finish_diags(more));
    out
}

/// W0630: doors whose handle one in a chair does not get beside.
fn beside(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let all = cramped(p, g).into_iter().filter_map(|c| {
        let (file, line, col) = origins.get(c.door)?;
        let id = |i: usize| p.elements[i].id().to_string();
        let by = c.by.map_or("a shaft".to_string(), id);
        let msg = format!(
            "{} has {:.0} mm beside its handle to {by}, {:.0} asked",
            id(c.door),
            c.free.floor(),
            c.asked
        );
        let lack = (c.asked - c.free).ceil();
        let hint = match c.hinge {
            Some(side) => format!("`hinge {side}` leaves room; or `at` {lack:.0} farther from it"),
            None => format!(
                "`at` {lack:.0} farther from it, or let it open to the other side: `into <room>`"
            ),
        };
        Some(Diagnostic::warning(file, *line, *col, "W0630", msg).with_hint(hint))
    });
    all.collect()
}

/// W0629: no room to turn where a rule asks for it; a lift is told once, with its worst level.
fn turned(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let all = turns(p, g);
    let short: Vec<&Turn> = all.iter().filter(|t| !t.fits()).collect();
    let mut out = Vec::new();
    for t in &short {
        let same = || short.iter().filter(|x| x.of == t.of);
        let worst = same().reduce(|a, b| if b.free < a.free { b } else { a });
        if worst.is_none_or(|w| !std::ptr::eq(*w, *t)) {
            continue;
        }
        let (Some((file, line, col)), e) = (origins.get(t.of), &p.elements[t.of]) else {
            continue;
        };
        let one = match &e.data {
            ElementData::Space(s) => p
                .rules
                .iter()
                .any(|r| r.measure == "turn" && r.one && r.types.contains(&s.usage)),
            _ => false,
        };
        let place = match (&e.data, same().count()) {
            (ElementData::Lift(_), n) => {
                let more = match n {
                    1 => String::new(),
                    _ => format!(" and {} more", n - 1),
                };
                format!("before {} on {}{more}", e.id(), p.levels[t.level].name)
            }
            _ if one => format!("in {}, the best of its use", e.id()),
            _ => format!("in {}", e.id()),
        };
        let msg = format!(
            "no room to turn {place}: a circle of {:.0} mm is free, {:.0} asked, {:.0} lack",
            t.free.floor(),
            t.asked,
            (t.asked - t.free).ceil()
        );
        let hint = match t.without {
            Some((i, then)) if then >= t.asked - 1.0 => {
                format!("{} stands in it: move that", p.elements[i].id())
            }
            Some((i, then)) => format!(
                "{} stands in it: without it {:.0}; a wider room too",
                p.elements[i].id(),
                then.floor()
            ),
            None => "more room between the walls: nothing one could move stands there".to_string(),
        };
        out.push(Diagnostic::warning(file, *line, *col, "W0629", msg).with_hint(hint));
    }
    out
}

fn reached(p: &Project, a: &Access, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let Some(rule) = asked(p) else {
        return Vec::new();
    };
    let meant = |x: &&Place| rule.types.is_empty() || rule.types.contains(&x.usage);
    let mut out = Vec::new();
    for (bar, mut all) in a.bars() {
        all.retain(meant);
        if all.is_empty() {
            continue;
        }
        let (why, hint) = told(p, a, bar);
        let at = match bar {
            Some(
                Bar::Door(i)
                | Bar::Lift(i)
                | Bar::Stair(i)
                | Bar::Ramp(i, _)
                | Bar::Step(_, Some(i)),
            ) => i,
            _ => all[0].room,
        };
        let Some((file, line, col)) = origins.get(at) else {
            continue;
        };
        let more = match all.len() {
            1 => String::new(),
            n => format!(" and {} more", n - 1),
        };
        let msg = format!("nobody gets on wheels into {}{more}: {why}", all[0].name);
        out.push(Diagnostic::warning(file, *line, *col, "W0628", msg).with_hint(hint));
    }
    out
}

#[cfg(test)]
mod tests;
