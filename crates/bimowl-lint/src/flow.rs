// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Persons on their way out: how many of each level go to which exit, whether its exits are wide enough
//! for them, how many there are and how far apart, and who goes where when one is lost.
//!
//! On a level with doors to the outside these are the exits; elsewhere the stairs towards the ground
//! are. People stand evenly in their rooms and take the nearest. Widths are those of door types and stairs as written. No smoke, no
//! speed of people, no word on whether a stair is protected: a count for an early plan (D-009).

use crate::access::{OUT, Raster, SHUT, paint};
use crate::ways::{Exit, Walked, foots, walk};
use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Mm, Point2, Project};
use bimowl_geom::Geometry;

/// People go in files of this width.
pub const FILE: Mm = 500.0;
/// The farthest place of a room is taken this far from its walls.
const OFF: Mm = 400.0;
/// Shorter stretches of a corridor are no dead end.
const SOME: Mm = 2000.0;
/// Places along a corridor are shut at this distance.
const TRY: Mm = 500.0;
/// A corridor is at most twice as wide.
const WIDE: Mm = 4000.0;
/// An exit for other programs goes so far over the first steps or past the door,
const DEEP: Mm = 900.0;
/// and begins so far before the steps.
const DROP: Mm = 100.0;
/// Ends of corridors looked at on a level, the longest first.
const TRIED: usize = 30;

/// One exit of a level.
#[derive(Debug, Clone, PartialEq)]
pub struct Out {
    /// The door or stair, as a place in `Project::elements`.
    pub element: usize,
    pub width: Mm,
    /// Persons for whom it is the nearest.
    pub takes: f64,
    /// Persons it can take by the rules, if one says so.
    pub carries: Option<f64>,
    pub at: Point2,
    /// A door whose leaf opens against those who leave.
    pub against: bool,
}

/// The way out from the farthest place of a room.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    pub room: usize,
    /// From there to the exit.
    pub points: Vec<Point2>,
    pub far: Mm,
    /// In [`Floor::outs`].
    pub to: usize,
    pub persons: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    pub level: String,
    /// By the `people` lines.
    pub persons: f64,
    /// Uses of rooms no line counts.
    pub uncounted: Vec<String>,
    /// Persons that no way leads out from.
    pub lost: f64,
    pub outs: Vec<Out>,
    /// What each other exit takes when one is gone: for each of `outs` the most any takes without it.
    pub without: Vec<f64>,
    /// The two exits farthest from each other, straight, and the diagonal of the corridors (without any,
    /// of the rooms).
    pub apart: Option<(Mm, Mm)>,
    /// The longest stretch in a corridor where one can walk but one way, and the place at its end; only
    /// where there are two exits or more.
    pub dead: Option<(Mm, Point2, usize)>,
    pub paths: Vec<Path>,
    /// Whether its exits are doors to the outside.
    pub ground: bool,
}

/// Doors to the outside with a cell of the ground before them.
fn doors(p: &Project, level: &str, r: &Raster) -> Vec<(usize, Mm, Exit)> {
    let mut out = Vec::new();
    for (i, e) in p.numbered_on(level) {
        let ElementData::Door(d) = &e.data else {
            continue;
        };
        if p.hatch(e) {
            continue;
        }
        let host = p.numbered_on(level).find(|(_, w)| w.name == d.wall);
        let Some((ElementData::Wall(w), t)) = host
            .map(|(_, w)| &w.data)
            .zip(p.types.door.get(&d.door_type))
        else {
            continue;
        };
        let (Some(line), Some(wall)) = (p.wall_track(&w.path), p.types.wall.get(&w.wall_type))
        else {
            continue;
        };
        let off = wall.thickness / 2.0 + r.cell * 2.0;
        let side = |by: Mm| {
            let q = line.at(d.at + t.width / 2.0, by * off).0;
            r.at(q).filter(|c| r.v[*c] != SHUT)
        };
        let is_out = |c: Option<usize>| c.is_some_and(|c| r.v[c] == OUT);
        let (a, b) = (side(1.0), side(-1.0));
        let cell = match (is_out(a), is_out(b)) {
            (true, false) => a,
            (false, true) => b,
            _ => continue,
        };
        out.push((
            i,
            t.width,
            Exit {
                name: e.name.clone(),
                cells: cell.into_iter().collect(),
            },
        ));
    }
    out
}

/// Where one can walk on a level, as the numbers of this file have it, for programs that go on from here.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// Rectangles that fill it: x0, y0, x1, y1.
    pub open: Vec<[Mm; 4]>,
    /// The place of each of [`Floor::outs`]: who stands on it has left.
    pub outs: Vec<[Point2; 4]>,
}

pub fn plan(p: &Project, g: &Geometry, f: &Floor) -> Option<Plan> {
    let l = p.levels.iter().find(|l| l.name == f.level)?;
    let ids: Vec<usize> = f.paths.iter().map(|w| w.room).collect();
    let rooms: Vec<usize> = (p.numbered_on(&l.name))
        .filter(|(i, e)| match &e.data {
            ElementData::Space(s) => !s.massing && !g.items[*i].solids.is_empty(),
            _ => ids.contains(i),
        })
        .map(|r| r.0)
        .collect();
    let r = paint(p, g, &l.name, l.elevation, &rooms, true)?;
    // runs of a row, and rows of the same runs together
    let mut open: Vec<[Mm; 4]> = Vec::new();
    let half = r.cell / 2.0;
    let mut below: Vec<(usize, usize, usize)> = Vec::new();
    for j in 0..r.ny {
        let row = j * r.nx;
        let free = |i: usize| !matches!(r.v[row + i], SHUT | OUT);
        let mut here = Vec::new();
        let mut i = 0;
        while i < r.nx {
            if !free(i) {
                i += 1;
                continue;
            }
            let from = i;
            while i < r.nx && free(i) {
                i += 1;
            }
            let (a, b) = (r.middle(row + from), r.middle(row + i - 1));
            match below.iter().find(|x| x.0 == from && x.1 == i) {
                Some(x) => {
                    open[x.2][3] = b.y + half;
                    here.push(*x);
                }
                None => {
                    here.push((from, i, open.len()));
                    open.push([a.x - half, a.y - half, b.x + half, b.y + half]);
                }
            }
        }
        below = here;
    }
    let place = |o: &Out| -> Option<[Point2; 4]> {
        match &p.elements[o.element].data {
            ElementData::Stair(s) => {
                let e = &p.elements[o.element];
                let walk = p.climb(&e.level, s)?.walk;
                let n = walk.len();
                let (a, b) = match e.level == l.name {
                    true => (walk[0], walk[1]),
                    false => (walk[n - 1], walk[n - 2]),
                };
                let long = far(a, b).max(1e-9);
                let u = Point2::new((a.x - b.x) / long, (a.y - b.y) / long);
                let at =
                    |x: Mm, v: Mm| Point2::new(a.x + u.x * x - u.y * v, a.y + u.y * x + u.x * v);
                let w = s.width / 2.0;
                Some([at(-DEEP, -w), at(DROP, -w), at(DROP, w), at(-DEEP, w)])
            }
            ElementData::Door(d) => {
                let host = p.numbered_on(&l.name).find(|(_, w)| w.name == d.wall)?.1;
                let ElementData::Wall(w) = &host.data else {
                    return None;
                };
                let line = p.wall_track(&w.path)?;
                let half = p.types.wall.get(&w.wall_type)?.thickness / 2.0;
                let at = |x: Mm, v: Mm| line.at(d.at + x, v).0;
                let near = |v: Mm| far(at(o.width / 2.0, v), o.at);
                let side = if near(half) < near(-half) { 1.0 } else { -1.0 };
                let v = side * (half + DEEP);
                Some([at(0.0, 0.0), at(o.width, 0.0), at(o.width, v), at(0.0, v)])
            }
            _ => None,
        }
    };
    let outs = f.outs.iter().map(place).collect::<Option<Vec<_>>>()?;
    Some(Plan { open, outs })
}

/// Uses of the rooms of a level.
pub fn uses<'a>(p: &'a Project, level: &str) -> Vec<&'a str> {
    let all = p.numbered_on(level).filter_map(|(_, e)| match &e.data {
        ElementData::Space(s) => Some(s.usage.as_str()),
        _ => None,
    });
    all.collect()
}

/// A rule for exits by what it is of, for the uses of a level: the strictest of those that name one of
/// them, else that for all.
pub fn rule(p: &Project, of: &str, uses: &[&str], persons: f64) -> Option<(f64, String)> {
    let least = matches!(of, "count" | "apart" | "protected");
    let pick = |own: bool| {
        let all = p.exits.iter().filter(|x| x.of == of && persons >= x.from);
        let all = all.filter(|x| match own {
            true => x.uses.iter().any(|u| uses.contains(&u.as_str())),
            false => x.uses.is_empty(),
        });
        all.reduce(|a, b| match (a.value < b.value) == least {
            true => b,
            false => a,
        })
    };
    let x = pick(true).or_else(|| pick(false))?;
    let usage = x.uses.iter().find(|u| uses.contains(&u.as_str()));
    Some((x.value, p.by(&x.measure(), usage.map_or("", |u| u))))
}

fn far(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).hypotenuse(a.y - b.y)
}

type Seen = (Raster, Vec<Vec<usize>>, Vec<Vec<Walked>>);

/// The way from the farthest place of a room, 400 mm off its walls where it is wide enough, to its
/// nearest exit.
fn path(
    r: &Raster,
    ways: &[Vec<Walked>],
    cells: &mut [usize],
    (room, persons): (usize, Option<f64>),
) -> Option<Path> {
    let near = |c: usize| {
        let all = ways.iter().enumerate().map(|(k, w)| (k, w[c].far));
        all.min_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|x| x.1 < Mm::MAX)
    };
    let order = |c: &usize| near(*c).map_or(-1.0, |x| x.1);
    cells.sort_by(|a, b| order(b).total_cmp(&order(a)).then(a.cmp(b)));
    let reached = || cells.iter().copied().filter(|c| near(*c).is_some());
    let from = reached().find(|c| r.clear(*c, OFF)).or(reached().next())?;
    let (to, far) = near(from)?;
    let mut points = vec![r.middle(from)];
    let mut c = from;
    while ways[to][c].by != c {
        c = ways[to][c].by;
        points.push(r.middle(c));
    }
    Some(Path {
        room,
        points,
        far,
        to,
        persons,
    })
}

/// How far one goes in a corridor before there is a choice: places along the way to the nearest exit
/// are shut one after the other, from wall to wall, until one still gets to an exit. Half of what the
/// ways to two exits are longer together than from the one to the other is the most it can be, so that
/// few places have to be tried.
fn dead(
    r: &Raster,
    ways: &[Vec<Walked>],
    lines: &[Vec<usize>],
    cells: &[usize],
) -> Option<(Mm, Point2)> {
    let mut pairs = Vec::new();
    for (a, way) in ways.iter().enumerate() {
        for (b, line) in lines.iter().enumerate().skip(a + 1) {
            let between = line.iter().map(|c| way[*c].far).fold(Mm::MAX, Mm::min);
            if between < Mm::MAX {
                pairs.push((a, b, between));
            }
        }
    }
    let most = |c: usize| {
        let all = pairs.iter().filter_map(|(a, b, l)| {
            let (x, y) = (ways[*a][c].far, ways[*b][c].far);
            (x < Mm::MAX && y < Mm::MAX).then(|| (x + y - l) / 2.0)
        });
        all.reduce(Mm::min)
    };
    let every = (1000.0 / r.cell).round().max(1.0) as usize;
    let some = |c: &&usize| (*c % r.nx).is_multiple_of(every) && (*c / r.nx).is_multiple_of(every);
    let mut all: Vec<(Mm, usize)> = (cells.iter().filter(some))
        .filter_map(|c| Some((most(*c).filter(|m| *m > SOME)?, *c)))
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut best: Option<(Mm, usize)> = None;
    for (bound, c) in all.into_iter().take(TRIED) {
        if best.is_some_and(|b| b.0 >= bound) {
            break;
        }
        let far = alone(r, ways, lines, c);
        if far > SOME && best.is_none_or(|b| far > b.0) {
            best = Some((far, c));
        }
    }
    best.map(|(far, c)| (far, r.middle(c)))
}

/// How far from a cell every way to an exit is one and the same.
fn alone(r: &Raster, ways: &[Vec<Walked>], lines: &[Vec<usize>], from: usize) -> Mm {
    let Some(way) = ways
        .iter()
        .min_by(|a, b| a[from].far.total_cmp(&b[from].far))
    else {
        return 0.0;
    };
    let mut points = vec![r.middle(from)];
    let mut c = from;
    while way[c].by != c {
        c = way[c].by;
        points.push(r.middle(c));
    }
    let (mut gone, mut held) = (0.0, 0.0);
    for w in points.windows(2) {
        let l = far(w[0], w[1]);
        let d = Point2::new(
            (w[1].x - w[0].x) / l.max(1e-9),
            (w[1].y - w[0].y) / l.max(1e-9),
        );
        let n = (l / TRY).ceil() as usize;
        for k in 1..=n {
            let u = l * k as f64 / n as f64;
            if gone + u < 2.0 * TRY {
                continue;
            }
            let on = Point2::new(w[0].x + d.x * u, w[0].y + d.y * u);
            if !cut(r, lines, from, on, d) {
                return held;
            }
            held = gone + u;
        }
        gone += l;
    }
    held
}

/// Whether nobody gets from a cell to an exit when the way is shut square to `d` at a place.
fn cut(r: &Raster, lines: &[Vec<usize>], from: usize, on: Point2, d: Point2) -> bool {
    let mut shut = vec![false; r.v.len()];
    for side in [1.0, -1.0] {
        let mut v = 0.0;
        loop {
            let q = Point2::new(on.x - d.y * v * side, on.y + d.x * v * side);
            match r.at(q) {
                Some(c) if r.v[c] != SHUT => {
                    // two cells thick, that none slips through a corner
                    for by in [0.0, 1.0] {
                        let q = Point2::new(q.x + d.x * r.cell * by, q.y + d.y * r.cell * by);
                        if let Some(c) = r.at(q) {
                            shut[c] = true;
                        }
                    }
                }
                _ => break,
            }
            v += r.cell / 2.0;
            if v > WIDE {
                return false; // no corridor there but a hall
            }
        }
    }
    if shut[from] {
        return true;
    }
    let mut todo = vec![from];
    shut[from] = true;
    while let Some(c) = todo.pop() {
        if lines.iter().any(|l| l.contains(&c)) {
            return false;
        }
        let (x, y) = (c % r.nx, c / r.nx);
        let next = [
            (x > 0).then(|| c - 1),
            (x + 1 < r.nx).then(|| c + 1),
            (y > 0).then(|| c - r.nx),
            (y + 1 < r.ny).then(|| c + r.nx),
        ];
        for t in next.into_iter().flatten() {
            if !shut[t] && r.v[t] != SHUT {
                shut[t] = true;
                todo.push(t);
            }
        }
    }
    true
}

/// Whether a leaf of a door to the outside turns into the building.
fn against(p: &Project, g: &Geometry, door: usize, r: &Raster) -> bool {
    let ElementData::Door(d) = &p.elements[door].data else {
        return false;
    };
    let turns = bimowl_geom::doors::leaves(&p.types, d, &g.items[door]);
    turns.iter().any(|l| {
        let at = |v: Mm| {
            let x = l.hinge.x + l.shut.x * l.width / 2.0 + l.open.x * v;
            r.at(Point2::new(
                x,
                l.hinge.y + l.shut.y * l.width / 2.0 + l.open.y * v,
            ))
        };
        at(l.width).is_some_and(|c| r.v[c] != OUT)
    })
}

/// One level alone.
pub fn floor(p: &Project, g: &Geometry, level: &str) -> Option<Floor> {
    some(p, g, Some(level)).pop()
}

pub fn floors(p: &Project, g: &Geometry) -> Vec<Floor> {
    some(p, g, None)
}

fn some(p: &Project, g: &Geometry, only: Option<&str>) -> Vec<Floor> {
    let ground = p.ground().map_or(0.0, |l| l.elevation);
    let mut all = Vec::new();
    let mut last: Option<Seen> = None;
    for l in (p.levels.iter()).filter(|l| only.is_none_or(|o| l.name == o)) {
        let rooms: Vec<(usize, &str)> = (p.numbered_on(&l.name))
            .filter_map(|(i, e)| match &e.data {
                ElementData::Space(s) if !s.massing && !g.items[i].solids.is_empty() => {
                    Some((i, s.usage.as_str()))
                }
                _ => None,
            })
            .collect();
        let ids: Vec<usize> = rooms.iter().map(|r| r.0).collect();
        let Some(r) = paint(p, g, &l.name, l.elevation, &ids, true).filter(|_| !ids.is_empty())
        else {
            continue;
        };
        let mut exits = doors(p, &l.name, &r);
        let outside = !exits.is_empty();
        if !outside {
            for (i, e) in p.elements.iter().enumerate() {
                let ElementData::Stair(s) = &e.data else {
                    continue;
                };
                let down = s.to_level == l.name && l.elevation > ground;
                let up = e.level == l.name && l.elevation < ground;
                if !down && !up {
                    continue;
                }
                let cells = foots(p, e, s, &l.name, &r);
                if !cells.is_empty() {
                    let name = e.name.clone();
                    exits.push((i, s.width, Exit { name, cells }));
                }
            }
        }
        // the way of every cell to each exit
        let lines: Vec<Vec<usize>> = exits.iter().map(|e| e.2.cells.clone()).collect();
        let ways = match last.take() {
            Some((a, b, ways)) if a.v == r.v && a.nx == r.nx && b == lines => ways,
            _ => (lines.iter())
                .map(|c| walk(&r, std::slice::from_ref(c)))
                .collect(),
        };
        let mut floor = Floor {
            level: l.name.clone(),
            persons: 0.0,
            uncounted: Vec::new(),
            lost: 0.0,
            outs: Vec::new(),
            without: Vec::new(),
            apart: None,
            dead: None,
            paths: Vec::new(),
            ground: outside,
        };
        // persons of each room, spread over it
        let mut people: Vec<(f64, Vec<usize>)> = Vec::new();
        for (i, usage) in &rooms {
            let mut cells: Vec<usize> = (g.items[*i].solids.iter())
                .flat_map(|s| r.within(&crate::access::ring(s)))
                .filter(|c| !matches!(r.v[*c], SHUT | OUT))
                .collect();
            let n = crate::people::persons(p, g, *i, usage);
            floor.paths.extend(path(&r, &ways, &mut cells, (*i, n)));
            if *usage == "corridor" {
                let far = dead(&r, &ways, &lines, &cells);
                let more = |f: &(Mm, Point2)| floor.dead.is_none_or(|d| f.0 > d.0);
                if let Some((l, at)) = far.filter(more) {
                    floor.dead = Some((l, at, *i));
                }
            }
            let Some(n) = n else {
                let usage = (*usage).to_string();
                if !floor.uncounted.contains(&usage) {
                    floor.uncounted.push(usage);
                }
                continue;
            };
            floor.persons += n;
            people.push((n, cells));
        }
        // from each place to the nearest; without one of them to the nearest of the others
        let split = |gone: Option<usize>| {
            let mut takes = vec![0.0; exits.len()];
            let mut lost = 0.0;
            for (n, cells) in &people {
                let mut to = vec![0usize; exits.len()];
                for c in cells {
                    let left = ways.iter().enumerate();
                    let left = left.filter(|(k, w)| Some(*k) != gone && w[*c].far < Mm::MAX);
                    if let Some((k, _)) = left.min_by(|a, b| a.1[*c].far.total_cmp(&b.1[*c].far)) {
                        to[k] += 1;
                    }
                }
                // corners behind a piece of wall that nobody gets to are not people
                let reached: usize = to.iter().sum();
                if reached == 0 {
                    lost += n;
                    continue;
                }
                let one = n / reached as f64;
                for (k, m) in to.into_iter().enumerate() {
                    takes[k] += one * m as f64;
                }
            }
            (takes, lost)
        };
        let (takes, lost) = split(None);
        floor.lost = lost;
        let uses: Vec<&str> = rooms.iter().map(|r| r.1).collect();
        for (k, (i, width, e)) in exits.iter().enumerate() {
            let of = if outside { "door" } else { "stair" };
            let each = rule(p, of, &uses, floor.persons);
            let mid = e.cells.get(e.cells.len() / 2).map(|c| r.middle(*c));
            floor.outs.push(Out {
                element: *i,
                width: *width,
                takes: takes[k],
                carries: each.map(|(n, _)| n * width / FILE),
                at: mid.unwrap_or_default(),
                against: outside && against(p, g, *i, &r),
            });
        }
        if exits.len() > 1 {
            floor.without = (0..exits.len())
                .map(|k| split(Some(k)).0.into_iter().fold(0.0, f64::max))
                .collect();
            let most = floor.outs.iter().enumerate().flat_map(|(k, a)| {
                let rest = floor.outs[k + 1..].iter();
                rest.map(|b| far(a.at, b.at)).collect::<Vec<_>>()
            });
            let most = most.fold(0.0, Mm::max);
            let halls = rooms.iter().filter(|r| r.1 == "corridor").count();
            let of = rooms.iter().filter(|r| halls == 0 || r.1 == "corridor");
            let points: Vec<Point2> = of
                .flat_map(|(i, _)| &g.items[*i].solids)
                .flat_map(crate::access::ring)
                .collect();
            let span = |f: fn(&Point2) -> Mm| {
                let v = points.iter().map(f);
                let (a, b) = v.fold((Mm::MAX, Mm::MIN), |m, x| (m.0.min(x), m.1.max(x)));
                b - a
            };
            let wide = span(|q| q.x).hypotenuse(span(|q| q.y));
            floor.apart = Some((most, wide));
        }
        all.push(floor);
        last = Some((r, lines, ways));
    }
    all
}

/// What a level lacks by the rules: exits, width, distance between them.
pub fn faults(p: &Project, f: &Floor) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let uses = uses(p, &f.level);
    let n = f.persons;
    let what = if f.ground { "door" } else { "stair" };
    if let Some((min, by)) = rule(p, "count", &uses, n)
        && (f.outs.len() as f64) < min
    {
        out.push((
            format!("{} exits for {n:.0} persons (min {min}{by})", f.outs.len()),
            format!("another {what}, away from the first"),
        ));
    }
    if let Some((each, by)) = rule(p, what, &uses, n)
        && !f.outs.is_empty()
    {
        let wide: Mm = f.outs.iter().map(|o| o.width).sum();
        let carries = each * wide / FILE;
        if n > carries + 1e-6 {
            out.push((
                format!(
                    "{wide:.0} mm of exits for {n:.0} persons, {:.0} needed ({each} persons for 500 mm{by})",
                    n / each * FILE
                ),
                format!("a wider {what} or another"),
            ));
        }
    }
    if let (Some((max, by)), Some((far, at, room))) = (rule(p, "dead", &uses, n), f.dead)
        && far > max
    {
        let id = p.elements[room].id();
        out.push((
            format!(
                "a dead end of {:.1} m in {id} (max {:.1} m{by})",
                far / 1e3,
                max / 1e3
            ),
            format!(
                "one goes only one way from ({:.0}, {:.0}): an exit there, or a shorter corridor",
                at.x, at.y
            ),
        ));
    }
    for o in f.outs.iter().filter(|o| o.against) {
        if let Some((max, by)) = rule(p, "swing", &uses, n)
            && o.takes > max
        {
            let id = p.elements[o.element].id();
            out.push((
                format!(
                    "{id} opens against {:.0} persons on their way out (max {max}{by})",
                    o.takes
                ),
                "let its leaf open to the open air: `into outside` on its line".into(),
            ));
        }
    }
    if let (Some((min, by)), Some((far, wide))) = (rule(p, "apart", &uses, n), f.apart)
        && n > 0.0
        && far < min * wide
    {
        out.push((
            format!(
                "exits at most {:.1} m from each other, {:.2} of the diagonal of {:.1} m (min {min}{by})",
                far / 1e3,
                far / wide,
                wide / 1e3
            ),
            "one fire would close both: move one to the other end".into(),
        ));
    }
    out
}

/// W0611: a level whose exits are too few, too narrow or too close; levels alike once.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    if p.exits.is_empty() || p.people.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<(String, String, Vec<Floor>)> = Vec::new();
    for f in floors(p, g) {
        for (msg, hint) in faults(p, &f) {
            match out.iter_mut().find(|x| x.0 == msg) {
                Some(x) => x.2.push(f.clone()),
                None => out.push((msg, hint, vec![f.clone()])),
            }
        }
    }
    let one = |(msg, hint, on): (String, String, Vec<Floor>)| {
        let first = &on[0];
        let at = first.outs.first().map(|o| o.element);
        let room = || p.numbered_on(&first.level).next().map(|x| x.0);
        let (file, line, col) = origins.get(at.or_else(room)?)?;
        let more = match on.len() {
            1 => String::new(),
            n => format!(" (x{n})"),
        };
        let msg = format!("{}: {msg}{more}", first.level);
        Some(Diagnostic::warning(file, *line, *col, "W0611", msg).with_hint(&hint))
    };
    out.into_iter().filter_map(one).collect()
}
