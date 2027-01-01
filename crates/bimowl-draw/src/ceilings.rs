// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan of ceilings: what one sees looking up, drawn as if the floor were a mirror, so that it lies over
//! the plan of its level. Ceilings with their material and height, their edges, beams that stay in sight,
//! lights with their distances from the walls, and the grilles of extract.

use crate::fitters::{self, SIGN};
use crate::labels::{self, inside};
use crate::{Drawing, Shape, TEXT, area, len, outline, say, sub, svg, tell};
use bimowl_air::Sort;
use bimowl_core::model::{COVE, ElementData, Kind, Lamp, Mm, Point2, Project};
use bimowl_geom::layers::{Edge, Slabs};
use bimowl_geom::{Geometry, Prism, poly::shared};
use bimowl_points::Point;
use std::collections::BTreeMap;

const EDGE: &str = "A-CLNG";
const BEAM: &str = "A-OVHD";
const GRILLE: &str = "M-HVAC-EXHS";
/// Half the side of a grille.
const HALF: Mm = 100.0;
/// A beam that is over less of a room (mm²) only touches it.
const TOUCH: f64 = 20_000.0;
/// With so much of it over walls a beam lies on them.
const ON_WALL: f64 = 0.6;
/// Every so far one looks what is on both sides of an edge, and how far beside it.
const EVERY: Mm = 50.0;
const BESIDE: Mm = 30.0;
/// Distances to both sides that differ by less are the same.
const MIDDLE: Mm = 110.0;

/// The ceiling of a room, or the slab where it has none.
struct Ceiling<'a> {
    room: usize,
    ring: &'a [Point2],
    /// Its finish; `None` for the slab.
    of: Option<&'a str>,
    /// Over the floor; `None` under a slope.
    high: Option<Mm>,
    /// Where its border ends, and how high that hangs over the floor.
    border: Option<(Edge, Mm)>,
}

impl Ceiling<'_> {
    /// How high it is along the walls.
    fn rim(&self) -> Option<Mm> {
        self.border.as_ref().map_or(self.high, |b| Some(b.1))
    }
}

fn middle(ring: &[Point2]) -> Point2 {
    let n = ring.len().max(1) as f64;
    let sum = ring.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
    Point2::new(sum.0 / n, sum.1 / n)
}

/// The rooms of a level with something over them.
fn all<'a>(p: &'a Project, g: &'a Geometry, level: &str) -> Vec<Ceiling<'a>> {
    let slabs = Slabs::new(p, &g.items);
    let mut out = Vec::new();
    for (i, e) in p.numbered_on(level) {
        let it = &g.items[i];
        let (ElementData::Space(_), Some(body)) = (&e.data, it.solids.first()) else {
            continue;
        };
        let Some(ring) = outline(&body.profile) else {
            continue;
        };
        let worn = p.worn(e);
        let of = worn.and_then(|f| f.ceiling.as_deref());
        let clear = slabs.headroom(level, it);
        let (top, mid) = (body.z0 + clear, middle(ring));
        let covered = g.items.iter().any(|x| {
            let over = |s: &Prism| {
                (s.z0 - top).abs() < 1.0 && outline(&s.profile).is_some_and(|o| inside(o, mid))
            };
            x.kind == Kind::Slab && x.solids.iter().any(over)
        });
        let sloped = !it.loft.is_empty();
        if of.is_none() && !covered && !sloped {
            continue;
        }
        let drop = worn.filter(|_| of.is_some()).map_or(0.0, |f| f.drop);
        out.push(Ceiling {
            room: i,
            ring,
            of,
            high: (!sloped).then_some(clear - drop),
            border: it.parts.first().and_then(|x| {
                let e = bimowl_geom::layers::border(x).filter(|_| of.is_some())?;
                let high = e.low - body.z0;
                Some((e, high))
            }),
        });
    }
    // a flat that holds rooms is no room
    let holds = |c: &Ceiling| {
        let within = |o: &Ceiling| o.room != c.room && inside(c.ring, middle(o.ring));
        let smaller = |o: &Ceiling| area(o.ring).abs() < 0.95 * area(c.ring).abs();
        out.iter().any(|o| within(o) && smaller(o))
    };
    let whole: Vec<usize> = out.iter().filter(|c| holds(c)).map(|c| c.room).collect();
    out.retain(|c| !whole.contains(&c.room));
    out
}

/// A beam that stays in sight in a room: its outline, and how high its lower edge is over the floor.
struct Beam<'a> {
    at: usize,
    ring: &'a [Point2],
    high: Mm,
    rooms: Vec<usize>,
}

fn beams<'a>(p: &Project, g: &'a Geometry, level: &str, rooms: &[Ceiling]) -> Vec<Beam<'a>> {
    let Some(l) = p.level(level) else {
        return Vec::new();
    };
    let up = p.level_above(level).map_or(Mm::MAX, |x| x.elevation);
    let walls = walls(p, g, level);
    // one that lies on a wall is not seen as a beam, though it may be a little wider
    let on_wall = |ring: &[Point2]| {
        let held: f64 = walls.iter().map(|w| shared(w, ring)).sum();
        held > ON_WALL * area(ring).abs()
    };
    let mut out = Vec::new();
    for (at, it) in g
        .items
        .iter()
        .enumerate()
        .filter(|x| x.1.kind == Kind::Beam)
    {
        for s in &it.solids {
            let here = s.z0 > l.elevation + 1000.0 && s.z0 < up;
            let Some(ring) = outline(&s.profile).filter(|_| here) else {
                continue;
            };
            let high = s.z0 - l.elevation;
            let sees = |c: &&Ceiling| {
                c.high.is_some_and(|h| high < h - 1.0) && shared(c.ring, ring) > TOUCH
            };
            let rooms: Vec<usize> = rooms.iter().filter(sees).map(|c| c.room).collect();
            if !rooms.is_empty() && !on_wall(ring) {
                out.push(Beam {
                    at,
                    ring,
                    high,
                    rooms,
                });
            }
        }
    }
    out
}

/// The lights of a level: at its ceilings, and those before a wall.
fn lights(p: &Project, g: &Geometry, level: &str) -> Vec<Point> {
    let found = bimowl_points::points(p, g).points.into_iter();
    let here = |x: &Point| x.sort == "light" && p.elements[x.room].level == level;
    found.filter(here).collect()
}

/// Whether a light is the line in a border, which is drawn as that line.
fn in_cove(x: &Point) -> bool {
    x.id.ends_with(".cove")
}

/// Where extract leaves the rooms of a level, supply comes into them and air goes back.
fn grilles(p: &Project, g: &Geometry, level: &str) -> Vec<(Point2, Sort)> {
    let w = bimowl_air::ways(p, g);
    let here = w.floors.iter().filter(|f| f.level == level);
    let each = here.flat_map(|f| f.ends().into_iter().map(|q| (q, f.sort)));
    each.collect()
}

/// The levels with a sheet in a set: those with rooms, if a ceiling or a line of `points` is written for
/// some. Without one there is only the usual light in the middle of each room.
pub fn levels(p: &Project) -> Vec<String> {
    let rooms = |l: &str| p.numbered_on(l).filter(|(_, e)| e.kind() == Kind::Space);
    let hung = |l: &str| rooms(l).any(|(_, e)| p.worn(e).is_some_and(|f| f.ceiling.is_some()));
    let all = p.levels.iter().map(|l| l.name.clone());
    all.filter(|l| hung(l) || !p.points.is_empty() && rooms(l).next().is_some())
        .collect()
}

/// What stands under the name of a room: `gypsum board +2650`, `slab +2800`, `gypsum board, sloped`.
pub(crate) fn tags(p: &Project, g: &Geometry, level: &str) -> BTreeMap<usize, String> {
    let one = |c: &Ceiling| {
        let what = match c.of {
            Some(m) => say::stuff(p, m),
            None => say::word(&p.language, "slab").to_string(),
        };
        let text = match c.high {
            Some(h) => format!("{what} {h:+.0}"),
            None => format!("{what}, {}", say::word(&p.language, "sloped")),
        };
        (c.room, text)
    };
    all(p, g, level).iter().map(one).collect()
}

/// The outlines of the walls of a level, their doors and windows not cut out.
fn walls<'a>(p: &Project, g: &'a Geometry, level: &str) -> Vec<&'a [Point2]> {
    let all = p.numbered_on(level).filter(|(_, e)| e.kind() == Kind::Wall);
    let solids = all.flat_map(|(i, _)| &g.items[i].solids);
    solids.filter_map(|s| outline(&s.profile)).collect()
}

/// Edges of ceilings where the height changes and no wall stands: each once, from the lower side.
fn edges(p: &Project, g: &Geometry, level: &str, rooms: &[Ceiling], d: &mut Drawing) {
    let walls = walls(p, g, level);
    for c in rooms {
        let Some(high) = c.rim() else { continue };
        let id = p.elements[c.room].id().to_string();
        let n = c.ring.len();
        for k in 0..n {
            let (a, b) = (c.ring[k], c.ring[(k + 1) % n]);
            let long = len(sub(b, a));
            let steps = (long / EVERY).ceil().max(1.0) as usize;
            let on = |t: f64| Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
            let side = Point2::new((b.y - a.y) / long.max(1.0), (a.x - b.x) / long.max(1.0));
            let shows = |i: usize| {
                let q = on((i as f64 + 0.5) / steps as f64);
                if walls.iter().any(|w| inside(w, q)) {
                    return false;
                }
                let at = |s: Mm| Point2::new(q.x + side.x * s, q.y + side.y * s);
                let there = |q: Point2| {
                    let mut others = rooms.iter().filter(|o| o.room != c.room);
                    others.find(|o| inside(o.ring, q))
                };
                match there(at(BESIDE)).or_else(|| there(at(-BESIDE))) {
                    Some(o) => o.rim().is_none_or(|h| h > high + 1.0),
                    None => c.of.is_some(),
                }
            };
            let mut from = None;
            for i in 0..=steps {
                match (from, i < steps && shows(i)) {
                    (None, true) => from = Some(i),
                    (Some(f), false) => {
                        let t = |i: usize| on(i as f64 / steps as f64);
                        d.push(EDGE, Some(&id), Shape::Line(t(f), t(i)));
                        from = None;
                    }
                    _ => {}
                }
            }
        }
    }
}

/// The parts of a line that lie in no wall.
fn clear_of(walls: &[&[Point2]], a: Point2, b: Point2) -> Vec<(Point2, Point2)> {
    let v = sub(b, a);
    let on = |t: f64| Point2::new(a.x + v.x * t, a.y + v.y * t);
    // where it meets the faces of walls
    let mut cuts = vec![0.0, 1.0];
    for w in walls {
        for (k, c) in w.iter().enumerate() {
            let u = sub(w[(k + 1) % w.len()], *c);
            let det = v.x * u.y - v.y * u.x;
            if det.abs() < 1e-6 {
                continue;
            }
            let q = sub(*c, a);
            let (t, s) = ((q.x * u.y - q.y * u.x) / det, (q.x * v.y - q.y * v.x) / det);
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&s) {
                cuts.push(t);
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|x, y| (*x - *y).abs() * len(v) < 1.0);
    let mut out: Vec<(f64, f64)> = Vec::new();
    for c in cuts.windows(2) {
        let mid = on((c[0] + c[1]) / 2.0);
        if walls.iter().any(|w| inside(w, mid)) {
            continue;
        }
        match out.last_mut() {
            Some(x) if x.1 == c[0] => x.1 = c[1],
            _ => out.push((c[0], c[1])),
        }
    }
    out.into_iter().map(|(s, t)| (on(s), on(t))).collect()
}

/// Where a line from `q` along an axis meets the first wall, else the outline of the room.
fn reach(q: Point2, (x, y): (f64, f64), walls: &[(Point2, Point2)], ring: &[Point2]) -> Option<Mm> {
    let meets = |(a, b): (Point2, Point2)| {
        // along the way, and across it
        let on = |s: Point2| (s.x - q.x) * x + (s.y - q.y) * y;
        let off = |s: Point2| (s.y - q.y) * x - (s.x - q.x) * y;
        let (u, v) = (off(a), off(b));
        if (u > 0.0) == (v > 0.0) || (u - v).abs() < 1e-6 {
            return None;
        }
        let t = u / (u - v);
        Some(on(a) + (on(b) - on(a)) * t).filter(|s| *s > 1.0)
    };
    let edge = (0..ring.len()).filter_map(|i| meets((ring[i], ring[(i + 1) % ring.len()])));
    let edge = edge.reduce(Mm::min)?;
    let wall = walls.iter().filter_map(|w| meets(*w)).reduce(Mm::min);
    Some(wall.filter(|w| *w < edge + 1.0).unwrap_or(edge))
}

/// Distances of the lights of a room from its walls and from one another: a row across and one up.
fn sizes(own: &[&Point], ring: &[Point2], walls: &[(Point2, Point2)], d: &mut Drawing) {
    let Some(first) = own.first().map(|x| x.at) else {
        return;
    };
    for (x, y) in [(1.0, 0.0), (0.0, 1.0)] {
        let on = |q: Point2| (q.x - first.x) * x + (q.y - first.y) * y;
        let mut all: Vec<Mm> = own.iter().map(|q| on(q.at)).collect();
        let (Some(a), Some(b)) = (
            reach(first, (-x, -y), walls, ring),
            reach(first, (x, y), walls, ring),
        ) else {
            continue;
        };
        // one light in the middle needs no size
        if own.len() == 1 && (a - b).abs() < MIDDLE {
            continue;
        }
        all.extend([-a, b]);
        all.retain(|v| (-a..=b).contains(v));
        all.sort_by(Mm::total_cmp);
        all.dedup_by(|u, v| (*u - *v).abs() < 20.0);
        for w in all.windows(2) {
            let at = |t: Mm| Point2::new(first.x + x * t, first.y + y * t);
            let s = Shape::Dim(at(w[0]), at(w[1]), 0.0, Point2::new(0.0, 0.0));
            d.push("A-DIMS", None, s);
        }
    }
}

/// Everything over the rooms, before their names look for a place.
pub(crate) fn draw(p: &Project, g: &Geometry, level: &str, n: f64, d: &mut Drawing) {
    let rooms = all(p, g, level);
    let walls: Vec<(Point2, Point2)> = d
        .prims
        .iter()
        .filter(|x| ["A-WALL", "S-COLS", "A-GLAZ"].contains(&x.layer))
        .flat_map(|x| match &x.shape {
            Shape::Line(a, b) => vec![(*a, *b)],
            Shape::Polygon(v) => (0..v.len()).map(|i| (v[i], v[(i + 1) % v.len()])).collect(),
            _ => Vec::new(),
        })
        .collect();
    edges(p, g, level, &rooms, d);
    let solid = self::walls(p, g, level);
    for r in &rooms {
        let Some((e, _)) = &r.border else { continue };
        let id = p.elements[r.room].id().to_string();
        let lines = [
            (EDGE, Some(&e.line)),
            (fitters::layer("light"), e.trough.as_ref().map(|t| &t.0)),
        ];
        for (layer, line) in lines {
            let Some(line) = line else { continue };
            match (e.closed, &line[..]) {
                (false, [a, b]) => {
                    for (a, b) in clear_of(&solid, *a, *b) {
                        d.push(layer, Some(&id), Shape::Line(a, b));
                    }
                }
                _ => d.push(layer, Some(&id), Shape::Polygon(line.clone())),
            }
        }
    }
    let beams = beams(p, g, level, &rooms);
    for b in &beams {
        let id = p.elements[b.at].id().to_string();
        d.push(BEAM, Some(&id), Shape::Polygon(b.ring.to_vec()));
    }
    let mut lights = lights(p, g, level);
    lights.retain(|x| rooms.iter().any(|r| r.room == x.room));
    // before the signs, which lie on their lines
    for r in &rooms {
        let own = lights
            .iter()
            .filter(|x| x.room == r.room && x.out.is_none() && !in_cove(x));
        let own: Vec<&Point> = own.collect();
        // between the walls, also where a door is in one
        let clear = bimowl_geom::furniture::clear(p, &g.items, &g.items[r.room]);
        let ring = if clear.len() > 2 { &clear } else { r.ring };
        sizes(&own, ring, &walls, d);
    }
    labels::settle_dims(d, n);
    // one at a wall stands before it
    let place = |x: &Point| match x.out {
        Some(w) => Point2::new(x.at.x + w.x * 1.7 * n, x.at.y + w.y * 1.7 * n),
        None => x.at,
    };
    for x in &lights {
        let way = x
            .out
            .map_or(Point2::new(1.0, 0.0), |w| Point2::new(w.y, -w.x));
        let lamp = bimowl_points::lamp(p, x).map(|l| l.1);
        let ring = || bimowl_geom::furniture::clear(p, &g.items, &g.items[x.room]);
        let long = lamp.filter(|l| l.shape == "line" && x.out.is_none());
        let along = long.map_or(way, |_| bimowl_points::way(&ring()));
        for (at, shapes) in fitters::signs("light", x.count, place(x), way, n) {
            for s in lamp.map_or(shapes, |l| seen(&l, at, along, n)) {
                d.push(fitters::layer("light"), Some(&x.id), s);
            }
        }
    }
    let grilles = grilles(p, g, level);
    for (at, sort) in &grilles {
        let layer = crate::pipes::air(*sort);
        for s in grille(*at, HALF) {
            d.push(layer, None, s);
        }
    }
    let mut taken = labels::taken(d, n);
    for x in &lights {
        taken.push(labels::Rect::round(place(x), SIGN * n));
    }
    let mut lines = walls;
    for b in &beams {
        let k = b.ring.len();
        lines.extend((0..k).map(|i| (b.ring[i], b.ring[(i + 1) % k])));
    }
    for b in &beams {
        let at = middle(b.ring);
        let text = format!("{:+.0}", b.high);
        let s = fitters::beside(at, &text, None, &mut taken, &lines, n);
        d.push(BEAM, None, s);
    }
    for r in &rooms {
        let Some((e, high)) = &r.border else {
            continue;
        };
        // on the band, between the middle of an edge and the wall
        let edges = e.pieces(&e.line).into_iter();
        let longest = edges.max_by(|a, b| len(sub(a.1, a.0)).total_cmp(&len(sub(b.1, b.0))));
        let Some((a, b)) = longest else { continue };
        let mid = middle(&[a, b]);
        let near = r.ring.iter().zip(r.ring.iter().cycle().skip(1));
        // a wall along it, on the other side of the field
        let along = |a: &Point2, b: &Point2, c: Point2, d: Point2| {
            let (u, v) = (sub(*b, *a), sub(d, c));
            (u.x * v.y - u.y * v.x).abs() < 0.1 * len(u) * len(v)
        };
        let field = g.items[r.room].parts[0].solids.first();
        let field = field.and_then(|s| outline(&s.profile)).unwrap_or(&[]);
        let wall = near.filter(|(p, q)| along(p, q, a, b));
        let wall = wall.map(|(a, b)| {
            // the place on it next to the middle of the edge
            let (u, w) = (sub(*b, *a), sub(mid, *a));
            let t = (w.x * u.x + w.y * u.y) / (u.x * u.x + u.y * u.y).max(1.0);
            Point2::new(a.x + u.x * t, a.y + u.y * t)
        });
        let wall = wall.filter(|w| !inside(field, middle(&[mid, *w])));
        let wall = wall.min_by(|x, y| len(sub(*x, mid)).total_cmp(&len(sub(*y, mid))));
        let at = middle(&[mid, wall.unwrap_or(mid)]);
        let text = format!("{high:+.0}");
        let s = fitters::beside(at, &text, None, &mut taken, &lines, n);
        d.push(EDGE, None, s);
    }
    let sorts = Sort::ALL.map(|s| grilles.iter().any(|q| q.1 == s));
    legend(p, &lights, (sorts, !beams.is_empty()), n, d);
}

/// A lamp as one sees it from below, in its size where that can be read.
fn seen(l: &Lamp, at: Point2, u: Point2, n: f64) -> Vec<Shape> {
    let r = (l.size / 2.0).max(SIGN * n);
    let on = |a: Mm, b: Mm| Point2::new(at.x + u.x * a - u.y * b, at.y + u.y * a + u.x * b);
    let block = |a: Mm, b: Mm| Shape::Polygon(vec![on(-a, -b), on(a, -b), on(a, b), on(-a, b)]);
    match l.shape {
        "ring" => vec![Shape::Circle(at, r), Shape::Circle(at, 0.75 * r)],
        "panel" => vec![
            block(r, r),
            Shape::Line(on(-r, -r), on(r, r)),
            Shape::Line(on(-r, r), on(r, -r)),
        ],
        "line" => {
            let b = 0.35 * SIGN * n;
            vec![
                block(r.max(3.0 * b), b),
                Shape::Line(on(-r, 0.0), on(r, 0.0)),
            ]
        }
        "pendant" => vec![Shape::Circle(at, r), Shape::Circle(at, 0.3 * r)],
        _ => fitters::sign("light", at, r),
    }
}

fn grille(at: Point2, r: Mm) -> [Shape; 2] {
    let c = |x: Mm, y: Mm| Point2::new(at.x + x * r, at.y + y * r);
    let ring = vec![c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0)];
    let across = Shape::Line(ring[0], ring[2]);
    [Shape::Polygon(ring), across]
}

/// What the signs mean, in a row under the plan.
fn legend(
    p: &Project,
    lights: &[Point],
    (grilles, beams): ([bool; 3], bool),
    n: f64,
    d: &mut Drawing,
) {
    let (left, y) = crate::foot(d);
    let (mut x, mut y) = (left, y - 5.0 * n);
    let r = SIGN * n;
    let mut rows: Vec<(&str, &'static str)> = Vec::new();
    // each type with its count on this level and what one gives and takes
    let mut lamps: BTreeMap<&str, (Lamp, u32)> = BTreeMap::new();
    let mut plain = false;
    for x in lights {
        match bimowl_points::lamp(p, x) {
            Some((w, l)) if w != COVE => lamps.entry(w).or_insert((l, 0)).1 += x.count,
            _ => plain = true,
        }
    }
    let types: Vec<(Lamp, String)> = lamps
        .iter()
        .map(|(w, (l, k))| (*l, format!("{w} x{k}, {} lm, {} W", l.lumens, l.watts)))
        .collect();
    for (l, text) in &types {
        let small = Lamp { size: 0.0, ..*l };
        let c = Point2::new(x + r, y);
        for s in seen(&small, c, Point2::new(1.0, 0.0), n) {
            d.push(fitters::layer("light"), None, s);
        }
        x += 3.2 * n;
        let long = labels::text_box(Point2::default(), 0.8 * TEXT, text, n);
        let w = long.2 - long.0;
        let c = Point2::new(x + w / 2.0, y);
        d.push("A-ANNO", None, Shape::Text(c, 0.8 * TEXT, text.clone()));
        x += w + 6.0 * n;
        // four to a line
        if x > left + 150.0 * n {
            (x, y) = (left, y - 4.0 * n);
        }
    }
    rows.extend(plain.then_some(("light", fitters::layer("light"))));
    let words = ["grille of extract", "grille of supply", "grille of return"];
    for ((word, sort), some) in words.into_iter().zip(Sort::ALL).zip(grilles) {
        rows.extend(some.then_some((word, crate::pipes::air(sort))));
    }
    rows.extend(beams.then_some(("beam in sight, its lower edge", BEAM)));
    rows.push((
        "heights over the floor, mm; drawn as if the floor were a mirror; a light without sizes is in the middle",
        "",
    ));
    for (word, layer) in rows {
        // the note has a line of its own
        if layer.is_empty() && x > left {
            (x, y) = (left, y - 4.0 * n);
        }
        let c = Point2::new(x + r, y);
        let signs = match layer {
            "" => Vec::new(),
            GRILLE => grille(c, r).to_vec(),
            BEAM => {
                // long enough for its dashes
                let left = x;
                let on = |u: Mm, v: Mm| Point2::new(left + u * n, y + v * r);
                x += 5.0 * n;
                [0.5, -0.5]
                    .map(|v| Shape::Line(on(0.0, v), on(7.0, v)))
                    .to_vec()
            }
            _ => fitters::sign("light", c, r),
        };
        x += if signs.is_empty() { 0.0 } else { 3.2 * n };
        for s in signs {
            d.push(layer, None, s);
        }
        let word = say::word(&p.language, word);
        let w = fitters::width(word) * svg::text_size(0.8 * TEXT, n) * n;
        let c = Point2::new(x + w / 2.0, y);
        d.push("A-ANNO", None, Shape::Text(c, 0.8 * TEXT, word.into()));
        x += w + 6.0 * n;
    }
}

/// The sheet in words, room by room.
pub fn told(p: &Project, g: &Geometry, level: &str) -> Vec<String> {
    let rooms = all(p, g, level);
    let (beams, lights) = (beams(p, g, level, &rooms), lights(p, g, level));
    let ends = grilles(p, g, level);
    let line = |c: &Ceiling| {
        let what = c.of.unwrap_or("slab");
        let mut said = vec![match c.high {
            Some(h) => format!("{what} at {h:.0}"),
            None => format!("{what}, sloped"),
        }];
        said.extend(c.border.as_ref().map(|(e, high)| {
            let what = if e.closed { "border" } else { "strip" };
            let light = e.trough.as_ref().map_or("", |_| " with light in it");
            format!("a {what} at {high:.0}{light}")
        }));
        for (at, wall) in [("", false), (" at a wall", true)] {
            let own = lights.iter();
            let own = own.filter(|x| x.room == c.room && x.out.is_some() == wall && !in_cove(x));
            match own.map(|x| x.count).sum::<u32>() {
                0 => {}
                1 => said.push(format!("1 light{at}")),
                n => said.push(format!("{n} lights{at}")),
            }
        }
        for sort in Sort::ALL {
            if ends.iter().any(|q| q.1 == sort && inside(c.ring, q.0)) {
                said.push(format!("a grille of {}", sort.word()));
            }
        }
        let low = beams.iter().filter(|b| b.rooms.contains(&c.room));
        let (count, low) = low.fold((0, Mm::MAX), |a, b| (a.0 + 1, a.1.min(b.high)));
        match count {
            0 => {}
            1 => said.push(format!("a beam in sight at {low:.0}")),
            k => said.push(format!("{k} beams in sight, the lowest at {low:.0}")),
        }
        (p.elements[c.room].name.clone(), said.join(", "))
    };
    // rooms that are alike are one line
    let mut rows: Vec<(Vec<String>, String)> = Vec::new();
    for (name, said) in rooms.iter().map(line) {
        match rows.iter_mut().find(|r| r.1 == said) {
            Some(r) => r.0.push(name),
            None => rows.push((vec![name], said)),
        }
    }
    if rows.is_empty() {
        return Vec::new();
    }
    let mut out = vec![format!(
        "{level} ceilings: {} rooms, heights over the floor in mm",
        rooms.len()
    )];
    let (count, most) = (rows.len(), tell::MOST - 1);
    let shown = if count > most { most - 1 } else { count };
    let of = |r: &(Vec<String>, String)| format!("{}: {}", tell::some(&r.0), r.1);
    out.extend(rows[..shown].iter().map(of));
    if shown < count {
        out.push(format!("and {} more kinds of rooms", count - shown));
    }
    out
}
