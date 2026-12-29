// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-power: circuits from the board of a home to the sockets, lights and fixed connections its
//! rooms have (bimowl-points). Found, never written: lights and sockets apart, what heats or washes on
//! its own, kitchens and wet rooms by themselves, the other rooms in the order one walks through them.
//! How many points one circuit takes is a usual number and no design (D-009).

mod ways;

use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Mm, Point2, Project};
use bimowl_geom::Geometry;
use bimowl_homes::{home_of, homes};
use bimowl_points::Point;

pub use ways::{On, UNDER, Way, ways};

/// Points on one circuit of one phase, as the Turkish rules for electricity in buildings have them
/// (article 52 d xiii, docs/RULES.md). `rule circuit` says otherwise.
pub const LIGHTS: usize = 9;
pub const SOCKETS: usize = 7;

/// Rooms whose sockets hang on circuits of their own.
const WET: [&str; 6] = ["bath", "toilet", "wc", "shower", "laundry", "ensuite"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sort {
    Lights,
    Sockets,
    /// One machine or hob.
    Own,
}

impl Sort {
    pub fn word(self) -> &'static str {
        match self {
            Sort::Lights => "lights",
            Sort::Sockets => "sockets",
            Sort::Own => "machines",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Circuit {
    /// `L1`, `S2`, `M1`: lights, sockets, machines.
    pub name: String,
    pub sort: Sort,
    /// In the order one walks through them.
    pub rooms: Vec<usize>,
    /// Places in the points of the model; none for a boiler, which has no point.
    pub points: Vec<usize>,
    /// The piece a circuit is for alone.
    pub of: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    /// `L01/flat-1`; rooms that are no home have one for each level: `L01`.
    pub id: String,
    /// The piece of the shape `fuseboard` in one of its rooms.
    pub at: Option<usize>,
    pub circuits: Vec<Circuit>,
    /// A home, and how large it is (m²) if a rule asks for it.
    pub home: bool,
    pub area: f64,
}

impl Board {
    /// `villa` of `L00..L01/villa`
    pub fn name(&self) -> &str {
        self.id.rsplit('/').next().unwrap_or(&self.id)
    }

    /// How many circuits there are of lights (`lights`), or of lights and sockets (`count`).
    pub fn count(&self, of: &str) -> usize {
        let own = |c: &&Circuit| match of {
            "lights" => c.sort == Sort::Lights,
            _ => c.sort != Sort::Own,
        };
        self.circuits.iter().filter(own).count()
    }
}

pub struct Found {
    pub points: Vec<Point>,
    pub boards: Vec<Board>,
}

fn shape(p: &Project, i: usize) -> Option<&str> {
    let t = p.types.piece(p.elements[i].type_name()?)?;
    Some(t.shape)
}

fn usage(p: &Project, room: usize) -> &str {
    match &p.elements[room].data {
        ElementData::Space(s) => &s.usage,
        _ => "",
    }
}

/// Rooms and points of one circuit.
type Group = (Vec<usize>, Vec<usize>);

/// The middle of the box round a room or piece.
fn middle(g: &Geometry, i: usize) -> Option<Point2> {
    let s = g.items[i].solids.first()?;
    let bimowl_geom::Profile::Polygon { outer, .. } = &s.profile else {
        return None;
    };
    let of = |f: fn(&Point2) -> Mm| {
        let all = || outer.iter().map(f);
        f64::midpoint(all().fold(Mm::MAX, Mm::min), all().fold(Mm::MIN, Mm::max))
    };
    Some(Point2::new(of(|q| q.x), of(|q| q.y)))
}

/// Rooms one after the other: the next is the nearest one, a level at a time.
fn walk(p: &Project, g: &Geometry, rooms: &[usize], from: Option<usize>) -> Vec<usize> {
    let level = |i: usize| {
        let on = p.elements[i].level.as_str();
        p.levels.iter().position(|l| l.name == on).unwrap_or(0)
    };
    let mut left: Vec<usize> = rooms.to_vec();
    left.sort_by_key(|i| (level(*i), *i));
    // the room of the board, then what is near it
    let of = from.and_then(|i| match &p.elements[i].data {
        ElementData::Piece(x) => Some((&x.room, &p.elements[i].level)),
        _ => None,
    });
    let first = left.iter().position(|r| {
        let e = &p.elements[*r];
        of == Some((&e.name, &e.level))
    });
    let mut out: Vec<usize> = first.map(|k| left.remove(k)).into_iter().collect();
    let start = from.or(left.first().copied());
    let mut at = start.and_then(|i| middle(g, i));
    while let Some(first) = left.first() {
        let on = level(*first);
        let far = |i: usize| -> Mm {
            let (Some(a), Some(b)) = (at, middle(g, i)) else {
                return 0.0;
            };
            (a.x - b.x).hypotenuse(a.y - b.y)
        };
        let here = left.iter().enumerate().filter(|(_, i)| level(**i) == on);
        let next = here.min_by(|a, b| far(*a.1).total_cmp(&far(*b.1)));
        let Some(k) = next.map(|x| x.0) else { break };
        let i = left.remove(k);
        at = middle(g, i).or(at);
        out.push(i);
    }
    out
}

/// Fills circuits room by room, each on one level; only a room with more than one takes is divided. Of
/// rooms on one circuit the one that allows least counts.
fn fill(
    p: &Project,
    rooms: &[usize],
    of: &dyn Fn(usize) -> Vec<usize>,
    most: &dyn Fn(usize) -> usize,
) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for room in rooms {
        for part in of(*room).chunks(most(*room)) {
            let level = |i: usize| &p.elements[i].level;
            let fits = |c: &&mut Group| {
                let most = c.0.iter().chain([room]).map(|r| most(*r)).min();
                Some(c.1.len() + part.len()) <= most && level(c.0[0]) == level(*room)
            };
            match out.last_mut().filter(fits) {
                Some(c) => {
                    c.0.push(*room);
                    c.1.extend(part);
                }
                None => out.push((vec![*room], part.to_vec())),
            }
        }
    }
    out
}

/// Divides the fullest circuit in two, between rooms if it has more than one; `false` if each has only
/// one point.
fn divide(all: &mut Vec<Group>, points: &[Point]) -> bool {
    let len = |k: usize| all[k].1.len();
    // of two as full the first
    let fullest = (0..all.len()).rev().max_by_key(|k| len(*k));
    let Some(k) = fullest.filter(|k| len(*k) > 1) else {
        return false;
    };
    let on = all[k].1.clone();
    let room = |i: usize| points[on[i]].room;
    let off = |i: &usize| (2 * *i).abs_diff(on.len());
    let between = (1..on.len()).filter(|i| room(*i - 1) != room(*i));
    let at = between.min_by_key(off).unwrap_or(on.len() / 2);
    let of = |v: &[usize]| -> Group {
        let mut rooms: Vec<usize> = v.iter().map(|i| points[*i].room).collect();
        rooms.dedup();
        (rooms, v.to_vec())
    };
    all[k] = of(&on[..at]);
    all.insert(k + 1, of(&on[at..]));
    true
}

/// The circuits of every home, and of the other rooms of each level.
pub fn circuits(p: &Project, g: &Geometry) -> Found {
    let points = bimowl_points::points(p, g).points;
    let all = homes(p, g);
    let mut groups: Vec<(String, Vec<usize>)> = all.iter().map(|h| (h.id(), Vec::new())).collect();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let of = home_of(&e.name, &s.usage).unwrap_or(bimowl_homes::HOUSE);
        let own = |h: &bimowl_homes::Home| h.name == of && h.levels.contains(&e.level);
        match all.iter().position(own) {
            Some(k) => groups[k].1.push(i),
            None => match groups.iter_mut().find(|x| x.0 == e.level) {
                Some(x) => x.1.push(i),
                None => groups.push((e.level.clone(), vec![i])),
            },
        }
    }
    // areas only if one is asked for: they take a while
    let sizes = match p.services.circuits.iter().any(|r| r.1 > 0.0) {
        true => bimowl_homes::measure(p, g, &all),
        false => Vec::new(),
    };
    let boards = groups.into_iter().enumerate();
    let boards = boards.filter_map(|(k, (id, rooms))| {
        let (home, area) = (k < all.len(), sizes.get(k).map_or(0.0, |s| s.net));
        let pieces = |i: usize| {
            let e = &p.elements[i];
            let ElementData::Piece(x) = &e.data else {
                return false;
            };
            let mut all = rooms.iter().map(|k| &p.elements[*k]);
            all.any(|r| r.level == e.level && r.name == x.room)
        };
        let of = |word: &str| -> Vec<usize> {
            let all = (0..p.elements.len()).filter(|i| shape(p, *i) == Some(word));
            all.filter(|i| pieces(*i)).collect()
        };
        let at = of("fuseboard").first().copied();
        let own = |i: &usize| {
            let x = &points[*i];
            let washer = || x.of.and_then(|k| shape(p, k)) == Some("washer");
            x.sort == "power" || x.sort == "socket" && washer()
        };
        let of_room = |sort: &'static str| {
            let (points, own) = (&points, &own);
            move |room: usize| -> Vec<usize> {
                let all = (0..points.len()).filter(|i| points[*i].room == room);
                all.filter(|i| points[*i].sort == sort && !own(i)).collect()
            }
        };
        let way = walk(p, g, &rooms, at);
        let lights = |r: usize| p.services.lights(usage(p, r)).unwrap_or(LIGHTS);
        let sockets = |r: usize| p.services.sockets(usage(p, r)).unwrap_or(SOCKETS);
        let mut circuits: Vec<Circuit> = Vec::new();
        let mut add = |sort: Sort, letter: char, v: Vec<(Group, Option<usize>)>| {
            for ((rooms, points), of) in v {
                let n = circuits.iter().filter(|c| c.sort == sort).count() + 1;
                circuits.push(Circuit {
                    name: format!("{letter}{n}"),
                    sort,
                    rooms,
                    points,
                    of,
                });
            }
        };
        let plain = |v: Vec<Group>| v.into_iter().map(|x| (x, None)).collect();
        let mut light = fill(p, &way, &of_room("light"), &lights);
        let mut socket = Vec::new();
        // kitchens, wet rooms, the rest
        let class = |r: usize| match usage(p, r) {
            u if u.contains("kitchen") => 1,
            u if WET.contains(&u) => 2,
            _ => 0,
        };
        for k in 0..3 {
            let these: Vec<usize> = way.iter().copied().filter(|r| class(*r) == k).collect();
            socket.extend(fill(p, &these, &of_room("socket"), &sockets));
        }
        // a home has as many as the rules ask for, if it has points enough
        let least = |of: &str| match home {
            true => p.services.circuits(of, area).unwrap_or(0),
            false => 0,
        };
        while !light.is_empty() && light.len() < least("lights") && divide(&mut light, &points) {}
        while light.len() + socket.len() < least("count") {
            let most = |v: &[Group]| v.iter().map(|x| x.1.len()).max().unwrap_or(0);
            let of = match most(&light) > most(&socket) {
                true => &mut light,
                false => &mut socket,
            };
            if !divide(of, &points) {
                break;
            }
        }
        add(Sort::Lights, 'L', plain(light));
        add(Sort::Sockets, 'S', plain(socket));
        let mut single = Vec::new();
        for r in &way {
            let on = (0..points.len()).filter(|i| points[*i].room == *r && own(i));
            single.extend(on.map(|i| ((vec![*r], vec![i]), points[i].of)));
        }
        for b in of("boiler") {
            let ElementData::Piece(x) = &p.elements[b].data else {
                continue;
            };
            let room = way.iter().copied().find(|r| {
                let e = &p.elements[*r];
                e.name == x.room && e.level == p.elements[b].level
            });
            single.push(((room.into_iter().collect(), Vec::new()), Some(b)));
        }
        add(Sort::Own, 'M', single);
        (!circuits.is_empty()).then_some(Board {
            id,
            at,
            circuits,
            home,
            area,
        })
    });
    let boards = boards.collect();
    Found { points, boards }
}

/// W0596: homes with fewer circuits than `rule circuit … min` asks for, one line for each rule. W0597:
/// a board from which a circuit goes farther than `rule circuit cable max` lets it, one line for each.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if p.services.circuits.is_empty() && p.services.cable.is_none() {
        return out;
    }
    let f = circuits(p, g);
    for (of, what) in [("lights", "of lights"), ("count", "of lights and sockets")] {
        let mut few: Vec<(&Board, usize)> = Vec::new();
        for b in f.boards.iter().filter(|b| b.home) {
            let least = p.services.circuits(of, b.area).unwrap_or(0);
            if b.count(of) < least {
                few.push((b, least));
            }
        }
        let Some((b, least)) = few.first() else {
            continue;
        };
        let room = b.circuits.iter().flat_map(|c| &c.rooms).next();
        let Some((file, line, col)) = room.and_then(|r| origins.get(*r)) else {
            continue;
        };
        let more = match few.len() {
            1 => String::new(),
            n => format!(" (and {} more homes)", n - 1),
        };
        let msg = format!(
            "{} has points for {} circuits {what} (min {least}){more}",
            b.id,
            b.count(of)
        );
        let by = p.by(&format!("circuits {of}"), "");
        let hint = format!("`points <room>: socket on north, light` adds some{by}");
        out.push(Diagnostic::warning(file, *line, *col, "W0596", msg).with_hint(&hint));
    }
    if let Some(max) = p.services.cable {
        let all = ways(p, g, &f);
        for (b, ways) in f.boards.iter().zip(&all) {
            let of = b.circuits.iter().zip(ways).filter(|x| x.1.far > max);
            let mut long: Vec<_> = of.collect();
            long.sort_by(|a, b| b.1.far.total_cmp(&a.1.far));
            let at = b.at.and_then(|i| origins.get(i));
            let (Some((c, w)), Some((file, line, col))) = (long.first(), at) else {
                continue;
            };
            let more = match long.len() {
                1 => String::new(),
                n => format!(" (and {} more circuits)", n - 1),
            };
            let room = c.rooms.first().map_or("", |r| p.elements[*r].name.as_str());
            let msg = format!(
                "{} {} to {room} is {:.1} m of cable long from its board (max {:.1}){more}",
                b.name(),
                c.name,
                w.far / 1000.0,
                max / 1000.0
            );
            let hint = "hang the board nearer to it: `bimowl circuits` lists all of them, `draw --power` shows where";
            out.push(Diagnostic::warning(file, *line, *col, "W0597", msg).with_hint(hint));
        }
    }
    out
}

#[cfg(test)]
mod tests;
