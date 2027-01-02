// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `rooms in <region> along x wall W10: bath 2400, office rest`: spaces side by side with the
//! partitions between them. Sizes are clear widths: half of every wall that stands on the
//! region's edge is taken off first (D-054).

use super::Loc;
use super::elements::{B, Body, Draft, EPS, on_level};
use super::regions::{Edge, Region, round};
use crate::lang::ast::{Corner, ElemKind, Name, RoomsStmt, Span};
use crate::lang::near;
use crate::math::Exact;
use crate::model::{
    AxisDir, Door, ElementData, GridRef, Mm, Point2, Project, Space, Wall, WallPath,
};
use std::collections::HashMap;

/// How far a wall may stand off a region's edge and still bound it.
const ON_EDGE: Mm = 1.0;
/// A room lies at a wall when it reaches so near to its face.
const BESIDE: Mm = 50.0;

/// A room that may be split again: its rectangle on the wall centre lines, the region its
/// name starts with and the draft of its space.
pub(super) struct Room {
    region: Region,
    root: String,
    draft: usize,
}

/// By level and name.
pub(super) type Rooms = HashMap<(usize, String), Room>;

/// The stretches of an outline that run along a line at `at`, given as (across, along): those with
/// the room on the lower side of the line and those with it on the higher one.
fn edges_along(ring: &[(Mm, Mm)], at: Mm, reach: Mm) -> [Vec<(Mm, Mm)>; 2] {
    let next = |i: usize| ring[(i + 1) % ring.len()];
    let twice: Mm = (0..ring.len())
        .map(|i| ring[i].0 * next(i).1 - next(i).0 * ring[i].1)
        .sum();
    let mut out = [Vec::new(), Vec::new()];
    for (i, p) in ring.iter().enumerate() {
        let q = next(i);
        if (p.0 - at).abs() > reach || (q.0 - at).abs() > reach || (q.1 - p.1).abs() < EPS {
            continue;
        }
        // the inside is to the left of an outline that turns to the left
        let lower = (q.1 > p.1) == (twice > 0.0);
        out[usize::from(!lower)].push((p.1.min(q.1), p.1.max(q.1)));
    }
    for side in &mut out {
        side.sort_by(|a, b| a.0.total_cmp(&b.0));
        side.dedup_by(|b, a| {
            let touch = b.0 <= a.1 + ON_EDGE;
            if touch {
                a.1 = a.1.max(b.1);
            }
            touch
        });
    }
    out
}

impl B<'_, '_> {
    pub(super) fn rooms(&mut self, li: usize, file: usize, span: Span, r: &RoomsStmt) {
        for region in &r.regions {
            if self.split(li, file, span, r, region).is_none() {
                self.broken.insert(li); // doors to these rooms are not worth an error of their own
            }
        }
    }

    fn split(
        &mut self,
        li: usize,
        file: usize,
        span: Span,
        r: &RoomsStmt,
        name: &Name,
    ) -> Option<()> {
        let loc = Loc { file, span };
        let (region, root) = match self.rooms.get(&(li, name.text.clone())) {
            Some(room) => {
                self.drafts[room.draft].removed = true; // its parts take its place
                (room.region.clone(), room.root.clone())
            }
            None => (self.find_region(file, name)?, name.text.clone()),
        };
        let thick = match &r.wall {
            Some(w) => match self.cx.types.wall.get(&w.text) {
                Some(t) => t.thickness,
                None => {
                    let at = Loc { file, span: w.span };
                    let hint = self.type_hint(crate::model::Kind::Wall, &w.text);
                    let msg = format!("unknown wall type \"{}\"", w.text);
                    self.cx.error(at, "E0104", msg, Some(hint));
                    return None;
                }
            },
            None => 0.0,
        };
        // clear distance between the walls on the two ends, and across
        let [w, e, s, n] = self.half_walls(li, &region);
        let ((from, to), length) = match r.dir {
            AxisDir::X => ((w, e), region.e.at - region.w.at),
            AxisDir::Y => ((s, n), region.n.at - region.s.at),
        };
        let walls = thick * (r.rooms.len() as Mm - 1.0);
        let clear = round(length - from - to);
        let fixed: Mm = r.rooms.iter().filter_map(|x| x.size).sum();
        let rests = r.rooms.iter().filter(|x| x.size.is_none()).count();
        let left = round(clear - walls - fixed);
        let sum = || {
            let list: Vec<String> = r
                .rooms
                .iter()
                .map(|x| match x.size {
                    Some(v) => format!("{} {v}", x.usage.text),
                    None => format!("{} rest", x.usage.text),
                })
                .collect();
            format!("{clear} clear = {} + walls {walls}", list.join(" + "))
        };
        if left < -EPS || (rests == 0 && left > EPS) || (rests > 0 && left < EPS) {
            let (msg, hint) = if rests == 0 && left > EPS {
                (
                    format!("the rooms leave {left} of \"{}\" unused", name.text),
                    format!("give one room `rest` instead of a size; {}", sum()),
                )
            } else {
                let over = if left < 0.0 {
                    format!("the rooms are {} too long for", -left)
                } else {
                    "nothing is left for `rest` in".to_string()
                };
                (format!("{over} \"{}\"", name.text), sum())
            };
            self.cx.error(loc, "E0125", msg, Some(hint));
            return None;
        }
        let share = round(left / rests.max(1) as Mm);
        let mut ok = true;
        for x in &r.rooms {
            let v = x.size.unwrap_or(share);
            let what = match (x.min, x.max) {
                (Some(m), _) if v < m - EPS => format!("min {m}: {} short", round(m - v)),
                (_, Some(m)) if v > m + EPS => format!("max {m}: {} too wide", round(v - m)),
                _ => continue,
            };
            let at = Loc {
                file,
                span: x.usage.span,
            };
            let msg = format!("{} gets {v}, {what}", x.usage.text);
            self.cx.error(at, "E0126", msg, Some(sum()));
            ok = false;
        }
        if !ok {
            return None;
        }

        let names: Vec<String> = r
            .rooms
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let same =
                    |y: &&crate::lang::ast::Room| y.name.is_none() && y.usage.text == x.usage.text;
                match &x.name {
                    Some(n) => n.text.clone(),
                    None if r.rooms.iter().filter(same).count() > 1 => {
                        let k = r.rooms[..=i].iter().filter(same).count();
                        format!("{}.{k}", x.usage.text)
                    }
                    None => x.usage.text.clone(),
                }
            })
            .collect();
        let (start, end) = match r.dir {
            AxisDir::X => (&region.w, &region.e),
            AxisDir::Y => (&region.s, &region.n),
        };
        let with = |lo: Edge, hi: Edge| match r.dir {
            AxisDir::X => Region {
                w: lo,
                e: hi,
                ..region.clone()
            },
            AxisDir::Y => Region {
                s: lo,
                n: hi,
                ..region.clone()
            },
        };
        let mut pos = from; // of the room's first clear face, from the region's first edge
        let mut edge = start.clone(); // centre line of the wall before the room
        for (i, x) in r.rooms.iter().enumerate() {
            let last = i + 1 == r.rooms.len();
            let face = pos + x.size.unwrap_or(share);
            let next = if last {
                end.clone()
            } else {
                start.moved(face + thick / 2.0)
            };
            let on_lines = with(edge.clone(), next.clone());
            let far = if last {
                end.moved(-to)
            } else {
                start.moved(face)
            };
            let mut inner = with(start.moved(pos), far);
            match r.dir {
                AxisDir::X => {
                    inner.s = region.s.moved(s);
                    inner.n = region.n.moved(-n);
                }
                AxisDir::Y => {
                    inner.w = region.w.moved(w);
                    inner.e = region.e.moved(-e);
                }
            }
            let at = Loc {
                file,
                span: x.usage.span,
            };
            let corners = [Corner::SW, Corner::SE, Corner::NE, Corner::NW];
            let name = format!("{root}.{}", names[i]);
            self.rooms.insert(
                (li, name.clone()),
                Room {
                    region: on_lines.clone(),
                    root: root.clone(),
                    draft: self.drafts.len(),
                },
            );
            let space = ElementData::Space(Space {
                usage: usage(&x.usage.text),
                boundary: corners.iter().map(|c| inner.point(*c)).collect(),
                massing: false,
            });
            self.push(
                li,
                ElemKind::Space,
                name,
                at,
                None,
                refs(&on_lines, &corners),
                Body::Ready(space),
            );
            if let (Some(w), false) = (&r.wall, last) {
                let ends = match r.dir {
                    AxisDir::X => [Corner::SE, Corner::NE],
                    AxisDir::Y => [Corner::NW, Corner::NE],
                };
                let wall = ElementData::Wall(Wall {
                    wall_type: String::new(),
                    path: WallPath::Between {
                        start: on_lines.point(ends[0]),
                        end: on_lines.point(ends[1]),
                    },
                    height: r.height,
                    under: false,
                    lean: 0.0,
                    dormer: None,
                });
                self.push(
                    li,
                    ElemKind::Wall,
                    format!("{root}.{}-{}", names[i], names[i + 1]),
                    at,
                    Some(w.text.clone()),
                    refs(&on_lines, &ends),
                    Body::Ready(wall),
                );
            }
            pos = face + thick;
            edge = next;
        }
        Some(())
    }

    /// Half the thickness of the walls that stand on the west, east, south and north edges.
    fn half_walls(&self, li: usize, r: &Region) -> [Mm; 4] {
        let p = Project {
            grid: self.cx.grid.clone(),
            ..Project::default()
        };
        let mut out: [Mm; 4] = [0.0; 4];
        for d in &self.drafts {
            if d.level != li || d.removed {
                continue;
            }
            let Some((a, b)) = wall_line(&p, d) else {
                continue;
            };
            // edges count along the axes of the region, which may be turned
            let (a, b) = (along_axes(&p, &r.w.axis, a), along_axes(&p, &r.w.axis, b));
            let half = self.half(d);
            let along =
                |lo: Mm, hi: Mm, u: Mm, v: Mm| u.max(v).min(hi) - u.min(v).max(lo) > ON_EDGE;
            let on = |u: Mm, v: Mm, at: Mm| (u - at).abs() < ON_EDGE && (v - at).abs() < ON_EDGE;
            let hits = [
                on(a.x, b.x, r.w.at) && along(r.s.at, r.n.at, a.y, b.y),
                on(a.x, b.x, r.e.at) && along(r.s.at, r.n.at, a.y, b.y),
                on(a.y, b.y, r.s.at) && along(r.w.at, r.e.at, a.x, b.x),
                on(a.y, b.y, r.n.at) && along(r.w.at, r.e.at, a.x, b.x),
            ];
            for (o, hit) in out.iter_mut().zip(hits) {
                if hit {
                    *o = o.max(half);
                }
            }
        }
        out
    }

    /// Half the thickness of the wall that stands on the axis at `pos` over a part of `lo..hi`.
    pub(super) fn half_on(
        &self,
        li: usize,
        (d, axis): (AxisDir, &str),
        pos: Mm,
        (lo, hi): (Mm, Mm),
    ) -> Mm {
        let p = Project {
            grid: self.cx.grid.clone(),
            ..Project::default()
        };
        // (along the axis, across it)
        let uv = |q: Point2| match d {
            AxisDir::X => (q.y, q.x),
            AxisDir::Y => (q.x, q.y),
        };
        let walls = self.drafts.iter().filter(|w| w.level == li && !w.removed);
        walls
            .filter_map(|w| {
                let (a, b) = wall_line(&p, w)?;
                let (a, b) = (along_axes(&p, axis, a), along_axes(&p, axis, b));
                let ((ua, va), (ub, vb)) = (uv(a), uv(b));
                let here = (va - pos).abs() < ON_EDGE && (vb - pos).abs() < ON_EDGE;
                let shared = ua.max(ub).min(hi) - ua.min(ub).max(lo);
                (here && shared > ON_EDGE).then(|| self.half(w))
            })
            .fold(0.0, Mm::max)
    }

    fn half(&self, wall: &Draft) -> Mm {
        let t = wall.type_name.as_ref();
        t.and_then(|t| self.cx.types.wall.get(t))
            .map_or(0.0, |t| t.thickness / 2.0)
    }

    /// The wall between two rooms: its name, where the length they share starts on it, and
    /// that length. Reports E0111 when there is none.
    pub(super) fn wall_between(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        d: &Draft,
        rooms: [&Name; 2],
        level: &str,
    ) -> Option<(String, Mm, Mm)> {
        let [a, b] = [
            self.room_ring(grid, drafts, d, rooms[0], level)?,
            self.room_ring(grid, drafts, d, rooms[1], level)?,
        ];
        let mut best: Option<(String, Mm, Mm)> = None;
        for w in on_level(drafts, d.level) {
            let Some((p, q)) = wall_line(grid, w) else {
                continue;
            };
            let reach = self.half(w) + ON_EDGE;
            // (position across the wall, extent along it) of the wall and of both rooms
            let upright = (p.x - q.x).abs() < EPS;
            let level = (p.y - q.y).abs() < EPS;
            let l = (q.x - p.x).hypotenuse(q.y - p.y);
            if l < EPS {
                continue;
            }
            // (across, along) for a point of the plan; a wall at an angle has a frame of its own
            let frame = |v: Point2| match (upright, level) {
                (true, _) => (v.x, v.y),
                (_, true) => (v.y, v.x),
                _ => {
                    let (x, y) = (v.x - p.x, v.y - p.y);
                    let (ux, uy) = ((q.x - p.x) / l, (q.y - p.y) / l);
                    (round(y * ux - x * uy), round(x * ux + y * uy))
                }
            };
            let ((at, from), (_, to)) = (frame(p), frame(q));
            let side = |ring: &[Point2]| {
                let none = (Mm::MAX, Mm::MIN, Mm::MAX, Mm::MIN);
                ring.iter().fold(none, |r, v| {
                    let (c, u) = frame(*v);
                    (r.0.min(c), r.1.max(c), r.2.min(u), r.3.max(u))
                })
            };
            let start = |lo: Mm, hi: Mm| if to >= from { lo - from } else { from - hi };
            // where their edges run along the wall, each on its side of it: a room may have a corner
            // that reaches round the other
            let along = |ring: &[Point2]| {
                let ring: Vec<_> = ring.iter().map(|v| frame(*v)).collect();
                edges_along(&ring, at, reach)
            };
            let (ea, eb) = (along(&a), along(&b));
            let runs = [(0, 1), (1, 0)].into_iter().flat_map(|(i, j)| {
                let (ours, theirs) = (&ea[i], &eb[j]);
                let pairs = ours
                    .iter()
                    .flat_map(move |x| theirs.iter().map(move |y| (x, y)));
                pairs.map(|(x, y)| (x.0.max(y.0), x.1.min(y.1)))
            });
            let runs = runs.map(|(lo, hi)| (lo.max(from.min(to)), hi.min(from.max(to))));
            let longest = runs.max_by(|x, y| (x.1 - x.0).total_cmp(&(y.1 - y.0)));
            if let Some((lo, hi)) = longest.filter(|x| x.1 - x.0 > ON_EDGE) {
                if best.as_ref().is_none_or(|x| hi - lo > x.2) {
                    best = Some((w.name.clone(), start(lo, hi), hi - lo));
                }
                continue;
            }
            let (a, b) = (side(&a), side(&b));
            let parts = |l: (Mm, Mm, Mm, Mm), r: (Mm, Mm, Mm, Mm)| {
                (l.1 - at).abs() <= reach && (r.0 - at).abs() <= reach
            };
            if !parts(a, b) && !parts(b, a) {
                continue;
            }
            let lo = a.2.max(b.2).max(from.min(to));
            let hi = a.3.min(b.3).min(from.max(to));
            if hi - lo > ON_EDGE && best.as_ref().is_none_or(|x| hi - lo > x.2) {
                best = Some((w.name.clone(), start(lo, hi), hi - lo));
            }
        }
        if best.is_none() {
            let msg = format!(
                "no wall between {} and {} on {level}",
                rooms[0].text, rooms[1].text
            );
            let hint = "they must be neighbours with a wall on their common side";
            self.cx.error(d.loc, "E0111", msg, Some(hint.into()));
        }
        best
    }

    /// `door`, opening to the side of its wall where `room` is.
    pub(super) fn opens_to(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        d: &Draft,
        mut door: Door,
        room: &Name,
        level: &str,
    ) -> Option<Door> {
        // the open air is where no room is; one may be called so
        let named = |s: &&Draft| s.ek == ElemKind::Space && s.name == room.text;
        let out = room.text == "outside" && on_level(drafts, d.level).all(|s| !named(&s));
        let rings: Vec<Vec<Point2>> = if out {
            let rooms = on_level(drafts, d.level).filter_map(|s| match &s.body {
                Body::Ready(ElementData::Space(s)) => Some(&s.boundary),
                _ => None,
            });
            let ring = |b: &Vec<crate::model::Anchor>| {
                b.iter().filter_map(|a| grid.grid.resolve(a)).collect()
            };
            rooms.map(ring).collect()
        } else {
            vec![self.room_ring(grid, drafts, d, room, level)?]
        };
        let width = (self.cx.types.door.get(&door.door_type)).map_or(0.0, |t| t.width);
        let host = |w: &&Draft| w.ek == ElemKind::Wall && w.name == door.wall;
        let wall = on_level(drafts, d.level).find(host)?;
        let Body::Ready(ElementData::Wall(w)) = &wall.body else {
            return None;
        };
        let line = grid.wall_track(&w.path)?;
        let off = self.half(wall) + BESIDE;
        let beside = |v: Mm| line.at(door.at + width / 2.0, v).0;
        let mut sides = [off, -off].map(beside).into_iter();
        door.into = sides.find(|q| rings.iter().any(|r| inside(*q, r)) != out);
        if door.into.is_none() {
            let msg = format!("door {} is not on room {} on {level}", d.name, room.text);
            let hint = "`into` names the room on one side of the door, the one its leaf opens to, or `outside`";
            let loc = Loc {
                file: d.loc.file,
                span: room.span,
            };
            self.cx.error(loc, "E0111", msg, Some(hint.into()));
            return None;
        }
        Some(door)
    }

    /// The outline of the space called `n`, or ending in `.n` if only one does.
    pub(super) fn room_ring(
        &mut self,
        grid: &Project,
        drafts: &[Draft],
        d: &Draft,
        n: &Name,
        level: &str,
    ) -> Option<Vec<Point2>> {
        let here: Vec<&Draft> = on_level(drafts, d.level)
            .filter(|s| s.ek == ElemKind::Space)
            .collect();
        let end = format!(".{}", n.text);
        let mut hits: Vec<&&Draft> = here.iter().filter(|s| s.name == n.text).collect();
        if hits.is_empty() {
            hits = here.iter().filter(|s| s.name.ends_with(&end)).collect();
        }
        if hits.is_empty()
            && let Some(plain) = self.outside.get(&n.text)
        {
            hits = here.iter().filter(|s| s.name == *plain).collect();
        }
        if hits.is_empty() {
            hits = here.iter().filter(|s| s.uses(&n.text)).collect();
        }
        if let [one] = hits.as_slice()
            && let Body::Ready(ElementData::Space(s)) = &one.body
        {
            let pts = s.boundary.iter().filter_map(|a| grid.grid.resolve(a));
            return Some(pts.collect());
        }
        // the hole of a stair or a part of the plan that has no space of its own
        if hits.is_empty()
            && let Some(Some(r)) = self.regions.get(&n.text)
        {
            use crate::lang::ast::Corner;
            let corners = [Corner::SW, Corner::SE, Corner::NE, Corner::NW];
            let at = corners.map(|c| grid.grid.resolve(&r.point(c)));
            return at.into_iter().collect();
        }
        if self.broken.contains(&d.level) {
            return None;
        }
        let (msg, hint) = if hits.is_empty() {
            let names = || here.iter().map(|s| s.name.as_str());
            // a room split again leaves its own name out: mid.wc, not mid.wash.wc
            let split = n.text.split_once('.').and_then(|(first, rest)| {
                let short = format!("{first}.{}", rest.rsplit_once('.')?.1);
                here.iter().any(|s| s.name == short).then_some(short)
            });
            let hint = match split.or_else(|| near(&n.text, names()).map(str::to_string)) {
                Some(x) => format!("did you mean {x}?"),
                None => {
                    let some: Vec<&str> = names().take(8).collect();
                    format!("rooms there include: {}", some.join(", "))
                }
            };
            (format!("no room \"{}\" on {level}", n.text), hint)
        } else {
            let all: Vec<&str> = hits.iter().map(|s| s.name.as_str()).collect();
            (
                format!("\"{}\" names {} rooms on {level}", n.text, hits.len()),
                format!("give the full name: {}", all.join(", ")),
            )
        };
        let loc = Loc {
            file: d.loc.file,
            span: n.span,
        };
        self.cx.error(loc, "E0111", msg, Some(hint));
        None
    }
}

fn inside(q: Point2, ring: &[Point2]) -> bool {
    let edges = (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()]));
    let cuts = edges.filter(|(a, b)| {
        (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x)
    });
    cuts.count() % 2 == 1
}

fn refs(r: &Region, corners: &[Corner]) -> Vec<GridRef> {
    corners.iter().map(|c| r.point(*c).grid).collect()
}

/// A point of the plan along the axes that `axis` belongs to.
fn along_axes(p: &Project, axis: &str, q: Point2) -> Point2 {
    p.grid.part(axis).map_or(q, |t| t.local(q))
}

/// Centre line of a wall draft.
fn wall_line(p: &Project, d: &Draft) -> Option<(Point2, Point2)> {
    match &d.body {
        Body::Ready(ElementData::Wall(w)) => p.wall_endpoints(&w.path),
        _ => None,
    }
}

/// The use in a word with a number: `bedroom-2` and `bedroom2` are bedrooms.
pub(super) fn usage(word: &str) -> String {
    crate::model::usual("room", unnumbered(word)).to_string()
}

pub(super) fn unnumbered(word: &str) -> &str {
    let stem = word.trim_end_matches(|c: char| c.is_ascii_digit());
    let bare = stem.strip_suffix('-').unwrap_or(stem);
    if stem.len() < word.len() && bare.len() > 1 {
        bare
    } else {
        word
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hall that turns a corner round a wc runs along two sides of it.
    #[test]
    fn edges_of_a_room_with_a_corner() {
        // (across, along): from 0 to 4 across, a corner of 2 x 3 left out
        let hall = [
            (0.0, 0.0),
            (4000.0, 0.0),
            (4000.0, 6000.0),
            (2000.0, 6000.0),
            (2000.0, 3000.0),
            (0.0, 3000.0),
        ];
        assert_eq!(
            edges_along(&hall, 2000.0, 60.0),
            [vec![], vec![(3000.0, 6000.0)]]
        );
        assert_eq!(
            edges_along(&hall, 4000.0, 60.0),
            [vec![(0.0, 6000.0)], vec![]]
        );
        let mut back = hall;
        back.reverse();
        assert_eq!(
            edges_along(&back, 2000.0, 60.0),
            [vec![], vec![(3000.0, 6000.0)]]
        );
        // two pieces of one side are one
        let split = [
            (0.0, 0.0),
            (4000.0, 0.0),
            (4000.0, 2000.0),
            (4000.0, 6000.0),
            (0.0, 6000.0),
        ];
        assert_eq!(edges_along(&split, 4000.0, 60.0)[0], [(0.0, 6000.0)]);
    }
}
