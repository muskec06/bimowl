// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Where two pipes in a floor would run through each other one goes under the other: down before it
//! and up behind it.

use crate::Medium;
use crate::parts::{COVER, Line, Part};
use bimowl_core::model::{ElementData, Mm, Point2, Project};
use std::collections::BTreeMap;

/// Between two pipes one over the other, and from the bend to the pipe it goes under.
const GAP: Mm = 2.0;
const BEND: Mm = 20.0;
/// What begins deeper than this under the floor comes from the storey below.
const DEEP: Mm = 200.0;
/// Beside the foot of what goes up; a flow and its return, 50 apart, both leave it room.
const WIDE: Mm = 60.0;
/// So often corners are looked at again.
const ROUNDS: usize = 4;

/// A level piece that lies already, or one that goes up to a tap, told from its foot.
#[derive(Clone)]
struct Lies {
    line: Line,
    r: Mm,
    /// So much more is kept free beside it, for the way to its foot.
    wide: Mm,
}

/// Along which axis a level line runs; `None` for one that goes up or is no longer than a dot.
fn runs(l: &Line) -> Option<bool> {
    let (x, y) = ((l[0].0.x - l[1].0.x).abs(), (l[0].0.y - l[1].0.y).abs());
    let level = (l[0].1 - l[1].1).abs() < 1.0;
    (level && x.max(y) >= 1.0).then_some(x >= y)
}

/// Where a point is along x or y, and beside it.
fn at(q: Point2, x: bool) -> (Mm, Mm) {
    if x { (q.x, q.y) } else { (q.y, q.x) }
}

/// The part of a line that `other` is in the way of, with a bend before and behind it.
fn meets(l: &Line, x: bool, r: Mm, other: &Lies) -> Option<(Mm, Mm)> {
    let need = r + other.r;
    let ((a, side), (b, _)) = (at(l[0].0, x), at(l[1].0, x));
    let ((c, s), (d, t)) = (at(other.line[0].0, x), at(other.line[1].0, x));
    let (low, high) = (c.min(d), c.max(d));
    let by = need + other.wide;
    let near = s.min(t) < side + by - 0.5 && s.max(t) > side - by + 0.5;
    let (foot, top) = (other.line[0].1, other.line[1].1);
    if !near || l[0].1 <= foot - need + 0.5 || l[0].1 >= top + need - 0.5 {
        return None;
    }
    let (from, to) = (low - by, high + by);
    let on = from < a.max(b) - 0.5 && to > a.min(b) + 0.5;
    on.then_some((from - BEND, to + BEND))
}

/// A straight piece on its way past the others: how deep it lies from where to where, along its axis.
struct Way {
    part: usize,
    line: Line,
    x: bool,
    r: Mm,
    deep: Vec<(Mm, Mm, Mm)>,
}

impl Way {
    fn point(&self, v: Mm) -> Point2 {
        let side = at(self.line[0].0, self.x).1;
        match self.x {
            true => Point2::new(v, side),
            false => Point2::new(side, v),
        }
    }

    /// Goes under all that lies there; going down it may meet what lies lower.
    fn under(&mut self, there: &[Lies]) {
        let mut open = std::mem::take(&mut self.deep);
        while let Some((from, to, z)) = open.pop() {
            let own = [(self.point(from), z), (self.point(to), z)];
            let hits = there.iter();
            let hits = hits.filter_map(|o| Some((meets(&own, self.x, self.r, o)?, o)));
            let first = hits.min_by(|p, q| p.0.0.total_cmp(&q.0.0));
            let Some(((c, d), o)) = first else {
                self.deep.push((from, to, z));
                continue;
            };
            let (c, d) = (c.max(from), d.min(to));
            // before it, under it, and behind it
            let low = o.line[0].1 - o.r - self.r - GAP;
            let three = [(from, c, z), (c, d, low), (d, to, z)];
            open.extend(three.into_iter().filter(|x| x.1 - x.0 > 0.5));
        }
        self.tidy();
    }

    fn tidy(&mut self) {
        self.deep.sort_by(|p, q| p.0.total_cmp(&q.0));
        self.deep.dedup_by(|q, p| {
            let same = (p.2 - q.2).abs() < 0.5;
            if same {
                p.1 = q.1;
            }
            same
        });
    }

    /// The end of the line at a place, and how deep it is there: whether it is the high end.
    fn end(&self, q: Point2) -> Option<(bool, Mm)> {
        let v = at(q, self.x);
        if (v.1 - at(self.line[0].0, self.x).1).abs() > 1.0 {
            return None;
        }
        let (first, last) = (self.deep.first()?, self.deep.last()?);
        match ((v.0 - first.0).abs() < 1.0, (v.0 - last.1).abs() < 1.0) {
            (true, _) => Some((false, first.2)),
            (_, true) => Some((true, last.2)),
            _ => None,
        }
    }

    /// Stays as deep as `low` from one end on, till it can come up beside no other pipe.
    fn stay(&mut self, high: bool, low: Mm, there: &[Lies]) {
        let (from, to) = (self.deep[0].0, self.deep[self.deep.len() - 1].1);
        let steps = ((to - from) / BEND).floor() as usize;
        let place = |k: usize| {
            let by = BEND * k as f64;
            if high { to - by } else { from + by }
        };
        let z = |v: Mm| {
            let on = self.deep.iter().find(|d| v >= d.0 - 0.1 && v <= d.1 + 0.1);
            on.map_or(low, |d| d.2)
        };
        let free = |k: &usize| {
            let (q, up) = (self.point(place(*k)), z(place(*k)));
            up <= low + 0.5 || !there.iter().any(|o| o.near(q, (low, up), self.r))
        };
        let Some(k) = (0..=steps).find(free) else {
            return;
        };
        let v = place(k);
        let mut out: Vec<(Mm, Mm, Mm)> = Vec::new();
        for (a, b, deep) in self.deep.drain(..) {
            // what is in the stretch goes no higher than `low`
            let (inside, rest) = match high {
                true => ((a.max(v), b), (a, b.min(v))),
                false => ((a, b.min(v)), (a.max(v), b)),
            };
            for ((a, b), z) in [(inside, deep.min(low)), (rest, deep)] {
                if b - a > 0.5 {
                    out.push((a, b, z));
                }
            }
        }
        self.deep = out;
        self.tidy();
    }

    /// Its level pieces and the bends between them, in its own direction. The end at a point others
    /// come to is as deep as `ends` says.
    fn lines(&self, ends: [Mm; 2]) -> Vec<Line> {
        let mut out: Vec<Line> = Vec::new();
        let mut z = ends[0];
        let mut last = self.deep[0].0;
        for (from, to, deep) in &self.deep {
            if (deep - z).abs() > 0.5 {
                out.push([(self.point(*from), z), (self.point(*from), *deep)]);
            }
            out.push([(self.point(*from), *deep), (self.point(*to), *deep)]);
            (z, last) = (*deep, *to);
        }
        if (z - ends[1]).abs() > 0.5 {
            out.push([(self.point(last), z), (self.point(last), ends[1])]);
        }
        let own = [self.line[0].0, self.line[1].0].map(|q| at(q, self.x).0);
        if own[0] > own[1] {
            out.reverse();
            out.iter_mut().for_each(|l| l.reverse());
        }
        // what goes up is told from its foot, as everywhere
        for l in out.iter_mut().filter(|l| runs(l).is_none()) {
            l.sort_by(|a, b| a.1.total_cmp(&b.1));
        }
        out
    }
}

impl Lies {
    /// Whether a pipe that goes up at a place comes too near.
    fn near(&self, q: Point2, (low, up): (Mm, Mm), r: Mm) -> bool {
        let need = self.r + r - 0.5;
        let off = |v: Mm, a: Mm, b: Mm| (a.min(b) - v).max(v - a.max(b)).max(0.0);
        let ((a, foot), (b, top)) = (self.line[0], self.line[1]);
        let (dx, dy) = (off(q.x, a.x, b.x), off(q.y, a.y, b.y));
        let dz = (low - top).max(foot - up).max(0.0);
        dx * dx + dy * dy + dz * dz < need * need
    }
}

/// Brings all pipes in the floors past each other. What stands lies first, then heating, cold and hot
/// water. The few centimetres down and up are not in `length`.
pub(crate) fn cross(all: &mut [Part]) {
    // the parts of one net that carry the same, however thick, are one pipe
    let mut pipes: Vec<Vec<usize>> = Vec::new();
    for (i, x) in all.iter().enumerate() {
        if matches!(x.medium, Medium::Waste | Medium::Stack) {
            continue;
        }
        let same = |o: &Part| {
            (&o.source, o.medium, o.back, &o.level) == (&x.source, x.medium, x.back, &x.level)
        };
        match pipes.iter_mut().find(|v| same(&all[v[0]])) {
            Some(v) => v.push(i),
            None => pipes.push(vec![i]),
        }
    }
    let new = |v: &[usize]| v.iter().all(|i| all[*i].new);
    pipes.sort_by_key(|v| (new(v), all[v[0]].medium as usize, v[0]));
    // what goes up to a tap has its place: the others go under its foot, but what stands stays
    let mut feet: Vec<(usize, Lies)> = Vec::new();
    for (k, i) in pipes
        .iter()
        .enumerate()
        .flat_map(|(k, v)| v.iter().map(move |i| (k, *i)))
    {
        for l in all[i].lines.iter().filter(|l| l[0].0 == l[1].0) {
            if l[0].1 > -DEEP && l[1].1 > l[0].1 {
                let r = all[i].diameter / 2.0;
                let foot = Lies {
                    line: *l,
                    r,
                    wide: WIDE,
                };
                feet.push((k, foot));
            }
        }
    }
    let fresh: Vec<bool> = pipes.iter().map(|v| new(v)).collect();
    let levels: Vec<String> = pipes.iter().map(|v| all[v[0]].level.clone()).collect();
    let mut lain: BTreeMap<String, Vec<Lies>> = BTreeMap::new();
    for (k, pipe) in pipes.into_iter().enumerate() {
        let lain = lain.entry(levels[k].clone()).or_default();
        let foots = (feet.iter())
            .filter(|(o, _)| *o != k && levels[*o] == levels[k] && (fresh[k] || !fresh[*o]))
            .map(|(_, l)| l.clone());
        let there: &[Lies] = &lain.iter().cloned().chain(foots).collect::<Vec<_>>();
        let mut ways: Vec<Way> = Vec::new();
        let mut up: Vec<(usize, Line)> = Vec::new();
        for i in pipe.iter().copied() {
            let r = all[i].diameter / 2.0;
            for l in std::mem::take(&mut all[i].lines) {
                let Some(x) = runs(&l) else {
                    up.push((i, l));
                    continue;
                };
                let (a, b) = (at(l[0].0, x).0, at(l[1].0, x).0);
                let mut way = Way {
                    part: i,
                    line: l,
                    x,
                    r,
                    deep: vec![(a.min(b), a.max(b), l[0].1)],
                };
                way.under(there);
                ways.push(way);
            }
        }
        // a pipe that is low at a corner comes up behind it, clear of the others
        let lowest = |ways: &[Way], q: Point2| {
            let ends = ways.iter().filter_map(|w| Some(w.end(q)?.1));
            ends.reduce(Mm::min)
        };
        for _ in 0..ROUNDS {
            let mut moved = false;
            for k in 0..ways.len() {
                for q in ways[k].line.map(|e| e.0) {
                    let (Some(low), Some((high, z))) = (lowest(&ways, q), ways[k].end(q)) else {
                        continue;
                    };
                    if z > low + 0.5 {
                        let before = ways[k].deep.clone();
                        ways[k].stay(high, low, there);
                        moved |= before != ways[k].deep;
                    }
                }
            }
            if !moved {
                break;
            }
        }
        // one that goes up, or down, begins where the others end
        for (i, mut l) in up {
            if let Some(z) = lowest(&ways, l[0].0).filter(|_| l[0].0 == l[1].0) {
                l[0].1 = if l[1].1 > l[0].1 {
                    z.min(l[0].1)
                } else {
                    l[0].1
                };
            }
            all[i].lines.push(l);
        }
        for w in &ways {
            let q = w.line.map(|e| e.0);
            let own = [q[0], q[1]].map(|q| (at(q, w.x).0, lowest(&ways, q)));
            let mut ends = own.map(|e| (e.0, e.1.unwrap_or(w.line[0].1)));
            ends.sort_by(|a, b| a.0.total_cmp(&b.0));
            all[w.part].lines.extend(w.lines(ends.map(|e| e.1)));
        }
        for i in pipe {
            let r = all[i].diameter / 2.0;
            let level = all[i].lines.iter().filter(|l| runs(l).is_some());
            lain.extend(level.map(|l| Lies {
                line: *l,
                r,
                wide: 0.0,
            }));
        }
    }
}

/// Where pipes in the floor of a level cross.
#[derive(Debug, Clone, PartialEq)]
pub struct Crossed {
    pub level: String,
    /// Level pieces that lie deeper than they would alone.
    pub under: usize,
    /// How deep the lowest reaches under the floor, in mm.
    pub deep: Mm,
    /// The least there is over the core of a slab of the level.
    pub has: Option<Mm>,
    /// Pairs of pipes that touch all the same, where one comes up through another.
    pub touch: Vec<(Medium, Medium, Point2)>,
}

/// Levels on which one pipe goes under another.
pub fn crossed(p: &Project, all: &[Part]) -> Vec<Crossed> {
    let mut out = Vec::new();
    for l in &p.levels {
        let on: Vec<&Part> = (all.iter())
            .filter(|x| x.level == l.name && !matches!(x.medium, Medium::Waste | Medium::Stack))
            .collect();
        let (mut deep, mut under) = (0.0f64, 0);
        for x in &on {
            let low = |l: &&Line| runs(l).is_some() && COVER + x.diameter / 2.0 + l[0].1 < -0.5;
            for l in x.lines.iter().filter(low) {
                deep = deep.max(x.diameter / 2.0 - l[0].1);
                under += 1;
            }
        }
        let touch = touching(&on);
        if under + touch.len() == 0 {
            continue;
        }
        let tops = p.numbered_on(&l.name).filter_map(|(_, e)| match &e.data {
            ElementData::Slab(s) => {
                let t = p.types.slab.get(&s.slab_type)?;
                let core = bimowl_core::model::core(&t.layers)?;
                let over = t.layers[..core].iter();
                Some(over.map(|x| x.thickness * f64::from(x.count)).sum::<Mm>())
            }
            _ => None,
        });
        out.push(Crossed {
            level: l.name.clone(),
            under,
            deep,
            has: tops.reduce(Mm::min),
            touch,
        });
    }
    out
}

/// Pairs of parts that touch and are not one pipe.
fn touching(all: &[&Part]) -> Vec<(Medium, Medium, Point2)> {
    let span = |l: &Line, i: usize| {
        let v = l.map(|(q, z)| [q.x, q.y, z][i]);
        (v[0].min(v[1]), v[0].max(v[1]))
    };
    let mut out: Vec<(Medium, Medium, Point2)> = Vec::new();
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            if (&a.source, a.medium, a.back) == (&b.source, b.medium, b.back) {
                continue;
            }
            let need = (a.diameter + b.diameter) / 2.0 - 1.0;
            let near = |s: &Line, t: &Line| {
                let off = |i: usize| {
                    let ((a, b), (c, d)) = (span(s, i), span(t, i));
                    (c - b).max(a - d).max(0.0)
                };
                (0..3).map(|i| off(i) * off(i)).sum::<f64>() < need * need
            };
            let up = |l: &Line| l[0].0 == l[1].0;
            for (s, t) in (a.lines.iter()).flat_map(|s| b.lines.iter().map(move |t| (s, t))) {
                let at = if up(t) { t[0].0 } else { s[0].0 };
                let here = |o: &(Medium, Medium, Point2)| {
                    (o.0, o.1) == (a.medium, b.medium)
                        && (o.2.x - at.x).abs() + (o.2.y - at.y).abs() < 300.0
                };
                if near(s, t) && !out.iter().any(here) {
                    out.push((a.medium, b.medium, at));
                }
            }
        }
    }
    out
}
