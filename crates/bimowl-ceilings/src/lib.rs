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
use bimowl_core::model::{Along, ElementData, Kind, Mm, Point2, Project, Strip};
use bimowl_geom::layers::{Slabs, drop_at};
use bimowl_geom::{Geometry, Prism, Profile, poly::inside};
use bimowl_pipes::{Medium, Net, Part, parts_of};

/// Every so far one looks which room a run is over; and what is shorter is only a stub at a wall.
const EVERY: Mm = 50.0;
const STUB: Mm = 300.0;
/// Between two things that go over one another, and round a duct.
const GAP: Mm = 25.0;
/// The narrowest and the widest strip of ceiling worth writing.
const NARROW: Mm = 300.0;
const WIDE: Mm = 1200.0;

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
    /// A lower strip along one wall that would hide all but the beams.
    pub strip: Option<Strip>,
    /// How far the rest of the ceiling hangs beside that strip, where the room has none yet.
    pub field: Mm,
    /// Whether the ceiling has a lower border.
    pub edge: bool,
    /// What the room may lose, where a `rule room height` says how high it must be.
    pub may: Option<Mm>,
}

impl Over {
    /// Whether pipes or ducts nobody wrote a place for hang in it without a ceiling.
    pub fn bare(&self) -> bool {
        self.has.is_none() && self.found().next().is_some()
    }

    /// Whether the ceiling it has hides all but the beams.
    pub fn hidden(&self) -> bool {
        self.has.is_some_and(|h| h + 0.5 >= self.needs)
    }

    /// Whether a ceiling that hides it leaves the room too low.
    pub fn low(&self) -> bool {
        if self.edge && self.hidden() {
            return false;
        }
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
    /// Where the underside of the slab is that waste hangs from.
    slab: Mm,
}

impl Piece<'_> {
    /// What a ceiling needs that hides so much of a waste pipe round a place where its middle is that high.
    fn deep(&self, z: Mm, long: Mm) -> Mm {
        let falls = match long > 0.0 {
            true => bimowl_pipes::FALL * long / 2.0,
            false => 0.0,
        };
        bimowl_pipes::tens(self.slab - (z - self.half - falls)).max(0.0)
    }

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

/// The narrowest strip along one side of a room under which all of these lie: places, how far round them
/// and how deep. None where it would be wide, more than half of the room or hardly lower than the rest.
fn strip(
    clear: &[Point2],
    spots: &[Spot],
    holes: &[Vec<Point2>],
    needs: Mm,
    drop: Mm,
) -> Option<Strip> {
    if spots.is_empty() || needs < drop + 50.0 {
        return None;
    }
    let of = |side: Along| {
        let far = clear.iter().map(|q| side.far(*q));
        let (most, least) = far.fold((Mm::MIN, Mm::MAX), |m, v| (m.0.max(v), m.1.min(v)));
        // what the rest of the ceiling hides need not be in it
        let deep = spots.iter().filter(|s| s.2 > drop + 0.5);
        let inner = deep.map(|s| side.far(s.0) - s.1);
        let round = |v: Mm| ((v / 50.0 - 1e-6).ceil() * 50.0).max(NARROW);
        let mut wide = round(most - inner.fold(Mm::MAX, Mm::min));
        // a hole of the slab lies in it or beside it, not across its edge
        for _ in 0..holes.len() {
            for h in holes {
                let far = || h.iter().map(|q| most - side.far(*q));
                let (near, end) = (far().fold(Mm::MAX, Mm::min), far().fold(Mm::MIN, Mm::max));
                if near < wide + 1.0 && end > wide - 1.0 {
                    wide = round(end + 1.0);
                }
            }
        }
        (wide <= WIDE.min((most - least) / 2.0)).then_some((side, wide))
    };
    let all = Along::ALL.into_iter().filter_map(of);
    all.reduce(|a, b| if b.1 < a.1 { b } else { a })
}

/// A place under which something hangs, what is round it, and how deep that comes.
type Spot = (Point2, Mm, Mm);

/// Rooms with anything over them, in the order of the model.
pub fn over(p: &Project, g: &Geometry) -> Vec<Over> {
    over_of(p, g, &bimowl_pipes::water(p, g), &ways(p, g))
}

/// The same of nets and ways one has already.
pub fn over_of(p: &Project, g: &Geometry, nets: &[Net], w: &Ways) -> Vec<Over> {
    let slabs = Slabs::new(p, &g.items);
    // each pipe with how thick the slab is that it hangs from
    let mut waste: Vec<(Part, Mm)> = Vec::new();
    for n in nets.iter().filter(|n| n.medium == Medium::Waste) {
        for x in parts_of(p, std::slice::from_ref(n)) {
            let on = n.levels.iter().find(|l| l.level == x.level);
            if x.medium == Medium::Waste
                && let Some(deep) = on.map(|l| l.depth)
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
                slab: up - *deep,
            }));
        }
        let mut round: Vec<Piece> = Vec::new();
        for x in ducts.iter().filter(|x| x.level == level.name && !x.up) {
            round.extend(x.lines.iter().map(|[a, b]| Piece {
                name: &x.type_name,
                half: x.diameter / 2.0,
                a: *a,
                b: *b,
                slab: 0.0,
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
            let mut spots: Vec<Spot> = Vec::new();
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
                    let mut hits = false;
                    let mut round: Vec<Point2> = Vec::new();
                    for (j, a) in r.iter().enumerate() {
                        let one = Piece {
                            name: "",
                            half: 0.0,
                            a: (*a, 0.0),
                            b: (r[(j + 1) % r.len()], 0.0),
                            slab: 0.0,
                        };
                        let within: Vec<_> = one.places().filter(|x| inside(x.0, floor)).collect();
                        hits |= within.iter().map(|x| x.2).sum::<Mm>() > STUB;
                        round.extend(within.iter().map(|x| x.0));
                    }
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
                    if *sort == Sort::Run {
                        spots.extend(round.iter().map(|q| (*q, 0.0, low)));
                    }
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
                    let all = x.places().filter(|q| inside(q.0, floor));
                    let all: Vec<Spot> = all.map(|q| (q.0, x.half, x.deep(q.1, q.2))).collect();
                    let low = all.iter().map(|q| q.2).fold(0.0, Mm::max);
                    say(Sort::Waste, x.name, low, *long);
                    spots.extend(all);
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
                let all = x.places().filter(|q| inside(q.0, floor));
                spots.extend(all.map(|q| (q.0, x.half, low)));
            }
            if things.is_empty() {
                continue;
            }
            // the deepest first
            under.sort_by(|a, b| a.duct.cmp(&b.duct).then(b.deep.total_cmp(&a.deep)));
            things.sort_by(|a, b| (a.sort, &a.name).cmp(&(b.sort, &b.name)));
            let hides = things.iter().filter(|t| t.sort != Sort::Beam);
            let worn = p.worn(e).filter(|f| f.ceiling.is_some());
            let needs = hides.map(|t| t.low).fold(0.0, Mm::max);
            // the ceiling where things are, and whether it hides each of them
            let it = &g.items[i];
            let has = worn.map(|f| {
                let hangs = |s: &Spot| drop_at(f, it, s.0, s.1);
                let least = spots.iter().map(hangs).reduce(Mm::min).unwrap_or(f.drop);
                match spots.iter().all(|s| hangs(s) + 0.5 >= s.2) {
                    true => least.max(needs),
                    false => least,
                }
            });
            let clear = bimowl_geom::furniture::clear(p, &g.items, it);
            let holes = above.map_or(Vec::new(), |l| slabs.holes(l, floor));
            let may = bimowl_pipes::may(p, g, i);
            let beside = |drop: Mm| strip(&clear, &spots, &holes, needs, drop);
            let (mut field, mut edge) = (0.0, beside(worn.map_or(0.0, |f| f.drop)));
            // the rest may hang a little too, as far as the room can lose it
            if edge.is_none()
                && worn.is_none()
                && let Some(most) = may.filter(|m| *m + 0.5 < needs)
            {
                let steps = (5..).map(|k| f64::from(k) * 10.0);
                let mut steps = steps.take_while(|d| *d <= most + 0.5);
                if let Some((d, s)) = steps.find_map(|d| Some((d, beside(d)?))) {
                    (field, edge) = (d, Some(s));
                }
            }
            out.push(Over {
                room: i,
                high,
                needs,
                has,
                strip: edge,
                field,
                edge: worn.is_some_and(|f| f.border.is_some()),
                may,
                things,
                under,
            });
        }
    }
    // one line of `finish` is for all rooms of a use on a level: they need the same strip
    let same = |a: &Over, b: &Over| {
        let (x, y) = (&p.elements[a.room], &p.elements[b.room]);
        let of = |e: &bimowl_core::model::Element| match &e.data {
            ElementData::Space(s) => s.usage.clone(),
            _ => String::new(),
        };
        x.level == y.level && of(x) == of(y)
    };
    let alike = |a: &Over| {
        let mut others = out.iter().filter(|b| b.needs > 0.0 && same(a, b));
        others.all(|b| (b.strip, b.needs, b.field) == (a.strip, a.needs, a.field))
    };
    let alike: Vec<bool> = out.iter().map(alike).collect();
    for (o, alike) in out.iter_mut().zip(alike) {
        o.strip = o.strip.filter(|_| alike);
    }
    out
}

/// `drop 100 border west 1200 drop 220`: the ceiling that hides all but the beams, if the room can have one.
pub fn words(o: &Over) -> Option<String> {
    match o.strip {
        Some((side, wide)) => {
            let rest = match o.field > 0.0 {
                true => format!("drop {:.0} ", o.field),
                false => String::new(),
            };
            Some(format!(
                "{rest}border {} {wide:.0} drop {:.0}",
                side.word(),
                o.needs
            ))
        }
        None => (!o.low()).then(|| format!("drop {:.0}", o.needs)),
    }
}

/// The lines to write for rooms where something is seen, by the name of each.
pub fn lines(p: &Project, all: &[Over]) -> Vec<String> {
    let open = all
        .iter()
        .filter(|o| o.bare() || (o.has.is_some() && !o.hidden()));
    let one = |o: &Over| {
        let e = &p.elements[o.room];
        let worn = p.worn(e);
        let what = worn.and_then(|f| f.ceiling.as_deref()).unwrap_or("board");
        // beside a strip the rest stays as it is written
        let rest = worn.filter(|f| f.ceiling.is_some() && f.drop > 0.0 && o.strip.is_some());
        let rest = rest.map_or(String::new(), |f| format!("drop {:.0} ", f.drop));
        let words = words(o)?;
        Some(format!(
            "finish {} levels {} ceiling {what} {rest}{words}",
            e.name, e.level
        ))
    };
    open.filter_map(one).collect()
}

/// The drop that hides all over a room, for each that has something over it.
pub fn drops(all: &[Over]) -> bimowl_pipes::Drops {
    let of = |o: &Over| (o.room, (o.needs, o.strip));
    all.iter().map(of).collect()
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
        let high = o.has.is_some() && !o.hidden();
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
        let hint = bimowl_pipes::cover(p, g, o.room, o.needs, o.strip);
        Some(Diagnostic::warning(file, *line, *col, "W0599", msg).with_hint(&hint))
    };
    let mut out: Vec<Diagnostic> = worst.iter().filter_map(of).collect();
    // a border that found no place
    let all = p.elements.iter().zip(&g.items).zip(origins);
    for (i, ((e, it), (file, line, col))) in all.enumerate() {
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
        let sloped = !it.loft.is_empty();
        let other = bimowl_geom::layers::other_width(p, &g.items, i, &b);
        let hint = match other.filter(|_| !sloped) {
            Some(w) if w > b.width => {
                format!(
                    "{w:.0} wide it fits: a hole of the slab, as that of a shaft, lies across its edge; or "
                )
            }
            Some(w) => format!("{w:.0} wide it fits; or "),
            None => String::new(),
        };
        let hint = format!(
            "{hint}leave it out there: finish {} levels {} ceiling {} drop {}",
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
