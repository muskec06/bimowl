// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Load path: what every column, bearing wall, beam and slab rests on, read from the geometry.
//! It says what touches what, not whether it is strong enough; no engineering (D-009).
//!
//! - W0504 column stands on no column, bearing wall or beam that is held
//! - W0515 beam end rests on nothing
//! - W0516 slab side is free for more than a bay
//! - W0517 bearing wall stands on nothing
//! - W0637 wall of masonry goes over a gap in the walls and beams below
//!
//! Bearing walls are concrete ones, and masonry in storeys without columns; elsewhere masonry is
//! infill. Curtain walls and other materials never bear.
//!
//! `presize` holds the rules of thumb (W0518, W0519), `loads` the take-down behind them.

use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::kin;
use bimowl_core::model::{Element, ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Item, Pitched, Prism, Profile};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

/// Distances under this (mm) count as touching.
const TOUCH: Mm = 1.0;
/// A beam end or a column foot may lie this far beside what carries it.
const BESIDE: Mm = 50.0;
/// Room for the slab and beam between the head of a column and the foot of the next.
const SEAT: Mm = 1000.0;
/// From the end of a wall to that of a beam that lies on it: half the thickness of another wall that meets it.
const LEDGE: Mm = 300.0;
/// A slab may reach this far beyond what carries it.
const OVERHANG: Mm = 1500.0;
/// Distance of the points looked at along a slab side.
const STEP: Mm = 250.0;
/// Longest free slab side without a grid to compare with.
const NO_GRID: Mm = 8000.0;

/// What something rests on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum On {
    Ground,
    /// Index in `Project::elements`.
    Element(usize),
}

/// A stretch of a slab's outline with nothing under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Free {
    pub from: Point2,
    pub to: Point2,
    pub length: Mm,
}

/// A wall goes over a gap as wide as this by the strength of the floor under it.
const LEAP: Mm = 2000.0;
/// Masonry thinner than this is a partition: a floor carries it.
const PARTITION: Mm = 150.0;

/// What a slab rests on, and where its outline is free for more than a bay.
#[derive(Debug, Clone, PartialEq)]
pub struct SlabPath {
    pub slab: usize,
    pub on: Vec<On>,
    pub free: Vec<Free>,
}

/// The ground floor lies this near to the ground, a basement's floor deeper (mm).
const PLINTH: Mm = 1000.0;

/// What every carrying element rests on; indices point into `Project::elements`. An empty list
/// means nothing is there.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Path {
    pub columns: Vec<(usize, Vec<On>)>,
    pub walls: Vec<(usize, Vec<On>)>,
    /// Bearing walls of masonry with the widest stretch that has nothing under it.
    pub leaps: Vec<(usize, Free)>,
    /// Start and end of each beam.
    pub beams: Vec<(usize, [Vec<On>; 2])>,
    /// Balconies hang on their floor and are left out.
    pub slabs: Vec<SlabPath>,
}

struct Body<'a> {
    i: usize,
    kind: Kind,
    plan: Vec<&'a Profile>,
    low: Point2,
    high: Point2,
    z0: Mm,
    z1: Mm,
    /// The plan is one rectangle along the axes: its box says all.
    boxy: bool,
    /// A leaning column: `plan` and the box are those of its head, this is its foot.
    foot: Option<&'a Profile>,
}

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

fn len(a: Point2) -> Mm {
    a.x.hypotenuse(a.y)
}

fn at(a: Point2, b: Point2, t: f64) -> Point2 {
    Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
}

/// Distance from `q` to the segment `a`–`b`.
fn to_segment(q: Point2, a: Point2, b: Point2) -> Mm {
    let (d, e) = (sub(b, a), sub(q, a));
    let l2 = d.x * d.x + d.y * d.y;
    let t = if l2 > 0.0 {
        ((e.x * d.x + e.y * d.y) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    len(sub(q, at(a, b, t)))
}

/// Distance from `q` to an area; 0 inside it.
fn away(q: Point2, plan: &Profile) -> Mm {
    match plan {
        Profile::Circle { center, radius } => (len(sub(q, *center)) - radius).max(0.0),
        Profile::Polygon { outer, .. } if inside(q, outer) => 0.0,
        Profile::Polygon { outer, .. } => (0..outer.len())
            .map(|i| to_segment(q, outer[i], outer[(i + 1) % outer.len()]))
            .fold(f64::MAX, f64::min),
    }
}

impl<'a> Body<'a> {
    /// The body as what is under it meets it.
    fn footed(&self) -> Body<'a> {
        let (i, kind, z0, z1) = (self.i, self.kind, self.z0, self.z1);
        let plan = self.foot.map_or_else(|| self.plan.clone(), |f| vec![f]);
        around(i, kind, plan, (z0, z1))
    }

    /// Middle of the box.
    fn mid(&self) -> Point2 {
        at(self.low, self.high, 0.5)
    }

    /// `q` lies across from the body, not off one of its corners.
    fn beside(&self, q: Point2) -> bool {
        !self.boxy
            || q.x >= self.low.x && q.x <= self.high.x
            || q.y >= self.low.y && q.y <= self.high.y
    }

    /// The boxes of the two plans touch or overlap.
    fn meets(&self, o: &Body) -> bool {
        self.low.x < o.high.x + BESIDE
            && self.high.x > o.low.x - BESIDE
            && self.low.y < o.high.y + BESIDE
            && self.high.y > o.low.y - BESIDE
    }

    fn near(&self, q: Point2, reach: Mm) -> bool {
        q.x > self.low.x - reach
            && q.x < self.high.x + reach
            && q.y > self.low.y - reach
            && q.y < self.high.y + reach
            && self.plan.iter().any(|s| away(q, s) <= reach)
    }
}

/// What stands at `q` on the level below `level` and does not carry what ends there, with what to do about it.
fn beside_it(p: &Project, path: &Path, level: &str, q: Point2) -> Option<String> {
    let li = p
        .levels
        .iter()
        .position(|l| l.name == level)?
        .checked_sub(1)?;
    let under = &p.levels[li].name;
    let here = || (p.elements.iter().enumerate()).filter(|(_, e)| e.level == *under);
    let wall = here().find_map(|(i, e)| {
        let ElementData::Wall(w) = &e.data else {
            return None;
        };
        let line = p.wall_track(&w.path)?;
        let (u, v) = line.local(q);
        let on = v.abs() <= LEDGE && u >= -LEDGE && u <= line.length() + LEDGE;
        (on && !path.walls.iter().any(|x| x.0 == i)).then(|| {
            format!(
                "wall {} stands there and carries nothing: say `bears` on type {}",
                e.id(),
                w.wall_type
            )
        })
    });
    wall.or_else(|| {
        let mut all: Vec<(Mm, String)> = here()
            .filter_map(|(_, e)| {
                let ElementData::Column(c) = &e.data else {
                    return None;
                };
                let foot = p.grid.resolve(&c.at)?;
                let head = Point2::new(foot.x + c.lean.x, foot.y + c.lean.y);
                let far = len(sub(foot, q)).min(len(sub(head, q)));
                (len(c.lean) > TOUCH && far < 2.0 * SEAT).then(|| (far, e.name.clone()))
            })
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let (_, name) = all.into_iter().next()?;
        Some(format!("column {name} leans there: name it and the beam ends over its head, as in `from {name} to …`"))
    })
}

/// Whether the line of a wall ends at `q`.
fn ends_at(p: &Project, wall: usize, q: Point2) -> bool {
    let ElementData::Wall(w) = &p.elements[wall].data else {
        return false;
    };
    let line = p.wall_track(&w.path);
    line.is_some_and(|l| len(sub(l.a, q)).min(len(sub(l.b, q))) <= LEDGE)
}

fn body(i: usize, it: &Item) -> Option<Body<'_>> {
    if let (Some(r), [low, .., high]) = (&it.rake, &it.solids[..]) {
        let mut b = around(i, it.kind, vec![&high.profile], (r.z0, r.z1));
        b.foot = Some(&low.profile);
        return Some(b);
    }
    if let (Some(r), Some(_)) = (&it.pitched, it.solids.first()) {
        let low = it.solids.iter().map(|s| s.z0).fold(f64::MAX, f64::min);
        return Some(around(i, it.kind, vec![&r.plan], (low, r.highest())));
    }
    let of = |v: fn(&Prism) -> Mm| it.solids.iter().map(v);
    let z = (
        of(|s| s.z0).fold(f64::MAX, f64::min),
        of(|s| s.z1).fold(f64::MIN, f64::max),
    );
    let plan = it.solids.iter().map(|s| &s.profile).collect();
    (!it.solids.is_empty()).then(|| around(i, it.kind, plan, z))
}

fn around<'a>(i: usize, kind: Kind, plan: Vec<&'a Profile>, (z0, z1): (Mm, Mm)) -> Body<'a> {
    let mut b = Body {
        i,
        kind,
        plan: Vec::new(),
        low: Point2::new(f64::MAX, f64::MAX),
        high: Point2::new(f64::MIN, f64::MIN),
        z0,
        z1,
        boxy: false,
        foot: None,
    };
    for s in plan {
        let mut grow = |x: Mm, y: Mm| {
            b.low = Point2::new(b.low.x.min(x), b.low.y.min(y));
            b.high = Point2::new(b.high.x.max(x), b.high.y.max(y));
        };
        match s {
            Profile::Polygon { outer, .. } => outer.iter().for_each(|q| grow(q.x, q.y)),
            Profile::Circle { center: c, radius } => {
                grow(c.x - radius, c.y - radius);
                grow(c.x + radius, c.y + radius);
            }
        }
        b.plan.push(s);
    }
    if let [Profile::Polygon { outer, .. }] = b.plan[..] {
        let flat = |v: Mm, lo: Mm, hi: Mm| (v - lo).abs() < 1e-6 || (v - hi).abs() < 1e-6;
        b.boxy = outer.len() == 4
            && outer
                .iter()
                .all(|q| flat(q.x, b.low.x, b.high.x) && flat(q.y, b.low.y, b.high.y));
    }
    b
}

/// Whether a body reaches up to a roof somewhere on its plan.
pub(crate) fn meets_roof(r: &Pitched, b: &Body) -> bool {
    let mut at = vec![b.mid()];
    for plan in &b.plan {
        if let Profile::Polygon { outer, .. } = plan {
            let n = outer.len();
            at.extend((0..n).flat_map(|i| [outer[i], at2(outer[i], outer[(i + 1) % n])]));
        }
    }
    let low = at.into_iter().filter(|q| away(*q, &r.plan) < TOUCH);
    let low = low.filter_map(|q| r.underside(q)).reduce(f64::min);
    low.is_some_and(|z| b.z1 >= z - TOUCH && b.z0 < b.z1)
}

/// Remembers which bodies pass a test on heights alone: most elements of a storey ask the same.
#[derive(Default)]
struct Storeys(RefCell<HashMap<(u64, u64), Few>>);

/// Places in a list of bodies, shared by all who ask for the same.
type Few = Rc<Vec<usize>>;

impl Storeys {
    /// Places in `all` of the bodies that pass, in order; `z` is everything the test depends on.
    fn of(&self, all: &[Body], z: (Mm, Mm), pass: impl Fn(&Body) -> bool) -> Few {
        let key = (z.0.to_bits(), z.1.to_bits());
        let mut known = self.0.borrow_mut();
        let few = known.entry(key).or_insert_with(|| {
            let all = all.iter().enumerate();
            Rc::new(all.filter(|(_, b)| pass(b)).map(|(k, _)| k).collect())
        });
        Rc::clone(few)
    }
}

/// The middle between two points.
fn at2(a: Point2, b: Point2) -> Point2 {
    at(a, b, 0.5)
}

/// The earth beside a basement that lies under a part of the building only.
pub(crate) struct Earth<'a> {
    p: &'a Project,
    /// Its highest place.
    top: Mm,
    /// It is given with its slope: also a building without a basement stands on steps of it.
    falls: bool,
    /// Floors under it, with their tops.
    dug: Vec<(&'a Profile, Mm)>,
}

impl<'a> Earth<'a> {
    pub(crate) fn of(p: &'a Project, g: &'a Geometry) -> Self {
        let (top, falls) = (p.earth_ends().1, p.lie().is_some());
        let over = |s: &Prism| match (&s.profile, falls) {
            (Profile::Polygon { outer, .. }, true) => {
                outer.iter().map(|q| p.earth(*q)).fold(Mm::MIN, Mm::max)
            }
            (Profile::Circle { center, .. }, true) => p.earth(*center),
            _ => top,
        };
        let slabs = g.items.iter().filter(|it| it.kind == Kind::Slab);
        let deep = slabs
            .flat_map(|it| &it.solids)
            .filter(|s| s.z1 < over(s) - PLINTH);
        let dug = deep.map(|s| (&s.profile, s.z1)).collect();
        Earth { p, top, falls, dug }
    }

    /// Whether there is such earth at this height anywhere: beside a basement, or on a step of the ground.
    pub(crate) fn reaches(&self, z: Mm) -> bool {
        (self.falls || !self.dug.is_empty()) && z <= self.top + PLINTH
    }

    /// What tells two heights apart for `holds`.
    pub(crate) fn key(&self, z: Mm) -> u64 {
        match self.falls {
            true => z.to_bits(),
            false => u64::from(self.reaches(z)),
        }
    }

    /// Whether something at `z` over `q` stands on it: no basement below, and not up in the air.
    /// Without any basement the lowest level says where the ground is.
    pub(crate) fn holds(&self, q: Point2, z: Mm) -> bool {
        let mut under = self.dug.iter().filter(|s| s.1 < z - PLINTH);
        let here = !self.falls || z <= self.p.earth_at(q) + PLINTH;
        self.reaches(z) && here && under.all(|s| away(q, s.0) > BESIDE)
    }
}

/// Whether `q` is on a floor or at its edge, not over a hole in it.
fn upon(b: &Body, q: Point2, reach: Mm) -> bool {
    let over = |s: &Profile| match s {
        Profile::Polygon { holes, .. } => holes.iter().any(|h| {
            let mut sides = (0..h.len()).map(|i| (h[i], h[(i + 1) % h.len()]));
            inside(q, h) && sides.all(|(a, b)| to_segment(q, a, b) > reach)
        }),
        Profile::Circle { .. } => false,
    };
    b.near(q, reach) && !b.plan.iter().all(|s| over(s))
}

/// Thinner than this between columns, a wall of timber is not built to carry.
const MASSIVE: Mm = 60.0;

/// Walls that carry, by element: as their type says (`bears`), or concrete ones, massive timber, and masonry and
/// thinner timber on a level without columns.
pub fn bearing_walls(p: &Project) -> Vec<usize> {
    let framed: HashSet<&str> = p
        .elements
        .iter()
        .filter(|e| e.kind() == Kind::Column)
        .map(|e| e.level.as_str())
        .collect();
    let bears = |e: &Element| match &e.data {
        // the front and the cheeks of a dormer stand on its roof
        ElementData::Wall(w) if w.dormer.is_some() => false,
        ElementData::Wall(w) => p.types.wall.get(&w.wall_type).is_some_and(|t| {
            let said = p.types.bears.get(&w.wall_type).copied();
            t.curtain.is_none()
                && said.unwrap_or_else(|| match kin(&t.material) {
                    "concrete" => true,
                    "timber" if t.core() >= MASSIVE => true,
                    "masonry" | "timber" => !framed.contains(e.level.as_str()),
                    _ => false,
                })
        }),
        _ => false,
    };
    let all = p.elements.iter().enumerate();
    all.filter(|(_, e)| bears(e)).map(|(i, _)| i).collect()
}

/// Columns and bearing walls.
fn posts<'a>(p: &Project, g: &'a Geometry) -> Vec<Body<'a>> {
    let walls: HashSet<usize> = bearing_walls(p).into_iter().collect();
    let bears = |i: usize| p.elements[i].kind() == Kind::Column || walls.contains(&i);
    p.elements
        .iter()
        .zip(&g.items)
        .enumerate()
        .filter(|(i, _)| bears(*i))
        .filter_map(|(i, (_, it))| body(i, it))
        .collect()
}

/// A wall as high as this is one of a storey, no parapet.
const STOREY: Mm = 2000.0;

/// Reads the load path; `g` is `bimowl_geom::build(p)` or that of an import.
pub fn path(p: &Project, g: &Geometry) -> Path {
    let posts = posts(p, g);
    let (mut beams, mut slabs) = (Vec::new(), Vec::new());
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        let Some(b) = body(i, it) else {
            continue;
        };
        match &e.data {
            ElementData::Slab(s) if !s.balcony => slabs.push(b),
            ElementData::Beam(_) => beams.push(b),
            _ => {}
        }
    }
    let mut out = Path::default();
    // nothing stands yet: an early stage, not a mistake
    let Some(ground) = posts.iter().map(|b| b.z0).reduce(f64::min) else {
        return out;
    };
    // a storey of partitions under what carries: the ground is below them, and they hold nothing
    let walls = (p.elements.iter().zip(&g.items).enumerate())
        .filter(|(_, (e, _))| e.kind() == Kind::Wall)
        .filter_map(|(i, (_, it))| body(i, it));
    let ground = (walls.filter(|b| b.z0 < ground - TOUCH && b.z1 <= ground + TOUCH))
        .filter(|b| b.z1 - b.z0 > STOREY)
        .map(|b| b.z0)
        .fold(ground, f64::min);
    let earth = Earth::of(p, g);
    let grounded = |z: Mm| z <= ground + TOUCH;
    // what stands under `q` and reaches up to between `z - seat` and above
    let (carry, crossing) = (Storeys::default(), Storeys::default());
    let under = |q: Point2, z: Mm, seat: Mm| -> Vec<On> {
        let reach = |b: &Body| b.z0 < z - TOUCH && b.z1 >= z - seat - TOUCH;
        carry
            .of(&posts, (z, seat), reach)
            .iter()
            .map(|&k| &posts[k])
            .filter(|b| b.near(q, BESIDE))
            .map(|b| On::Element(b.i))
            .collect()
    };
    let line = |i: usize| match &p.elements[i].data {
        ElementData::Beam(b) => p.beam_track(b),
        _ => None,
    };
    for b in &beams {
        let Some(way) = line(b.i) else { continue };
        let (s, e) = (way.a, way.b);
        let carried = |q: Point2| -> Vec<On> {
            if grounded(b.z1) {
                return vec![On::Ground];
            }
            let mut on = under(q, b.z0, 0.0);
            // at the very end of a wall, which another one may have cut short
            if on.is_empty() {
                let full = |w: &Body| w.z0 < b.z0 - TOUCH && w.z1 >= b.z0 - TOUCH;
                let end = posts.iter().filter(|w| w.kind == Kind::Wall && full(w));
                let end = end.filter(|w| w.near(q, LEDGE) && ends_at(p, w.i, q));
                on.extend(end.map(|w| On::Element(w.i)));
            }
            // another beam it runs into, away from that beam's own ends
            on.extend(
                crossing
                    .of(&beams, (b.z0, b.z1), |o| {
                        o.z0 < b.z1 - TOUCH && o.z1 > b.z0 + TOUCH
                    })
                    .iter()
                    .map(|&k| &beams[k])
                    .filter(|o| o.i != b.i && o.near(q, BESIDE))
                    .filter(|o| {
                        line(o.i).is_some_and(|x| {
                            len(sub(q, x.a)) > 2.0 * BESIDE && len(sub(q, x.b)) > 2.0 * BESIDE
                        })
                    })
                    .map(|o| On::Element(o.i)),
            );
            if on.is_empty() && earth.holds(q, b.z1) {
                on.push(On::Ground);
            }
            on
        };
        let mut ends = [carried(s), carried(e)];
        // an overhang: the beam goes on past something that carries it
        for k in 0..2 {
            if ends[k].is_empty() && !ends[1 - k].is_empty() {
                let l = way.length();
                let n = (l / STEP).ceil() as usize;
                let far = if k == 0 { e } else { s };
                ends[k] = (1..n)
                    .map(|j| way.at(l * j as f64 / n as f64, 0.0).0)
                    .filter(|q| len(sub(*q, far)) > SEAT)
                    .map(|q| under(q, b.z0, 0.0))
                    .find(|on| !on.is_empty() && on.iter().all(|x| !ends[1 - k].contains(x)))
                    .unwrap_or_default();
            }
        }
        out.beams.push((b.i, ends));
    }
    // beams under the foot of a column or wall that are held themselves: transfer beams
    let whole: HashSet<usize> = out
        .beams
        .iter()
        .filter(|(_, ends)| ends.iter().all(|on| !on.is_empty()))
        .map(|x| x.0)
        .collect();
    let topped = Storeys::default();
    let atop = |q: Point2, z: Mm| -> Vec<On> {
        topped
            .of(&beams, (z, 0.0), |b| {
                b.z0 < z - TOUCH && b.z1 >= z - SEAT && b.z1 <= z + TOUCH
            })
            .iter()
            .map(|&k| &beams[k])
            .filter(|b| b.near(q, BESIDE) && whole.contains(&b.i))
            .map(|b| On::Element(b.i))
            .collect()
    };
    for b in &posts {
        if grounded(b.z0) {
            let on = vec![On::Ground];
            match b.kind {
                Kind::Column => out.columns.push((b.i, on)),
                _ => out.walls.push((b.i, on)),
            }
        } else if b.kind == Kind::Column {
            let mid = b.footed().mid();
            let mut on = under(mid, b.z0, SEAT);
            if on.is_empty() {
                on = match earth.holds(mid, b.z0) {
                    true => vec![On::Ground],
                    false => atop(mid, b.z0),
                };
            }
            out.columns.push((b.i, on));
        } else if let ElementData::Wall(w) = &p.elements[b.i].data
            && let Some(line) = p.wall_track(&w.path)
        {
            let mut on: Vec<On> = Vec::new();
            for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
                for x in under(line.at(line.length() * t, 0.0).0, b.z0, SEAT) {
                    if !on.contains(&x) {
                        on.push(x);
                    }
                }
            }
            let spots = [0.0, 0.25, 0.5, 0.75, 1.0].map(|t| line.at(line.length() * t, 0.0).0);
            if on.is_empty() && spots.iter().all(|q| earth.holds(*q, b.z0)) {
                on.push(On::Ground);
            }
            // on beams it needs more than one that crosses it somewhere
            if on.is_empty() {
                let at_all =
                    (0..=4).map(|k| atop(line.at(line.length() * f64::from(k) / 4.0, 0.0).0, b.z0));
                let held: Vec<Vec<On>> = at_all.filter(|x| !x.is_empty()).collect();
                if held.len() > 1 {
                    on = held.concat();
                    on.dedup();
                }
            }
            // a parapet or a screen carries only itself: a floor under all of it will do
            let bears = |o: &&Body| {
                o.z0 > b.z0 + TOUCH
                    && o.z0 <= b.z1 + BESIDE
                    && o.z1 >= b.z1 - TOUCH
                    && spots.iter().any(|q| o.near(*q, BESIDE))
            };
            if on.is_empty() && !slabs.iter().chain(&beams).chain(&posts).any(|o| bears(&o)) {
                let under = |o: &&Body| (o.z1 - b.z0).abs() <= SEAT;
                let floor = |q: &Point2| slabs.iter().filter(under).find(|o| upon(o, *q, BESIDE));
                let found: Option<Vec<_>> = spots.iter().map(floor).collect();
                on.extend(found.into_iter().flatten().map(|o| On::Element(o.i)));
                on.dedup();
            }
            // what bends breaks masonry; concrete and massive timber span as a beam
            let brick = (p.types.wall.get(&w.wall_type))
                .is_some_and(|t| kin(&t.material) == "masonry" && t.core() >= PARTITION);
            let carries = || {
                let mut all = slabs.iter().chain(&beams).chain(&posts);
                all.any(|o| bears(&o))
            };
            if !on.is_empty() && brick && carries() {
                let held = |q: Point2| {
                    !under(q, b.z0, SEAT).is_empty()
                        || earth.holds(q, b.z0)
                        || beams.iter().any(|o| {
                            o.z0 < b.z0 - TOUCH && o.z1 >= b.z0 - SEAT && o.near(q, BESIDE)
                        })
                };
                out.leaps.extend(leap(&line, held).map(|f| (b.i, f)));
            }
            out.walls.push((b.i, on));
        }
    }
    let bay = [&p.grid.x, &p.grid.y]
        .iter()
        .flat_map(|axes| axes.windows(2))
        .map(|w| (w[1].position - w[0].position).abs())
        .reduce(f64::max)
        .unwrap_or(NO_GRID);
    for b in &slabs {
        let (mut on, mut free) = (Vec::new(), Vec::new());
        let lies = || {
            let mut all = b.plan.iter().flat_map(|s| loads::pieces(s));
            all.all(|(q, _)| earth.holds(q, b.z1))
        };
        if grounded(b.z1) || earth.reaches(b.z1) && lies() {
            on.push(On::Ground);
        } else {
            let roof = g.items[b.i].pitched.as_ref();
            let reaches = |o: &&Body| match roof {
                Some(r) => meets_roof(r, o),
                None => o.z1 >= b.z0 - TOUCH,
            };
            let carriers: Vec<&Body> = posts
                .iter()
                .filter(|o| o.z0 < b.z0 - TOUCH || roof.is_some() && o.z0 < b.z1)
                .filter(reaches)
                .chain(
                    beams
                        .iter()
                        .filter(|o| o.z1 <= b.z1 + TOUCH)
                        .filter(reaches),
                )
                .filter(|o| {
                    o.low.x < b.high.x + BESIDE
                        && o.high.x > b.low.x - BESIDE
                        && o.low.y < b.high.y + BESIDE
                        && o.high.y > b.low.y - BESIDE
                })
                .collect();
            on.extend(carriers.iter().map(|o| On::Element(o.i)));
            let beside: Vec<&Body> = slabs
                .iter()
                .filter(|o| o.i != b.i && o.z1 > b.z0 && o.z0 < b.z1)
                .collect();
            // a skylight or a pad lies on the floor under it
            let lies_on = |o: &&Body, q: Point2| {
                let under = roof.and_then(|r| r.underside(q)).unwrap_or(b.z0);
                o.i != b.i && (o.z1 - under).abs() <= BESIDE && upon(o, q, OVERHANG)
            };
            if let Some(Profile::Polygon { outer, .. }) = b.plan.first() {
                free = sides(outer, bay, |q| {
                    // the end of a vault hangs between its two feet
                    let high = |r: &Pitched| {
                        r.curved && r.underside(q).is_some_and(|z| z > b.z0 + OVERHANG)
                    };
                    roof.is_some_and(high)
                        || carriers.iter().any(|o| o.near(q, OVERHANG))
                        || beside.iter().any(|o| o.near(q, BESIDE))
                        || slabs.iter().any(|o| lies_on(&o, q))
                        || earth.holds(q, b.z1)
                });
            }
        }
        out.slabs.push(SlabPath {
            slab: b.i,
            on,
            free,
        });
    }
    // a dormer goes where the roof goes that it stands in
    for k in 0..out.slabs.len() {
        let Some(host) = host(p, out.slabs[k].slab) else {
            continue;
        };
        let below = out.slabs.iter().find(|s| s.slab == host);
        out.slabs[k].on = below.map(|s| s.on.clone()).unwrap_or_default();
        out.slabs[k].free.clear();
    }
    out
}

/// The roof a slab comes out of, if it is that of a dormer.
pub(crate) fn host(p: &Project, slab: usize) -> Option<usize> {
    let e = &p.elements[slab];
    let ElementData::Slab(s) = &e.data else {
        return None;
    };
    let d = s.dormer.as_ref()?;
    let is = |o: &Element| {
        o.level == e.level && o.name == d.roof && matches!(o.data, ElementData::Slab(_))
    };
    p.elements.iter().position(is)
}

/// The widest stretch of a line over [`LEAP`] where `held` is false.
fn leap(line: &bimowl_core::model::Track, held: impl Fn(Point2) -> bool) -> Option<Free> {
    let l = line.length();
    let n = (l / STEP).ceil().max(1.0) as usize;
    let at = |k: usize| line.at(l * k as f64 / n as f64, 0.0).0;
    let mut best: Option<(usize, usize)> = None;
    let mut begin = None;
    for k in 0..=n + 1 {
        if k <= n && !held(at(k)) {
            begin.get_or_insert(k);
        } else if let Some(a) = begin.take()
            && best.is_none_or(|(x, y)| k - 1 - a > y - x)
        {
            best = Some((a, k - 1));
        }
    }
    let (a, b) = best?;
    let length = l * (b - a) as f64 / n as f64;
    (length > LEAP).then(|| Free {
        from: at(a),
        to: at(b),
        length,
    })
}

/// Stretches of the closed outline longer than `bay` where `held` is false.
fn sides(outline: &[Point2], bay: Mm, held: impl Fn(Point2) -> bool) -> Vec<Free> {
    let mut marks: Vec<(Point2, Mm, bool)> = Vec::new();
    let mut run = 0.0;
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let l = len(sub(b, *a));
        let n = (l / STEP).ceil().max(1.0);
        for j in 0..n as usize {
            let q = at(*a, b, j as f64 / n);
            marks.push((q, run + l * j as f64 / n, held(q)));
        }
        run += l;
    }
    // start behind something that holds, so that no stretch is torn at the first corner
    let Some(first) = marks.iter().position(|m| m.2) else {
        let start = marks.first().map(|m| m.0);
        return start
            .filter(|_| run > bay)
            .map(|q| Free {
                from: q,
                to: q,
                length: run,
            })
            .into_iter()
            .collect();
    };
    let n = marks.len();
    let mut out = Vec::new();
    let mut begin: Option<usize> = None;
    for k in 1..=n {
        let j = (first + k) % n;
        match (marks[j].2, begin) {
            (false, None) => begin = Some(j),
            (true, Some(b)) => {
                let length = (marks[j].1 - marks[b].1).rem_euclid(run);
                if length > bay {
                    out.push(Free {
                        from: marks[b].0,
                        to: marks[(j + n - 1) % n].0,
                        length,
                    });
                }
                begin = None;
            }
            _ => {}
        }
    }
    out
}

/// Everything `check` says about the structure: gaps in the load path, then pre-sizing.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let path = path(p, g);
    let all = check(p, g, &path, &take_down_on(p, g, &path));
    warnings_on(p, &path, &all, origins)
}

/// [`warnings`] when load path and measures are known.
pub fn warnings_on(
    p: &Project,
    path: &Path,
    all: &[Checked],
    origins: &[(String, u32, u32)],
) -> Vec<Diagnostic> {
    let mut out = findings(p, path, origins);
    let gaps = !out.is_empty();
    out.extend(presize::findings(p, all, origins).into_iter().map(|mut d| {
        // a missing column changes what the others carry
        if gaps && let Some(h) = d.hint.as_mut() {
            *h = format!("close the gaps in the load path first, loads will move; then {h}");
        }
        d
    }));
    bimowl_core::resolve::finish_diags(out)
}

/// The grid crossing next to `q`, or its coordinates in metres without a grid.
fn place(p: &Project, q: Point2) -> String {
    let near = |axes: &[bimowl_core::model::Axis], v: Mm| {
        axes.iter()
            .map(|a| ((a.position - v).abs(), a.name.clone()))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    };
    let of = |x: &[bimowl_core::model::Axis], y: &[bimowl_core::model::Axis], q: Point2| {
        let ((dx, x), (dy, y)) = (near(x, q.x)?, near(y, q.y)?);
        Some((dx.max(dy), format!("{x}/{y}")))
    };
    // the grid of the building, unless a turned one has a crossing that is clearly nearer
    let own = of(&p.grid.x, &p.grid.y, q);
    let turned = p.grid.turned.iter();
    let all = turned.filter_map(|t| of(&t.x, &t.y, t.local(q)));
    let best = own
        .into_iter()
        .chain(all)
        .reduce(|a, b| if b.0 + 1.0 < a.0 { b } else { a });
    best.map_or_else(
        || format!("{:.1} {:.1} m", q.x / 1000.0, q.y / 1000.0),
        |b| b.1,
    )
}

/// A wall under the middle of a slab that would halve its span and carries nothing by its type.
fn idle(p: &Project, slab: usize) -> Option<String> {
    let e = &p.elements[slab];
    let ElementData::Slab(s) = &e.data else {
        return None;
    };
    let ring: Vec<Point2> = (s.boundary.iter())
        .filter_map(|a| p.grid.resolve(a))
        .collect();
    let ends = |k: fn(&Point2) -> Mm| {
        (ring.iter().map(k)).fold((Mm::MAX, Mm::MIN), |(a, b), v| (a.min(v), b.max(v)))
    };
    let (x, y) = (ends(|q| q.x), ends(|q| q.y));
    let under = p.levels.iter().position(|l| l.name == e.level)?;
    let under = &p.levels[under.checked_sub(1)?].name;
    let carry = bearing_walls(p);
    // in the middle third, and at least half as long as the slab there
    let third = |v: Mm, (a, b): (Mm, Mm)| v > a + (b - a) / 3.0 && v < b - (b - a) / 3.0;
    (p.elements.iter().enumerate()).find_map(|(i, e)| {
        let ElementData::Wall(w) = &e.data else {
            return None;
        };
        let front = (p.types.wall.get(&w.wall_type)).is_none_or(|t| t.curtain.is_some());
        if e.level != *under || front || carry.contains(&i) {
            return None;
        }
        let (a, b) = p.wall_endpoints(&w.path)?;
        // so much of it is under the slab
        let over = |a: Mm, b: Mm, (c, d): (Mm, Mm)| a.max(b).min(d) - a.min(b).max(c);
        let across = match (b.x - a.x).abs() > (b.y - a.y).abs() {
            true => third(a.y, y) && third(b.y, y) && over(a.x, b.x, x) > (x.1 - x.0) / 2.0,
            false => third(a.x, x) && third(b.x, x) && over(a.y, b.y, y) > (y.1 - y.0) / 2.0,
        };
        across.then(|| {
            format!(
                "wall {} under it carries nothing as {}: one of masonry or concrete there, or `bears` on its type",
                e.id(),
                w.wall_type
            )
        })
    })
}

/// In a model without columns and bearing walls: the lowest slab over rooms, and the types of walls there with
/// their material.
fn held_by_nothing(p: &Project) -> Option<(usize, Vec<String>)> {
    if p.stage() != bimowl_core::model::Stage::Detail {
        return None;
    }
    let height = |e: &Element| {
        let l = p.levels.iter().find(|l| l.name == e.level);
        l.map_or(0.0, |l| l.elevation)
    };
    let of = |k: Kind| {
        p.elements
            .iter()
            .enumerate()
            .filter(move |x| x.1.kind() == k)
    };
    let floor = of(Kind::Space)
        .map(|x| height(x.1))
        .fold(f64::MAX, f64::min);
    let slab = (of(Kind::Slab).filter(|x| height(x.1) > floor))
        .min_by(|a, b| height(a.1).total_cmp(&height(b.1)))?;
    let mut walls: Vec<String> = Vec::new();
    for (_, e) in of(Kind::Wall) {
        if let ElementData::Wall(w) = &e.data
            && let Some(t) = p.types.wall.get(&w.wall_type)
        {
            let name = format!("{} ({})", w.wall_type, t.material);
            if !walls.contains(&name) {
                walls.push(name);
            }
        }
    }
    Some((slab.0, walls))
}

/// Warnings for gaps in the load path, one per cause: beam ends that miss the same column are one
/// finding, and so are the column and the beams above it. `origins` as for `bimowl_lint::lint`.
pub fn findings(p: &Project, path: &Path, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut warn = |i: usize, code: &'static str, msg: String, hint: &str| {
        let (f, l, c) = origins.get(i).cloned().unwrap_or_default();
        out.push(Diagnostic::warning(f, l, c, code, msg).with_hint(hint));
    };
    let id = |i: usize| p.elements[i].id();
    let spot = |i: usize, q: Point2| {
        let mm = |v: Mm| v.round() as i64;
        (p.elements[i].level.as_str(), mm(q.x), mm(q.y))
    };
    if path.columns.is_empty()
        && path.walls.is_empty()
        && let Some((i, walls)) = held_by_nothing(p)
    {
        let walls = match walls.is_empty() {
            true => "there are none".to_string(),
            false => format!("these do not: {}", walls.join(", ")),
        };
        warn(
            i,
            "W0634",
            format!(
                "nothing carries slab {}: no column and no bearing wall",
                id(i)
            ),
            &format!(
                "walls of concrete carry, and of masonry and timber on a level without columns, or a type that says `bears`; {walls}"
            ),
        );
    }
    let mut loose: BTreeMap<(&str, i64, i64), (Point2, Vec<usize>)> = BTreeMap::new();
    for (i, ends) in &path.beams {
        if let ElementData::Beam(b) = &p.elements[*i].data {
            for (a, on) in [&b.start, &b.end].into_iter().zip(ends) {
                if let (true, Some(q)) = (on.is_empty(), p.grid.resolve(a)) {
                    let e = loose.entry(spot(*i, q)).or_insert((q, Vec::new()));
                    e.1.push(*i);
                }
            }
        }
    }
    for (i, on) in &path.columns {
        if let (true, ElementData::Column(c)) = (on.is_empty(), &p.elements[*i].data) {
            let ends = p
                .grid
                .resolve(&c.at)
                .and_then(|q| loose.remove(&spot(*i, q)))
                .map_or(0, |x| x.1.len());
            let also = match ends {
                0 => String::new(),
                1 => "; a beam ends there too".to_string(),
                n => format!("; {n} beams end there too"),
            };
            warn(
                *i,
                "W0504",
                format!(
                    "column {} stands on no column or bearing wall{also}",
                    id(*i)
                ),
                &format!(
                    "add the column below, or on {} a beam under it that runs from column to column",
                    p.elements[*i].level
                ),
            );
        }
    }
    for (q, beams) in loose.values() {
        let also = match beams.len() {
            1 => String::new(),
            n => format!(" (and {} more there)", n - 1),
        };
        warn(
            beams[0],
            "W0515",
            format!(
                "beam {} ends on nothing at {}{also}",
                id(beams[0]),
                place(p, *q)
            ),
            beside_it(p, path, &p.elements[beams[0]].level, *q)
                .as_deref()
                .unwrap_or("add a column on the level below, or end it on a beam or bearing wall"),
        );
    }
    for (i, on) in &path.walls {
        if on.is_empty() {
            let gable = matches!(&p.elements[*i].data, ElementData::Wall(w) if w.under);
            warn(
                *i,
                "W0517",
                format!("bearing wall {} stands on no wall or column", id(*i)),
                match gable {
                    true => {
                        "a wall `under roof` goes up to the roof one level further up too: write it in the template of the storey below the roof"
                    }
                    false => {
                        "add the wall below; if it carries nothing, say `bears no` on its type"
                    }
                },
            );
        }
    }
    for (i, f) in &path.leaps {
        warn(
            *i,
            "W0637",
            format!(
                "bearing wall {} has nothing under it for {:.1} m from {} to {}",
                id(*i),
                f.length / 1000.0,
                place(p, f.from),
                place(p, f.to)
            ),
            &format!(
                "put a beam under it, in the template of {}: its top is at the level it is written on; or a wall or columns below",
                p.elements[*i].level
            ),
        );
    }
    for s in &path.slabs {
        // one per slab, with its longest free stretch
        let Some(f) = s.free.iter().max_by(|a, b| a.length.total_cmp(&b.length)) else {
            continue;
        };
        let more = match s.free.len() {
            1 => String::new(),
            n => format!(" (and {} more stretches)", n - 1),
        };
        warn(
            s.slab,
            "W0516",
            format!(
                "slab {} is free along {:.1} m from {} to {}{more}",
                id(s.slab),
                f.length / 1000.0,
                place(p, f.from),
                place(p, f.to)
            ),
            beside_it(
                p,
                path,
                &p.elements[s.slab].level,
                Point2::new((f.from.x + f.to.x) / 2.0, (f.from.y + f.to.y) / 2.0),
            )
            .filter(|h| h.starts_with("wall"))
            .as_deref()
            .unwrap_or("carry the edge with columns, a beam or a bearing wall (`bears` on its type) on the level below"),
        );
    }
    bimowl_core::resolve::finish_diags(out)
}

mod analytical;
mod loads;
pub use analytical::{Analytical, CASES, Load, Member, Node, On3, Surface, analytical};
mod presize;
mod punch;
mod soil;
pub use soil::{Pressed, bare, pressed};
mod transfer;
pub use loads::{Foot, Given, TakeDown, Weight, take_down, take_down_on};
pub use presize::{Checked, DEFAULTS, check, material, shown, type_name, wanted, worst};
pub use transfer::OnBeam;

#[cfg(test)]
mod tests;
