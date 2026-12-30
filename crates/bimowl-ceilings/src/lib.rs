// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What hangs over a room: beams, waste pipes from the level above, the ducts of extract and the runs of
//! `services`, how far each comes down from the slab, and the one `drop` of a ceiling that hides them all.
//!
//! A waste pipe has its fall and stays where it is; a round duct lies right under the slab and goes under
//! what is in its way, in the whole room. All mm. A first estimate: no insulation, no hangers.

use bimowl_air::{Ways, ways};
use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::layers::Slabs;
use bimowl_geom::{Geometry, Prism, Profile, poly::inside};
use bimowl_pipes::{Medium, Net, Part, parts_of};
use std::collections::BTreeMap;

/// Every so far one looks which room a run is over; and what is shorter is only a stub at a wall.
const EVERY: Mm = 50.0;
const STUB: Mm = 300.0;
/// Between two things that go over one another, and round a duct.
const GAP: Mm = 25.0;

/// What hangs there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sort {
    Beam,
    Waste,
    Duct,
    /// One that the model writes under `services`.
    Run,
}

impl Sort {
    pub fn word(self) -> &'static str {
        match self {
            Sort::Beam => "beam",
            Sort::Waste => "waste",
            Sort::Duct => "duct",
            Sort::Run => "run",
        }
    }
}

/// One of the things over a room.
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    pub sort: Sort,
    /// `B40`, `waste-110x2.7`, `extract-125`, `duct/supply.1`
    pub name: String,
    /// From the slab to its lower edge, as a ceiling needs it.
    pub low: Mm,
    /// So much of it is over the room.
    pub long: Mm,
}

/// A duct that has to go under something else: what, and how deep that is where they meet.
#[derive(Debug, Clone, PartialEq)]
pub struct Under {
    pub duct: String,
    pub what: String,
    pub deep: Mm,
}

/// A room and all that hangs over it.
#[derive(Debug, Clone, PartialEq)]
pub struct Over {
    pub room: usize,
    /// From the floor to the slab.
    pub high: Mm,
    pub things: Vec<Thing>,
    pub under: Vec<Under>,
    /// The least drop that hides all but the beams, and what a written ceiling has.
    pub needs: Mm,
    pub has: Option<Mm>,
    /// What the room may lose, where a `rule room height` says how high it must be.
    pub may: Option<Mm>,
}

impl Over {
    /// Whether pipes or ducts nobody wrote a place for hang in it without a ceiling.
    pub fn bare(&self) -> bool {
        self.has.is_none() && self.found().next().is_some()
    }

    /// Whether a ceiling that hides it leaves the room too low.
    pub fn low(&self) -> bool {
        self.may.is_some_and(|m| m + 0.5 < self.needs)
    }

    /// Pipes and ducts that bimowl found.
    pub fn found(&self) -> impl Iterator<Item = &Thing> {
        let of = |t: &&Thing| matches!(t.sort, Sort::Waste | Sort::Duct);
        self.things.iter().filter(of)
    }
}

/// A straight piece over a room.
struct Piece<'a> {
    name: &'a str,
    /// Half of what it is wide.
    half: Mm,
    a: (Point2, Mm),
    b: (Point2, Mm),
    /// What a ceiling needs that hides it with the others of its net.
    deep: Mm,
}

impl Piece<'_> {
    fn at(&self, t: f64) -> (Point2, Mm) {
        let on = |a: Mm, b: Mm| a + (b - a) * t;
        let q = Point2::new(on(self.a.0.x, self.b.0.x), on(self.a.0.y, self.b.0.y));
        (q, on(self.a.1, self.b.1))
    }

    /// Places on it, how high its middle is there and how much of it each stands for.
    fn places(&self) -> impl Iterator<Item = (Point2, Mm, Mm)> + '_ {
        let (p, q) = (self.a.0, self.b.0);
        let long = (p.x - q.x).hypotenuse(p.y - q.y);
        let n = (long / EVERY).ceil().max(1.0) as usize;
        (0..n).map(move |i| {
            let (at, z) = self.at((i as f64 + 0.5) / n as f64);
            (at, z, long / n as f64)
        })
    }
}

fn ring(s: &Prism) -> &[Point2] {
    match &s.profile {
        Profile::Polygon { outer, .. } => outer,
        Profile::Circle { .. } => &[],
    }
}

/// Whether a place is in a ring or nearer to it than `by`.
fn near(q: Point2, r: &[Point2], by: Mm) -> bool {
    if inside(q, r) {
        return true;
    }
    (0..r.len()).any(|i| {
        let (a, b) = (r[i], r[(i + 1) % r.len()]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let long = dx * dx + dy * dy;
        let t = match long > 0.0 {
            true => (((q.x - a.x) * dx + (q.y - a.y) * dy) / long).clamp(0.0, 1.0),
            false => 0.0,
        };
        let (x, y) = (a.x + t * dx - q.x, a.y + t * dy - q.y);
        x * x + y * y < by * by
    })
}

/// Rooms with anything over them, in the order of the model.
pub fn over(p: &Project, g: &Geometry) -> Vec<Over> {
    over_of(p, g, &bimowl_pipes::water(p, g), &ways(p, g))
}

/// The same of nets and ways one has already.
pub fn over_of(p: &Project, g: &Geometry, nets: &[Net], w: &Ways) -> Vec<Over> {
    let slabs = Slabs::new(p, &g.items);
    // each pipe with what a ceiling under those of its net and level needs, as `heat --pipes` says it
    let mut waste: Vec<(Part, Mm)> = Vec::new();
    for n in nets.iter().filter(|n| n.medium == Medium::Waste) {
        for x in parts_of(p, std::slice::from_ref(n)) {
            let on = n.levels.iter().find(|l| l.level == x.level);
            if x.medium == Medium::Waste
                && let Some(deep) = on.and_then(|l| bimowl_pipes::least(p, n, l))
            {
                waste.push((x, deep));
            }
        }
    }
    let ducts = bimowl_air::parts_of(p, g, w);
    let mut out = Vec::new();
    for (k, level) in p.levels.iter().enumerate() {
        let above = p.levels.get(k + 1).map(|l| l.name.as_str());
        let up = p.levels.get(k + 1).map_or(0.0, |l| l.elevation) - level.elevation;
        // heights over the floor of this level
        let mut pipes: Vec<Piece> = Vec::new();
        for (x, deep) in waste.iter().filter(|x| Some(x.0.level.as_str()) == above) {
            pipes.extend(x.lines.iter().map(|[a, b]| Piece {
                name: &x.type_name,
                half: x.diameter / 2.0,
                a: (a.0, up + a.1),
                b: (b.0, up + b.1),
                deep: *deep,
            }));
        }
        let mut round: Vec<Piece> = Vec::new();
        for x in ducts.iter().filter(|x| x.level == level.name && !x.up) {
            round.extend(x.lines.iter().map(|[a, b]| Piece {
                name: &x.type_name,
                half: x.diameter / 2.0,
                a: *a,
                b: *b,
                deep: 0.0,
            }));
        }
        // a beam belongs to the level it carries, a run to the one it is seen from: their heights tell
        let floor = level.elevation;
        let here = |s: &Prism| s.z0 > floor + 1000.0 && (up <= 0.0 || s.z0 < floor + up);
        let hung: Vec<(usize, Sort)> = (g.items.iter().enumerate())
            .filter(|(_, x)| x.solids.iter().any(here))
            .filter_map(|(i, x)| match x.kind {
                Kind::Beam => Some((i, Sort::Beam)),
                k if k.is_run() => Some((i, Sort::Run)),
                _ => None,
            })
            .collect();
        for (i, e) in p.numbered_on(&level.name) {
            let ElementData::Space(_) = &e.data else {
                continue;
            };
            // under a slope there is no one height
            let Some(body) = g.items[i]
                .solids
                .first()
                .filter(|_| g.items[i].loft.is_empty())
            else {
                continue;
            };
            let floor = ring(body);
            let high = slabs.headroom(&level.name, &g.items[i]);
            let base = body.z0;
            let mut things: Vec<Thing> = Vec::new();
            let mut say = |sort: Sort, name: &str, low: Mm, long: Mm| match things
                .iter_mut()
                .find(|t| t.sort == sort && t.name == name)
            {
                Some(t) => (t.low, t.long) = (t.low.max(low), t.long + long),
                None => things.push(Thing {
                    sort,
                    name: name.to_string(),
                    low,
                    long,
                }),
            };
            // beams and runs that are written: their bodies
            let mut bodies: Vec<(String, Mm, &[Point2])> = Vec::new();
            for (k, sort) in &hung {
                for s in &g.items[*k].solids {
                    let r = ring(s);
                    let hits = (0..r.len()).any(|j| {
                        let (a, b) = (r[j], r[(j + 1) % r.len()]);
                        let one = Piece {
                            name: "",
                            half: 0.0,
                            a: (a, 0.0),
                            b: (b, 0.0),
                            deep: 0.0,
                        };
                        one.places()
                            .filter(|x| inside(x.0, floor))
                            .map(|x| x.2)
                            .sum::<Mm>()
                            > STUB
                    });
                    let low = base + high - s.z0;
                    if !hits || low < 1.0 || s.z0 < base + 1000.0 {
                        continue;
                    }
                    let e = &p.elements[*k];
                    let name = match sort {
                        Sort::Beam => e.type_name().unwrap_or("beam").to_string(),
                        _ => format!("{}/{}", e.kind().as_str(), e.name),
                    };
                    say(*sort, &name, low, 0.0);
                    bodies.push((name, low, r));
                }
            }
            let within = |x: &Piece| -> Mm {
                let all = x.places().filter(|q| inside(q.0, floor));
                all.map(|q| q.2).sum()
            };
            let drains: Vec<(&Piece, Mm)> = pipes.iter().map(|x| (x, within(x))).collect();
            if drains.iter().map(|d| d.1).sum::<Mm>() >= STUB {
                for (x, long) in drains.iter().filter(|d| d.1 > 0.0) {
                    say(Sort::Waste, x.name, x.deep, *long);
                }
            }
            // a duct goes under all that it meets in the room
            let mut under: Vec<Under> = Vec::new();
            for x in &round {
                let long = within(x);
                if long <= 0.0 {
                    continue;
                }
                let mut top = 0.0f64;
                let mut meet = |what: &str, deep: Mm| {
                    top = top.max(deep);
                    let same = |u: &&mut Under| u.duct == x.name && u.what == what;
                    match under.iter_mut().find(same) {
                        Some(u) => u.deep = u.deep.max(deep),
                        None => under.push(Under {
                            duct: x.name.into(),
                            what: what.into(),
                            deep,
                        }),
                    }
                };
                for (q, ..) in x.places().filter(|q| inside(q.0, floor)) {
                    for (name, low, r) in &bodies {
                        if near(q, r, x.half) {
                            meet(name, *low);
                        }
                    }
                    for y in &pipes {
                        let by = x.half + y.half + GAP;
                        let (a, b) = (y.a.0, y.b.0);
                        let line = [a, b];
                        if !near(q, &line, by) {
                            continue;
                        }
                        let close = y
                            .places()
                            .filter(|z| (z.0.x - q.x).hypotenuse(z.0.y - q.y) < by + EVERY);
                        let low = close.map(|z| high - (z.1 - y.half)).reduce(Mm::max);
                        if let Some(low) = low.filter(|l| *l > GAP) {
                            meet(y.name, low);
                        }
                    }
                }
                let low = ((top + x.half * 2.0 + 2.0 * GAP) / 10.0).ceil() * 10.0;
                say(Sort::Duct, x.name, low, long);
            }
            if things.is_empty() {
                continue;
            }
            // the deepest first
            under.sort_by(|a, b| a.duct.cmp(&b.duct).then(b.deep.total_cmp(&a.deep)));
            things.sort_by(|a, b| (a.sort, &a.name).cmp(&(b.sort, &b.name)));
            let hides = things.iter().filter(|t| t.sort != Sort::Beam);
            let worn = p.worn(e).filter(|f| f.ceiling.is_some());
            out.push(Over {
                room: i,
                high,
                needs: hides.map(|t| t.low).fold(0.0, Mm::max),
                has: worn.map(|f| f.drop),
                may: bimowl_pipes::may(p, g, i),
                things,
                under,
            });
        }
    }
    out
}

/// The drop that hides all over a room, for each that has something over it.
pub fn drops(all: &[Over]) -> BTreeMap<usize, Mm> {
    all.iter().map(|o| (o.room, o.needs)).collect()
}

/// W0599: a written ceiling that hangs too high for the ducts over it, once for each use. Of waste alone
/// W0592 tells.
pub fn warnings(
    p: &Project,
    g: &Geometry,
    all: &[Over],
    origins: &[(String, u32, u32)],
) -> Vec<Diagnostic> {
    // the same use on many levels is one thing to write
    let mut worst: Vec<(&str, &Over, usize)> = Vec::new();
    for o in all {
        let duct = o.things.iter().any(|t| t.sort == Sort::Duct);
        let high = o.has.is_some_and(|h| h + 0.5 < o.needs);
        let ElementData::Space(s) = &p.elements[o.room].data else {
            continue;
        };
        if !duct || !high {
            continue;
        }
        match worst.iter_mut().find(|w| w.0 == s.usage) {
            Some(w) => {
                w.2 += 1;
                if o.needs > w.1.needs {
                    w.1 = o;
                }
            }
            None => worst.push((&s.usage, o, 1)),
        }
    }
    let of = |(_, o, n): &(&str, &Over, usize)| {
        let (file, line, col) = origins.get(o.room)?;
        let more = match n {
            1 => String::new(),
            n => format!(" (and {} more)", n - 1),
        };
        let deepest = (o.things.iter()).find(|t| t.sort != Sort::Beam && t.low == o.needs)?;
        let under = o.under.iter().find(|u| u.duct == deepest.name);
        let under = under.map_or(String::new(), |u| format!("goes under {} and ", u.what));
        let msg = format!(
            "{}: {} {under}needs {:.0} mm under the slab, its ceiling hangs {:.0}{more}",
            p.elements[o.room].id(),
            deepest.name,
            o.needs,
            o.has.unwrap_or_default(),
        );
        let hint = bimowl_pipes::cover(p, g, o.room, o.needs);
        Some(Diagnostic::warning(file, *line, *col, "W0599", msg).with_hint(&hint))
    };
    let mut out: Vec<Diagnostic> = worst.iter().filter_map(of).collect();
    // a border that found no place
    for ((e, it), (file, line, col)) in p.elements.iter().zip(&g.items).zip(origins) {
        let worn = p.worn(e).filter(|f| f.ceiling.is_some());
        let (ElementData::Space(s), Some(worn)) = (&e.data, worn) else {
            continue;
        };
        let made = it.parts.first().and_then(bimowl_geom::layers::border);
        let Some(b) = worn.border.filter(|_| made.is_none()) else {
            continue;
        };
        let msg = format!(
            "{}: no room for a border of {} mm in its ceiling, it has none",
            e.id(),
            b.width
        );
        let hint = format!(
            "make it narrower, or leave it out there: finish {} levels {} ceiling {} drop {}",
            s.usage,
            e.level,
            worn.ceiling.as_deref().unwrap_or("board"),
            worn.drop
        );
        let w = Diagnostic::warning(file, *line, *col, "W0600", msg);
        out.push(w.with_hint(&hint));
    }
    out
}

#[cfg(test)]
mod tests;
