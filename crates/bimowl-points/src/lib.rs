// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-points: what the plumber and the electrician bring to a room, and where. The pieces ask for it
//! by themselves (a basin for cold and hot water, a drain and a light), a room for a light, a switch and a
//! socket beside its door; `points` lines of the model add, move and take away. Usual places, no design
//! of circuits or pipes (D-009, D-202).
//!
//! - W0575 a point of a `points` line without a place: no wall there, or a door or window in it
//! - W0576 a socket or switch of a `points` line within reach of a bath or shower, a fixed connection over one

pub mod bright;
mod own;
mod rows;
pub use rows::way;

use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{
    COVE, ElementData, Kind, LIGHT, Lamp, Look, Mm, Point2, PointItem, Points, Project,
};
use bimowl_geom::furniture::{Frame, clear, frames, outline, wall};
use bimowl_geom::layers::Slabs;
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Item, Profile};

/// From this distance on a bath or shower does no harm (zone 2 of IEC 60364-7-701 ends there), and over
/// this height.
const REACH: Mm = 600.0;
const OVER: Mm = 2250.0;
/// Half of what a point takes of a wall.
const HALF: Mm = 40.0;
/// A piece stands at a wall if its back is this near.
const NEAR: Mm = 250.0;
/// Beside a door: from its opening to the middle of the switch.
const JAMB: Mm = 150.0;
/// Rooms outside, which get nothing by themselves.
const OPEN: [&str; 5] = ["balcony", "terrace", "garden", "loggia", "roof-terrace"];

/// Usual height of a point nobody gave one.
fn usual(sort: &str) -> Mm {
    match sort {
        "water" | "hot" => 550.0,
        "waste" => 500.0,
        "switch" => 1100.0,
        "light" => 1900.0,
        _ => 300.0,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    /// `<level>/point/<room>.<piece>.<sort>`
    pub id: String,
    /// The element of its room and of the piece it is for.
    pub room: usize,
    pub of: Option<usize>,
    /// One of [`bimowl_core::model::POINTS`].
    pub sort: &'static str,
    /// Side by side in one place.
    pub count: u32,
    /// On the face of its wall, if it has one.
    pub at: Point2,
    /// Over the floor of the room.
    pub z: Mm,
    /// Into the room from its wall; `None` in the floor and at the ceiling.
    pub out: Option<Point2>,
    /// The type of lamp a line gives it.
    pub lamp: Option<String>,
}

/// All points of the model, room by room, and what is wrong with the lines.
pub struct Found {
    pub points: Vec<Point>,
    faults: Vec<(usize, usize, &'static str, String, String)>,
}

/// Nothing is fixed to a glass wall, nor does a pipe or cable run in it.
fn of_glass(p: &Project, e: &bimowl_core::model::Element) -> bool {
    let ElementData::Wall(w) = &e.data else {
        return false;
    };
    let t = p.types.wall.get(&w.wall_type);
    t.is_some_and(|t| t.curtain.is_some() || t.material == "glass")
}

/// A place asked for: where, how high, the way into the room.
type Place = (Point2, Mm, Option<Point2>);

fn go(p: Point2, d: Point2, l: Mm) -> Point2 {
    Point2::new(p.x + d.x * l, p.y + d.y * l)
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

/// The nearest point of an outline, how far it is and which side it is on.
fn nearest(ring: &[Point2], q: Point2) -> Option<(Point2, Mm, usize)> {
    let each = (0..ring.len()).map(|i| {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let v = sub(b, a);
        let l = dot(v, v).max(1e-9);
        let on = go(a, v, (dot(sub(q, a), v) / l).clamp(0.0, 1.0));
        let d = sub(q, on);
        (on, d.x.hypotenuse(d.y), i)
    });
    each.min_by(|a, b| a.1.total_cmp(&b.1))
}

/// A piece of the room and the floor under it.
struct Stands<'a> {
    at: usize,
    name: &'a str,
    shape: &'static str,
    height: Mm,
    f: Frame,
    outline: Vec<Point2>,
}

struct Around<'a> {
    p: &'a Project,
    room: usize,
    ring: Vec<Point2>,
    floor: Mm,
    height: Mm,
    /// Where rows of lamps hang: the outline, inside a border what hangs higher.
    field: Vec<Point2>,
    /// Holes in the slab above, where no ceiling is.
    open: Vec<Vec<Point2>>,
    /// Beams under its ceiling, for rows of lamps.
    beams: Vec<Vec<Point2>>,
    /// Metres of light in a border.
    line: f64,
    walls: Vec<&'a Item>,
    pieces: Vec<Stands<'a>>,
    points: Vec<Point>,
}

/// The points of all rooms.
pub fn points(p: &Project, g: &Geometry) -> Found {
    let frames: Vec<(usize, Frame)> = frames(p, &g.items)
        .into_iter()
        .filter_map(|(i, f)| Some((i, f.ok()?)))
        .collect();
    let slabs = Slabs::new(p, &g.items);
    let mut out = Found {
        points: Vec::new(),
        faults: Vec::new(),
    };
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let lines = p.points.iter().enumerate();
        let mut lines = lines.filter(|(_, x)| x.rooms.contains(&i)).peekable();
        if s.massing || (OPEN.contains(&s.usage.as_str()) && lines.peek().is_none()) {
            continue;
        }
        let ring = clear(p, &g.items, &g.items[i]);
        let Some(floor) = g.items[i].solids.first().map(|s| s.z0) else {
            continue;
        };
        if ring.len() < 3 {
            continue;
        }
        let drop = p.worn(e).map_or(0.0, |f| f.drop);
        let on = || p.numbered_on(&e.level);
        let pieces = p.pieces_in(i).filter_map(|k| {
            let ElementData::Piece(x) = &p.elements[k].data else {
                return None;
            };
            let t = p.types.piece(&x.piece_type)?;
            let at = frames.binary_search_by_key(&k, |f| f.0).ok()?;
            let f = frames[at].1;
            Some(Stands {
                at: k,
                name: &p.elements[k].name[e.name.len() + 1..],
                shape: t.shape,
                height: t.height,
                f,
                outline: outline(t.shape, &f, 0.0),
            })
        });
        let mut a = Around {
            p,
            room: i,
            floor,
            height: (slabs.headroom(&e.level, &g.items[i]) - drop).max(0.0),
            walls: on()
                .filter(|(_, x)| x.kind() == Kind::Wall && !of_glass(p, x))
                .filter_map(|(k, _)| g.items.get(k))
                .collect(),
            pieces: pieces.collect(),
            field: Vec::new(),
            open: Vec::new(),
            beams: Vec::new(),
            line: 0.0,
            ring,
            points: Vec::new(),
        };
        a.field(g);
        a.open(g);
        let has = |l: &Points| l.items.iter().any(|x| matches!(x, PointItem::Rows { .. }));
        if lines.clone().any(|(_, l)| has(l)) {
            a.beams(g);
        }
        if !OPEN.contains(&s.usage.as_str()) {
            a.own_pieces();
            a.own_room(g, lines.clone().map(|x| x.1));
        }
        // rows go round the other lamps, whatever comes first in the line
        let all = lines.flat_map(|(k, l)| l.items.iter().enumerate().map(move |(j, x)| (k, j, x)));
        let all: Vec<_> = all.collect();
        let rows = |x: &&(usize, usize, &PointItem)| matches!(x.2, PointItem::Rows { .. });
        let last = all.iter().filter(rows);
        for (k, j, x) in all.iter().filter(|x| !rows(x)).chain(last) {
            if let Err((code, msg, hint)) = a.apply(x) {
                out.faults.push((*k, *j, code, msg, hint));
            }
        }
        out.points.append(&mut a.points);
    }
    number(&mut out.points);
    out
}

/// Two of one name are told apart by a number: `….socket`, `….socket.2`.
fn number(all: &mut [Point]) {
    let mut seen: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    for x in all {
        let n = seen.entry(x.id.clone()).or_default();
        *n += 1;
        if *n > 1 {
            x.id = format!("{}.{n}", x.id);
        }
    }
}

/// What is wrong with the `points` lines; once for each word of a line.
pub fn warnings(p: &Project, g: &Geometry) -> Vec<Diagnostic> {
    if p.points.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<Diagnostic> = Vec::new();
    let mut said: Vec<(usize, usize, &str)> = Vec::new();
    for (line, item, code, msg, hint) in points(p, g).faults {
        if said.contains(&(line, item, code)) {
            continue;
        }
        said.push((line, item, code));
        let (file, l, c) = &p.points[line].at;
        out.push(Diagnostic::warning(file, *l, *c, code, msg).with_hint(hint));
    }
    out
}

impl Around<'_> {
    fn push(&mut self, name: &str, sort: &'static str, of: Option<usize>, count: u32, at: Place) {
        let room = &self.p.elements[self.room];
        self.points.push(Point {
            id: format!("{}/point/{}.{name}", room.level, room.name),
            room: self.room,
            of,
            sort,
            count,
            at: at.0,
            z: at.1,
            out: at.2,
            lamp: None,
        });
    }

    /// The same for what a line names a lamp for.
    fn push_as(&mut self, name: &str, sort: &'static str, count: u32, at: Place, x: &PointItem) {
        self.push(name, sort, None, count, at);
        if let Some(q) = self.points.last_mut() {
            q.lamp = x.lamp().map(str::to_string);
        }
    }

    /// Whether a wall is there and neither a door nor a window in it.
    fn solid(&self, (at, z, out): Place) -> bool {
        let Some(n) = out else { return true };
        let along = Point2::new(-n.y, n.x);
        let z = self.floor + z;
        let hit = |s: &Profile, q: Point2| match s {
            Profile::Polygon { outer, .. } => inside(q, outer),
            Profile::Circle { center, radius } => {
                let d = sub(q, *center);
                d.x.hypotenuse(d.y) < *radius
            }
        };
        // a wall that leans is further back up there
        let deep = [30.0, 120.0, 250.0, 450.0, 700.0];
        [-HALF, HALF].iter().all(|x| {
            deep.iter().any(|d| {
                let q = go(go(at, along, *x), n, -*d);
                self.walls.iter().any(|w| {
                    let body = w.solids.iter().any(|s| {
                        s.z0 - 1.0 < z - HALF && s.z1 + 1.0 > z + HALF && hit(&s.profile, q)
                    });
                    let hole = w
                        .voids
                        .iter()
                        .any(|s| s.z0 < z + HALF && s.z1 > z - HALF && hit(&s.profile, q));
                    body && !hole
                })
            })
        })
    }

    /// The bath or shower it is within `reach` of.
    fn wet(&self, (at, z, _): Place, reach: Mm) -> Option<&Stands<'_>> {
        let mut wet = self.pieces.iter();
        wet.find(|x| {
            let far = nearest(&x.outline, at).map_or(Mm::MAX, |n| n.1);
            let near = inside(at, &x.outline) || far < reach - 0.5;
            ["bath", "shower"].contains(&x.shape) && near && z < OVER
        })
    }

    /// Whether something stands before that place of a wall.
    fn hidden(&self, (at, z, out): Place) -> bool {
        let Some(n) = out else { return false };
        let before = go(at, n, 60.0);
        let mut all = self.pieces.iter();
        all.any(|x| {
            let flat = ["rug", "pendant", "curtain", "art", "mirror"].contains(&x.shape);
            !flat && z < x.height && inside(before, &x.outline)
        })
    }

    fn apply(&mut self, x: &PointItem) -> Result<(), (&'static str, String, String)> {
        let room = &self.p.elements[self.room].name;
        let pieces = |a: &Self, word: &str| -> Vec<usize> { a.p.pieces_called(a.room, word) };
        match x {
            PointItem::No { sort, of } => {
                let of = of.as_ref().map(|w| pieces(self, w));
                let before = self.points.len();
                self.points.retain(|q| {
                    let mine = match (&of, q.of) {
                        (None, None) => true,
                        (Some(all), Some(k)) => all.contains(&k),
                        _ => false,
                    };
                    !(mine && q.sort == *sort)
                });
                // only those of pieces are there, and they stay: the line does nothing
                let left = self.points.iter().find(|q| q.sort == *sort);
                let piece = left.and_then(|q| q.of).filter(|_| of.is_none());
                if let Some(k) = piece.filter(|_| self.points.len() == before) {
                    let name = self
                        .pieces
                        .iter()
                        .find(|s| s.at == k)
                        .map_or("", |s| s.name);
                    let msg = format!(
                        "`no {sort}` takes nothing from {room}: the {sort} there is that of {name}"
                    );
                    return Err(("W0575", msg, format!("no {sort} of {name}")));
                }
            }
            PointItem::Change {
                sort,
                of,
                height,
                lamp,
            } => {
                let all = pieces(self, of);
                let mine =
                    |q: &&mut Point| q.sort == *sort && q.of.is_some_and(|k| all.contains(&k));
                let mut n = 0;
                for q in self.points.iter_mut().filter(mine) {
                    q.z = height.unwrap_or(q.z);
                    q.lamp = lamp.clone().or(q.lamp.take());
                    n += 1;
                }
                if n == 0 && !all.is_empty() {
                    let msg = format!("{of} in {room} has no {sort} to change");
                    let word = lamp.as_deref().unwrap_or(sort);
                    let z = height.unwrap_or(usual(sort));
                    let hint = format!("add one where it is: {word} on north height {z}");
                    return Err(("W0575", msg, hint));
                }
            }
            PointItem::Rows { many, name, .. } => {
                return self.rows(*many, name.as_deref().unwrap_or("light"), x);
            }
            PointItem::Ceiling {
                sort, over, name, ..
            } => {
                let name = name.as_deref().unwrap_or(sort);
                match over {
                    None => {
                        let at = self.middle();
                        self.push_as(name, sort, 1, (at, self.height, None), x);
                    }
                    Some(w) => {
                        for k in pieces(self, w) {
                            // a basin has a light at its wall: that is the lamp over it
                            let own = |q: &&mut Point| {
                                q.sort == "light" && q.of == Some(k) && q.out.is_some()
                            };
                            let light = *sort == "light";
                            if let Some(q) = self.points.iter_mut().find(own).filter(|_| light) {
                                q.lamp = x.lamp().map(str::to_string).or(q.lamp.take());
                                continue;
                            }
                            let f = self.pieces.iter().find(|s| s.at == k).map(|s| s.f);
                            if let Some(f) = f {
                                let at = f.at(0.0, f.depth / 2.0);
                                self.push_as(name, sort, 1, (at, self.height, None), x);
                            }
                        }
                    }
                }
            }
            PointItem::On {
                sort,
                count,
                side,
                from,
                height,
                name,
                ..
            } => {
                let z = height.unwrap_or(usual(sort));
                let at = self.on(*side, *from, z);
                let at = at.map_err(|m| {
                    (
                        "W0575",
                        m,
                        "a wall of the room, and a place on it".to_string(),
                    )
                })?;
                if !self.solid(at) {
                    let msg = format!(
                        "no wall for the {sort} on {} of {room} at {z:.0}: a door, a window or nothing is there",
                        side.name()
                    );
                    let hint = "further along the wall (`from <side> <mm>`), or another `height`";
                    return Err(("W0575", msg, hint.to_string()));
                }
                let name = name.as_deref().unwrap_or(sort);
                self.push_as(name, sort, *count, at, x);
                // what is fixed may be near the water, but not over it
                let reach = match *sort {
                    "socket" | "switch" => REACH,
                    "power" => 1.0,
                    _ => 0.0,
                };
                if reach > 0.0
                    && let Some(w) = self.wet(at, reach)
                {
                    let near = match *sort {
                        "power" => "over".to_string(),
                        _ => format!("within {REACH:.0} mm of"),
                    };
                    let msg = format!(
                        "the {sort} on {} of {room} is {near} the {}",
                        side.name(),
                        w.name
                    );
                    let hint = "further off, or on another wall; what holds where you build may ask for more";
                    return Err(("W0576", msg, hint.to_string()));
                }
            }
        }
        Ok(())
    }

    fn on(&self, side: Look, from: Option<(Look, Mm)>, z: Mm) -> Result<Place, String> {
        let room = &self.p.elements[self.room].name;
        let Some((mid, u, l)) = wall(&self.ring, side) else {
            return Err(format!("{room} has no wall to the {}", side.name()));
        };
        let at = match from {
            None => mid,
            Some((end, d)) => {
                let way = dot(u, end.dir());
                if way.abs() < 0.5 {
                    let (side, end) = (side.name(), end.name());
                    return Err(format!("the {side} wall of {room} has no {end} end"));
                }
                if d > l {
                    let side = side.name();
                    return Err(format!(
                        "the {side} wall of {room} is {l:.0} long, not {d:.0}"
                    ));
                }
                go(mid, u, way.signum() * (l / 2.0 - d))
            }
        };
        Ok((at, z, Some(Point2::new(-u.y, u.x))))
    }

    /// The middle of the room, or a place in it near that.
    fn middle(&self) -> Point2 {
        self.middle_of(&self.ring)
    }

    /// The same of a part of it.
    fn middle_of(&self, r: &[Point2]) -> Point2 {
        let (mut a, mut x, mut y) = (0.0, 0.0, 0.0);
        for i in 0..r.len() {
            let (p, q) = (sub(r[i], r[0]), sub(r[(i + 1) % r.len()], r[0]));
            let c = p.x * q.y - q.x * p.y;
            (a, x, y) = (a + c, x + (p.x + q.x) * c, y + (p.y + q.y) * c);
        }
        let mid = Point2::new(r[0].x + x / (3.0 * a), r[0].y + y / (3.0 * a));
        if inside(mid, r) {
            return mid;
        }
        // an L: the middle of the widest stretch across
        let mut best = (0.0, r[0]);
        for i in 0..r.len() {
            let y = f64::midpoint(r[i].y, r[(i + 1) % r.len()].y);
            let mut cuts: Vec<Mm> = (0..r.len())
                .filter_map(|j| {
                    let (a, b) = (r[j], r[(j + 1) % r.len()]);
                    let t = (y - a.y) / (b.y - a.y);
                    ((a.y > y) != (b.y > y)).then_some(a.x + (b.x - a.x) * t)
                })
                .collect();
            cuts.sort_by(f64::total_cmp);
            for c in cuts.as_chunks::<2>().0 {
                if c[1] - c[0] > best.0 + 1.0 {
                    best = (c[1] - c[0], Point2::new(f64::midpoint(c[0], c[1]), y));
                }
            }
        }
        best.1
    }
}

/// The type of lamp of a light and what it gives, where the model says so: its own, or that of all lights;
/// in a lit border that of each metre.
pub fn lamp<'a>(p: &'a Project, x: &Point) -> Option<(&'a str, Lamp)> {
    if x.sort != "light" {
        return None;
    }
    let word = match &x.lamp {
        Some(w) => w.as_str(),
        None if x.id.ends_with(".cove") => COVE,
        None => LIGHT,
    };
    let (word, l) = p.types.lamps.get_key_value(word)?;
    Some((word, *l))
}

/// A sort, how many there are, and how many in rooms of each use.
pub type Sum = (&'static str, u32, Vec<(String, u32)>);

/// The points of all rooms, counted.
pub fn sums(p: &Project, all: &[Point]) -> Vec<Sum> {
    let sorts = bimowl_core::model::POINTS.into_iter();
    let each = sorts.filter_map(|sort| {
        let mut rooms: Vec<(String, u32)> = Vec::new();
        for x in all.iter().filter(|x| x.sort == sort) {
            let room = &p.elements[x.room];
            let use_ = match &room.data {
                ElementData::Space(s) => s.usage.clone(),
                _ => continue,
            };
            match rooms.iter_mut().find(|r| r.0 == use_) {
                Some(r) => r.1 += x.count,
                None => rooms.push((use_, x.count)),
            }
        }
        let sum = rooms.iter().map(|r| r.1).sum();
        (sum > 0).then_some((sort, sum, rooms))
    });
    each.collect()
}

/// Whether the lines ask for a sort in this room, in place of the room's own.
fn asked<'a>(mut lines: impl Iterator<Item = &'a Points>, sort: &str) -> bool {
    lines.any(|l| {
        l.items.iter().any(|x| match x {
            PointItem::On { sort: s, .. } | PointItem::Ceiling { sort: s, .. } => *s == sort,
            PointItem::Rows { .. } => sort == "light",
            _ => false,
        })
    })
}

#[cfg(test)]
mod tests;
