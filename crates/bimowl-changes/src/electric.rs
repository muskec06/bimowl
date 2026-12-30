// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What works on a building ask of the electrician: lights, switches, sockets and machines that were not there
//! before, by circuit, with the cable they take. Like pipes they are told by where they are.

use crate::works::{Line, pieces};
use bimowl_core::model::{Kind, Mm, Point2, Project};
use bimowl_geom::{Geometry, Profile};
use bimowl_power::{Found, Sort, circuits, ways};

/// A point that is moved less than this stands.
const NEAR: Mm = 30.0;

/// A circuit with something new on it.
#[derive(Debug, Clone, PartialEq)]
pub struct Fed {
    /// `villa`, as [`bimowl_power::Board::name`].
    pub board: String,
    pub circuit: String,
    pub sort: Sort,
    /// Lights, sockets or a machine, and the switches of the lights.
    pub count: u32,
    pub switches: u32,
    /// The rooms of what is new, by name, and the level of the first.
    pub rooms: Vec<String>,
    pub level: String,
    /// New cable; 0 where no board is written.
    pub cable: Mm,
    /// Nothing on it was there before.
    pub whole: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Electric {
    pub new: Vec<Fed>,
    /// What goes, by sort: `socket`, 3.
    pub gone: Vec<(&'static str, u32)>,
}

/// Something that is fed: its sort or type, how many, and its place over ground.
#[derive(PartialEq)]
struct Thing {
    what: String,
    count: u32,
    at: [Mm; 3],
}

impl Thing {
    fn is(&self, o: &Thing) -> bool {
        let near = self.at.iter().zip(&o.at).all(|(a, b)| (a - b).abs() < NEAR);
        near && self.what == o.what && self.count == o.count
    }
}

const SORTS: [&str; 4] = ["light", "switch", "socket", "power"];

struct Side {
    f: Found,
    /// Parallel to the points of `f`; none for water and data.
    points: Vec<Option<Thing>>,
    /// Machines of which no point is known, with their elements.
    machines: Vec<(usize, Thing)>,
    boards: Vec<Thing>,
}

/// An element by the middle of its first body.
fn body(p: &Project, g: &Geometry, i: usize) -> Option<Thing> {
    let s = g.items[i].solids.first()?;
    let mid = match &s.profile {
        Profile::Circle { center, .. } => *center,
        Profile::Polygon { outer, .. } => {
            let n = outer.len() as f64;
            let sum = outer.iter().fold((0.0, 0.0), |a, q| (a.0 + q.x, a.1 + q.y));
            Point2::new(sum.0 / n, sum.1 / n)
        }
    };
    Some(Thing {
        what: p.elements[i].type_name().unwrap_or("").to_string(),
        count: 1,
        at: [mid.x, mid.y, s.z0],
    })
}

fn ground(p: &Project, level: &str) -> Mm {
    p.level(level).map_or(0.0, |l| l.elevation)
}

fn side(p: &Project, g: &Geometry) -> Side {
    let f = circuits(p, g);
    let points = f.points.iter().map(|x| {
        let z = ground(p, &p.elements[x.room].level) + x.z;
        SORTS.contains(&x.sort).then(|| Thing {
            // another type of lamp in the same place is another lamp
            what: match &x.lamp {
                Some(l) => format!("{} {l}", x.sort),
                None => x.sort.to_string(),
            },
            count: x.count,
            at: [x.at.x, x.at.y, z],
        })
    });
    let points = points.collect();
    let all = f.boards.iter().flat_map(|b| &b.circuits);
    let machines = all
        .filter(|c| c.points.is_empty())
        .filter_map(|c| c.of.and_then(|i| Some((i, body(p, g, i)?))));
    let machines = machines.collect();
    let boards = f.boards.iter().filter_map(|b| body(p, g, b.at?)).collect();
    Side {
        f,
        points,
        machines,
        boards,
    }
}

/// The cables of a sort on their floors.
fn lines(p: &Project, g: &Geometry, f: &Found, sort: Sort) -> Vec<Line> {
    let all = ways(p, g, f);
    let own = f.boards.iter().zip(&all).flat_map(|(b, w)| {
        let own = b.circuits.iter().zip(w);
        own.filter(|(c, _)| c.sort == sort).map(|x| x.1)
    });
    let on = own.flat_map(|w| &w.on);
    on.flat_map(|o| {
        let z = ground(p, &o.level);
        let flat = o.branches.iter().flatten();
        flat.map(move |(a, b)| [[a.x, a.y, z], [b.x, b.y, z]])
    })
    .collect()
}

/// What is new and what goes between two states.
pub fn between(before: (&Project, &Geometry), after: (&Project, &Geometry)) -> Electric {
    let (old, now) = (side(before.0, before.1), side(after.0, after.1));
    let stands = |x: &Thing| {
        let points = old.points.iter().flatten();
        let mut all = points.chain(old.machines.iter().map(|m| &m.1));
        all.any(|o| o.is(x))
    };
    let mut gone: Vec<(&'static str, u32)> = Vec::new();
    for (x, sort) in old.points.iter().zip(&old.f.points) {
        let Some(x) = x else { continue };
        if now.points.iter().flatten().any(|n| n.is(x)) {
            continue;
        }
        match gone.iter_mut().find(|g| g.0 == sort.sort) {
            Some(g) => g.1 += x.count,
            None => gone.push((sort.sort, x.count)),
        }
    }
    gone.sort_by_key(|g| SORTS.iter().position(|s| *s == g.0));
    let (p, g) = after;
    let laid = ways(p, g, &now.f);
    // the cables before, once something asks for them
    let mut was: [Option<Vec<Line>>; 3] = [None, None, None];
    let mut new = Vec::new();
    for (b, laid) in now.f.boards.iter().zip(&laid) {
        let board = b.at.and_then(|i| body(p, g, i));
        let kept = board.is_some_and(|x| old.boards.iter().any(|o| o.is(&x)));
        for (k, c) in b.circuits.iter().enumerate() {
            let fresh = |i: &usize| now.points[*i].as_ref().is_some_and(|x| !stands(x));
            let points: Vec<usize> = c.points.iter().copied().filter(fresh).collect();
            let switches = (0..now.f.points.len()).filter(|i| {
                let x = &now.f.points[*i];
                c.sort == Sort::Lights && x.sort == "switch" && c.rooms.contains(&x.room)
            });
            let switches: Vec<usize> = switches.filter(fresh).collect();
            let machine = c.of.filter(|_| c.points.is_empty()).filter(|i| {
                let own = now.machines.iter().find(|m| m.0 == *i);
                own.is_some_and(|m| !stands(&m.1))
            });
            let some = !points.is_empty() || !switches.is_empty() || machine.is_some();
            let way = laid.get(k);
            // a board that is new takes all its cables with it
            if !some && (kept || way.is_none()) {
                continue;
            }
            let whole = points.len() == c.points.len() && (machine.is_some() || !points.is_empty());
            let cable = way.map_or(0.0, |w| {
                if !kept {
                    return w.length;
                }
                let of = was[c.sort as usize]
                    .get_or_insert_with(|| lines(before.0, before.1, &old.f, c.sort));
                let of: Vec<&Line> = of.iter().collect();
                let (mut all, mut fresh) = (0.0, 0.0);
                for o in &w.on {
                    let z = ground(p, &o.level);
                    for (a, b) in o.branches.iter().flatten() {
                        let long =
                            |l: &Line| (0..2).map(|i| (l[1][i] - l[0][i]).abs()).sum::<f64>();
                        let line = [[a.x, a.y, z], [b.x, b.y, z]];
                        all += long(&line);
                        let parts = pieces(&line, &of);
                        fresh += parts
                            .iter()
                            .filter(|x| !x.1)
                            .map(|x| long(&x.0))
                            .sum::<f64>();
                    }
                }
                let down = |i: Option<usize>| match i {
                    Some(i) => points.contains(&i) || switches.contains(&i),
                    None => machine.is_some(),
                };
                let drops: Mm = w.drops.iter().map(|d| d.1).sum();
                let own = w.drops.iter().filter(|d| down(d.0)).map(|d| d.1);
                // up from the board, and from level to level
                let rise = if whole { w.length - all - drops } else { 0.0 };
                fresh + own.sum::<f64>() + rise
            });
            let from = points
                .iter()
                .chain(&switches)
                .map(|i| now.f.points[*i].room);
            let mut of: Vec<usize> = from.collect();
            if of.is_empty() {
                of.clone_from(&c.rooms);
            }
            let mut rooms: Vec<String> = Vec::new();
            for r in &of {
                let name = &p.elements[*r].name;
                if !rooms.contains(name) {
                    rooms.push(name.clone());
                }
            }
            let sum = |all: &[usize]| all.iter().map(|i| now.f.points[*i].count).sum::<u32>();
            new.push(Fed {
                board: b.name().to_string(),
                circuit: c.name.clone(),
                sort: c.sort,
                count: sum(&points) + u32::from(machine.is_some()),
                switches: sum(&switches),
                rooms,
                level: of
                    .first()
                    .map_or(String::new(), |r| p.elements[*r].level.clone()),
                cable,
                whole,
            });
        }
    }
    Electric { new, gone }
}

impl Electric {
    /// New cable for the takeoff, a row for each circuit.
    pub(crate) fn rows(&self) -> impl Iterator<Item = bimowl_qto::Row> + '_ {
        let some = self.new.iter().filter(|f| f.cable > 0.0);
        some.map(|f| bimowl_qto::Row {
            id: bimowl_core::model::ElementId::new(
                &f.level,
                Kind::Cable,
                &format!("{}.{}", f.board, f.circuit),
            ),
            kind: Kind::Cable,
            type_name: f.sort.word().to_string(),
            level: f.level.clone(),
            material: "copper".to_string(),
            q: vec![(bimowl_qto::Measure::Length, f.cable * 1e-3)],
            within: None,
            down: false,
        })
    }
}
