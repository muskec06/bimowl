// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Paving higher or lower than the ground beside it: the walls that hold the earth, the guard on
//! them, and the earth that is moved. How thick and how deep such a wall must be is not said
//! here (D-009).

use crate::roof::clip;
use crate::site::{Body, PROUD, Piece, ends, outer};
use crate::{Prism, Profile};
use bimowl_core::model::{Descent, FALL, Look, Mm, Patch, Path, Point2, Project};

/// A wall that holds earth stands this much out of it.
const HEAD: Mm = 100.0;
/// Its foot is this far under the lower side.
const FOOT: Mm = 800.0;
/// How thick a guard is drawn.
const GUARD: Mm = 40.0;

/// What paving with a height of its own needs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Terrace {
    /// `paving.1` has the number 1.
    pub number: usize,
    /// Sides with a wall.
    pub sides: Vec<Look>,
    /// Walls: length in m, m³, and how high the earth is that they hold at most, in mm.
    pub length: f64,
    pub volume: f64,
    pub high: Mm,
    /// Length of the guard in m.
    pub guard: f64,
    /// Earth dug away and filled in, in m³: from the ground to the paving, with the walls.
    pub cut: f64,
    pub fill: f64,
    pub ways: Vec<Down>,
}

/// Steps or a slope from its edge to the ground.
#[derive(Debug, Clone, PartialEq)]
pub struct Down {
    pub side: Look,
    pub kind: Descent,
    /// Width and length in plan, in m, from the outside of the wall.
    pub width: f64,
    pub length: f64,
    /// Steps: how many risers, their height and the length of a tread in mm.
    pub risers: usize,
    pub riser: Mm,
    pub going: Mm,
    /// A drive or a ramp: percent.
    pub slope: f64,
}

/// The ways of a paving that run; those that cannot are errors of the model.
pub fn paths(p: &Project, x: &Patch) -> Vec<(Descent, Look, Path)> {
    let all = x.ways.iter();
    all.filter_map(|w| Some((w.kind, w.side, p.path(x, w).ok()?)))
        .collect()
}

/// Every paving with a wall or a `level`.
pub fn terraces(p: &Project) -> Vec<Terrace> {
    let paving = p.site.patches.iter().filter(|x| x.rim.is_none());
    let own = paving.enumerate().filter(|(_, x)| own(x));
    own.filter_map(|(i, x)| terrace(p, x, i + 1)).collect()
}

/// What a part of a terrace is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sort {
    Wall,
    Guard,
    Steps,
    Drive,
    /// A slope for people.
    Ramp,
    /// Earth dug away and filled in.
    Cut,
    Fill,
    Hedge,
    Fence,
    /// A bed of plants.
    Bed,
    /// A lamp of the garden.
    Light,
    /// One that the model names.
    Tree,
}

impl Sort {
    /// Stands in the garden, not at a terrace.
    pub fn garden(self) -> bool {
        matches!(
            self,
            Sort::Hedge | Sort::Fence | Sort::Bed | Sort::Light | Sort::Tree
        )
    }

    pub const ALL: [Sort; 12] = [
        Sort::Wall,
        Sort::Guard,
        Sort::Steps,
        Sort::Drive,
        Sort::Ramp,
        Sort::Cut,
        Sort::Fill,
        Sort::Hedge,
        Sort::Fence,
        Sort::Bed,
        Sort::Light,
        Sort::Tree,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Sort::Wall => "wall",
            Sort::Guard => "guard",
            Sort::Steps => "steps",
            Sort::Drive => "drive",
            Sort::Ramp => "ramp",
            Sort::Cut => "cut",
            Sort::Fill => "fill",
            Sort::Hedge => "hedge",
            Sort::Fence => "fence",
            Sort::Bed => "bed",
            Sort::Light => "light",
            Sort::Tree => "tree",
        }
    }

    pub fn parse(s: &str) -> Option<Sort> {
        Sort::ALL.into_iter().find(|x| x.name() == s)
    }
}

/// One thing a terrace needs: the wall on a side, the guard on it, a way with its steps, or earth.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// `terrace.1.south`, `terrace.1.south.guard`, `steps.1.east`, `terrace.1.cut`
    pub name: String,
    pub sort: Sort,
    /// Material word; empty for earth.
    pub look: String,
    /// Its shape in plan, the box around it in an import; empty for earth.
    pub strip: Vec<Point2>,
    pub pieces: Vec<Piece>,
    /// In m, m² in plan and m³; 0 where it is not counted.
    pub length: f64,
    pub area: f64,
    pub volume: f64,
    pub risers: usize,
    /// Of a hedge or a bed, where the model says how many a metre or m2 takes.
    pub plants: usize,
}

/// The parts of every terrace.
pub fn parts(p: &Project) -> Vec<Part> {
    let paving = p.site.patches.iter().filter(|x| x.rim.is_none());
    let all = paving.enumerate().filter(|(_, x)| own(x));
    let mut all: Vec<Part> = all.flat_map(|(i, x)| made(p, x, i + 1)).collect();
    all.extend(crate::borders::parts(p));
    all
}

fn own(x: &Patch) -> bool {
    x.wall.is_some() || x.level.is_some() || !x.ways.is_empty()
}

fn volume(b: &Piece) -> f64 {
    match &b.solid.profile {
        Profile::Polygon { outer, .. } => under(outer, |q| b.top(q) - b.foot(q)) / 1e9,
        Profile::Circle { .. } => 0.0,
    }
}

fn made(p: &Project, x: &Patch, number: usize) -> Vec<Part> {
    let (Some(top), Some(all)) = (p.patch_top(x), outer(p, x)) else {
        return Vec::new();
    };
    let mut out: Vec<Part> = Vec::new();
    let mut put = |name: String, sort: Sort, look: &str, strip: &[Point2], pieces: Vec<Piece>| {
        let bulk = pieces.iter().map(volume).sum();
        let long = pieces.iter().map(long).sum::<f64>() / 1000.0;
        let part = Part {
            name,
            sort,
            look: look.to_string(),
            strip: strip.to_vec(),
            length: long,
            area: 0.0,
            volume: if sort == Sort::Wall { bulk } else { 0.0 },
            risers: 0,
            plants: 0,
            pieces,
        };
        if !part.pieces.is_empty() {
            out.push(part);
        }
    };
    let over = |q: Point2| p.earth(q) - top;
    let mut cut = under(&clip(&all, over), over) / 1e9;
    let mut fill = under(&clip(&all, |q| -over(q)), |q| -over(q)) / 1e9;
    for s in walls(p, x) {
        let name = format!("terrace.{number}.{}", s.side.name());
        let guard = format!("{name}.guard");
        put(name, Sort::Wall, "concrete", &s.strip, s.pieces);
        put(guard, Sort::Guard, "glass", &s.strip, s.guard);
    }
    let look = if x.look == "grass" { "paving" } else { &x.look };
    let mut ways = Vec::new();
    let mut seen: Vec<Look> = Vec::new();
    for (kind, side, path) in paths(p, x) {
        seen.push(side);
        let more = match seen.iter().filter(|s| **s == side).count() {
            1 => String::new(),
            n => format!(".{n}"),
        };
        let sort = match kind {
            Descent::Steps => Sort::Steps,
            Descent::Drive => Sort::Drive,
            Descent::Ramp => Sort::Ramp,
        };
        let word = kind.name();
        let name = format!("{number}.{}{more}", side.name());
        let built = way(p, x, &path);
        for b in &built.treads {
            let Profile::Polygon { outer, .. } = &b.solid.profile else {
                continue;
            };
            let over = |q: Point2| p.earth(q) - (b.top(q) - PROUD);
            cut += under(&clip(outer, over), over) / 1e9;
            fill += under(&clip(outer, |q| -over(q)), |q| -over(q)) / 1e9;
        }
        let whole = path.ring((0.0, path.width), (path.sill, path.reach()));
        let t = cheek(x);
        let wide = path.ring((-t, path.width + t), (path.sill, path.reach()));
        let own = format!("{word}.{name}");
        put(own.clone(), sort, look, &whole, built.treads);
        ways.push((own, path));
        let name = format!("terrace.{name}.{word}");
        put(name.clone(), Sort::Wall, "concrete", &wide, built.cheeks);
        let name = format!("{name}.guard");
        put(name, Sort::Guard, "glass", &wide, built.guard);
    }
    for (name, path) in ways {
        // a single step has no treads: nothing is built outside the wall
        if let Some(x) = out.iter_mut().find(|x| x.name == name) {
            x.length = (path.reach() - path.sill) / 1000.0;
            x.area = x.length * path.width / 1000.0;
            x.risers = path.risers;
        }
    }
    // a wall is as long as the side it stands on, in however many pieces
    for s in walls(p, x) {
        let name = format!("terrace.{number}.{}", s.side.name());
        if let Some(x) = out.iter_mut().find(|x| x.name == name) {
            x.length = s.length / 1000.0;
        }
    }
    for (sort, volume) in [(Sort::Cut, cut), (Sort::Fill, fill)] {
        if volume > 0.0 {
            out.push(Part {
                name: format!("terrace.{number}.{}", sort.name()),
                sort,
                look: String::new(),
                strip: Vec::new(),
                pieces: Vec::new(),
                length: 0.0,
                area: 0.0,
                volume,
                risers: 0,
                plants: 0,
            });
        }
    }
    out
}

fn terrace(p: &Project, x: &Patch, number: usize) -> Option<Terrace> {
    p.patch_top(x)?;
    let mut t = Terrace {
        number,
        ..Terrace::default()
    };
    for s in made(p, x, number) {
        match s.sort {
            Sort::Wall => {
                t.length += s.length;
                t.volume += s.volume;
            }
            Sort::Guard => t.guard += s.length,
            Sort::Cut => t.cut += s.volume,
            Sort::Fill => t.fill += s.volume,
            Sort::Steps | Sort::Drive | Sort::Ramp => {}
            Sort::Hedge | Sort::Fence | Sort::Bed | Sort::Light | Sort::Tree => {}
        }
    }
    for s in walls(p, x) {
        t.sides.push(s.side);
        t.high = t.high.max(s.high);
    }
    for (kind, side, path) in paths(p, x) {
        let steps = kind == Descent::Steps;
        t.ways.push(Down {
            side,
            kind,
            width: path.width / 1000.0,
            length: (path.reach() - path.sill) / 1000.0,
            risers: path.risers,
            riser: if steps { path.riser() } else { 0.0 },
            going: path.going,
            slope: if steps { 0.0 } else { path.slope() },
        });
    }
    Some(t)
}

/// The volume over a convex outline under a plane of these heights.
fn under(ring: &[Point2], height: impl Fn(Point2) -> Mm) -> f64 {
    let mut sum = 0.0;
    for i in 1..ring.len().saturating_sub(1) {
        let (a, b, c) = (ring[0], ring[i], ring[i + 1]);
        let area = ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)).abs() / 2.0;
        sum += area * (height(a) + height(b) + height(c)) / 3.0;
    }
    sum
}

/// The longer side of a guard in plan.
fn long(b: &Piece) -> Mm {
    let Profile::Polygon { outer, .. } = &b.solid.profile else {
        return 0.0;
    };
    let (x, y) = (
        ends(outer.iter().map(|q| q.x)),
        ends(outer.iter().map(|q| q.y)),
    );
    (x.1 - x.0).max(y.1 - y.0)
}

/// What a way is made of.
struct Built {
    treads: Vec<Piece>,
    /// The walls that hold the earth beside a way that climbs.
    cheeks: Vec<Piece>,
    guard: Vec<Piece>,
}

/// The walls beside a way are as thick as that of the paving, or this.
const CHEEK: Mm = 200.0;

/// A guard on steps stands this far from their side.
const INSET: Mm = 10.0;

/// The line a hand follows down a way, over the edges of its treads, in as few straight pieces as
/// it has: how far out, and how high.
fn rail(path: &Path) -> Vec<((Mm, Mm), (Mm, Mm))> {
    let mut out: Vec<((Mm, Mm), (Mm, Mm))> = Vec::new();
    let mut add = |a: (Mm, Mm), b: (Mm, Mm)| {
        if b.0 - a.0 < 1.0 {
            return;
        }
        let k = |a: (Mm, Mm), b: (Mm, Mm)| (b.1 - a.1) / (b.0 - a.0);
        match out.last_mut() {
            Some(l) if (k(l.0, l.1) - k(a, b)).abs() < 1e-6 => l.1 = b,
            _ => out.push((a, b)),
        }
    };
    let mut z = path.top;
    for t in &path.treads {
        if path.risers == 0 {
            add((t.from, t.z.0), (t.to, t.z.1));
            continue;
        }
        // a landing is level after the length of a tread
        let nose = t.to.min(t.from + path.going.max(GUARD));
        add((t.from, z), (nose, t.z.0));
        add((nose, t.z.0), (t.to, t.z.0));
        z = t.z.0;
    }
    out
}

fn cheek(x: &Patch) -> Mm {
    x.wall.unwrap_or(CHEEK)
}

fn way(p: &Project, x: &Patch, path: &Path) -> Built {
    let mut out = Built {
        treads: Vec::new(),
        cheeks: Vec::new(),
        guard: Vec::new(),
    };
    let w = path.width;
    let thick = cheek(x);
    // a plane that goes with the ground, so much over it
    let ground = |ring: Vec<Point2>, more: Mm, z0: Option<Mm>| {
        let at = p.lie();
        let z1 = p.earth(at.map_or(ring[0], |l| l.0)) + more;
        let mut piece = Piece {
            solid: Prism {
                profile: Profile::poly(ring.clone()),
                z0: 0.0,
                z1,
            },
            lean: at,
            band: z0.is_none(),
        };
        piece.solid.z0 = z0.unwrap_or_else(|| z1 - x.guard.unwrap_or(0.0));
        piece
    };
    // one guard goes on from the first to the last such place
    let mut open: [Option<(Mm, Mm)>; 2] = [None; 2];
    let line = match path.up() {
        true => {
            let u = (thick + GUARD) / 2.0;
            [(-u, -u + GUARD), (w + u - GUARD, w + u)]
        }
        false => [(INSET, INSET + GUARD), (w - INSET - GUARD, w - INSET)],
    };
    let step = if path.risers > 0 { path.riser() } else { 0.0 };
    // one holds on to it on a ramp, however low that is
    let fall = if path.kind == Descent::Ramp {
        0.0
    } else {
        FALL
    };
    for t in &path.treads {
        let v = (t.from, t.to);
        let k = (t.z.1 - t.z.0) / (t.to - t.from).max(1.0);
        let at = path.point(0.0, t.from);
        let lean = (k != 0.0).then(|| (at, Point2::new(path.out.x * k, path.out.y * k)));
        let ring = path.ring((0.0, w), v);
        let low = ends(ring.iter().map(|q| p.earth(*q))).0;
        let low = low.min(t.z.0).min(t.z.1) - crate::site::THICK;
        let tread = Piece {
            solid: Prism {
                profile: Profile::poly(ring),
                z0: low,
                z1: t.z.0 + PROUD,
            },
            lean,
            band: false,
        };
        // how far one falls beside it
        let over = |q: Point2| match path.up() {
            true => p.earth(q) - (tread.top(q) - PROUD) - fall,
            false => (tread.top(q) - PROUD) - p.earth(q) - fall,
        };
        if x.guard.is_some() {
            for (u, open) in line.into_iter().zip(&mut open) {
                let far = clip(&path.ring(u, v), over);
                if far.len() > 2 && Profile::poly(far.clone()).area() > 100.0 {
                    let along = |q: &Point2| {
                        let (x, y) = (q.x - path.corner.x, q.y - path.corner.y);
                        x * path.out.x + y * path.out.y
                    };
                    let (from, to) = ends(far.iter().map(along));
                    *open = Some(open.map_or((from, to), |o| (o.0.min(from), o.1.max(to))));
                }
            }
        }
        out.treads.push(tread);
    }
    for (u, v) in line.into_iter().zip(open) {
        let (Some(v), Some(h)) = (v, x.guard) else {
            continue;
        };
        if path.up() {
            out.guard.push(ground(path.ring(u, v), HEAD + h, None));
            continue;
        }
        for (a, b) in rail(path) {
            let (from, to) = (a.0.max(v.0), b.0.min(v.1));
            if to - from < 1.0 {
                continue;
            }
            let k = (b.1 - a.1) / (b.0 - a.0);
            out.guard.push(Piece {
                solid: Prism {
                    profile: Profile::poly(path.ring(u, (from, to))),
                    // into the steps, that no gap is left under it
                    z0: a.1 - step,
                    z1: a.1 + h,
                },
                lean: Some((
                    path.point(0.0, a.0),
                    Point2::new(path.out.x * k, path.out.y * k),
                )),
                band: true,
            });
        }
    }
    if path.up() && path.reach() > path.sill {
        for u in [(-thick, 0.0), (w, w + thick)] {
            let ring = path.ring(u, (path.sill, path.reach()));
            out.cheeks.push(ground(ring, HEAD, Some(path.top - FOOT)));
        }
    }
    out
}

/// Holes in the ground stop this short of the edge of the plot.
const HAIR: Mm = 1.0;

/// What a way that climbs takes of the ground, with the walls beside it.
pub(crate) fn dug(p: &Project, x: &Patch) -> Vec<Vec<Point2>> {
    let up = paths(p, x).into_iter().filter(|(.., w)| w.up());
    let up = up.filter(|(.., w)| w.reach() > w.sill);
    let t = cheek(x);
    up.map(|(.., w)| w.ring((-t, w.width + t), (0.0, w.reach() - HAIR)))
        .collect()
}

struct Side {
    side: Look,
    strip: Vec<Point2>,
    length: Mm,
    high: Mm,
    pieces: Vec<Piece>,
    guard: Vec<Piece>,
}

fn walls(p: &Project, x: &Patch) -> Vec<Side> {
    let (Some(w), Some((c, d)), Some(top)) = (x.wall, p.patch(x), p.patch_top(x)) else {
        return Vec::new();
    };
    let held: Vec<_> = p.beside(x).into_iter().filter(|b| b.steps()).collect();
    let has = |l: Look| held.iter().any(|b| b.side == l);
    // the ones along x go round the corners
    let (west, east) = (
        c.x - if has(Look::West) { w } else { 0.0 },
        d.x + if has(Look::East) { w } else { 0.0 },
    );
    let over = |q: Point2| p.earth(q) - top;
    let ways = paths(p, x);
    let made = held.iter().map(|b| {
        // from, to, and the strip `off` the paving and `thick`
        let strip = |off: Mm, thick: Mm| {
            let (a, b) = match b.side {
                Look::South => (
                    Point2::new(west, c.y - off - thick),
                    Point2::new(east, c.y - off),
                ),
                Look::North => (
                    Point2::new(west, d.y + off),
                    Point2::new(east, d.y + off + thick),
                ),
                Look::West => (
                    Point2::new(c.x - off - thick, c.y),
                    Point2::new(c.x - off, d.y),
                ),
                Look::East => (
                    Point2::new(d.x + off, c.y),
                    Point2::new(d.x + off + thick, d.y),
                ),
            };
            crate::site::rect(a, b)
        };
        let own = strip(0.0, w);
        let along = |q: &Point2| if b.side.dir().x == 0.0 { q.x } else { q.y };
        let extent = ends(own.iter().map(along));
        let foot = ends(own.iter().map(|q| p.earth(*q))).0.min(top) - FOOT;
        // above the paving its head goes with the ground, below it is level
        // without the ways through it
        let gaps: Vec<(Mm, Mm)> = (ways.iter())
            .filter(|(_, side, _)| *side == b.side)
            .map(|(.., w)| {
                let u = along(&w.corner);
                (u, u + w.width)
            })
            .collect();
        let between = |ring: &[Point2]| -> Vec<Vec<Point2>> {
            let mut free = vec![ring.to_vec()];
            for (from, to) in &gaps {
                let cut = free
                    .iter()
                    .flat_map(|r| [clip(r, |q| from - along(&q)), clip(r, |q| along(&q) - to)]);
                free = cut.filter(|r| r.len() > 2).collect();
            }
            free
        };
        let part = |ring: &[Point2], more: Mm, z0: Option<Mm>| {
            let parts = [(clip(ring, over), true), (clip(ring, |q| -over(q)), false)];
            let made = parts.into_iter().filter(|(v, _)| {
                let e = Profile::poly(v.clone());
                v.len() > 2 && e.area() > 100.0
            });
            let made = made.map(|(v, up)| {
                let (z1, lean) = match (up, p.lie()) {
                    (true, Some((at, k))) => (p.earth(at) + HEAD, Some((at, k))),
                    (true, None) => (p.earth(v[0]) + HEAD, None),
                    (false, _) => (top + PROUD, None),
                };
                Piece {
                    solid: Prism {
                        profile: Profile::poly(v),
                        z0: z0.unwrap_or(z1),
                        z1: z1 + more,
                    },
                    lean,
                    band: z0.is_none(),
                }
            });
            made.collect::<Vec<_>>()
        };
        let mut guard = Vec::new();
        if let Some(h) = x.guard {
            let line = between(&strip((w - GUARD) / 2.0, GUARD));
            let far = line.iter().flat_map(|line| {
                [
                    clip(line, |q| over(q) - FALL),
                    clip(line, |q| -over(q) - FALL),
                ]
            });
            for far in far {
                if far.len() > 2 {
                    guard.extend(part(&far, h, None));
                }
            }
        }
        // a way up goes through the wall, one down over it
        let mut pieces = Vec::new();
        if ways.iter().any(|(_, side, w)| *side == b.side && w.up()) {
            pieces.extend(between(&own).iter().flat_map(|r| part(r, 0.0, Some(foot))));
            for (from, to) in &gaps {
                let sill = clip(&clip(&own, |q| along(&q) - from), |q| to - along(&q));
                pieces.push(Piece {
                    solid: Prism {
                        profile: Profile::poly(sill),
                        z0: foot,
                        z1: top + PROUD,
                    },
                    lean: None,
                    band: false,
                });
            }
        } else {
            pieces = part(&own, 0.0, Some(foot));
        }
        Side {
            side: b.side,
            length: extent.1 - extent.0,
            strip: own.clone(),
            high: b.drop(),
            pieces,
            guard,
        }
    });
    made.collect()
}

/// What stands of a terrace as bodies of the site.
pub(crate) fn bodies(p: &Project, x: &Patch, number: usize) -> Vec<Body> {
    standing(made(p, x, number))
}

/// Parts as bodies, those that have a shape.
pub(crate) fn standing(all: Vec<Part>) -> Vec<Body> {
    let standing = all.into_iter().filter(|s| !s.pieces.is_empty());
    let body = standing.map(|s| {
        let rim = |b: &Piece, f: fn(&Piece, Point2) -> Mm| match &b.solid.profile {
            Profile::Polygon { outer, .. } => outer.iter().map(|q| f(b, *q)).collect(),
            Profile::Circle { .. } => Vec::new(),
        };
        let all = |f: fn(&Piece, Point2) -> Mm| ends(s.pieces.iter().flat_map(|b| rim(b, f)));
        Body {
            solid: Prism {
                profile: Profile::poly(s.strip.clone()),
                z0: all(Piece::foot).0,
                z1: all(Piece::top).1,
            },
            name: s.name,
            look: s.look,
            pieces: s.pieces,
        }
    });
    body.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::model::Tread;
    use bimowl_core::resolve::{MemLoader, load};

    /// Ground of 20 x 16 m that falls 4 m to the south, 0.25 m a metre, and is at 0 along the
    /// north axis of a building of 10 x 8 m.
    fn plot(lines: &str) -> (Project, Vec<String>) {
        let src = format!(
            "site ground 5000 north 3000 falls 4000 south\n{lines}\ngrid x A..B every 10000\n\
             grid y 1..2 every 8000\nlevel L at 0\n"
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        // the storey is empty
        let codes = d.iter().map(|d| d.code.to_string());
        let codes = codes.filter(|c| c != "W0101").collect();
        (p.unwrap_or_else(|| panic!("{d:?}")), codes)
    }

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "{a} is not {b}");
    }

    #[test]
    fn volumes_agree_with_a_count_by_hand() {
        // 4 x 2 m, walls of 0.5 m on three sides: 5 x 2.5 m filled up to -2 m, where the ground is at
        // the building; at its outer edge the ground is 0.625 m lower
        let (p, codes) = plot("site paving south size 4000x2000 level -2000 wall 500 guard 1000");
        assert!(codes.is_empty(), "{codes:?}");
        let t = &terraces(&p)[0];
        near(t.cut, 0.0);
        near(t.fill, 5.0 * 2.5 * 0.625 / 2.0);
        near(t.high, 500.0);
        // 5 m along the front, 2 m on each side, from 0.8 m under the lowest ground beside each
        near(t.length, 9.0);
        near(
            t.volume,
            5.0 * 0.5 * (0.625 + 0.8 + 0.02) + 2.0 * 2.0 * 0.5 * (0.5 + 0.8 + 0.02),
        );
        // 0.5 m is no fall
        near(t.guard, 0.0);
    }

    #[test]
    fn a_garden_is_dug_on_one_side_and_filled_on_the_other() {
        // its middle is where the ground has its height
        let garden = "site paving east gap 500 size 6000x3000 at 1000 level -1000";
        let (p, codes) = plot(&format!("{garden} wall 200 guard 1000"));
        assert!(codes.is_empty(), "{codes:?}");
        let t = &terraces(&p)[0];
        near(t.cut, 3.4 * 3.2 * 3.2 * 0.25 / 2.0);
        near(t.fill, t.cut);
        assert_eq!(t.sides.len(), 4);
        // the front and the back whole, and what is left of the sides beyond 0.6 m: 2.4 m from the middle
        near(t.guard, 2.0 * 3.4 + 4.0 * 0.6);
        // nothing holds the earth, or nobody
        assert_eq!(plot(garden).1, ["W0569"]);
        assert_eq!(plot(&format!("{garden} wall 200")).1, ["W0570"]);
    }

    #[test]
    fn steps_and_drives_agree_with_a_count_by_hand() {
        let terrace = "site paving south size 4000x2000 level -2000 wall 500 guard 1000";
        // their middle is 1 m from the building: 250 mm down, one tread on the way
        let (p, codes) = plot(&format!("{terrace} steps east at 400"));
        assert!(codes.is_empty(), "{codes:?}");
        let t = &terraces(&p)[0];
        let w = &t.ways[0];
        assert_eq!((w.side, w.kind, w.risers), (Look::East, Descent::Steps, 2));
        near(w.riser, 125.0);
        near(w.going, 300.0);
        near(w.width, 1.2);
        near(w.length, 0.3);
        // the ground is at the height of the tread 0.5 m from the building, the steps begin at 0.4
        near(t.cut, 0.1 * 0.025 / 2.0 * 0.3);
        near(t.fill, 5.0 * 2.5 * 0.625 / 2.0 + 1.1 * 0.275 / 2.0 * 0.3);

        // 250 mm at 15 %
        let (p, _) = plot(&format!("{terrace} drive east width 1200 at 400"));
        let w = &terraces(&p)[0].ways[0];
        near(w.slope, 15.0);
        near(w.length, 0.25 / 0.15);

        // the same for people: 8 %, in one leg, or with a rest of 1 m after each 125 mm
        let walked = format!("{terrace} ramp east width 1200 at 400");
        let (p, _) = plot(&walked);
        let w = &terraces(&p)[0].ways[0];
        assert_eq!(w.kind, Descent::Ramp);
        near(w.slope, 8.0);
        near(w.length, 0.25 / 0.08);
        let rested = "rule ramp rise max 125 for people\nrule ramp landing min 1000 for people";
        let (p, _) = plot(&format!("{walked}\n{rested}"));
        let w = &terraces(&p)[0].ways[0];
        near(w.slope, 8.0);
        near(w.length, 0.25 / 0.08 + 1.0);

        // up to the edge of the plot, 0.75 m higher: 5 risers, 4 treads on the 1.8 m beyond the wall
        let up = "site paving north size 2000x1000 level 0 wall 200 steps north to street";
        let (p, codes) = plot(up);
        assert!(codes.is_empty(), "{codes:?}");
        let t = &terraces(&p)[0];
        let w = &t.ways[0];
        assert_eq!(w.risers, 5);
        near(w.riser, 150.0);
        near(w.going, 450.0);
        // the front, both sides, and a wall on each side of the steps
        near(t.length, 2.4 + 2.0 + 2.0 * 1.8);
    }

    #[test]
    fn a_guard_on_steps_is_one_line() {
        let (p, codes) = plot(
            "site paving west gap 500 size 3000x2000 level 0 wall 250 guard 1000 steps west at 900",
        );
        assert!(codes.is_empty(), "{codes:?}");
        let all = parts(&p);
        let of = |n: &str| all.iter().find(|x| x.name == n).unwrap();
        let steps = of("steps.1.west");
        assert_eq!(steps.pieces.len() + 1, steps.risers);
        near(steps.length, 0.3 * (steps.risers as f64 - 1.0));
        near(steps.area, 1.2 * steps.length);
        let guard = of("terrace.1.west.steps.guard");
        assert_eq!(guard.pieces.len(), 2, "one on each side");
        for b in &guard.pieces {
            let Profile::Polygon { outer, .. } = &b.solid.profile else {
                panic!("a ring");
            };
            // a guard high over the edge of each tread, its foot in the steps
            for q in outer {
                near(b.top(*q) - b.foot(*q), 1000.0 + riser(&p));
            }
        }
        // what stands is what is counted
        let t = &terraces(&p)[0];
        let sum =
            |s: Sort, v: fn(&Part) -> f64| all.iter().filter(|x| x.sort == s).map(v).sum::<f64>();
        near(sum(Sort::Wall, |x| x.volume), t.volume);
        near(sum(Sort::Guard, |x| x.length), t.guard);
        near(sum(Sort::Fill, |x| x.volume), t.fill);
    }

    fn riser(p: &Project) -> Mm {
        terraces(p)[0].ways[0].riser
    }

    #[test]
    fn a_guard_is_level_along_a_landing() {
        let tread = |from: Mm, to: Mm, z: Mm| Tread {
            from,
            to,
            z: (z, z),
        };
        let path = Path {
            kind: Descent::Steps,
            corner: Point2::new(0.0, 0.0),
            along: Point2::new(1.0, 0.0),
            out: Point2::new(0.0, -1.0),
            width: 1200.0,
            sill: 0.0,
            treads: vec![
                tread(0.0, 300.0, -150.0),
                tread(300.0, 600.0, -300.0),
                tread(600.0, 1800.0, -450.0),
                tread(1800.0, 2100.0, -600.0),
            ],
            top: 0.0,
            end: -750.0,
            risers: 5,
            going: 300.0,
        };
        assert_eq!(
            rail(&path),
            [
                ((0.0, 0.0), (900.0, -450.0)),
                ((900.0, -450.0), (1800.0, -450.0)),
                ((1800.0, -450.0), (2100.0, -600.0)),
            ]
        );
    }

    #[test]
    fn a_way_that_cannot_be_is_an_error() {
        let wrong = |lines: &str| {
            let src = format!(
                "site ground 5000 north 3000 falls 4000 south\n{lines}\ngrid x A..B every 10000\n\
                 grid y 1..2 every 8000\nlevel L at 0\n"
            );
            let l = MemLoader([("t.bimowl".to_string(), src)].into());
            let (_, d) = load("t.bimowl", &l);
            let d = d.iter().find(|d| d.code == "E0031");
            d.map(|d| d.message.clone()).unwrap_or_default()
        };
        let terrace = "site paving south size 4000x2000 level -2000 wall 500";
        assert_eq!(
            wrong(&format!("{terrace} drive south width 3000")),
            "drive south: never meets the ground, which falls or climbs as steeply"
        );
        assert_eq!(
            wrong(&format!("{terrace} steps north")),
            "steps north: the building is in the north of the paving"
        );
        assert_eq!(
            wrong(&format!("{terrace} steps east at 1000")),
            "steps east: 1200 mm at 1000 do not fit on a side of 2000 mm"
        );
        assert_eq!(
            wrong(&format!("{terrace} drive east width 1200 to street")),
            ""
        );
        assert_eq!(
            wrong(&format!("{terrace} steps east at 100 steps east at 500")),
            "steps east: something else lies there"
        );
        // 2 m down to the edge on 2.5 m of ground that falls away
        assert_eq!(
            wrong(
                "site paving south size 4000x2000 level 0 wall 500 guard 1000 steps south to street"
            ),
            "steps south: 3250 mm of height on 2500 mm: 20 steps need 6600; it begins at +0.00, the edge of the plot is at -3.25 m"
        );
    }
}
