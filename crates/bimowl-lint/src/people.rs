// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Who has to get up: persons on each level, the traffic of the lifts on a busy morning, and what is left
//! to the stairs. Arithmetic for an early plan, no simulation and no verdict (docs/LANGUAGE.md, People).

use bimowl_core::model::{Element, ElementData, Kind, Lift, Mm, Project};
use bimowl_geom::poly::shared;
use bimowl_geom::{Geometry, Profile};

/// A car fills to this share of its persons.
pub const FULL: f64 = 0.8;
/// Seconds one person takes through the door, in or out.
pub const STEP: f64 = 1.2;
/// Seconds for doors to open and close at a stop.
pub const DOORS: f64 = 6.0;
/// m/s², speeding up and slowing down.
pub const PULL: f64 = 1.0;

/// Persons on a level by the `people` lines, and the uses of rooms no line counts.
#[derive(Debug, Clone, PartialEq)]
pub struct Crowd {
    pub level: String,
    pub persons: f64,
    pub uncounted: Vec<String>,
}

/// Cars that share a shaft or stand side by side: same type, same stops.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub name: String,
    /// The first of its cars.
    pub first: usize,
    pub cars: usize,
    pub lift_type: String,
    pub stops: usize,
    pub rise: Mm,
    /// Levels over the ground floor with people where it stops.
    pub up: Vec<String>,
    /// Seconds from one start at the ground floor to the next of the same car.
    pub trip: f64,
}

impl Group {
    /// Seconds between two cars.
    pub fn interval(&self) -> f64 {
        self.trip / self.cars as f64
    }

    /// Persons the group takes up in five minutes.
    pub fn carries(&self, p: &Project) -> f64 {
        let t = p.types.lift.get(&self.lift_type);
        let load = FULL * t.map_or(0.0, |t| f64::from(t.persons));
        match self.trip > 0.0 {
            true => 300.0 * load / self.interval(),
            false => 0.0,
        }
    }
}

/// A stair from the ground floor up: storeys, height and steps to its last level.
#[derive(Debug, Clone, PartialEq)]
pub struct Walk {
    pub name: String,
    pub storeys: usize,
    pub rise: Mm,
    pub steps: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Traffic {
    pub ground: String,
    pub crowds: Vec<Crowd>,
    pub groups: Vec<Group>,
    pub walks: Vec<Walk>,
    pub press: Option<Press>,
}

/// The floor with the most people for the width of the stairs one leaves it by.
#[derive(Debug, Clone, PartialEq)]
pub struct Press {
    pub level: String,
    pub persons: f64,
    /// All stairs down from it together.
    pub width: Mm,
}

impl Press {
    /// Persons a metre of stair.
    pub fn by_metre(&self) -> f64 {
        self.persons * 1000.0 / self.width
    }
}

impl Traffic {
    /// Persons over the ground floor.
    pub fn above(&self) -> f64 {
        let up = self.crowds.iter().skip_while(|c| c.level != self.ground);
        up.skip(1).map(|c| c.persons).sum()
    }

    /// The share of the people over the ground floor the lifts take up in five minutes, in percent, when the
    /// shafts that stop at a floor share its people as well as they can: the least there is for any
    /// floors, over the shafts that stop at one of them. Floors without a lift do not count.
    pub fn peak(&self, p: &Project) -> Option<f64> {
        let served = |k: u32| {
            // the people of the floors only the shafts of `k` stop at
            let mut n = 0.0;
            for c in &self.crowds {
                let stop = |(_, g): &(usize, &Group)| g.up.contains(&c.level);
                let mut who = self.groups.iter().enumerate().filter(stop).peekable();
                if who.peek().is_some() && who.all(|(i, _)| k & (1 << i) != 0) {
                    n += c.persons;
                }
            }
            n
        };
        let n = self.groups.len();
        let whole = (1u64 << n.min(32)) as u32;
        let some: Vec<u32> = match n {
            0 => return None,
            1..=12 => (1..whole).collect(),
            // too many ways to share: all of them together
            13..=31 => vec![whole - 1],
            _ => return None,
        };
        let share = some.into_iter().filter_map(|k| {
            let groups = self.groups.iter().enumerate();
            let up = groups.filter(|(i, _)| k & (1 << i) != 0);
            let up: f64 = up.map(|(_, g)| g.carries(p)).sum();
            let people = served(k);
            (people > 0.0).then_some(100.0 * up / people)
        });
        share.reduce(f64::min)
    }
}

/// Persons of a room by the `people` lines.
pub(crate) fn persons(p: &Project, g: &Geometry, i: usize, usage: &str) -> Option<f64> {
    let area = match g.items[i].solids.first().map(|s| &s.profile) {
        Some(Profile::Polygon { outer, .. }) => shared(outer, outer) / 1e6,
        _ => 0.0,
    };
    p.persons(usage, area)
}

fn steps(p: &Project, e: &Element) -> Option<(String, Mm, usize)> {
    let ElementData::Stair(s) = &e.data else {
        return None;
    };
    let c = p.climb(&e.level, s)?;
    Some((s.to_level.clone(), c.riser * c.risers as Mm, c.risers))
}

pub fn traffic(p: &Project, g: &Geometry) -> Traffic {
    let ground = p.ground().map_or(String::new(), |l| l.name.clone());
    let mut crowds = Vec::new();
    for l in &p.levels {
        let (mut n, mut uncounted) = (0.0, Vec::new());
        for (i, e) in p.elements.iter().enumerate() {
            let ElementData::Space(s) = &e.data else {
                continue;
            };
            if e.level != l.name {
                continue;
            }
            match persons(p, g, i, &s.usage) {
                Some(v) => n += v,
                None if !uncounted.contains(&s.usage) => uncounted.push(s.usage.clone()),
                None => {}
            }
        }
        let level = l.name.clone();
        crowds.push(Crowd {
            level,
            persons: n,
            uncounted,
        });
    }
    let at = |l: &str| p.level(l).map_or(0.0, |l| l.elevation);
    let mut groups: Vec<Group> = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Lift(x) = &e.data else {
            continue;
        };
        if let Some(group) = groups.iter_mut().find(|o| o.name == x.shaft) {
            group.cars += 1;
            continue;
        }
        groups.push(group(p, &crowds, (i, x), &e.name, at(&ground)));
    }
    let mut walks: Vec<Walk> = Vec::new();
    for l in p.levels.iter().skip_while(|l| l.name != ground) {
        for e in p.elements_on(&l.name) {
            let Some((to, rise, n)) = steps(p, e) else {
                continue;
            };
            let main = p.levels.iter().filter(|x| x.part.is_none());
            let storeys = main.filter(|x| x.elevation > l.elevation);
            let storeys = storeys.filter(|x| x.elevation <= at(&to)).count();
            match walks.iter_mut().find(|w| w.name == e.name) {
                Some(w) => {
                    w.storeys += storeys;
                    w.rise += rise;
                    w.steps += n;
                }
                None if l.name == ground => walks.push(Walk {
                    name: e.name.clone(),
                    storeys,
                    rise,
                    steps: n,
                }),
                None => {}
            }
        }
    }
    let up = crowds.iter().skip_while(|c| c.level != ground).skip(1);
    let press = up.filter(|c| c.persons > 0.0).filter_map(|c| {
        let down = p.elements.iter().filter_map(|e| match &e.data {
            ElementData::Stair(s) if s.to_level == c.level => Some(s.width),
            _ => None,
        });
        let width: Mm = down.sum();
        (width > 0.0).then(|| Press {
            level: c.level.clone(),
            persons: c.persons,
            width,
        })
    });
    let press = press.reduce(|a, b| if b.by_metre() > a.by_metre() { b } else { a });
    Traffic {
        ground,
        crowds,
        groups,
        walks,
        press,
    }
}

/// One round of a car on a morning when all come in on the ground floor: so many stops as are likely when
/// each passenger goes to any floor over it alike.
fn group(p: &Project, crowds: &[Crowd], of: (usize, &Lift), name: &str, ground: Mm) -> Group {
    let (i, x) = of;
    let at = |l: &str| p.level(l).map_or(0.0, |l| l.elevation);
    let stops = p.stops(name, x);
    let rise = match (stops.first(), stops.last()) {
        (Some(a), Some(b)) => at(b) - at(a),
        _ => 0.0,
    };
    // without `people` lines every floor with a door counts
    let counted = !p.people.is_empty();
    let lives = |l: &str| {
        let here = crowds.iter().find(|c| c.level == l);
        !counted || here.is_some_and(|c| c.persons > 0.0)
    };
    let floors: Vec<&str> = (stops.iter().copied())
        .filter(|l| at(l) > ground && lives(l))
        .collect();
    let up: Vec<Mm> = floors.iter().map(|l| at(l) - ground).collect();
    let t = p.types.lift.get(&x.lift_type);
    let (speed, load) = t.map_or((1.0, 0.0), |t| (t.speed, FULL * f64::from(t.persons)));
    let n = up.len() as f64;
    let mut trip = 0.0;
    if n > 0.0 {
        // to the power of a number of passengers: whole ones, the rest between two
        let pow = |b: f64| {
            let (k, part) = (load.floor() as i32, load.fract());
            let v = (0..k).fold(1.0, |v, _| v * b);
            v * (1.0 - part + part * b)
        };
        let likely = n * (1.0 - pow(1.0 - 1.0 / n));
        // how high on average: the i-th floor is the highest one called
        let top: f64 = (up.iter().enumerate())
            .map(|(i, h)| h * (pow((i + 1) as f64 / n) - pow(i as f64 / n)))
            .sum();
        trip = 2.0 * top / 1000.0 / speed
            + (likely + 1.0) * (DOORS + speed / PULL)
            + 2.0 * load * STEP;
    }
    Group {
        name: x.shaft.clone(),
        first: i,
        cars: 1,
        lift_type: x.lift_type.clone(),
        stops: stops.len(),
        rise,
        up: floors.into_iter().map(String::from).collect(),
        trip,
    }
}

/// Lifts of the building and what `rule lift interval|peak` asks of them.
pub(crate) fn rules(p: &Project, g: &Geometry, found: &mut crate::limits::Found) {
    let asks = |m: &str| {
        p.rules
            .iter()
            .any(|r| r.kind == Kind::Lift && r.measure == m)
    };
    if !asks("interval") && !asks("peak") {
        return;
    }
    let t = traffic(p, g);
    for group in t.groups.iter().filter(|g| g.trip > 0.0) {
        let of = (Kind::Lift, "interval", group.lift_type.as_str());
        let who = format!("shaft {}", group.name);
        found.look(p, group.first, of, ("interval", group.interval()), &who);
    }
    if let (Some(peak), Some(first)) = (t.peak(p), t.groups.first()) {
        let who = "the building";
        let of = (Kind::Lift, "peak", "");
        found.look(p, first.first, of, ("carried in five minutes", peak), who);
    }
}
