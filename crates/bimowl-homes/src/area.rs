// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Net and gross area of homes, their balconies, and the sides they look to.
//!
//! Net is a room less walls, columns and holes in its floor. Gross adds the walls: all of what
//! only the home or the open air touches, half of what it shares with a neighbour, a corridor or
//! a shaft. Walls are shared out in small squares by which side is nearer; a square on the middle
//! line is split where the line runs, so that straight walls come out exact.

use crate::{Home, in_net, ring};
use bimowl_core::math::Exact;
use bimowl_core::model::{Element, ElementData, Kind, Mm, OpeningHost, Point2, Project, Wall};
use bimowl_geom::poly::{inside, shared, without};
use bimowl_geom::{Geometry, Prism, Profile};
use std::collections::BTreeMap;
use std::rc::Rc;

/// Walls count between these heights over the floor.
const FOOT: Mm = 100.0;
const HEAD: Mm = 2000.0;
/// Side of a square.
const CELL: Mm = 50.0;
/// So far behind a wall lies a square that is not half in it.
const PAST: Mm = 100.0;
/// No wall is thicker than this.
const REACH: Mm = 700.0;

/// m².
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Size {
    /// Sum of `rooms`, without a garage and a plant room (`in_net`).
    pub net: f64,
    pub gross: f64,
    /// Balconies and terraces.
    pub open: f64,
    /// Net area of each room of the home, in its order.
    pub rooms: Vec<f64>,
    /// What of `net` lies under a slope too low to count (`Project::headroom`).
    pub low: f64,
    /// Glass and doors to the open air by true compass point (`s`, `sw`) and skylights (`up`), the
    /// largest first.
    pub sides: Vec<(&'static str, f64)>,
    /// Windows, glass walls and doors to the open air, a metre each.
    pub lights: Vec<Light>,
}

/// A metre of what daylight can come through.
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    /// The room behind it, as a place in `Project::elements`.
    pub room: usize,
    /// Where its middle meets the inner face of the wall; of a skylight, its middle.
    pub at: Point2,
    /// Straight out, in the plan …
    pub out: Point2,
    /// … and upward: 0 in a wall, 1 in a flat roof.
    pub up: f64,
    pub z0: Mm,
    pub z1: Mm,
    /// A door without a pane lets no light in.
    pub glass: bool,
    /// How wide this piece is, and the window, door or wall it is a piece of (a place in
    /// `Project::elements`) and how wide that is; of a skylight the side of a square as large.
    pub wide: Mm,
    pub item: usize,
    pub whole: Mm,
    /// From the inner to the outer face.
    pub deep: Mm,
}

type Ring = Vec<Point2>;
type Extent = [Mm; 4];
/// Glass and doors of a home: area by compass point, and where they are.
type Seen = (BTreeMap<usize, f64>, Vec<Light>);

fn extent(v: &[Point2]) -> Extent {
    v.iter()
        .fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |e, q| {
            [e[0].min(q.x), e[1].min(q.y), e[2].max(q.x), e[3].max(q.y)]
        })
}

fn apart(a: &Extent, b: &Extent, by: Mm) -> bool {
    a[0] > b[2] + by || b[0] > a[2] + by || a[1] > b[3] + by || b[1] > a[3] + by
}

/// The nearest point of the edges of a ring, and how far it is; below 0 inside.
fn nearest(q: Point2, v: &[Point2]) -> (Mm, Point2) {
    let mut best = (f64::MAX, q);
    for i in 0..v.len() {
        let (a, b) = (v[i], v[(i + 1) % v.len()]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l = (dx * dx + dy * dy).max(1e-9);
        let t = (((q.x - a.x) * dx + (q.y - a.y) * dy) / l).clamp(0.0, 1.0);
        let on = Point2::new(a.x + dx * t, a.y + dy * t);
        let d = (q.x - on.x).hypotenuse(q.y - on.y);
        if d < best.0 {
            best = (d, on);
        }
    }
    if inside(q, v) {
        best.0 = -best.0;
    }
    best
}

/// How far the way from `q` along the unit vector `u` leads out of the bodies in `built`.
fn out_of(built: &[Ring], q: Point2, u: Point2) -> Mm {
    let mut t = 0.0;
    for _ in 0..20 {
        let at = Point2::new(q.x + u.x * (t + 3.0), q.y + u.y * (t + 3.0));
        let Some(v) = built.iter().find(|v| inside(at, v)) else {
            break;
        };
        let mut next = f64::MAX;
        for i in 0..v.len() {
            let (a, b) = (v[i], v[(i + 1) % v.len()]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let by = u.x * dy - u.y * dx;
            if by.abs() < 1e-9 {
                continue;
            }
            let s = ((a.x - at.x) * dy - (a.y - at.y) * dx) / by;
            let on = ((a.x - at.x) * u.y - (a.y - at.y) * u.x) / by;
            if s > 0.0 && (-1e-9..=1.0 + 1e-9).contains(&on) {
                next = next.min(s);
            }
        }
        if next == f64::MAX {
            break;
        }
        t += 3.0 + next;
    }
    t
}

/// One level: what is built on it, and which squares are open air.
struct Floor {
    /// Walls and columns in convex pieces that do not lie over each other.
    built: Vec<Ring>,
    walls: Vec<Ring>,
    holes: Vec<Ring>,
    /// Lower left corner and size of the field of squares.
    at: Point2,
    nx: usize,
    ny: usize,
    /// Reached from outside without crossing a wall.
    air: Vec<bool>,
}

/// What makes a [`Floor`]: walls, columns, holes in the slab and rooms.
#[derive(PartialEq)]
struct Drawn {
    walls: Vec<Ring>,
    posts: Vec<Ring>,
    holes: Vec<Ring>,
    rooms: Vec<Ring>,
}

type Shares = (Vec<Option<usize>>, Vec<Ring>, Vec<(usize, f64)>);

/// The level before. Storeys are often alike, and what is worked out for one holds for the next.
struct Last {
    drawn: Drawn,
    floor: Rc<Floor>,
    /// Whose the parts are (homes in the order they come), their outlines, and what the walls
    /// add to each.
    shares: Option<Shares>,
}

impl Drawn {
    fn new(p: &Project, g: &Geometry, level: &str, rooms: Vec<Ring>) -> Drawn {
        let z = p.level(level).map_or(0.0, |l| l.elevation);
        let (mut walls, mut posts, mut holes): (Vec<Ring>, Vec<Ring>, Vec<Ring>) =
            (Vec::new(), Vec::new(), Vec::new());
        for (i, e) in p.numbered_on(level) {
            let it = &g.items[i];
            let here = it
                .solids
                .iter()
                .filter(|s| s.z0 < z + HEAD && s.z1 > z + FOOT);
            // what leans is cut in many slices: the lowest, where one stands beside it
            let low = here.clone().map(|s| s.z0).fold(f64::MAX, f64::min);
            let here = here.filter(|s| it.rake.is_none() || s.z0 < low + 1.0);
            match &e.data {
                ElementData::Wall(_) if !p.types.screen(&e.data) => {
                    walls.extend(here.map(ring).flat_map(strips));
                }
                ElementData::Column(_) => posts.extend(here.map(ring)),
                ElementData::Opening(o) if matches!(o.host, OpeningHost::Slab { .. }) => {
                    holes.extend(it.solids.iter().map(ring));
                }
                _ => {}
            }
        }
        Drawn {
            walls,
            posts,
            holes,
            rooms,
        }
    }
}

impl Drawn {
    /// Walls and columns in pieces that do not lie over each other.
    fn built(&self) -> Vec<Ring> {
        let mut built: Vec<Ring> = Vec::new();
        for v in self.walls.iter().chain(&self.posts) {
            let left = less(v, built.iter());
            built.extend(left);
        }
        built
    }
}

/// m² of a room without what is built in it and the holes in its floor.
fn net(v: &[Point2], built: &[Ring], holes: &[Ring]) -> f64 {
    let e = extent(v);
    let near = |b: &&Ring| !apart(&extent(b), &e, 0.0);
    let taken: f64 = built.iter().filter(near).map(|b| shared(v, b)).sum();
    // a hole in the floor, without the walls that stand in it
    let mut gone = 0.0;
    for x in holes.iter().filter(near) {
        let left = less(x, built.iter().filter(near));
        gone += left.iter().map(|x| shared(v, x)).sum::<f64>();
    }
    ((shared(v, v) - taken - gone) / 1e6).max(0.0)
}

/// Net area of every space, by its place in `Project::elements`, in m²: between the walls, as in the
/// size of a home. Rough volumes have none. `only`: of one level.
pub fn nets(p: &Project, g: &Geometry, only: Option<&str>) -> BTreeMap<usize, f64> {
    let all = between(p, g, only, |i| Some(vec![ring(g.items[i].solids.first()?)]));
    less_inner(p, g, all)
}

/// Without the rooms that stand in a room; their walls are off already.
fn less_inner(p: &Project, g: &Geometry, all: BTreeMap<usize, f64>) -> BTreeMap<usize, f64> {
    let mut out = all.clone();
    for (i, n) in &mut out {
        let holes = bimowl_geom::hollow::holes(&g.items[*i]);
        if holes.is_empty() {
            continue;
        }
        let inner = (p.numbered_on(&p.elements[*i].level))
            .filter(|(j, _)| all.contains_key(j))
            .filter(|(j, _)| bimowl_geom::hollow::stands(&g.items[*i], &g.items[*j]));
        *n -= inner.map(|(j, _)| all[&j]).sum::<f64>();
    }
    out
}

/// Of the rooms under a slope: how much of their net area is high enough to count.
pub fn highs(p: &Project, g: &Geometry, only: Option<&str>) -> BTreeMap<usize, f64> {
    if g.items.iter().all(|it| it.loft.is_empty()) {
        return BTreeMap::new();
    }
    between(p, g, only, |i| {
        let ElementData::Space(s) = &p.elements[i].data else {
            return None;
        };
        // one in the open is not lower under a slope
        if bimowl_core::model::room_group(&s.usage) == Some("out") {
            return None;
        }
        let it = &g.items[i];
        (!it.loft.is_empty()).then(|| it.higher(p.headroom(&s.usage)))
    })
}

/// m² of some rings of each room without what is built there and the holes in its floor.
fn between(
    p: &Project,
    g: &Geometry,
    only: Option<&str>,
    of: impl Fn(usize) -> Option<Vec<Ring>>,
) -> BTreeMap<usize, f64> {
    let mut out = BTreeMap::new();
    let mut last: Option<(Drawn, Vec<f64>)> = None;
    for l in p.levels.iter().filter(|l| only.is_none_or(|o| o == l.name)) {
        // a room, and how many rings of it there are
        let mut here: Vec<(usize, usize)> = Vec::new();
        let mut rings: Vec<Ring> = Vec::new();
        for (i, e) in p.numbered_on(&l.name) {
            if let (ElementData::Space(s), Some(_)) = (&e.data, g.items[i].solids.first())
                && !s.massing
                && let Some(all) = of(i)
            {
                here.push((i, all.len()));
                rings.extend(all);
            }
        }
        if here.is_empty() {
            continue;
        }
        let drawn = Drawn::new(p, g, &l.name, rings);
        // storeys are often alike
        if last.as_ref().is_none_or(|x| x.0 != drawn) {
            let built = drawn.built();
            let all = drawn.rooms.iter().map(|v| net(v, &built, &drawn.holes));
            let all = all.collect();
            last = Some((drawn, all));
        }
        let mut all = last.iter().flat_map(|x| x.1.iter().copied());
        for (i, n) in here {
            out.insert(i, all.by_ref().take(n).sum());
        }
    }
    out
}

impl Floor {
    fn new(d: &Drawn) -> Floor {
        let built = d.built();
        let all: Vec<Point2> = built.iter().chain(&d.rooms).flatten().copied().collect();
        let e = extent(&all);
        let at = Point2::new(
            ((e[0] / CELL).floor() - 2.0) * CELL,
            ((e[1] / CELL).floor() - 2.0) * CELL,
        );
        let (nx, ny) = match all.is_empty() {
            true => (0, 0),
            false => (
                ((e[2] - at.x) / CELL).ceil() as usize + 3,
                ((e[3] - at.y) / CELL).ceil() as usize + 3,
            ),
        };
        let mut f = Floor {
            built,
            walls: d.walls.clone(),
            holes: d.holes.clone(),
            at,
            nx,
            ny,
            air: Vec::new(),
        };
        f.breathe();
        f
    }

    fn middle(&self, i: usize, j: usize) -> Point2 {
        Point2::new(
            self.at.x + (i as f64 + 0.5) * CELL,
            self.at.y + (j as f64 + 0.5) * CELL,
        )
    }

    /// The squares a ring can touch.
    fn span(&self, v: &[Point2]) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let e = extent(v);
        let of = |x: Mm, o: Mm, n: usize| (((x - o) / CELL).max(0.0) as usize).min(n);
        (
            of(e[0], self.at.x, self.nx)..of(e[2] + CELL, self.at.x, self.nx),
            of(e[1], self.at.y, self.ny)..of(e[3] + CELL, self.at.y, self.ny),
        )
    }

    fn breathe(&mut self) {
        let (nx, ny) = (self.nx, self.ny);
        let mut shut = vec![false; nx * ny];
        for v in &self.built {
            let (xs, ys) = self.span(v);
            for i in xs {
                for j in ys.clone() {
                    let q = self.middle(i, j);
                    // beside the middle: an edge between two pieces of a wall is in neither
                    let q = Point2::new(q.x + 3.1, q.y + 2.3);
                    if !shut[j * nx + i] && inside(q, v) {
                        shut[j * nx + i] = true;
                    }
                }
            }
        }
        self.air = vec![false; nx * ny];
        if nx == 0 {
            return;
        }
        let mut todo = vec![0usize];
        self.air[0] = true;
        while let Some(k) = todo.pop() {
            let (i, j) = (k % nx, k / nx);
            let mut go = |ok: bool, to: usize| {
                if ok && !shut[to] && !self.air[to] {
                    self.air[to] = true;
                    todo.push(to);
                }
            };
            go(i > 0, k.wrapping_sub(1));
            go(i + 1 < nx, k + 1);
            go(j > 0, k.wrapping_sub(nx));
            go(j + 1 < ny, k + nx);
        }
    }

    /// Whether a point is in the open air.
    fn open(&self, q: Point2) -> bool {
        let (i, j) = ((q.x - self.at.x) / CELL, (q.y - self.at.y) / CELL);
        if i < 0.0 || j < 0.0 || i as usize >= self.nx || j as usize >= self.ny {
            return true;
        }
        self.air[j as usize * self.nx + i as usize]
    }

    /// A room to the faces of the walls that its outline runs in.
    fn clear(&self, room: &[Point2]) -> Ring {
        let n = room.len();
        let e = extent(room);
        let walls: Vec<Ring> = self
            .walls
            .iter()
            .filter(|w| !apart(&extent(w), &e, 0.0))
            .cloned()
            .collect();
        let lines: Vec<(Point2, Point2)> = (0..n)
            .map(|i| {
                let (a, b) = (room[i], room[(i + 1) % n]);
                let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
                let u = Point2::new(-(b.y - a.y) / l, (b.x - a.x) / l);
                let k = ((l / 200.0) as usize).clamp(3, 60);
                let mut deep: Vec<Mm> = (0..k)
                    .map(|j| {
                        let t = (j as f64 + 0.5) / k as f64;
                        let q = Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                        out_of(&walls, q, u)
                    })
                    .collect();
                deep.sort_by(f64::total_cmp);
                let d = deep[k / 2];
                // an inner wall that starts at this edge is not one along it
                let d = if d > REACH { 0.0 } else { d };
                let to = |q: Point2| Point2::new(q.x + u.x * d, q.y + u.y * d);
                (to(a), to(b))
            })
            .collect();
        let mut out = Vec::new();
        for i in 0..n {
            let ((a, b), (c, d)) = (lines[(i + n - 1) % n], lines[i]);
            let (r, s) = (
                Point2::new(b.x - a.x, b.y - a.y),
                Point2::new(d.x - c.x, d.y - c.y),
            );
            let by = r.x * s.y - r.y * s.x;
            let size = r.x.hypotenuse(r.y) * s.x.hypotenuse(s.y);
            if by.abs() < 0.01 * size {
                out.push(b);
                out.push(c);
            } else {
                let t = ((c.x - a.x) * s.y - (c.y - a.y) * s.x) / by;
                out.push(Point2::new(a.x + r.x * t, a.y + r.y * t));
            }
        }
        out
    }
}

/// A room, or a space that is of nobody's home, on one level.
struct Part {
    home: Option<usize>,
    /// Its place in `Project::elements`.
    space: usize,
    clear: Ring,
    extent: Extent,
}

/// The size of every home, in their order.
pub fn measure(p: &Project, g: &Geometry, homes: &[Home]) -> Vec<Size> {
    let mut out: Vec<Size> = homes
        .iter()
        .map(|h| Size {
            rooms: vec![0.0; h.rooms.len()],
            ..Size::default()
        })
        .collect();
    let mut glass: Vec<Seen> = vec![Seen::default(); homes.len()];
    let mut last = None;
    for l in &p.levels {
        let here: Vec<usize> = (0..homes.len())
            .filter(|h| homes[*h].levels.contains(&l.name))
            .collect();
        if here.is_empty() {
            continue;
        }
        let to = (&mut out[..], &mut glass[..]);
        level(p, g, homes, &here, &l.name, to, &mut last);
    }
    skylights(p, g, homes, &mut glass);
    aloft(p, g, homes, &mut glass);
    let highs = highs(p, g, None);
    for ((s, (sides, lights)), h) in out.iter_mut().zip(glass).zip(homes) {
        let counts = h.rooms.iter().zip(&s.rooms).filter(|x| in_net(p, *x.0));
        s.net = counts.map(|x| x.1).sum();
        let counts = h.rooms.iter().zip(&s.rooms).filter(|x| in_net(p, *x.0));
        s.low = counts.filter_map(|(i, a)| Some(a - highs.get(i)?)).sum();
        s.gross += s.rooms.iter().sum::<f64>();
        let all: f64 = sides.values().sum();
        let mut list: Vec<(usize, f64)> = sides.into_iter().filter(|x| x.1 > 0.1 * all).collect();
        list.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        s.lights = lights;
        s.sides = list.iter().map(|(k, a)| (POINTS[*k], *a)).collect();
    }
    out
}

/// Clockwise from north, then the sky.
const POINTS: [&str; 9] = ["n", "ne", "e", "se", "s", "sw", "w", "nw", "up"];
const UP: usize = 8;

fn level(
    p: &Project,
    g: &Geometry,
    homes: &[Home],
    here: &[usize],
    name: &str,
    (out, glass): (&mut [Size], &mut [Seen]),
    last: &mut Option<Last>,
) {
    let outline = |i: usize| g.items[i].solids.first().map(ring);
    let mut mine: Vec<(usize, usize, usize, Ring)> = Vec::new();
    for &h in here {
        for (k, &i) in homes[h].rooms.iter().enumerate() {
            if let (true, Some(v)) = (p.elements[i].level == name, outline(i)) {
                mine.push((h, k, i, v));
            }
        }
        for &i in homes[h]
            .open
            .iter()
            .filter(|i| p.elements[**i].level == name)
        {
            if let Some(v) = outline(i) {
                out[h].open += shared(&v, &v) / 1e6;
            }
        }
    }
    let rings: Vec<Ring> = mine.iter().map(|x| x.3.clone()).collect();
    let drawn = Drawn::new(p, g, name, rings);
    let last = match last {
        Some(l) if l.drawn == drawn => l,
        l => l.insert(Last {
            floor: Rc::new(Floor::new(&drawn)),
            drawn,
            shares: None,
        }),
    };
    let f = last.floor.clone();
    let mut parts: Vec<Part> = Vec::new();
    for (h, k, i, v) in &mine {
        out[*h].rooms[*k] = net(v, &f.built, &f.holes);
        let clear = f.clear(v);
        parts.push(Part {
            home: Some(*h),
            space: *i,
            extent: extent(&clear),
            clear,
        });
    }
    // everybody else on the level
    let owned: Vec<usize> = mine.iter().map(|x| x.2).collect();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        if e.level != name || s.massing || owned.contains(&i) {
            continue;
        }
        let Some(v) = outline(i) else { continue };
        // the outline of a home that has its rooms, and what is open to the air, share nothing
        let whole = mine.iter().any(|m| inside(crate::centre(&m.3), &v));
        if whole || bimowl_core::model::room_group(&s.usage) == Some("out") {
            continue;
        }
        let clear = f.clear(&v);
        parts.push(Part {
            home: None,
            space: i,
            extent: extent(&clear),
            clear,
        });
    }
    let mut order: Vec<usize> = Vec::new();
    let whose = parts.iter().map(|x| {
        x.home.map(|h| {
            order.iter().position(|o| *o == h).unwrap_or_else(|| {
                order.push(h);
                order.len() - 1
            })
        })
    });
    let whose: Vec<Option<usize>> = whose.collect();
    let same = last.shares.as_ref().is_some_and(|(w, rings, _)| {
        *w == whose && rings.iter().eq(parts.iter().map(|x| &x.clear))
    });
    if !same {
        let rings = parts.iter().map(|x| x.clear.clone()).collect();
        last.shares = Some((whose, rings, walls(&f, &parts)));
    }
    for (k, area) in last.shares.iter().flat_map(|x| &x.2) {
        if let Some(h) = parts[*k].home {
            out[h].gross += area;
        }
    }
    balconies(p, g, name, &parts, out);
    looks(p, g, name, (&f, &parts), glass);
}

/// An outline and its owner, a number from 0.
pub type Owned = (usize, Vec<Point2>);

/// Gross area of owners on a level, in m2, as in the size of a home: walls between two of them are
/// halved, those to the open air counted whole. What lies in the outline of a larger one, such as a core
/// in a car park or a shaft in a room, is taken off that. The levels before are kept: storeys are often alike.
#[derive(Default)]
pub struct Shared {
    known: Vec<(Drawn, Vec<usize>, Vec<f64>)>,
}

impl Shared {
    pub fn on(&mut self, p: &Project, g: &Geometry, level: &str, all: Vec<Owned>) -> Vec<f64> {
        let whose: Vec<usize> = all.iter().map(|x| x.0).collect();
        let mut drawn = Drawn::new(p, g, level, all.into_iter().map(|x| x.1).collect());
        // a hole that is somebody's comes off as theirs
        let rooms = &drawn.rooms;
        let own = |h: &Ring| rooms.iter().any(|r| shared(r, h) > 0.5 * shared(r, r));
        drawn.holes.retain(|h| !own(h));
        if let Some(x) = self.known.iter().find(|x| x.1 == whose && x.0 == drawn) {
            return x.2.clone();
        }
        let f = Floor::new(&drawn);
        let sizes: Vec<f64> = drawn.rooms.iter().map(|r| shared(r, r)).collect();
        // the larger outlines that each lies in, the smallest first, and how much of it
        let mut order: Vec<usize> = (0..sizes.len()).collect();
        order.sort_by(|a, b| sizes[*b].total_cmp(&sizes[*a]).then(a.cmp(b)));
        let mut round: Vec<Vec<(usize, f64)>> = vec![Vec::new(); sizes.len()];
        let mut deep = vec![0usize; sizes.len()];
        for (n, &i) in order.iter().enumerate() {
            let (r, mut left) = (&drawn.rooms[i], 1.0f64);
            let e = extent(r);
            for &k in order[..n].iter().rev().filter(|k| whose[**k] != whose[i]) {
                let other = &drawn.rooms[k];
                if apart(&extent(other), &e, 0.0) {
                    continue;
                }
                let part = (shared(r, other) / sizes[i].max(1.0)).min(left);
                if part > 0.02 {
                    round[i].push((k, part));
                    left -= part;
                    deep[i] = deep[i].max(deep[k] + 1);
                }
            }
        }
        let mut each = vec![0.0; sizes.len()];
        for n in 0..=deep.iter().copied().max().unwrap_or(0) {
            let here: Vec<usize> = (0..sizes.len()).filter(|i| deep[*i] == n).collect();
            let part = |i: &usize| {
                let clear = f.clear(&drawn.rooms[*i]);
                Part {
                    home: Some(whose[*i]),
                    space: *i,
                    extent: extent(&clear),
                    clear,
                }
            };
            let parts: Vec<Part> = here.iter().map(part).collect();
            for i in &here {
                each[*i] = net(&drawn.rooms[*i], &f.built, &f.holes);
            }
            for (k, area) in walls(&f, &parts) {
                each[parts[k].space] += area;
            }
        }
        let mut out = vec![0.0; whose.iter().map(|x| x + 1).max().unwrap_or(0)];
        for (i, a) in each.iter().enumerate() {
            out[whose[i]] += a;
            for (k, part) in &round[i] {
                out[whose[*k]] -= a * part;
            }
        }
        self.known.push((drawn, whose, out.clone()));
        out
    }
}

/// Whether a counter-clockwise ring turns left at every corner.
fn convex(v: &[Point2]) -> bool {
    let n = v.len();
    (0..n).all(|i| {
        let (a, b, c) = (v[i], v[(i + 1) % n], v[(i + 2) % n]);
        (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x) > -1.0
    })
}

/// A curved wall, out along one face and back along the other, as quads.
fn strips(v: Ring) -> Vec<Ring> {
    let n = v.len();
    if n < 6 || n % 2 != 0 || convex(&v) {
        return vec![v];
    }
    let area = |v: &[Point2]| shared(v, v);
    // the end of the wall may lie between any two corners
    for turn in [0, 1, n - 1] {
        let at = |i: usize| v[(i + turn) % n];
        let quad = |i: usize| vec![at(i), at(i + 1), at(n - 2 - i), at(n - 1 - i)];
        let all: Vec<Ring> = (0..n / 2 - 1).map(quad).collect();
        let sum: f64 = all.iter().map(|q| area(q)).sum();
        if all.iter().all(|q| convex(q)) && (sum - area(&v)).abs() < 1e-6 * sum {
            return all;
        }
    }
    vec![v]
}

/// What is left of a ring without the convex ones among `off`.
fn less<'a>(v: &Ring, off: impl Iterator<Item = &'a Ring>) -> Vec<Ring> {
    let mut left = vec![v.clone()];
    if convex(v) {
        for b in off.filter(|b| convex(b) && !apart(&extent(b), &extent(v), 0.0)) {
            left = left.iter().flat_map(|x| without(x, b)).collect();
        }
    }
    left
}

/// The nearest part to a point and its distance, for the parts that `of` takes.
fn closest(parts: &[&Part], q: Point2, of: impl Fn(&Part) -> bool) -> Option<(usize, Mm, Point2)> {
    let mut best: Option<(usize, Mm, Point2)> = None;
    for (k, x) in parts.iter().enumerate().filter(|(_, x)| of(x)) {
        let (d, on) = nearest(q, &x.clear);
        if best.is_none_or(|b| d < b.1) {
            best = Some((k, d, on));
        }
    }
    best
}

/// Shares the walls out: m² for the home of a part.
fn walls(f: &Floor, parts: &[Part]) -> Vec<(usize, f64)> {
    let mut out = Vec::new();
    for v in &f.built {
        let e = extent(v);
        let (at, near): (Vec<usize>, Vec<&Part>) = (parts.iter().enumerate())
            .filter(|(_, x)| !apart(&x.extent, &e, REACH))
            .unzip();
        if !near.iter().any(|x| x.home.is_some()) {
            continue;
        }
        let around: Vec<Ring> = f
            .built
            .iter()
            .filter(|b| !apart(&extent(b), &e, REACH))
            .cloned()
            .collect();
        let (xs, ys) = f.span(v);
        for i in xs {
            for j in ys.clone() {
                let q = f.middle(i, j);
                // a long wall at an angle: most of the squares round it are nowhere near
                if nearest(q, v).0 > CELL {
                    continue;
                }
                let h = CELL / 2.0;
                let square = [
                    Point2::new(q.x - h, q.y - h),
                    Point2::new(q.x + h, q.y - h),
                    Point2::new(q.x + h, q.y + h),
                    Point2::new(q.x - h, q.y + h),
                ];
                let area = shared(v, &square);
                if area < 1e-6 {
                    continue;
                }
                let Some((k, d, on)) = closest(&near, q, |x| x.home.is_some()) else {
                    continue;
                };
                let Some(own) = near[k].home.filter(|_| d < REACH) else {
                    continue;
                };
                let mut other =
                    closest(&near, q, |x| x.home != Some(own)).map_or(f64::MAX, |x| x.1);
                // what lies beyond the wall: a shaft or a hall without a name counts as a neighbour
                if d > 0.0 {
                    let u = Point2::new((q.x - on.x) / d, (q.y - on.y) / d);
                    // beside the middle: an edge between two pieces of a wall is in neither
                    let q = Point2::new(q.x + 3.1, q.y + 2.3);
                    let t = out_of(&around, q, u);
                    let beyond = Point2::new(q.x + u.x * (t + PAST), q.y + u.y * (t + PAST));
                    let room = near.iter().any(|x| inside(beyond, &x.clear));
                    let solid = around.iter().any(|b| inside(beyond, b));
                    if t < REACH && !room && !solid && !f.open(beyond) {
                        other = other.min(t);
                    }
                }
                let part =
                    |mine: Mm, theirs: Mm| (0.5 + (theirs - mine) / (2.0 * CELL)).clamp(0.0, 1.0);
                out.push((at[k], area * part(d, other) / 1e6));
                // the rest of a square on the middle line is another home's
                if let Some((k, d2, _)) = closest(&near, q, |x| x.home.is_some_and(|h| h != own)) {
                    out.push((at[k], area * part(d2, d) / 1e6));
                }
            }
        }
    }
    out
}

/// Balcony slabs go to the home behind them.
fn balconies(p: &Project, g: &Geometry, name: &str, parts: &[Part], out: &mut [Size]) {
    for (e, it) in p.elements.iter().zip(&g.items) {
        let ElementData::Slab(s) = &e.data else {
            continue;
        };
        if !s.balcony || e.level != name {
            continue;
        }
        let Some(v) = it.solids.first().map(ring) else {
            continue;
        };
        let near = |x: &&Part| {
            let one = |q: &Point2| nearest(*q, &x.clear).0;
            let other = |q: &Point2| nearest(*q, &v).0;
            let a = v.iter().map(one).fold(f64::MAX, f64::min);
            x.clear.iter().map(other).fold(a, f64::min)
        };
        let best = parts
            .iter()
            .filter(|x| x.home.is_some())
            .map(|x| (near(&x), x.home))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((d, Some(h))) = best
            && d < REACH
        {
            out[h].open += it
                .solids
                .iter()
                .map(ring)
                .map(|v| shared(&v, &v))
                .sum::<f64>()
                / 1e6;
        }
    }
}

/// Windows, outer doors and glass walls by where they look to.
fn looks(p: &Project, g: &Geometry, name: &str, (f, parts): (&Floor, &[Part]), glass: &mut [Seen]) {
    let north = p.site.place.map_or(0.0, |x| x.north);
    let near: Vec<&Part> = parts.iter().collect();
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        let clear = match e.kind() {
            Kind::Window | Kind::Door => true,
            Kind::Wall => it.material == "glass" && !p.types.screen(&e.data),
            _ => false,
        };
        if !clear || e.level != name || in_dormer(p, e) {
            continue;
        }
        let panes = crate::sun::clear(p, e, &it.material);
        for s in &it.solids {
            let v = ring(s);
            if v.len() != 4 {
                continue;
            }
            let d = |i: usize| (v[i].x - v[(i + 1) % 4].x).hypotenuse(v[i].y - v[(i + 1) % 4].y);
            let k = if d(0) >= d(1) { 0 } else { 1 };
            let half = |a: Point2, b: Point2| Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            // along its middle, a piece a metre
            let (a, b) = (half(v[k], v[(k + 3) % 4]), half(v[k + 1], v[k + 2]));
            let n = (d(k) / 1000.0).ceil().max(1.0) as usize;
            let area = d(k) * (s.z1 - s.z0) / 1e6 / n as f64;
            for j in 0..n {
                let t = (j as f64 + 0.5) / n as f64;
                let q = Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                // that of a room of nobody's is not the next room's
                let Some((x, far, on)) = closest(&near, q, |_| true) else {
                    continue;
                };
                if !(1.0..REACH).contains(&far) {
                    continue;
                }
                let u = Point2::new((q.x - on.x) / far, (q.y - on.y) / far);
                let t = out_of(&f.built, q, u);
                let beyond = Point2::new(q.x + u.x * (t + PAST), q.y + u.y * (t + PAST));
                if near[x].home.is_none() || !f.open(beyond) {
                    continue;
                }
                let turn = u.x.arctangent2(u.y).to_degrees() - north;
                let point = (turn / 45.0).round().rem_euclid(8.0) as usize % 8;
                if let Some(h) = near[x].home {
                    *glass[h].0.entry(point).or_default() += area;
                    glass[h].1.push(Light {
                        room: near[x].space,
                        at: on,
                        out: u,
                        up: 0.0,
                        z0: s.z0,
                        z1: s.z1,
                        glass: panes,
                        wide: d(k) / n as f64,
                        item: i,
                        whole: d(k),
                        deep: 2.0 * far,
                    });
                }
            }
        }
    }
}

/// Skylights belong to the room they are over, where no floor is between.
fn skylights(p: &Project, g: &Geometry, homes: &[Home], glass: &mut [Seen]) {
    for (i, it) in g.items.iter().enumerate() {
        let (Kind::Window, Some(pane)) = (it.kind, &it.pitched) else {
            continue;
        };
        let (Some(face), Some(at)) = (pane.faces.first(), middle(&pane.plan)) else {
            continue;
        };
        let Some(room) = under(p, g, at, face.bottom(at)) else {
            continue;
        };
        let Some(h) = homes.iter().position(|h| h.rooms.contains(&room)) else {
            continue;
        };
        let steep = face.climb.x.hypotenuse(face.climb.y).hypotenuse(1.0);
        let area = pane.plan.area() * steep;
        *glass[h].0.entry(UP).or_default() += area / 1e6;
        glass[h].1.push(Light {
            room,
            at,
            out: Point2::new(-face.climb.x / steep, -face.climb.y / steep),
            up: 1.0 / steep,
            z0: face.bottom(at),
            z1: face.top(at),
            glass: crate::sun::clear(p, &p.elements[i], &it.material),
            wide: area.sqrt(),
            item: i,
            whole: area.sqrt(),
            deep: 0.0,
        });
    }
}

/// The wall a window or door is in.
fn host<'a>(p: &'a Project, e: &'a Element) -> Option<&'a Wall> {
    let name = match &e.data {
        ElementData::Window(w) if w.lies.is_none() => &w.wall,
        ElementData::Door(d) => &d.wall,
        _ => return None,
    };
    p.elements_on(&e.level).find_map(|x| match &x.data {
        ElementData::Wall(w) if x.name == *name => Some(w),
        _ => None,
    })
}

fn in_dormer(p: &Project, e: &Element) -> bool {
    matches!(e.kind(), Kind::Window) && host(p, e).is_some_and(|w| w.dormer.is_some())
}

/// Windows of a room under a slope that are not in the walls of its own level: those of dormers,
/// and of gables on the level of the roof.
fn aloft(p: &Project, g: &Geometry, homes: &[Home], glass: &mut [Seen]) {
    let lofts: Vec<usize> = (0..g.items.len())
        .filter(|i| !g.items[*i].loft.is_empty())
        .collect();
    if lofts.is_empty() {
        return;
    }
    let north = p.site.place.map_or(0.0, |x| x.north);
    let holds = |i: usize, q: Point2, z: Mm| {
        let (it, mut all) = (&g.items[i], g.items[i].loft.iter());
        it.solids[0].z0 < z && all.any(|f| f.top(q) > z && inside(q, &f.ring))
    };
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        let Some((wall, s)) = host(p, e).zip(it.solids.first()) else {
            continue;
        };
        let own = |i: &&usize| p.elements[**i].level != e.level || wall.dormer.is_some();
        let v = ring(s);
        let thick = p
            .types
            .wall
            .get(&wall.wall_type)
            .map_or(0.0, |t| t.thickness);
        let (Some(track), 4) = (p.wall_track(&wall.path), v.len()) else {
            continue;
        };
        let n = v.len() as f64;
        let sum = |f: fn(&Point2) -> Mm| v.iter().map(f).sum::<Mm>() / n;
        let mid = Point2::new(sum(|q| q.x), sum(|q| q.y));
        let z = f64::midpoint(s.z0, s.z1);
        let (at, along) = track.at(track.local(mid).0, 0.0);
        let wide = |q: &Point2| (q.x - mid.x) * along.x + (q.y - mid.y) * along.y;
        let wide = 2.0 * v.iter().map(wide).fold(0.0, Mm::max);
        for u in [
            Point2::new(along.y, -along.x),
            Point2::new(-along.y, along.x),
        ] {
            let by = |far: Mm| Point2::new(at.x + u.x * far, at.y + u.y * far);
            let past = thick / 2.0 + PAST;
            // beside the middle: a ridge there is the edge of two pieces
            let beside = |far: Mm| {
                let q = by(far);
                Point2::new(q.x + along.x * 7.3, q.y + along.y * 7.3)
            };
            let room = lofts
                .iter()
                .filter(own)
                .find(|i| holds(**i, beside(-past), z));
            let Some(&room) = room else { continue };
            if lofts.iter().any(|i| holds(*i, beside(past), z)) {
                continue;
            }
            let Some(h) = homes.iter().position(|h| h.rooms.contains(&room)) else {
                continue;
            };
            let point = ((u.x.arctangent2(u.y).to_degrees() - north) / 45.0).round();
            let point = point.rem_euclid(8.0) as usize % 8;
            *glass[h].0.entry(point).or_default() += wide * (s.z1 - s.z0) / 1e6;
            // a piece a metre
            let n = (wide / 1000.0).ceil().max(1.0) as usize;
            for j in 0..n {
                let t = ((j as f64 + 0.5) / n as f64 - 0.5) * wide;
                let q = by(-thick / 2.0);
                glass[h].1.push(Light {
                    room,
                    at: Point2::new(q.x + along.x * t, q.y + along.y * t),
                    out: u,
                    up: 0.0,
                    z0: s.z0,
                    z1: s.z1,
                    glass: crate::sun::clear(p, e, &it.material),
                    wide: wide / n as f64,
                    item: i,
                    whole: wide,
                    deep: thick,
                });
            }
        }
    }
}

fn middle(v: &Profile) -> Option<Point2> {
    let Profile::Polygon { outer, .. } = v else {
        return None;
    };
    let n = outer.len() as f64;
    let sum = |f: fn(&Point2) -> Mm| outer.iter().map(f).sum::<Mm>() / n;
    Some(Point2::new(sum(|q| q.x), sum(|q| q.y)))
}

/// The highest room below `z` at a place, as a place in `Project::elements`; `None` if a floor
/// without a room is in between.
pub fn under(p: &Project, g: &Geometry, at: Point2, z: Mm) -> Option<usize> {
    let over = |v: &Profile| match v {
        Profile::Polygon { outer, holes } => {
            inside(at, outer) && !holes.iter().any(|h| inside(at, h))
        }
        Profile::Circle { .. } => false,
    };
    let foot = |i: usize| p.level(&p.elements[i].level).map(|l| l.elevation);
    let on = |i: &usize| g.items[*i].solids.iter().any(|s| over(&s.profile));
    let all = |k: Kind| (0..p.elements.len()).filter(move |i| p.elements[*i].kind() == k);
    let rooms = all(Kind::Space).filter(|i| foot(*i).is_some_and(|f| f < z) && on(i));
    let room = rooms.max_by(|a, b| {
        foot(*a)
            .partial_cmp(&foot(*b))
            .unwrap_or(std::cmp::Ordering::Equal)
    })?;
    let floor = foot(room)?;
    let between = |s: &Prism| s.z0 > floor + HEAD && s.z1 < z && over(&s.profile);
    let shut = all(Kind::Slab).any(|i| g.items[i].solids.iter().any(between));
    (!shut).then_some(room)
}
