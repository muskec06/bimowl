// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `drain R100 on house at A, C`: a gutter along every low side of the roof, and downpipes from it
//! beside the wall. Without `at` there are as many as the water needs, clear of what opens.

use std::collections::BTreeMap;

use super::Loc;
use super::elements::{B, Body, Draft, EPS};
use super::routes::anchor;
use crate::lang::ast::Name;
use crate::math::Exact;
use crate::model::drain::{Eave, eaves, serve, takes};
use crate::model::{
    Drain, DrainPart, Element, ElementData, Look, Mm, OpeningHost, Point2, Project, Section, Track,
};

/// Between the wall and a downpipe, for its brackets.
const OFF: Mm = 30.0;
/// From the corner of the building to a downpipe, and from one to what opens beside it.
const CLEAR: Mm = 100.0;
/// A wall whose line is no farther from the low side of the outline stands under it.
const NEAR: Mm = 1500.0;
/// No low side needs more downpipes.
const MANY: usize = 40;

/// Along the edge of a roof and out from it.
struct Side {
    at: Point2,
    along: Point2,
    out: Point2,
}

impl Side {
    fn of(e: &Eave) -> Side {
        let (a, b, l) = (e.edge[0], e.edge[1], e.length());
        Side {
            at: a,
            along: Point2::new((b.x - a.x) / l, (b.y - a.y) / l),
            out: e.side.dir(),
        }
    }

    fn local(&self, q: Point2) -> (Mm, Mm) {
        let d = Point2::new(q.x - self.at.x, q.y - self.at.y);
        let on = |w: Point2| d.x * w.x + d.y * w.y;
        (on(self.along), on(self.out))
    }

    fn point(&self, u: Mm, v: Mm) -> Point2 {
        Point2::new(
            self.at.x + self.along.x * u + self.out.x * v,
            self.at.y + self.along.y * u + self.out.y * v,
        )
    }

    fn span(&self, all: &[Point2]) -> [Mm; 4] {
        let none = [Mm::MAX, Mm::MIN, Mm::MAX, Mm::MIN];
        all.iter().fold(none, |[a, b, c, d], q| {
            let (u, v) = self.local(*q);
            [a.min(u), b.max(u), c.min(v), d.max(v)]
        })
    }
}

/// What stands under a low side: from and to along it, and how far out it comes.
type Front = (Mm, Mm, Mm);

impl B<'_, '_> {
    /// `out` with the parts of every `drain` line, each after what else is on its level. The last
    /// origins are those of `out`.
    pub(super) fn drains(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        out: Vec<Element>,
        rain: f64,
    ) -> Vec<Element> {
        if !drafts.iter().any(|d| matches!(d.body, Body::Drain(..))) {
            return out;
        }
        let mut made: Vec<(usize, Loc, Element)> = Vec::new();
        for d in drafts {
            let Body::Drain(roof, axes) = &d.body else {
                continue;
            };
            for e in self.drained(grid, d, roof, axes, &out, rain) {
                let same = |x: &(usize, Loc, Element)| x.2.id() == e.id();
                if made.iter().any(same) {
                    let msg = format!("the water of {} has a way already", roof.text);
                    let hint = "one line has all the downpipes: drain R100 on house at A, C";
                    self.cx.error(d.loc, "E0105", msg, Some(hint.into()));
                    break;
                }
                made.push((d.level, d.loc, e));
            }
        }
        let from = self.cx.origins.len() - out.len();
        let origins = self.cx.origins.split_off(from);
        let names = self.cx.levels.iter().enumerate();
        let level: BTreeMap<String, usize> = names.map(|(i, l)| (l.0.name.clone(), i)).collect();
        let old = out.into_iter().zip(origins);
        let mut all: Vec<(usize, Loc, Element)> =
            old.map(|(e, at)| (level[&e.level], at, e)).collect();
        all.extend(made);
        all.sort_by_key(|x| x.0);
        self.cx.origins.extend(all.iter().map(|x| x.1));
        all.into_iter().map(|x| x.2).collect()
    }

    fn drained(
        &mut self,
        grid: &Project,
        d: &Draft,
        roof: &Name,
        axes: &[Name],
        all: &[Element],
        rain: f64,
    ) -> Vec<Element> {
        let level = self.cx.levels[d.level].0.name.clone();
        let Some(t) = d
            .type_name
            .as_ref()
            .and_then(|t| self.cx.types.drain.get(t))
        else {
            return Vec::new();
        };
        let t = t.clone();
        let mut wrong = |span, code, msg: String, hint: &str| {
            let file = d.loc.file;
            self.cx
                .error(Loc { file, span }, code, msg, Some(hint.into()));
            Vec::new()
        };
        let slab = all.iter().find_map(|e| match &e.data {
            ElementData::Slab(s) if e.level == level && e.name == roof.text => Some(s),
            _ => None,
        });
        let Some(slab) = slab else {
            let msg = format!("no slab \"{}\" on {level}", roof.text);
            return wrong(roof.span, "E0111", msg, "`on` names the slab of the roof");
        };
        let Some(pitch) = &slab.pitch else {
            let msg = format!("{} is flat, so no gutter hangs on it", roof.text);
            let hint = "e.g. slab S20 within A/1 .. D/3 fall 33 north south eaves 500 as house";
            return wrong(roof.span, "E0110", msg, hint);
        };
        let corners = slab.boundary.iter();
        let ring: Vec<Point2> = corners.filter_map(|a| grid.grid.resolve(a)).collect();
        let Some(sides) = eaves(&ring, pitch) else {
            let msg = format!("{} has a low side that is not straight", roof.text);
            let hint = "a gutter needs a side of the outline that looks the way the roof falls";
            return wrong(roof.span, "E0110", msg, hint);
        };
        let place = |n: &Name, side: Look| {
            // the axes that run across the side
            let set = match side {
                Look::North | Look::South => &grid.grid.x,
                Look::East | Look::West => &grid.grid.y,
            };
            set.iter().find(|a| a.name == n.text).map(|a| a.position)
        };
        let at = |s: &Side, side: Look, pos: Mm| match side {
            Look::North | Look::South => s.local(Point2::new(pos, s.at.y)).0,
            Look::East | Look::West => s.local(Point2::new(s.at.x, pos)).0,
        };
        for n in axes {
            let meets = sides.iter().any(|e| {
                let u = place(n, e.side).map(|p| at(&Side::of(e), e.side, p));
                u.is_some_and(|u| u > -EPS && u < e.length() + EPS)
            });
            if !meets {
                let ways: Vec<&str> = sides.iter().map(|e| e.side.name()).collect();
                let msg = format!("{n} crosses no gutter of {}", roof.text);
                let hint = format!(
                    "its gutters are on the {}: name axes that end there",
                    ways.join(", ")
                );
                return wrong(n.span, "E0110", msg, &hint);
            }
        }
        let mut out = Vec::new();
        let mut push = |name: String, part, side, ends: [Point2; 2]| {
            let [Some(a), Some(b)] = ends.map(|q| anchor(grid, q)) else {
                return;
            };
            out.push(Element {
                level: level.clone(),
                name: format!("{}.{name}", d.name),
                data: ElementData::Drain(Drain {
                    drain_type: d.type_name.clone().unwrap_or_default(),
                    roof: roof.text.clone(),
                    part,
                    side,
                    ends: [a, b],
                }),
                arcs: Vec::new(),
            });
        };
        for e in &sides {
            let (s, way) = (Side::of(e), e.side.name());
            push(format!("gutter-{way}"), DrainPart::Gutter, e.side, e.edge);
            let r = t.diameter / 2.0;
            let (fronts, open) = self.beneath(grid, &s, d.level, pitch.eaves, all);
            let far = |u: Mm| {
                let on = fronts.iter().filter(|f| f.0 < u + r && f.1 > u - r);
                let out = on.map(|f| f.2).fold(Mm::MIN, Mm::max);
                match out > Mm::MIN {
                    true => out + OFF + r,
                    false => r - pitch.eaves,
                }
            };
            let (lo, hi) = (pitch.eaves + r, e.length() - pitch.eaves - r);
            let named = axes.iter().filter_map(|n| {
                let u = at(&s, e.side, place(n, e.side)?);
                let on = u > -EPS && u < e.length() + EPS;
                on.then(|| (n.text.clone(), u.max(lo).min(hi)))
            });
            let mut pipes: Vec<(String, Mm)> = named.collect();
            if pipes.is_empty() {
                let (lo, hi) = (lo + CLEAR, (hi - CLEAR).max(lo + CLEAR));
                let spread = |n: usize| -> Vec<Mm> {
                    let step = (hi - lo) / (n.max(2) - 1) as f64;
                    (0..n).map(|i| lo + step * i as f64).collect()
                };
                let enough = |n: &usize| {
                    let all = serve(e, &spread(*n));
                    all.iter().all(|x| takes(&t, x, rain).is_none())
                };
                let n = (1..=MANY).find(enough).unwrap_or(1);
                let clear = |u: Mm| {
                    let shut = |x: Mm| {
                        open.iter()
                            .all(|o| x <= o.0 - r + EPS || x >= o.1 + r - EPS)
                    };
                    let beside = open.iter().flat_map(|o| [o.0 - r, o.1 + r]);
                    let able = std::iter::once(u).chain(beside);
                    let able = able.filter(|x| *x >= lo - EPS && *x <= hi + EPS && shut(*x));
                    let near = able.min_by(|a, b| (a - u).abs().total_cmp(&(b - u).abs()));
                    near.unwrap_or(u)
                };
                let spots = spread(n).into_iter().enumerate();
                pipes = spots
                    .map(|(i, u)| ((i + 1).to_string(), clear(u)))
                    .collect();
            }
            for (n, u) in pipes {
                let u = u.round();
                let ends = [s.point(u, far(u)), s.point(u, 0.0)];
                push(format!("pipe-{way}-{n}"), DrainPart::Pipe, e.side, ends);
            }
        }
        out
    }

    /// What stands under a low side, and where along it something opens or stands out.
    fn beneath(
        &self,
        grid: &Project,
        s: &Side,
        roof: usize,
        eaves: Mm,
        all: &[Element],
    ) -> (Vec<Front>, Vec<(Mm, Mm)>) {
        let types = &self.cx.types;
        let below = |level: &str| {
            let mut to = self.cx.levels[..=roof].iter();
            to.any(|l| l.0.name == level)
        };
        let close = |v: Mm| (v + eaves).abs() < NEAR;
        let (mut fronts, mut open) = (Vec::new(), Vec::new());
        let mut walls: BTreeMap<(&str, &str), Track> = BTreeMap::new();
        for e in all.iter().filter(|e| below(&e.level)) {
            match &e.data {
                ElementData::Wall(w) => {
                    let Some(line) = grid.wall_track(&w.path).filter(|l| l.arc.is_none()) else {
                        continue;
                    };
                    let thick = types.wall.get(&w.wall_type).map_or(0.0, |t| t.thickness);
                    let [u0, u1, v0, v1] = s.span(&[line.a, line.b]);
                    if v1 - v0 < 1.0 && close(v0) {
                        fronts.push((u0 - thick / 2.0, u1 + thick / 2.0, v1 + thick / 2.0));
                        walls.insert((&e.level, &e.name), line);
                    }
                }
                ElementData::Column(c) => {
                    let of = types.column.get(&c.column_type).map(|t| t.section);
                    let Some((q, of)) = grid.grid.resolve(&c.at).zip(of) else {
                        continue;
                    };
                    let half = match of {
                        Section::Circle { diameter } => diameter / 2.0,
                        Section::Rect { width, depth } if c.rotation == 0.0 => {
                            let on_x = s.along.x.abs() > 0.5;
                            let (across, out) = if on_x { (width, depth) } else { (depth, width) };
                            let (u, v) = s.local(q);
                            if close(v) {
                                fronts.push((u - across / 2.0, u + across / 2.0, v + out / 2.0));
                            }
                            continue;
                        }
                        Section::Rect { width, depth } => width.hypotenuse(depth) / 2.0,
                    };
                    let (u, v) = s.local(q);
                    if close(v) {
                        fronts.push((u - half, u + half, v + half));
                    }
                }
                ElementData::Slab(x) if x.balcony => {
                    let corners = x.boundary.iter();
                    let ring: Vec<Point2> = corners.filter_map(|a| grid.grid.resolve(a)).collect();
                    let [u0, u1, v0, v1] = s.span(&ring);
                    if close(v0) || close(v1) {
                        open.push((u0 - CLEAR, u1 + CLEAR));
                    }
                }
                _ => {}
            }
        }
        for e in all {
            let (wall, at, wide) = match &e.data {
                ElementData::Door(x) => {
                    let t = types.door.get(&x.door_type);
                    (&x.wall, x.at, t.map_or(0.0, |t| t.width))
                }
                ElementData::Window(x) => {
                    let t = types.window.get(&x.window_type);
                    (&x.wall, x.at, t.map_or(0.0, |t| t.width))
                }
                ElementData::Opening(x) => match &x.host {
                    OpeningHost::Wall {
                        wall, at, width, ..
                    } => (wall, *at, *width),
                    OpeningHost::Slab { .. } => continue,
                },
                _ => continue,
            };
            if let Some(line) = walls.get(&(e.level.as_str(), wall.as_str())) {
                let ends = [line.at(at, 0.0).0, line.at(at + wide, 0.0).0];
                let [u0, u1, ..] = s.span(&ends);
                open.push((u0 - CLEAR, u1 + CLEAR));
            }
        }
        (fronts, open)
    }
}
