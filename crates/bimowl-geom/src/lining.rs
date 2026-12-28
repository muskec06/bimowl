// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What one sees from inside a room under a slope: its ceiling in the planes of the roof and of its
//! dormers, and its walls up to them, with the fronts and cheeks of the dormers. Quantities,
//! pictures and drawings of what such a room wears all come from here.
//!
//! Every edge of a piece of ceiling is looked at: on a side of the room it has a wall under it, on
//! that of a dormer the front or a cheek. The ledge of a wall that is thicker than the front over
//! it, and the sides of a skylight, are left out.

use crate::layers::CEILING;
use crate::roof::{Face, Foot};
use crate::{Item, Profile, ccw, furniture, loft, poly, signed_area};
use bimowl_core::math::Exact;
use bimowl_core::model::dormer::Shape;
use bimowl_core::model::{ElementData, Mm, OpeningHost, Point2, Project};

/// What lies nearer to a line than this is on it.
const ON: Mm = 0.5;
/// Smaller pieces (mm, mm2) are left out.
const CRUMB: Mm = 1.0;
/// How far behind a side of the room its wall is looked for.
const BEHIND: Mm = 20.0;
/// A wall that ends so little under the slope goes on behind the finish: one under the eaves.
const WEDGE: Mm = 300.0;
/// The front of a dormer may stand so far behind the face of the wall under it.
const LEDGE: Mm = 500.0;

/// The roof of a dormer: its element, its measures and the height these count from.
pub type Lid = (usize, Shape, Mm);

/// A piece of wall seen from the room, which is to the left of the way from `a` to `b`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheet {
    pub a: Point2,
    pub b: Point2,
    /// Heights of its lower edge at `a` and at `b` …
    pub low: [Mm; 2],
    /// … and of its upper one.
    pub high: [Mm; 2],
}

impl Sheet {
    pub fn length(&self) -> Mm {
        (self.b.x - self.a.x).hypotenuse(self.b.y - self.a.y)
    }

    /// In mm2.
    pub fn area(&self) -> f64 {
        let sum = self.high[0] - self.low[0] + self.high[1] - self.low[1];
        self.length() * sum / 2.0
    }

    /// A coat so thick on it.
    pub fn body(&self, thick: Mm) -> Face {
        let l = self.length().max(1e-9);
        let u = Point2::new((self.b.x - self.a.x) / l, (self.b.y - self.a.y) / l);
        let off = |q: Point2| Point2::new(q.x - u.y * thick, q.y + u.x * thick);
        let climb = |z: [Mm; 2]| {
            let k = (z[1] - z[0]) / l;
            Point2::new(u.x * k, u.y * k)
        };
        Face {
            ring: vec![self.a, self.b, off(self.b), off(self.a)],
            at: self.a,
            z: self.high[0],
            climb: climb(self.high),
            foot: Foot::Falls {
                z: self.low[0],
                climb: climb(self.low),
            },
        }
    }

    /// What of it is between two heights.
    pub fn band(&self, from: Mm, to: Mm) -> Vec<Sheet> {
        let mut cuts = vec![0.0, 1.0];
        let mut cross = |p: [Mm; 2], q: [Mm; 2]| {
            let (s, t) = (p[0] - q[0], p[1] - q[1]);
            if s * t < 0.0 {
                cuts.push(s / (s - t));
            }
        };
        for z in [from, to].into_iter().filter(|z| z.is_finite()) {
            cross(self.low, [z; 2]);
            cross(self.high, [z; 2]);
        }
        cross(self.low, self.high);
        cuts.sort_by(f64::total_cmp);
        let at = |z: [Mm; 2], k: f64| z[0] + (z[1] - z[0]) * k;
        let place = |k: f64| {
            let (a, b) = (self.a, self.b);
            Point2::new(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k)
        };
        let piece = |c: &[f64]| {
            let of = |z, far: fn(Mm, Mm) -> Mm, to| [far(at(z, c[0]), to), far(at(z, c[1]), to)];
            Sheet {
                a: place(c[0]),
                b: place(c[1]),
                low: of(self.low, Mm::max, from),
                high: of(self.high, Mm::min, to),
            }
        };
        let all = cuts.windows(2).map(piece);
        all.filter(|s| s.length() > CRUMB && 2.0 * s.area() > CRUMB * s.length())
            .collect()
    }
}

/// A hole in a wall beside a side of a room: along it from its start, and its heights.
pub(crate) type Gap = ((Mm, Mm), (Mm, Mm));

/// Something with holes that lines a room.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Lined {
    /// Where the holes count from, and the way.
    pub from: Point2,
    pub way: Point2,
    /// How thick the wall is.
    pub thick: Mm,
    pub gaps: Vec<Gap>,
}

/// The inside of a room under a slope.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lining {
    /// The lower side of its ceiling, in convex pieces; the tops of these are what one sees.
    pub ceiling: Vec<Face>,
    pub walls: Vec<Sheet>,
    pub(crate) lined: Vec<Lined>,
}

impl Lining {
    /// Of its ceiling, along the slope, in mm2.
    pub fn over(&self) -> f64 {
        let steep = |f: &Face| f.climb.x.hypotenuse(f.climb.y).hypotenuse(1.0);
        let all = self.ceiling.iter();
        all.map(|f| signed_area(&f.ring).abs() * steep(f)).sum()
    }

    /// Of its walls, in mm2.
    pub fn around(&self) -> f64 {
        self.walls.iter().map(Sheet::area).sum()
    }

    /// The lowest `high` of its walls where they stand on its floor.
    pub fn foot(&self, floor: Mm, high: Mm) -> Vec<Sheet> {
        let on = |s: &&Sheet| s.low.iter().all(|z| *z < floor + CRUMB);
        let all = self.walls.iter().filter(on);
        all.flat_map(|s| s.band(floor, floor + high)).collect()
    }
}

/// How far under the slope a ceiling ends that hangs `drop` below it, measured upright.
pub(crate) fn deep(drop: Mm) -> Mm {
    match drop >= CEILING {
        true => drop,
        false => drop + CEILING,
    }
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

/// The levels a room under a slope has walls on: its own, and that of the roof over it.
fn levels<'a>(p: &'a Project, level: &str) -> Vec<&'a str> {
    let at = p.levels.iter().position(|l| l.name == level).unwrap_or(0);
    let two = p.levels.iter().skip(at).take(2);
    two.map(|l| l.name.as_str()).collect()
}

/// Skylights and other holes in the roofs over a room.
fn holes(p: &Project, items: &[Item], on: &[&str]) -> Vec<Vec<Point2>> {
    let mut out = Vec::new();
    for (e, it) in p.elements.iter().zip(items) {
        let slab = match &e.data {
            ElementData::Window(w) => w.lies.as_ref().map(|l| &l.slab),
            ElementData::Opening(o) => match &o.host {
                OpeningHost::Slab { slab, .. } => Some(slab),
                OpeningHost::Wall { .. } => None,
            },
            _ => None,
        };
        let Some(slab) = slab.filter(|_| on.contains(&e.level.as_str())) else {
            continue;
        };
        let mut hosts = p.numbered_on(&e.level);
        let falls = hosts.any(|(k, x)| x.name == *slab && items[k].pitched.is_some());
        if let (true, Some(Profile::Polygon { outer, .. })) =
            (falls, it.solids.first().map(|s| &s.profile))
        {
            out.push(ccw(outer.clone()));
        }
    }
    out
}

/// The ceiling of a room, `under` its slope: each piece with the dormer it is in.
fn caps<'a>(
    p: &Project,
    items: &[Item],
    lids: &'a [Lid],
    (i, under): (usize, Mm),
    clear: &[Point2],
) -> Vec<(Face, Option<&'a Lid>)> {
    let floor = items[i].solids.first().map_or(0.0, |s| s.z0);
    let on = levels(p, &p.elements[i].level);
    let cells = loft::convex(clear);
    let mut holes = holes(p, items, &on);
    // that of a dormer is filled by its roof
    let of = |h: &Vec<Point2>, d: &Shape| {
        let own = signed_area(&poly::both(h, &ccw(d.hole()))).abs();
        2.0 * own > signed_area(h).abs()
    };
    holes.retain(|h| !lids.iter().any(|(_, d, _)| of(h, d)));
    let mut out = Vec::new();
    for f in &items[i].loft {
        let mid = f.centre();
        let lid = lids.iter().find(|(k, d, _)| {
            on.contains(&p.elements[*k].level.as_str()) && poly::inside(mid, &ccw(d.hole()))
        });
        let in_lid = lid;
        let mut all: Vec<Vec<Point2>> = cells.iter().map(|c| poly::both(c, &f.ring)).collect();
        let mut rest: Vec<Vec<Point2>> = Vec::new();
        if let Some((_, d, _)) = lid {
            // between its cheeks and behind its front
            let (wide, front) = (d.half - d.wall, d.wall / 2.0);
            let far = d.top(0.0).max(d.top(d.half)) + 1000.0;
            let part = |u: (Mm, Mm), v: (Mm, Mm)| {
                let ring = [(u.0, v.0), (u.1, v.0), (u.1, v.1), (u.0, v.1)];
                ccw(ring.map(|(u, v)| d.point(u, v)).to_vec())
            };
            let own = part((-wide, wide), (front, far));
            // under its cheeks and its front the roof goes on
            let under = all.iter().filter(|x| x.len() > 2);
            rest = under.flat_map(|x| poly::without(x, &own)).collect();
            all = all.iter().map(|x| poly::both(x, &own)).collect();
            // over the ledge of a wall under its front
            let seen = all.iter().flatten().map(|q| sub(*q, d.at));
            let seen: Vec<(Mm, Mm)> = seen.map(|q| (dot(q, d.along), dot(q, d.back))).collect();
            let v = seen.iter().map(|q| q.1).fold(Mm::MAX, Mm::min);
            let us = seen.iter().filter(|q| q.1 < v + ON).map(|q| q.0);
            let u = us.fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(x), b.max(x)));
            if v > front + ON && v < front + LEDGE && u.1 > u.0 {
                all.push(poly::both(&part(u, (front, v)), &f.ring));
            }
        }
        for hole in &holes {
            let cut = |x: &Vec<Point2>| match signed_area(&poly::both(x, hole)).abs() > CRUMB {
                true => poly::without(x, hole),
                false => vec![x.clone()],
            };
            let cut = |all: Vec<Vec<Point2>>| -> Vec<Vec<Point2>> {
                let all = all.iter().filter(|x| x.len() > 2);
                all.flat_map(cut).collect()
            };
            (all, rest) = (cut(all), cut(rest));
        }
        let own = all.into_iter().map(|x| (x, lid));
        let rest = rest.into_iter().map(|x| (x, None));
        for (ring, lid) in own.chain(rest).filter(|x| x.0.len() > 2) {
            let (at, z, climb) = match (lid, in_lid) {
                // the roof the dormer comes out of
                (None, Some((_, d, foot))) => {
                    let up = Point2::new(d.back.x * d.slope, d.back.y * d.slope);
                    (d.at, *foot, up)
                }
                _ => (f.at, f.z, f.climb),
            };
            let low = Face {
                ring,
                at,
                z: z - under,
                climb,
                foot: Foot::Under(0.0),
            };
            let ring = loft::higher(&low, floor);
            if ring.len() > 2 {
                out.push((Face { ring, ..low }, lid));
            }
        }
    }
    out
}

/// From where to where a body goes along a line and to its left.
fn reach(ring: &[Point2], a: Point2, u: Point2) -> Gap {
    let left = Point2::new(-u.y, u.x);
    let of = |w: Point2| {
        let all = ring.iter().map(|q| dot(sub(*q, a), w));
        all.fold((Mm::MAX, Mm::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
    };
    (of(u), of(left))
}

fn gaps(it: &Item, a: Point2, u: Point2) -> Vec<Gap> {
    let of = |v: &crate::Prism| match &v.profile {
        Profile::Polygon { outer, .. } => Some((reach(outer, a, u).0, (v.z0, v.z1))),
        Profile::Circle { .. } => None,
    };
    it.voids.iter().filter_map(of).collect()
}

/// A sheet between two heights without what is open in its wall.
fn less(s: &Sheet, (from, way): (Point2, Point2), z: (Mm, Mm), gaps: &[Gap]) -> Vec<Sheet> {
    let (x0, x1) = (dot(sub(s.a, from), way), dot(sub(s.b, from), way));
    let mut cuts = vec![x0, x1];
    let ends = gaps.iter().flat_map(|g| [g.0.0, g.0.1]);
    cuts.extend(ends.filter(|x| x0 < *x && *x < x1));
    cuts.sort_by(Mm::total_cmp);
    let mut out = Vec::new();
    for c in cuts.windows(2).filter(|c| c[1] - c[0] > CRUMB) {
        let k = |x: Mm| (x - x0) / (x1 - x0);
        let at = |z: [Mm; 2], x: Mm| z[0] + (z[1] - z[0]) * k(x);
        let place = |x: Mm| Point2::new(from.x + way.x * x, from.y + way.y * x);
        let part = Sheet {
            a: place(c[0]),
            b: place(c[1]),
            low: c_of(c, |x| at(s.low, x)),
            high: c_of(c, |x| at(s.high, x)),
        };
        let mid = f64::midpoint(c[0], c[1]);
        let here = gaps.iter().filter(|g| g.0.0 < mid && mid < g.0.1);
        let mut here: Vec<(Mm, Mm)> = here.map(|g| g.1).collect();
        here.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut low = z.0;
        for (lo, hi) in here.into_iter().chain([(z.1, z.1)]) {
            if lo.min(z.1) > low {
                out.extend(part.band(low, lo.min(z.1)));
            }
            low = low.max(hi);
        }
    }
    out
}

fn c_of(c: &[Mm], f: impl Fn(Mm) -> Mm) -> [Mm; 2] {
    [f(c[0]), f(c[1])]
}

/// The inside of the room `i`, its ceiling so far `under` its slope; `None`: not under one.
pub(crate) fn lining(
    p: &Project,
    items: &[Item],
    lids: &[Lid],
    i: usize,
    under: Mm,
) -> Option<Lining> {
    let room = &items[i];
    let floor = room.solids.first().filter(|_| !room.loft.is_empty())?.z0;
    let clear = furniture::clear(p, items, room);
    if clear.len() < 3 {
        return None;
    }
    let on = levels(p, &p.elements[i].level);
    let caps = caps(p, items, lids, (i, under), &clear);
    let mut out = Lining::default();
    // the walls beside each side of the room, and from where to where they reach
    type Beside<'a> = (&'a Item, Mm, (Mm, Mm), (Mm, Mm));
    let upright: Vec<&Item> = (p.elements.iter().zip(items))
        .filter(|(e, _)| on.contains(&e.level.as_str()))
        .filter_map(|(e, it)| match &e.data {
            ElementData::Wall(w) if w.dormer.is_none() => {
                let glass = p.types.wall.get(&w.wall_type);
                (glass.is_none_or(|t| t.material != "glass")).then_some(it)
            }
            _ => None,
        })
        .collect();
    let n = clear.len();
    for k in 0..n {
        let (a, b) = (clear[k], clear[(k + 1) % n]);
        let l = sub(b, a).x.hypotenuse(sub(b, a).y);
        if l < CRUMB {
            continue;
        }
        let u = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
        let mut beside: Vec<Beside> = Vec::new();
        for it in &upright {
            let foot = it.solids.iter().map(|s| s.z0).fold(Mm::MAX, Mm::min);
            let bodies: Vec<(&Profile, (Mm, Mm))> = match &it.pitched {
                Some(r) => vec![(&r.plan, (foot, Mm::INFINITY))],
                None => it
                    .solids
                    .iter()
                    .map(|s| (&s.profile, (s.z0, s.z1)))
                    .collect(),
            };
            for (profile, z) in bodies {
                let Profile::Polygon { outer, .. } = profile else {
                    continue;
                };
                let (x, y) = reach(outer, a, u);
                if y.0 < -BEHIND && y.1 > -BEHIND && y.1 < CRUMB && x.0 < l && x.1 > 0.0 {
                    beside.push((it, -y.0, x, z));
                }
            }
        }
        for (f, _) in &caps {
            let m = f.ring.len();
            for j in 0..m {
                let (q, r) = (f.ring[j], f.ring[(j + 1) % m]);
                let ((x0, x1), y) = reach(&[q, r], a, u);
                let along = dot(sub(r, q), u) > 0.0;
                if y.0 < -ON || y.1 > ON || !along {
                    continue;
                }
                for (it, thick, x, z) in &beside {
                    let (x0, x1) = (x0.max(x.0).max(0.0), x1.min(x.1).min(l));
                    if x1 - x0 < CRUMB {
                        continue;
                    }
                    let at = |x: Mm| Point2::new(a.x + u.x * x, a.y + u.y * x);
                    let s = Sheet {
                        a: at(x0),
                        b: at(x1),
                        low: [floor; 2],
                        high: [f.top(at(x0)), f.top(at(x1))],
                    };
                    let top = s.high[0].max(s.high[1]);
                    let z1 = match top - z.1 < WEDGE {
                        true => Mm::INFINITY,
                        false => z.1,
                    };
                    let gaps = gaps(it, a, u);
                    out.walls
                        .extend(less(&s, (a, u), (z.0.max(floor), z1), &gaps));
                    let lined = Lined {
                        from: a,
                        way: u,
                        thick: *thick,
                        gaps,
                    };
                    if !lined.gaps.is_empty() && !out.lined.contains(&lined) {
                        out.lined.push(lined);
                    }
                }
            }
        }
    }
    for (f, lid) in &caps {
        let Some((k, d, foot)) = lid else { continue };
        let own = &p.elements[*k];
        let front = p.numbered_on(&own.level).find(|(_, e)| {
            matches!(&e.data, ElementData::Wall(w) if w.dormer.as_ref() == Some(&own.name)
                && p.wall_track(&w.path).is_some_and(|t| !d.is_cheek(&t)))
        });
        let front = front.map(|(k, _)| &items[k]);
        let m = f.ring.len();
        for j in 0..m {
            let (q, r) = (f.ring[j], f.ring[(j + 1) % m]);
            let place = |q: Point2| (dot(sub(q, d.at), d.along), dot(sub(q, d.at), d.back));
            let ((u0, v0), (u1, v1)) = (place(q), place(r));
            let at = |x: Mm, to: Mm| (x - to).abs() < ON;
            let side = d.half - d.wall;
            let cheek = at(u0.abs(), side) && at(u1, u0);
            if !(cheek || at(v0, d.wall / 2.0) && at(v1, v0)) {
                continue;
            }
            let roof = |v: Mm| foot + d.slope * v - under;
            // the front stands on the wall under it, and so does what of a cheek is over its ledge
            let mid = Point2::new(f64::midpoint(q.x, r.x), f64::midpoint(q.y, r.y));
            let ledge = !poly::inside(mid, &clear);
            let base = front.filter(|_| !cheek || ledge);
            let base = base.and_then(|it| it.solids.iter().map(|s| s.z0).reduce(Mm::min));
            let base = base.unwrap_or(Mm::MAX);
            let s = Sheet {
                a: q,
                b: r,
                low: [roof(v0).min(base), roof(v1).min(base)],
                high: [f.top(q), f.top(r)],
            };
            let l = s.length();
            if l < CRUMB {
                continue;
            }
            let way = Point2::new((r.x - q.x) / l, (r.y - q.y) / l);
            let gaps = front
                .filter(|_| !cheek)
                .map_or_else(Vec::new, |it| gaps(it, q, way));
            out.walls
                .extend(less(&s, (q, way), (floor, Mm::INFINITY), &gaps));
            // under a gable the front is two pieces, which have a window together
            if !gaps.is_empty() && !out.lined.iter().any(|x| x.way == way && same(x, q, &gaps)) {
                out.lined.push(Lined {
                    from: q,
                    way,
                    thick: d.wall,
                    gaps,
                });
            }
        }
    }
    out.ceiling = caps.into_iter().map(|x| x.0).collect();
    Some(out)
}

/// Whether these holes are those of `x`, counted from another place on its line.
fn same(x: &Lined, from: Point2, gaps: &[Gap]) -> bool {
    let d = sub(from, x.from);
    let off = d.x * x.way.y - d.y * x.way.x;
    let far = dot(d, x.way);
    let on = |g: &Gap| {
        let near = |a: Mm, b: Mm| (a - b).abs() < ON;
        let mut all = x.gaps.iter();
        all.any(|h| near(h.0.0, g.0.0 + far) && near(h.1.0, g.1.0))
    };
    off.abs() < ON && gaps.iter().all(on)
}
