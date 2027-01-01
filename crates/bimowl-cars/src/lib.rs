// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Whether a car gets to each parking bay: from the street over the plot, through gates, down the ramps,
//! along the aisles and into the bay, with a car in every other bay.
//!
//! A car 4.8 m long and 1.8 m wide that turns within the radius of `rule parking turn` is driven by
//! its rear axle (see `drive`); the ground outside is taken as level and free but for pools and
//! trees. What a driver would call comfortable, two cars that meet and the way out are not looked at.

mod drive;
mod ground;

use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Look, Mm, Point2, Project};
use bimowl_geom::poly::without;
use bimowl_geom::{Geometry, Profile};
use drive::{Car, Pose, Reached};
pub use drive::{LONG, SHUNTS, WIDE};
use ground::Ground;

/// Radius the outer front corner of a car needs when it turns as tight as it can: bimowl's own.
pub const TURN: Mm = 5800.0;
/// Of a bay, and under which a car does not pass.
const TALL: Mm = 2000.0;
/// So much higher a floor is no longer driven onto from the ground outside.
const KERB: Mm = 300.0;
/// An opening narrower than this is no gate.
const GATE: Mm = 2300.0;
/// So far round the building the ground is looked at.
const ROUND: Mm = 12000.0;
/// Free on both sides of a car on a ramp.
const SIDE: Mm = 200.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Way {
    /// So many changes between forwards and backwards on the way into the bay.
    In(u8),
    /// Only if it goes back and forth on the way there.
    Hard,
    /// A car passes in front of it, but has no room to turn in.
    Tight,
    /// No car comes in front of it. The narrowest place of the widest way there and where it is, if any.
    Cut(Option<(Mm, Point2)>),
}

impl Way {
    pub fn lost(&self) -> bool {
        matches!(self, Way::Tight | Way::Cut(_))
    }
}

/// A row and its bays, in their order.
pub struct Row {
    pub row: usize,
    pub bays: Vec<Way>,
}

/// A ramp, and why no car takes it, if so.
pub struct Ramp {
    pub ramp: usize,
    pub not: Option<String>,
}

#[derive(Default)]
pub struct Cars {
    pub turn: Mm,
    pub rows: Vec<Row>,
    pub ramps: Vec<Ramp>,
    /// Levels with bays no car gets to.
    pub shut: Vec<usize>,
}

struct Floor {
    ground: Ground,
    car: Car,
    /// Where cars come in.
    from: Vec<Pose>,
    /// So many of them from the street.
    street: usize,
    reached: Option<Reached>,
}

fn dist(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).hypotenuse(a.y - b.y)
}

/// Whether and how a car gets to each bay of the model.
pub fn cars(p: &Project, g: &Geometry) -> Cars {
    let rule = p
        .rules
        .iter()
        .find(|r| r.kind == Kind::Parking && r.measure == "turn");
    let turn = rule.and_then(|r| r.min.or(r.max)).unwrap_or(TURN);
    let mut out = Cars {
        turn,
        ..Cars::default()
    };
    let level = |name: &str| p.levels.iter().position(|l| l.name == name);
    let rows: Vec<(usize, usize)> = (p.elements.iter().enumerate())
        .filter(|(i, e)| {
            matches!(e.data, ElementData::Parking(_)) && !g.items[*i].solids.is_empty()
        })
        .filter_map(|(i, e)| Some((i, level(&e.level)?)))
        .collect();
    if rows.is_empty() {
        return out;
    }
    let ramps: Vec<(usize, usize, usize)> = (p.elements.iter().enumerate())
        .filter_map(|(i, e)| match &e.data {
            ElementData::Ramp(r) => Some((i, level(&e.level)?, level(&r.to_level)?)),
            _ => None,
        })
        .collect();
    let outside = outside(p, g);
    let mut floors: Vec<Option<Floor>> = (0..p.levels.len())
        .map(|l| {
            let used = rows.iter().any(|r| r.1 == l) || ramps.iter().any(|r| r.1 == l || r.2 == l);
            used.then(|| floor(p, g, l, turn, outside.contains(&l)))
        })
        .collect();
    let mut open: Vec<(usize, usize, usize)> = Vec::new();
    for (i, a, b) in ramps {
        let bend = floors[a].as_ref().map_or(0.0, |f| f.car.bend());
        let not = narrow(p, i, bend);
        if not.is_none() {
            open.push((i, a, b));
        }
        out.ramps.push(Ramp { ramp: i, not });
    }
    // who turns on the way only forwards gets less far than who backs up too: that is asked of the rest
    for (row, _) in &rows {
        let bays = vec![Way::Cut(None); g.items[*row].solids.len()];
        out.rows.push(Row { row: *row, bays });
    }
    for hard in [false, true] {
        for f in floors.iter_mut().flatten() {
            f.from.truncate(f.street);
            f.reached = None;
        }
        drive(g, &open, &mut floors, hard);
        out.shut.clear();
        for (r, (_, l)) in out.rows.iter_mut().zip(&rows) {
            let Some(f) = &floors[*l] else { continue };
            let Some(reached) = &f.reached else {
                if !out.shut.contains(l) {
                    out.shut.push(*l);
                }
                continue;
            };
            for (w, b) in r.bays.iter_mut().zip(bays(p, g, r.row)) {
                if !matches!(w, Way::In(_)) {
                    *w = match into(f, reached, &b) {
                        Way::In(_) if hard => Way::Hard,
                        new => new,
                    };
                }
            }
        }
        let lost = |w: &Way| !matches!(w, Way::In(_));
        if !out.rows.iter().any(|r| r.bays.iter().any(lost)) {
            break;
        }
    }
    out
}

/// From the street inwards, a ramp at a time.
fn drive(g: &Geometry, open: &[(usize, usize, usize)], floors: &mut [Option<Floor>], hard: bool) {
    let mut next: Vec<usize> = (0..floors.len()).collect();
    while let Some(l) = next.pop() {
        let Some(f) = floors[l].as_mut().filter(|f| !f.from.is_empty()) else {
            continue;
        };
        f.reached = Some(f.car.flood(&f.ground, &f.from, hard));
        for (i, a, b) in open {
            let Some(s) = &g.items[*i].slope else {
                continue;
            };
            let n = s.line.length();
            let ends = [(0.0, *a, -1.0, n, *b, 1.0), (n, *b, 1.0, 0.0, *a, -1.0)];
            for (u, here, k, v, there, m) in ends {
                let (Some(f), true) = (&floors[here], here == l) else {
                    continue;
                };
                // directions away from the ramp at both ends
                let away = |u: Mm, k: f64| {
                    let (at, d) = s.line.at(u, 0.0);
                    (at, Point2::new(d.x * k, d.y * k))
                };
                let (at, out) = away(u, k);
                let in_it = f.car.gate(at, out, true);
                let comes = f.reached.as_ref().is_some_and(|r| r.near(&f.ground, in_it));
                let (at, out) = away(v, m);
                if let (true, Some(t)) = (comes, &mut floors[there]) {
                    let pose = t.car.gate(at, out, false);
                    if !t.from.contains(&pose) {
                        t.from.push(pose);
                        next.push(there);
                    }
                }
            }
        }
    }
}

/// Levels one drives onto from the ground.
fn outside(p: &Project, g: &Geometry) -> Vec<usize> {
    let near = |l: &usize| bimowl_geom::site::meets(p, g, &p.levels[*l].name, KERB);
    let all: Vec<usize> = (0..p.levels.len()).filter(near).collect();
    if !all.is_empty() {
        return all;
    }
    // a house on a plinth still has its bays beside it
    let low = p.earth_ends().0;
    (0..p.levels.len())
        .find(|l| p.levels[*l].elevation > low)
        .into_iter()
        .collect()
}

/// Why a car does not take a ramp, by its width and its bend.
fn narrow(p: &Project, i: usize, bend: Mm) -> Option<String> {
    let ElementData::Ramp(r) = &p.elements[i].data else {
        return None;
    };
    let need = WIDE + 2.0 * SIDE;
    if r.width < need {
        return Some(format!("{:.0} mm wide, a car needs {need:.0}", r.width));
    }
    let (a, b) = (p.grid.resolve(&r.start)?, p.grid.resolve(&r.end)?);
    let radius = bimowl_core::model::Track::bow(a, b, r.rise).arc?.radius();
    (radius < bend).then(|| format!("bent by {radius:.0} mm, the car follows {bend:.0}"))
}

/// The floor of a level with what stands on it, and where cars come in from outside.
fn floor(p: &Project, g: &Geometry, l: usize, turn: Mm, outside: bool) -> Floor {
    let level = &p.levels[l];
    let here = || g.items.iter().filter(|it| it.id.level() == level.name);
    let mut floors: Vec<Vec<Point2>> = here()
        .filter(|it| it.kind == Kind::Slab)
        .flat_map(|it| &it.solids)
        .map(|s| ring(&s.profile))
        .collect();
    let bays = here().filter(|it| it.kind == Kind::Parking);
    let bays: Vec<Vec<Point2>> = bays
        .flat_map(|it| &it.solids)
        .map(|s| ring(&s.profile))
        .collect();
    let mut from = Vec::new();
    // the looks of a car begin with the line of a row or of a ramp: most of what stands there follows it
    let car = Car::new(turn, along(p, &level.name));
    if outside {
        let all = || floors.iter().chain(&bays).flatten();
        let mut lo = all().fold(Point2::new(Mm::MAX, Mm::MAX), |a, q| {
            Point2::new(a.x.min(q.x), a.y.min(q.y))
        });
        let mut hi = all().fold(Point2::new(Mm::MIN, Mm::MIN), |a, q| {
            Point2::new(a.x.max(q.x), a.y.max(q.y))
        });
        lo = Point2::new(lo.x - ROUND, lo.y - ROUND);
        hi = Point2::new(hi.x + ROUND, hi.y + ROUND);
        if let Some((a, b)) = p.plot() {
            lo = Point2::new(lo.x.max(a.x), lo.y.max(a.y));
            hi = Point2::new(hi.x.min(b.x), hi.y.min(b.y));
        }
        let sides: Vec<Look> = match p.site.streets.is_empty() {
            true => Look::ALL.to_vec(),
            false => p.site.streets.iter().map(|s| s.side).collect(),
        };
        for side in sides {
            // the street itself is there to turn in from it
            match side {
                Look::North => hi.y += ROUND,
                Look::South => lo.y -= ROUND,
                Look::East => hi.x += ROUND,
                Look::West => lo.x -= ROUND,
            }
            let d = side.dir();
            let m = Point2::new(f64::midpoint(lo.x, hi.x), f64::midpoint(lo.y, hi.y));
            let edge = Point2::new(
                if d.x > 0.5 {
                    hi.x
                } else if d.x < -0.5 {
                    lo.x
                } else {
                    m.x
                },
                if d.y > 0.5 {
                    hi.y
                } else if d.y < -0.5 {
                    lo.y
                } else {
                    m.y
                },
            );
            let look = car.look(Point2::new(-d.x, -d.y));
            let half = if d.x.abs() > 0.5 {
                hi.y - lo.y
            } else {
                hi.x - lo.x
            } / 2.0;
            let n = (half / 1000.0) as i32;
            from.extend((-n..=n).map(|k| {
                let by = f64::from(k) * 1000.0;
                let at = Point2::new(
                    edge.x - d.x * 2500.0 + d.y.abs() * by,
                    edge.y - d.y * 2500.0 + d.x.abs() * by,
                );
                Pose { at, look }
            }));
        }
        floors.push(vec![
            lo,
            Point2::new(hi.x, lo.y),
            hi,
            Point2::new(lo.x, hi.y),
        ]);
    }
    let mut ground = Ground::new(&floors);
    for r in standing(g, &level.name, level.elevation) {
        ground.stand(&r);
    }
    if outside {
        for (a, b) in p
            .site
            .patches
            .iter()
            .filter(|x| x.rim.is_some())
            .filter_map(|x| p.patch(x))
        {
            ground.stand(&[a, Point2::new(b.x, a.y), b, Point2::new(a.x, b.y)]);
        }
        for t in bimowl_geom::site::trees(p) {
            let r = t.stem();
            ground.stand(&square(t.at, r));
        }
    }
    ground.park(parked(p, g, &level.name));
    Floor {
        ground,
        car,
        street: from.len(),
        from,
        reached: None,
    }
}

fn square(q: Point2, r: Mm) -> [Point2; 4] {
    [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| Point2::new(q.x + x, q.y + y))
}

fn ring(p: &Profile) -> Vec<Point2> {
    match p {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, radius } => square(*center, *radius).to_vec(),
    }
}

/// The direction of the first row of a level, else of the first ramp, else east.
fn along(p: &Project, level: &str) -> Point2 {
    let here = || p.elements.iter().filter(|e| e.level == level);
    let row = here().find_map(|e| match &e.data {
        ElementData::Parking(x) => p.wall_endpoints(&x.path),
        _ => None,
    });
    let ramp = || {
        here().find_map(|e| match &e.data {
            ElementData::Ramp(r) if r.rise == 0.0 => {
                p.grid.resolve(&r.start).zip(p.grid.resolve(&r.end))
            }
            _ => None,
        })
    };
    match row.or_else(ramp) {
        Some((a, b)) if dist(a, b) > 1.0 => {
            let d = dist(a, b);
            Point2::new((b.x - a.x) / d, (b.y - a.y) / d)
        }
        _ => Point2::new(1.0, 0.0),
    }
}

/// What is in the way of a car on a level, but for other cars.
fn standing(g: &Geometry, level: &str, z: Mm) -> Vec<Vec<Point2>> {
    let mut out = Vec::new();
    for it in g.items.iter().filter(|it| it.id.level() == level) {
        let known = matches!(
            it.kind,
            Kind::Wall | Kind::Column | Kind::Stair | Kind::Ramp | Kind::Opening | Kind::Railing
        );
        if !known {
            continue;
        }
        for s in &it.solids {
            let here = match it.kind {
                Kind::Opening => s.z0 < z && s.z1 > z - 1.0,
                _ => s.z0 < z + TALL && s.z1 > z + 10.0,
            };
            if !here {
                continue;
            }
            let mut left = vec![ring(&s.profile)];
            for v in &it.voids {
                let hole = ring(&v.profile);
                let long = (0..hole.len()).map(|i| dist(hole[i], hole[(i + 1) % hole.len()]));
                let gate = v.z0 < z + 100.0 && v.z1 > z + TALL && long.fold(0.0, Mm::max) >= GATE;
                if gate {
                    left = left.iter().flat_map(|r| without(r, &hole)).collect();
                }
            }
            out.extend(left);
        }
    }
    out
}

/// A bay: the middle of its back, the way out of it, its depth and width.
struct Bay {
    back: Point2,
    out: Point2,
    depth: Mm,
    width: Mm,
}

fn bays(p: &Project, g: &Geometry, row: usize) -> Vec<Bay> {
    let ElementData::Parking(x) = &p.elements[row].data else {
        return Vec::new();
    };
    let Some((a, b)) = p.wall_endpoints(&x.path) else {
        return Vec::new();
    };
    let (n, look) = (dist(a, b).max(1.0), x.aisle.dir());
    let v = Point2::new(-(b.y - a.y) / n, (b.x - a.x) / n);
    let k = if v.x * look.x + v.y * look.y < 0.0 {
        -1.0
    } else {
        1.0
    };
    let out = Point2::new(v.x * k, v.y * k);
    let (width, depth) = x.bay;
    let middle = |s: &bimowl_geom::Prism| {
        let r = ring(&s.profile);
        let n = r.len() as f64;
        let m = r.iter().fold(Point2::default(), |m, q| {
            Point2::new(m.x + q.x / n, m.y + q.y / n)
        });
        Bay {
            back: Point2::new(m.x - out.x * depth / 2.0, m.y - out.y * depth / 2.0),
            out,
            depth,
            width,
        }
    };
    g.items[row].solids.iter().map(middle).collect()
}

/// A car in every bay of a level, in the middle of its bay.
fn parked(p: &Project, g: &Geometry, level: &str) -> Vec<Vec<Point2>> {
    let rows = p.elements.iter().enumerate();
    let rows = rows.filter(|(_, e)| e.level == level && e.kind() == Kind::Parking);
    rows.flat_map(|(i, _)| bays(p, g, i))
        .map(|b| b.car())
        .collect()
}

impl Bay {
    fn at(&self, u: Mm, v: Mm) -> Point2 {
        let (o, d) = (self.back, self.out);
        Point2::new(o.x + d.x * u - d.y * v, o.y + d.y * u + d.x * v)
    }

    fn car(&self) -> Vec<Point2> {
        let w = WIDE.min(self.width - 200.0) / 2.0;
        let (a, b) = (100.0, (100.0 + LONG).min(self.depth));
        vec![self.at(a, -w), self.at(b, -w), self.at(b, w), self.at(a, w)]
    }
}

/// How a car gets into one bay when the floor is reached.
fn into(f: &Floor, reached: &Reached, b: &Bay) -> Way {
    let free = f.ground.but(&b.car());
    let rest = f.car.rests(b.back, b.out);
    if let Some(n) = f.car.enters(&free, reached, &rest, 8000.0) {
        return Way::In(n);
    }
    // in front of it: does anybody come by?
    let front = b.at(b.depth + 1200.0, 0.0);
    if f.ground.cell(front).is_some_and(|c| reached.comes(c)) {
        return Way::Tight;
    }
    Way::Cut(
        f.ground
            .widest(&f.from.iter().map(|p| p.at).collect::<Vec<_>>(), front),
    )
}

/// The crossing of axes nearest to a place, in the words of the model.
pub fn place(p: &Project, q: Point2) -> Option<String> {
    let mut best: Option<(Mm, String)> = None;
    for r in p.grid.intersections() {
        let Some(at) = p.grid.point(&r) else { continue };
        let d = dist(at, q);
        if best.as_ref().is_none_or(|b| d < b.0 - 1.0) {
            best = Some((d, r.to_string()));
        }
    }
    best.map(|b| b.1)
}

/// W0625: bays no car gets to, one line for each row.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let c = cars(p, g);
    let mut out = Vec::new();
    let mut told = Vec::new();
    for r in &c.rows {
        let e = &p.elements[r.row];
        let Some((file, line, col)) = origins.get(r.row) else {
            continue;
        };
        let lost = r.bays.iter().filter(|w| w.lost()).count();
        if lost == 0 {
            continue;
        }
        let level = p.levels.iter().position(|l| l.name == e.level);
        let (msg, hint) = if level.is_some_and(|l| c.shut.contains(&l)) {
            if told.contains(&e.level) {
                continue;
            }
            told.push(e.level.clone());
            let all = c.rows.iter().filter(|x| p.elements[x.row].level == e.level);
            let n: usize = all.map(|x| x.bays.len()).sum();
            (
                format!("no car gets to {}: {n} bays", e.level),
                why(p, &c, &e.level),
            )
        } else {
            let which: Vec<String> = (r.bays.iter().enumerate())
                .filter(|(_, w)| w.lost())
                .map(|x| (x.0 + 1).to_string())
                .collect();
            let which = match which.len() {
                n if n == r.bays.len() => "all".to_string(),
                n if n > 6 => format!("{} …", which[..6].join(", ")),
                _ => which.join(", "),
            };
            let msg = format!(
                "no car gets into {lost} of {} bays of {}: {which}",
                r.bays.len(),
                e.id()
            );
            (msg, tight(p, &c, r))
        };
        out.push(Diagnostic::warning(file, *line, *col, "W0625", msg).with_hint(&hint));
    }
    out
}

/// What keeps cars off a level.
fn why(p: &Project, c: &Cars, level: &str) -> String {
    let here = |r: &&Ramp| {
        let e = &p.elements[r.ramp];
        e.level == level || matches!(&e.data, ElementData::Ramp(x) if x.to_level == level)
    };
    let ramps: Vec<&Ramp> = c.ramps.iter().filter(here).collect();
    if let Some(r) = ramps.iter().find(|r| r.not.is_some()) {
        let not = r.not.clone().unwrap_or_default();
        return format!("ramp {} is {not}", p.elements[r.ramp].id());
    }
    match ramps.first() {
        None => "give it a `ramp`, or a gate 2300 wide if it lies at the ground".into(),
        Some(r) => format!(
            "no car comes from the street onto {}: keep {:.0} mm free before both ends of it, and a gate 2300 wide in the walls round it",
            p.elements[r.ramp].id(),
            LONG + 1000.0
        ),
    }
}

fn tight(p: &Project, c: &Cars, r: &Row) -> String {
    let cut = r.bays.iter().find_map(|w| match w {
        Way::Cut(x) => Some(*x),
        _ => None,
    });
    match cut {
        Some(Some((w, q))) if w < WIDE + 2.0 * SIDE => {
            let near = place(p, q).map_or(String::new(), |x| format!(" near {x}"));
            format!(
                "the widest way there is {w:.0} mm{near}, a car needs {:.0}",
                WIDE + 2.0 * SIDE
            )
        }
        Some(None) => "walls close it off: leave a gap or an `opening` 2300 wide".into(),
        _ => format!(
            "a car passes, but has no room to turn in (it turns within {:.0} mm: `rule parking turn min …`): a wider aisle, or no bay there",
            c.turn
        ),
    }
}

#[cfg(test)]
mod tests;
