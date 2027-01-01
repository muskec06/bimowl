// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A strip of the building at 1:20 from its footing to its roof, cut through an outer wall: what lies
//! between two joints is broken short, storeys that are alike are drawn once, and what is cut is named with
//! its layers. The strip is a section (`section.rs`); nothing is drawn that the model does not know.

mod joint;

use crate::lists::{GAP, List, ROW, TALL, wide};
use crate::{Drawing, Paper, Prim, Shape, say};
use bimowl_core::model::{ElementData, Kind, Layer, Mm, OpeningHost, Point2, Project, Track};
use bimowl_geom::Geometry;
use bimowl_geom::poly::inside;
use bimowl_heat::{Envelope, From, Part, envelope};

/// The scale one asks for, and those for walls too high for the largest paper.
const SCALES: [f64; 3] = [20.0, 25.0, 50.0];
/// What is shown on either side of the wall.
const OUT: Mm = 700.0;
const IN: Mm = 900.0;
/// Round each edge so much stays, where there is room; pieces nearer than `CLOSE` are one.
const ROUND: [Mm; 4] = [350.0, 250.0, 180.0, 120.0];
const CLOSE: Mm = 300.0;
/// Under a floor so much stays of a storey that is left out.
const UNDER: Mm = 600.0;
/// Rows for the notes and for words that stand out over the strip.
const SPARE: f64 = 6.0;
/// How deep the ground is shown.
const EARTH: Mm = 300.0;
/// Between two pieces, in mm on paper.
const BREAK: Mm = 4.0;

/// An outer wall, where it is cut and which way is in.
struct Cut {
    name: String,
    at: Point2,
    into: Point2,
    thick: Mm,
}

/// How good a wall is to cut, its line, where on it, and whether outside is on its left.
type Best = ((bool, i64, i64), Track, Mm, bool);

/// The types of outer walls, those that lose most heat first.
pub fn types(p: &Project, e: &Envelope) -> Vec<String> {
    let of = e
        .lines
        .iter()
        .filter(|l| matches!(l.part, Part::Wall | Part::Glass));
    let known = of.filter(|l| p.types.wall.contains_key(&l.type_name));
    known.map(|l| l.type_name.clone()).collect()
}

/// The types of windows in outer walls.
pub fn windows(p: &Project, g: &Geometry) -> Vec<String> {
    joint::types(p, g)
}

/// A sheet per type of outer wall and of window in one, or for the types of that name.
pub fn lists(p: &Project, g: &Geometry, only: Option<&str>) -> Vec<List> {
    let e = envelope(p, g);
    let list = |name: String, d: Drawing| List {
        name,
        sheets: vec![d],
        csv: String::new(),
    };
    let asked = |t: &String| only.is_none_or(|o| o == t);
    let walls = types(p, &e).into_iter().filter(asked);
    let walls = walls.filter_map(|t| {
        let c = cut(p, g, &e, &t)?;
        Some(list(format!("detail-{t}"), sheet(p, g, &e, &c)?))
    });
    let panes: Vec<String> = match only {
        Some(o) => vec![o.to_string()],
        None => windows(p, g),
    };
    let panes = panes.into_iter().filter_map(|t| {
        let d = joint::sheet(p, g, &e, &t)?;
        Some(list(format!("detail-window-{t}"), d))
    });
    walls.chain(panes).collect()
}

/// Where to cut a type: through a window of its lowest wall that has one, else through the middle of its
/// longest wall down there.
fn cut(p: &Project, g: &Geometry, e: &Envelope, name: &str) -> Option<Cut> {
    let line = (e.lines.iter())
        .find(|l| matches!(l.part, Part::Wall | Part::Glass) && l.type_name == name)?;
    let height = |i: usize| p.level(&p.elements[i].level).map_or(0.0, |l| l.elevation);
    let outward = bimowl_geom::outward(p, g);
    // with a window first, then low, then long
    let mut best: Option<Best> = None;
    for &i in &line.elements {
        let ElementData::Wall(w) = &p.elements[i].data else {
            continue;
        };
        let Some(track) = p
            .wall_track(&w.path)
            .filter(|_| g.items[i].pitched.is_none())
        else {
            continue;
        };
        let Some(outside) = outward[i] else { continue };
        let long = track.length();
        let window = widest(p, i);
        let at = window.map_or(long / 2.0, |x| x.0 + x.1 / 2.0);
        let rank = (window.is_some(), -(height(i) as i64), long as i64);
        if best.as_ref().is_none_or(|b| rank > b.0) {
            best = Some((rank, track, at, outside));
        }
    }
    let (_, track, at, outside) = best?;
    let thick = p.types.wall.get(name)?.thickness;
    let (q, _) = track.at(at, 0.0);
    let (r, _) = track.at(at, 1.0);
    let side = Point2::new(r.x - q.x, r.y - q.y);
    // `side` is the left of the wall
    let into = match outside {
        true => Point2::new(-side.x, -side.y),
        false => side,
    };
    Some(Cut {
        name: name.to_string(),
        at: q,
        into,
        thick,
    })
}

/// The widest window of a wall: where it begins and how wide it is.
fn widest(p: &Project, wall: usize) -> Option<(Mm, Mm)> {
    let w = &p.elements[wall];
    let on = p.numbered_on(&w.level).filter_map(|(_, e)| match &e.data {
        ElementData::Window(x) if x.wall == w.name => {
            Some((x.at, p.types.window.get(&x.window_type)?.width))
        }
        ElementData::Opening(o) => match &o.host {
            OpeningHost::Wall {
                wall,
                at,
                width,
                sill,
                ..
            } if *wall == w.name && *sill > 0.0 => Some((*at, *width)),
            _ => None,
        },
        _ => None,
    });
    on.max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.total_cmp(&a.0)))
}

/// What a strip keeps of heights: pieces from below, each with how far down it moves.
struct Pieces(Vec<(Mm, Mm, Mm)>);

impl Pieces {
    /// Round the edges, without storeys that are as the one below.
    fn of(edges: &[Mm], gone: &[(Mm, Mm)], round: Mm, gap: Mm) -> Pieces {
        let mut kept: Vec<(Mm, Mm)> = Vec::new();
        let mut put = |a: Mm, b: Mm| match kept.last_mut() {
            Some(l) if a - l.1 <= CLOSE => l.1 = l.1.max(b),
            _ => kept.push((a, b)),
        };
        let (low, top) = (edges[0], edges[edges.len() - 1]);
        // the floor over a storey that is left out stays, with what hangs under it
        let gone: Vec<(Mm, Mm)> = (gone.iter().map(|(a, b)| (a + round, b - UNDER)))
            .filter(|(a, b)| a < b)
            .collect();
        for z in edges {
            if !gone.iter().any(|(a, b)| a < z && z < b) {
                put((z - round).max(low), (z + round).min(top));
            }
        }
        // a piece ends where a storey that is left out begins
        let mut out = Vec::new();
        let mut down = 0.0;
        let mut last: Option<Mm> = None;
        for (a, b) in kept {
            let mut from = a;
            let mut parts = Vec::new();
            for (c, d) in &gone {
                if *c < b && *d > from {
                    if *c > from {
                        parts.push((from, *c));
                    }
                    from = *d;
                }
            }
            if from < b {
                parts.push((from, b));
            }
            for (a, b) in parts {
                if let Some(l) = last {
                    down += a - l - gap;
                }
                out.push((a, b, down));
                last = Some(b);
            }
        }
        Pieces(out)
    }

    fn high(&self) -> Mm {
        let last = self.0.last().map_or(0.0, |x| x.1 - x.2);
        last - self.0.first().map_or(0.0, |x| x.0)
    }

    /// Where a height is drawn, if it is.
    fn at(&self, z: Mm) -> Option<Mm> {
        let on = |x: &&(Mm, Mm, Mm)| x.0 - 0.01 <= z && z <= x.1 + 0.01;
        self.0.iter().find(on).map(|x| z - x.2)
    }
}

fn corners(s: &Shape) -> Vec<Point2> {
    match s {
        Shape::Line(a, b) => vec![*a, *b],
        Shape::Polygon(v) | Shape::Hatch(v, _) => v.clone(),
        _ => Vec::new(),
    }
}

/// Lowest and highest of a shape.
fn heights(s: &Shape) -> (Mm, Mm) {
    let v = corners(s);
    let ys = v.iter().map(|q| q.y);
    (
        ys.clone().fold(f64::MAX, f64::min),
        ys.fold(f64::MIN, f64::max),
    )
}

/// The part of a filled shape between two heights.
fn between(v: &[Point2], a: Mm, b: Mm) -> Vec<Point2> {
    let half = |v: &[Point2], keep: &dyn Fn(f64) -> f64| -> Vec<Point2> {
        let mut out = Vec::new();
        for i in 0..v.len() {
            let (q, r) = (v[i], v[(i + 1) % v.len()]);
            let (x, y) = (keep(q.y), keep(r.y));
            if x >= 0.0 {
                out.push(q);
            }
            if (x > 0.0 && y < 0.0) || (x < 0.0 && y > 0.0) {
                let t = x / (x - y);
                out.push(Point2::new(q.x + (r.x - q.x) * t, q.y + (r.y - q.y) * t));
            }
        }
        out
    };
    half(&half(v, &|z| z - a), &|z| b - z)
}

/// The part of a line between two heights.
fn piece((q, r): (Point2, Point2), a: Mm, b: Mm) -> Option<(Point2, Point2)> {
    let d = r.y - q.y;
    if d.abs() < 1e-9 {
        return (q.y >= a - 0.01 && q.y <= b + 0.01).then_some((q, r));
    }
    let (s, t) = ((a - q.y) / d, (b - q.y) / d);
    let (s, t) = (s.min(t).max(0.0), s.max(t).min(1.0));
    let at = |t: f64| Point2::new(q.x + (r.x - q.x) * t, q.y + d * t);
    (t - s > 1e-9).then(|| (at(s), at(t)))
}

/// Something that is cut, and what is written about it.
struct Named {
    title: String,
    lines: Vec<String>,
    /// The point the words are about, on the drawing.
    at: Point2,
}

/// Storeys that are as the one below them, between the tops of their floors.
fn repeated(p: &Project, prims: &[Prim]) -> Vec<(Mm, Mm)> {
    let at: Vec<Mm> = p
        .levels
        .iter()
        .filter(|l| l.part.is_none())
        .map(|l| l.elevation)
        .collect();
    let storey = |a: Mm, b: Mm| -> Vec<String> {
        let mut all: Vec<String> = (prims.iter())
            .filter(|x| {
                let (low, high) = heights(&x.shape);
                high > a + 1.0 && low < b - 1.0
            })
            .map(|x| {
                let of = |q: &Point2| format!("{:.0},{:.0}", q.x, q.y.clamp(a, b) - a);
                let v: Vec<String> = corners(&x.shape).iter().map(of).collect();
                let stuff = match &x.shape {
                    Shape::Hatch(_, m) => m.as_str(),
                    _ => "",
                };
                format!("{} {stuff} {}", x.layer, v.join(" "))
            })
            .collect();
        all.sort();
        all.dedup();
        all
    };
    let each: Vec<(Mm, Mm)> = at.windows(2).map(|w| (w[0], w[1])).collect();
    let mut out: Vec<(Mm, Mm)> = Vec::new();
    // the highest one has the roof over it
    for w in each[..each.len().saturating_sub(1)].windows(2) {
        let same = storey(w[0].0, w[0].1) == storey(w[1].0, w[1].1);
        if same && !storey(w[1].0, w[1].1).is_empty() {
            match out.last_mut() {
                Some(l) if l.1 == w[1].0 => l.1 = w[1].1,
                _ => out.push(w[1]),
            }
        }
    }
    out
}

fn sheet(p: &Project, g: &Geometry, e: &Envelope, c: &Cut) -> Option<Drawing> {
    // so that in is to the right
    let look = Point2::new(-c.into.y, c.into.x);
    let zero = c.at.x * c.into.x + c.at.y * c.into.y;
    let range = (zero - c.thick / 2.0 - OUT, zero + c.thick / 2.0 + IN);
    let mut prims = crate::section::strip(p, g, (c.at, look), range);
    earth(p, g, &mut prims, range.0);
    let mut edges: Vec<Mm> = prims
        .iter()
        .filter(|x| x.layer != "A-WALL-LAYR" && !matches!(x.shape, Shape::Hatch(..)))
        .flat_map(|x| {
            let (a, b) = heights(&x.shape);
            [a, b]
        })
        .filter(|z| z.is_finite() && z.abs() < 1e9)
        .collect();
    edges.sort_by(f64::total_cmp);
    edges.dedup_by(|a, b| (*a - *b).abs() < 1.0);
    if edges.len() < 2 {
        return None;
    }
    let gone = repeated(p, &prims);
    // as much as there is room for, on the smallest paper that has it
    let mut found = None;
    'all: for n in SCALES {
        for paper in Paper::ALL {
            for round in ROUND {
                let kept = Pieces::of(&edges, &gone, round, BREAK * n);
                if kept.high() / n + SPARE * ROW <= paper.room().1 {
                    found = Some((n, paper, kept));
                    break 'all;
                }
            }
        }
    }
    let (n, paper, kept) = found?;
    let mut d = Drawing {
        title: say::say(&p.language, "{0} wall {1}", &[&p.name, &c.name]),
        language: p.language.clone(),
        paper: Paper {
            scale: Some(n),
            ..paper
        },
        ..Drawing::default()
    };
    broken(&mut d, &prims, &kept, range);
    breaks(&mut d, &kept, range, n);
    marks(p, &mut d, &prims, &kept, (range.0, n));
    let named = named(p, g, e, &prims, &kept);
    let right = range.1 + 12.0 * n;
    let bottom = kept.0.first().map_or(0.0, |x| x.0);
    words(&mut d, named, (right, n), bottom);
    let (x0, y0, ..) = extent(&d);
    let notes = [
        "Outside is on the left. Storeys that are alike are drawn once; what is left out is broken.",
        "Joints, sheets, fixings and flashings are not in the model and not drawn.",
    ];
    for (i, t) in notes.into_iter().enumerate() {
        let t = say::word(&p.language, t);
        text(&mut d, n, (x0, y0 - (2.0 + i as f64) * ROW * n), t);
    }
    Some(d)
}

/// Draws what is kept of a strip, open where it goes on.
fn broken(d: &mut Drawing, prims: &[Prim], kept: &Pieces, range: (Mm, Mm)) {
    let end = |x: Mm| (x - range.0).abs() < 0.5 || (x - range.1).abs() < 0.5;
    for x in prims {
        let id = x.id.as_deref();
        for (a, b, down) in &kept.0 {
            let to = |q: Point2| Point2::new(q.x, q.y - down);
            match &x.shape {
                Shape::Hatch(v, m) => {
                    let v = between(v, *a, *b);
                    if v.len() > 2 {
                        let v = v.into_iter().map(to).collect();
                        d.push(x.layer, id, Shape::Hatch(v, m.clone()));
                    }
                }
                Shape::Line(q, r) => {
                    if let Some((q, r)) = piece((*q, *r), *a, *b) {
                        d.push(x.layer, id, Shape::Line(to(q), to(r)));
                    }
                }
                Shape::Polygon(v) => {
                    for i in 0..v.len() {
                        let (q, r) = (v[i], v[(i + 1) % v.len()]);
                        // it goes on where the strip ends
                        if (q.x - r.x).abs() < 0.5 && end(q.x) {
                            continue;
                        }
                        if let Some((q, r)) = piece((q, r), *a, *b) {
                            d.push(x.layer, id, Shape::Line(to(q), to(r)));
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

/// Level ground outside, which a section leaves out.
fn earth(p: &Project, g: &Geometry, prims: &mut Vec<Prim>, lo: Mm) {
    let known = |x: &Prim| matches!(&x.shape, Shape::Hatch(_, m) if m == "earth");
    if p.site.ground.is_none() || prims.iter().any(known) {
        return;
    }
    let Some(l) = p
        .levels
        .iter()
        .find(|l| p.numbered_on(&l.name).next().is_some())
    else {
        return;
    };
    let z = bimowl_geom::site::earth_on(p, g, &l.name).0;
    let mut end = f64::MAX;
    for x in prims
        .iter()
        .filter(|x| matches!(x.shape, Shape::Polygon(_)))
    {
        let (a, b) = heights(&x.shape);
        if a < z && z < b + 1.0 {
            let left = corners(&x.shape)
                .iter()
                .map(|q| q.x)
                .fold(f64::MAX, f64::min);
            end = end.min(left);
        }
    }
    if end > 1e9 || end <= lo {
        return;
    }
    let q = Point2::new;
    let shape = vec![q(lo, z - EARTH), q(end, z - EARTH), q(end, z), q(lo, z)];
    let mut put = |layer, shape| {
        prims.push(Prim {
            layer,
            id: None,
            shape,
        });
    };
    put("S-SLAB-HATCH", Shape::Hatch(shape, "earth".into()));
    put("S-SLAB", Shape::Line(q(lo, z), q(end, z)));
}

/// The box round all points; texts by their middles, which are small beside a strip.
fn extent(d: &Drawing) -> (Mm, Mm, Mm, Mm) {
    let of = |x: &Prim| match &x.shape {
        Shape::Text(q, ..) | Shape::Circle(q, _) => vec![*q],
        s => corners(s),
    };
    let all = d.prims.iter().flat_map(of);
    all.fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |b, q| {
        (b.0.min(q.x), b.1.min(q.y), b.2.max(q.x), b.3.max(q.y))
    })
}

/// Text that begins at a place.
fn text(d: &mut Drawing, n: f64, (x, y): (Mm, Mm), t: &str) {
    let at = Point2::new(x + wide(t) / 2.0 * n, y);
    d.push("A-ANNO", None, Shape::Text(at, 100.0 * TALL, t.to_string()));
}

/// Two lines with a kink where something is left out.
fn breaks(d: &mut Drawing, kept: &Pieces, (lo, hi): (Mm, Mm), n: f64) {
    for w in kept.0.windows(2) {
        let (below, above) = (w[0].1 - w[0].2, w[1].0 - w[1].2);
        if above - below < 1.0 {
            continue;
        }
        let mid = (lo + hi) / 2.0;
        for z in [below, above] {
            let k = 1.5 * n;
            let at = [
                (lo - 2.0 * n, 0.0),
                (mid - k, 0.0),
                (mid - k / 2.0, 0.9 * n),
                (mid + k / 2.0, -0.9 * n),
                (mid + k, 0.0),
                (hi + 2.0 * n, 0.0),
            ];
            for v in at.windows(2) {
                let to = |q: (Mm, Mm)| Point2::new(q.0, z + q.1);
                d.push("A-ANNO", None, Shape::Line(to(v[0]), to(v[1])));
            }
        }
    }
}

/// Heights beside the strip: floors with their names, sills and heads, the foot and the top.
fn marks(p: &Project, d: &mut Drawing, prims: &[Prim], kept: &Pieces, (lo, n): (Mm, f64)) {
    let mut all: Vec<(Mm, String)> = Vec::new();
    let mut put = |z: Mm, name: &str| all.push((z, name.to_string()));
    for l in &p.levels {
        put(l.elevation, &l.name);
    }
    for x in prims {
        let (a, b) = heights(&x.shape);
        if matches!(x.layer, "A-GLAZ" | "A-DOOR") {
            put(a, "");
            put(b, "");
        }
        if x.layer == "S-FNDN" {
            put(a, "");
        }
    }
    let top = kept.0.last().map_or(0.0, |x| x.1);
    put(top, "");
    beside(p, d, all, kept, (lo, n));
}

/// Heights at the left, each once, under the first name it has.
fn beside(p: &Project, d: &mut Drawing, of: Vec<(Mm, String)>, kept: &Pieces, (lo, n): (Mm, f64)) {
    let mut all: Vec<(Mm, String)> = Vec::new();
    for (z, name) in of {
        let t = say::height(&p.language, z);
        if !all.iter().any(|x| (x.0 - z).abs() < 1.0) {
            all.push((z, format!("{name} {t}").trim_start().to_string()));
        }
    }
    let mut shown: Vec<(Mm, String)> = (all.into_iter())
        .filter_map(|(z, t)| Some((kept.at(z)?, t)))
        .collect();
    shown.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut free = f64::MIN;
    for (z, t) in shown {
        let y = z.max(free);
        free = y + ROW * 0.8 * n;
        let (a, b) = (lo - 3.0 * n, lo - 9.0 * n);
        let line = Shape::Line(Point2::new(a, z), Point2::new(b, y));
        d.push("A-ANNO", None, line);
        text(d, n, (b - wide(&t) * n - 1.0 * n, y), &t);
    }
}

/// A point in the largest part of `v` that is drawn, where nothing else lies over it if there is such a place.
fn middle(v: &[Point2], of: &Prim, prims: &[Prim], kept: &Pieces) -> Option<Point2> {
    let mut parts: Vec<(Mm, Point2, Mm)> = (kept.0.iter())
        .filter_map(|(a, b, down)| {
            let part = Shape::Polygon(between(v, *a, *b));
            let (low, high) = heights(&part);
            let xs = corners(&part).into_iter().map(|q| q.x);
            let (x0, x1) = (
                xs.clone().fold(f64::MAX, f64::min),
                xs.fold(f64::MIN, f64::max),
            );
            let mid = Point2::new((x0 + x1) / 2.0, (low + high) / 2.0);
            (high - low > 1.0).then_some((high - low, mid, *down))
        })
        .collect();
    parts.sort_by(|a, b| b.0.total_cmp(&a.0));
    let free = |q: Point2| {
        let mut others = prims.iter().filter(|x| x.id.is_some() && x.id != of.id);
        !others.any(|x| matches!(&x.shape, Shape::Polygon(v) if inside(q, v)))
    };
    let places = parts.iter().flat_map(|(high, mid, down)| {
        [0.0, 0.25, -0.25, 0.4, -0.4].map(|k| (Point2::new(mid.x, mid.y + k * high), *down))
    });
    let all: Vec<(Point2, Mm)> = places.collect();
    let one = all.iter().find(|x| free(x.0)).or(all.first())?;
    Some(Point2::new(one.0.x, one.0.y - one.1))
}

/// The U-value `heat` counts with, if any.
fn heat(p: &Project, line: Option<&bimowl_heat::Line>) -> String {
    let Some(Ok((u, from))) = line.map(|l| &l.u) else {
        return String::new();
    };
    let u = say::decimal(&p.language, format!("{u:.2}"));
    let usual = match from {
        From::Usual => format!(", {}", say::word(&p.language, "usual")),
        _ => String::new(),
    };
    format!(", U {u} W/m2K{usual}")
}

/// What is cut, each type once, from the top down.
fn named(p: &Project, g: &Geometry, e: &Envelope, prims: &[Prim], kept: &Pieces) -> Vec<Named> {
    let mut out: Vec<((String, Option<Part>), Named)> = Vec::new();
    for x in prims {
        let Shape::Polygon(v) = &x.shape else {
            continue;
        };
        if x.layer == "A-WALL-LAYR" {
            continue;
        }
        let Some(k) =
            (x.id.as_ref()).and_then(|id| g.items.iter().position(|it| it.id.to_string() == *id))
        else {
            continue;
        };
        let el = &p.elements[k];
        let Some(name) = el.type_name() else {
            continue;
        };
        let one = |material: &str, thickness: Mm| {
            vec![Layer {
                material: material.to_string(),
                thickness,
                count: 1,
                fill: None,
                studs: None,
            }]
        };
        let (thick, layers) = match el.kind() {
            Kind::Wall => match p.types.wall.get(name) {
                Some(t) if t.layers.is_empty() => (t.thickness, one(&t.material, t.thickness)),
                Some(t) => (t.thickness, t.layers.clone()),
                None => continue,
            },
            Kind::Slab => match p.types.slab.get(name) {
                Some(t) if t.layers.is_empty() => (t.thickness, one(&t.material, t.thickness)),
                Some(t) => (t.thickness, t.layers.clone()),
                None => continue,
            },
            Kind::Footing
            | Kind::Beam
            | Kind::Column
            | Kind::Window
            | Kind::Door
            | Kind::Railing => (0.0, Vec::new()),
            _ => continue,
        };
        // the same slab may be a roof and a floor
        let line = e.lines.iter().find(|l| l.elements.contains(&k));
        let key = format!("{:?} {name}", el.kind());
        let key = (key, line.map(|l| l.part));
        if out.iter().any(|o| o.0 == key) {
            continue;
        }
        let Some(at) = middle(v, x, prims, kept) else {
            continue;
        };
        let what = match el.kind() {
            Kind::Wall => "wall",
            Kind::Slab => "slab",
            Kind::Footing => "footing",
            Kind::Beam => "beam",
            Kind::Column => "column",
            Kind::Door => "door",
            Kind::Railing => "railing",
            _ => "window",
        };
        let mut title = format!("{} {name}", say::word(&p.language, what));
        if thick > 0.0 {
            title += &format!(", {thick} mm");
        }
        title += &heat(p, line);
        let lines = (layers.iter())
            .map(|l| {
                let mut t = say::stuff(p, &l.material);
                if let Some(w) = &l.studs {
                    t += &format!(" ({})", say::stuff(p, w));
                }
                if let Some(f) = &l.fill {
                    t += &format!(" + {}", say::stuff(p, f));
                }
                match l.count {
                    1 => format!("{} {t}", l.thickness),
                    c => format!("{c} x {} {t}", l.thickness),
                }
            })
            .collect();
        out.push((key, Named { title, lines, at }));
    }
    let known: Vec<String> = (out.iter())
        .filter(|o| o.0.1.is_some())
        .map(|o| o.0.0.clone())
        .collect();
    out.retain(|o| o.0.1.is_some() || !known.contains(&o.0.0));
    let mut out: Vec<Named> = out.into_iter().map(|x| x.1).collect();
    out.sort_by(|a, b| b.at.y.total_cmp(&a.at.y));
    out
}

/// Words to the right, each as near as it can be to what it is about, with a line to it.
fn words(d: &mut Drawing, all: Vec<Named>, (x, n): (Mm, f64), bottom: Mm) {
    let high = |w: &Named| (ROW * (1 + w.lines.len()) as f64 + GAP / 2.0) * n;
    let whole: Mm = all.iter().map(high).sum();
    // from the top down, but never so low that the rest does not fit
    let mut left = whole;
    let mut free = f64::MAX;
    for w in all {
        let h = high(&w);
        let top = (w.at.y + ROW / 2.0 * n).max(bottom + left).min(free);
        left -= h;
        free = top - h;
        let y = top - ROW / 2.0 * n;
        let knee = Point2::new(x - 5.0 * n, y);
        d.push("A-ANNO", None, Shape::Line(w.at, knee));
        d.push(
            "A-ANNO",
            None,
            Shape::Line(knee, Point2::new(x - 1.0 * n, y)),
        );
        d.push("A-ANNO", None, Shape::Circle(w.at, 0.5 * n));
        text(d, n, (x, y), &w.title);
        for (i, l) in w.lines.iter().enumerate() {
            text(d, n, (x + 3.0 * n, y - ROW * 0.9 * (i + 1) as f64 * n), l);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{FsLoader, load_sources};

    fn sheets(model: &str) -> Vec<Drawing> {
        let root = env!("CARGO_MANIFEST_DIR");
        let path = format!("{root}/../../examples/{model}/main.bimowl");
        let p = load_sources(&path, &FsLoader).project.expect("an example");
        let g = bimowl_geom::build(&p);
        let all = lists(&p, &g, None).into_iter();
        all.flat_map(|l| l.sheets).collect()
    }

    fn says(d: &Drawing) -> Vec<&str> {
        let texts = d.prims.iter().filter_map(|x| match &x.shape {
            Shape::Text(_, _, t) => Some(t.as_str()),
            _ => None,
        });
        texts.collect()
    }

    #[test]
    fn a_strip_names_what_it_cuts_with_its_layers() {
        let all = sheets("villa");
        // one wall, and its three windows
        assert_eq!(all.len(), 4);
        let texts = says(&all[0]);
        // as `heat` says
        for t in [
            "wall EW, 305 mm, U 0.40 W/m2K",
            "20 plaster",
            "80 wool",
            "190 masonry",
            "slab RT, 330 mm, U 0.26 W/m2K",
            "slab GF, 340 mm, U 0.39 W/m2K",
            "window W12, U 1.80 W/m2K, usual",
            "footing ST9",
            "L01 +3.100",
            "-0.740",
        ] {
            assert!(texts.contains(&t), "{t}: {texts:?}");
        }
        assert_eq!(all[0].paper.scale, Some(20.0));
    }

    #[test]
    fn sheets_stay_on_their_paper() {
        for model in ["house", "villa", "school", "residential-6", "tower-30"] {
            for d in sheets(model) {
                let n = d.paper.scale.expect("a scale");
                let (x0, y0, x1, y1) = extent(&d);
                let room = d.paper.room();
                let (w, h) = ((x1 - x0) / n, (y1 - y0) / n);
                assert!(
                    w <= room.0 && h <= room.1,
                    "{}: {w} x {h}, {room:?}",
                    d.title
                );
            }
        }
    }

    #[test]
    fn storeys_alike_are_left_out_but_for_their_floors() {
        let edges = [0.0, 2700.0, 3000.0, 5700.0, 6000.0, 8700.0, 9000.0];
        let k = Pieces::of(&edges, &[(3000.0, 6000.0)], 350.0, 80.0);
        // the slab at 6000 is there, the one at 3000 too, and what is between them is not
        for z in [3000.0, 3300.0, 5700.0, 6000.0, 9000.0] {
            assert!(k.at(z).is_some(), "{z}");
        }
        assert!(k.at(4500.0).is_none());
        let one = k.at(6000.0).unwrap() - k.at(5700.0).unwrap();
        assert!((one - 300.0).abs() < 1e-6);
    }
}
