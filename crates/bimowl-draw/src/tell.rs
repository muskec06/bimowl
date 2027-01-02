// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A sheet in words, for who cannot look at it: at most [`MOST`] lines. A room by its walls with what
//! is at each from left to right (as [`crate::room`] draws it); a level by its rooms with what is on
//! each side of them. In English, with the names of the model.

use crate::labels::inside;
use crate::lists::{self, Room};
use crate::{centroid, circle_points, deg, len, room, sales, sub};
use bimowl_core::model::{Descent, ElementData, Kind, Look, Mm, Point2, Project};
use bimowl_geom::furniture::clear;
use bimowl_geom::{Geometry, Profile, outward};
use std::collections::{BTreeMap, BTreeSet};

/// Lines of an answer.
pub const MOST: usize = 15;
/// Words in a list before the rest is counted.
const LISTED: usize = 9;
/// How far apart the places are that ask what is beyond the wall, and how thick it may be.
const STEP: Mm = 250.0;
const REACH: Mm = 700.0;

/// The way of a direction: `north` is up on the sheet.
const WAYS: [&str; 8] = [
    "north",
    "north-east",
    "east",
    "south-east",
    "south",
    "south-west",
    "west",
    "north-west",
];

fn way(v: Point2) -> usize {
    ((90.0 - deg(v)).rem_euclid(360.0) / 45.0).round() as usize % 8
}

/// `a, b, c and 4 more`.
pub fn some(all: &[String]) -> String {
    match all.len() > LISTED + 1 {
        true => format!(
            "{} and {} more",
            all[..LISTED].join(", "),
            all.len() - LISTED
        ),
        false => all.join(", "),
    }
}

/// The same words once, with their number: `2 window 1200`.
fn counted(all: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for w in all {
        match out.iter_mut().find(|x| x.0 == w) {
            Some(x) => x.1 += 1,
            None => out.push((w, 1)),
        }
    }
    let word = |(w, n): (String, usize)| if n > 1 { format!("{n} x {w}") } else { w };
    out.into_iter().map(word).collect()
}

fn extent(ring: &[Point2]) -> [Mm; 4] {
    let start = [Mm::MAX, Mm::MAX, Mm::MIN, Mm::MIN];
    ring.iter().fold(start, |a, q| {
        [a[0].min(q.x), a[1].min(q.y), a[2].max(q.x), a[3].max(q.y)]
    })
}

fn ring_of(q: &Profile) -> Vec<Point2> {
    match q {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, radius } => circle_points(*center, *radius),
    }
}

/// `kitchen`, `store (storage)`, `office A-1.B-2`: what one can ask for, and what it is.
fn called(p: &Project, i: usize) -> String {
    let e = &p.elements[i];
    let ElementData::Space(s) = &e.data else {
        return e.name.clone();
    };
    if room::by_axes(p, &e.name) {
        return format!("{} {}", s.usage, e.name);
    }
    match e.name.contains(s.usage.as_str()) {
        true => e.name.clone(),
        false => format!("{} ({})", e.name, s.usage),
    }
}

/// `door D90 900x2100`.
fn thing(p: &Project, i: Option<usize>, x: (Mm, Mm), z: (Mm, Mm)) -> String {
    let Some(e) = i.map(|i| &p.elements[i]) else {
        return format!("hole {:.0}x{:.0}", x.1 - x.0, z.1 - z.0);
    };
    match &e.data {
        ElementData::Piece(t) => t.piece_type.clone(),
        _ => {
            let of = e.type_name().map_or(String::new(), |t| format!(" {t}"));
            format!("{}{of}", e.kind())
        }
    }
}

/// Rooms beside one, by the way to them and their number: how often met, how often with no wall between.
type Met = BTreeMap<(usize, usize), (usize, usize)>;

/// The rooms of a level and whatever tells one from another.
struct Floor<'a> {
    p: &'a Project,
    g: &'a Geometry,
    /// Its number, its outline and that between its walls.
    rooms: Vec<(usize, Vec<Point2>, Vec<Point2>)>,
    /// Walls: number and outlines.
    walls: Vec<(usize, Vec<Vec<Point2>>)>,
    /// Shafts: number and outline.
    shafts: Vec<(usize, Vec<Point2>)>,
}

/// What a door leads to.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Beyond {
    Room(usize),
    Shaft(usize),
    Outside,
    /// No room is there, but it is not outside either.
    Nothing,
}

impl<'a> Floor<'a> {
    fn of(p: &'a Project, g: &'a Geometry, level: &'a str) -> Floor<'a> {
        let on = || p.numbered_on(level);
        let room = |i: usize| {
            let ring = ring_of(&g.items[i].solids.first()?.profile);
            let within = clear(p, &g.items, &g.items[i]);
            let within = if within.len() < 3 {
                ring.clone()
            } else {
                within
            };
            Some((i, ring, within))
        };
        let rooms = on().filter(|(i, e)| {
            let garden = || bimowl_geom::furniture::in_garden(p, &g.items, *i).is_some();
            matches!(&e.data, ElementData::Space(s) if !s.massing) && !garden()
        });
        let walls = on().filter(|(_, e)| e.kind() == Kind::Wall);
        let walls = walls.map(|(i, _)| {
            let it = &g.items[i];
            let rings = match &it.pitched {
                Some(r) => vec![ring_of(&r.plan)],
                None => it.solids.iter().map(|s| ring_of(&s.profile)).collect(),
            };
            (i, rings)
        });
        let shafts = p.shafts.iter().enumerate();
        let shafts = shafts.filter(|(_, s)| s.levels.iter().any(|l| l == level));
        let shafts = shafts.map(|(i, s)| (i, s.outline(p))).collect();
        Floor {
            rooms: rooms.filter_map(|(i, _)| room(i)).collect(),
            walls: walls.collect(),
            p,
            g,
            shafts,
        }
    }

    /// The smallest room a point is in.
    fn at(&self, q: Point2) -> Option<usize> {
        let here = self.rooms.iter().filter(|r| inside(&r.1, q));
        let least = here.min_by(|a, b| {
            let of = |r: &[Point2]| crate::area(r).abs();
            of(&a.1).total_cmp(&of(&b.1))
        });
        least.map(|r| r.0)
    }

    /// The rooms drawn in a larger one, such as those of a flat.
    fn holds(&self, k: usize) -> Vec<String> {
        let (own, ring, _) = &self.rooms[k];
        let size = |r: &[Point2]| crate::area(r).abs();
        let less = |r: &&(usize, Vec<Point2>, Vec<Point2>)| {
            r.0 != *own && size(&r.1) < 0.9 * size(ring) && inside(ring, centroid(&r.1))
        };
        let all = self.rooms.iter().filter(less);
        all.map(|r| called(self.p, r.0)).collect()
    }

    /// What is on the two sides of a door, a window or an opening: the way from the first to the second.
    fn joins(&self, i: usize, out: &[Option<bool>]) -> Option<([Beyond; 2], Point2, Mm)> {
        let e = &self.p.elements[i];
        let (_, [a, b], mut wide) = sales::sides(self.g, i)?;
        if let ElementData::Door(d) = &e.data {
            // round a curve the chord is shorter
            wide = (self.p.types.door.get(&d.door_type)).map_or(wide, |t| t.width);
        }
        let host = match &e.data {
            ElementData::Door(d) => &d.wall,
            ElementData::Window(w) if w.lies.is_none() => &w.wall,
            ElementData::Opening(o) => match &o.host {
                bimowl_core::model::OpeningHost::Wall { wall, .. } => wall,
                _ => return None,
            },
            _ => return None,
        };
        let wall = self
            .walls
            .iter()
            .find(|w| self.p.elements[w.0].name == *host)?;
        let none = match out.get(wall.0) {
            Some(Some(_)) => Beyond::Outside,
            _ => Beyond::Nothing,
        };
        let of = |q| {
            let shaft = self.shafts.iter().find(|s| inside(&s.1, q));
            let none = shaft.map_or(none, |s| Beyond::Shaft(s.0));
            self.at(q).map_or(none, Beyond::Room)
        };
        Some(([of(a), of(b)], sub(b, a), wide))
    }

    /// What lies beyond the walls of a room: the rooms, and the ways where one looks out through a wall of glass.
    fn beside(&self, k: usize) -> (Met, BTreeSet<usize>) {
        let (own, _, ring) = &self.rooms[k];
        let turn = if crate::area(ring) < 0.0 { -1.0 } else { 1.0 };
        let mut met: Met = BTreeMap::new();
        let mut glass = BTreeSet::new();
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let l = len(sub(b, a));
            let n = ((l / STEP) as usize).max(1);
            let u = Point2::new((b.x - a.x) / l.max(1.0), (b.y - a.y) / l.max(1.0));
            let out = Point2::new(u.y * turn, -u.x * turn);
            for j in 0..n {
                let t = l * (j as f64 + 0.5) / n as f64;
                let mut wall = None;
                let far = (1..=(REACH / 50.0) as usize).find_map(|s| {
                    let d = s as f64 * 50.0 - 20.0;
                    let q = Point2::new(a.x + u.x * t + out.x * d, a.y + u.y * t + out.y * d);
                    let hit = self.walls.iter().find(|w| w.1.iter().any(|r| inside(r, q)));
                    wall = wall.or(hit.map(|w| w.0));
                    // in the wall it is nobody's room yet
                    self.at(q).filter(|r| hit.is_none() && r != own)
                });
                match (far, wall) {
                    (Some(r), _) => {
                        let x = met.entry((way(out), r)).or_default();
                        x.0 += 1;
                        x.1 += usize::from(wall.is_none());
                    }
                    (None, Some(w)) => {
                        let mut parts = self.g.items[w].parts.iter();
                        if parts.any(|x| x.glass) {
                            glass.insert(way(out));
                        }
                    }
                    _ => {}
                }
            }
        }
        met.retain(|_, n| n.0 > 1);
        (met, glass)
    }

    /// What is on each side of a room, clockwise from the north.
    fn sides(&self, k: usize, joined: &[(usize, [Beyond; 2], Point2, Mm)]) -> String {
        let own = Beyond::Room(self.rooms[k].0);
        let (met, glass) = self.beside(k);
        // by way: rooms with how one gets there, then windows
        let mut rooms: BTreeMap<(usize, Beyond), Vec<String>> = BTreeMap::new();
        for ((w, r), (_, open)) in &met {
            let to = rooms.entry((*w, Beyond::Room(*r))).or_default();
            if *open > 1 {
                to.push("open".into());
            }
        }
        let mut lights: BTreeMap<usize, Vec<String>> = BTreeMap::new();
        for (i, both, v, wide) in joined {
            let (other, v) = match both {
                [a, b] if *a == own && *b != own => (*b, *v),
                [a, b] if *b == own && *a != own => (*a, Point2::new(-v.x, -v.y)),
                _ => continue,
            };
            let kind = self.p.elements[*i].kind();
            let word = format!("{kind} {wide:.0}");
            match (kind, other) {
                (Kind::Window, Beyond::Outside | Beyond::Nothing) => {
                    lights.entry(way(v)).or_default().push(word);
                }
                _ => rooms.entry((way(v), other)).or_default().push(word),
            }
        }
        let each = (0..8).filter_map(|w| {
            let mut all: Vec<String> = Vec::new();
            for ((_, to), how) in rooms.iter().filter(|x| x.0.0 == w) {
                let name = match to {
                    Beyond::Room(r) => called(self.p, *r),
                    Beyond::Shaft(s) => format!("shaft {}", self.p.shafts[*s].name),
                    Beyond::Outside => "outside".into(),
                    Beyond::Nothing => "no named room".into(),
                };
                let how = counted(how.iter().cloned()).join(", ");
                all.push(match how.is_empty() {
                    true => name,
                    false => format!("{name} ({how})"),
                });
            }
            all.extend(counted(lights.get(&w).cloned().unwrap_or_default()));
            if glass.contains(&w) {
                all.push("glass wall".into());
            }
            (!all.is_empty()).then(|| format!("{}: {}", WAYS[w], some(&all)))
        });
        each.collect::<Vec<_>>().join("; ")
    }
}

/// Where something is on a level: `north-west`, `middle`.
fn part(q: Point2, [x0, y0, x1, y1]: [Mm; 4]) -> &'static str {
    let third = |v: Mm, a: Mm, b: Mm| match (v - a) / (b - a).max(1.0) {
        t if t < 0.36 => -1.0,
        t if t > 0.64 => 1.0,
        _ => 0.0,
    };
    let v = Point2::new(third(q.x, x0, x1), third(q.y, y0, y1));
    match v.x == 0.0 && v.y == 0.0 {
        true => "middle",
        false => WAYS[way(v)],
    }
}

/// The plot in words: how far the building is from its edges, streets, what is paved and which doors open
/// on it; empty without `site ground`.
pub fn site(p: &Project, g: &Geometry) -> Vec<String> {
    let Some((a, b)) = p.plot() else {
        return Vec::new();
    };
    let m = |v: Mm| format!("{:.1}", v / 1000.0);
    let mut head = format!(
        "{} on its plot of {} x {} m",
        p.name,
        m(b.x - a.x),
        m(b.y - a.y)
    );
    if let Some(x) = bimowl_geom::plot::built(p, g) {
        let free = Look::ALL.iter();
        let free = free.map(|l| format!("{} {}", l.name(), m(x.free[*l as usize])));
        head += &format!("; free: {} m", free.collect::<Vec<_>>().join(", "));
    }
    let mut out = vec![head];
    let streets = p.site.streets.iter();
    out.extend(streets.map(|s| format!("{}: street, {} m wide", s.side.name(), m(s.width))));
    // bays that lie on the plot, where a corner lies beyond the building
    for (i, e) in p.elements.iter().enumerate() {
        let bays = &g.items[i].solids;
        let (Kind::Parking, Some(one)) = (e.kind(), bays.first()) else {
            continue;
        };
        let q = centroid(&ring_of(&one.profile));
        let built = g
            .items
            .iter()
            .filter(|it| it.kind == Kind::Slab && it.id.level() == e.level);
        let mut rings = built.flat_map(|it| &it.solids).map(|s| ring_of(&s.profile));
        if !rings.any(|r| bimowl_geom::poly::inside(q, &r)) {
            out.push(format!(
                "{} parking bays on the plot: {}",
                bays.len(),
                e.id()
            ));
        }
    }
    // doors to the outside: their middle, the level and what they are called
    let outer = outward(p, g);
    let mut doors: Vec<(Point2, Mm, String)> = Vec::new();
    for l in &p.levels {
        let f = Floor::of(p, g, &l.name);
        for (i, e) in p
            .numbered_on(&l.name)
            .filter(|(_, e)| e.kind() == Kind::Door && !p.hatch(e))
        {
            let Some(([x, y], ..)) = f.joins(i, &outer) else {
                continue;
            };
            let out = |b: Beyond| matches!(b, Beyond::Outside);
            if let Some(it) = g.items[i].solids.first().filter(|_| out(x) != out(y)) {
                let name = format!("door {} of {}", e.name, l.name);
                doors.push((centroid(&ring_of(&it.profile)), l.elevation, name));
            }
        }
    }
    for x in &p.site.patches {
        let Some((c, d)) = p.patch(x) else { continue };
        let what = if x.rim.is_some() { "pool" } else { "paving" };
        let mut s = format!(
            "{}: {what} {} x {} m",
            x.side.name(),
            m(d.x - c.x),
            m(d.y - c.y)
        );
        let top = p.patch_top(x).unwrap_or(0.0);
        if x.rim.is_none() {
            s += &format!(" at {top:+.0}");
            let by = 600.0;
            let near = |q: Point2, z: Mm| {
                let across = q.x > c.x - by && q.x < d.x + by && q.y > c.y - by && q.y < d.y + by;
                across && (z - top).abs() < 1000.0
            };
            let on = doors.iter().filter(|o| near(o.0, o.1));
            let on: Vec<String> = on.map(|o| o.2.clone()).collect();
            if !on.is_empty() {
                s += &format!(", before {}", some(&on));
            }
        }
        let edge = [
            (Look::North, b.y - d.y),
            (Look::South, c.y - a.y),
            (Look::East, b.x - d.x),
            (Look::West, c.x - a.x),
        ];
        for (side, gap) in edge {
            let street = p.site.streets.iter().any(|s| s.side == side);
            if street && (x.side == side || gap < 50.0) {
                s += &match gap < 50.0 {
                    true => ", reaches the street".to_string(),
                    false => format!(", ends {} m before the street", m(gap)),
                };
            }
        }
        for w in &x.ways {
            s += &format!(", {} {}", w.word(), w.side.name());
            if let Ok(path) = p.path(x, w).map_err(drop)
                && w.kind != Descent::Steps
            {
                s += &format!(" {} m long at {:.1} %", m(path.reach()), path.slope());
            }
        }
        out.push(s);
    }
    for x in bimowl_geom::borders::parts(p) {
        let s = p
            .site
            .edgings
            .iter()
            .filter(|e| e.kind.name() == x.sort.name());
        let number = x
            .name
            .split('.')
            .nth(1)
            .and_then(|n| n.parse::<usize>().ok());
        let Some(e) = number.and_then(|n| s.clone().nth(n - 1)) else {
            continue;
        };
        let by = if e.by_house { " by the house" } else { "" };
        let what = e.kind.name();
        let t = format!("{}: {what}{by}, {:.1} m long", e.side.name(), x.length);
        out.push(format!("{t}, {} m high", m(e.height)));
    }
    let count = bimowl_core::resolve::count;
    if !p.site.neighbours.is_empty() {
        out.push(count(p.site.neighbours.len(), "neighbour"));
    }
    let trees = bimowl_geom::site::trees(p);
    if !trees.is_empty() {
        let sides = Look::ALL.iter().filter_map(|l| {
            let n = trees.iter().filter(|t| t.side == *l).count();
            (n > 0).then(|| format!("{n} {}", l.name()))
        });
        let sides = sides.collect::<Vec<_>>().join(", ");
        out.push(format!("{}: {sides}", count(trees.len(), "tree")));
    }
    if out.len() > MOST {
        let more = out.len() - MOST + 1;
        out.truncate(MOST - 1);
        out.push(format!("and {more} more"));
    }
    out
}

/// The set in words: the plot, each plan that is not like the one below, the rooms of `sheets rooms`,
/// and what else is drawn.
pub fn all(p: &Project, g: &Geometry) -> Vec<String> {
    let mut out = site(p, g);
    let mut last: (String, Vec<String>) = Default::default();
    for l in &p.levels {
        let new = plan(p, g, &l.name);
        // the first line has the height
        if new.len() > 1 && last.1.get(1..) == new.get(1..) {
            out.push(format!("{} as {}", l.name, last.0));
            continue;
        }
        out.extend(new.iter().cloned());
        last = (l.name.clone(), new);
    }
    for w in &p.sheets {
        out.extend(room(p, g, w));
    }
    let sections = p.sections.iter().map(|s| format!("section {}", s.name));
    let more =
        sections.chain(["the elevations", "lists of doors, windows and rooms"].map(String::from));
    out.push(format!(
        "also drawn: {}",
        more.collect::<Vec<_>>().join(", ")
    ));
    if p.sheets.is_empty() {
        out.push("no room has sheets of its walls (`sheets rooms kitchen, bath`)".into());
    }
    out
}

/// The balconies of a level with their size and place, and the railings that stand elsewhere.
fn rails(p: &Project, g: &Geometry, level: &str, all: [Mm; 4]) -> Vec<String> {
    let mut over: Vec<[Mm; 4]> = Vec::new();
    let mut out = Vec::new();
    for (i, e) in p.numbered_on(level) {
        let Some(ring) = g.items[i].solids.first().map(|s| ring_of(&s.profile)) else {
            continue;
        };
        if matches!(&e.data, ElementData::Slab(s) if s.balcony) {
            let x = extent(&ring);
            let at = part(centroid(&ring), all);
            out.push(format!(
                "balcony {:.0} x {:.0} ({at})",
                x[2] - x[0],
                x[3] - x[1]
            ));
            over.push([x[0] - 100.0, x[1] - 100.0, x[2] + 100.0, x[3] + 100.0]);
        }
    }
    for (i, e) in p.numbered_on(level) {
        let ElementData::Railing(r) = &e.data else {
            continue;
        };
        let rings = g.items[i].solids.iter().map(|s| ring_of(&s.profile));
        let points: Vec<Point2> = match &g.items[i].pitched {
            Some(x) => ring_of(&x.plan),
            None => rings.flatten().collect(),
        };
        let within =
            |q: &Point2, x: &[Mm; 4]| x[0] <= q.x && q.x <= x[2] && x[1] <= q.y && q.y <= x[3];
        if points.is_empty() || over.iter().any(|x| points.iter().all(|q| within(q, x))) {
            continue;
        }
        let x = extent(&points);
        let mid = Point2::new((x[0] + x[2]) / 2.0, (x[1] + x[3]) / 2.0);
        out.push(format!("railing {} ({})", r.railing_type, part(mid, all)));
    }
    counted(out)
}

/// The plan of a level in words; empty if there is no such level.
pub fn plan(p: &Project, g: &Geometry, level: &str) -> Vec<String> {
    let Some(l) = p.level(level) else {
        return Vec::new();
    };
    let f = Floor::of(p, g, level);
    let facts = lists::facts(p, g);
    let fact = |i: usize| facts.iter().find(|r| r.at == i);
    let area = |i: usize| fact(i).map_or(0.0, |r| r.area);
    let rings = (f.walls.iter().flat_map(|w| &w.1)).chain(f.rooms.iter().map(|r| &r.1));
    let all = extent(&rings.flatten().copied().collect::<Vec<_>>());

    let count = |k: Kind| p.elements_on(level).filter(|e| e.kind() == k).count();
    let mut head = vec![format!("{} rooms", f.rooms.len())];
    for (k, word) in [(Kind::Door, "doors"), (Kind::Window, "windows")] {
        head.push(format!("{} {word}", count(k)));
    }
    for e in p.elements_on(level) {
        if let ElementData::Stair(s) = &e.data {
            let at = p.grid.resolve(&s.start).unwrap_or_default();
            let name = Some(&e.name).filter(|n| *n != "stair");
            let name = name.map_or(String::new(), |n| format!(" {n}"));
            let at = part(at, all);
            head.push(format!("stair{name} to {} ({at})", s.to_level));
        }
    }
    let columns = count(Kind::Column);
    match columns {
        0 => {}
        1 => head.push("1 column".into()),
        n => head.push(format!("{n} columns")),
    }
    head.extend(rails(p, g, level, all));
    let size = match all[0] < all[2] {
        true => format!("{:.0} x {:.0}, ", all[2] - all[0], all[3] - all[1]),
        false => String::new(),
    };
    let mut out = vec![format!(
        "{} {level} at {:+.0}: {size}{}",
        p.name,
        l.elevation,
        head.join(", ")
    )];

    let outer = outward(p, g);
    let holes = p.numbered_on(level);
    let holes =
        holes.filter(|(_, e)| matches!(e.kind(), Kind::Door | Kind::Window | Kind::Opening));
    let joined: Vec<_> = holes
        .filter_map(|(i, _)| f.joins(i, &outer).map(|(b, v, w)| (i, b, v, w)))
        .collect();
    let place = |k: usize| part(centroid(&f.rooms[k].1), all);
    let one = |k: usize| {
        let (i, _, ring) = &f.rooms[k];
        let e = extent(ring);
        let holds = f.holds(k);
        let sides = match holds.is_empty() {
            true => f.sides(k, &joined),
            false => format!("holds {}", some(&holds)),
        };
        let inner = p.numbered_on(level).filter(|(i, e)| {
            let foot = g.items[*i].solids.first();
            let on = |s: &bimowl_geom::Prism| inside(ring, centroid(&ring_of(&s.profile)));
            e.kind() == Kind::Column && foot.is_some_and(on)
        });
        let none = (0.0, 0.0);
        let inner = counted(inner.map(|(i, _)| thing(p, Some(i), none, none)));
        let sides = match (inner.is_empty(), sides.is_empty()) {
            (true, _) => sides,
            (_, true) => format!("in it {}", some(&inner)),
            _ => format!("{sides}; in it {}", some(&inner)),
        };
        format!(
            "{}, {:.2} m2, {:.0} x {:.0}, {}{}{sides}",
            called(p, *i),
            area(*i),
            e[2] - e[0],
            e[3] - e[1],
            place(k),
            if sides.is_empty() { "" } else { " - " },
        )
    };
    let most = MOST - 2;
    if f.rooms.len() <= most + 1 {
        out.extend((0..f.rooms.len()).map(one));
        return out;
    }
    // too many for a line each: homes, then the rooms of one use, then a number
    let mut left: Vec<usize> = (0..f.rooms.len()).collect();
    let mut lines = Vec::new();
    let homes = bimowl_homes::homes(p, g);
    let lives = |r: usize| homes.iter().position(|h| h.rooms.contains(&r));
    for (n, h) in homes.iter().enumerate() {
        let own: Vec<usize> = (left.iter().copied())
            .filter(|k| h.rooms.contains(&f.rooms[*k].0) || h.open.contains(&f.rooms[*k].0))
            .collect();
        if own.is_empty() {
            continue;
        }
        left.retain(|k| !own.contains(k));
        let mine = |b: &Beyond| own.iter().any(|k| *b == Beyond::Room(f.rooms[*k].0));
        let from = joined
            .iter()
            .filter(|x| p.elements[x.0].kind() == Kind::Door);
        let from = from.filter_map(|(_, [a, b], ..)| match (mine(a), mine(b)) {
            (true, false) => Some(b),
            (false, true) => Some(a),
            _ => None,
        });
        let from: BTreeSet<String> = from
            .filter_map(|b| match b {
                Beyond::Room(r) => Some(called(p, *r)),
                _ => None,
            })
            .collect();
        let from: Vec<String> = from.into_iter().collect();
        let next = own.iter().flat_map(|k| f.beside(*k).0.into_keys());
        let next: BTreeSet<usize> = next.filter_map(|(_, r)| lives(r)).collect();
        let next = next.into_iter().filter(|o| *o != n);
        let next: Vec<String> = next.map(|o| homes[o].name.clone()).collect();
        let short = |k: &usize| {
            let e = &p.elements[f.rooms[*k].0].name;
            let name = e.strip_prefix(&format!("{}.", h.name)).unwrap_or(e);
            format!("{name} {:.2}", area(f.rooms[*k].0))
        };
        let points: Vec<Point2> = own.iter().flat_map(|k| f.rooms[*k].1.clone()).collect();
        let e = extent(&points);
        let mid = Point2::new((e[0] + e[2]) / 2.0, (e[1] + e[3]) / 2.0);
        lines.push(format!(
            "{} ({}), {:.2} m2, {}: {}{}{}",
            h.name,
            h.plan(),
            own.iter().map(|k| area(f.rooms[*k].0)).sum::<f64>(),
            part(mid, all),
            some(&own.iter().map(short).collect::<Vec<_>>()),
            match from.is_empty() {
                true => String::new(),
                false => format!("; entered from {}", some(&from)),
            },
            match next.is_empty() {
                true => String::new(),
                false => format!("; beside {}", some(&next)),
            }
        ));
    }
    if lines.len() + left.len() <= most {
        lines.extend(left.into_iter().map(one));
    } else {
        let mut uses: Vec<(&str, Vec<usize>)> = Vec::new();
        for k in left {
            let ElementData::Space(s) = &p.elements[f.rooms[k].0].data else {
                continue;
            };
            match uses.iter_mut().find(|u| u.0 == s.usage) {
                Some(u) => u.1.push(k),
                None => uses.push((&s.usage, vec![k])),
            }
        }
        for (word, of) in uses {
            if let [k] = of[..] {
                lines.push(one(k));
                continue;
            }
            let sum: f64 = of.iter().map(|k| area(f.rooms[*k].0)).sum();
            let name = |k: &usize| {
                let i = f.rooms[*k].0;
                format!("{} {:.2} {}", p.elements[i].name, area(i), place(*k))
            };
            let names: Vec<String> = of.iter().map(name).collect();
            lines.push(format!(
                "{} {word}, {sum:.2} m2: {}",
                of.len(),
                some(&names)
            ));
        }
    }
    let more = lines.len().saturating_sub(most);
    lines.truncate(most);
    out.extend(lines);
    let first = &p.elements[f.rooms[0].0].name;
    out.push(match more {
        0 => format!("a room by its walls: --room {level}/{first} --tell"),
        n => format!("and {n} lines more; a room by its walls: --room {level}/{first} --tell"),
    });
    out
}

/// A room by its walls in words; empty if there is no such room. Of several that differ the first is
/// told and the others are named.
pub fn room(p: &Project, g: &Geometry, word: &str) -> Vec<String> {
    let facts = lists::facts(p, g);
    let mut tales: Vec<(Vec<String>, Vec<usize>)> = Vec::new();
    for i in p.rooms_called(word) {
        let Some(fact) = facts.iter().find(|r| r.at == i) else {
            continue;
        };
        let tale = walls(p, g, fact);
        match tales.iter_mut().find(|t| t.0 == tale) {
            Some(t) => t.1.push(i),
            None => tales.push((tale, vec![i])),
        }
    }
    let name = |i: &usize| {
        let e = &p.elements[*i];
        format!("{}/{}", e.level, e.name)
    };
    let Some(((tale, same), others)) = tales.split_first() else {
        return Vec::new();
    };
    let i = same[0];
    let mut out = vec![format!(
        "{} {} - {}",
        p.elements[i].level,
        called(p, i),
        tale[0]
    )];
    out.extend(tale[1..].iter().cloned());
    let mut last = Vec::new();
    if same.len() > 1 {
        let names: Vec<String> = same[1..].iter().map(name).collect();
        last.push(format!("the same: {}", some(&names)));
    }
    if !others.is_empty() {
        let names: Vec<String> = others.iter().map(|t| name(&t.1[0])).collect();
        last.push(format!("others that differ: {}", some(&names)));
    }
    let most = MOST - last.len();
    if out.len() > most {
        let more = out.len() - most + 1;
        out.truncate(most - 1);
        out.push(format!("and {more} lines more: --png shows all"));
    }
    out.extend(last);
    out
}

/// `; points: water 550 at 1200, socket x2 1100 at 300`
fn fitted(all: &[(Mm, bimowl_points::Point)]) -> String {
    let each = all.iter().map(|(x, q)| {
        let n = match q.count {
            1 => String::new(),
            n => format!(" x{n}"),
        };
        format!("{}{n} {:.0} at {x:.0}", q.sort, q.z)
    });
    let each: Vec<String> = each.collect();
    match each.is_empty() {
        true => String::new(),
        false => format!("; points: {}", each.join(", ")),
    }
}

/// The room without its name, a line for each wall and one for what stands free.
fn walls(p: &Project, g: &Geometry, fact: &Room) -> Vec<String> {
    let i = fact.at;
    let e = &p.elements[i];
    let (sides, ring) = room::told(p, g, i, fact.height * 1000.0);
    let floor = Floor::of(p, g, &e.level);
    let out = outward(p, g);
    let mut head = format!("{:.2} m2", fact.area);
    if ring.len() > 2 {
        let e = extent(&ring);
        head += &format!(", {:.0} x {:.0}", e[2] - e[0], e[3] - e[1]);
    }
    head += &format!(", {:.0}", fact.height * 1000.0);
    if let Some(top) = fact.top {
        head += &format!(" to {:.0}", top * 1000.0);
    }
    head += " high";
    let words = ["floor", "walls", "ceiling", "skirting"];
    for (what, stuff) in words.iter().zip(lists::wears(p, fact)) {
        if !stuff.is_empty() {
            head += &format!(", {what} {stuff}");
            let drop = p.worn(e).map_or(0.0, |f| f.drop);
            if *what == "ceiling" && drop > 0.0 {
                head += &format!(" hung {drop:.0}");
            }
        }
    }
    head += match sides.is_empty() {
        true => "; no wall",
        false => "; its walls as one looks at them, mm from their left corner:",
    };
    let mut lines = vec![head];
    let mut at_walls = BTreeSet::new();
    for w in &sides {
        // equal ones side by side are one entry
        let mut all: Vec<(Mm, Mm, String, String, usize)> = Vec::new();
        for t in &w.things {
            let (a, b) = (t.x.0.max(0.0), t.x.1.min(w.long));
            let mut name = thing(p, t.of, t.x, t.z);
            let mut size = format!("{:.0} high", t.z.1 - t.z.0);
            if t.z.0 > 10.0 {
                size += &format!(" at {:.0}", t.z.0);
            }
            if let Some(i) = t.of {
                at_walls.insert(i);
                let other = floor.joins(i, &out).and_then(|(both, ..)| {
                    let own = Beyond::Room(fact.at);
                    both.into_iter().find(|b| *b != own)
                });
                match other {
                    Some(Beyond::Room(r)) => name += &format!(" to {}", called(p, r)),
                    Some(Beyond::Outside) if p.elements[i].kind() == Kind::Door => {
                        name += " to outside";
                    }
                    _ => {}
                }
            }
            match all.last_mut().filter(|x| x.2 == name && x.3 == size) {
                Some(x) => (x.1, x.4) = (b.max(x.1), x.4 + 1),
                None => all.push((a, b, name, size, 1)),
            }
        }
        let each = all.into_iter().map(|(a, b, name, size, n)| {
            let n = if n > 1 {
                format!("{n} ")
            } else {
                String::new()
            };
            format!("{a:.0}-{b:.0} {n}{name}, {size}")
        });
        let each: Vec<String> = each.collect();
        let what = match each.len() {
            0 => "bare".into(),
            n if n > LISTED + 1 => {
                format!("{}; and {} more", each[..LISTED].join("; "), n - LISTED)
            }
            _ => each.join("; "),
        };
        let what = what + &fitted(&w.points);
        lines.push(format!(
            "{} {}, {:.0} long, {:.0} high: {what}",
            w.letter,
            if w.round {
                "all along the round wall"
            } else {
                WAYS[way(w.look)]
            },
            w.long,
            w.high
        ));
    }
    let free: Vec<(usize, String)> = (p.numbered_on(&e.level))
        .filter_map(|(k, x)| match &x.data {
            ElementData::Piece(t) if t.room == e.name && !at_walls.contains(&k) => {
                let ty = p.types.piece(&t.piece_type);
                let size = ty.map_or(String::new(), |t| format!(" {:.0}x{:.0}", t.width, t.depth));
                Some((k, format!("{}{size}", t.piece_type)))
            }
            _ => None,
        })
        .collect();
    // where the only one of its kind stands, from the walls
    let place = |(k, w): &(usize, String)| {
        let own = free.iter().filter(|x| x.1 == *w).count() == 1;
        let body = g.items[*k].solids.first().map(|s| match &s.profile {
            Profile::Polygon { outer, .. } => extent(outer),
            Profile::Circle {
                center: c,
                radius: r,
            } => [c.x - r, c.y - r, c.x + r, c.y + r],
        });
        match body.filter(|_| own && ring.len() > 2) {
            Some(b) => {
                let r = extent(&ring);
                format!(
                    "{w} ({:.0} from west, {:.0} from south)",
                    b[0] - r[0],
                    b[1] - r[1]
                )
            }
            None => w.clone(),
        }
    };
    let free = counted(free.iter().map(place));
    if !free.is_empty() {
        lines.push(format!("not at a wall: {}", some(&free)));
    }
    lines
}
