// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Clouds round what a sheet shows otherwise than the one before (D-183). Two drawings of the same view are
//! compared line by line, whatever elements they come from: a cloud is where one sees a
//! difference. Dimensions, axes, rules of tables and the places of texts are not looked at, for they follow the rest.

use crate::labels::text_box;
use crate::svg::{LAYERED, MARGIN, TITLE_H, TITLE_W, onto_sheet, scale};
use crate::{Drawing, Mm, Point2, Shape, add, say, sub};
use bimowl_core::math::Exact;
use std::collections::{BTreeMap, BTreeSet};

/// A closed line in mm on paper, clockwise as one looks at the sheet; each piece of it bulges outwards.
pub type Cloud = Vec<(f64, f64)>;

/// What became of a sheet.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Revised {
    pub clouds: Vec<Cloud>,
    /// Clouds that lie apart.
    pub places: usize,
    /// Rows of a list that are gone, so that there is nothing to put a cloud round.
    pub gone: usize,
}

impl Revised {
    pub fn is_same(&self) -> bool {
        self.places == 0 && self.gone == 0
    }

    /// `2 places`, `none`.
    pub fn said(&self, language: &str) -> String {
        match (self.places, self.gone) {
            (0, 0) => say::word(language, "none").into(),
            (0, n) => say::say(language, "{0} gone", &[&n.to_string()]),
            (1, _) => say::say(language, "{0} place", &["1"]),
            (n, _) => say::say(language, "{0} places", &[&n.to_string()]),
        }
    }
}

/// Lines nearer than this are the same (mm in the building).
const NEAR: Mm = 1.0;
/// Less of a line is no difference.
const LEAST: Mm = 5.0;
/// On paper: side of a cell, how far a cloud keeps from what it is round, and one bulge of it.
const CELL: f64 = 2.0;
const AWAY: f64 = 2.5;
const BULGE: f64 = 5.0;
/// Cells between two clouds that make them one, and those of a hole that is not worth a cloud.
const APART: usize = 2;
const HOLE: usize = 200;

/// The layer of the names, uses and areas of rooms.
const ROOMS: &str = "A-AREA";

type Box = (Point2, Point2);

fn around(all: &[Point2]) -> Option<Box> {
    let first = *all.first()?;
    Some(all.iter().fold((first, first), |(a, b), q| {
        (
            Point2::new(a.x.min(q.x), a.y.min(q.y)),
            Point2::new(b.x.max(q.x), b.y.max(q.y)),
        )
    }))
}

/// Layer and fill, then direction and distance from the origin.
type Line = (String, [i64; 3]);
/// The pieces on one line: from and to, along it.
type Pieces = BTreeMap<Line, Vec<(Mm, Mm)>>;

#[derive(Default)]
struct Seen {
    lines: Pieces,
    /// Circles and arcs by what they are.
    round: BTreeMap<String, Box>,
}

fn cells(v: f64) -> i64 {
    (v / NEAR).round() as i64
}

fn direction(l: &Line) -> Point2 {
    Point2::new(l.1[0] as f64 / 1e5, l.1[1] as f64 / 1e5)
}

fn seen(d: &Drawing) -> Seen {
    let mut out = Seen::default();
    for x in &d.prims {
        let thin = x.layer == "A-WALL-LAYR" && scale(d) > LAYERED;
        if thin || matches!(x.layer, "S-GRID" | "A-DIMS" | "A-LEVEL" | "A-ANNO") {
            continue;
        }
        let mut line = |layer: String, a: Point2, b: Point2| {
            let v = sub(b, a);
            let long = v.x.hypotenuse(v.y);
            if long < 1e-6 {
                return;
            }
            let mut u = Point2::new(v.x / long, v.y / long);
            // one way for both ways
            if u.x < -1e-6 || (u.x.abs() <= 1e-6 && u.y < 0.0) {
                u = Point2::new(-u.x, -u.y);
            }
            let whole = |v: f64| (v * 1e5).round() as i64;
            let off = u.x * a.y - u.y * a.x;
            let key = (layer, [whole(u.x), whole(u.y), cells(off)]);
            let u = direction(&key);
            let (s, t) = (a.x * u.x + a.y * u.y, b.x * u.x + b.y * u.y);
            out.lines.entry(key).or_default().push((s.min(t), s.max(t)));
        };
        let mut ring = |layer: String, v: &[Point2]| {
            for (i, a) in v.iter().enumerate() {
                line(layer.clone(), *a, v[(i + 1) % v.len()]);
            }
        };
        match &x.shape {
            Shape::Line(a, b) => line(x.layer.to_string(), *a, *b),
            Shape::Polygon(v) => ring(x.layer.to_string(), v),
            Shape::Hatch(v, class) => ring(format!("{} {class}", x.layer), v),
            Shape::Circle(c, r) => {
                let key = format!("{} {} {} {}", x.layer, cells(c.x), cells(c.y), cells(*r));
                let far = Point2::new(*r, *r);
                out.round.insert(key, (sub(*c, far), add(*c, far, 1.0)));
            }
            Shape::Arc(c, r, from, to) => {
                let deg = |v: f64| (v * 10.0).round() as i64;
                let (x0, y0, r0) = (cells(c.x), cells(c.y), cells(*r));
                let key = format!("{} {x0} {y0} {r0} {} {}", x.layer, deg(*from), deg(*to));
                let steps = 8;
                let at = |i: usize| {
                    let a = (from + (to - from) * i as f64 / steps as f64).to_radians();
                    Point2::new(c.x + r * a.cosine(), c.y + r * a.sine())
                };
                let all: Vec<Point2> = (0..=steps).map(at).collect();
                if let Some(b) = around(&all) {
                    out.round.insert(key, b);
                }
            }
            Shape::Text(..) | Shape::Dim(..) => {}
        }
    }
    out
}

/// What of `a` is not in `b`.
fn less(a: &[(Mm, Mm)], b: &[(Mm, Mm)]) -> Vec<(Mm, Mm)> {
    let mut left = a.to_vec();
    for (s, t) in b {
        let mut next = Vec::new();
        for (u, v) in left {
            if *t <= u || *s >= v {
                next.push((u, v));
                continue;
            }
            next.extend([(u, *s), (*t, v)].iter().filter(|x| x.1 > x.0));
        }
        left = next;
    }
    left.retain(|x| x.1 - x.0 > LEAST);
    left
}

fn only(a: &Seen, b: &Seen, out: &mut Vec<Box>) {
    for (key, pieces) in &a.lines {
        // a line on the edge of two cells may be in the next one
        let beside = [-1, 0, 1].map(|k| (key.0.clone(), [key.1[0], key.1[1], key.1[2] + k]));
        let others = beside.iter().filter_map(|k| b.lines.get(k)).flatten();
        let others: Vec<(Mm, Mm)> = others.copied().collect();
        let u = direction(key);
        let foot = Point2::new(-u.y * key.1[2] as f64 * NEAR, u.x * key.1[2] as f64 * NEAR);
        let rest = less(pieces, &others).into_iter();
        out.extend(rest.filter_map(|(s, t)| around(&[add(foot, u, s), add(foot, u, t)])));
    }
    let round = a.round.iter().filter(|x| !b.round.contains_key(x.0));
    out.extend(round.map(|x| *x.1));
}

/// A text on a drawing.
struct Said<'a> {
    layer: &'static str,
    id: Option<&'a str>,
    text: &'a str,
    at: Box,
}

fn texts(d: &Drawing) -> Vec<Said<'_>> {
    let n = scale(d);
    let said = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Text(c, h, t) => {
            let r = text_box(*c, *h, t, n).corners();
            Some(Said {
                layer: x.layer,
                id: x.id.as_deref(),
                text: t,
                at: (r[0], r[2]),
            })
        }
        _ => None,
    });
    said.collect()
}

/// Texts of `a` that `b` has not, as often as they are there. A room that `b` has too must say the same
/// there: two rooms may have changed places.
fn unsaid<'a>(a: &'a [Said<'a>], b: &'a [Said<'a>]) -> Vec<&'a Said<'a>> {
    let mut known: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    let mut rooms: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for x in b {
        *known.entry((x.layer, x.text)).or_default() += 1;
        if let (ROOMS, Some(id)) = (x.layer, x.id) {
            rooms.entry(id).or_default().push(x.text);
        }
    }
    let new = |x: &&'a Said<'a>| {
        let room = x.id.filter(|_| x.layer == ROOMS);
        if let Some(there) = room.and_then(|id| rooms.get(id)) {
            return !there.contains(&x.text);
        }
        match known.get_mut(&(x.layer, x.text)) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        }
    };
    a.iter().filter(new).collect()
}

/// Clouds on `sheet` round what is not in `new` as it is in `old`, the same view of the model before. `new` is
/// `sheet`, or the same drawn again in the scale of `old`: ground and axes run on by so much on paper.
pub fn revised(old: &Drawing, new: &Drawing, sheet: &Drawing) -> Revised {
    let (a, b) = (seen(old), seen(new));
    let mut all = Vec::new();
    only(&b, &a, &mut all);
    only(&a, &b, &mut all);
    let (before, now) = (texts(old), texts(new));
    let said = unsaid(&now, &before);
    // the name of a room goes with its area
    let ids: BTreeSet<&str> = said.iter().filter_map(|x| x.id).collect();
    let of = now.iter().filter(|x| x.id.is_some_and(|i| ids.contains(i)));
    all.extend(said.iter().copied().chain(of).map(|x| x.at));
    // a text that went has another in its place, or nothing
    let mut there: BTreeMap<&str, usize> = BTreeMap::new();
    said.iter()
        .for_each(|x| *there.entry(x.layer).or_default() += 1);
    for x in unsaid(&before, &now) {
        match there.get_mut(x.layer) {
            Some(n) if *n > 0 => *n -= 1,
            _ => all.push(x.at),
        }
    }
    round(sheet, &all, AWAY, 0)
}

/// The same for a sheet of a list, against all sheets the list had: rows of a table, columns of a list of
/// types. Where a row stands is no difference.
pub fn listed(old: &[&Drawing], new: &Drawing, first: bool) -> Revised {
    type Rows = Vec<(Vec<String>, Box)>;
    let rows = |d: &Drawing| -> Rows {
        let by_row = d.prims.iter().all(|x| x.layer == "A-ANNO");
        let n = scale(d);
        let mut out: BTreeMap<i64, Vec<(f64, String, Box)>> = BTreeMap::new();
        for x in &d.prims {
            let Shape::Text(c, h, t) = &x.shape else {
                continue;
            };
            let (key, along) = if by_row { (c.y, c.x) } else { (c.x, -c.y) };
            let r = text_box(*c, *h, t, n).corners();
            let b = (r[0], r[2]);
            // a hundredth of a millimetre on paper
            let key = (key / n * 100.0).round() as i64;
            out.entry(key).or_default().push((along, t.clone(), b));
        }
        let rows = out.into_values().filter_map(|mut v| {
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            let ends: Vec<Point2> = v.iter().flat_map(|x| [x.2.0, x.2.1]).collect();
            Some((v.into_iter().map(|x| x.1).collect(), around(&ends)?))
        });
        rows.collect()
    };
    let before: BTreeSet<Vec<String>> = (old.iter())
        .flat_map(|d| rows(d).into_iter().map(|x| x.0))
        .collect();
    let now = rows(new);
    let boxes: Vec<Box> = (now.iter())
        .filter(|x| !before.contains(&x.0))
        .map(|x| x.1)
        .collect();
    // told once, on the first sheet, if no row says it
    let lost = match first && boxes.is_empty() {
        true => {
            let heads: BTreeSet<&String> = now.iter().filter_map(|x| x.0.first()).collect();
            let gone = before.iter().filter_map(|x| x.first());
            gone.filter(|h| old.len() == 1 && !heads.contains(h))
                .count()
        }
        false => 0,
    };
    // rows stand close to each other
    round(new, &boxes, 0.0, lost)
}

/// Cells of the sheet a cloud covers.
struct Cells {
    w: usize,
    h: usize,
    on: Vec<bool>,
}

impl Cells {
    fn get(&self, x: i64, y: i64) -> bool {
        let inside = x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h;
        inside && self.on[y as usize * self.w + x as usize]
    }

    /// Every cell within `r` of one that is `v` is `v` too.
    fn grow(&mut self, r: usize, v: bool) {
        for along_x in [true, false] {
            let from = self.on.clone();
            for y in 0..self.h {
                for x in 0..self.w {
                    let (at, end) = if along_x { (x, self.w) } else { (y, self.h) };
                    let mut near = at.saturating_sub(r)..=(at + r).min(end - 1);
                    if near.any(|k| {
                        from[if along_x {
                            y * self.w + k
                        } else {
                            k * self.w + x
                        }] == v
                    }) {
                        self.on[y * self.w + x] = v;
                    }
                }
            }
        }
    }

    /// Groups of cells that are `v` and touch at a side.
    fn groups(&self, v: bool) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.on.len()];
        let mut out = Vec::new();
        for i in 0..self.on.len() {
            if seen[i] || self.on[i] != v {
                continue;
            }
            seen[i] = true;
            let (mut group, mut k) = (vec![i], 0);
            while let Some(&c) = group.get(k) {
                k += 1;
                let (x, y) = (c % self.w, c / self.w);
                let beside = [
                    (x > 0).then(|| c - 1),
                    (x + 1 < self.w).then(|| c + 1),
                    (y > 0).then(|| c - self.w),
                    (y + 1 < self.h).then(|| c + self.w),
                ];
                for n in beside.into_iter().flatten() {
                    if !seen[n] && self.on[n] == v {
                        seen[n] = true;
                        group.push(n);
                    }
                }
            }
            out.push(group);
        }
        out
    }

    /// The outlines, with the cells to the right as one walks.
    fn outlines(&self) -> Vec<Vec<(i64, i64)>> {
        let mut next: BTreeMap<(i64, i64), Vec<(i64, i64)>> = BTreeMap::new();
        for y in 0..self.h as i64 {
            for x in 0..self.w as i64 {
                if !self.get(x, y) {
                    continue;
                }
                let ring = [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)];
                let beside = [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)];
                for (i, b) in beside.iter().enumerate() {
                    if !self.get(b.0, b.1) {
                        next.entry(ring[i]).or_default().push(ring[(i + 1) % 4]);
                    }
                }
            }
        }
        let mut out = Vec::new();
        while let Some((&start, _)) = next.iter().next() {
            let mut line = vec![start];
            let (mut at, mut came) = (start, (0, 0));
            while let Some(mut ways) = next.remove(&at) {
                // where two corners touch, the one to the right keeps to its own cells
                let right = |w: &(i64, i64)| came.0 * (w.1 - at.1) - came.1 * (w.0 - at.0) > 0;
                let k = ways.iter().position(right).unwrap_or(0);
                let to = ways.remove(k);
                if !ways.is_empty() {
                    next.insert(at, ways);
                }
                came = (to.0 - at.0, to.1 - at.1);
                at = to;
                if at == start {
                    break;
                }
                line.push(at);
            }
            out.push(line);
        }
        out
    }
}

fn round(d: &Drawing, boxes: &[Box], away: f64, gone: usize) -> Revised {
    let (w, h) = d.paper.size;
    let to = onto_sheet(d);
    let count = |v: f64| (v / CELL).ceil() as usize;
    let mut c = Cells {
        w: count(w),
        h: count(h),
        on: vec![false; count(w) * count(h)],
    };
    for (a, b) in boxes {
        // the top of the paper is where the drawing is highest
        let ((x0, y1), (x1, y0)) = (to(a), to(b));
        let (x0, x1) = (x0 - away, x1 + away);
        let (y0, y1) = (y0 - away, y1 + away);
        if x1 < MARGIN || y1 < MARGIN || x0 > w - MARGIN || y0 > h - MARGIN {
            continue;
        }
        let cell = |v: f64, most: usize| ((v / CELL).floor().max(0.0) as usize).min(most - 1);
        for y in cell(y0, c.h)..=cell(y1, c.h) {
            for x in cell(x0, c.w)..=cell(x1, c.w) {
                c.on[y * c.w + x] = true;
            }
        }
    }
    c.grow(APART, true);
    c.grow(APART, false);
    for g in c.groups(false).into_iter().filter(|g| g.len() < HOLE) {
        g.into_iter().for_each(|i| c.on[i] = true);
    }
    // inside the border, and off the title block
    for y in 0..c.h {
        for x in 0..c.w {
            let (l, t) = (x as f64 * CELL, y as f64 * CELL);
            let (r, b) = (l + CELL, t + CELL);
            let out = l < MARGIN + 1.0 || t < MARGIN + 1.0;
            let out = out || r > w - MARGIN - 1.0 || b > h - MARGIN - 1.0;
            let title = r > w - MARGIN - TITLE_W - 1.0 && b > h - MARGIN - TITLE_H - 1.0;
            if out || title {
                c.on[y * c.w + x] = false;
            }
        }
    }
    let places = c.groups(true).len();
    let clouds = c.outlines().into_iter().map(|line| {
        // points as far from each other along the line as a bulge is wide
        let n = ((line.len() as f64 * CELL / BULGE).round() as usize).max(6);
        let at = (0..n).map(|i| {
            let s = i as f64 * line.len() as f64 / n as f64;
            let (k, part) = (s.floor() as usize, s.fract());
            let (a, b) = (line[k % line.len()], line[(k + 1) % line.len()]);
            let on = |u: i64, v: i64| (u as f64 + (v - u) as f64 * part) * CELL;
            (on(a.0, b.0), on(a.1, b.1))
        });
        at.collect()
    });
    Revised {
        clouds: clouds.collect(),
        places,
        gone,
    }
}
