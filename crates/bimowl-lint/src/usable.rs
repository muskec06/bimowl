// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Whether a room can be used as it is built and furnished.
//!
//! - W0541 a piece stands in a wall, a column, a stair or another piece, or reaches out of its room
//! - W0542 a door leaf opens against a piece, a column, a stair or another leaf, or one stands
//!   before the door
//! - W0543 a way through a room narrower than one walks: to a door, a piece or a window
//! - W0544 too little room in front of a piece to use it, or behind a chair to pull it out
//! - W0595 a piece under a slope at which one cannot stand up or sit
//!
//! Ways are looked for on a raster in the plan of one room. In doubt it stays quiet: rooms whose
//! doors no way connects at all are left to W0539, and widths count to about half a cell.
//! The lengths are habits of planning, not the law of any place; a `rule` replaces them.

use bimowl_core::math::Exact;
mod advice;
mod stairs;
mod trial;

pub use trial::{Gap, Trial};

use crate::{free, overlap};
use bimowl_core::model::{
    ElementData, Kind, Mm, OpeningHost, PiecePlace, PieceType, Point2, Project,
};
use bimowl_geom::doors::{Leaf, leaves};
use bimowl_geom::furniture::{self, Frame};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Prism, Profile};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How far a piece has to move, along its wall or off it, to be clear of `of`: `: 120 too far`.
fn deep(f: &Frame, core: &[Point2], of: &[Point2]) -> String {
    let least = |way: Point2| {
        let along = |r: &[Point2]| {
            let each = r.iter().map(|q| q.x * way.x + q.y * way.y);
            each.fold((Mm::MAX, Mm::MIN), |(a, b), v| (a.min(v), b.max(v)))
        };
        let ((a, b), (c, d)) = (along(core), along(of));
        (b - c).min(d - a) + SKIN
    };
    let by = least(f.right()).min(least(f.front));
    format!(", by {:.0} mm", by.ceil())
}

/// Free width to walk (mm): along a corridor 36 in, the walkway of the NKBA kitchen planning
/// guidelines; elsewhere what one person needs, bimowl's own guess.
const CORRIDOR: Mm = 900.0;
const WALK: Mm = 600.0;
/// A narrow office chair (mm).
const SLIM: Mm = 520.0;
/// Free before a door (mm), to step through it; what stands further off is for the ways (W0543).
const STEP: Mm = 300.0;
/// Free part of a door between pieces (mm), of a narrower door nearly all; beside a column, which
/// nobody moves, `WALK` does.
const PASS: Mm = 800.0;
/// Less than this is no way at all (mm).
const SLIT: Mm = 100.0;
/// Raster (mm), wider in a room with more than `CELLS` of them.
const CELL: Mm = 50.0;
const CELLS: f64 = 60_000.0;
/// How far a window or its handle can be from where one stands (mm), over a desk or a sofa.
const ARM: Mm = 1000.0;
/// Bodies count between these heights over the floor.
const FOOT: Mm = 100.0;
const HEAD: Mm = 1800.0;
/// Smaller holes are for pipes, in a corner behind something (mm).
const WELL: Mm = 800.0;
/// Who sits under a slope needs so much over the floor (mm).
const SITS: Mm = 1300.0;
/// Leaves whose sweeps meet by no more than this at every edge are never open together (mm).
const MEET: Mm = 100.0;
/// Pieces may touch, and a round wall is made of chords (mm).
const SKIN: Mm = 5.0;

type Warn<'a> = dyn FnMut(usize, &'static str, String, &str) + 'a;

/// Free depth a piece needs before it (behind a chair) unless a `rule piece front` says so.
fn front(shape: &str) -> Mm {
    match shape {
        // a walkway (NKBA: 36 in, and 42 in for one cook at work)
        "kitchen" | "corner-kitchen" => 900.0,
        // IRC R307.1: 21 in before a toilet and a lavatory; the same before bath and shower
        "toilet" | "basin" | "bath" | "shower" => 530.0,
        // NKBA: 32 in from the edge of the table to the wall behind a seat; the chair takes 570
        "chair" | "office-chair" => 240.0,
        // its door or what hangs in it, bimowl's own guess
        "wardrobe" | "open-wardrobe" => 500.0,
        // to kneel and load it, bimowl's own guess
        "washer" => 700.0,
        _ => 0.0,
    }
}

/// Takes no floor, so nothing stands in it and one walks by.
fn flat(shape: &str) -> bool {
    PieceType::built_in(shape).is_some_and(|t| t.flat())
}

/// A wall nearer than this to a shaft is one round it.
const BOX: Mm = 250.0;

/// Something that stands on the floor.
struct Body {
    of: usize,
    ring: Vec<Point2>,
}

struct Stands {
    at: usize,
    shape: &'static str,
    frame: Frame,
    ring: Vec<Point2>,
}

impl Hole {
    /// Half its width.
    fn wide(&self) -> Mm {
        let c = Point2::new(-self.across.y, self.across.x);
        let u = |q: &Point2| ((q.x - self.middle.x) * c.x + (q.y - self.middle.y) * c.y).abs();
        self.ring.iter().map(u).fold(0.0, Mm::max)
    }

    /// What is just before it on both sides, `out` deep, between two places along it.
    fn strip(&self, out: Mm, (from, to): (Mm, Mm)) -> Vec<Point2> {
        let c = Point2::new(-self.across.y, self.across.x);
        let at = |u: Mm, v: Mm| go(go(self.middle, c, u), self.across, v);
        let out = self.half + out;
        vec![at(from, -out), at(to, -out), at(to, out), at(from, out)]
    }
}

fn ring(s: &Prism) -> Vec<Point2> {
    match &s.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, radius } => (0..24)
            .map(|i| f64::from(i) * std::f64::consts::PI / 12.0)
            .map(|t| Point2::new(center.x + radius * t.cosine(), center.y + radius * t.sine()))
            .collect(),
    }
}

fn rect(f: &Frame, x: (Mm, Mm), y: (Mm, Mm)) -> Vec<Point2> {
    vec![
        f.at(x.0, y.0),
        f.at(x.1, y.0),
        f.at(x.1, y.1),
        f.at(x.0, y.1),
    ]
}

fn go(p: Point2, d: Point2, l: Mm) -> Point2 {
    Point2::new(p.x + d.x * l, p.y + d.y * l)
}

fn dist(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).hypotenuse(a.y - b.y)
}

/// Distance of `q` from the segment `a`-`b`.
fn off(q: Point2, a: Point2, b: Point2) -> Mm {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l = dx * dx + dy * dy;
    let t = ((q.x - a.x) * dx + (q.y - a.y) * dy) / l.max(1e-9);
    dist(q, go(a, Point2::new(dx, dy), t.clamp(0.0, 1.0)))
}

fn beside(q: Point2, ring: &[Point2]) -> Mm {
    if inside(q, ring) {
        return 0.0;
    }
    let edge = (0..ring.len()).map(|i| off(q, ring[i], ring[(i + 1) % ring.len()]));
    edge.fold(Mm::MAX, Mm::min)
}

fn extent(ring: &[Point2]) -> [Mm; 4] {
    let first = [Mm::MAX, Mm::MAX, Mm::MIN, Mm::MIN];
    ring.iter().fold(first, |e, q| {
        [e[0].min(q.x), e[1].min(q.y), e[2].max(q.x), e[3].max(q.y)]
    })
}

fn near(a: &[Mm; 4], b: &[Mm; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// A door, a window or an opening to walk through.
#[derive(Clone)]
struct Hole {
    of: usize,
    ring: Vec<Point2>,
    middle: Point2,
    /// Square to its wall.
    across: Point2,
    /// Half the wall.
    half: Mm,
    way: bool,
}

/// What stands on one level.
struct Level {
    z: Mm,
    /// Walls without their doors, and columns.
    built: Vec<Body>,
    /// Flights: a piece may not stand there.
    stairs: Vec<Body>,
    /// Flights over one's head, and how high over the floor: the leaf of a door may be higher.
    high: Vec<(Body, Mm)>,
    holes: Vec<Hole>,
    pieces: Vec<Stands>,
    /// Shafts that stand in a room, by their place in `Project::shafts`.
    shafts: Vec<(usize, Vec<Point2>)>,
}

pub(crate) fn usable(p: &Project, g: &Geometry, warn: &mut Warn) {
    if free(p) {
        return;
    }
    let mut placed: BTreeMap<&str, Vec<Stands>> = BTreeMap::new();
    for (at, f) in furniture::frames(p, &g.items) {
        let e = &p.elements[at];
        let shape = e.type_name().and_then(|n| p.types.piece(n));
        if let (Ok(frame), Some(t)) = (f, shape) {
            placed.entry(e.level.as_str()).or_default().push(Stands {
                at,
                shape: t.shape,
                ring: furniture::outline(t.shape, &frame, 0.0),
                frame,
            });
        }
    }
    let mut rooms: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        if matches!(&e.data, ElementData::Space(s) if !s.massing) && !g.items[i].solids.is_empty() {
            rooms.entry(e.level.as_str()).or_default().push(i);
        }
    }
    stairs::steep(p, warn);
    let mut good = Good::new();
    // what was found out for a room does for the same room on other storeys
    let mut known: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    for l in &p.levels {
        let name = l.name.as_str();
        let pieces = placed.remove(name).unwrap_or_default();
        let on = level(p, g, name, l.elevation, pieces);
        stairs::ends(p, g, &on, name, warn);
        stairs::glass(p, &on, warn);
        let Some(rooms) = rooms.get(name) else {
            swings(p, g, &on, warn);
            continue;
        };
        let mut said: Vec<Said> = Vec::new();
        let mut keep = |i: usize, code: &'static str, msg: String, hint: &str| {
            said.push((i, code, msg, hint.to_string()));
        };
        let warn_all: &mut Warn = &mut keep;
        swings(p, g, &on, warn_all);
        let wrong = stands(p, g, &on, warn_all);
        fronts(p, &on, &wrong, warn_all);
        heights(p, g, &on, &wrong, warn_all);
        for i in rooms {
            let floor = ring(&g.items[*i].solids[0]);
            let parts = |j: &&usize| {
                let r = ring(&g.items[**j].solids[0]);
                let n = r.len() as f64;
                let sum = |f: fn(&Point2) -> Mm| r.iter().map(f).sum::<Mm>() / n;
                *j != i && inside(Point2::new(sum(|q| q.x), sum(|q| q.y)), &floor)
            };
            // a flat with rooms in it is looked at room by room
            let whole = rooms.iter().find(parts).is_none();
            ways(p, &on, *i, &floor, whole, Tell::All(warn_all), &mut good);
        }
        place(p, g, rooms, &mut said, &mut known);
        for (i, code, msg, hint) in said {
            warn(i, code, msg, &hint);
        }
    }
}

/// A warning held back: its element, code, message and hint.
type Said = (usize, &'static str, String, String);

/// Rooms of a model that places are looked for in: it takes a while, and one mends a few at a time.
const LOOKED_AT: usize = 3;

/// Says in the hints where a piece would do.
fn place<'a>(
    p: &'a Project,
    g: &Geometry,
    rooms: &[usize],
    said: &mut [Said],
    known: &mut BTreeMap<&'a str, Vec<(String, String)>>,
) {
    let of: Vec<Vec<usize>> = (said.iter()).map(|s| advice::named(p, s.0, &s.2)).collect();
    for room in rooms {
        let e = &p.elements[*room];
        let here =
            |i: &usize| matches!(&p.elements[*i].data, ElementData::Piece(x) if x.room == e.name);
        let told: Vec<usize> = of.iter().flatten().copied().filter(|i| here(i)).collect();
        if told.is_empty() {
            continue;
        }
        if !known.contains_key(e.name.as_str()) {
            if known.len() == LOOKED_AT {
                continue;
            }
            let v = advice::advice(p, g, *room, &told).into_iter();
            let v = v.map(|(i, text)| (p.elements[i].name.clone(), text));
            known.insert(&e.name, v.collect());
        }
        // told once, at what is written first
        let mine = (0..said.len()).filter(|k| of[*k].iter().any(here));
        let Some(first) = mine.min_by_key(|k| said[*k].0) else {
            continue;
        };
        let all: Vec<String> = (known[e.name.as_str()].iter())
            .map(|(name, text)| {
                let own = name.strip_prefix(&e.name).unwrap_or(name);
                let own = own.trim_start_matches('.');
                match text.split(' ').next() == Some(own) {
                    true => format!("`{text}`"),
                    false => format!("`{text} as {own}`"),
                }
            })
            .collect();
        if !all.is_empty() {
            said[first].3 = format!("the room is fine with {}", all.join(" and "));
        }
    }
}

/// Shafts in the corner of a room; one with a room of its own has a door that may open into it.
fn shafts(p: &Project, g: &Geometry, name: &str) -> Vec<(usize, Vec<Point2>)> {
    let on = p.shafts.iter().enumerate();
    let on = on.filter(|(_, s)| !s.media.is_empty() && s.levels.iter().any(|l| l == name));
    let area = |r: &[Point2]| {
        let [x0, y0, x1, y1] = extent(r);
        (x1 - x0) * (y1 - y0)
    };
    let mut out = Vec::new();
    for (i, s) in on {
        let r = s.outline(p);
        let [x0, y0, x1, y1] = extent(&r);
        let c = Point2::new(f64::midpoint(x0, x1), f64::midpoint(y0, y1));
        let mut rooms = p.numbered_on(name).filter(|(_, e)| e.kind() == Kind::Space);
        let within = |of: usize| {
            let mut all = g.items[of].solids.iter().map(ring);
            all.any(|room| inside(c, &room) && area(&r) < area(&room) / 3.0)
        };
        if r.len() > 2 && rooms.any(|(k, _)| within(k)) {
            out.push((i, r));
        }
    }
    out
}

fn level(p: &Project, g: &Geometry, name: &str, z: Mm, pieces: Vec<Stands>) -> Level {
    let mut on = Level {
        z,
        built: Vec::new(),
        stairs: Vec::new(),
        high: Vec::new(),
        holes: Vec::new(),
        pieces,
        shafts: shafts(p, g, name),
    };
    let stops = |s: &&Prism| s.z0 < z + HEAD && s.z1 > z + FOOT;
    let here = || p.numbered_on(name);
    let mut walls = BTreeMap::new();
    for (i, e) in here() {
        let solids = g.items[i].solids.iter().filter(stops);
        match &e.data {
            ElementData::Column(_) => {
                on.built.extend(solids.map(|s| Body {
                    of: i,
                    ring: ring(s),
                }));
            }
            ElementData::Stair(_) => {
                let body = |s| Body {
                    of: i,
                    ring: ring(s),
                };
                on.stairs.extend(solids.map(body));
                let high = g.items[i].solids.iter().filter(|s| s.z0 >= z + HEAD);
                on.high.extend(high.map(|s| (body(s), s.z0 - z)));
            }
            ElementData::Wall(w) => {
                let Some(line) = p.wall_track(&w.path) else {
                    continue;
                };
                walls.insert(e.name.as_str(), (line, crate::width(p, i) / 2.0));
                let along = |r: &[Point2]| {
                    let u = r.iter().map(|q| line.local(*q).0);
                    u.fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(x), b.max(x)))
                };
                let open = |s: &&Prism| s.z0 <= z + 300.0 && s.z1 >= z + HEAD;
                let mut gaps: Vec<(Mm, Mm)> = (g.items[i].voids.iter().filter(open))
                    .map(|s| along(&ring(s)))
                    .collect();
                gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
                let half = crate::width(p, i) / 2.0;
                for s in solids {
                    let (mut from, end) = along(&ring(s));
                    for (a, b) in gaps.iter().chain([&(end, end)]) {
                        if a - from > 1.0 {
                            // a round wall in steps
                            let n = match line.arc.is_some() {
                                true => ((a - from) / 300.0).ceil().max(1.0) as usize,
                                false => 1,
                            };
                            let at = |k: usize, v: Mm| {
                                line.at(from + (a - from) * k as f64 / n as f64, v).0
                            };
                            for k in 0..n {
                                on.built.push(Body {
                                    of: i,
                                    ring: vec![
                                        at(k, -half),
                                        at(k + 1, -half),
                                        at(k + 1, half),
                                        at(k, half),
                                    ],
                                });
                            }
                        }
                        from = from.max(*b);
                    }
                }
            }
            _ => {}
        }
    }
    for (i, e) in here() {
        let (host, window) = match &e.data {
            ElementData::Door(d) => (&d.wall, false),
            ElementData::Window(w) => (&w.wall, true),
            ElementData::Opening(o) => match &o.host {
                OpeningHost::Wall { wall, .. } => (wall, false),
                OpeningHost::Slab { .. } => continue,
            },
            _ => continue,
        };
        let (Some((line, half)), Some(s)) = (walls.get(host.as_str()), g.items[i].solids.first())
        else {
            continue;
        };
        let way = !window && s.z0 <= z + 300.0 && s.z1 >= z + HEAD;
        if !way && !window {
            continue;
        }
        let ring = ring(s);
        let u = ring.iter().map(|q| line.local(*q).0);
        let (a, b) = u.fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(x), b.max(x)));
        let middle = line.at((a + b) / 2.0, 0.0).0;
        let next = line.at((a + b) / 2.0, 1.0).0;
        on.holes.push(Hole {
            of: i,
            ring,
            middle,
            across: Point2::new(next.x - middle.x, next.y - middle.y),
            half: *half,
            way,
        });
    }
    let shafts = std::mem::take(&mut on.shafts);
    on.shafts = shafts.into_iter().filter(|s| !boxed(&on, &s.1)).collect();
    on
}

/// Whether a shaft has walls on all four sides: a door in one of them is its hatch.
fn boxed(on: &Level, r: &[Point2]) -> bool {
    let [x0, y0, x1, y1] = extent(r);
    let (cx, cy) = (f64::midpoint(x0, x1), f64::midpoint(y0, y1));
    let side = |[x0, y0, x1, y1]: [Mm; 4]| {
        let r = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| Point2::new(x, y));
        let built = on.built.iter().map(|b| &b.ring);
        let mut all = built.chain(on.holes.iter().map(|h| &h.ring));
        all.any(|b| near(&extent(&r), &extent(b)) && overlap(&r, b))
    };
    side([x0 - BOX, cy - 20.0, x0, cy + 20.0])
        && side([x1, cy - 20.0, x1 + BOX, cy + 20.0])
        && side([cx - 20.0, y0 - BOX, cx + 20.0, y0])
        && side([cx - 20.0, y1, cx + 20.0, y1 + BOX])
}

/// How low the slope of its room comes over a piece; `None`: no slope there.
fn slope(p: &Project, g: &Geometry, x: &Stands, core: &[Point2]) -> Option<Mm> {
    let ElementData::Piece(piece) = &p.elements[x.at].data else {
        return None;
    };
    let mut here = p.numbered_on(&p.elements[x.at].level);
    let room = here.find(|(_, e)| e.kind() == Kind::Space && e.name == piece.room)?;
    let loft = &g.items[room.0].loft;
    // two faces meet at a ridge, where both say the same
    let over = |q: &Point2| {
        let all = loft.iter().filter(|f| inside(*q, &f.ring));
        all.map(|f| f.top(*q)).reduce(Mm::max)
    };
    core.iter().filter_map(over).reduce(Mm::min)
}

impl Level {
    /// Whether something built is behind the middle of a piece, or a tall piece it is fixed to.
    fn backed(&self, x: &Stands) -> bool {
        // from just behind it to beyond a coat or a layer of air
        let at = |d: Mm| x.frame.at(0.0, -d);
        let wall = |q: Point2| {
            let built = self.built.iter().chain(&self.stairs).map(|b| &b.ring);
            let mut all = built.chain(self.holes.iter().map(|h| &h.ring));
            all.any(|r| {
                near(&extent(&[q, go(q, Point2::new(1.0, 1.0), 1.0)]), &extent(r)) && inside(q, r)
            })
        };
        let tall = |q: Point2| {
            let others = self.pieces.iter().filter(|y| y.at != x.at);
            let mut tall = others.filter(|y| matches!(y.shape, "panel" | "wardrobe" | "shelf"));
            tall.any(|y| inside(q, &y.ring))
        };
        [20.0, 80.0, 160.0, 240.0]
            .into_iter()
            .any(|d| wall(at(d)) || tall(at(d)))
    }

    /// Whether nothing built stands in the `deep` strip before a piece.
    fn open_before(&self, f: &Frame, deep: Mm) -> bool {
        let w = f.width / 2.0 - SKIN;
        let (a, b) = (f.depth + SKIN, f.depth + deep);
        let strip = [f.at(-w, a), f.at(w, a), f.at(w, b), f.at(-w, b)];
        let me = extent(&strip);
        let mut all = self.built.iter().chain(&self.stairs);
        !all.any(|x| near(&me, &extent(&x.ring)) && overlap(&strip, &x.ring))
    }
}

/// What is fixed to a wall and carries itself on nothing else.
fn hangs(shape: &str) -> bool {
    matches!(
        shape,
        "panel" | "art" | "mirror" | "radiator" | "boiler" | "fuseboard" | "meter" | "cooler"
    )
}

/// W0541: pieces in something, or beyond their room; and which these are. W0642: what hangs on nothing.
fn stands(p: &Project, g: &Geometry, on: &Level, warn: &mut Warn) -> Vec<usize> {
    let mut wrong = Vec::new();
    let id = |i: usize| p.elements[i].id();
    let holes = match on.pieces.first() {
        Some(x) => holes(p, g, &p.elements[x.at].level),
        None => Vec::new(),
    };
    for (k, x) in on.pieces.iter().enumerate() {
        let core = furniture::outline(x.shape, &x.frame, SKIN);
        let me = extent(&core);
        let hits = |r: &[Point2]| near(&me, &extent(r)) && overlap(&core, r);
        let body = &g.items[x.at].solids[0];
        let tall = |of: usize| {
            let solids = &g.items[of].solids;
            solids
                .iter()
                .any(|s| s.z0 < body.z1 - SKIN && s.z1 > on.z + SKIN)
        };
        let before = wrong.len();
        let built = on.built.iter().chain(&on.stairs);
        // what is under a flight may stand there if it is low
        let mut hit = built.filter(|b| tall(b.of) && hits(&b.ring));
        if let Some(b) = hit.next() {
            wrong.push(x.at);
            let by = deep(&x.frame, &core, &b.ring);
            let msg = format!("{} stands in {}{by}", id(x.at), id(b.of));
            let hint =
                "`from <side> <mm>` moves it along its wall, `gap <mm>` off it; or a smaller type";
            warn(x.at, "W0541", msg, hint);
        }
        let shaft = on.shafts.iter().find(|s| !flat(x.shape) && hits(&s.1));
        if let Some((s, _)) = shaft.filter(|_| wrong.len() == before) {
            wrong.push(x.at);
            let msg = format!("{} stands in shaft {}", id(x.at), p.shafts[*s].name);
            let hint = "`from <side> <mm>` moves it along its wall, or another place for the shaft";
            warn(x.at, "W0541", msg, hint);
        }
        let over = holes.iter().find(|h| !flat(x.shape) && hits(&h.1));
        if let Some((slab, _)) = over.filter(|_| wrong.len() == before) {
            wrong.push(x.at);
            let msg = format!("{} is over a hole in {}", id(x.at), id(*slab));
            let hint = "a wall with floor before it";
            warn(x.at, "W0541", msg, hint);
        }
        let low = (!flat(x.shape) && body.z0 < on.z + 300.0).then(|| slope(p, g, x, &core));
        if let Some(low) = low.flatten().filter(|z| *z < body.z1 - 10.0) {
            wrong.push(x.at);
            let msg = format!(
                "{} is {:.0} high and the slope over it only {:.0}",
                id(x.at),
                body.z1 - on.z,
                low - on.z
            );
            let hint = "where the room is higher, or a lower type of its own";
            warn(x.at, "W0541", msg, hint);
        }
        if hangs(x.shape) && !on.backed(x) {
            let msg = format!("{} hangs where there is no wall", id(x.at));
            let hint = "a side of the room with a wall: `on <side> from <end> <mm>`";
            warn(x.at, "W0642", msg, hint);
        }
        if matches!(x.shape, "panel" | "art" | "mirror") {
            // what is fixed to a wall must leave its doors and windows free
            let behind = |h: &&Hole| {
                let s = &g.items[h.of].solids[0];
                s.z0 < body.z1 - SKIN
                    && s.z1 > body.z0 + SKIN
                    && overlap(&x.ring, &h.strip(60.0, (-h.wide(), h.wide())))
            };
            if let Some(h) = on.holes.iter().find(behind) {
                let msg = format!("{} covers {}", id(x.at), id(h.of));
                let hint =
                    "another wall, or `on <side> from <end> <mm>` with a type of its own size";
                warn(x.at, "W0541", msg, hint);
            }
        }
        if flat(x.shape) {
            continue;
        }
        for y in on.pieces[..k].iter().filter(|y| !flat(y.shape)) {
            if hits(&y.ring) {
                wrong.extend([x.at, y.at]);
                let by = deep(&x.frame, &core, &y.ring);
                let msg = format!("{} stands in {}{by}", id(x.at), id(y.at));
                let hint = "put one of them by another wall, or place it by the other (`beside`, `before`)";
                warn(x.at, "W0541", msg, hint);
            }
        }
        let ElementData::Piece(piece) = &p.elements[x.at].data else {
            continue;
        };
        let level = &p.elements[x.at].level;
        let mut here = p.numbered_on(level);
        let room = here.find(|(_, e)| e.kind() == Kind::Space && e.name == piece.room);
        let floor = room
            .map(|r| r.0)
            .and_then(|r| g.items[r].solids.first())
            .map(ring);
        let over = floor.map_or(0.0, |f| {
            let edge = |q: Point2| (0..f.len()).map(move |i| (q, i));
            let out = core.iter().filter(|q| !inside(**q, &f));
            let far = out.map(|q| {
                edge(*q)
                    .map(|(q, i)| off(q, f[i], f[(i + 1) % f.len()]))
                    .fold(Mm::MAX, Mm::min)
            });
            far.fold(0.0, |a, b| Mm::max(a, b + SKIN))
        });
        if wrong.len() == before && over > 0.0 {
            let msg = format!(
                "{} reaches out of {}, by {over:.0} mm",
                id(x.at),
                piece.room
            );
            warn(
                x.at,
                "W0541",
                msg,
                "a smaller type, or another wall; what goes by it moves with it",
            );
        }
    }
    wrong
}

/// Holes in the floors of a level that are wide enough to fall through, as over a stair.
fn holes(p: &Project, g: &Geometry, name: &str) -> Vec<(usize, Vec<Point2>)> {
    let slabs = p.numbered_on(name).filter(|(_, e)| e.kind() == Kind::Slab);
    let wide = |h: &[Point2]| {
        let [x0, y0, x1, y1] = extent(h);
        (x1 - x0).min(y1 - y0) >= WELL
    };
    let all = slabs.flat_map(|(i, _)| {
        g.items[i].solids.iter().flat_map(move |s| {
            let holes = match &s.profile {
                Profile::Polygon { holes, .. } => holes.as_slice(),
                Profile::Circle { .. } => &[],
            };
            holes.iter().map(move |h| (i, h.clone()))
        })
    });
    all.filter(|x| wide(&x.1)).collect()
}

/// The wells in the floors of a level by which one goes down a stair, with that stair.
fn wells(p: &Project, g: &Geometry, name: &str) -> Vec<(usize, Vec<Point2>)> {
    let down = p.elements.iter().enumerate().filter_map(|(i, e)| {
        let ElementData::Stair(s) = &e.data else {
            return None;
        };
        let c = (s.to_level == name).then(|| p.climb(&e.level, s))??;
        Some((i, c.walk))
    });
    let down: Vec<(usize, Vec<Point2>)> = down.collect();
    if down.is_empty() {
        return Vec::new();
    }
    let slabs = p.numbered_on(name).filter(|(_, e)| e.kind() == Kind::Slab);
    let holes = slabs
        .flat_map(|(i, _)| &g.items[i].solids)
        .flat_map(|s| match &s.profile {
            Profile::Polygon { holes, .. } => holes.as_slice(),
            Profile::Circle { .. } => &[],
        });
    holes
        .filter_map(|h| {
            let of = down.iter().find(|(_, w)| w.iter().any(|q| inside(*q, h)))?;
            Some((of.0, h.clone()))
        })
        .collect()
}

/// W0542: doors that hit something, or that one cannot walk through.
fn swings(p: &Project, g: &Geometry, on: &Level, warn: &mut Warn) {
    let turned: Vec<Vec<Leaf>> = (on.holes.iter())
        .map(|h| match &p.elements[h.of].data {
            ElementData::Door(d) => leaves(&p.types, d, &g.items[h.of]),
            _ => Vec::new(),
        })
        .collect();
    let wells = match on.holes.first() {
        Some(h) => wells(p, g, &p.elements[h.of].level),
        None => return,
    };
    for (k, h) in on.holes.iter().enumerate() {
        let door = p.elements[h.of].kind() == Kind::Door;
        if !door && !h.way {
            continue;
        }
        // of two doors the second one is named
        let Some(bad) = against(p, g, on, &wells, (h, &turned[k]), (&turned, 0..k)) else {
            continue;
        };
        let id = |i: usize| p.elements[i].id();
        let msg = match bad {
            Bad::Opens(of) => format!("{} opens against {}", id(h.of), id(of)),
            Bad::Stands(of) => format!("{} stands in the way of {}", id(of), id(h.of)),
            Bad::Shaft(s) => format!("{} opens against shaft {}", id(h.of), p.shafts[s].name),
            Bad::Down(of) => format!("{} opens over the way down {}", id(h.of), id(of)),
        };
        let piece = match bad {
            Bad::Opens(of) | Bad::Stands(of) | Bad::Down(of) => Some(of),
            Bad::Shaft(_) => None,
        };
        let piece = piece.filter(|of| p.elements[*of].kind() == Kind::Piece);
        let free = |h: &Hole, l: &[Leaf]| {
            let rest = (&turned[..], 0..on.holes.len());
            against(p, g, on, &wells, (h, l), rest).is_none()
        };
        let hint = match better(p, g, on, (h, &turned[k]), free) {
            Some(words) => format!("the door is free {words}"),
            None if piece.is_some() => "move the door (`at <mm>`) or what stands in its way".into(),
            None if matches!(bad, Bad::Shaft(_)) => {
                "move the door (`at <mm>`) or the shaft, or a larger room".into()
            }
            None => {
                "move the door (`at <mm>`), or let it open to the other side: `into <room>`".into()
            }
        };
        // the piece is what one moves, if it is one
        warn(piece.unwrap_or(h.of), "W0542", msg, &hint);
    }
}

/// What is wrong with a door, by the element or the shaft it is wrong with.
enum Bad {
    Opens(usize),
    Stands(usize),
    Shaft(usize),
    Down(usize),
}

/// What the leaves of a door meet, or what stands before it. `rest`: the leaves of all doors and
/// those of them it may meet.
fn against(
    p: &Project,
    g: &Geometry,
    on: &Level,
    wells: &[(usize, Vec<Point2>)],
    (h, own): (&Hole, &[Leaf]),
    (turned, rest): (&[Vec<Leaf>], std::ops::Range<usize>),
) -> Option<Bad> {
    let door = p.elements[h.of].kind() == Kind::Door;
    let columns = on
        .built
        .iter()
        .filter(|b| p.elements[b.of].kind() == Kind::Column);
    // what one cannot move: columns, and steps or a landing lower than one's head
    let columns = columns.chain(&on.stairs).map(|b| (b.of, &b.ring));
    let pieces = on.pieces.iter().filter(|x| door && !flat(x.shape));
    // only what its leaves or a step through it can reach
    let w = 2.0 * h.wide() + h.half + STEP;
    let (m, w) = (h.middle, w.max(2.0 * STEP));
    let zone = [m.x - w, m.y - w, m.x + w, m.y + w];
    let all: Vec<_> = (columns.chain(pieces.map(|x| (x.at, &x.ring))))
        .filter(|b| near(&zone, &extent(b.1)))
        .collect();
    let hit = |r: &[Point2], columns: bool| {
        let me = extent(r);
        let column = |of: usize| p.elements[of].kind() != Kind::Piece;
        let mut all = all.iter().filter(|b| columns || !column(b.0));
        all.find(|(_, b)| near(&me, &extent(b)) && overlap(r, b))
            .map(|b| b.0)
    };
    let tall = g.items[h.of].solids.iter().fold(on.z, |a, s| a.max(s.z1)) - on.z;
    let under = |r: &[Point2]| {
        let mut low = on.high.iter().filter(|x| x.1 < tall - SKIN);
        low.find(|x| overlap(r, &x.0.ring)).map(|x| x.0.of)
    };
    let leaf = |l: &Leaf| {
        let r = l.sweep(20.0);
        hit(&r, true).or_else(|| under(&r))
    };
    let swing = own.iter().find_map(leaf);
    let other = || {
        let mut rest = on.holes[rest.clone()].iter().zip(&turned[rest]);
        let meet = |a: &Leaf, b: &Leaf| overlap(&a.sweep(MEET), &b.sweep(MEET));
        rest.find(|(o, l)| o.of != h.of && own.iter().any(|a| l.iter().any(|b| meet(a, b))))
            .map(|(o, _)| o.of)
    };
    // what leaves no part of it free that is wide enough
    let blocked = |pass: Mm, columns: bool| {
        let w = h.wide();
        let need = pass.min(2.0 * w - SLIT);
        let n = ((2.0 * w - need) / CELL).ceil() as usize;
        let from = |k: usize| -w + (2.0 * w - need) * k as f64 / n as f64;
        let part = |k: usize| h.strip(STEP, (from(k), from(k) + need));
        (0..=n)
            .map(|k| hit(&part(k), columns))
            .reduce(Option::and)
            .flatten()
    };
    let over = || {
        let r: Vec<_> = own.iter().map(|l| l.sweep(MEET)).collect();
        let mut all = wells.iter();
        all.find(|w| r.iter().any(|r| overlap(r, &w.1)))
            .map(|w| w.0)
    };
    let shaft = || {
        let r: Vec<_> = own.iter().map(|l| l.sweep(20.0)).collect();
        let mut all = on.shafts.iter();
        all.find(|s| r.iter().any(|r| overlap(r, &s.1)))
            .map(|s| s.0)
    };
    (swing.or_else(other).map(Bad::Opens))
        .or_else(|| {
            let of = blocked(PASS, false).or_else(|| blocked(WALK - CELL / 2.0, true));
            of.map(Bad::Stands)
        })
        .or_else(|| shaft().map(Bad::Shaft))
        .or_else(|| over().map(Bad::Down))
}

/// How far a door is moved in search of a place for it (mm), and in what steps.
const MOVED: Mm = 800.0;
const MOVE: Mm = 100.0;

/// What one may write for a door of one leaf so that it is `free`, the least change first: the
/// other jamb, a place nearby in its wall, the other side.
fn better(
    p: &Project,
    g: &Geometry,
    on: &Level,
    (h, leaves): (&Hole, &[Leaf]),
    free: impl Fn(&Hole, &[Leaf]) -> bool,
) -> Option<String> {
    let [l] = leaves else {
        return None;
    };
    let ElementData::Door(d) = &p.elements[h.of].data else {
        return None;
    };
    let level = &p.elements[h.of].level;
    let jamb = |l: &Leaf| Leaf {
        hinge: go(l.hinge, l.shut, l.width),
        shut: Point2::new(-l.shut.x, -l.shut.y),
        ..*l
    };
    let side = |l: &Leaf| Leaf {
        hinge: go(l.hinge, l.open, -2.0 * h.half),
        open: Point2::new(-l.open.x, -l.open.y),
        ..*l
    };
    // the jamb a leaf hangs on is the one it does not lie towards
    let hinge = |l: &Leaf| format!("`hinge {}`", towards(Point2::new(-l.shut.x, -l.shut.y)));
    if free(h, &[jamb(l)]) {
        return Some(format!("with {}", hinge(&jamb(l))));
    }
    let (host, w) = p.numbered_on(level).find_map(|(i, e)| match &e.data {
        ElementData::Wall(w) if e.name == d.wall => Some((i, w)),
        _ => None,
    })?;
    let line = p.wall_track(&w.path)?;
    let moved = |s: Mm| {
        let to = |q: Point2| go(q, l.shut, s);
        let x = Hole {
            ring: h.ring.iter().map(|q| to(*q)).collect(),
            middle: to(h.middle),
            ..h.clone()
        };
        let u = x.ring.iter().map(|q| line.local(*q).0);
        let (a, b) = u.fold((Mm::MAX, Mm::MIN), |(a, b), x| (a.min(x), b.max(x)));
        let stays = line.arc.is_none() && a >= 0.0 && b <= line.length();
        let reach = x.strip(STEP, (-x.wide(), x.wide()));
        let mut walls = on.built.iter().filter(|b| b.of != host);
        let mut holes = on.holes.iter().filter(|o| o.of != h.of);
        let clear =
            !walls.any(|b| overlap(&b.ring, &reach)) && !holes.any(|o| overlap(&o.ring, &x.ring));
        (stays && clear).then_some(x)
    };
    let over = side(l);
    let q = go(h.middle, over.open, h.half + STEP);
    let room = p.numbered_on(level).find(|(i, e)| {
        matches!(&e.data, ElementData::Space(s) if !s.massing)
            && (g.items[*i].solids.first()).is_some_and(|s| inside(q, &ring(s)))
    });
    let to = room.map(|r| &r.1.name);
    // the other side first, if that is no hall: a door keeps the place somebody gave it
    let other = |room: &str| {
        if free(h, &[over]) {
            return Some(format!("with `into {room}`"));
        }
        let both = jamb(&over);
        free(h, &[both]).then(|| format!("with `into {room}` and {}", hinge(&both)))
    };
    let ways = ["hall", "corridor", "lobby", "landing"];
    let hall = |e: &bimowl_core::model::Element| matches!(&e.data, ElementData::Space(s) if ways.contains(&s.usage.as_str()));
    if let Some(words) = room.filter(|r| !hall(r.1)).and_then(|r| other(&r.1.name)) {
        return Some(words);
    }

    for k in 1..=(MOVED / MOVE) as i32 {
        for s in [f64::from(k) * MOVE, -f64::from(k) * MOVE] {
            let here = Leaf {
                hinge: go(l.hinge, l.shut, s),
                ..*l
            };
            if moved(s).is_some_and(|x| free(&x, &[here])) {
                let to = Point2::new(l.shut.x * s, l.shut.y * s);
                return Some(format!("{:.0} mm further {}", s.abs(), towards(to)));
            }
        }
    }
    other(to?)
}

/// The side a direction goes to most.
fn towards(d: Point2) -> &'static str {
    match (d.x.abs() > d.y.abs(), d.x > 0.0, d.y > 0.0) {
        (true, true, _) => "east",
        (true, false, _) => "west",
        (false, _, true) => "north",
        (false, _, false) => "south",
    }
}

/// Where one is who uses a piece, from the middle of its back, and how much height that needs:
/// to stand 1800 and to sit 1300 mm, bimowl's own guess. One of the places is enough.
fn users(shape: &str, f: &Frame) -> (Vec<Point2>, Mm) {
    let before = |d: Mm| vec![f.at(0.0, f.depth + d)];
    match shape {
        // one gets up on one side of it
        "bed" => {
            let x = f.width / 2.0 + STEP;
            let y = f.depth * 0.6;
            (
                vec![f.at(-x, y), f.at(x, y), f.at(0.0, f.depth + STEP)],
                HEAD,
            )
        }
        "wardrobe" | "open-wardrobe" | "toilet" | "basin" | "kitchen" | "corner-kitchen"
        | "washer" => (before(STEP), HEAD),
        "shower" => (vec![f.at(0.0, f.depth / 2.0)], HEAD),
        "chair" | "office-chair" | "sofa" | "armchair" | "bench" => {
            (vec![f.at(0.0, f.depth / 2.0)], SITS)
        }
        _ => (Vec::new(), 0.0),
    }
}

/// W0595: pieces under a slope where one cannot stand up or sit at them.
fn heights(p: &Project, g: &Geometry, on: &Level, wrong: &[usize], warn: &mut Warn) {
    for x in on.pieces.iter().filter(|x| !wrong.contains(&x.at)) {
        let ElementData::Piece(piece) = &p.elements[x.at].data else {
            continue;
        };
        let mut here = p.numbered_on(&p.elements[x.at].level);
        let room = here.find(|(_, e)| e.kind() == Kind::Space && e.name == piece.room);
        let Some(room) = room.map(|r| &g.items[r.0]).filter(|r| !r.loft.is_empty()) else {
            continue;
        };
        let (at, need) = users(x.shape, &x.frame);
        let free = at.iter().filter_map(|q| room.over(*q)).reduce(Mm::max);
        let Some(free) = free.map(|z| z - on.z).filter(|z| *z < need - 10.0) else {
            continue;
        };
        let msg = format!(
            "{} is too low under the slope to {}: {free:.0} mm, min {need:.0}",
            p.elements[x.at].id(),
            if need < HEAD {
                "sit there"
            } else {
                "stand at it"
            }
        );
        let hint =
            "by a wall where the room is higher, or turned so that one stands on its high side";
        warn(x.at, "W0595", msg, hint);
    }
}

/// W0544: no room to use a piece.
fn fronts(p: &Project, on: &Level, wrong: &[usize], warn: &mut Warn) {
    // what stands in something is told once
    for x in on.pieces.iter().filter(|x| !wrong.contains(&x.at)) {
        let ElementData::Piece(piece) = &p.elements[x.at].data else {
            continue;
        };
        let rule = |of: &dyn Fn(&[String]) -> bool| {
            let mut all =
                (p.rules.iter()).filter(|r| r.kind == Kind::Piece && r.measure == "front");
            all.find(|r| of(&r.types)).and_then(|r| r.min)
        };
        let named = rule(&|t| t.contains(&piece.piece_type))
            .or_else(|| rule(&|t| t.iter().any(|t| t == x.shape)));
        let usual = front(x.shape);
        let all = || rule(&|t| t.is_empty()).filter(|_| usual > 0.0);
        let need = named.or_else(all).unwrap_or(usual);
        // a chair is pulled out from what it stands at
        let chair = matches!(x.shape, "chair" | "office-chair");
        let frame = furniture::open(x.shape, &x.frame);
        let sits = matches!(
            piece.place,
            PiecePlace::Before { .. }
                | PiecePlace::Beside { .. }
                | PiecePlace::Around { .. }
                | PiecePlace::Across { .. }
        );
        if need <= SKIN || chair && !sits {
            continue;
        }
        let w = (frame.width / 2.0 - 50.0).max(20.0);
        // one gets into a bath anywhere along it; the others are used over their whole width
        let part = if x.shape == "bath" {
            (WALK / 2.0).min(w)
        } else {
            w
        };
        let n = ((w - part) / 50.0).ceil() as usize;
        let strip = |k: usize, l: Mm| {
            let mid = (part - w) + (w - part) * 2.0 * k as f64 / n.max(1) as f64;
            let across = (mid - part, mid + part);
            match chair {
                true => rect(&frame, across, (-l, -SKIN)),
                false => rect(&frame, across, (frame.depth + SKIN, frame.depth + l)),
            }
        };
        let me = extent(&[strip(0, need), strip(n, need)].concat());
        let built = on.built.iter().map(|b| (b.of, &b.ring));
        let loose = |y: &&Stands| {
            y.at != x.at
                && !flat(y.shape)
                && (chair || !matches!(y.shape, "chair" | "office-chair"))
        };
        let pieces = on.pieces.iter().filter(loose).map(|y| (y.at, &y.ring));
        let close: Vec<_> = built
            .chain(pieces)
            .filter(|(_, r)| near(&me, &extent(r)))
            .collect();
        let hit = |l: Mm| {
            let at = |k: usize| {
                let strip = strip(k, l);
                close.iter().find(|(_, r)| overlap(&strip, r)).map(|b| b.0)
            };
            // what is in the way everywhere, or nothing
            (0..=n).map(at).reduce(Option::and).flatten()
        };
        if hit(need - 1.0).is_none() {
            continue;
        }
        let steps = (1..).map(|k| f64::from(k) * 10.0).take_while(|l| *l < need);
        let (free, of) = steps
            .map(|l| (l - 10.0, hit(l)))
            .find_map(|(l, of)| Some((l, of?)))
            .unwrap_or((need - 10.0, hit(need - 1.0).unwrap_or(x.at)));
        let msg = format!(
            "{} has {free:.0} mm free {} it, min {need:.0}: {} is there",
            p.elements[x.at].id(),
            if chair { "behind" } else { "before" },
            p.elements[of].id()
        );
        let hint = format!(
            "move one of them; your own depth: rule piece front min <mm> for {}",
            x.shape
        );
        warn(x.at, "W0544", msg, &hint);
    }
}

/// The plan of a room, with the distance of every cell from what stops one.
struct Plan {
    x: Mm,
    y: Mm,
    cell: Mm,
    nx: usize,
    ny: usize,
    /// Up to half the width asked for; negative in a shut door.
    free: Vec<Mm>,
}

impl Plan {
    fn of(floor: &[Point2], bodies: &[&[Point2]], shut: &[&[Point2]], reach: Mm) -> Plan {
        let e = extent(floor);
        // a little of what is beyond its open sides
        let m = 2.0 * reach;
        let (w, d) = (e[2] - e[0] + 2.0 * m, e[3] - e[1] + 2.0 * m);
        let cell = CELL.max((w * d / CELLS).sqrt());
        let (nx, ny) = ((w / cell).ceil() as usize, (d / cell).ceil() as usize);
        let mut r = Plan {
            x: e[0] - m,
            y: e[1] - m,
            cell,
            nx,
            ny,
            free: vec![reach + cell; nx * ny],
        };
        for b in bodies {
            for c in r.around(b, reach) {
                r.free[c] = r.free[c].min(beside(r.at(c), b));
            }
        }
        for b in shut {
            for c in r.around(b, 0.0) {
                if inside(r.at(c), b) {
                    r.free[c] = -Mm::MAX;
                }
            }
        }
        r
    }

    fn at(&self, c: usize) -> Point2 {
        let (i, j) = (c % self.nx, c / self.nx);
        Point2::new(
            self.x + (i as f64 + 0.5) * self.cell,
            self.y + (j as f64 + 0.5) * self.cell,
        )
    }

    /// Cells in the rectangle round a ring, `m` wider on each side.
    fn around(&self, ring: &[Point2], m: Mm) -> Vec<usize> {
        let e = extent(ring);
        let i = |v: Mm, o: Mm, n: usize| (((v - o) / self.cell).max(0.0) as usize).min(n);
        let (i0, i1) = (
            i(e[0] - m, self.x, self.nx),
            i(e[2] + m + self.cell, self.x, self.nx),
        );
        let (j0, j1) = (
            i(e[1] - m, self.y, self.ny),
            i(e[3] + m + self.cell, self.y, self.ny),
        );
        (j0..j1)
            .flat_map(|j| (i0..i1).map(move |i| j * self.nx + i))
            .collect()
    }

    /// Which cells hang together for someone `w` wide: numbers from 1.
    fn parts(&self, w: Mm) -> Vec<u32> {
        let ok = |c: usize| self.free[c] >= w / 2.0 - self.cell / 2.0 && self.free[c] > 0.0;
        let mut of = vec![0; self.free.len()];
        let (mut n, mut todo) = (0, VecDeque::new());
        for s in 0..of.len() {
            if of[s] != 0 || !ok(s) {
                continue;
            }
            n += 1;
            of[s] = n;
            todo.push_back(s);
            while let Some(c) = todo.pop_front() {
                let (i, j) = (c % self.nx, c / self.nx);
                let next = [
                    (i > 0).then(|| c - 1),
                    (i + 1 < self.nx).then(|| c + 1),
                    (j > 0).then(|| c - self.nx),
                    (j + 1 < self.ny).then(|| c + self.nx),
                ];
                for t in next.into_iter().flatten() {
                    if of[t] == 0 && ok(t) {
                        of[t] = n;
                        todo.push_back(t);
                    }
                }
            }
        }
        of
    }
}

/// Where one wants to get to: a place in front of it, or all round a piece.
struct Goal {
    of: usize,
    door: bool,
    ring: Vec<Point2>,
    /// How far from it one may stand, over half the width of the way.
    arm: Mm,
}

impl Goal {
    /// The parts of the plan it is reached from.
    fn from(&self, plan: &Plan, parts: &[u32], floor: &[Point2], w: Mm) -> Vec<u32> {
        let far = self.arm + w / 2.0;
        let cells = plan.around(&self.ring, far).into_iter();
        let mut out: Vec<u32> = cells
            .filter(|c| parts[*c] != 0)
            .filter(|c| beside(plan.at(*c), &self.ring) <= far && inside(plan.at(*c), floor))
            .map(|c| parts[c])
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// How much to say about a room with narrow ways.
enum Tell<'a, 'b> {
    All(&'a mut Warn<'b>),
    /// Only what one cannot get to, which is quick.
    Lost(&'a mut Vec<usize>),
}

/// Rooms with good ways, by all that decides it.
type Good = BTreeSet<Vec<u64>>;

/// W0543: ways in a room between its doors, its pieces and its windows.
fn ways(
    p: &Project,
    on: &Level,
    room: usize,
    floor: &[Point2],
    whole: bool,
    tell: Tell,
    good: &mut Good,
) {
    let e = &p.elements[room];
    let ElementData::Space(space) = &e.data else {
        return;
    };
    let own =
        |x: &&Stands| matches!(&p.elements[x.at].data, ElementData::Piece(y) if y.room == e.name);
    let mine: Vec<&Stands> = on.pieces.iter().filter(own).collect();
    let mut goals = Vec::new();
    for h in &on.holes {
        for s in [-1.0, 1.0] {
            let face = go(h.middle, h.across, s * (h.half + 60.0));
            if inside(face, floor) && !inside(go(h.middle, h.across, -s * (h.half + 60.0)), floor) {
                let across = Point2::new(-h.across.y, h.across.x);
                let at = go(h.middle, h.across, s * h.half);
                goals.push(Goal {
                    of: h.of,
                    door: h.way,
                    ring: vec![go(at, across, -100.0), go(at, across, 100.0)],
                    arm: if h.way { 300.0 } else { ARM },
                });
            }
        }
    }
    let doors = goals.iter().filter(|g| g.door).count();
    if mine.is_empty() && (doors < 2 || !whole) {
        return;
    }
    goals.retain(|g| g.door || !mine.is_empty());
    for x in &mine {
        let frame = furniture::open(x.shape, &x.frame);
        let (w, d) = (frame.width / 2.0, frame.depth);
        // one opens these from the front; to the others one may come from any side
        let ring = match x.shape {
            "coffee-table" | "nightstand" | "round-table" | "floor-lamp" | "plant" | "planter"
            | "radiator" => {
                continue;
            }
            s if flat(s) => continue,
            "kitchen" | "corner-kitchen" | "wardrobe" | "open-wardrobe" | "shelf" | "lowboard"
            | "washer" | "boiler" | "air-unit" | "tank" | "manifold" | "toilet" | "basin"
            | "shower" => {
                vec![frame.at(-w, d), frame.at(w, d)]
            }
            _ => x.ring.clone(),
        };
        goals.push(Goal {
            of: x.at,
            door: false,
            ring,
            arm: 150.0,
        });
    }
    let usual = match space.usage.as_str() {
        "corridor" | "hallway" => CORRIDOR,
        _ => WALK,
    };
    let need = p.services.passage(&space.usage).unwrap_or(usual);
    // everything near enough to stand in a way
    let mut zone = extent(floor);
    for (k, v) in zone.iter_mut().enumerate() {
        *v += if k < 2 { -2.0 * need } else { 2.0 * need };
    }
    let close = |r: &[Point2]| near(&zone, &extent(r));
    let built = on.built.iter().filter(|b| close(&b.ring));
    let pieces = on
        .pieces
        .iter()
        .filter(|x| !flat(x.shape) && close(&x.ring));
    let bodies: Vec<(usize, &[Point2])> = built
        .map(|b| (b.of, b.ring.as_slice()))
        .chain(pieces.map(|x| (x.at, x.ring.as_slice())))
        .collect();
    let ways = on.holes.iter().filter(|h| h.way && close(&h.ring));
    let shut: Vec<&[Point2]> = ways.map(|h| h.ring.as_slice()).collect();
    // a layout must not count on what a neighbour leaves free beyond an open side
    let own_floor = matches!(tell, Tell::Lost(_));
    let plan = |without: Option<usize>| {
        let left = bodies.iter().filter(|b| Some(b.0) != without);
        let left: Vec<&[Point2]> = left.map(|b| b.1).collect();
        let mut plan = Plan::of(floor, &left, &shut, need / 2.0);
        if own_floor {
            for c in 0..plan.free.len() {
                let q = plan.at(c);
                let edge = (0..floor.len()).map(|i| off(q, floor[i], floor[(i + 1) % floor.len()]));
                let own = match inside(q, floor) {
                    true => edge.fold(Mm::MAX, Mm::min),
                    false => 0.0,
                };
                plan.free[c] = plan.free[c].min(own);
            }
        }
        plan
    };
    // the same room on another storey was good: its plan is worked out once
    let mut key = vec![need.to_bits()];
    if let Tell::All(..) = &tell {
        let outline = |key: &mut Vec<u64>, r: &[Point2]| {
            key.push(r.len() as u64);
            key.extend(r.iter().flat_map(|q| [q.x.to_bits(), q.y.to_bits()]));
        };
        outline(&mut key, floor);
        for rings in [bodies.iter().map(|b| b.1).collect(), shut.clone()] {
            key.push(rings.len() as u64);
            rings.iter().for_each(|r| outline(&mut key, r));
        }
        for g in &goals {
            key.extend([u64::from(g.door), g.arm.to_bits()]);
            outline(&mut key, &g.ring);
        }
        if good.contains(&key) {
            return;
        }
    }
    let full = plan(None);
    let reached = |plan: &Plan, w: Mm| {
        let parts = plan.parts(w);
        let from = goals.iter().map(|g| g.from(plan, &parts, floor, w));
        from.collect::<Vec<Vec<u32>>>()
    };
    let at_need = reached(&full, need);
    // most doors, then most of the rest: that is where people are
    let mut votes: BTreeMap<u32, usize> = BTreeMap::new();
    for (g, parts) in goals.iter().zip(&at_need) {
        for k in parts {
            *votes.entry(*k).or_default() += if g.door { 1000 } else { 1 };
        }
    }
    let best = votes
        .iter()
        .max_by_key(|(k, n)| (**n, std::cmp::Reverse(**k)));
    let main = best.map_or(0, |b| *b.0);
    let home = at_need.iter().position(|v| v.contains(&main));
    let lost: Vec<usize> = (0..goals.len())
        .filter(|i| !at_need[*i].contains(&main))
        .collect();
    if lost.is_empty() {
        good.insert(key);
        return;
    }
    let warn = match tell {
        Tell::All(warn) => warn,
        Tell::Lost(out) => {
            out.extend(lost.iter().map(|i| goals[*i].of));
            return;
        }
    };
    let meets = |r: &[Vec<u32>], i: usize| match home {
        Some(h) => r[i].iter().any(|k| r[h].contains(k)),
        None => !r[i].is_empty(),
    };
    // the widest that gets through to each
    let steps = ((need - SLIT) / 50.0).floor() as usize;
    let tries: Vec<(Mm, Vec<Vec<u32>>)> = (1..=steps)
        .map(|k| need - 50.0 * k as f64)
        .map(|w| (w, reached(&full, w)))
        .collect();
    let mut loose: Vec<usize> = bodies.iter().map(|b| b.0).collect();
    loose.retain(|i| p.elements[*i].kind() != Kind::Wall);
    loose.dedup();
    let without: Vec<(usize, Vec<Vec<u32>>)> = loose
        .into_iter()
        .map(|i| (i, reached(&plan(Some(i)), need)))
        .collect();
    // one line for each thing that narrows the way
    let mut found: BTreeMap<(Option<usize>, u32), Vec<usize>> = BTreeMap::new();
    for i in lost {
        let width = tries.iter().find(|t| meets(&t.1, i)).map(|t| t.0);
        // doors no way connects are walls' business
        if goals[i].door && width.is_none() {
            continue;
        }
        let of = |x: &&(usize, Vec<Vec<u32>>)| x.0 != goals[i].of && meets(&x.1, i);
        let by = without.iter().find(of).map(|x| x.0);
        found
            .entry((by, width.unwrap_or(0.0) as u32))
            .or_default()
            .push(i);
    }
    // what has a name first: the rest may go with it
    let (none, named): (Vec<_>, Vec<_>) = found.into_iter().partition(|f| f.0.0.is_none());
    for ((by, width), to) in named.into_iter().chain(none) {
        let id = |i: usize| p.elements[i].id();
        let first = goals[to[0]].of;
        let more = match to.len() - 1 {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        let way = match width {
            0 => "is shut off".to_string(),
            w => format!("is about {w} mm wide"),
        };
        let what = by.map_or(String::new(), |b| format!(" at {}", id(b)));
        let msg = format!(
            "the way in {} to {}{more} {way}{what}, min {need:.0}",
            id(room),
            id(first)
        );
        // where the author can do something about it
        let at = by.filter(|b| p.elements[*b].kind() == Kind::Piece);
        let t = at.and_then(|b| p.types.piece(p.elements[b].type_name()?));
        let less = need - f64::from(width);
        let what = match t {
            // one narrower seat in each of two rows is often enough
            Some(t)
                if t.shape == "office-chair"
                    && t.depth > SLIM + 20.0
                    && less <= 2.0 * (t.depth - SLIM) =>
            {
                format!(
                    "a narrower chair: type piece SLIM shape office-chair size {SLIM:.0}x{SLIM:.0}; or move it"
                )
            }
            Some(_) if width > 0 => {
                format!("move it about {less:.0} mm (`from <side> <mm>`, `gap <mm>`)")
            }
            _ => "move what stands in it".to_string(),
        };
        let hint = format!(
            "{what}, or widen the room; your own width: rule room passage min <mm> for {}{}",
            space.usage,
            p.by("room passage", &space.usage)
        );
        let at = at.unwrap_or(if goals[to[0]].door { room } else { first });
        warn(at, "W0543", msg, &hint);
    }
}
