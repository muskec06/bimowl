// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What is built: every level to the outside of its walls, cellars, balconies and terraces too, courts
//! and light wells not, and whose it is. Homes and rooms take all of the walls to the open air and
//! half of those between two of them, so that the parts add up to the level (docs/RULES.md, Areas).

use bimowl_core::model::{ElementData, Mm, OpeningHost, Point2, Project, room_group};
use bimowl_geom::plot::levels;
use bimowl_geom::poly::inside;
use bimowl_geom::site::earth_on;
use bimowl_geom::{Geometry, Profile};
use bimowl_homes::{Home, Owned, Shared};

/// What a part of a level is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum What {
    Home,
    /// A room of no home.
    Room,
    Stairs,
    /// Where one comes up from below.
    Ramp,
    Lift,
    /// For pipes, ducts and cables.
    Shaft,
}

impl What {
    pub fn word(self) -> &'static str {
        match self {
            What::Home => "home",
            What::Room => "room",
            What::Stairs => "stairs",
            What::Ramp => "ramp",
            What::Lift => "lift",
            What::Shaft => "shaft",
        }
    }
}

/// A part of a level, in m2.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub what: What,
    pub name: String,
    /// `home`, `corridor`, `stairs` …
    pub usage: String,
    pub gross: f64,
    /// The home, by its place in the list that was given; of stairs, the one they are in.
    pub home: Option<usize>,
    /// A room of no home, by its place in `Project::elements`.
    pub room: Option<usize>,
    /// Its rooms or its shaft inside their walls.
    pub outlines: Vec<Vec<Point2>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    pub name: String,
    /// Under a floor or a roof, to the outside of the walls.
    pub roofed: f64,
    /// Balconies and terraces.
    pub open: f64,
    pub parts: Vec<Part>,
    /// The next floor lies no more than [`BURIED`] over the lowest ground beside this one.
    pub buried: bool,
}

/// So much of the floor over a cellar may show.
pub const BURIED: Mm = 300.0;

impl Level {
    pub fn built(&self) -> f64 {
        self.roofed + self.open
    }

    /// Under a roof, but no room or shaft names it.
    pub fn nameless(&self) -> f64 {
        let left = self.roofed - self.parts.iter().map(|x| x.gross).sum::<f64>();
        if left.abs() < 0.05 { 0.0 } else { left }
    }
}

/// Where the largest place under a roof is that no room and no shaft names: as far from all of them and from
/// the edge as it gets. `None`: there is none that is wider than a wall.
pub fn nameless_at(p: &Project, g: &Geometry, level: &Level) -> Option<Point2> {
    const STEP: Mm = 250.0;
    const WALL: Mm = 300.0;
    let floor = levels(p, g).into_iter().find(|l| l.level == level.name)?;
    let named: Vec<&[Point2]> = (level.parts.iter())
        .flat_map(|x| x.outlines.iter().map(Vec::as_slice))
        .collect();
    let rooms = p
        .numbered_on(&level.name)
        .filter_map(|(i, _)| outline(g, i));
    let all: Vec<Point2> = rooms.flatten().collect();
    let side = |f: fn(&Point2) -> Mm| {
        let v = all.iter().map(f);
        v.fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(x), b.max(x)))
    };
    let ((x0, x1), (y0, y1)) = (side(|q| q.x), side(|q| q.y));
    let n = |a: Mm, b: Mm| ((b - a) / STEP).max(0.0) as usize;
    let free = |q: Point2| floor.under_roof(q) && !named.iter().any(|r| inside(q, r));
    // rings of steps around a place as long as all of them are free
    let room = |q: Point2| {
        let ring = |k: i32| {
            let d = f64::from(k) * STEP / 2.0;
            let ways = [
                (1.0, 0.0),
                (-1.0, 0.0),
                (0.0, 1.0),
                (0.0, -1.0),
                (0.7, 0.7),
                (-0.7, 0.7),
                (0.7, -0.7),
                (-0.7, -0.7),
            ];
            ways.iter()
                .all(|(x, y)| free(Point2::new(q.x + x * d, q.y + y * d)))
        };
        (1..40).take_while(|k| ring(*k)).count()
    };
    let mut best: Option<(usize, Point2)> = None;
    for j in 0..=n(y0, y1) {
        for i in 0..=n(x0, x1) {
            let q = Point2::new(x0 + i as f64 * STEP, y0 + j as f64 * STEP);
            if free(q) {
                let r = room(q);
                if best.is_none_or(|b| r > b.0) {
                    best = Some((r, q));
                }
            }
        }
    }
    best.filter(|b| b.0 as f64 * STEP / 2.0 > WALL / 2.0)
        .map(|b| b.1)
}

/// m² of each use, the largest first, with how many parts it has. Homes count once however many levels they have.
pub fn uses(all: &[Level]) -> Vec<(&str, f64, usize)> {
    let mut out: Vec<(&str, f64, usize)> = Vec::new();
    let mut homes = Vec::new();
    for x in all.iter().flat_map(|l| &l.parts) {
        let new = match x.home.filter(|_| x.what == What::Home) {
            Some(h) if homes.contains(&h) => 0,
            Some(h) => {
                homes.push(h);
                1
            }
            None => 1,
        };
        match out.iter_mut().find(|u| u.0 == x.usage) {
            Some(u) => {
                u.1 += x.gross;
                u.2 += new;
            }
            None => out.push((&x.usage, x.gross, new)),
        }
    }
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    out
}

fn outline(g: &Geometry, i: usize) -> Option<Vec<Point2>> {
    match &g.items[i].solids.first()?.profile {
        Profile::Polygon { outer, .. } => Some(outer.clone()),
        Profile::Circle { .. } => None,
    }
}

fn centre(v: &[Point2]) -> Point2 {
    let n = v.len().max(1) as f64;
    let sum = v.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
    Point2::new(sum.0 / n, sum.1 / n)
}

/// Every level with something built on it, from below.
///
/// See [`nameless_at`] for where a level has a part without a name.
pub fn areas(p: &Project, g: &Geometry, homes: &[Home]) -> Vec<Level> {
    let mut shared = Shared::default();
    // the level that stairs and ramps lead to, their middle, and what they are
    let flights: Vec<(&str, Point2, What)> = (p.elements.iter())
        .filter_map(|e| {
            let (a, b, to, what) = match &e.data {
                ElementData::Stair(s) => (&s.start, &s.end, &s.to_level, What::Stairs),
                ElementData::Ramp(s) => (&s.start, &s.end, &s.to_level, What::Ramp),
                _ => return None,
            };
            let (a, b) = (p.grid.resolve(a)?, p.grid.resolve(b)?);
            let mid = Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            Some((to.as_str(), mid, what))
        })
        .collect();
    let all = levels(p, g).into_iter().map(|l| {
        let mut rooms: Vec<(Part, Vec<Point2>)> = Vec::new();
        let mut holes: Vec<Vec<Point2>> = Vec::new();
        for (i, e) in p.numbered_on(&l.level) {
            let Some(v) = outline(g, i) else { continue };
            // a table in the garden makes no floor
            if bimowl_geom::furniture::in_garden(p, &g.items, i).is_some() {
                continue;
            }
            match &e.data {
                ElementData::Opening(o) if matches!(o.host, OpeningHost::Slab { .. }) => {
                    holes.push(v);
                }
                ElementData::Space(s) if !s.massing && room_group(&s.usage) != Some("out") => {
                    let home = homes.iter().position(|h| h.rooms.contains(&i));
                    let part = match home {
                        Some(h) => (What::Home, homes[h].name.clone(), "home".to_string()),
                        None => (What::Room, e.name.clone(), s.usage.clone()),
                    };
                    rooms.push((
                        Part {
                            what: part.0,
                            name: part.1,
                            usage: part.2,
                            gross: 0.0,
                            home,
                            room: home.is_none().then_some(i),
                            outlines: Vec::new(),
                        },
                        v,
                    ));
                }
                _ => {}
            }
        }
        // the outline of a home that has its rooms
        let middles: Vec<Point2> = rooms.iter().map(|r| centre(&r.1)).collect();
        let mut k = 0;
        rooms.retain(|(x, v)| {
            k += 1;
            x.home.is_some()
                || room_group(&x.usage) != Some("home")
                || !(0..middles.len()).any(|i| i != k - 1 && inside(middles[i], v))
        });
        let mut parts: Vec<Part> = Vec::new();
        let mut owned: Vec<Owned> = Vec::new();
        for (x, v) in rooms {
            let same = x.home.and_then(|h| parts.iter().position(|y| y.home == Some(h)));
            let at = same.unwrap_or_else(|| {
                parts.push(x);
                parts.len() - 1
            });
            owned.push((at, v));
        }
        let rooms = owned.len();
        // a shaft in a room is that room's while the floor has no hole there
        let free = |owned: &[Owned], v: &[Point2]| {
            let q = centre(v);
            holes.iter().any(|h| inside(q, h)) || !owned[..rooms].iter().any(|r| inside(q, &r.1))
        };
        let mut shafts: Vec<Vec<Point2>> = Vec::new();
        for s in p.shafts.iter().filter(|s| s.levels.contains(&l.level)) {
            let v = s.outline(p);
            if v.len() < 3 || !l.under_roof(centre(&v)) || !free(&owned, &v) {
                continue;
            }
            let car = |e: &bimowl_core::model::Element| matches!(&e.data, ElementData::Lift(x) if x.shaft == s.name);
            let what = if flights.iter().any(|f| inside(f.1, &v)) {
                What::Stairs
            } else if p.elements.iter().any(car) {
                What::Lift
            } else {
                What::Shaft
            };
            owned.push((parts.len(), v.clone()));
            parts.push(Part {
                what,
                name: s.name.clone(),
                usage: what.word().to_string(),
                gross: 0.0,
                home: None,
                room: None,
                outlines: Vec::new(),
            });
            shafts.push(v);
        }
        // the hole that a stair or a ramp comes up through
        for h in &holes {
            let q = centre(h);
            let climbs = flights.iter().find(|f| f.0 == l.level && inside(f.1, h));
            let Some((_, _, what)) = climbs
                .filter(|_| l.under_roof(q) && !shafts.iter().any(|s| inside(q, s))) else {
                continue;
            };
            let mut around = owned[..rooms].iter().filter(|r| inside(q, &r.1));
            let inner = around.find_map(|r| parts[r.0].home);
            owned.push((parts.len(), h.clone()));
            parts.push(Part {
                what: *what,
                name: what.word().to_string(),
                usage: what.word().to_string(),
                gross: 0.0,
                home: inner,
                room: None,
                outlines: Vec::new(),
            });
        }
        // a part under the open sky, such as a shaft that ends in a roof
        if l.roofed == 0.0 {
            parts.clear();
        } else {
            for (k, v) in &owned {
                parts[*k].outlines.push(v.clone());
            }
            let sizes = shared.on(p, g, &l.level, owned);
            for (x, a) in parts.iter_mut().zip(sizes) {
                x.gross = a;
            }
        }
        let z = p.level(&l.level).map_or(Mm::MAX, |x| x.elevation);
        let next = (p.levels.iter().map(|x| x.elevation))
            .filter(|e| *e > z)
            .fold(Mm::MAX, Mm::min);
        Level {
            buried: next <= earth_on(p, g, &l.level).0 + BURIED,
            name: l.level,
            roofed: l.roofed,
            open: l.open,
            parts,
        }
    });
    all.collect()
}

pub mod ratio;
pub mod sums;
pub mod units;

#[cfg(test)]
mod tests;
