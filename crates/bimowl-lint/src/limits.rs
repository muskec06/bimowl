// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! W0547: rooms, doors, stairs, railings, ramps and parking bays against the `rule` lines of the
//! model and its pack (docs/RULES.md). bimowl has no limits of its own for these.
//!
//! W0588: a room to live in that is too low on most of its floor.

use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, PEOPLE, Point2, Project, Rule};
use bimowl_geom::poly::{inside, shared};
use bimowl_geom::{Geometry, Prism, Profile};
use std::collections::BTreeMap;

pub(crate) type Warn<'a> = dyn FnMut(usize, &'static str, String, &str) + 'a;

/// Rounding is no fault: mm, and m² of a room.
const TOL: Mm = 1.0;
const TOL_AREA: f64 = 0.005;
/// Walls count between these heights over the floor.
const FOOT: Mm = 100.0;
const HEAD: Mm = 2000.0;

pub(crate) fn ring(s: &Prism) -> Vec<Point2> {
    match &s.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center: c, radius } => (0..24)
            .map(|i| {
                let (s, k) = (f64::from(i) * std::f64::consts::TAU / 24.0).sine_cosine();
                Point2::new(c.x + radius * k, c.y + radius * s)
            })
            .collect(),
    }
}

/// Distance of `q` from the edges of `ring`.
fn to_edges(q: Point2, ring: &[Point2]) -> Mm {
    let n = ring.len();
    let one = |i: usize| {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l = (dx * dx + dy * dy).max(1e-9);
        let t = (((q.x - a.x) * dx + (q.y - a.y) * dy) / l).clamp(0.0, 1.0);
        (q.x - a.x - dx * t).hypotenuse(q.y - a.y - dy * t)
    };
    (0..n).map(one).fold(f64::MAX, f64::min)
}

fn extent(v: &[Point2]) -> [Mm; 4] {
    let f = |g: fn(&Point2) -> Mm, h: fn(f64, f64) -> f64, s: f64| v.iter().map(g).fold(s, h);
    [
        f(|q| q.x, f64::min, f64::MAX),
        f(|q| q.y, f64::min, f64::MAX),
        f(|q| q.x, f64::max, f64::MIN),
        f(|q| q.y, f64::max, f64::MIN),
    ]
}

/// A room between the faces of what is built: m², and the widest circle that fits, which in a
/// rectangle is its narrow side.
fn net(room: &[Point2], built: &[Vec<Point2>]) -> (f64, Mm) {
    let e = extent(room);
    let near = |r: &&Vec<Point2>| {
        let x = extent(r);
        x[0] < e[2] && e[0] < x[2] && x[1] < e[3] && e[1] < x[3]
    };
    let built: Vec<&Vec<Point2>> = built.iter().filter(near).collect();
    let taken: f64 = built.iter().map(|r| shared(room, r)).sum();
    let area = (shared(room, room) - taken) / 1e6;
    let free = |q: Point2| {
        if !inside(q, room) || built.iter().any(|r| inside(q, r)) {
            return 0.0;
        }
        let walls = built.iter().map(|r| to_edges(q, r));
        walls.fold(to_edges(q, room), f64::min)
    };
    let mut step = ((e[2] - e[0]).min(e[3] - e[1]) / 12.0).max(50.0);
    let (nx, ny) = (
        ((e[2] - e[0]) / step) as usize,
        ((e[3] - e[1]) / step) as usize,
    );
    let mut best = (0.0, room[0]);
    for i in 0..=nx {
        for j in 0..=ny {
            let q = Point2::new(
                e[0] + (i as f64 + 0.5) * step,
                e[1] + (j as f64 + 0.5) * step,
            );
            let d = free(q);
            if d > best.0 {
                best = (d, q);
            }
        }
    }
    while step > 0.1 {
        let mut moved = false;
        for (x, y) in [
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (1.0, -1.0),
            (-1.0, -1.0),
        ] {
            let q = Point2::new(best.1.x + x * step, best.1.y + y * step);
            let d = free(q);
            if d > best.0 + 1e-6 {
                best = (d, q);
                moved = true;
            }
        }
        if !moved {
            step /= 2.0;
        }
    }
    (area, 2.0 * best.0)
}

/// The rule for a word: a line that names it goes before one for all.
fn rule<'a>(p: &'a Project, kind: Kind, measure: &str, word: &str) -> Option<&'a Rule> {
    let lines = || {
        let all = p.rules.iter();
        all.filter(|r| r.kind == kind && r.measure == measure)
    };
    let named = lines().find(|r| r.types.iter().any(|t| t == word));
    named.or_else(|| lines().find(|r| r.types.is_empty()))
}

/// What an element has against its rules: one message for each.
#[derive(Default)]
pub(crate) struct Found(BTreeMap<usize, Miss>);

#[derive(Default)]
struct Miss {
    who: String,
    what: Vec<String>,
    rules: Vec<String>,
    by: Vec<String>,
}

impl Found {
    /// Compares a value of element `i` with the rule for `word`; `who` says it in words.
    pub(crate) fn look(
        &mut self,
        p: &Project,
        i: usize,
        of: (Kind, &str, &str),
        v: (&str, f64),
        who: &str,
    ) {
        let (kind, measure, word) = of;
        let Some(r) = rule(p, kind, measure, word) else {
            return;
        };
        let (unit, tol) = match (kind, measure) {
            (_, "area") => (" m2", TOL_AREA),
            (_, "count" | "flight") => ("", 0.0),
            (_, "interval") => (" s", 0.05),
            (_, "peak") => (" %", 0.05),
            _ => (" mm", TOL),
        };
        let low = r.min.filter(|m| v.1 < m - tol).map(|m| format!("min {m}"));
        let limit = low.or_else(|| r.max.filter(|m| v.1 > m + tol).map(|m| format!("max {m}")));
        let Some(limit) = limit else { return };
        let is = match measure {
            "area" => format!("{:.2}", v.1),
            "interval" | "peak" => format!("{:.1}", v.1),
            _ => format!("{:.0}", v.1),
        };
        let kind = if kind == Kind::Space {
            "room".to_string()
        } else {
            kind.to_string()
        };
        let m = self.0.entry(i).or_default();
        m.who = who.to_string();
        m.what.push(format!("{} {is}{unit} ({limit})", v.0));
        m.rules
            .push(format!("rule {kind} {measure} {} …", &limit[..3]));
        let by = p.by(&format!("{kind} {measure}"), word);
        if !by.is_empty() && !m.by.contains(&by) {
            m.by.push(by);
        }
    }

    fn tell(self, warn: &mut Warn) {
        for (i, m) in self.0 {
            let msg = format!("{} misses its rules: {}", m.who, m.what.join(", "));
            let hint = format!(
                "change it, or write a line of your own: {}{}",
                m.rules.join(", "),
                m.by.join("")
            );
            warn(i, "W0547", msg, &hint);
        }
    }
}

pub(crate) fn limits(p: &Project, g: &Geometry, warn: &mut Warn) {
    if p.rules.iter().any(|r| r.kind == Kind::Space) {
        rooms(p, g, warn);
    }
    members(p, g, warn);
}

/// Level, home and use.
type Home<'a> = (&'a str, &'a str, &'a str);
/// A room, its net area and its narrow side.
type Measured = (usize, f64, Mm);

fn rooms(p: &Project, g: &Geometry, warn: &mut Warn) {
    let mut built: BTreeMap<&str, Vec<Vec<Point2>>> = BTreeMap::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        if !matches!(e.kind(), Kind::Wall | Kind::Column) {
            continue;
        }
        let z = p.level(&e.level).map_or(0.0, |l| l.elevation);
        let here = it
            .solids
            .iter()
            .filter(|s| s.z0 < z + HEAD && s.z1 > z + FOOT);
        built.entry(&e.level).or_default().extend(here.map(ring));
    }
    let none = Vec::new();
    let highs = bimowl_homes::highs(p, g, None);
    let mut found = Found::default();
    // rooms of one use in one home: names with the same words before the last dot
    let mut homes: BTreeMap<Home, Vec<Measured>> = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let rules = ["area", "width"].map(|m| rule(p, Kind::Space, m, &s.usage));
        let (Some(solid), false) = (g.items[i].solids.first(), s.massing) else {
            continue;
        };
        if rules == [None, None] {
            continue;
        }
        let (area, width) = net(&ring(solid), built.get(e.level.as_str()).unwrap_or(&none));
        // under a slope, what is high enough
        let area = highs.get(&i).copied().unwrap_or(area);
        let one = rules.iter().flatten().any(|r| r.one);
        let home = match one {
            true => bimowl_homes::home_of(&e.name, &s.usage).unwrap_or_default(),
            false => &e.name,
        };
        let key = (e.level.as_str(), home, s.usage.as_str());
        homes.entry(key).or_default().push((i, area, width));
    }
    for ((_, _, usage), all) in homes {
        // the largest is the one that counts
        let best = all
            .iter()
            .copied()
            .reduce(|a, b| if b.1 > a.1 { b } else { a });
        let Some((i, area, width)) = best else {
            continue;
        };
        let who = match all.len() {
            1 => p.elements[i].id().to_string(),
            n => format!("{}, the largest of {n},", p.elements[i].id()),
        };
        let what = match highs.contains_key(&i) {
            true => format!("net area over {:.2} m high", p.headroom(usage) / 1e3),
            false => "net area".to_string(),
        };
        found.look(p, i, (Kind::Space, "area", usage), (&what, area), &who);
        found.look(
            p,
            i,
            (Kind::Space, "width", usage),
            ("narrow side", width),
            &who,
        );
    }
    found.tell(warn);
    if p.rules
        .iter()
        .any(|r| r.kind == Kind::Space && r.measure == "way")
    {
        let mut found = Found::default();
        for w in crate::ways(p, g) {
            let (e, Some((far, _, to))) = (&p.elements[w.room], &w.far) else {
                continue;
            };
            let ElementData::Space(s) = &e.data else {
                continue;
            };
            let what = format!("way to {to}");
            let of = (Kind::Space, "way", s.usage.as_str());
            found.look(p, w.room, of, (&what, *far), &e.id().to_string());
        }
        found.tell(warn);
    }
}

/// W0588: a room to live in of which less than half is high enough under its slope: mostly a roof
/// on the floor of the rooms, not on a level of its own over their knee walls.
pub(crate) fn low(p: &Project, g: &Geometry, warn: &mut Warn) {
    let highs = bimowl_homes::highs(p, g, None);
    if highs.is_empty() {
        return;
    }
    let nets = bimowl_homes::nets(p, g, None);
    for (i, high) in highs {
        let (e, all) = (&p.elements[i], nets.get(&i).copied().unwrap_or(0.0));
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        if !LIVED.contains(&s.usage.as_str()) || high * 2.0 >= all {
            continue;
        }
        let msg = format!(
            "{} is over {:.2} m high on {high:.1} of its {all:.1} m2",
            e.id(),
            p.headroom(&s.usage) / 1e3
        );
        let hint = "the roof on a level of its own, 1000 or more over this floor, with knee walls under it; or a steeper `fall`";
        warn(i, "W0588", msg, hint);
    }
}

/// Uses of rooms people live or work in.
pub(crate) const LIVED: [&str; 7] = [
    "living", "bedroom", "child", "kitchen", "dining", "study", "office",
];

/// Doors, stairs, railings, ramps and parking rows; doors and railings once for each type.
fn members(p: &Project, g: &Geometry, warn: &mut Warn) {
    let kinds = [
        Kind::Door,
        Kind::Stair,
        Kind::Railing,
        Kind::Ramp,
        Kind::Parking,
    ];
    let mut found = Found::default();
    crate::lifts::cars(p, g, &mut found);
    crate::people::rules(p, g, &mut found);
    if !p.rules.iter().any(|r| kinds.contains(&r.kind)) {
        found.tell(warn);
        return;
    }
    // a door to get at the pipes is not one for people
    let to_pipes = |i: usize| {
        let Some(s) = g.items[i].solids.first() else {
            return false;
        };
        let e = extent(&ring(s));
        let q = Point2::new((e[0] + e[2]) / 2.0, (e[1] + e[3]) / 2.0);
        p.shafts.iter().filter(|x| !x.media.is_empty()).any(|x| {
            let r = x.outline(p);
            r.len() > 2 && (inside(q, &r) || to_edges(q, &r) < 300.0)
        })
    };
    let of_homes = |r: &Rule| r.kind == Kind::Stair && r.types.iter().any(|t| t == "home");
    let homes = match p.rules.iter().any(of_homes) {
        true => bimowl_homes::homes(p, g),
        false => Vec::new(),
    };
    // a house: every room but its stairs is one of the only home there is
    let sole = matches!(&homes[..], [h] if (p.elements.iter().enumerate()).all(|(i, e)| {
        let ElementData::Space(s) = &e.data else { return true };
        s.usage == "stair" || h.rooms.contains(&i) || h.open.contains(&i)
    }));
    // whether a stair stands in a room of a home
    let inner = |i: usize| {
        if sole {
            return true;
        }
        let Some(s) = g.items[i].solids.first() else {
            return false;
        };
        let e = extent(&ring(s));
        let q = Point2::new((e[0] + e[2]) / 2.0, (e[1] + e[3]) / 2.0);
        homes.iter().flat_map(|h| &h.rooms).any(|&r| {
            let room = g.items[r].solids.first();
            p.elements[r].level == p.elements[i].level && room.is_some_and(|s| inside(q, &ring(s)))
        })
    };
    let mut types: BTreeMap<(Kind, &str), (usize, usize)> = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        let word = match e.kind() == Kind::Stair && inner(i) {
            true => "home",
            false => "",
        };
        let mut look = |measure: &str, v: f64, what: &str| {
            found.look(
                p,
                i,
                (e.kind(), measure, word),
                (what, v),
                &e.id().to_string(),
            );
        };
        match &e.data {
            ElementData::Stair(s) => {
                let Some(c) = p.climb(&e.level, s) else {
                    continue;
                };
                let (rise, tread) = (c.riser, c.tread);
                look("width", s.width, "width");
                look("riser", rise, "riser");
                look("tread", tread, "tread");
                look("flight", c.flight() as f64, "risers without a landing");
                look("rise", c.flight() as f64 * rise, "height without a landing");
                look("step", 2.0 * rise + tread, "two risers and a tread");
                if let Some(x) = &s.back {
                    look("landing", x.landing, "landing");
                }
            }
            ElementData::Ramp(r) if r.people.is_some() => {
                let own = |r: &&Rule| r.kind == Kind::Ramp && r.measure == "width";
                let own = p.rules.iter().filter(own);
                if own.flat_map(|r| &r.types).any(|t| t == PEOPLE) {
                    let of = (Kind::Ramp, "width", PEOPLE);
                    found.look(p, i, of, ("width", r.width), &e.id().to_string());
                }
            }
            ElementData::Ramp(r) => look("width", r.width, "width"),
            ElementData::Parking(x) => {
                look("width", x.bay.0, "width of a bay");
                look("depth", x.bay.1, "depth of a bay");
            }
            ElementData::Door(d) if !p.hatch(e) && !to_pipes(i) => {
                types.entry((Kind::Door, &d.door_type)).or_insert((i, 0)).1 += 1;
            }
            ElementData::Railing(r) => {
                types
                    .entry((Kind::Railing, &r.railing_type))
                    .or_insert((i, 0))
                    .1 += 1;
            }
            _ => {}
        }
    }
    for ((kind, name), (i, n)) in types {
        let who = format!("{kind} type {name} ({n}, first {})", p.elements[i].id());
        if let (Kind::Door, Some(t)) = (kind, p.types.door.get(name)) {
            // the frame is on both sides and above
            let clear = (t.passage() - 2.0 * t.frame.width, t.height - t.frame.width);
            found.look(p, i, (kind, "width", name), ("clear width", clear.0), &who);
            found.look(
                p,
                i,
                (kind, "height", name),
                ("clear height", clear.1),
                &who,
            );
        }
        if let (Kind::Railing, Some(t)) = (kind, p.types.railing.get(name)) {
            found.look(p, i, (kind, "height", name), ("height", t.height), &who);
        }
    }
    found.tell(warn);
}
