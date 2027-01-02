// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Rows of bays laid out on a level (`cars --lay`): lanes with bays on both sides, moved over the floor by
//! small steps along both directions of the grid, with and without a lane across their ends, then rows
//! along the edges where they add bays. A car is driven into each bay; those none gets into are left out.

use crate::{DOOR as LET_OUT, Ready, bays, ground, ready, standing};
use bimowl_core::model::{Anchor, ElementData, Kind, Look, Mm, Parking, Point2, Project, WallPath};
use bimowl_geom::{Geometry, Profile, parking};

const STEP: Mm = 250.0;
/// A lane is so wide unless the grid or the floor wants another: as `parking` has it.
const LANE: Mm = 6000.0;
/// The narrowest lane `check` takes without a rule.
const LEAST: Mm = 5000.0;
/// Free before a door.
const DOOR: Mm = 1500.0;
/// So many ways are driven, and so many of them get rows along the edges.
const DRIVEN: usize = 32;
const BEST: usize = 6;

/// A row: the line of its back, where it starts and ends along it.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// Whether it runs along x.
    pub x: bool,
    pub at: Mm,
    pub from: Mm,
    pub to: Mm,
    pub aisle: Look,
    pub lane: Mm,
    pub bay: (Mm, Mm),
    /// Of them the first and the last place it takes up, and how many bays.
    pub bays: usize,
}

impl Line {
    fn ends(&self) -> [Point2; 2] {
        [self.from, self.to].map(|u| match self.x {
            true => Point2::new(u, self.at),
            false => Point2::new(self.at, u),
        })
    }
}

/// A way to lay them out.
#[derive(Debug, Clone)]
pub struct Plan {
    pub rows: Vec<Line>,
    pub bays: usize,
    /// Of them such as one gets to only by going back and forth on the way.
    pub hard: usize,
}

/// What a level is laid out with.
struct Site<'a> {
    p: &'a mut Project,
    g: &'a mut Geometry,
    level: &'a str,
    /// Of its elements before any row.
    first: usize,
    origin: (Anchor, Point2),
    lo: Point2,
    hi: Point2,
    bay: (Mm, Mm),
    least: Mm,
    doors: Vec<Point2>,
    ready: Ready,
}

fn points(s: &bimowl_geom::Prism) -> Vec<Point2> {
    match &s.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, .. } => vec![*center],
    }
}

fn middle(q: &[Point2]) -> Point2 {
    let n = q.len().max(1) as f64;
    q.iter().fold(Point2::default(), |m, q| {
        Point2::new(m.x + q.x / n, m.y + q.y / n)
    })
}

impl Site<'_> {
    fn put(&mut self, l: &Line) -> usize {
        let (a, o) = &self.origin;
        let to = |q: Point2| a.clone().offset(q.x - o.x, q.y - o.y);
        let [start, end] = l.ends().map(to);
        let row = Parking {
            path: WallPath::Between { start, end },
            aisle: l.aisle,
            aisle_width: l.lane,
            bay: l.bay,
        };
        let name = format!("lay-{}", self.p.elements.len());
        parking::add(self.p, self.g, self.level, &name, row);
        self.p.elements.len() - 1
    }

    fn clear(&mut self) {
        self.p.elements.truncate(self.first);
        self.g.items.truncate(self.first);
    }

    /// Rows that hold bays, each with its lane as wide as it is free; those with too narrow a lane go.
    fn fit(&mut self, rows: &[Line]) -> Vec<Line> {
        let mut left = rows.to_vec();
        loop {
            let at: Vec<usize> = left.iter().map(|l| self.put(l)).collect();
            let mut out = vec![];
            for (l, i) in left.iter().zip(&at) {
                let bays = self.g.items[*i].solids.len();
                let ElementData::Parking(x) = &self.p.elements[*i].data else {
                    continue;
                };
                let free =
                    parking::aisle(self.p, self.g, *i, x).map(|a| (a.free / 50.0).floor() * 50.0);
                let lane = free.unwrap_or(l.lane).min(l.lane);
                if bays > 0 && lane >= self.least {
                    out.push(Line {
                        bays,
                        lane,
                        ..l.clone()
                    });
                }
            }
            self.clear();
            // one row less may leave room for bays of another
            if out.len() == left.len() {
                return out;
            }
            left = out;
        }
    }

    /// The same with a car in each bay: what none gets into is left out.
    fn driven(&mut self, rows: &[Line], backing: bool) -> Plan {
        let at: Vec<usize> = rows.iter().map(|l| self.put(l)).collect();
        let gets = self.ready.bays(self.p, self.g, &at, backing);
        let mut plan = Plan {
            rows: vec![],
            bays: 0,
            hard: 0,
        };
        let z = self.p.level(self.level).map_or(0.0, |l| l.elevation);
        let things = standing(self.g, self.level, z);
        for ((l, i), gets) in rows.iter().zip(at).zip(gets) {
            let all = bays(self.p, self.g, i);
            let solids: Vec<Vec<Point2>> = self.g.items[i].solids.iter().map(points).collect();
            let mut run: Vec<usize> = vec![];
            let mut runs: Vec<Vec<usize>> = vec![];
            for (k, hard) in gets.iter().enumerate() {
                let door = self.doors.iter();
                let door = door.map(|d| ground::from(*d, &solids[k])).any(|d| d < DOOR);
                let (false, Some(hard), false) = (door, hard, all[k].beside(&things) < LET_OUT)
                else {
                    runs.push(std::mem::take(&mut run));
                    continue;
                };
                plan.hard += usize::from(*hard);
                run.push(k);
            }
            runs.push(run);
            for run in runs {
                let (Some(a), Some(b)) = (run.first(), run.last()) else {
                    continue;
                };
                plan.bays += run.len();
                let mut l = Line {
                    bays: run.len(),
                    ..l.clone()
                };
                if run.len() < gets.len() {
                    let along = |k: usize| {
                        let m = middle(&solids[k]);
                        if l.x { m.x } else { m.y }
                    };
                    let half = all[*a].width / 2.0;
                    (l.from, l.to) = (along(*a) - half, along(*b) + half);
                }
                plan.rows.push(l);
            }
        }
        self.clear();
        plan
    }

    /// Lanes along x or y, the first at `s` across them, with bays on both sides.
    fn lanes(&self, x: bool, s: Mm, lane: Mm, gaps: (Mm, Mm)) -> Vec<Line> {
        let of = |q: Point2| if x { (q.x, q.y) } else { (q.y, q.x) };
        let ((a, lo), (b, hi)) = (of(self.lo), of(self.hi));
        let (up, down) = match x {
            true => (Look::North, Look::South),
            false => (Look::East, Look::West),
        };
        let deep = self.bay.1;
        let mut out = vec![];
        let mut at = s;
        while at < hi {
            for (back, aisle, near) in [
                (at, up, at),
                (at + 2.0 * deep + lane, down, at + deep + lane),
            ] {
                if near >= lo - 1.0 && near + deep <= hi + 1.0 {
                    out.push(Line {
                        x,
                        at: back,
                        from: a + gaps.0,
                        to: b - gaps.1,
                        aisle,
                        lane,
                        bay: self.bay,
                        bays: 0,
                    });
                }
            }
            at += 2.0 * deep + lane;
        }
        out
    }

    fn edges(&self) -> Vec<Line> {
        let line = |x, at, from, to, aisle| Line {
            x,
            at,
            from,
            to,
            aisle,
            lane: LANE,
            bay: self.bay,
            bays: 0,
        };
        let (a, b) = (self.lo, self.hi);
        vec![
            line(true, a.y, a.x, b.x, Look::North),
            line(true, b.y, a.x, b.x, Look::South),
            line(false, a.x, a.y, b.y, Look::East),
            line(false, b.x, a.y, b.y, Look::West),
        ]
    }
}

fn worth(p: &Plan) -> (usize, usize) {
    // a bay one comes to with trouble is half a bay; fewer lines are easier to read
    (2 * p.bays - p.hard, 1000 - p.rows.len().min(999))
}

/// The best ways to lay out rows on a level, the one with most bays first. Rows it has already stay.
pub fn lay(p: &Project, g: &Geometry, level: &str) -> Vec<Plan> {
    let (mut p, mut g) = (p.clone(), g.clone());
    let here = |k: Kind| {
        let on = g.items.iter().filter(move |i| i.kind == k);
        on.filter(|i| i.id.level() == level)
    };
    let floor: Vec<Point2> = here(Kind::Slab)
        .flat_map(|i| &i.solids)
        .flat_map(points)
        .collect();
    let doors: Vec<Point2> = here(Kind::Door)
        .filter_map(|i| i.solids.first())
        .map(|s| middle(&points(s)))
        .collect();
    let start = p.grid.intersections().next();
    let Some((r, o)) = start.and_then(|r| Some((r.clone(), p.grid.point(&r)?))) else {
        return vec![];
    };
    let Some(first) = floor.first() else {
        return vec![];
    };
    let (lo, hi) = floor.iter().fold((*first, *first), |(a, b), q| {
        (
            Point2::new(a.x.min(q.x), a.y.min(q.y)),
            Point2::new(b.x.max(q.x), b.y.max(q.y)),
        )
    });
    let rule = |m: &str| {
        let mut all = p
            .rules
            .iter()
            .filter(|r| r.kind == Kind::Parking && r.types.is_empty());
        all.find(|r| r.measure == m).and_then(|r| r.min)
    };
    let least = rule("aisle").unwrap_or(LEAST);
    let bay = (
        rule("width").unwrap_or(0.0).max(2500.0),
        rule("depth").unwrap_or(0.0).max(5000.0),
    );
    let spans = |axes: &[bimowl_core::model::Axis]| -> Vec<Mm> {
        // a lane so wide that the rows meet the columns alike in each second span
        let all = axes
            .windows(2)
            .map(|w| 2.0 * (w[1].position - w[0].position) - 2.0 * bay.1);
        let mut all: Vec<Mm> = all.filter(|w| *w > LANE && *w <= LANE + 2000.0).collect();
        all.sort_by(Mm::total_cmp);
        all.dedup();
        all
    };
    let across = [spans(&p.grid.y), spans(&p.grid.x)];
    let Some(l) = p.levels.iter().position(|l| l.name == level) else {
        return vec![];
    };
    let ready = ready(&p, &g, l);
    let count = p.elements.len();
    let mut site = Site {
        p: &mut p,
        g: &mut g,
        level,
        first: count,
        origin: (Anchor::at(r), o),
        lo,
        hi,
        bay,
        least,
        doors,
        ready,
    };
    let mut ways: Vec<(usize, Vec<Line>)> = vec![];
    for x in [true, false] {
        let from = if x { site.lo.y } else { site.lo.x };
        let mut lanes = vec![LANE.max(least), least, f64::midpoint(LANE, least)];
        lanes.extend(&across[usize::from(!x)]);
        for lane in lanes {
            let pitch = 2.0 * bay.1 + lane;
            let mut s = from - pitch;
            while s < from {
                s += STEP;
                let rows = site.lanes(x, s, lane, (0.0, 0.0));
                let rows = site.fit(&rows);
                ways.push((rows.iter().map(|r| r.bays).sum(), rows));
            }
        }
    }
    ways.sort_by_key(|w| std::cmp::Reverse(w.0));
    ways.truncate(DRIVEN);
    // who only drives forwards on the way is asked first: that is quick, and the better floor
    let mut plans: Vec<(Plan, Vec<Line>)> = vec![];
    let (round, mut most) = (LANE.max(least), 0);
    for (_, rows) in &ways {
        for gaps in [(0.0, 0.0), (round, 0.0), (0.0, round), (round, round)] {
            let short = rows.iter().map(|l| Line {
                from: l.from + gaps.0,
                to: l.to - gaps.1,
                ..l.clone()
            });
            let rows = site.fit(&short.collect::<Vec<_>>());
            // no more than a plan that is driven already
            if rows.iter().map(|r| r.bays).sum::<usize>() > most {
                let plan = site.driven(&rows, false);
                most = most.max(plan.bays);
                plans.push((plan, rows));
            }
        }
    }
    plans.sort_by_key(|p| std::cmp::Reverse(worth(&p.0)));
    plans.truncate(BEST);
    let plans = plans.into_iter().map(|(p, rows)| {
        let new = site.driven(&rows, true);
        if worth(&new) > worth(&p) { new } else { p }
    });
    let mut plans: Vec<Plan> = plans.collect();
    for plan in &mut plans {
        for l in site.edges() {
            let more = [plan.rows.clone(), vec![l]].concat();
            let rows = site.fit(&more);
            if rows.iter().map(|r| r.bays).sum::<usize>() > plan.bays {
                let new = site.driven(&rows, true);
                if worth(&new) > worth(plan) {
                    *plan = new;
                }
            }
        }
    }
    plans.retain(|p| p.bays > 0);
    plans.sort_by_key(|p| std::cmp::Reverse(worth(p)));
    plans
}
