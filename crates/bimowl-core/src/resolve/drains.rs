// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `drain R100 on house at A, C`: a gutter along every low side of the roof, and downpipes from it
//! beside the wall. Without `at` there are as many as the water needs, clear of what opens.

use std::collections::BTreeMap;

use super::Loc;
use super::elements::{B, Body, Draft, EPS, contains};
use super::routes::anchor;
use crate::lang::ast::Name;
use crate::math::Exact;
use crate::model::drain::{APART, Eave, PARAPET, clip, eaves, edge, serve, takes};
use crate::model::{
    Drain, DrainPart, DrainType, Element, ElementData, Look, Mm, OpeningHost, Point2, Project,
    Section, Shaft, Track,
};

/// Between the wall and a downpipe, for its brackets.
const OFF: Mm = 30.0;
/// From the corner of the building to a downpipe, and from one to what opens beside it.
const CLEAR: Mm = 100.0;
/// A wall whose line is no farther from the low side of the outline stands under it.
const NEAR: Mm = 1500.0;
/// No low side needs more downpipes.
const MANY: usize = 40;

/// How far the middle of an overflow is from the outlet beside it.
const ASIDE: Mm = 1000.0;
/// An overflow is so wide and high.
const SPILL: (Mm, Mm) = (300.0, 100.0);
/// A parapet stands no farther from the edge, over its thickness.
const RIM: Mm = 300.0;

/// What a `drain` line says of the way of the water.
#[derive(Debug, Clone, Default)]
pub(super) struct Ways {
    pub(super) axes: Vec<Name>,
    pub(super) to: Vec<Look>,
    pub(super) into: Vec<Name>,
    pub(super) overflow: Vec<Look>,
    pub(super) fall: Option<f64>,
}

impl Ways {
    /// Whether it says what only a flat roof has.
    fn flat(&self) -> bool {
        !self.to.is_empty()
            || !self.into.is_empty()
            || !self.overflow.is_empty()
            || self.fall.is_some()
    }
}

/// The place nearest to `u` between `lo` and `hi` where `r` to both sides nothing opens; `u` if
/// there is none.
fn free(open: &[(Mm, Mm)], (lo, hi): (Mm, Mm), r: Mm, u: Mm) -> Mm {
    let shut = |x: Mm| open.iter().any(|o| x > o.0 - r + EPS && x < o.1 + r - EPS);
    let beside = open.iter().flat_map(|o| [o.0 - r, o.1 + r]);
    let able = std::iter::once(u).chain(beside);
    let able = able.filter(|x| *x >= lo - EPS && *x <= hi + EPS && !shut(*x));
    let near = able.min_by(|a, b| (a - u).abs().total_cmp(&(b - u).abs()));
    near.unwrap_or(u)
}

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
    /// `out` with the parts of every `drain` line.
    pub(super) fn drains(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        out: Vec<Element>,
        shafts: &[Shaft],
        rain: f64,
    ) -> Vec<Element> {
        if !drafts.iter().any(|d| matches!(d.body, Body::Drain(..))) {
            return out;
        }
        let mut made: Vec<(usize, Loc, Element)> = Vec::new();
        for d in drafts {
            let Body::Drain(roof, way) = &d.body else {
                continue;
            };
            for e in self.drained(grid, d, (roof, way), (&out, shafts), rain) {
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
        self.among(out, made)
    }

    /// `out` with what else is `made`, each after the rest of its level. The last origins are
    /// those of `out`.
    pub(super) fn among(
        &mut self,
        out: Vec<Element>,
        made: Vec<(usize, Loc, Element)>,
    ) -> Vec<Element> {
        if made.is_empty() {
            return out;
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
        (roof, way): (&Name, &Ways),
        (all, shafts): (&[Element], &[Shaft]),
        rain: f64,
    ) -> Vec<Element> {
        let level = self.cx.levels[d.level].0.name.clone();
        let ty = d.type_name.as_ref();
        let Some(t) = ty.and_then(|t| self.cx.types.drain.get(t)).cloned() else {
            return Vec::new();
        };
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
        let corners = slab.boundary.iter();
        let ring: Vec<Point2> = corners.filter_map(|a| grid.grid.resolve(a)).collect();
        let over = slab.pitch.as_ref().map(|p| p.eaves);
        let sides: Vec<Eave> = match &slab.pitch {
            Some(pitch) => {
                if way.flat() {
                    let msg = format!("{} falls to its gutters already", roof.text);
                    let hint = "`to`, `into`, `overflow` and `fall` are for a flat roof";
                    return wrong(roof.span, "E0110", msg, hint);
                }
                let Some(all) = eaves(&ring, pitch) else {
                    let msg = format!("{} has a low side that is not straight", roof.text);
                    let hint =
                        "a gutter needs a side of the outline that looks the way the roof falls";
                    return wrong(roof.span, "E0110", msg, hint);
                };
                all
            }
            None => {
                if way.to.is_empty() && way.into.is_empty() {
                    let msg = format!("{} is flat: say where its water goes", roof.text);
                    let hint = "over an edge, `to north`, or beside a shaft for `drain`, `into riser`; or give the slab a `fall`";
                    return wrong(roof.span, "E0110", msg, hint);
                }
                let mut all = Vec::new();
                for side in &way.to {
                    let Some(e) = edge(&ring, *side) else {
                        let msg =
                            format!("{} has no straight edge to the {}", roof.text, side.name());
                        let hint = "name another side, or a shaft for `drain`: into riser";
                        return wrong(roof.span, "E0110", msg, hint);
                    };
                    all.push(e);
                }
                // each side has what is nearer to it than to the others
                let lines: Vec<Side> = all.iter().map(Side::of).collect();
                for (i, e) in all.iter_mut().enumerate() {
                    for (_, o) in lines.iter().enumerate().filter(|x| x.0 != i) {
                        e.catch = clip(&e.catch, |q| lines[i].local(q).1 - o.local(q).1);
                    }
                }
                all
            }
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
        for n in &way.axes {
            let meets = sides.iter().any(|e| {
                let u = place(n, e.side).map(|p| at(&Side::of(e), e.side, p));
                u.is_some_and(|u| u > -EPS && u < e.length() + EPS)
            });
            if !meets {
                let ways: Vec<&str> = sides.iter().map(|e| e.side.name()).collect();
                let what = if over.is_some() {
                    "gutter"
                } else {
                    "drained edge"
                };
                let msg = format!("{n} crosses no {what} of {}", roof.text);
                let hint = match ways.is_empty() {
                    true => "`at` goes with `to north`; a shaft has a place already".to_string(),
                    false => format!(
                        "the water goes {}: name axes that end there",
                        ways.join(", ")
                    ),
                };
                return wrong(n.span, "E0110", msg, &hint);
            }
        }
        for n in &way.into {
            let shaft = shafts.iter().find(|s| s.name == n.text);
            let Some(shaft) = shaft else {
                let names: Vec<&str> = shafts.iter().map(|s| s.name.as_str()).collect();
                let hint = format!("shafts: {}", names.join(", "));
                return wrong(n.span, "E0111", format!("no shaft \"{n}\""), &hint);
            };
            if !shaft.levels.contains(&level) || !shaft.media.iter().any(|m| m == "drain") {
                let msg = format!("shaft {n} takes no water from {level}");
                let hint = format!("e.g. shaft {n} within {n} levels L00..{level} for drain");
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
                    fall: way.fall.filter(|_| part == DrainPart::Outlet),
                }),
                arcs: Vec::new(),
            });
        };
        let mut spills: Vec<(Look, Vec<Mm>)> = Vec::new();
        for e in &sides {
            let (s, side) = (Side::of(e), Some(e.side));
            let word = e.side.name();
            let (r, eaves) = (t.diameter / 2.0, over.unwrap_or(0.0));
            let (fronts, open) = self.beneath(grid, &s, d.level, eaves, all);
            let far = |u: Mm| {
                let on = fronts.iter().filter(|f| f.0 < u + r && f.1 > u - r);
                let out = on.map(|f| f.2).fold(Mm::MIN, Mm::max);
                match out > Mm::MIN {
                    true => out + OFF + r,
                    false => r - eaves,
                }
            };
            let (lo, hi) = (eaves + r, e.length() - eaves - r);
            let named = way.axes.iter().filter_map(|n| {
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
                    match over {
                        Some(_) => all.iter().all(|x| takes(&t, x, rain).is_none()),
                        None => {
                            let step = (hi - lo) / (*n).max(1) as f64;
                            let most = t.outlet_takes() / rain;
                            step <= APART && all.iter().all(|x| x.m2() <= most)
                        }
                    }
                };
                let n = (1..=MANY).find(enough).unwrap_or(1);
                let clear = |u: Mm| free(&open, (lo, hi), r, u);
                let spots = spread(n).into_iter().enumerate();
                pipes = spots
                    .map(|(i, u)| ((i + 1).to_string(), clear(u)))
                    .collect();
            }
            let rim = self.rim(grid, &s, &level, all);
            if over.is_some() {
                push(format!("gutter-{word}"), DrainPart::Gutter, side, e.edge);
            } else if rim.is_some() && way.overflow.is_empty() {
                spills.push((e.side, pipes.iter().map(|p| p.1).collect()));
            }
            for (n, u) in pipes {
                let u = u.round();
                let foot = s.point(u, far(u));
                let mut from = s.point(u, 0.0);
                if over.is_none() {
                    from = s.point(u, rim.map_or(-CLEAR, |x| x.0));
                    push(
                        format!("outlet-{word}-{n}"),
                        DrainPart::Outlet,
                        side,
                        [from, foot],
                    );
                }
                push(
                    format!("pipe-{word}-{n}"),
                    DrainPart::Pipe,
                    side,
                    [foot, from],
                );
            }
        }
        for n in &way.into {
            let Some(shaft) = shafts.iter().find(|s| s.name == n.text) else {
                continue;
            };
            let [from, foot] = self.beside(grid, shaft, &ring, d.level, &t, all);
            push(format!("outlet-{n}"), DrainPart::Outlet, None, [from, foot]);
            push(format!("pipe-{n}"), DrainPart::Pipe, None, [foot, from]);
        }
        spills.extend(way.overflow.iter().map(|l| (*l, Vec::new())));
        for (side, beside) in spills {
            let s = edge(&ring, side).map(|e| (Side::of(&e), e.length()));
            let rim = s.as_ref().and_then(|(s, _)| self.rim(grid, s, &level, all));
            let (Some((s, l)), Some((inner, outer))) = (s, rim) else {
                let msg = format!("{} has no parapet on the {}", roof.text, side.name());
                let hint = "without one the water goes over the edge by itself";
                self.cx.error(d.loc, "E0110", msg, Some(hint.into()));
                return Vec::new();
            };
            let (_, open) = self.beneath(grid, &s, d.level, 0.0, all);
            let room = (SPILL.0, l - SPILL.0);
            let u = match beside.first() {
                Some(u) if u + ASIDE <= room.1 => u + ASIDE,
                Some(u) => u - ASIDE,
                None => l / 2.0,
            };
            let u = free(&open, room, SPILL.0 / 2.0, u).round();
            let ends = [s.point(u, inner), s.point(u, outer)];
            let name = format!("overflow-{}", side.name());
            push(name, DrainPart::Overflow, Some(side), ends);
        }
        out
    }

    /// The parapet along an edge of a roof: how far out its inner and its outer face are.
    fn rim(&self, grid: &Project, s: &Side, level: &str, all: &[Element]) -> Option<(Mm, Mm)> {
        let walls = all.iter().filter(|e| e.level == level);
        let faces = walls.filter_map(|e| {
            let ElementData::Wall(w) = &e.data else {
                return None;
            };
            w.height.filter(|h| *h <= PARAPET)?;
            let line = grid.wall_track(&w.path).filter(|l| l.arc.is_none())?;
            let thick = self.cx.types.wall.get(&w.wall_type)?.thickness;
            let [u0, u1, v0, v1] = s.span(&[line.a, line.b]);
            let along = v1 - v0 < 1.0 && v0.abs() < thick + RIM && u1 > 0.0 && u1 - u0 > 1.0;
            along.then_some((v0 - thick / 2.0, v0 + thick / 2.0))
        });
        faces.min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// An outlet beside a shaft, on the side the roof has most of, clear of walls and beams, and
    /// the place of its pipe in the shaft.
    fn beside(
        &self,
        grid: &Project,
        shaft: &Shaft,
        ring: &[Point2],
        roof: usize,
        t: &DrainType,
        all: &[Element],
    ) -> [Point2; 2] {
        let hole = shaft.outline(grid);
        let ends = |v: &[Point2], f: fn(&Point2) -> Mm| {
            let lo = v.iter().map(f).fold(Mm::MAX, Mm::min);
            (lo, v.iter().map(f).fold(Mm::MIN, Mm::max))
        };
        let ((x0, x1), (y0, y1)) = (ends(&hole, |q| q.x), ends(&hole, |q| q.y));
        let ((a, b), (c, e)) = (ends(ring, |q| q.x), ends(ring, |q| q.y));
        let middle = Point2::new(f64::midpoint(a, b), f64::midpoint(c, e));
        let r = t.diameter / 2.0;
        // walls right under the roof and on it, beams, and other holes
        let near = |l: &str| {
            let mut two = self.cx.levels[roof.saturating_sub(1)..=roof].iter();
            two.any(|x| x.0.name == l)
        };
        let shut = |q: Point2| {
            all.iter().filter(|e| near(&e.level)).any(|e| {
                let on = |path, thick: Option<Mm>| {
                    let (Some(line), Some(thick)): (Option<Track>, _) = (path, thick) else {
                        return false;
                    };
                    let (u, v) = line.local(q);
                    let room = thick / 2.0 + r + CLEAR;
                    v.abs() < room && u > -room && u < line.length() + room
                };
                match &e.data {
                    ElementData::Wall(w) => {
                        let thick = self.cx.types.wall.get(&w.wall_type).map(|t| t.thickness);
                        on(grid.wall_track(&w.path), thick)
                    }
                    ElementData::Beam(b) => {
                        let wide = self
                            .cx
                            .types
                            .beam
                            .get(&b.beam_type)
                            .map(|t| match t.section {
                                Section::Rect { width, .. } => width,
                                Section::Circle { diameter } => diameter,
                            });
                        on(grid.beam_track(b), wide)
                    }
                    ElementData::Opening(x) => match &x.host {
                        OpeningHost::Slab { boundary, .. } => {
                            let of = boundary.iter().filter_map(|a| grid.grid.resolve(a));
                            contains(&of.collect::<Vec<_>>(), q)
                        }
                        OpeningHost::Wall { .. } => false,
                    },
                    _ => false,
                }
            })
        };
        let into = r + OFF;
        let mut best: Option<(bool, Mm, [Point2; 2])> = None;
        for off in [300.0, 600.0, 900.0] {
            for share in [0.5, 0.25, 0.75] {
                let (x, y) = (x0 + (x1 - x0) * share, y0 + (y1 - y0) * share);
                for (from, foot) in [
                    ((x, y0 - off), (x, y0 + into)),
                    ((x, y1 + off), (x, y1 - into)),
                    ((x0 - off, y), (x0 + into, y)),
                    ((x1 + off, y), (x1 - into, y)),
                ] {
                    let [from, foot] = [from, foot].map(|q| Point2::new(q.0.round(), q.1.round()));
                    let bad = !contains(ring, from) || shut(from);
                    let far = (from.x - middle.x).hypotenuse(from.y - middle.y);
                    let less = |b: &(bool, Mm, _)| (bad, far) < (b.0, b.1);
                    if best.as_ref().is_none_or(less) {
                        best = Some((bad, far, [from, foot]));
                    }
                }
            }
            if best.as_ref().is_some_and(|b| !b.0) {
                break;
            }
        }
        best.map_or([middle, middle], |b| b.2)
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
