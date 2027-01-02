// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where the pieces of `furnish` stand and what they are made of. A room is what its walls leave
//! free; a piece goes by a wall of it or by another piece, and has a back and a front.

use crate::layers::Slabs;
use crate::{Item, Mm, Part, Point2, Prism, Profile, dist};
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Look, Piece, PiecePlace, PieceType, Project, Types};
use std::collections::{HashMap, HashSet};

const TOL: Mm = 1.0;
/// Walls lower than this are no wall to stand at.
const LOW: Mm = 300.0;
/// Table a seat takes, with the elbows.
const ELBOWS: Mm = 600.0;
/// Middle of a picture, and the least under one (mm).
const EYES: Mm = 1500.0;
const OVER_SOFA: Mm = 900.0;
/// Under a lamp that hangs over a table (mm).
const HANGS: Mm = 1600.0;
/// Open curtain beside a window, and how much of it covers the glass (mm).
const CLOTH: Mm = 420.0;
const LAP: Mm = 80.0;
/// A window belongs to the curtain if its wall is this near (mm).
const WALL: Mm = 600.0;

/// The floor under a piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Middle of its back.
    pub back: Point2,
    /// The way it looks.
    pub front: Point2,
    pub width: Mm,
    pub depth: Mm,
    /// The short arm of a piece that turns a corner is at its left hand, else at its right.
    pub left: bool,
}

/// The arms of a piece that turns a corner, never deeper than it is.
fn arm(shape: &str, f: &Frame) -> Option<Mm> {
    let a = PieceType::built_in(shape)?.arm()?;
    Some(a.min(f.depth).min(f.width))
}

/// What a piece covers, `inset` within its edges, counter-clockwise.
pub fn outline(shape: &str, f: &Frame, inset: Mm) -> Vec<Point2> {
    let (w, d) = (f.width / 2.0 - inset, f.depth - inset);
    let Some(a) = arm(shape, f) else {
        return f.rect((-w, w), (inset, d));
    };
    let (y, x) = (a - inset, w - a + 2.0 * inset);
    let v = [(-w, inset), (w, inset), (w, d), (x, d), (x, y), (-w, y)];
    let s = if f.left { -1.0 } else { 1.0 };
    let mut v: Vec<Point2> = v.iter().map(|(x, y)| f.at(s * x, *y)).collect();
    if f.left {
        v.reverse();
    }
    v
}

/// The part of a piece one stands or sits before: of one that turns a corner its long arm, beside
/// the short one.
pub fn open(shape: &str, f: &Frame) -> Frame {
    let Some(a) = arm(shape, f) else { return *f };
    let k = if f.left { 0.5 } else { -0.5 };
    Frame {
        back: f.at(k * a, 0.0),
        width: f.width - a,
        depth: a,
        ..*f
    }
}

impl Frame {
    /// To its right hand if one stood at its back: along `front` turned clockwise.
    pub fn right(&self) -> Point2 {
        Point2::new(self.front.y, -self.front.x)
    }

    /// `x` to the right of its middle, `y` before its back.
    pub fn at(&self, x: Mm, y: Mm) -> Point2 {
        go(go(self.back, self.right(), x), self.front, y)
    }

    fn rect(&self, x: (Mm, Mm), y: (Mm, Mm)) -> Vec<Point2> {
        vec![
            self.at(x.0, y.0),
            self.at(x.1, y.0),
            self.at(x.1, y.1),
            self.at(x.0, y.1),
        ]
    }
}

fn go(p: Point2, d: Point2, l: Mm) -> Point2 {
    Point2::new(p.x + d.x * l, p.y + d.y * l)
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

fn neg(a: Point2) -> Point2 {
    Point2::new(-a.x, -a.y)
}

/// The room between the faces of its walls: corners counter-clockwise.
pub fn clear(p: &Project, items: &[Item], space: &Item) -> Vec<Point2> {
    let Some(floor) = space.solids.first() else {
        return Vec::new();
    };
    let Profile::Polygon { outer, .. } = &floor.profile else {
        return Vec::new();
    };
    let on = p.numbered_on(space.id.level());
    let walls = on
        .filter_map(|(i, _)| items.get(i))
        .filter(|i| i.kind == Kind::Wall);
    let low = |z0: Mm, z1: Mm| z0 < floor.z0 + LOW && z1 > floor.z0 + LOW;
    let walls = walls.flat_map(|i| match &i.pitched {
        // under a roof: all of it, not the slices of its body
        Some(r) => {
            let foot = i.solids.iter().map(|s| s.z0).fold(Mm::MAX, Mm::min);
            let whole = low(foot, r.highest()).then_some(&r.plan);
            whole.into_iter().collect::<Vec<_>>()
        }
        None => {
            let upright = i.solids.iter().filter(|s| low(s.z0, s.z1));
            upright.map(|s| &s.profile).collect()
        }
    });
    let walls: Vec<&Profile> = walls.collect();
    // its sides: a point, a direction and how far the wall reaches in; two in one line are one
    let mut sides: Vec<(Point2, Point2, Mm)> = Vec::new();
    for i in 0..outer.len() {
        let (a, b) = (outer[i], outer[(i + 1) % outer.len()]);
        let l = dist(a, b);
        if l < TOL {
            continue;
        }
        let u = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
        let mut depth: Mm = 0.0;
        for w in &walls {
            let Profile::Polygon { outer: ring, .. } = w else {
                continue;
            };
            let to = |d: Point2| {
                let each = ring
                    .iter()
                    .map(|q| dot(Point2::new(q.x - a.x, q.y - a.y), d));
                each.fold((Mm::MAX, Mm::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
            };
            let (s, t) = (to(u), to(Point2::new(-u.y, u.x)));
            let beside = s.1.min(l) - s.0.max(0.0) > 100.0 && s.1 - s.0 > t.1 - t.0;
            if !beside || t.0 > TOL || t.1 <= 0.0 {
                continue;
            }
            // of a round wall only what is along this side
            let along = |q: Point2| dot(Point2::new(q.x - a.x, q.y - a.y), u);
            let part = crate::roof::clip(ring, |q| along(q) - 1.0);
            let part = crate::roof::clip(&part, |q| l - 1.0 - along(q));
            let into = |q: &Point2| dot(Point2::new(q.x - a.x, q.y - a.y), Point2::new(-u.y, u.x));
            let t = part.iter().map(into);
            let t = t.fold((Mm::MAX, Mm::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
            if t.0 <= TOL && t.1 > 0.0 && t.1 - t.0 < 1000.0 {
                depth = depth.max(t.1);
            }
        }
        match sides.last_mut() {
            Some(last) if dot(last.1, u) > 1.0 - 1e-9 => last.2 = last.2.max(depth),
            _ => sides.push((a, u, depth)),
        }
    }
    if sides.len() > 1 && dot(sides[sides.len() - 1].1, sides[0].1) > 1.0 - 1e-9 {
        let last = sides.pop().expect("more than one");
        sides[0].2 = sides[0].2.max(last.2);
    }
    let line = |s: &(Point2, Point2, Mm)| go(s.0, Point2::new(-s.1.y, s.1.x), s.2);
    let n = sides.len();
    let corner = |i: usize| {
        let (p, q) = (&sides[(i + n - 1) % n], &sides[i]);
        let (a, b) = (line(p), line(q));
        let cross = p.1.x * q.1.y - p.1.y * q.1.x;
        let t = ((b.x - a.x) * q.1.y - (b.y - a.y) * q.1.x) / cross;
        go(a, p.1, t)
    };
    match n < 3 {
        true => Vec::new(),
        false => (0..n).map(corner).collect(),
    }
}

/// The longest side of the room to that quarter: its middle, its way and its length.
pub fn wall(room: &[Point2], side: Look) -> Option<(Point2, Point2, Mm)> {
    let each = (0..room.len()).filter_map(|i| {
        let (a, b) = (room[i], room[(i + 1) % room.len()]);
        let l = dist(a, b);
        let u = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
        let out = Point2::new(u.y, -u.x);
        let faces = l > TOL && dot(out, side.dir()) > 0.8;
        faces.then(|| (go(a, u, l / 2.0), u, l))
    });
    // of two as long as each other the outer one
    each.max_by(|a, b| {
        let far = |x: &(Point2, Point2, Mm)| dot(x.0, side.dir());
        let same = (a.2 - b.2).abs() < TOL;
        let by_length = a.2.total_cmp(&b.2);
        if same {
            far(a).total_cmp(&far(b))
        } else {
            by_length
        }
    })
}

/// The top of a fuseboard: in reach, over the heads of children.
const BOARD: Mm = 2000.0;
/// The top of a boiler that hangs at a wall.
const BOILER: Mm = 1850.0;
/// The top of a unit that cools, if the ceiling is higher.
const COOLER: Mm = 2400.0;

/// So high a radiator hangs over the floor.
const LEGS: Mm = 120.0;

/// Where a piece stands that goes under a window.
/// The windows in the walls of a room, as `under` finds them, each with its width.
pub fn windows(p: &Project, items: &[Item], room: usize) -> Vec<(usize, Mm)> {
    let e = &p.elements[room];
    let Some(Profile::Polygon { outer: ring, .. }) = items[room].solids.first().map(|s| &s.profile)
    else {
        return Vec::new();
    };
    let next = (p.levels.iter().position(|l| l.name == e.level)).and_then(|i| p.levels.get(i + 1));
    let above = next.into_iter().flat_map(|l| p.numbered_on(&l.name));
    let above = above.filter(|(_, w)| w.name.ends_with(".window"));
    let all = p.numbered_on(&e.level).chain(above);
    let all = all.filter(|(_, w)| w.kind() == Kind::Window);
    let wide = all.filter_map(|(i, w)| {
        let s = items[i].solids.first()?;
        beside(ring, centre(s))?;
        let own = match &w.data {
            ElementData::Window(o) => p.types.window.get(&o.window_type).map(|t| t.width),
            _ => None,
        };
        Some((i, own?))
    });
    wide.collect()
}

/// The middle of the plan of a solid.
fn centre(s: &Prism) -> Point2 {
    match &s.profile {
        Profile::Polygon { outer, .. } => {
            let n = outer.len() as f64;
            let sum = outer
                .iter()
                .fold((0.0, 0.0), |a, q| (a.0 + q.x / n, a.1 + q.y / n));
            Point2::new(sum.0, sum.1)
        }
        Profile::Circle { center, .. } => *center,
    }
}

/// Of the walls of a room the one a window is in: how far off it is, the place before it on the wall,
/// and the way of the wall.
fn beside(room: &[Point2], c: Point2) -> Option<(Mm, Point2, Point2)> {
    let each = (0..room.len()).filter_map(|i| {
        let (a, b) = (room[i], room[(i + 1) % room.len()]);
        let l = dist(a, b);
        let u = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
        let d = Point2::new(c.x - a.x, c.y - a.y);
        let (along, off) = (dot(d, u), -dot(d, Point2::new(-u.y, u.x)));
        let holds = l > TOL && (0.0..=l).contains(&along) && (0.0..700.0).contains(&off);
        holds.then(|| (off, go(a, u, along), u))
    });
    each.min_by(|a, b| a.0.total_cmp(&b.0))
}

fn under(
    p: &Project,
    items: &[Item],
    level: &str,
    (x, t): (&Piece, PieceType),
    room: &[Point2],
    name: &str,
) -> Result<Frame, String> {
    let on = |level: &str| {
        let there = p.numbered_on(level);
        (there.filter(|(_, e)| e.kind() == Kind::Window))
            .find(|(_, e)| e.name == name)
            .and_then(|(i, _)| items.get(i)?.solids.first())
    };
    // the window of a dormer is on the level of its roof
    let above = || {
        let at = p.levels.iter().position(|l| l.name == level)?;
        on(&p.levels.get(at + 1)?.name).filter(|_| name.ends_with(".window"))
    };
    let there = on(level).or_else(above);
    let Some(s) = there else {
        return Err(format!("there is no window {name}"));
    };
    let near = beside(room, centre(s));
    let Some((_, mid, u)) = near else {
        return Err(format!("window {name} is in no wall of {}", x.room));
    };
    let floor = p.level(level).map_or(0.0, |l| l.elevation);
    let (sill, top) = (s.z0 - floor, heights(&t, Mm::MAX).1);
    if top > sill + TOL {
        return Err(format!(
            "it goes up to {top:.0} and the sill of {name} is at {sill:.0}"
        ));
    }
    let front = Point2::new(-u.y, u.x);
    Ok(Frame {
        back: go(mid, front, x.gap.unwrap_or(0.0)),
        front,
        width: t.width,
        depth: t.depth,
        left: false,
    })
}

/// How far a piece usually keeps from the one it goes by.
fn usual(piece: PieceType, by: PieceType) -> Mm {
    // a low round table is a coffee table
    let shape = |t: PieceType| match t.shape {
        "round-table" if t.height < 600.0 => "coffee-table",
        "round-table" => "table",
        s => s,
    };
    match (shape(piece), shape(by)) {
        ("chair", _) if by.table() => 50.0,
        ("coffee-table", _) => 400.0,
        (_, "coffee-table") => 400.0,
        (_, "lowboard") if piece.seat() => 2000.0,
        ("lowboard", _) => 2000.0,
        ("nightstand", _) | (_, "nightstand") => 50.0,
        _ if piece.seat() && by.seat() => 300.0,
        _ => 100.0,
    }
}

/// Places round a table of `n` seats as wide as `w`: side (0 back, 1 front, 2 left, 3 right) and
/// how far from its middle. The long sides fill first, then the ends. `None`: no room for so many.
fn seats(table: &Frame, w: Mm, n: u32) -> Option<Vec<(u8, Mm)>> {
    let one = w.max(ELBOWS);
    let long = ((table.width / one + 1e-6).floor() as u32).max(1);
    let ends = 2 * u32::from(table.depth >= one);
    let pairs = long.min(n / 2);
    let mut rest = n - 2 * pairs;
    let mut out = Vec::new();
    // an odd one sits at an end, or at the front if there is place
    let front = pairs + u32::from(rest == 1 && ends == 0 && pairs < long);
    rest -= front - pairs;
    if rest > ends {
        return None;
    }
    for (side, k) in [(0, pairs), (1, front)] {
        let step = table.width / f64::from(k.max(1));
        out.extend((0..k).map(|i| (side, (f64::from(i) + 0.5) * step - table.width / 2.0)));
    }
    out.extend([(2, 0.0), (3, 0.0)].into_iter().take(rest as usize));
    Some(out)
}

/// Where a piece stands, or why it cannot.
fn stand(
    x: &Piece,
    t: PieceType,
    room: &[Point2],
    by: Option<(Frame, PieceType)>,
) -> Result<Frame, String> {
    let (width, depth) = (t.width, t.depth);
    let at_wall = |side: Look| {
        let none = || format!("{} has no wall to the {}", x.room, side.name());
        wall(room, side).ok_or_else(none)
    };
    // its back to a wall whose way is `u`; the room is to the left of that
    let facing = |mid: Point2, u: Point2, width: Mm| Frame {
        back: go(mid, Point2::new(-u.y, u.x), x.gap.unwrap_or(0.0)),
        front: Point2::new(-u.y, u.x),
        width,
        depth,
        left: false,
    };
    let gone = || "the piece it goes by has no place either".to_string();
    match &x.place {
        PiecePlace::Along { side } => {
            let (mid, u, l) = at_wall(*side)?;
            Ok(facing(mid, u, l))
        }
        PiecePlace::On { side, from } => {
            let (mid, u, l) = at_wall(*side)?;
            let Some((end, d)) = from else {
                return Ok(facing(mid, u, width));
            };
            let way = dot(u, end.dir());
            if way.abs() < 0.5 {
                let msg = "the {side} wall has no {end} end";
                let msg = msg.replace("{side}", side.name());
                return Err(msg.replace("{end}", end.name()));
            }
            let k = way.signum() * (l / 2.0 - d - width / 2.0);
            Ok(Frame {
                left: way < 0.0,
                ..facing(go(mid, u, k), u, width)
            })
        }
        PiecePlace::Centre { look } => {
            let front = look.dir();
            let mid = middle(room).ok_or_else(|| format!("{} has no floor", x.room))?;
            Ok(Frame {
                back: go(mid, front, -depth / 2.0),
                front,
                width,
                depth,
                left: false,
            })
        }
        PiecePlace::Before { .. } => {
            let (f, of) = by.ok_or_else(gone)?;
            let f = open(of.shape, &f);
            let gap = x.gap.unwrap_or_else(|| usual(t, of));
            let near = f.at(0.0, f.depth + gap);
            let turned = t.seat();
            Ok(Frame {
                back: if turned {
                    go(near, f.front, depth)
                } else {
                    near
                },
                front: if turned { neg(f.front) } else { f.front },
                width,
                depth,
                left: false,
            })
        }
        // it asks for the window, see `under`
        PiecePlace::Free(x) => Ok(Frame {
            back: x.back,
            front: x.front,
            width: x.width,
            depth,
            left: x.left,
        }),
        PiecePlace::Under { window } => Err(format!("it goes by window {window}")),
        PiecePlace::Spread { .. } => Err("it goes by the whole floor".into()),
        PiecePlace::Across { nth, count, .. } => {
            let (f, of) = by.ok_or_else(gone)?;
            let gap = x.gap.unwrap_or_else(|| usual(t, of));
            let n = f64::from(*count);
            if n * width > f.width + width / 2.0 {
                let most = ((f.width + width / 2.0) / width).floor().max(0.0);
                let w = f.width;
                return Err(format!(
                    "one {w} wide has room for {most:.0} of them across it"
                ));
            }
            Ok(Frame {
                back: f.at(
                    ((f64::from(*nth) + 0.5) / n - 0.5) * f.width,
                    -(gap + depth),
                ),
                front: f.front,
                width,
                depth,
                left: false,
            })
        }
        PiecePlace::Over { .. } => {
            let (f, _) = by.ok_or_else(gone)?;
            // a lamp hangs over the middle, a picture on the wall behind a sofa
            let wall = matches!(t.shape, "art" | "mirror" | "panel" | "cooler");
            let off = if wall { 0.0 } else { (f.depth - depth) / 2.0 };
            Ok(Frame {
                back: f.at(0.0, off),
                front: f.front,
                width,
                depth,
                left: false,
            })
        }
        PiecePlace::Beside { side, nth, .. } => {
            let (f, of) = by.ok_or_else(gone)?;
            let gap = x.gap.unwrap_or_else(|| usual(t, of));
            let k = match side {
                None => [-1.0, 1.0][*nth as usize & 1],
                Some(s) => {
                    let way = dot(f.right(), s.dir());
                    if way.abs() < 0.5 {
                        let (a, b) = sides_of(&f);
                        let msg = format!("{} is not beside it but {a} and {b} are", s.name());
                        return Err(msg);
                    }
                    way.signum()
                }
            };
            Ok(if t.seat() && of.table() {
                Frame {
                    back: f.at(k * (f.width / 2.0 + gap + depth), f.depth / 2.0),
                    front: go(Point2::default(), f.right(), -k),
                    width,
                    depth,
                    left: false,
                }
            } else {
                Frame {
                    back: f.at(k * (f.width / 2.0 + gap + width / 2.0), 0.0),
                    front: f.front,
                    width,
                    depth,
                    left: false,
                }
            })
        }
        PiecePlace::Around { nth, count, .. } => {
            let (f, of) = by.ok_or_else(gone)?;
            let gap = x.gap.unwrap_or_else(|| usual(t, of));
            let all = seats(&f, width, *count);
            let all = all.ok_or_else(|| {
                let most = (1..*count).rev().find(|n| seats(&f, width, *n).is_some());
                let (w, d) = (f.width, f.depth);
                format!(
                    "a table of {w}x{d} has room for {} of them",
                    most.unwrap_or(0)
                )
            })?;
            let (side, off) = all[*nth as usize];
            let out = gap + depth;
            let (back, front) = match side {
                0 => (f.at(off, -out), f.front),
                1 => (f.at(off, f.depth + out), neg(f.front)),
                2 => (f.at(-f.width / 2.0 - out, f.depth / 2.0), f.right()),
                _ => (f.at(f.width / 2.0 + out, f.depth / 2.0), neg(f.right())),
            };
            Ok(Frame {
                back,
                front,
                width,
                depth,
                left: false,
            })
        }
    }
}

/// The two quarters beside a piece.
fn sides_of(f: &Frame) -> (&'static str, &'static str) {
    let near = |d: Point2| {
        let each = Look::ALL.into_iter();
        each.max_by(|a, b| dot(a.dir(), d).total_cmp(&dot(b.dir(), d)))
            .map_or("", Look::name)
    };
    (near(f.right()), near(neg(f.right())))
}

/// The middle of the area of a polygon.
fn middle(p: &[Point2]) -> Option<Point2> {
    let (mut a, mut x, mut y) = (0.0, 0.0, 0.0);
    let o = p.first()?;
    for i in 0..p.len() {
        let (q, r) = (p[i], p[(i + 1) % p.len()]);
        let (q, r) = (
            Point2::new(q.x - o.x, q.y - o.y),
            Point2::new(r.x - o.x, r.y - o.y),
        );
        let c = q.x * r.y - r.x * q.y;
        (a, x, y) = (a + c, x + (q.x + r.x) * c, y + (q.y + r.y) * c);
    }
    (a.abs() > TOL).then(|| Point2::new(o.x + x / (3.0 * a), o.y + y / (3.0 * a)))
}

fn ring_of(p: &Project, items: &[Item], level: &str, room: &str) -> Vec<Point2> {
    let here =
        |j: &(usize, &bimowl_core::model::Element)| j.1.kind() == Kind::Space && j.1.name == room;
    let space = p.numbered_on(level).find(here);
    space.map_or_else(Vec::new, |(j, _)| clear(p, items, &items[j]))
}

/// Moves a piece at a wall off what lines the wall behind it.
fn before<'a>(f: &mut Frame, x: &Piece, linings: impl Iterator<Item = &'a Frame>) {
    if !matches!(x.place, PiecePlace::On { .. } | PiecePlace::Along { .. }) {
        return;
    }
    let mut off: Mm = 0.0;
    for l in linings.filter(|l| dot(l.front, f.front) > 0.99) {
        let d = Point2::new(f.back.x - l.back.x, f.back.y - l.back.y);
        let (along, out) = (dot(d, l.right()).abs(), dot(d, l.front));
        if along < (l.width + f.width) / 2.0 - TOL && (-TOL..l.depth).contains(&out) {
            off = off.max(l.depth - out);
        }
    }
    f.back = go(f.back, f.front, off);
}

/// Kept free before what stands along a wall when others are spread over the floor (mm).
const USED: Mm = 900.0;
/// A chair before a desk takes so much of the way behind it (mm).
const SITS: Mm = 600.0;
/// A desk higher than this is a counter, and what one works at behind it is so high (mm).
const COUNTER: Mm = 1000.0;
const DESK: Mm = 740.0;

/// The place of one of several spread evenly over the floor of a room, clear of what stands along its walls.
fn spread((x, t): (&Piece, PieceType), room: &[Point2], walls: &[Frame]) -> Result<Frame, String> {
    let PiecePlace::Spread {
        nth,
        count,
        by,
        look,
    } = x.place
    else {
        return Err("it is not spread".into());
    };
    // the box of the room, less what is used from it at its walls
    let mut lo = Point2::new(Mm::MAX, Mm::MAX);
    let mut hi = Point2::new(Mm::MIN, Mm::MIN);
    for q in room {
        (lo.x, lo.y) = (lo.x.min(q.x), lo.y.min(q.y));
        (hi.x, hi.y) = (hi.x.max(q.x), hi.y.max(q.y));
    }
    if room.len() < 3 {
        return Err(format!("{} has no floor", x.room));
    }
    let (wide, long) = (hi.x - lo.x, hi.y - lo.y);
    for f in walls {
        let edge = f.at(0.0, f.depth + USED);
        let much = |side: Mm| f.width > side / 4.0;
        if f.front.x.abs() > 0.99 && much(long) {
            match f.front.x > 0.0 {
                true => lo.x = lo.x.max(edge.x),
                false => hi.x = hi.x.min(edge.x),
            }
        } else if f.front.y.abs() > 0.99 && much(wide) {
            match f.front.y > 0.0 {
                true => lo.y = lo.y.max(edge.y),
                false => hi.y = hi.y.min(edge.y),
            }
        }
    }
    let rows = by.min(2);
    let (w, d) = (
        t.width * f64::from(count.div_ceil(rows).div_ceil(count.div_ceil(by))),
        t.depth * f64::from(rows),
    );
    let islands = count.div_ceil(by);
    let sits = if t.shape == "desk" { SITS } else { 0.0 };
    // the least way between them, the way they look, and how many stand side by side
    let mut best: Option<(Mm, Look, u32)> = None;
    let looks = match look {
        Some(l) => vec![l],
        None => vec![Look::South, Look::West],
    };
    for l in looks {
        let across = l.dir().x == 0.0;
        let (a, b) = match across {
            true => (hi.x - lo.x, hi.y - lo.y),
            false => (hi.y - lo.y, hi.x - lo.x),
        };
        for n in 1..=islands {
            let m = islands.div_ceil(n);
            let (n_, m_) = (f64::from(n), f64::from(m));
            let side = (a - n_ * w) / (n_ + 1.0);
            let way = (b - m_ * d) / (m_ + 1.0) - sits;
            let least = side.min(way);
            if least >= 0.0 && best.is_none_or(|x| least > x.0 + 1.0) {
                best = Some((least, l, n));
            }
        }
    }
    let Some((_, l, n)) = best else {
        return Err(format!("{} has no room for {count} of them", x.room));
    };
    let m = islands.div_ceil(n);
    let across = l.dir().x == 0.0;
    // no island is more than a pair larger than another
    let all = count.div_ceil(rows);
    let (each, more) = (all / islands, all % islands);
    let first = |k: u32| rows * (k * each + k.min(more));
    let island = (0..islands).rev().find(|k| first(*k) <= nth).unwrap_or(0);
    let i = nth - first(island);
    let (row, col) = (island / n, island % n);
    // the last row may have fewer, and the last island too
    let here = f64::from(n.min(islands - row * n));
    let cols = f64::from((first(island + 1).min(count) - first(island)).div_ceil(rows));
    let (a, b) = match across {
        true => (hi.x - lo.x, hi.y - lo.y),
        false => (hi.y - lo.y, hi.x - lo.x),
    };
    let at = |all: Mm, own: Mm, n: f64, k: u32| {
        let free = (all - n * own) / (n + 1.0);
        free + f64::from(k) * (free + own) + own / 2.0
    };
    let along = at(a, w, here, col) + (f64::from(i / rows) + 0.5 - cols / 2.0) * t.width;
    let deep = at(b, d, f64::from(m), row);
    let middle = match across {
        true => Point2::new(lo.x + along, lo.y + deep),
        false => Point2::new(lo.x + deep, lo.y + along),
    };
    let front = if i % rows == 0 { l.dir() } else { neg(l.dir()) };
    Ok(Frame {
        back: go(middle, front, if rows == 1 { -t.depth / 2.0 } else { 0.0 }),
        front,
        width: t.width,
        depth: t.depth,
        left: false,
    })
}

/// The place of every piece, by the number of its element, or why it has none.
pub fn frames(p: &Project, items: &[Item]) -> Vec<(usize, Result<Frame, String>)> {
    let mut rooms: HashMap<(&str, &str), Vec<Point2>> = HashMap::new();
    let mut done: HashMap<(&str, &str), (Frame, PieceType)> = HashMap::new();
    // what lines a wall counts wherever it is written
    let mut linings: HashMap<(&str, &str), Vec<Frame>> = HashMap::new();
    for e in &p.elements {
        if let ElementData::Piece(x) = &e.data
            && let Some(t) = p.types.piece(&x.piece_type).filter(PieceType::lining)
        {
            let key = (e.level.as_str(), x.room.as_str());
            let room = rooms.entry(key);
            let room = room.or_insert_with(|| ring_of(p, items, key.0, key.1));
            (linings.entry(key).or_default()).extend(stand(x, t, room, None).ok());
        }
    }
    // what stands at the walls, so far
    let mut backs: HashMap<(&str, &str), Vec<Frame>> = HashMap::new();
    let mut out = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Piece(x) = &e.data else {
            continue;
        };
        let Some(t) = p.types.piece(&x.piece_type) else {
            continue;
        };
        let level = e.level.as_str();
        let room = rooms.entry((level, &x.room));
        let room = room.or_insert_with(|| ring_of(p, items, level, &x.room));
        let by = x.place.of().and_then(|of| done.get(&(level, of)).copied());
        let mut at = match &x.place {
            PiecePlace::Under { window } => under(p, items, level, (x, t), room, window),
            PiecePlace::Spread { .. } => {
                let none = Vec::new();
                let walls = backs.get(&(level, x.room.as_str())).unwrap_or(&none);
                spread((x, t), room, walls)
            }
            _ => stand(x, t, room, by),
        };
        if let (Ok(f), false) = (&mut at, t.lining()) {
            let mine = linings.get(&(level, x.room.as_str()));
            before(f, x, mine.into_iter().flatten());
        }
        if let Ok(f) = &at {
            let wall = matches!(x.place, PiecePlace::On { .. } | PiecePlace::Along { .. });
            if wall && !t.flat() {
                let here = backs.entry((level, x.room.as_str())).or_default();
                here.push(*f);
            }
            done.insert((level, &e.name), (*f, t));
        }
        out.push((i, at));
    }
    out
}

/// A piece in its own measures: `x` from its middle, `y` from its back, `z` from the floor.
struct Maker<'a> {
    f: &'a Frame,
    z: Mm,
    parts: Vec<Part>,
}

type Span = (Mm, Mm);

impl Maker<'_> {
    fn add(&mut self, material: &str, own: bool, profile: Profile, z: Span) {
        let solid = Prism {
            profile,
            z0: self.z + z.0,
            z1: self.z + z.1,
        };
        // one part for everything of one stuff
        match self
            .parts
            .iter_mut()
            .find(|p| p.material == material && p.own == own)
        {
            Some(p) => p.solids.push(solid),
            None => self.parts.push(Part {
                pane: false,
                glass: material == "glass",
                own,
                material: material.to_string(),
                look: None,
                solids: vec![solid],
                faces: Vec::new(),
                rakes: Vec::new(),
            }),
        }
    }

    /// Of the stuff the type's `look` may change.
    fn main(&mut self, material: &str, x: Span, y: Span, z: Span) {
        self.add(material, false, Profile::poly(self.f.rect(x, y)), z);
    }

    /// Of a stuff of its own.
    fn extra(&mut self, material: &str, x: Span, y: Span, z: Span) {
        self.add(material, true, Profile::poly(self.f.rect(x, y)), z);
    }

    /// A strip of cloth in folds between `x`, none quite like the next.
    fn cloth(&mut self, x: Span, z: Span) {
        let depth = self.f.depth;
        let n = ((x.1 - x.0) / 8.0).round().max(4.0) as usize;
        let fold = |i: usize| {
            let at = x.0 + (x.1 - x.0) * i as f64 / n as f64;
            let turn = at * std::f64::consts::TAU / 82.0 + 0.9 * (at / 130.0).sine();
            let wide = depth * (0.27 + 0.07 * (at / 97.0).sine());
            (at, depth / 2.0 + wide * turn.sine())
        };
        let there = (0..=n).map(|i| (fold(i), 0.0));
        let back = (0..=n).rev().map(|i| (fold(i), 6.0));
        let ring = there.chain(back).map(|((x, y), d)| self.f.at(x, y + d));
        let ring = Profile::poly(ring.collect());
        self.add("sheer", false, ring, z);
    }

    fn disc(&mut self, material: &str, at: (Mm, Mm), radius: Mm, z: Span) {
        let center = self.f.at(at.0, at.1);
        self.add(material, true, Profile::Circle { center, radius }, z);
    }

    fn legs(&mut self, material: &str, side: Mm, z1: Mm) {
        let (w, d) = (self.f.width / 2.0, self.f.depth);
        for x in [(-w, side - w), (w - side, w)] {
            for y in [(0.0, side), (d - side, d)] {
                self.extra(material, x, y, (0.0, z1));
            }
        }
    }

    /// A cylinder of the stuff the type's `look` may change.
    fn round(&mut self, material: &str, at: (Mm, Mm), radius: Mm, z: Span) {
        let center = self.f.at(at.0, at.1);
        self.add(material, false, Profile::Circle { center, radius }, z);
    }

    /// Cushions side by side, a finger apart.
    fn cushions(&mut self, material: &str, x: Span, y: Span, z: Span) {
        let n = ((x.1 - x.0) / 800.0).round().max(1.0);
        let step = (x.1 - x.0) / n;
        for i in 0..n as usize {
            let from = x.0 + step * i as f64;
            self.main(material, (from + 5.0, from + step - 5.0), y, z);
        }
    }

    /// A box on a plinth with doors or drawers `every` wide in front.
    fn cabinet(&mut self, front: &str, every: Mm, z: Span) {
        let (w, d) = (self.f.width / 2.0, self.f.depth);
        self.main("wood", (-w, w), (0.0, d - 20.0), z);
        let n = (2.0 * w / every).round().max(1.0);
        let step = 2.0 * w / n;
        for i in 0..n as usize {
            let from = -w + step * i as f64;
            let x = (from + 2.0, from + step - 2.0);
            self.main(front, x, (d - 20.0, d), (z.0 + 2.0, z.1 - 2.0));
        }
    }
}

/// What a room does to the pieces in it.
#[derive(Debug, Clone)]
pub struct Around {
    /// Height of the floor.
    pub floor: Mm,
    /// From there to the ceiling.
    pub height: Mm,
    /// Outlines of the windows and the glass doors of the level.
    pub windows: Vec<Vec<Point2>>,
}

/// What the rooms with furniture are like, each looked at once.
#[derive(Default)]
pub struct Rooms(HashMap<(String, String), Around>);

impl Rooms {
    pub fn of(&mut self, p: &Project, items: &[Item], level: &str, room: &str) -> &Around {
        let key = (level.to_string(), room.to_string());
        self.0.entry(key).or_insert_with(|| {
            let all: Vec<_> = p.numbered_on(level).collect();
            let mut space = all
                .iter()
                .filter(|e| e.1.kind() == Kind::Space && e.1.name == room);
            let space = space.next().map(|e| &items[e.0]);
            let storey = p.level(level).map_or(0.0, |l| l.elevation);
            // in the garden one stands on the ground, not at the level
            let own = all
                .iter()
                .find(|e| e.1.name == room)
                .filter(|e| matches!(&e.1.data, ElementData::Space(s) if open_air(&s.usage)))
                .and_then(|_| space.and_then(|s| s.solids.first()));
            let floor = own.map_or(storey, |s| s.z0);
            let ceiling = space.and_then(|s| {
                let low = s.parts.iter().flat_map(|x| &x.solids).map(|s| s.z0 - floor);
                low.reduce(Mm::min)
            });
            let slab = || space.map(|s| Slabs::over(p, items, level).headroom(level, s));
            let glass = |e: &bimowl_core::model::Element| match &e.data {
                ElementData::Window(_) => true,
                ElementData::Door(d) => {
                    let t = p.types.door.get(&d.door_type);
                    t.is_some_and(|t| t.frame.glass)
                }
                _ => false,
            };
            let windows = all.iter().filter(|e| glass(e.1));
            let windows = windows.filter_map(|e| match &items[e.0].solids.first()?.profile {
                Profile::Polygon { outer, .. } => Some(outer.clone()),
                Profile::Circle { .. } => None,
            });
            Around {
                floor,
                height: ceiling.or_else(slab).unwrap_or(0.0),
                windows: windows.collect(),
            }
        })
    }
}

impl Around {
    /// The windows behind a piece at a wall, along its back.
    fn behind(&self, f: &Frame) -> Vec<Span> {
        let local = |q: &Point2| {
            let d = Point2::new(q.x - f.back.x, q.y - f.back.y);
            (dot(d, f.right()), dot(d, f.front))
        };
        let mut out = Vec::new();
        for w in &self.windows {
            let (mut x, mut y) = ((Mm::MAX, Mm::MIN), (Mm::MAX, Mm::MIN));
            for (u, v) in w.iter().map(local) {
                x = (x.0.min(u), x.1.max(u));
                y = (y.0.min(v), y.1.max(v));
            }
            let at_wall = y.0 > -WALL && y.1 < f.depth && x.1 - x.0 > y.1 - y.0;
            if at_wall && x.0 < f.width / 2.0 && x.1 > -f.width / 2.0 {
                out.push(x);
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }
}

/// How high the cloth of a parasol rises.
const CANOPY: Mm = 400.0;

/// The height of the paving or the ground under a room in the open that lies on the plot, beside all
/// floors; `None` for every other element.
pub fn in_garden(p: &Project, items: &[Item], i: usize) -> Option<Mm> {
    let e = &p.elements[i];
    let (ElementData::Space(s), Some(body)) = (&e.data, items[i].solids.first()) else {
        return None;
    };
    if !open_air(&s.usage) {
        return None;
    }
    let (q, z) = (centre(body), p.level(&e.level)?.elevation);
    // far from the ground it is a terrace on a roof
    let top = crate::site::surface(p, q).filter(|t| (t - z).abs() < FAR)?;
    let floors = items.iter().filter(|x| x.kind == Kind::Slab);
    let mut floors = floors.flat_map(|x| &x.solids);
    let on = |s: &Prism| match &s.profile {
        Profile::Polygon { outer, .. } => crate::poly::inside(q, outer) && (s.z1 - z).abs() < FAR,
        Profile::Circle { .. } => false,
    };
    (!floors.any(on)).then_some(top)
}

/// The rooms of the garden and all that stands in them, by their number.
pub fn garden(p: &Project, items: &[Item]) -> HashSet<usize> {
    let rooms: Vec<usize> = (0..items.len())
        .filter(|i| in_garden(p, items, *i).is_some())
        .collect();
    let of = |e: &bimowl_core::model::Element| match &e.data {
        ElementData::Piece(x) => rooms.iter().any(|r| {
            let r = &p.elements[*r];
            r.name == x.room && r.level == e.level
        }),
        _ => false,
    };
    let pieces = p.elements.iter().enumerate().filter(|(_, e)| of(e));
    let pieces: Vec<usize> = pieces.map(|(i, _)| i).collect();
    rooms.into_iter().chain(pieces).collect()
}

/// Gives the rooms of the garden the height of what they stand on.
pub(crate) fn outdoors(p: &Project, items: &mut [Item]) {
    for i in 0..items.len() {
        if let Some(top) = in_garden(p, items, i) {
            items[i].solids[0].z0 = top;
        }
    }
}

/// Ground or paving farther from a level than this is not where its rooms stand.
const FAR: Mm = 1500.0;

/// Uses of a room that may lie in the garden.
pub fn open_air(usage: &str) -> bool {
    ["terrace", "garden", "patio", "court", "courtyard"].contains(&usage)
}

/// From where to where a piece reaches over the floor.
fn heights(t: &PieceType, room: Mm) -> Span {
    match t.shape {
        "mirror" if t.height >= TALL_GLASS => (LEGS, LEGS + t.height),
        "art" | "mirror" => {
            let z = (EYES - t.height / 2.0).max(OVER_SOFA);
            (z, z + t.height)
        }
        "pendant" => (HANGS, HANGS + t.height),
        "radiator" => (LEGS, LEGS + t.height),
        // one walks under it
        "parasol" => (t.height - CANOPY, t.height),
        // a small one hangs with its top at the eyes, a tall one, as a heat pump, stands
        "boiler" if t.height < 1200.0 => (BOILER - t.height, BOILER),
        "cooler" => {
            let top = COOLER.min(room - 100.0).max(t.height);
            (top - t.height, top)
        }
        "manifold" => (LEGS + 100.0, LEGS + 100.0 + t.height),
        "meter" => (LEGS + 200.0, LEGS + 200.0 + t.height),
        "fuseboard" => (BOARD - t.height, BOARD),
        _ if t.lining() => (0.0, t.height.min(room)),
        _ => (0.0, t.height),
    }
}

/// The parts of a piece.
pub fn parts(t: &PieceType, f: &Frame, room: &Around) -> Vec<Part> {
    let z = room.floor;
    let mut m = Maker {
        f,
        z,
        parts: Vec::new(),
    };
    let (w, d, h) = (f.width / 2.0, f.depth, t.height);
    let all = (-w, w);
    match t.shape {
        "sofa" | "armchair" => {
            let arm: Mm = if t.shape == "sofa" { 160.0 } else { 120.0 };
            let arm = arm.min(w / 3.0);
            let (back, seat) = ((d * 0.24).min(230.0), h * 0.52);
            let inner = (arm - w, w - arm);
            m.main("fabric", inner, (0.0, d), (60.0, seat - 130.0));
            m.main("fabric", all, (0.0, back), (60.0, h));
            m.main("fabric", (-w, arm - w), (back, d), (60.0, h * 0.75));
            m.main("fabric", (w - arm, w), (back, d), (60.0, h * 0.75));
            m.cushions("fabric", inner, (back, d + 0.0), (seat - 130.0, seat));
            let feet = (90.0 - w, w - 90.0);
            m.extra("wood", feet, (90.0, d - 90.0), (0.0, 60.0));
        }
        "coffee-table" | "table" => {
            let top = if t.shape == "table" { 40.0 } else { 30.0 };
            m.main("wood", all, (0.0, d), (h - top, h));
            m.legs(
                "steel",
                if t.shape == "table" { 60.0 } else { 35.0 },
                h - top,
            );
        }
        "chair" => {
            let seat = h * 0.53;
            m.main("fabric", all, (30.0, d), (seat - 40.0, seat));
            m.main("fabric", all, (0.0, 30.0), (seat - 40.0, h));
            m.legs("steel", 30.0, seat - 40.0);
        }
        "bed" => {
            let (base, top) = (h * 0.3, h * 0.53);
            m.main("fabric", all, (0.0, 80.0), (0.0, h));
            m.main("fabric", all, (80.0, d), (60.0, base));
            m.extra("linen", (20.0 - w, w - 20.0), (80.0, d - 20.0), (base, top));
            let pillows = if w > 550.0 { 2 } else { 1 };
            let step = 2.0 * w / f64::from(pillows);
            for i in 0..pillows {
                let from = -w + step * f64::from(i);
                let x = (from + 70.0, from + step - 70.0);
                m.extra("linen", x, (110.0, 510.0), (top, top + 110.0));
            }
            m.main(
                "fabric",
                (5.0 - w, w - 5.0),
                (d * 0.42, d - 5.0),
                (top, top + 25.0),
            );
        }
        "nightstand" => m.cabinet("wood", 2.0 * w, (60.0, h)),
        "lowboard" => m.cabinet("wood", 600.0, (80.0, h)),
        "wardrobe" => m.cabinet("wood", 500.0, (0.0, h)),
        "shelf" => {
            m.main("wood", (-w, 20.0 - w), (0.0, d), (0.0, h));
            m.main("wood", (w - 20.0, w), (0.0, d), (0.0, h));
            m.main("wood", (20.0 - w, w - 20.0), (0.0, 10.0), (0.0, h));
            let n = (h / 380.0).round().max(1.0);
            for i in 0..=n as usize {
                let z = (h - 20.0) * i as f64 / n;
                m.main("wood", (20.0 - w, w - 20.0), (10.0, d), (z, z + 20.0));
            }
        }
        "kitchen" => {
            m.extra("steel", all, (0.0, d - 60.0), (0.0, 100.0));
            m.cabinet("wood", 600.0, (100.0, h - 40.0));
            m.extra("stone", all, (0.0, d), (h - 40.0, h));
            // hob and sink a third from either end
            if w >= 900.0 {
                let (a, b) = (-w / 2.0, w / 2.0);
                m.extra(
                    "membrane",
                    (a - 290.0, a + 290.0),
                    (60.0, d - 60.0),
                    (h, h + 6.0),
                );
                m.extra(
                    "steel",
                    (b - 250.0, b + 250.0),
                    (90.0, d - 90.0),
                    (h, h + 3.0),
                );
            }
        }
        // a counter: closed to who comes, a ledge to lean on, a desk behind it for who sits there
        "desk" if h > COUNTER => {
            let ledge = (d * 0.4).min(350.0);
            m.main("wood", all, (0.0, 30.0), (0.0, h - 30.0));
            m.main("wood", all, (0.0, ledge), (h - 30.0, h));
            m.main("wood", (30.0 - w, w - 30.0), (30.0, d), (DESK - 30.0, DESK));
            for x in [(-w, 30.0 - w), (w - 30.0, w)] {
                m.main("wood", x, (30.0, d), (0.0, DESK));
                m.main("wood", x, (30.0, ledge), (DESK, h - 30.0));
            }
        }
        "desk" => {
            m.main("wood", all, (0.0, d), (h - 30.0, h));
            m.legs("steel", 50.0, h - 30.0);
        }
        "toilet" => {
            let r = w.min(d / 3.0);
            m.main("ceramic", (30.0 - w, w - 30.0), (0.0, 170.0), (380.0, h));
            m.main("ceramic", (60.0 - w, w - 60.0), (0.0, d - r), (0.0, 200.0));
            // round in front
            let bow = (0..=12).map(|i| {
                let (s, c) = (f64::from(i) * std::f64::consts::PI / 12.0).sine_cosine();
                m.f.at(r * c, d - r + r * s)
            });
            let ends = [m.f.at(-r, 170.0), m.f.at(r, 170.0)];
            let bowl = Profile::poly(bow.chain(ends).collect());
            m.add("ceramic", false, bowl, (200.0, 420.0));
        }
        "basin" => {
            m.main(
                "wood",
                (20.0 - w, w - 20.0),
                (0.0, d - 20.0),
                (h * 0.35, h - 130.0),
            );
            m.extra("ceramic", all, (0.0, d), (h - 130.0, h));
            m.disc(
                "steel",
                (0.0, d * 0.55),
                (d * 0.3).min(w * 0.8),
                (h, h + 2.0),
            );
        }
        "bath" => {
            let hole = |i: Mm| f.rect((i - w, w - i), (i, d - i));
            m.main("ceramic", all, (0.0, d), (0.0, 120.0));
            let rim = Profile::Polygon {
                outer: f.rect(all, (0.0, d)),
                holes: vec![hole(70.0)],
            };
            m.add("ceramic", false, rim, (120.0, h));
        }
        "shower" => {
            m.main("ceramic", all, (0.0, d), (0.0, 40.0));
            m.disc("steel", (0.0, d / 2.0), 45.0, (40.0, 43.0));
            m.extra("glass", all, (d - 10.0, d), (40.0, h));
        }
        "round-table" => {
            let r = w.min(d / 2.0);
            let mid = (0.0, d / 2.0);
            if h < 600.0 {
                m.round("stone", mid, r, (20.0, h));
                m.disc("membrane", mid, r - 30.0, (0.0, 20.0));
            } else {
                m.round("wood", mid, r, (h - 35.0, h));
                m.disc("steel", mid, (r * 0.12).max(40.0), (20.0, h - 35.0));
                m.disc("steel", mid, r * 0.55, (0.0, 20.0));
            }
        }
        "floor-lamp" => {
            let (r, mid) = (w.min(d / 2.0), (0.0, d / 2.0));
            let shade = (h * 0.18).max(200.0).min(h / 2.0);
            m.disc("steel", mid, r * 0.8, (0.0, 20.0));
            m.disc("steel", mid, 11.0, (20.0, h - shade + 20.0));
            m.round("shade", mid, r, (h - shade, h));
        }
        "pendant" => {
            let (r, mid) = (w.min(d / 2.0), (0.0, d / 2.0));
            let (a, b) = heights(t, room.height);
            m.disc("steel", mid, 5.0, (b, room.height.max(b)));
            m.round("shade", mid, r, (a, b));
        }
        "plant" => {
            let (r, mid) = (w.min(d / 2.0), d / 2.0);
            let pot = (h * 0.32).min(420.0);
            m.disc("clay", (0.0, mid), r * 0.62, (0.0, pot));
            m.disc("earth", (0.0, mid), r * 0.56, (pot, pot + 4.0));
            // upright leaves, the inner ones taller
            for i in 0..22 {
                let k = f64::from(i) / 22.0;
                let (s, c) = (2.4 * f64::from(i)).sine_cosine();
                let (x, y) = (r * 0.5 * k.sqrt() * c, mid + r * 0.5 * k.sqrt() * s);
                let half = 26.0 + 9.0 * (1.7 * f64::from(i)).sine();
                let leaf = [(1.0, 0.0), (0.0, 0.13), (-1.0, 0.0), (0.0, -0.13)];
                let leaf = leaf.map(|(u, v)| {
                    let (u, v) = (u * half, v * half);
                    m.f.at(x - u * s - v * c, y + u * c - v * s)
                });
                let top = h - (h - pot) * (0.1 + 0.55 * k) + 60.0 * (3.1 * f64::from(i)).sine();
                let top = top.clamp(pot + 100.0, h);
                m.add("leaf", true, Profile::poly(leaf.to_vec()), (pot, top));
            }
        }
        "corner-sofa" => {
            let a = arm(t.shape, f).unwrap_or(d);
            let (back, seat) = ((a * 0.24).min(230.0), h * 0.52);
            let side: Mm = 160.0_f64.min(w / 6.0);
            let s = if f.left { -1.0 } else { 1.0 };
            let span = |a: Mm, b: Mm| ((s * a).min(s * b), (s * a).max(s * b));
            m.main("fabric", all, (0.0, back), (60.0, h));
            m.main("fabric", span(w - back, w), (back, d), (60.0, h));
            m.main("fabric", span(-w, side - w), (back, a), (60.0, h * 0.75));
            m.main(
                "fabric",
                span(side - w, w - back),
                (back, a),
                (60.0, seat - 130.0),
            );
            m.main(
                "fabric",
                span(w - a, w - back),
                (a, d),
                (60.0, seat - 130.0),
            );
            let long = span(side - w, w - a);
            m.cushions("fabric", long, (back, a), (seat - 130.0, seat));
            let wing = span(w - a, w - back);
            m.main(
                "fabric",
                (wing.0 + 5.0, wing.1 - 5.0),
                (back, d),
                (seat - 130.0, seat),
            );
            m.extra("wood", (90.0 - w, w - 90.0), (90.0, a - 90.0), (0.0, 60.0));
            m.extra(
                "wood",
                span(w - a + 90.0, w - 90.0),
                (a - 90.0, d - 90.0),
                (0.0, 60.0),
            );
        }
        "corner-kitchen" => {
            let a = arm(t.shape, f).unwrap_or(d);
            let s = if f.left { -1.0 } else { 1.0 };
            let span = |a: Mm, b: Mm| ((s * a).min(s * b), (s * a).max(s * b));
            let z = (100.0, h - 40.0);
            m.extra("steel", all, (0.0, a - 60.0), (0.0, 100.0));
            m.extra("steel", span(w - a + 60.0, w), (a - 60.0, d), (0.0, 100.0));
            m.main("wood", all, (0.0, a - 20.0), z);
            m.main("wood", span(w - a + 20.0, w), (a - 20.0, d), z);
            let fronts = |l: Mm| (l / 600.0).round().max(1.0) as usize;
            let (long, short) = (2.0 * w - a, d - a);
            for i in 0..fronts(long) {
                let step = long / fronts(long) as f64;
                let x = -w + step * i as f64;
                let x = span(x + 2.0, x + step - 2.0);
                m.main("wood", x, (a - 20.0, a), (z.0 + 2.0, z.1 - 2.0));
            }
            for i in 0..fronts(short) {
                let step = short / fronts(short) as f64;
                let y = a + step * i as f64;
                let x = span(w - a, w - a + 20.0);
                m.main("wood", x, (y + 2.0, y + step - 2.0), (z.0 + 2.0, z.1 - 2.0));
            }
            m.add(
                "stone",
                true,
                Profile::poly(outline(t.shape, f, 0.0)),
                (h - 40.0, h),
            );
            // the sink in the long arm, the hob in the short one
            let x = -a / 2.0;
            m.extra(
                "steel",
                span(x - 250.0, x + 250.0),
                (90.0, a - 90.0),
                (h, h + 3.0),
            );
            if short >= 600.0 {
                let y = (a + d) / 2.0;
                let x = span(w - a + 60.0, w - 60.0);
                m.extra("membrane", x, (y - 290.0, y + 290.0), (h, h + 6.0));
            }
        }
        "office-chair" => {
            let (r, mid) = (w.min(d / 2.0), (0.0, d / 2.0));
            m.disc("steel", mid, r * 0.95, (30.0, 60.0));
            m.disc("steel", mid, 28.0, (60.0, h * 0.47));
            m.main(
                "fabric",
                (60.0 - w, w - 60.0),
                (90.0, d - 20.0),
                (h * 0.47, h * 0.54),
            );
            m.main("fabric", (90.0 - w, w - 90.0), (30.0, 90.0), (h * 0.5, h));
        }
        "open-wardrobe" => {
            for x in [(-w, 25.0 - w), (w - 25.0, w)] {
                m.main("wood", x, (0.0, d), (0.0, h));
            }
            let inner = (25.0 - w, w - 25.0);
            m.main("wood", inner, (0.0, 12.0), (0.0, h));
            for z in [(60.0, 85.0), (h - 25.0, h), (h * 0.84, h * 0.84 + 25.0)] {
                m.main("wood", inner, (12.0, d), z);
            }
            let rail = h * 0.78;
            m.extra(
                "steel",
                inner,
                (d / 2.0 - 12.0, d / 2.0 + 12.0),
                (rail, rail + 24.0),
            );
            let stuffs = ["linen", "clay", "steel", "carpet", "leaf"];
            let n = ((2.0 * w - 160.0) / 75.0).max(1.0) as usize;
            for i in 0..n {
                let x = 80.0 - w + 75.0 * i as f64;
                let low = rail - [650.0, 820.0, 700.0, 980.0][i % 4];
                let z = (low.max(100.0), rail - 30.0);
                m.extra(stuffs[i * 3 % 5], (x, x + 38.0), (d * 0.12, d * 0.88), z);
            }
        }
        "washer" => {
            m.main("ceramic", all, (0.0, d - 15.0), (0.0, h));
            m.extra(
                "steel",
                (110.0 - w, w - 110.0),
                (d - 15.0, d),
                (h * 0.25, h * 0.7),
            );
            m.extra(
                "membrane",
                (20.0 - w, w - 20.0),
                (d - 15.0, d),
                (h * 0.82, h * 0.95),
            );
        }
        "balcony-set" => {
            let mid = (0.0, d / 2.0);
            m.round("wood", mid, (d / 2.0).min(w * 0.4), (h - 25.0, h));
            m.disc("steel", mid, 25.0, (20.0, h - 25.0));
            m.disc("steel", mid, d * 0.3, (0.0, 20.0));
            // a chair on either side, looking at the table
            for s in [-1.0, 1.0] {
                let span = |a: Mm, b: Mm| ((s * a).min(s * b), (s * a).max(s * b));
                let y = (d / 2.0 - 210.0, d / 2.0 + 210.0);
                m.main("wood", span(w - 420.0, w), y, (h * 0.58, h * 0.62));
                m.main("wood", span(w - 25.0, w), y, (h * 0.62, h * 1.1));
                for x in [span(w - 420.0, w - 395.0), span(w - 25.0, w)] {
                    for y in [(y.0, y.0 + 25.0), (y.1 - 25.0, y.1)] {
                        m.extra("steel", x, y, (0.0, h * 0.58));
                    }
                }
            }
        }
        "box" => m.main("wood", all, (0.0, d), (0.0, h)),
        "tank" => {
            // under a ceiling there is room for a hand over it
            let z = heights(t, room.height);
            m.main("ceramic", all, (0.0, d), z);
            let r = w.min(d / 2.0) * 0.45;
            m.disc("charcoal", (0.0, d / 2.0), r, (z.1, z.1 + 40.0));
        }
        "boiler" => {
            let z = heights(t, room.height);
            m.main("ceramic", all, (0.0, d), z);
            let mid = z.0 + h * 0.3;
            m.extra("charcoal", (-90.0, 90.0), (d, d + 4.0), (mid, mid + 60.0));
            // flow and return down to the floor
            for x in [-60.0, 60.0] {
                if z.0 > 0.0 {
                    m.disc("steel", (x, d / 2.0), 11.0, (0.0, z.0));
                }
            }
        }
        "air-unit" => {
            // on a frame, with doors in front and four short ducts on top where there is room
            m.extra(
                "charcoal",
                (30.0 - w, w - 30.0),
                (30.0, d - 30.0),
                (0.0, 100.0),
            );
            m.main("steel", all, (0.0, d), (100.0, h));
            let n = ((w * 2.0 / 700.0).round()).max(1.0);
            let each = w * 2.0 / n;
            for k in 0..n as usize {
                let x = -w + each * k as f64;
                let door = (x + 20.0, x + each - 20.0);
                m.extra("white", door, (d, d + 6.0), (130.0, h - 30.0));
            }
            let r = (w / 2.0).min(d) * 0.18;
            for (x, y) in [(-0.5, 0.28), (0.5, 0.28), (-0.5, 0.72), (0.5, 0.72)] {
                m.disc("steel", (w * x, d * y), r, (h, h + 60.0));
            }
        }
        "cooler" => {
            let z = heights(t, room.height);
            m.main("ceramic", all, (0.0, d), z);
            // the slot the cold air comes out of
            let slot = (40.0 - w, w - 40.0);
            m.extra("charcoal", slot, (d, d + 3.0), (z.0 + 25.0, z.0 + 55.0));
        }
        "manifold" => {
            let z = heights(t, room.height);
            m.main("steel", all, (0.0, d), z);
            m.extra(
                "white",
                (12.0 - w, w - 12.0),
                (d, d + 4.0),
                (z.0 + 12.0, z.1 - 12.0),
            );
        }
        "meter" => {
            let z = heights(t, room.height);
            let mid = (z.0 + z.1) / 2.0;
            m.main("steel", all, (d * 0.35, d * 0.65), (mid - 12.0, mid + 12.0));
            m.extra(
                "brass",
                (-50.0, 50.0),
                (d * 0.15, d),
                (mid - 45.0, mid + 45.0),
            );
            for x in [-w + 20.0, w - 20.0] {
                m.disc("steel", (x, d / 2.0), 11.0, (0.0, mid));
            }
        }
        "radiator" => {
            let z = heights(t, room.height);
            for y in [(d * 0.3, d * 0.3 + 15.0), (d - 15.0, d)] {
                m.main("steel", all, y, z);
            }
            // what warms the air between them, and what holds it at the wall
            let n = ((2.0 * w - 60.0) / 80.0).max(1.0) as usize;
            let every = (2.0 * w - 60.0) / n as f64;
            for i in 0..n {
                let x = 30.0 - w + every * (i as f64 + 0.5);
                let y = (d * 0.3 + 15.0, d - 15.0);
                m.main("steel", (x - 3.0, x + 3.0), y, (z.0 + 30.0, z.1 - 10.0));
            }
            for x in [-w * 0.7, w * 0.7] {
                let y = (0.0, d * 0.3);
                m.main("steel", (x - 15.0, x + 15.0), y, (z.0 + 40.0, z.1 - 40.0));
            }
        }
        "lounger" => {
            let (seat, rail, head) = (h * 0.38, 45.0, d * 0.36);
            for x in [(-w, rail - w), (w - rail, w)] {
                m.main("wood", x, (0.0, d), (seat - 100.0, seat - 40.0));
            }
            m.legs("wood", rail, seat - 100.0);
            let inner = (rail - w, w - rail);
            m.main("wood", inner, (head, d), (seat - 70.0, seat - 45.0));
            m.extra("linen", inner, (head, d - 10.0), (seat - 45.0, seat + 30.0));
            // the back leans: strips, each higher than the next
            let n = 40;
            for i in 0..n {
                let (a, b) = (f64::from(i) / f64::from(n), f64::from(i + 1) / f64::from(n));
                let top = h - (h - seat - 30.0) * b;
                let y = (head * a, head * b);
                m.extra("linen", inner, y, (top - 75.0, top));
                m.main("wood", inner, y, (top - 100.0, top - 75.0));
            }
        }
        "parasol" => {
            let (r, mid) = (w.min(d / 2.0), (0.0, d / 2.0));
            m.disc("steel", mid, 260.0, (0.0, 60.0));
            m.disc("wood", mid, 24.0, (60.0, h));
            // a flat cone of cloth
            let n = 24;
            let rise = CANOPY / f64::from(n);
            for i in 0..n {
                let z = h - CANOPY + rise * f64::from(i);
                let r = r * (1.0 - f64::from(i) / f64::from(n));
                m.add(
                    "linen",
                    false,
                    Profile::Circle {
                        center: m.f.at(mid.0, mid.1),
                        radius: r.max(30.0),
                    },
                    (z, z + rise),
                );
            }
        }
        // a low one, for a hall, has no back: a cushion on a box open to the front
        "bench" if h < 600.0 => {
            m.main("wood", all, (0.0, d), (h - 75.0, h - 45.0));
            m.main("wood", all, (0.0, d), (60.0, 85.0));
            for x in [(-w, 30.0 - w), (w - 30.0, w)] {
                m.main("wood", x, (0.0, d), (0.0, h - 75.0));
            }
            m.main("fabric", (8.0 - w, w - 8.0), (8.0, d - 8.0), (h - 45.0, h));
        }
        "bench" => {
            let seat = h * 0.54;
            let slats = |from: Mm, to: Mm, n: u32| {
                let one = (to - from) / f64::from(n);
                (0..n)
                    .map(move |i| from + one * f64::from(i))
                    .map(move |a| (a, a + one - 12.0))
            };
            for y in slats(50.0, d, 5) {
                m.main("wood", all, y, (seat - 30.0, seat));
            }
            for z in slats(seat + 90.0, h + 12.0, 3) {
                m.main("wood", all, (0.0, 28.0), z);
            }
            for x in [(60.0 - w, 110.0 - w), (w - 110.0, w - 60.0)] {
                m.extra("steel", x, (28.0, 50.0), (0.0, h));
                m.extra("steel", x, (d - 60.0, d - 30.0), (0.0, seat - 30.0));
                m.extra("steel", x, (50.0, d - 30.0), (seat - 55.0, seat - 30.0));
            }
        }
        "planter" => {
            let pot = (h * 0.45).min(450.0);
            m.main("clay", all, (0.0, d), (0.0, pot));
            m.extra(
                "earth",
                (25.0 - w, w - 25.0),
                (25.0, d - 25.0),
                (pot, pot + 4.0),
            );
            let n = (2.0 * w / 45.0) as usize;
            for i in 0..n {
                let k = f64::from(i as u32);
                let x = -w + 50.0 + (2.0 * w - 100.0) * k / (n.max(2) - 1) as f64;
                let y = d / 2.0 + (d / 2.0 - 60.0) * (2.4 * k).sine();
                let (s, c) = (1.9 * k).sine_cosine();
                let leaf = [(1.0, 0.0), (0.0, 0.14), (-1.0, 0.0), (0.0, -0.14)];
                let leaf = leaf.map(|(u, v)| {
                    let (u, v) = (u * 40.0, v * 40.0);
                    m.f.at(x + u * c - v * s, y + u * s + v * c)
                });
                let top = h - (h - pot) * 0.4 * (3.1 * k).sine().abs();
                m.add("leaf", true, Profile::poly(leaf.to_vec()), (pot, top));
            }
        }
        "art" | "mirror" => {
            let (a, b) = heights(t, room.height);
            for (x, z) in [
                (all, (a, a + 18.0)),
                (all, (b - 18.0, b)),
                ((-w, 18.0 - w), (a + 18.0, b - 18.0)),
                ((w - 18.0, w), (a + 18.0, b - 18.0)),
            ] {
                m.main("wood", x, (0.0, d), z);
            }
            let (inner, tall) = ((18.0 - w, w - 18.0), b - a);
            if t.shape == "mirror" {
                m.extra("mirror", inner, (0.0, 12.0), (a + 18.0, b - 18.0));
                return m.parts;
            }
            m.extra("paper", inner, (0.0, 12.0), (a + 18.0, b - 18.0));
            // two plain fields of colour
            let field = |k: (f64, f64)| (a + tall * k.0, a + tall * k.1);
            m.extra(
                "clay",
                (-w * 0.5, w * 0.15),
                (12.0, 13.0),
                field((0.3, 0.72)),
            );
            m.extra(
                "leaf",
                (-w * 0.1, w * 0.5),
                (12.0, 14.0),
                field((0.22, 0.46)),
            );
        }
        "panel" => {
            let h = heights(t, room.height).1;
            m.extra("membrane", all, (0.0, 12.0), (0.0, h));
            // slats 32 wide, a little more or less apart so that they end with the wall
            let n = ((2.0 * w - 32.0) / 52.0).round().max(1.0);
            let step = (2.0 * w - 32.0) / n;
            for i in 0..=n as usize {
                let x = -w + step * i as f64;
                m.main("wood", (x, x + 32.0), (12.0, d), (0.0, h - 60.0));
            }
            m.extra(
                "light",
                (20.0 - w, w - 20.0),
                (12.0, 20.0),
                (h - 45.0, h - 25.0),
            );
        }
        "curtain" => {
            let h = heights(t, room.height).1;
            let mut cloth: Vec<Span> = Vec::new();
            let mut add = |a: Mm, b: Mm| {
                let (a, b) = (a.max(-w), b.min(w));
                match cloth.last_mut() {
                    // two that meet are one
                    Some(last) if a < last.1 => last.1 = last.1.max(b),
                    _ if b - a > 60.0 => cloth.push((a, b)),
                    _ => {}
                }
            };
            let windows = room.behind(f);
            for (a, b) in &windows {
                add(a - CLOTH, a + LAP);
                add(b - LAP, b + CLOTH);
            }
            if windows.is_empty() {
                add(-w, w);
            }
            for x in cloth {
                m.cloth(x, (12.0, h - 25.0));
            }
            m.extra(
                "steel",
                all,
                (d / 2.0 - 12.0, d / 2.0 + 12.0),
                (h - 25.0, h),
            );
        }
        _ => m.main("carpet", all, (0.0, d), (0.0, h)),
    }
    m.parts
}

/// The whole of a piece as a box, for whatever keeps clear of it.
pub fn body(t: &PieceType, f: &Frame, floor: Mm, height: Mm) -> Prism {
    let (z0, z1) = heights(t, height);
    Prism {
        profile: Profile::poly(outline(t.shape, f, 0.0)),
        z0: floor + z0,
        z1: floor + z1,
    }
}

/// Where the ceiling is over a piece in a room under a slope: a lamp hangs from its middle, anything
/// else ends where the slope is lowest over it.
fn under_slope(t: &PieceType, f: &Frame, space: &Item) -> Option<Mm> {
    let (w, d) = (f.width * 0.49, f.depth);
    let all = match t.shape {
        "pendant" => vec![f.at(0.0, d / 2.0)],
        _ => [(-w, 1.0), (w, 1.0), (-w, d), (w, d)]
            .map(|(x, y)| f.at(x, y))
            .to_vec(),
    };
    all.into_iter()
        .filter_map(|q| space.over(q))
        .reduce(Mm::min)
}

/// Gives every piece its place and its shape, after the rooms.
pub fn set(p: &Project, items: &mut [Item]) {
    let mut rooms = Rooms::default();
    for (i, at) in frames(p, items) {
        let e = &p.elements[i];
        if let (Ok(f), Some(of), ElementData::Piece(x)) =
            (at, e.type_name().and_then(|n| p.types.piece(n)), &e.data)
        {
            let mut room = rooms.of(p, items, &e.level, &x.room).clone();
            let mut spaces = p.numbered_on(&e.level);
            let space = spaces.find(|(_, s)| s.kind() == Kind::Space && s.name == x.room);
            let space = space.map(|(j, _)| &items[j]);
            if let Some(over) = space.and_then(|s| under_slope(&of, &f, s)) {
                room.height = over - room.floor;
            }
            let up = match &x.place {
                PiecePlace::Free(x) => x.up,
                _ => 0.0,
            };
            let raised = |s: &mut Prism| (s.z0, s.z1) = (s.z0 + up, s.z1 + up);
            items[i].solids = vec![body(&of, &f, room.floor, room.height)];
            items[i].parts = parts(&of, &f, &room);
            items[i].solids.iter_mut().for_each(raised);
            for part in &mut items[i].parts {
                part.solids.iter_mut().for_each(raised);
                let look = p.types.stuff(of.shape, !part.own, &part.material);
                part.look = look.map(str::to_string);
            }
        }
    }
}

/// One sees all of oneself in a mirror so high, which stands low on its wall (mm).
const TALL_GLASS: Mm = 1400.0;

/// What most of a piece is made of.
pub fn material(types: &Types, name: &str) -> &'static str {
    match types.piece(name).map_or("", |t| t.shape) {
        "sofa" | "corner-sofa" | "armchair" | "chair" | "office-chair" | "bed" => "fabric",
        "toilet" | "basin" | "bath" | "shower" | "washer" => "ceramic",
        "rug" => "carpet",
        "curtain" => "sheer",
        "round-table" => "stone",
        "floor-lamp" | "pendant" => "shade",
        "plant" => "leaf",
        "parasol" => "linen",
        "planter" => "clay",
        "radiator" | "meter" | "fuseboard" | "manifold" | "air-unit" => "steel",
        "boiler" | "cooler" | "tank" => "ceramic",
        _ => "wood",
    }
}
