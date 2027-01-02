// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-lint: geometric lint. Finds model mistakes that resolve fine but are wrong as a
//! building, as warnings located on the statement that made the element, merged across
//! levels `(×N)` like resolver diagnostics. Pre-sizing hints only, no engineering (D-009).
//!
//! - W0501 collinear walls overlap
//! - W0502 wall end touches no wall and no column
//! - W0503 door, window or opening reaches past the end of its (joined) wall
//! - W0505 spaces overlap (a room inside a flat, a space of another usage, is fine)
//! - W0528 something stands in a shaft, W0529 no way into it on a storey
//! - W0506 stair has no slab opening on the level it climbs to
//! - W0507 element lies outside the grid (more than 1 m beyond its outer axes)
//! - W0508 railing has no floor under it
//! - W0509 balcony has no door to it
//! - W0557 balcony behind doors without glass, from a room without another window to that side or a skylight
//! - W0559 skylight over a ridge, a hip or the edge of its roof
//! - W0560 column above the highest level that carries nothing
//! - W0561 two doors, windows or openings of a wall that overlap
//! - W0562 and W0563 stairs and rooms one gets to only through somebody's room (`rooms`)
//! - W0564 hole in the highest roof with nothing round it
//! - W0571 and W0572 doors and edges one falls from (`falls`)
//! - W0573 no way from the street to a door (`street`)
//! - W0574 window that begins lower than what is fitted before it (`fit`)
//! - W0584 door, window or opening higher than its wall there, W0585 wall through a roof, W0586 dormer window under the roof,
//!   W0587 landing across a window (`fit`), W0588 room mostly too low under a slope (`limits`)
//! - W0510 element reaches beyond the plot (`site ground`)
//! - W0644 the lowest floor hangs over the ground (`site ground … at`)
//! - W0511 camera stands inside something or outside its room
//! - W0643 high furniture stands right before a camera
//! - W0635 trees or hedges hide the building in a shot
//! - W0636 hedges and fences leave no way in from a street
//! - W0512 shot does not show the building
//! - W0513 sun below the horizon in a shot
//! - W0514 tree grows into the building
//!
//! - W0520 ramp steeper than its rule
//! - W0626 ramp for cars that breaks too sharply at its ends
//! - W0521 too little height above a ramp: a slab without a void, or a beam
//! - W0522 parking aisle narrower than its row asks for
//! - W0523 parking row without a bay
//! - W0525 window or door that the roof over its wall cuts off
//! - W0526 ceiling below the head of a door or window, or above the underside of a beam
//! - W0527 outer glass wall that stops short of the slab or beam above it
//! - W0536 to W0538 columns, beams, walls and the ground that do not fit (`fit`)
//! - W0539 room that cannot be entered (`access`)
//! - W0540 piece of furniture that has no place in its room
//! - W0541 to W0544 rooms that cannot be used as they are furnished or built (`usable`)
//!
//! W0504 and W0515 to W0519, the load path and pre-sizing, are in bimowl-structure.

use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{
    Arc, Edge, Element, ElementData, Kind, Mm, Mood, Opening, OpeningHost, Point2, Project,
    Section, Shaft, Track, WALKED,
};
use bimowl_geom::joins::moved;
use bimowl_geom::poly::{covers, inside};
use bimowl_geom::{Geometry, Prism, Profile, Slope, furniture, outward, parking, shots};
use std::collections::BTreeMap;
use std::collections::{HashMap, HashSet};

/// A ramp is steep above this (per cent), and low under less than this (mm), unless a `rule`
/// says otherwise.
/// Where a slope changes by more, the belly of a car touches: 120 mm of air under 2700 mm between its
/// axles are 4 x 120 / 2700 = 17.8 %. Only on ramps as wide as a car needs.
const KINK: f64 = 17.8;
const LANE: Mm = 2200.0;
const MAX_SLOPE: f64 = 15.0;
const HEADROOM: Mm = 2100.0;
/// The same over the steps of a stair.
const OVER_STEPS: Mm = 2000.0;
/// Narrowest aisle a car turns from into a bay square to it, a rule of thumb (`rule parking aisle`).
const AISLE: Mm = 5000.0;

/// How far beside a railing its floor may end (mm).
const BESIDE: Mm = 100.0;

/// Glass lower than this (mm) is a parapet or a screen, not a wall up to the slab.
const SCREEN: Mm = 1800.0;
/// A joint, not a gap (mm).
const GAP: Mm = 30.0;

/// Distances under this (mm) count as touching.
const TOUCH: Mm = 1.0;
/// How far an element may reach beyond the outer grid axes (mm).
const GRID_MARGIN: Mm = 1000.0;

/// More than a slab and what lies on it (mm).
const SLAB: Mm = 700.0;
/// A shaft for media no wider than this is the casing of one stack.
const CASING: Mm = 500.0;

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

fn dot(a: Point2, b: Point2) -> f64 {
    a.x * b.x + a.y * b.y
}

fn cross(a: Point2, b: Point2) -> f64 {
    a.x * b.y - a.y * b.x
}

fn len(a: Point2) -> f64 {
    a.x.hypotenuse(a.y)
}

/// Two segments cross at a point strictly inside both.
fn proper_cross(a: Point2, b: Point2, c: Point2, d: Point2) -> bool {
    let (r, s) = (sub(b, a), sub(d, c));
    let den = cross(r, s);
    // along each other but for a rounding: the shorter one leaves the other by a hair only
    if den.abs() <= TOUCH * len(r).max(len(s)) {
        return false;
    }
    let t = cross(sub(c, a), s) / den;
    let u = cross(sub(c, a), r) / den;
    let (et, eu) = (TOUCH / len(r).max(1e-9), TOUCH / len(s).max(1e-9));
    t > et && t < 1.0 - et && u > eu && u < 1.0 - eu
}

/// Whether the rectangles round two outlines are clear of each other.
fn apart(a: &[Point2], b: &[Point2]) -> bool {
    let ends = |v: &[Point2], f: fn(&Point2) -> Mm| {
        v.iter()
            .map(f)
            .fold((Mm::MAX, Mm::MIN), |(l, h), x| (l.min(x), h.max(x)))
    };
    [|q: &Point2| q.x, |q: &Point2| q.y].into_iter().any(|f| {
        let (a, b) = (ends(a, f), ends(b, f));
        a.1 < b.0 - TOUCH || b.1 < a.0 - TOUCH
    })
}

/// Interiors of two simple polygons overlap (touching edges do not count).
pub fn overlap(a: &[Point2], b: &[Point2]) -> bool {
    if apart(a, b) {
        return false;
    }
    if a.iter().any(|p| inside(*p, b)) || b.iter().any(|p| inside(*p, a)) {
        return true;
    }
    for i in 0..a.len() {
        for j in 0..b.len() {
            if proper_cross(a[i], a[(i + 1) % a.len()], b[j], b[(j + 1) % b.len()]) {
                return true;
            }
        }
    }
    // one inside the other along shared edges, or identical
    let c = |p: &[Point2]| {
        let n = p.len() as f64;
        Point2::new(
            p.iter().map(|q| q.x).sum::<f64>() / n,
            p.iter().map(|q| q.y).sum::<f64>() / n,
        )
    };
    // the mean of the corners of an L may lie in its notch, where others stand
    let (p, q) = (c(a), c(b));
    inside(p, b) && inside(p, a) || inside(q, a) && inside(q, b)
}

/// Whether `p` has no grid: it was imported, and its lines end where the bodies do.
pub(crate) fn free(p: &Project) -> bool {
    p.grid.x.is_empty() && p.grid.y.is_empty()
}

/// Plan width of a wall, beam or column by its type; 0 for other elements.
pub(crate) fn width(p: &Project, i: usize) -> Mm {
    let of = |s: Section| match s {
        Section::Rect { width, .. } => width,
        Section::Circle { diameter } => diameter,
    };
    let t = &p.types;
    match &p.elements[i].data {
        ElementData::Wall(w) => t.wall.get(&w.wall_type).map(|t| t.thickness),
        ElementData::Beam(b) => t.beam.get(&b.beam_type).map(|t| of(t.section)),
        ElementData::Column(c) => t.column.get(&c.column_type).map(|t| of(t.section)),
        _ => None,
    }
    .unwrap_or(0.0)
}

struct Wall {
    idx: usize,
    line: Track,
    a: Point2,
    b: Point2,
    z: (Mm, Mm),
}

/// The corners with a straight edge on a side; the middle if there is none. Arcs reach beyond
/// the grid on purpose.
fn straight(ring: &[Point2], arcs: &[Arc]) -> Vec<Point2> {
    let e = Arc::edges(ring, arcs);
    let n = e.len();
    let line = |i: &usize| e[*i].1 == Edge::Line || e[(i + n - 1) % n].1 == Edge::Line;
    let v: Vec<Point2> = (0..n).filter(line).map(|i| e[i].0).collect();
    if !v.is_empty() {
        return v;
    }
    let sum = |f: fn(&Point2) -> Mm| e.iter().map(|x| f(&x.0)).sum::<Mm>() / n.max(1) as Mm;
    vec![Point2::new(sum(|q| q.x), sum(|q| q.y))]
}

/// A trunk stands this far from a hedge or a fence (mm).
const TRUNK: Mm = 200.0;

/// What takes the crowns of the row of `t` out of a wall they reach `into`.
fn smaller(p: &Project, t: &bimowl_geom::site::Tree, into: Mm) -> String {
    let row = p
        .site
        .trees
        .iter()
        .find(|r| r.side == t.side && r.height == t.height);
    let gap = row.map_or(0.0, |r| ((r.gap - into) / 100.0).floor() * 100.0);
    let height = ((t.height - into / 0.3) / 500.0).floor() * 500.0;
    match (gap >= 500.0, height >= 2000.0) {
        (true, _) => format!("`gap {gap:.0}` or a smaller `height` keeps the crowns off it"),
        (_, true) => format!("`height {height:.0}` keeps the crowns off it"),
        _ => "a wider plot on this side, or no trees there".to_string(),
    }
}

/// Lint warnings for `p`; `g` is `bimowl_geom::build(p)` or that of an import, and `origins` the source
/// locations from `resolve::load_sources` (parallel to `p.elements`).
pub fn lint(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let (mut shut, mut unlit) = (None, None);
    let mut pierced = Vec::new();
    let mut warn = |i: usize, code: &'static str, msg: String, hint: &str| {
        let (f, l, c) = origins.get(i).cloned().unwrap_or_default();
        out.push(Diagnostic::warning(f, l, c, code, msg).with_hint(hint));
    };
    let elev = |l: &str| p.level(l).map_or(0.0, |x| x.elevation);
    // walls per level
    let mut walls: HashMap<&str, Vec<Wall>> = HashMap::new();
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        if let ElementData::Wall(w) = &e.data
            && let Some(line) = p.wall_track(&w.path)
            && line.length() > TOUCH
        {
            let z = it.solids.first().map_or((0.0, 0.0), |s| (s.z0, s.z1));
            walls.entry(e.level.as_str()).or_default().push(Wall {
                idx: i,
                line,
                a: line.a,
                b: line.b,
                z,
            });
        }
    }
    // column points per level
    let mut columns: HashMap<&str, Vec<(usize, Point2)>> = HashMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        if let ElementData::Column(c) = &e.data
            && let Some(pt) = p.grid.resolve(&c.at)
        {
            columns.entry(e.level.as_str()).or_default().push((i, pt));
        }
    }
    let mut levels: Vec<&str> = walls.keys().copied().collect();
    levels.sort_by(|a, b| elev(a).total_cmp(&elev(b)));
    for l in &levels {
        let ws = &walls[l];
        for (k, w) in ws.iter().enumerate() {
            let d = sub(w.b, w.a);
            let lw = len(d);
            let u = Point2::new(d.x / lw, d.y / lw);
            // W0501: a later collinear wall on the same line overlapping this one
            for o in &ws[k + 1..] {
                if o.line.arc.is_some() || w.line.arc.is_some() {
                    continue;
                }
                if o.z != w.z || cross(u, sub(o.b, o.a)).abs() > 1e-6 * len(sub(o.b, o.a)) {
                    continue;
                }
                if cross(u, sub(o.a, w.a)).abs() > TOUCH {
                    continue;
                }
                let (s0, s1) = (dot(sub(o.a, w.a), u), dot(sub(o.b, w.a), u));
                let (lo, hi) = (s0.min(s1).max(0.0), s0.max(s1).min(lw));
                if hi - lo > TOUCH {
                    warn(
                        o.idx,
                        "W0501",
                        format!(
                            "wall {} overlaps wall {} for {:.0} mm",
                            p.elements[o.idx].id(),
                            p.elements[w.idx].name,
                            hi - lo
                        ),
                        "remove one of them or shorten it to where the other ends",
                    );
                }
            }
            // W0502: ends touching nothing
            for end in [w.a, w.b] {
                // an imported wall ends at the other body, not on its centre line
                let meet = |j: usize| {
                    if free(p) {
                        TOUCH + (width(p, w.idx) + width(p, j)) / 2.0
                    } else if moved(p, j) || moved(p, w.idx) {
                        // the end goes on to the line of a wall beside its axis (`joins`)
                        TOUCH + width(p, j) / 2.0
                    } else {
                        TOUCH
                    }
                };
                let near = |q: Point2, m: Mm| len(sub(q, end)) < m;
                // a wall of the half storey beside it does as well
                let part = |l: &str| p.level(l).map(|l| &l.part);
                let half = walls.iter().filter(|(o, _)| part(o) != part(l));
                let half = half.flat_map(|(_, o)| o);
                let half = half.filter(|o| o.z.0 < w.z.1 - TOUCH && w.z.0 < o.z.1 - TOUCH);
                let on_wall = ws.iter().chain(half).any(|o| {
                    o.idx != w.idx && {
                        let m = meet(o.idx);
                        let (u, v) = o.line.local(end);
                        near(o.a, m)
                            || near(o.b, m)
                            || ((-m..=o.line.length() + m).contains(&u) && v.abs() < m)
                    }
                });
                let on_column = columns
                    .get(l)
                    .is_some_and(|cs| cs.iter().any(|(j, c)| near(*c, meet(*j))));
                // a guard wall stops where the ramp beside it does
                let on_ramp = p.numbered_on(l).any(|(i, _)| {
                    g.items[i].slope.as_ref().is_some_and(|r| {
                        let (u, v) = r.line.local(end);
                        let reach = (r.width + width(p, w.idx)) / 2.0 + TOUCH;
                        (-TOUCH..=r.length() + TOUCH).contains(&u) && v.abs() < reach
                    })
                });
                // under a roof it ends where the roof comes down
                // (an imported one is a stack of layers)
                let it = &g.items[w.idx];
                let layers = it.solids.iter().any(|s| s.z0 > it.solids[0].z0 + TOUCH);
                let roofed = it.pitched.is_some() || free(p) && layers;
                let screen = p.types.screen(&p.elements[w.idx].data);
                if !on_wall && !on_column && !on_ramp && !roofed && !screen {
                    let hint = match short(p, l, w.idx, end) {
                        Some((of, mm)) => format!(
                            "it stops {mm:.0} short of {}: run it on to its axis",
                            p.elements[of].id()
                        ),
                        None => "end it on another wall or a column, or extend it to the next axis"
                            .into(),
                    };
                    warn(
                        w.idx,
                        "W0502",
                        format!(
                            "wall {} ends at ({:.0}, {:.0}) on nothing",
                            p.elements[w.idx].id(),
                            end.x,
                            end.y
                        ),
                        &hint,
                    );
                }
            }
        }
    }
    // W0503: hosted elements beyond their wall's pieces, W0561: over each other
    let mut holes: HashMap<usize, Vec<(usize, [Mm; 4])>> = HashMap::new();
    let index: HashMap<(&str, &str), usize> = p
        .elements
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind() == Kind::Wall)
        .map(|(i, e)| ((e.level.as_str(), e.name.as_str()), i))
        .collect();
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        let host = match &e.data {
            ElementData::Door(d) => &d.wall,
            ElementData::Window(w) => &w.wall,
            ElementData::Opening(o) => match &o.host {
                OpeningHost::Wall { wall, .. } => wall,
                OpeningHost::Slab { .. } => continue,
            },
            _ => continue,
        };
        let Some(&wi) = index.get(&(e.level.as_str(), host.as_str())) else {
            continue;
        };
        let ElementData::Wall(w) = &p.elements[wi].data else {
            continue;
        };
        let Some(line) = p.wall_track(&w.path) else {
            continue;
        };
        let span = |pr: &Profile| match pr {
            Profile::Polygon { outer, .. } => {
                let s: Vec<f64> = outer.iter().map(|q| line.local(*q).0).collect();
                Some((
                    s.iter().copied().fold(f64::MAX, f64::min),
                    s.iter().copied().fold(f64::MIN, f64::max),
                ))
            }
            Profile::Circle { .. } => None,
        };
        let whole = g.items[wi].pitched.as_ref();
        let pieces: Vec<(f64, f64)> = match whole {
            Some(r) => span(&r.plan).into_iter().collect(),
            None => {
                let all = g.items[wi].solids.iter();
                all.filter_map(|s| span(&s.profile)).collect()
            }
        };
        let Some((lo, hi)) = it.solids.first().and_then(|s| span(&s.profile)) else {
            continue;
        };
        if let Some(s) = it.solids.first() {
            let before = holes.entry(wi).or_default();
            let new = [lo, hi, s.z0, s.z1];
            let over = |[a, b, c, d]: &[Mm; 4]| {
                (hi.min(*b) - lo.max(*a)).min(s.z1.min(*d) - s.z0.max(*c)) > TOUCH
            };
            if let Some((j, [a, b, ..])) = before.iter().find(|(_, x)| over(x)) {
                let msg = format!(
                    "{} {} overlaps {} {} for {:.0} mm",
                    e.kind().as_str(),
                    e.id(),
                    p.elements[*j].kind().as_str(),
                    p.elements[*j].name,
                    hi.min(*b) - lo.max(*a)
                );
                let hint = "move one along the wall (at), or count both from one axis";
                warn(i, "W0561", msg, hint);
            }
            before.push((i, new));
        }
        // W0525: a hole that the roof cuts off
        if let (Some(r), Some(s)) = (whole, it.solids.first()) {
            let up = |u: f64| r.top(line.at(u, 0.0).0).unwrap_or(s.z1);
            let room = up(lo).min(up(hi)) - s.z1;
            if room < -TOUCH {
                let msg = format!(
                    "{} {} reaches {:.0} mm into the roof over wall {host}",
                    e.kind().as_str(),
                    e.id(),
                    -room
                );
                let hint = "move it towards the ridge (at), lower its sill or make it smaller";
                warn(i, "W0525", msg, hint);
            }
        }
        let fits = |(p0, p1): &(f64, f64)| lo >= p0 - TOUCH && hi <= p1 + TOUCH;
        // the ends of a wall that leans move: at every height of the hole
        let fits = match (&g.items[wi].rake, it.solids.first()) {
            (Some(_), Some(h)) => {
                let all = g.items[wi].solids.iter();
                let mut beside = all.filter(|s| s.z0 < h.z1 - TOUCH && s.z1 > h.z0 + TOUCH);
                beside.all(|s| span(&s.profile).is_none_or(|x| fits(&x)))
            }
            _ => pieces.iter().any(fits),
        };
        if !fits {
            warn(
                i,
                "W0503",
                format!(
                    "{} {} reaches past the end of wall {} (joined to another wall there)",
                    e.kind().as_str(),
                    e.id(),
                    host
                ),
                "move it along the wall (at) away from the corner",
            );
        }
    }
    // W0505: overlapping spaces
    let usage = |i: usize| match &p.elements[i].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    };
    let nested = |i: usize, a: &[Point2], j: usize, b: &[Point2]| {
        usage(i) != usage(j) && (covers(a, b) || covers(b, a))
    };
    let mut spaces: HashMap<&str, Vec<(usize, Vec<Point2>)>> = HashMap::new();
    for (i, (e, it)) in p.elements.iter().zip(&g.items).enumerate() {
        if e.kind() == Kind::Space
            && let Some(Profile::Polygon { outer, .. }) = it.solids.first().map(|s| &s.profile)
        {
            spaces
                .entry(e.level.as_str())
                .or_default()
                .push((i, outer.clone()));
        }
    }
    let mut lv: Vec<&&str> = spaces.keys().collect();
    lv.sort_by(|a, b| elev(a).total_cmp(&elev(b)));
    for l in lv {
        let ss = &spaces[*l];
        for (k, (i, a)) in ss.iter().enumerate() {
            for (j, b) in &ss[k + 1..] {
                if overlap(a, b) && !nested(*i, a, *j, b) {
                    warn(
                        *j,
                        "W0505",
                        format!(
                            "space {} overlaps space {}",
                            p.elements[*j].id(),
                            p.elements[*i].name
                        ),
                        "make the boundaries meet on a common axis instead of crossing",
                    );
                }
            }
        }
    }
    // W0527: glass that leaves a gap under the slab
    let faces = outward(p, g);
    let mut carried: HashMap<&str, Vec<usize>> = HashMap::new();
    for (j, x) in g.items.iter().enumerate() {
        if matches!(x.kind, Kind::Slab | Kind::Beam) && x.pitched.is_none() {
            carried
                .entry(p.elements[j].level.as_str())
                .or_default()
                .push(j);
        }
    }
    for (i, it) in g.items.iter().enumerate() {
        let e = &p.elements[i];
        let (ElementData::Wall(w), Some(left), None) = (&e.data, faces[i], &it.pitched) else {
            continue;
        };
        let (Some(ty), Some(line)) = (p.types.wall.get(&w.wall_type), p.wall_track(&w.path)) else {
            continue;
        };
        let Some(above) = p.level_above(&e.level) else {
            continue;
        };
        if ty.curtain.is_none() && !p.types.glass(&ty.material) {
            continue;
        }
        let ends = |s: &Prism| (s.z0, s.z1);
        let Some((foot, top)) = it
            .solids
            .iter()
            .map(ends)
            .max_by(|a, b| a.1.total_cmp(&b.1))
        else {
            continue;
        };
        // a glass parapet or screen is meant to end
        if top - foot < SCREEN {
            continue;
        }
        let v = (ty.thickness / 2.0 + BESIDE) * if left { -1.0 } else { 1.0 };
        // not where beams of two bays meet
        let at = |v: Mm| [0.27, 0.45, 0.73].map(|k| line.at(line.length() * k, v).0);
        let (on, beside) = (at(0.0), at(v));
        let mut slab: Option<(Mm, usize)> = None;
        let mut beam: Option<(Mm, usize)> = None;
        for &j in carried.get(above.name.as_str()).into_iter().flatten() {
            let x = &g.items[j];
            let (at, best) = match x.kind {
                Kind::Slab => (beside, &mut slab),
                Kind::Beam => (on, &mut beam),
                _ => continue,
            };
            for s in &x.solids {
                let Profile::Polygon { outer, .. } = &s.profile else {
                    continue;
                };
                if at.iter().any(|q| inside(*q, outer)) && best.is_none_or(|b| s.z0 < b.0) {
                    *best = Some((s.z0, j));
                }
            }
        }
        let Some(under) = slab else { continue };
        let (z, j) = beam.filter(|b| b.0 < under.0).unwrap_or(under);
        if z - top > GAP {
            let msg = format!(
                "glass wall {} stops {:.0} mm below {}",
                e.id(),
                z - top,
                p.elements[j].id()
            );
            let hint = format!("leave `height` out, or height {:.0}", z - foot);
            warn(i, "W0527", msg, &hint);
        }
    }
    // W0526: ceilings that cut a door or window, or do not hide a beam
    let rooms = g.items.iter().enumerate();
    let hung = rooms.filter(|(_, it)| it.kind == Kind::Space && !it.parts.is_empty());
    for (i, it) in hung {
        let (Some(Profile::Polygon { outer: ring, .. }), Some(z)) = (
            it.solids.first().map(|s| &s.profile),
            it.parts[0].solids.first().map(|s| s.z0),
        ) else {
            continue;
        };
        // at the walls its border hangs, if it has one
        let edge = it.parts[0].solids.iter().map(|s| s.z0).fold(z, Mm::min);
        let level = p.elements[i].level.as_str();
        let floor = it.solids[0].z0;
        let same = |j: usize| p.elements[j].level == level;
        let above = p.level_above(level).map_or("", |l| &l.name);
        let mut said = Vec::new();
        for (j, x) in g.items.iter().enumerate() {
            let Some(body) = x.solids.first() else {
                continue;
            };
            let Profile::Polygon { outer, .. } = &body.profile else {
                continue;
            };
            if matches!(x.kind, Kind::Door | Kind::Window)
                && same(j)
                && body.z1 > edge + TOUCH
                && outer.iter().any(|q| inside(*q, ring))
            {
                said.push((
                    format!(
                        "ceiling of {} at {:.0} is below the head of {} at {:.0}",
                        it.id,
                        edge - floor,
                        x.id,
                        body.z1 - floor
                    ),
                    body.z1 - edge,
                    false,
                ));
            }
            // well inside the room, not in the wall under it
            let free = |q: Point2| {
                let around = [(300.0, 0.0), (-300.0, 0.0), (0.0, 300.0), (0.0, -300.0)];
                let mut all = around.iter();
                all.all(|d| inside(Point2::new(q.x + d.0, q.y + d.1), ring))
            };
            // one no lower than the border lies flush with it
            if x.kind == Kind::Beam && p.elements[j].level == above && body.z0 < edge - TOUCH {
                let n = outer.len() as f64;
                let mid = outer.iter().fold(Point2::default(), |a, q| {
                    Point2::new(a.x + q.x / n, a.y + q.y / n)
                });
                if free(mid) {
                    said.push((
                        format!(
                            "beam {} shows {:.0} mm below the ceiling of {}",
                            x.id,
                            z - body.z0,
                            it.id
                        ),
                        z - body.z0,
                        true,
                    ));
                }
            }
        }
        // the worst of each says it for the others
        for down in [false, true] {
            let of = said.iter().filter(|s| s.2 == down);
            if let Some((msg, by, _)) = of.max_by(|a, b| a.1.total_cmp(&b.1)) {
                let way = if down { "larger" } else { "smaller" };
                let what = if edge < z && !down {
                    "the `drop` of its `border`"
                } else {
                    "its `drop`"
                };
                let hint = format!("make {what} {by:.0} mm {way} in the `finish` line");
                warn(i, "W0526", msg.clone(), &hint);
            }
        }
    }
    // W0506: stairs without a slab opening above
    let mut told = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Stair(s) = &e.data else {
            continue;
        };
        let Some(climb) = p.climb(&e.level, s) else {
            continue;
        };
        // the way between the turns: one flight, or two
        let mid = |w: &[Point2]| Point2::new((w[0].x + w[1].x) / 2.0, (w[0].y + w[1].y) / 2.0);
        let mids: Vec<Point2> = climb.walk.chunks(2).map(mid).collect();
        let mut slabs = p
            .elements_on(&s.to_level)
            .filter(|x| x.kind() == Kind::Slab);
        if slabs.next().is_none() {
            continue;
        }
        // up to a floor beside it, as between half storeys
        let half = p.level(&s.to_level).map(|l| &l.part) != p.level(&e.level).map(|l| &l.part);
        let floors = p.numbered_on(&s.to_level).map(|(j, x)| (x, &g.items[j]));
        let mut floors = floors.filter(|(x, _)| x.kind() == Kind::Slab);
        if half
            && !floors.any(|(_, it)| match it.solids.first().map(|s| &s.profile) {
                Some(Profile::Polygon { outer, .. }) => mids.iter().any(|m| inside(*m, outer)),
                _ => false,
            })
        {
            continue;
        }
        let holed = p
            .numbered_on(&s.to_level)
            .map(|(j, x)| (x, &g.items[j]))
            .filter(|(x, _)| {
                matches!(&x.data, ElementData::Opening(o) if matches!(o.host, OpeningHost::Slab { .. }))
            })
            .any(|(_, it)| match it.solids.first().map(|s| &s.profile) {
                Some(Profile::Polygon { outer, .. }) => mids.iter().all(|m| inside(*m, outer)),
                _ => false,
            });
        if !holed {
            told.push(i);
            warn(
                i,
                "W0506",
                format!(
                    "stair {} has no slab opening above it on {}",
                    e.id(),
                    s.to_level
                ),
                "add `void in <slab> within …` over the stair on that level",
            );
        }
    }
    // W0554: low over a stair; one without a hole is told above
    let mut low: BTreeMap<(&str, i64, String), (usize, usize, String)> = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        if e.kind() != Kind::Stair || told.contains(&i) {
            continue;
        }
        let need = p
            .rules
            .iter()
            .find(|r| r.kind == Kind::Stair && r.measure == "headroom")
            .map_or(OVER_STEPS, |r| r.min.unwrap_or(0.0));
        if let Some((free, j)) = over_steps(g, i).filter(|f| f.0 < need - 1.0) {
            let over = &g.items[j];
            let msg = format!(
                "stair {} has {free:.0} mm over its steps under {}, min {need:.0}",
                e.id(),
                over.id
            );
            // the same stair on each storey is one line
            let key = (
                e.name.as_str(),
                free.round() as i64,
                over.id.name().to_string(),
            );
            low.entry(key).or_insert((i, 0, msg)).1 += 1;
        }
    }
    for (i, n, msg) in low.into_values() {
        let more = if n > 1 {
            format!(" (×{n})")
        } else {
            String::new()
        };
        let hint = format!(
            "let the hole in the floor above begin nearer to the first step; or set: rule stair headroom min …{}",
            p.by("stair headroom", "")
        );
        warn(i, "W0554", msg + &more, &hint);
    }
    // W0522, W0523: parking rows
    let narrow = p
        .rules
        .iter()
        .find(|r| r.kind == Kind::Parking && r.measure == "aisle" && r.types.is_empty());
    let narrow = narrow.and_then(|r| r.min).unwrap_or(AISLE);
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Parking(x) = &e.data else {
            continue;
        };
        if x.aisle_width < narrow {
            let msg = format!(
                "aisle of {} is {} mm wide, min {narrow}",
                e.id(),
                x.aisle_width
            );
            let hint = format!(
                "cars turn into the bays from it: leave the width out for 6000, or set your own limit: rule parking aisle min …{}",
                p.by("parking aisle", "")
            );
            warn(i, "W0522", msg, &hint);
        }
        if g.items[i].solids.is_empty() {
            warn(
                i,
                "W0523",
                format!("no parking bay fits in {}", e.id()),
                "move the row off what stands there (`offset`), or turn the aisle to the other side",
            );
        } else if let Some(n) = parking::aisle(p, g, i, x) {
            let by = &g.items[n.by].id;
            let msg = match n.free == 0.0 && n.to < x.aisle_width - 1.0 {
                // it stands at the bays and not across the way
                true => format!(
                    "{by} stands {:.0} mm into the aisle of {}",
                    n.to.max(1.0),
                    e.id()
                ),
                false => format!(
                    "aisle of {} is {:.0} mm wide at {by}, asked {}",
                    e.id(),
                    n.free,
                    x.aisle_width
                ),
            };
            let (deep, wide) = (x.bay.1, x.aisle_width);
            let hint = format!(
                "the row needs {} mm clear in front of its line; two rows that face each other share the aisle, {} from line to line",
                deep + wide,
                2.0 * deep + wide
            );
            warn(i, "W0522", msg, &hint);
        }
    }
    // W0540: furniture without a place
    for (i, at) in furniture::frames(p, &g.items) {
        let Err(why) = at else { continue };
        let msg = format!("{} has no place: {why}", p.elements[i].id());
        warn(
            i,
            "W0540",
            msg,
            "name another side or piece, or leave it out; it is counted, but not drawn or exported",
        );
    }
    // W0520, W0521: ramps
    let rule = |measure: &str, people: bool| {
        let mut all = p.rules.iter();
        all.find(|r| r.kind == Kind::Ramp && r.measure == measure && r.types.is_empty() != people)
    };
    for (i, it) in g.items.iter().enumerate() {
        let Some(r) = &it.slope else { continue };
        let people = r.people.is_some();
        let most = if people { WALKED } else { MAX_SLOPE };
        let (max, min) = rule("slope", people).map_or((most, 0.0), |r| {
            (r.max.unwrap_or(f64::MAX), r.min.unwrap_or(0.0))
        });
        let slope = r.percent();
        if slope > max + 0.01 || slope < min - 0.01 {
            let (word, limit) = if slope > max {
                ("max", max)
            } else {
                ("min", min)
            };
            let msg = format!("ramp {} climbs {slope:.1} %, {word} {limit}", it.id);
            let long = r.longer(limit);
            let hint = format!(
                "{} m long in plan is {limit} %; or set your own limit: rule ramp slope {word} …{}{}",
                (long / 100.0).ceil() / 10.0,
                if people { " for people" } else { "" },
                p.by("ramp slope", "")
            );
            warn(i, "W0520", msg, &hint);
        }
        let most = rule("break", false).map_or(KINK, |r| r.max.unwrap_or(f64::MAX));
        if !people && r.width >= LANE && r.kink() > most + 0.01 {
            let msg = format!(
                "ramp {} breaks by {:.1} % at its ends, max {}",
                it.id,
                r.kink(),
                most
            );
            let hint = "a car touches the ground there: `ease 3000` makes 3 m at both ends half as steep (the rest gets steeper), or make the ramp longer";
            warn(i, "W0626", msg, hint);
        }
        let need = rule("headroom", people).map_or(HEADROOM, |r| r.min.unwrap_or(0.0));
        if let Some((free, j)) = headroom(g, r).filter(|f| f.0 < need - 1.0) {
            let over = &g.items[j];
            let msg = format!(
                "ramp {} has {free:.0} mm under {}, min {need:.0}",
                it.id, over.id
            );
            let hint = match over.kind {
                Kind::Slab => format!(
                    "add `void within …` over the ramp on {}, as far as the height is needed",
                    over.id.level()
                ),
                _ => format!(
                    "move the ramp or what hangs over it; or set: rule ramp headroom min …{}",
                    p.by("ramp headroom", "")
                ),
            };
            warn(i, "W0521", msg, &hint);
        }
    }
    // W0508: railings without floor on either side
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Railing(r) = &e.data else {
            continue;
        };
        if r.foot.is_some() {
            continue;
        }
        let floors: Vec<&Vec<Point2>> = p
            .numbered_on(&e.level)
            .map(|(j, x)| (x, &g.items[j]))
            .filter(|(x, _)| x.kind() == Kind::Slab)
            .filter_map(|(_, it)| match it.solids.first().map(|s| &s.profile) {
                Some(Profile::Polygon { outer, .. }) => Some(outer),
                _ => None,
            })
            .collect();
        let Some(line) = p.wall_track(&r.path) else {
            continue;
        };
        if floors.is_empty() || line.length() < 1.0 {
            continue;
        }
        let on = |t: f64| {
            let near = [0.0, BESIDE, -BESIDE].map(|v| line.at(line.length() * t, v).0);
            floors.iter().any(|f| near.iter().any(|q| inside(*q, f)))
        };
        if (0..10).any(|k| !on((k as f64 + 0.5) / 10.0)) {
            warn(
                i,
                "W0508",
                format!("railing {} has no floor under it", e.id()),
                "put it on the edge of a slab of the same level",
            );
        }
    }
    // W0509: balconies nobody can step onto
    for (i, e) in p.elements.iter().enumerate() {
        if !matches!(&e.data, ElementData::Slab(s) if s.balcony) {
            continue;
        }
        let on = p.numbered_on(&e.level).map(|(j, x)| (x, &g.items[j]));
        let mut doors = on
            .filter(|(x, _)| x.kind() == Kind::Door && !p.hatch(x))
            .filter_map(|(_, it)| middle(it.solids.first()?));
        // the slab starts on the axis of the wall the door is in
        let near = |q: Point2| {
            let d = BESIDE;
            let around = [(d, 0.0), (-d, 0.0), (0.0, d), (0.0, -d)];
            match g.items[i].solids.first().map(|s| &s.profile) {
                Some(Profile::Polygon { outer, .. }) => around
                    .iter()
                    .any(|(x, y)| inside(Point2::new(q.x + x, q.y + y), outer)),
                _ => false,
            }
        };
        if !doors.any(near) {
            warn(
                i,
                "W0509",
                format!("balcony {} has no door to it", e.id()),
                "add a door on the same axis, e.g. door D90 on 1 between A and B at 2000",
            );
        }
    }
    dark_balconies(p, g, &mut warn);
    bent_skylights(p, g, &mut warn);
    open_roofs(p, g, &mut warn);
    bare_columns(p, g, origins, &mut warn);
    // W0511, W0512, W0513: cameras in the way of things, looking past the building, at night
    for (i, shot) in p.shots.iter().enumerate() {
        let i = p.elements.len() + i;
        let Some(c) = shots::camera(p, g, shot) else {
            continue;
        };
        if let Some(place) = shots::blocked(g, shot, &c) {
            let msg = format!("the camera of {} stands {place}", shot.name);
            warn(
                i,
                "W0511",
                msg,
                "change `eye`, `distance` or where it stands",
            );
        }
        if !shots::sees_building(p, g, &c) {
            let msg = format!("{} does not show the building", shot.name);
            warn(i, "W0512", msg, "turn it with `look`");
        }
        // W0643: a wardrobe fills a side of the picture
        if let (share, Some(near)) = shots::spoilt(g, &c)
            && share >= 0.1
        {
            let msg = format!(
                "{} stands right before the camera of {} and takes {:.0} % of its picture",
                near.id,
                shot.name,
                100.0 * share
            );
            warn(
                i,
                "W0643",
                msg,
                "look from another corner, or `from` a door",
            );
        }
        // W0635: trees before the building, or a hedge before the garden
        let hides = [
            (
                shots::behind_trees as Hidden,
                1.0 / 3.0,
                "trees or hedges",
                "building",
            ),
            (
                shots::behind_hedges,
                2.0 / 3.0,
                "trees or hedges",
                "terrace or pool",
            ),
            (
                shots::behind_rows,
                2.0 / 3.0,
                "trees, hedges or fences",
                "door to the street",
            ),
        ];
        let hidden = hides.iter().map(|h| (h, (h.0)(p, g, &c)));
        if let Some((h, much)) = hidden.into_iter().find(|(h, much)| *much > h.1) {
            let (what, of) = (h.2, h.3);
            let msg = format!(
                "{what} hide {:.0} % of the {of} in {}",
                much * 100.0,
                shot.name
            );
            // the lowest eye, by half metres, that sees over the rows
            let over = (1..=16)
                .map(|k| shot.lens.eye + 500.0 * f64::from(k))
                .find(|eye| {
                    let high = bimowl_core::model::Shot {
                        lens: bimowl_core::model::Lens {
                            eye: *eye,
                            ..shot.lens
                        },
                        ..shot.clone()
                    };
                    let free =
                        |c: shots::Camera| hides.iter().all(|h| (h.0)(p, g, &c) <= 1.0 / 3.0);
                    shots::camera(p, g, &high).is_some_and(free)
                });
            let hint = match over {
                Some(eye) => format!(
                    "look from higher up (`eye {eye:.0}`) or from another side, or move the row with `gap`"
                ),
                None => "look from another side, or move the row with `gap`".to_string(),
            };
            warn(i, "W0635", msg, &hint);
        }
        if c.mood == Mood::Day && c.sun.is_some_and(|s| s.altitude <= 0.0) {
            let msg = format!("the sun is below the horizon in {}", shot.name);
            warn(i, "W0513", msg, "pick another time after `sun`");
        }
    }
    // W0636: no way in
    if let Some(x) = bimowl_geom::borders::shut(p) {
        let x = &p.site.edgings[x];
        let (f, l, c) = x.from.clone();
        let msg = format!(
            "no way in from a street: the {} leaves no opening of 900 mm",
            x.kind.name()
        );
        let hint = "`gate 1200` in it, or `site paving` that goes through";
        shut = Some(Diagnostic::warning(f, l, c, "W0636", msg).with_hint(hint));
    }
    // W0638: lamps in the garden, and none on the way in
    if let Some((i, far)) = bimowl_geom::garden::dark(p, &g.items) {
        let (f, l, c) = p.site.lights[0].from.clone();
        let side = p.site.patches[i].side.name();
        let msg = format!(
            "the way to the {side} street stays dark: {:.1} m to the next lamp",
            far / 1000.0
        );
        let hint = format!("`site lights paving {side}`, or `site lights doors` for a short one");
        unlit = Some(Diagnostic::warning(f, l, c, "W0638", msg).with_hint(hint));
    }
    // W0510: outside the plot
    if let Some((a, b)) = p.plot() {
        // how far one is out, and who
        let mut over: Vec<(usize, f64)> = vec![];
        for (i, it) in g.items.iter().enumerate() {
            let out = |q: &Point2, r: f64| {
                let (x, y) = ((a.x - q.x).max(q.x - b.x), (a.y - q.y).max(q.y - b.y));
                x.max(y) + r
            };
            let far = it.solids.iter().map(|s| match &s.profile {
                Profile::Polygon { outer, .. } => {
                    outer.iter().map(|q| out(q, 0.0)).fold(f64::MIN, f64::max)
                }
                Profile::Circle { center, radius } => out(center, *radius),
            });
            let far = far.fold(f64::MIN, f64::max);
            if far > 1.0 {
                over.push((i, far));
            }
        }
        let most = over.iter().map(|o| o.1).fold(0.0, f64::max);
        if over.len() >= MANY && most <= THICK {
            // walls and columns on the axes of a plot that ends there: one matter, not one for each
            warn(
                over[0].0,
                "W0510",
                format!(
                    "{} and {} more reach up to {most:.0} mm beyond the plot",
                    g.items[over[0].0].id,
                    over.len() - 1
                ),
                &format!(
                    "`site ground` is measured from the axes: {:.0} mm more on the sides where they stand",
                    (most / 50.0).ceil() * 50.0
                ),
            );
            over.clear();
        }
        for (i, _) in over {
            warn(
                i,
                "W0510",
                format!("{} reaches beyond the plot", g.items[i].id),
                "enlarge `site ground` or move the element",
            );
        }
    }
    if let Some((i, high)) = hangs(p, g) {
        let falls = p.site.ground.as_ref().and_then(|g| g.falls);
        warn(
            i,
            "W0644",
            format!(
                "{} lies {:.1} m above the ground{}, and nothing of the building is below it",
                g.items[i].id,
                high / 1000.0,
                falls.map_or(String::new(), |f| format!(" in the {}", f.to.name()))
            ),
            "`at` of `site ground` is its height beside the building on the high side: raise it, or a storey, walls or columns down to the ground",
        );
    }
    // W0514: a crown in the building; once per row
    let mut rows = Vec::new();
    for t in bimowl_geom::site::trees(p) {
        let (r, z0, z1) = (t.crown(), t.stem(), t.z + t.height);
        let near = |s: &Prism| {
            let gap = match &s.profile {
                Profile::Polygon { outer, .. } => {
                    let end = |f: fn(f64, f64) -> f64, k: fn(&Point2) -> f64| {
                        outer.iter().map(k).reduce(f).unwrap_or(f64::MAX)
                    };
                    let x = (end(f64::min, |q| q.x) - t.at.x).max(t.at.x - end(f64::max, |q| q.x));
                    let y = (end(f64::min, |q| q.y) - t.at.y).max(t.at.y - end(f64::max, |q| q.y));
                    x.max(0.0).hypotenuse(y.max(0.0))
                }
                Profile::Circle { center, radius } => {
                    (center.x - t.at.x).hypotenuse(center.y - t.at.y) - radius
                }
            };
            // the stem alone below the crown
            let reach = if s.z1 > z0 { r } else { 0.0 };
            (s.z0 < z1 && s.z1 > t.z && gap < reach).then_some((gap.max(0.0), reach))
        };
        // cars stand under a crown
        let hit = |(i, it): (usize, &bimowl_geom::Item)| {
            let on = it
                .solids
                .iter()
                .filter_map(near)
                .filter(|_| it.kind != Kind::Parking);
            Some((i, on.min_by(|a, b| a.0.total_cmp(&b.0))?))
        };
        let first = g.items.iter().enumerate().filter_map(hit).next();
        if let Some((i, (free, reach))) = first.filter(|_| !rows.contains(&t.side)) {
            rows.push(t.side);
            let msg = format!(
                "{} grows into the trees on the {} side",
                g.items[i].id,
                t.side.name()
            );
            warn(i, "W0514", msg, &smaller(p, &t, reach - free));
        }
    }
    // W0641: a row through the trunks of its side, once per row
    for x in p
        .site
        .edgings
        .iter()
        .filter(|x| !x.by_house && x.kind != bimowl_core::model::EdgingKind::Bed)
    {
        let (on, off) = (x.gap - TRUNK, x.gap + x.thick + TRUNK);
        let mut same = (p.site.trees.iter()).filter(|t| t.side == x.side && t.by.is_none());
        if same.any(|t| t.gap > on && t.gap < off) {
            let word = x.kind.name();
            let side = x.side.name();
            let (f, l, c) = x.from.clone();
            let msg = format!("the {word} on the {side} side runs through the trunks of its trees");
            let hint = format!("trees with `gap {:.0}` stand behind it", off + TRUNK);
            pierced.push(Diagnostic::warning(f, l, c, "W0641", msg).with_hint(hint));
        }
    }
    shafts(p, g, &mut warn);
    lifts::lifts(p, &mut warn);
    fit::fit(p, g, &mut warn);
    let painted = access::painted(p, g);
    access::access(p, g, &painted, &mut warn);
    rooms::rooms(p, g, painted, &mut warn);
    usable::usable(p, g, &mut warn);
    falls::falls(p, g, &mut warn);
    flights::flights(p, g, &mut warn);
    street::street(p, g, &mut warn);
    rain::rain(p, g, &mut warn);
    limits::limits(p, g, &mut warn);
    limits::low(p, g, &mut warn);
    homes::homes_of_a_type(p, g, &mut warn);
    // W0507: outside the grid
    let ext = |v: &[bimowl_core::model::Axis]| {
        v.iter().fold((f64::MAX, f64::MIN), |(a, b), x| {
            (a.min(x.position), b.max(x.position))
        })
    };
    let ((x0, x1), (y0, y1)) = (ext(&p.grid.x), ext(&p.grid.y));
    if x0 <= x1 && y0 <= y1 {
        // a floor may bow or step out, its own corners are looked at: what stands on it is fine
        let floors: Vec<&[Point2]> = g
            .items
            .iter()
            .zip(&p.elements)
            .filter(|(_, e)| matches!(&e.data, ElementData::Slab(s) if !s.balcony))
            .flat_map(|(it, _)| &it.solids)
            .filter_map(|s| match &s.profile {
                Profile::Polygon { outer, .. } => Some(outer.as_slice()),
                Profile::Circle { .. } => None,
            })
            .collect();
        let in_plot = |it: &bimowl_geom::Item| {
            let within = |q: &Point2| {
                p.plot()
                    .is_some_and(|(a, b)| q.x >= a.x && q.x <= b.x && q.y >= a.y && q.y <= b.y)
            };
            it.solids.iter().all(|s| match &s.profile {
                Profile::Polygon { outer, .. } => outer.iter().all(within),
                Profile::Circle { center, .. } => within(center),
            })
        };
        for (i, it) in g.items.iter().enumerate() {
            // these belong outside
            let outside = match &p.elements[i].data {
                ElementData::Slab(s) => s.balcony,
                ElementData::Railing(_) => true,
                // a terrace in the garden, and what stands on it
                ElementData::Space(s) => in_plot(it) && furniture::open_air(&s.usage),
                ElementData::Piece(x) => {
                    let mut all = p.numbered_on(&p.elements[i].level);
                    in_plot(it)
                        && all.any(|(_, e)| {
                            e.name == x.room
                                && matches!(&e.data, ElementData::Space(s) if furniture::open_air(&s.usage))
                        })
                }
                _ => false,
            };
            if outside {
                continue;
            }
            let pts: Vec<Point2> = it
                .solids
                .iter()
                .flat_map(|s| match &s.profile {
                    Profile::Polygon { outer, .. } => straight(outer, &it.arcs),
                    Profile::Circle { center, radius } => vec![
                        Point2::new(center.x - radius, center.y - radius),
                        Point2::new(center.x + radius, center.y + radius),
                    ],
                })
                .collect();
            let off = |q: Point2, (x0, x1): (Mm, Mm), (y0, y1): (Mm, Mm)| {
                let x = (x0 - GRID_MARGIN..=x1 + GRID_MARGIN).contains(&q.x);
                !(x && (y0 - GRID_MARGIN..=y1 + GRID_MARGIN).contains(&q.y))
            };
            let beyond = |q: &Point2| {
                let mut parts = p.grid.turned.iter();
                off(*q, (x0, x1), (y0, y1)) && parts.all(|t| off(t.local(*q), ext(&t.x), ext(&t.y)))
            };
            let slab = it.kind == Kind::Slab;
            let on_floor = |q: &Point2| {
                // half a wall stands beyond the edge of its floor
                let near = |f: &&[Point2]| {
                    let c = Point2::new((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                    let l = (c.x - q.x).hypotenuse(c.y - q.y).max(1.0);
                    let k = GRID_MARGIN / 2.0 / l;
                    let back = Point2::new(q.x + (c.x - q.x) * k, q.y + (c.y - q.y) * k);
                    inside(*q, f) || inside(back, f)
                };
                !slab && floors.iter().any(near)
            };
            // a raft goes on past the building, bays lie on the plot
            let base = matches!(it.kind, Kind::Footing | Kind::Parking)
                || p.types.screen(&p.elements[i].data);
            if !base && pts.iter().any(|q| beyond(q) && !on_floor(q)) {
                warn(
                    i,
                    "W0507",
                    format!("{} lies more than 1 m outside the grid", it.id),
                    "check its offsets, or add an axis where it belongs",
                );
            }
        }
    }
    out.extend(shut);
    out.extend(unlit);
    out.extend(pierced);
    bimowl_core::resolve::finish_diags(out)
}

/// W0559: a flat window cannot lie where its roof turns down, nor past its edge.
fn bent_skylights(
    p: &Project,
    g: &Geometry,
    warn: &mut impl FnMut(usize, &'static str, String, &str),
) {
    // as far out as the frame is thick, a round roof lets it lie
    const BENT: Mm = 60.0;
    for (i, e) in p.elements.iter().enumerate() {
        let (ElementData::Window(w), Some(pane)) = (&e.data, &g.items[i].pitched) else {
            continue;
        };
        let (Some(l), Profile::Polygon { outer: hole, .. }) = (&w.lies, &pane.plan) else {
            continue;
        };
        let mut on = p.numbered_on(&e.level).map(|(j, x)| (x, &g.items[j]));
        let host = on.find(|(x, _)| x.kind() == Kind::Slab && x.name == l.slab);
        let Some((_, roof)) = host else {
            continue;
        };
        let plan = match &roof.pitched {
            Some(r) => Some(&r.plan),
            None => roof.solids.first().map(|s| &s.profile),
        };
        let past = match plan {
            Some(Profile::Polygon { outer, .. }) => !covers(outer, hole),
            _ => false,
        };
        let n = hole.len() as f64;
        let mid = |of: fn(&Point2) -> Mm| hole.iter().map(of).sum::<Mm>() / n;
        let c = Point2::new(mid(|q| q.x), mid(|q| q.y));
        let bent = roof.pitched.as_ref().is_some_and(|r| {
            let gap = |q: Point2| Some(pane.top(q)? - r.top(q)?);
            let far = |q: &Point2| Some((gap(*q)? - gap(c)?).abs() > BENT);
            hole.iter().any(|q| far(q).unwrap_or(false))
        });
        if past || bent {
            let over = if past { "the edge" } else { "a ridge or a hip" };
            let msg = format!("skylight {} reaches over {over} of slab {}", e.id(), l.slab);
            let hint = "move its point into one face of the roof, or use a smaller type";
            warn(i, "W0559", msg, hint);
        }
    }
}

/// W0564: a hole in a slab with nothing over it, above a room: it rains in. A stair that comes up
/// through it, a shaft or walls round it are a reason for it.
/// So many elements a little out of the plot are one matter.
const MANY: usize = 4;
/// Half a wall, a column or its cladding (mm).
const THICK: Mm = 600.0;
/// A floor may lie so high above the ground with nothing under its edge: a step, a plinth (mm).
const HANGS: Mm = 900.0;

/// The lowest floor where it hangs highest over the ground, and by how much.
fn hangs(p: &Project, g: &Geometry) -> Option<(usize, Mm)> {
    p.site.ground.as_ref()?;
    let bottom = |i: &bimowl_geom::Item| i.solids.iter().map(|s| s.z0).fold(f64::MAX, f64::min);
    let all = || {
        let real = [Kind::Slab, Kind::Wall, Kind::Column, Kind::Footing];
        (g.items.iter().enumerate()).filter(move |(_, i)| real.contains(&i.kind))
    };
    let slabs = || all().filter(|(_, i)| i.kind == Kind::Slab);
    let low = slabs().map(|(_, i)| bottom(i)).fold(f64::MAX, f64::min);
    let mut out: Option<(usize, Mm)> = None;
    for (i, it) in slabs().filter(|(_, i)| bottom(i) < low + 1.0) {
        for s in &it.solids {
            let Profile::Polygon { outer, .. } = &s.profile else {
                continue;
            };
            for q in outer {
                let high = s.z0 - p.earth(*q);
                // what stands there and goes further down than the floor
                let held = all().any(|(_, o)| {
                    let down = o.solids.iter().filter(|b| b.z0 < s.z0 - HANGS / 2.0);
                    down.into_iter().any(|b| near(&b.profile, *q))
                });
                if high > HANGS && !held && out.is_none_or(|o| high > o.1 + 1.0) {
                    out = Some((i, high));
                }
            }
        }
    }
    out
}

/// Whether a profile is within half a metre of a point.
fn near(profile: &Profile, q: Point2) -> bool {
    const BY: Mm = 500.0;
    match profile {
        Profile::Circle { center, radius } => {
            (center.x - q.x).hypotenuse(center.y - q.y) < radius + BY
        }
        Profile::Polygon { outer, .. } => {
            let all = outer.iter();
            let (x0, x1) =
                (all.clone()).fold((f64::MAX, f64::MIN), |r, a| (r.0.min(a.x), r.1.max(a.x)));
            let (y0, y1) = all.fold((f64::MAX, f64::MIN), |r, a| (r.0.min(a.y), r.1.max(a.y)));
            q.x > x0 - BY && q.x < x1 + BY && q.y > y0 - BY && q.y < y1 + BY
        }
    }
}

fn open_roofs(p: &Project, g: &Geometry, warn: &mut impl FnMut(usize, &'static str, String, &str)) {
    // an import does not say which holes are shafts
    if free(p) {
        return;
    }
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Opening(o) = &e.data else {
            continue;
        };
        let (OpeningHost::Slab { slab, .. }, Some(hole)) = (&o.host, g.items[i].solids.first())
        else {
            continue;
        };
        let (Some(c), z) = (middle(hole), hole.z1) else {
            continue;
        };
        let over = |s: &Prism| match &s.profile {
            Profile::Polygon { outer, holes } => {
                inside(c, outer) && !holes.iter().any(|h| inside(c, h))
            }
            Profile::Circle { center, radius } => {
                (c.x - center.x).hypotenuse(c.y - center.y) < *radius
            }
        };
        if p.shafts.iter().any(|s| inside(c, &s.outline(p))) {
            continue;
        }
        let all = || p.elements.iter().zip(&g.items);
        let near = |it: &bimowl_geom::Item| {
            let round = |s: &Slope| match &hole.profile {
                Profile::Polygon { outer, .. } => (0..=20)
                    .any(|k| inside(s.line.at(s.length() * f64::from(k) / 20.0, 0.0).0, outer)),
                Profile::Circle { center, radius } => (0..=20).any(|k| {
                    let q = s.line.at(s.length() * f64::from(k) / 20.0, 0.0).0;
                    (q.x - center.x).hypotenuse(q.y - center.y) < *radius
                }),
            };
            it.slope.as_ref().is_some_and(round)
        };
        let reason = all().any(|(x, it)| match x.kind() {
            // another floor or roof, however it lies
            Kind::Slab => {
                let z = |l: &str| p.level(l).map(|l| l.elevation);
                let up = z(&x.level) > z(&e.level) || x.level == e.level && x.name != *slab;
                let lies = it.pitched.as_ref().is_some_and(|r| match &r.plan {
                    Profile::Polygon { outer, .. } => inside(c, outer),
                    Profile::Circle { .. } => false,
                });
                up && (lies || it.solids.iter().any(over))
            }
            // it winds down, or runs through
            Kind::Ramp => near(it),
            Kind::Stair => {
                matches!(&x.data, ElementData::Stair(s) if s.to_level == e.level)
                    && it.solids.iter().any(|s| match &s.profile {
                        Profile::Polygon { outer, .. } => match &hole.profile {
                            Profile::Polygon { outer: h, .. } => overlap(outer, h),
                            Profile::Circle { .. } => over(s),
                        },
                        Profile::Circle { .. } => false,
                    })
            }
            // a skylight someone laid into it
            Kind::Window => it.pitched.as_ref().is_some_and(|r| match &r.plan {
                Profile::Polygon { outer, .. } => inside(c, outer),
                Profile::Circle { .. } => false,
            }),
            _ => false,
        });
        let ring = |s: &Prism| match &s.profile {
            Profile::Polygon { outer, .. } => outer.clone(),
            Profile::Circle { .. } => Vec::new(),
        };
        let edge = ring(hole);
        // walls that stand on two of its sides or more
        let sides = (0..edge.len())
            .map(|k| (edge[k], edge[(k + 1) % edge.len()]))
            .map(|(a, b)| Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0))
            .filter(|m| {
                let out = |k: f64| Point2::new(m.x + (m.x - c.x) * k, m.y + (m.y - c.y) * k);
                let d = (m.x - c.x).hypotenuse(m.y - c.y).max(1.0);
                all().any(|(x, it)| {
                    x.kind() == Kind::Wall
                        && it.solids.iter().any(|s| {
                            let v = ring(s);
                            s.z1 > z + BESIDE
                                && s.z0 < z + BESIDE
                                && [-1.5, 0.5, 1.5]
                                    .iter()
                                    .any(|n| inside(out(n * BESIDE / d), &v))
                        })
                })
            })
            .count();
        // what lies under it: the first floor or room below
        let mut under: Vec<(Mm, usize)> = Vec::new();
        for (j, (x, it)) in all().enumerate() {
            let low = it.solids.iter().find(|s| s.z0 < hole.z0 - TOUCH && over(s));
            if let (Kind::Space, Some(s)) = (x.kind(), low) {
                under.push((s.z0, j));
            }
        }
        let room = under.iter().max_by(|a, b| a.0.total_cmp(&b.0));
        let (Some((_, room)), false) = (room, reason || sides >= 2) else {
            continue;
        };
        let outside = [
            "court",
            "courtyard",
            "garden",
            "terrace",
            "balcony",
            "patio",
        ];
        if matches!(&p.elements[*room].data, ElementData::Space(s) if outside.contains(&s.usage.as_str()))
        {
            continue;
        }
        let msg = format!(
            "{} leaves {} open to the rain: nothing lies over it",
            e.id(),
            p.elements[*room].id()
        );
        let hint = "leave it out over a lift; for a skylight, a window that lies in the slab instead: `forms roofs`";
        warn(i, "W0564", msg, hint);
    }
}

/// W0557: a balcony one reaches only by doors without glass, from a room that has no window to that
/// side and no skylight either: the room is dark, and that is hardly ever meant.
fn dark_balconies(
    p: &Project,
    g: &Geometry,
    warn: &mut impl FnMut(usize, &'static str, String, &str),
) {
    let outline = |i: usize| match g.items[i].solids.first().map(|s| &s.profile) {
        Some(Profile::Polygon { outer, .. }) => Some(outer),
        _ => None,
    };
    // through the wall and some way on, for walls beside their axis
    let past = |q: Point2, u: (f64, f64)| {
        [1.0, 3.0, 5.0].map(|k| Point2::new(q.x + u.0 * BESIDE * k, q.y + u.1 * BESIDE * k))
    };
    // the middle of something in a wall and the direction through the wall
    let through = |i: usize| {
        let v = outline(i)?;
        let q = middle(g.items[i].solids.first()?)?;
        let long = (0..v.len())
            .map(|k| (v[k], v[(k + 1) % v.len()]))
            .map(|(a, b)| (b.x - a.x, b.y - a.y))
            .max_by(|a, b| a.0.hypotenuse(a.1).total_cmp(&b.0.hypotenuse(b.1)))?;
        let n = long.0.hypotenuse(long.1).max(1.0);
        Some((q, (-long.1 / n, long.0 / n)))
    };
    let of = |level: &str, kind: Kind| -> Vec<usize> {
        let all = p.numbered_on(level);
        all.filter(|(_, e)| e.kind() == kind)
            .map(|(i, _)| i)
            .collect()
    };
    let clear = |i: usize| match &p.elements[i].data {
        ElementData::Door(d) => p
            .types
            .door
            .get(&d.door_type)
            .is_some_and(|t| t.frame.glass),
        ElementData::Wall(_) => g.items[i].material == "glass",
        _ => true,
    };
    for (i, e) in p.elements.iter().enumerate() {
        let (ElementData::Slab(s), Some(floor)) = (&e.data, outline(i)) else {
            continue;
        };
        if !s.balcony {
            continue;
        }
        let onto = |q: Point2, u: (f64, f64)| past(q, u).iter().any(|x| inside(*x, floor));
        let back = |u: (f64, f64)| (-u.0, -u.1);
        // its doors, each with the way out
        let doors: Vec<(usize, Point2, (f64, f64))> = of(&e.level, Kind::Door)
            .into_iter()
            .filter_map(|d| through(d).map(|(q, u)| (d, q, u)))
            .filter_map(|(d, q, u)| {
                let u = [u, back(u)].into_iter().find(|u| onto(q, *u))?;
                Some((d, q, u))
            })
            .collect();
        let Some(&(d, q, u)) = doors.first() else {
            continue;
        };
        if doors.iter().any(|x| clear(x.0)) {
            continue;
        }
        let rooms = of(&e.level, Kind::Space);
        let room = rooms
            .into_iter()
            .find(|r| outline(*r).is_some_and(|v| past(q, back(u)).iter().any(|x| inside(*x, v))));
        let Some((own, room)) = room.and_then(|r| Some((r, outline(r)?))) else {
            continue;
        };
        let light = [Kind::Window, Kind::Door, Kind::Wall].iter().any(|k| {
            of(&e.level, *k).into_iter().filter(|x| clear(*x)).any(|x| {
                // glass that looks the same way out of the same room
                through(x).is_some_and(|(q, v)| {
                    (u.0 * v.0 + u.1 * v.1).abs() > 0.7
                        && past(q, back(u)).iter().any(|x| inside(*x, room))
                        && !past(q, u).iter().any(|x| inside(*x, room))
                })
            })
        });
        // or a skylight in the roof over it
        let sky = |x: &bimowl_geom::Item| {
            let face = x.pitched.as_ref().and_then(|r| r.faces.first());
            x.kind == Kind::Window
                && face
                    .is_some_and(|f| bimowl_homes::under(p, g, f.at, f.bottom(f.at)) == Some(own))
        };
        if !light && !g.items.iter().any(sky) {
            let door = p.elements[d].type_name().unwrap_or("D").to_string();
            let msg = format!(
                "no light from balcony {}: its door {door} has no glass",
                e.id()
            );
            let hint = format!("give the door type glass: type door {door} … infill glass");
            warn(i, "W0557", msg, &hint);
        }
    }
}

/// W0560: a column on the highest level with nothing on its head: the columns of a floor repeated
/// on the roof, over columns below. One warning for each statement.
fn bare_columns(
    p: &Project,
    g: &Geometry,
    origins: &[(String, u32, u32)],
    warn: &mut impl FnMut(usize, &'static str, String, &str),
) {
    let Some(top) = p.levels.iter().map(|l| l.elevation).reduce(f64::max) else {
        return;
    };
    // rooms below and none up here: a roof, not a frame that is still being drawn
    let rooms = |high: bool| {
        p.elements.iter().any(|e| {
            e.kind() == Kind::Space
                && p.level(&e.level)
                    .is_some_and(|l| (l.elevation >= top) == high)
        })
    };
    if rooms(true) || !rooms(false) {
        return;
    }
    let mut bare: Vec<(usize, usize)> = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let high = p.level(&e.level).is_some_and(|l| l.elevation >= top);
        if e.kind() != Kind::Column || !high {
            continue;
        }
        let Some(head) = g.items[i]
            .solids
            .iter()
            .max_by(|a, b| a.z1.total_cmp(&b.z1))
        else {
            continue;
        };
        let Some(at) = middle(head) else { continue };
        let reach = |v: &[Point2]| {
            let side = |of: fn(&Point2) -> f64, x: f64| {
                let (lo, hi) = v
                    .iter()
                    .map(of)
                    .fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q), b.max(q)));
                x > lo - BESIDE && x < hi + BESIDE
            };
            side(|q| q.x, at.x) && side(|q| q.y, at.y)
        };
        let carried = |j: usize| {
            let it = &g.items[j];
            let on = |s: &Prism| match &s.profile {
                Profile::Polygon { outer, .. } => {
                    s.z1 > head.z1 - 1.0 && s.z0 < head.z1 + 50.0 && reach(outer)
                }
                _ => false,
            };
            let kind = p.elements[j].kind();
            j != i
                && matches!(kind, Kind::Beam | Kind::Slab | Kind::Column | Kind::Wall)
                && (it.solids.iter().any(on) || kind == Kind::Slab && it.pitched.is_some())
        };
        // a storey repeated, not columns of the roof's own
        let below = |j: usize| {
            let foot = g.items[j].solids.first();
            p.elements[j].kind() == Kind::Column
                && p.level(&p.elements[j].level)
                    .is_some_and(|l| l.elevation < top)
                && foot
                    .and_then(middle)
                    .is_some_and(|q| (q.x - at.x).hypotenuse(q.y - at.y) < BESIDE)
        };
        let all = 0..g.items.len();
        if !all.clone().any(below) || all.clone().any(carried) {
            continue;
        }
        let same = |j: usize| origins.get(j) == origins.get(i);
        match bare.iter_mut().find(|(j, _)| same(*j)) {
            Some((_, n)) => *n += 1,
            None => bare.push((i, 1)),
        }
    }
    for (i, n) in bare {
        let more = match n {
            1 => String::new(),
            _ => format!(" and {} more", n - 1),
        };
        let verb = if n == 1 { "carries" } else { "carry" };
        let msg = format!(
            "column {}{more} on the highest level {verb} nothing",
            p.elements[i].id()
        );
        let hint = "leave them out of the roof's template; if they carry a roof, give it a level of its own";
        warn(i, "W0560", msg, hint);
    }
}

/// Middle of a prism in plan.
fn middle(s: &Prism) -> Option<Point2> {
    let Profile::Polygon { outer, .. } = &s.profile else {
        return None;
    };
    let n = outer.len() as f64;
    let sum = |f: fn(&Point2) -> f64| outer.iter().map(f).sum::<f64>() / n;
    Some(Point2::new(sum(|q| q.x), sum(|q| q.y)))
}

/// How much of something a camera does not see.
type Hidden = fn(&Project, &Geometry, &shots::Camera) -> f64;

mod access;
mod falls;
mod fit;
mod flights;
pub mod flow;
mod homes;
mod lifts;
mod limits;
pub mod people;
mod rain;
mod rooms;
mod street;
mod usable;
mod ways;

pub use ways::{Way, ways};

pub mod clash;
pub use clash::{Clash, clashes};
pub use usable::{Gap, Trial};

/// W0528: something stands in a shaft; W0529: a storey from which one cannot reach into it.
fn shafts(p: &Project, g: &Geometry, warn: &mut impl FnMut(usize, &'static str, String, &str)) {
    for s in &p.shafts {
        let ring = s.outline(p);
        let level = |l: Option<&String>| p.level(l?).map(|x| x.elevation);
        let (Some(foot), Some(top)) = (level(s.levels.first()), level(s.levels.last())) else {
            continue;
        };
        // along its own sides: it may stand at an angle
        let [o, a, _, b] = ring[..] else {
            continue;
        };
        let side = |q: Point2| {
            let l = (q.x - o.x).hypotenuse(q.y - o.y);
            let u = Point2::new((q.x - o.x) / l.max(1e-9), (q.y - o.y) / l.max(1e-9));
            (l, u)
        };
        let ((w, u), (h, v)) = (side(a), side(b));
        let at = |x: f64, y: f64| Point2::new(o.x + u.x * x + v.x * y, o.y + u.y * x + v.y * y);
        for (i, it) in g.items.iter().enumerate() {
            let stands = match it.kind {
                Kind::Wall | Kind::Beam | Kind::Column | Kind::Slab => true,
                // one without a medium is a stair well or for lifts
                Kind::Stair | Kind::Ramp => !s.media.is_empty(),
                // a void by hand where the shaft has opened the floor already
                Kind::Opening => {
                    let name = p.elements[i].name.strip_prefix(s.name.as_str());
                    matches!(&p.elements[i].data, ElementData::Opening(o)
                        if matches!(o.host, OpeningHost::Slab { .. }))
                        && !name.is_some_and(|r| r.is_empty() || r.starts_with('.'))
                }
                _ => false,
            };
            if !stands {
                continue;
            }
            // walls and beams may stand on its edge
            let d = width(p, i) / 2.0 + 2.0 * TOUCH;
            if w <= 2.0 * d || h <= 2.0 * d {
                continue;
            }
            let clear = [at(d, d), at(w - d, d), at(w - d, h - d), at(d, h - d)];
            let within = |s: &Prism| {
                s.z1 > foot + TOUCH
                    && s.z0 < top - TOUCH
                    && match &s.profile {
                        Profile::Polygon { outer, holes } => {
                            overlap(outer, &clear) && !holes.iter().any(|h| covers(h, &clear))
                        }
                        Profile::Circle { center: c, radius } => {
                            let q = Point2::new(c.x - o.x, c.y - o.y);
                            let (x, y) = (q.x * u.x + q.y * u.y, q.x * v.x + q.y * v.y);
                            (x.clamp(d, w - d) - x).hypotenuse(y.clamp(d, h - d) - y) < *radius - d
                        }
                    }
            };
            if it.solids.iter().any(within) {
                let (what, hint) = match it.kind {
                    Kind::Slab => (
                        "covers a part of",
                        "keep the shaft inside one slab, or end the slab beside it",
                    ),
                    Kind::Opening => (
                        "opens the floor again in",
                        "remove the void: the shaft makes it",
                    ),
                    _ => (
                        "stands in",
                        "move one of them; beside the shaft or on its edge is fine",
                    ),
                };
                warn(
                    i,
                    "W0528",
                    format!("{} {what} shaft {}", it.id, s.name),
                    hint,
                );
            }
        }
        // where the line of the shaft is known from: the openings it makes
        let own = p.elements.iter().position(|e| {
            e.name == s.name
                && s.levels.contains(&e.level)
                && matches!(&e.data, ElementData::Opening(o)
                    if matches!(o.host, OpeningHost::Slab { .. }))
        });
        let Some(own) = own.filter(|_| !s.media.is_empty()) else {
            continue;
        };
        // the casing of a single stack: it opens where a piece joins it
        if w.max(h) <= CASING {
            continue;
        }
        let into = |i: usize| {
            let host = match &p.elements[i].data {
                ElementData::Door(d) => &d.wall,
                ElementData::Opening(Opening {
                    host: OpeningHost::Wall { wall, .. },
                }) => wall,
                _ => return false,
            };
            let at = g.items[i].solids.first().and_then(middle);
            let wall = p
                .elements_on(&p.elements[i].level)
                .find_map(|w| match &w.data {
                    ElementData::Wall(x) if w.name == *host => p.types.wall.get(&x.wall_type),
                    _ => None,
                });
            let reach = wall.map_or(0.0, |t| t.thickness) + 2.0 * TOUCH;
            at.is_some_and(|q| {
                let out = |v: Mm, lo: Mm, hi: Mm| (lo - v).max(v - hi);
                let q = Point2::new(q.x - o.x, q.y - o.y);
                let (x, y) = (q.x * u.x + q.y * u.y, q.x * v.x + q.y * v.y);
                let (dx, dy) = (out(x, 0.0, w), out(y, 0.0, h));
                // beside one of its sides, not off a corner
                dx.max(dy).abs() <= reach && dx.min(dy) < 0.0
            })
        };
        let storeys = &s.levels[..s.levels.len() - 1];
        let mut open: HashSet<&str> = HashSet::new();
        for (i, e) in p.elements.iter().enumerate() {
            if storeys.contains(&e.level) && !open.contains(e.level.as_str()) && into(i) {
                open.insert(e.level.as_str());
            }
        }
        let shut: Vec<&str> = storeys.iter().map(String::as_str).collect();
        let shut: Vec<&str> = shut.into_iter().filter(|l| !open.contains(l)).collect();
        if !shut.is_empty() {
            let msg = format!(
                "shaft {} has no door or opening into it on {}",
                s.name,
                p.level_ranges(&shut)
            );
            // walls of the storey near enough for a way through one of them
            let near =
                |r: f64| Point2::new(o.x + (u.x * w + v.x * h) * r, o.y + (u.y * w + v.y * h) * r);
            let mid = near(0.5);
            let cased = p.numbered_on(shut[0]).any(|(i, e)| {
                let ElementData::Wall(x) = &e.data else {
                    return false;
                };
                p.wall_track(&x.path).is_some_and(|line| {
                    let (a, b) = line.local(mid);
                    let by = (w.max(h) + width(p, i)) / 2.0 + 2.0 * TOUCH;
                    (0.0..=line.length()).contains(&a) && b.abs() <= by
                })
            });
            let hint = match cased {
                true => {
                    "add a door in the wall beside it, or a panel: opening in <wall> at 500 size 600x600 sill 900 as panel"
                }
                false => &boxed(p, " access 600x600"),
            };
            warn(own, "W0529", msg, hint);
        }
    }
}

/// A stair that comes out on the last level of the model, where nothing is over its hole. `None`: none does.
pub fn open_roof(p: &Project, g: &Geometry) -> Option<String> {
    let all = in_rain(p, g);
    let first = p.elements[*all.first()?].id();
    let more = match all.len() {
        1 => String::new(),
        n => format!(" and {} more", n - 1),
    };
    let last = p.own_levels().next_back()?;
    let verb = if all.len() == 1 { "comes" } else { "come" };
    Some(format!(
        "note: {first}{more} {verb} out on {} through an open hole, rain falls in: `bimowl stairs <model> --mend --write` puts a small house over it",
        last.name
    ))
}

/// The stairs that come out on the topmost storey, a bare roof, with no roof of a house over them.
pub fn in_rain(p: &Project, g: &Geometry) -> Vec<usize> {
    let Some(last) = p.own_levels().next_back() else {
        return vec![];
    };
    let on = |k: Kind| {
        p.elements
            .iter()
            .any(|e| e.level == last.name && e.kind() == k)
    };
    // a room there has a roof of its own
    if !on(Kind::Slab) || on(Kind::Space) {
        return vec![];
    }
    let over = |q: Point2| {
        let heads = p.levels.iter().filter(|l| l.stairhead);
        let mut slabs = heads.flat_map(|l| {
            (g.items.iter()).filter(|i| i.kind == Kind::Slab && i.id.level() == l.name)
        });
        slabs.any(|i| {
            i.solids.iter().any(|s| match &s.profile {
                Profile::Polygon { outer, .. } => inside(q, outer),
                Profile::Circle { .. } => false,
            })
        })
    };
    let wet = |e: &Element| {
        let ElementData::Stair(s) = &e.data else {
            return false;
        };
        let ends = p.grid.resolve(&s.start).zip(p.grid.resolve(&s.end));
        let under = ends.is_some_and(|(a, b)| {
            over(Point2::new(
                f64::midpoint(a.x, b.x),
                f64::midpoint(a.y, b.y),
            ))
        });
        s.to_level == last.name && !under
    };
    let all = p.elements.iter().enumerate();
    all.filter(|(_, e)| wet(e)).map(|(i, _)| i).collect()
}

/// A line that names the stacks which stand open in rooms people live or work in; no warning, as for
/// pipes under a ceiling.
pub fn bare_stacks(p: &Project) -> Option<String> {
    let bare = p.shafts.iter().filter_map(|s| {
        let ring = s.outline(p);
        let long = |a: Point2, b: Point2| (a.x - b.x).hypotenuse(a.y - b.y);
        let [a, b, c, _] = ring[..] else {
            return None;
        };
        let slim = long(a, b).max(long(b, c)) <= CASING && !s.media.is_empty();
        if !slim {
            return None;
        }
        let rooms = in_sight(p, s, &ring);
        (!rooms.is_empty()).then(|| format!("{} in {}", s.name, rooms.join(", ")))
    });
    let bare: Vec<String> = bare.collect();
    let word = thinnest(p);
    (!bare.is_empty()).then(|| {
        format!("note: shafts stand open in rooms: {}; `cased {word}` at the end of the line of each boxes it in", bare.join("; "))
    })
}

/// The name of the thinnest type of wall.
pub fn thinnest(p: &Project) -> &str {
    let all = p.types.wall.iter();
    let thin = all.min_by(|a, b| a.1.thickness.total_cmp(&b.1.thickness));
    thin.map_or("<wall type>", |x| x.0.as_str())
}

/// The end of the line of a shaft that boxes it in, with the thinnest wall there is.
fn boxed(p: &Project, access: &str) -> String {
    let word = thinnest(p);
    format!("it stands open in a room: end its line with `cased {word}{access}`")
}

/// Uses of rooms besides those one lives in where nobody wants to see a stack.
const SEEN: [&str; 8] = [
    "bath", "bathroom", "shower", "wc", "hall", "entrance", "corridor", "dressing",
];

/// The rooms people live or work in, or go through, where a side of a shaft stands open.
fn in_sight(p: &Project, s: &Shaft, ring: &[Point2]) -> Vec<String> {
    let mid = Point2::new((ring[0].x + ring[2].x) / 2.0, (ring[0].y + ring[2].y) / 2.0);
    let mut out = Vec::new();
    let up = |l: &String| p.level(l).map_or(0.0, |x| x.elevation);
    for two in s.levels.windows(2) {
        let level = &two[0];
        // one from an IFC says its height, up to the slab
        let whole = up(&two[1]) - up(level) - SLAB;
        let walls = p.elements_on(level).filter_map(|e| match &e.data {
            ElementData::Wall(w) if w.height.is_none_or(|h| h > whole) => {
                let t = p.types.wall.get(&w.wall_type)?;
                Some((p.wall_track(&w.path)?, t.thickness))
            }
            _ => None,
        });
        let walls: Vec<_> = walls.collect();
        let shut = |k: usize| {
            let ends = (ring[k], ring[(k + 1) % 4]);
            let by = |w: &(Track, Mm)| Shaft::closed(ends, mid, &w.0, w.1).is_some();
            walls.iter().any(by)
        };
        if (0..4).all(shut) {
            continue;
        }
        let room = p.elements_on(level).find(|e| match &e.data {
            ElementData::Space(x) => {
                let at = x.boundary.iter().filter_map(|a| p.grid.resolve(a));
                let usage = x.usage.as_str();
                (limits::LIVED.contains(&usage) || SEEN.contains(&usage))
                    && inside(mid, &at.collect::<Vec<_>>())
            }
            _ => false,
        });
        out.extend(room.map(|e| e.id().to_string()));
    }
    out
}

/// The least height between a ramp and a slab or beam above it, and that element.
/// Least height over the steps of stair `i` under slabs, beams and other stairs, and which.
fn over_steps(g: &Geometry, i: usize) -> Option<(Mm, usize)> {
    let mut points = Vec::new();
    for s in &g.items[i].solids {
        let Profile::Polygon { outer, .. } = &s.profile else {
            continue;
        };
        let n = outer.len().max(1) as f64;
        let sum = |f: fn(&Point2) -> f64| outer.iter().map(f).sum::<f64>() / n;
        let mid = Point2::new(sum(|q| q.x), sum(|q| q.y));
        points.push((mid, s.z1));
        // a little inside: the edge of the hole may stand right over the edge of the step
        let near = |q: &Point2| {
            let k = 1.0 - 20.0 / (q.x - mid.x).hypotenuse(q.y - mid.y).max(21.0);
            Point2::new(mid.x + (q.x - mid.x) * k, mid.y + (q.y - mid.y) * k)
        };
        points.extend(outer.iter().map(|q| (near(q), s.z1)));
    }
    let top = points.iter().map(|x| x.1).fold(0.0, f64::max);
    let foot = points.iter().map(|x| x.1).fold(f64::MAX, f64::min);
    let mut best: Option<(Mm, usize)> = None;
    for (j, it) in g.items.iter().enumerate() {
        let over = matches!(it.kind, Kind::Slab | Kind::Beam | Kind::Stair);
        if j == i || !over || it.pitched.is_some() {
            continue;
        }
        // the slab or the strings of a stair too
        let leaning = it.parts.iter().filter(|_| it.kind == Kind::Stair);
        let leaning: Vec<Prism> = (leaning.flat_map(|x| &x.rakes))
            .flat_map(|r| r.slices())
            .collect();
        let all = it.solids.iter().chain(&leaning);
        for s in all.filter(|s| s.z0 < top + OVER_STEPS * 2.0) {
            // below every step, or not nearer than what is found
            if s.z0 < foot || best.is_some_and(|b| s.z0 - top >= b.0) {
                continue;
            }
            let Profile::Polygon { outer, holes } = &s.profile else {
                continue;
            };
            for (q, z) in &points {
                let free = s.z0 - z;
                if free >= 0.0
                    && best.is_none_or(|b| free < b.0)
                    && inside(*q, outer)
                    && !holes.iter().any(|h| inside(*q, h))
                {
                    best = Some((free, j));
                }
            }
        }
    }
    best
}

/// The nearest wall whose face an end just misses, and by how much.
fn short(p: &Project, level: &str, wall: usize, end: Point2) -> Option<(usize, Mm)> {
    let gap = |(i, e): (usize, &Element)| {
        let ElementData::Wall(w) = &e.data else {
            return None;
        };
        let line = p.wall_track(&w.path).filter(|_| i != wall)?;
        let (u, v) = line.local(end);
        let beside = (0.0..=line.length()).contains(&u);
        let gap = v.abs() - width(p, i) / 2.0;
        (beside && (0.0..500.0).contains(&gap)).then_some((i, gap.max(1.0)))
    };
    let all = p.numbered_on(level).filter_map(gap);
    all.min_by(|a, b| a.1.total_cmp(&b.1))
}

fn headroom(g: &Geometry, r: &Slope) -> Option<(Mm, usize)> {
    let l = r.length().max(1.0);
    let half = r.width / 2.0 - 10.0;
    let n = (l / 250.0).ceil() as usize;
    let mut points = Vec::new();
    for k in 0..=n {
        // a little inside, where the head of the ramp meets the floor
        let x = (k as f64 / n as f64).clamp(10.0 / l, 1.0 - 10.0 / l);
        for side in [-half, 0.0, half] {
            let q = r.line.at(x * l, side).0;
            points.push((q, r.top(q)));
        }
    }
    let mut best: Option<(Mm, usize)> = None;
    for (j, it) in g.items.iter().enumerate() {
        if !matches!(it.kind, Kind::Slab | Kind::Beam) && !it.kind.is_run() {
            continue;
        }
        for s in it
            .solids
            .iter()
            .filter(|s| s.z0 > r.za && s.z0 < r.zb + 10_000.0)
        {
            let Profile::Polygon { outer, holes } = &s.profile else {
                continue;
            };
            for (q, top) in &points {
                // what it runs into is a clash or its own support
                let free = s.z0 - top;
                if free >= 0.0
                    && best.is_none_or(|b| free < b.0)
                    && inside(*q, outer)
                    && !holes.iter().any(|h| inside(*q, h))
                {
                    best = Some((free, j));
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests;
