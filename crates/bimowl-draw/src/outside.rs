// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What lies outside the building: the plot, streets, paving, pools and trees on the plan of the
//! ground floor, balconies over the garden, and the site plan (D-169).

use crate::labels::Rect;
use crate::say;
use crate::{CUT, Drawing, Prim, Shape, TEXT, drawn, labels, outline};
use bimowl_core::math::Exact;
use bimowl_core::model::{Descent, ElementData, Kind, Look, Mm, Patch, Point2, Project};
use bimowl_geom::plants::{self, Cover, Planted};
use bimowl_geom::site::{Body, meets, site as bodies, trees};
use bimowl_geom::{Geometry, Profile};

/// The layers of what lies outside.
pub(crate) const LAYERS: [&str; 11] = [
    "C-PROP", "C-SETB", "C-ROAD", "C-BLDG", "L-PVMT", "L-WALL", "L-POOL", "L-TREE", "L-FURN",
    "L-LITE", "A-OVHD",
];
/// The ground floor lies at most this far from the ground.
const NEAR: Mm = 1600.0;
/// On ground that falls one steps out of a storey where the ground is no farther from its floor.
const STEP: Mm = 600.0;
/// How far a site plan shows what is beyond the plot and its streets.
const BEYOND: Mm = 5000.0;

/// What the brief allows on the plot; the site plan shows it beside what is built.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Allowed {
    /// Kept free along each side, in mm, in the order of `Look::ALL`.
    pub back: [Option<Mm>; 4],
    /// Covered share of the plot, in per cent.
    pub coverage: Option<f64>,
    /// Floor area for each m2 of plot.
    pub ratio: Option<f64>,
}

/// South-west and north-east corner.
type Area = (Point2, Point2);

fn rect((a, b): Area) -> [Point2; 4] {
    [a, Point2::new(b.x, a.y), b, Point2::new(a.x, b.y)]
}

pub(crate) fn extent<'a>(all: impl Iterator<Item = &'a Point2>) -> Area {
    let far = (Point2::new(Mm::MAX, Mm::MAX), Point2::new(Mm::MIN, Mm::MIN));
    all.fold(far, |(a, b), q| {
        (
            Point2::new(a.x.min(q.x), a.y.min(q.y)),
            Point2::new(b.x.max(q.x), b.y.max(q.y)),
        )
    })
}

/// What two boxes have in common.
pub(crate) fn common((a, b): Area, (c, d): Area) -> Option<Area> {
    let (a, b) = (
        Point2::new(a.x.max(c.x), a.y.max(c.y)),
        Point2::new(b.x.min(d.x), b.y.min(d.y)),
    );
    (a.x < b.x && a.y < b.y).then_some((a, b))
}

/// The plot with its streets, and so much more on every side.
pub(crate) fn window(p: &Project, more: Mm) -> Option<Area> {
    let (a, b) = p.plot()?;
    let street = |l: Look| {
        let s = p.site.streets.iter().find(|s| s.side == l);
        more + s.map_or(0.0, |s| s.width)
    };
    Some((
        Point2::new(a.x - street(Look::West), a.y - street(Look::South)),
        Point2::new(b.x + street(Look::East), b.y + street(Look::North)),
    ))
}

/// Outlines of the floors of `level`, without balconies.
fn floors<'a>(
    p: &'a Project,
    g: &'a Geometry,
    level: &'a str,
) -> impl Iterator<Item = &'a [Point2]> {
    let on = p.elements.iter().zip(&g.items);
    on.filter(move |(e, _)| {
        e.level == level && matches!(&e.data, ElementData::Slab(s) if !s.balcony)
    })
    .flat_map(|(_, it)| &it.solids)
    .filter_map(|s| outline(&s.profile))
}

/// The levels whose floor is the nearest to the ground: one, or parts that lie at one height.
fn on_ground(p: &Project, g: &Geometry, level: &str) -> bool {
    let Some(top) = p.site.ground.as_ref().map(|x| x.elevation) else {
        return false;
    };
    let off = |l: &bimowl_core::model::Level| (l.elevation - top).abs();
    let with = p
        .levels
        .iter()
        .filter(|l| floors(p, g, &l.name).next().is_some());
    let least = with.map(off).fold(NEAR, Mm::min);
    p.level(level)
        .is_some_and(|l| off(l) <= least && floors(p, g, level).next().is_some())
}

/// Whether the garden goes with the plan of `level`: the ground floor, and on ground that falls every
/// storey the ground comes up or down to.
fn open(p: &Project, g: &Geometry, level: &str) -> bool {
    match p.lie() {
        Some(_) => {
            floors(p, g, level).next().is_some() && (meets(p, g, level, STEP) || led(p, level))
        }
        None => on_ground(p, g, level),
    }
}

/// Whether one steps out on paving at the building from `level`.
fn led(p: &Project, level: &str) -> bool {
    let Some(z) = p.level(level).map(|l| l.elevation) else {
        return false;
    };
    let mut laid = p.site.patches.iter().filter(|x| x.rim.is_none());
    laid.any(|x| x.gap < STEP && p.patch_top(x).is_some_and(|t| (t - z).abs() < STEP))
}

/// Whether the ground at `q` lies under the cut of a plan at `z`: what stands higher up the slope is not
/// in the plan of a storey below.
fn under_cut(p: &Project, q: Point2, z: Mm) -> bool {
    p.lie().is_none() || p.earth(q) < z + CUT
}

/// The trees one sees on the plan of a floor at `z`.
pub(crate) fn trees_at(p: &Project, z: Mm) -> Vec<bimowl_geom::site::Tree> {
    let mut all = trees(p);
    all.retain(|t| under_cut(p, t.at, z));
    all
}

/// Whether paving is on the plan of a floor at `z`. On ground that falls it is on one plan: that of the
/// lowest storey whose cut is over it, or of the highest if it lies over all.
fn shown<'a>(p: &'a Project, g: &Geometry, z: Mm) -> impl Fn(&Patch) -> bool + use<'a> {
    let falls = p.lie().is_some();
    let open = p.levels.iter().filter(|l| falls && open(p, g, &l.name));
    let mut open: Vec<Mm> = open.map(|l| l.elevation).collect();
    open.sort_by(f64::total_cmp);
    move |x| {
        let top = p.patch_top(x).unwrap_or(z);
        let low = open.iter().find(|e| top < **e + CUT).or(open.last());
        !falls || low.is_none_or(|e| (e - z).abs() < 1.0)
    }
}

/// The bodies of the site round `level`, if that is the ground floor.
pub(crate) fn around(p: &Project, g: &Geometry, level: &str) -> Vec<Body> {
    if !open(p, g, level) {
        return Vec::new();
    }
    let mut all = bodies(p, g);
    let z = p.level(level).map_or(0.0, |l| l.elevation);
    let paving: Vec<_> = p.site.patches.iter().filter(|x| x.rim.is_none()).collect();
    let shown = shown(p, g, z);
    all.retain(|b| {
        // paving with its walls, guards and steps: all of it or nothing
        let mut name = b.name.split('.');
        let laid = matches!(
            name.next(),
            Some("paving" | "terrace" | "steps" | "drive" | "ramp")
        );
        let number = name.next().and_then(|n| n.parse::<usize>().ok());
        let own = number.filter(|_| laid).and_then(|n| paving.get(n - 1));
        if let Some(x) = own.filter(|x| p.patch_top(x).is_some()) {
            return shown(x);
        }
        let corners = outline(&b.solid.profile).unwrap_or_default();
        corners.iter().any(|q| under_cut(p, *q, z))
    });
    all
}

/// How far beyond the building sizes and bubbles make room for the garden.
const ROOM: Mm = 6500.0;

/// What is so near the building lies under the rows of sizes.
const BESIDE: Mm = 2100.0;

/// Corners of terraces with walls and of steps at the building, one after the other out to [`ROOM`], for
/// sizes and bubbles to stay outside: only as long as the sheet keeps its scale.
pub(crate) fn attached(
    p: &Project,
    g: &Geometry,
    level: &str,
    paper: &crate::Paper,
) -> Vec<Point2> {
    let built = |x: &Patch| {
        x.rim.is_none() && (x.wall.is_some() || !x.ways.is_empty() || x.size.1 < 1000.0)
    };
    if !p.site.patches.iter().any(built) {
        return Vec::new();
    }
    let own = extent(floors(p, g, level).flatten());
    if own.0.x > own.1.x {
        return Vec::new();
    }
    let laid = |b: &Body| {
        let kind = b.name.split('.').next();
        matches!(
            kind,
            Some("paving" | "terrace" | "steps" | "drive" | "ramp")
        )
    };
    let all = around(p, g, level);
    let all = all.iter().filter(|b| laid(b)).filter_map(outline_of);
    let mut left: Vec<Area> = all.map(|r| extent(r.iter())).collect();
    let grow = |(a, b): Area, by: Mm| {
        (
            Point2::new(a.x - by, a.y - by),
            Point2::new(b.x + by, b.y + by),
        )
    };
    let most = grow(own, ROOM);
    let mut near: Vec<Area> = vec![own];
    while let Some(i) = left.iter().position(|x| {
        let holds = common(*x, most) == Some(*x);
        holds && near.iter().any(|n| common(grow(*n, BESIDE), *x).is_some())
    }) {
        near.push(left.swap_remove(i));
    }
    let all = extent(near.iter().flat_map(|(a, b)| [a, b]));
    // a side after the other, as long as the drawing fits
    let natural = crate::Paper {
        scale: None,
        ..*paper
    };
    let pad = 2.0 * (crate::GRID_EXT + 2.0 * crate::BUBBLE + TEXT);
    let fit = |(a, b): Area| natural.fit(b.x - a.x + pad, b.y - a.y + pad);
    let (mut now, n) = (own, fit(own));
    let k = (n / 100.0).max(1.0);
    let plot = p.plot().unwrap_or(own);
    // no row on the edge of the plot: rows of sizes below and to the right, one and bubbles else
    let off = |from: Mm, edge: Mm, one: bool| {
        let at = match one {
            true => [
                crate::DIM_ROWS[0] * k,
                crate::GRID_EXT,
                crate::GRID_EXT + 2.0 * crate::BUBBLE,
            ],
            false => crate::DIM_ROWS.map(|r| r * k),
        };
        let bad = |by: &Mm| at.iter().any(|r| (from + by + r - edge).abs() < 300.0 * k);
        let mut tries = (0..12).map(|i| f64::from(i) * 100.0 * k);
        from + tries.find(|by| !bad(by)).unwrap_or(0.0)
    };
    for side in Look::ALL {
        let mut wish = now;
        match side {
            Look::North if all.1.y > own.1.y => wish.1.y = off(all.1.y, plot.1.y, true),
            Look::South if all.0.y < own.0.y => wish.0.y = -off(-all.0.y, -plot.0.y, false),
            Look::East if all.1.x > own.1.x => wish.1.x = off(all.1.x, plot.1.x, false),
            Look::West if all.0.x < own.0.x => wish.0.x = -off(-all.0.x, -plot.0.x, true),
            _ => continue,
        }
        if fit(wish) <= n {
            now = wish;
        }
    }
    vec![now.0, now.1]
}

/// What a coloured sheet shows of the site, all of it and round the building only, and its scale.
pub(crate) type Garden = ([Mm; 4], [Mm; 4], f64);

/// The part of the site a coloured sheet shows round a building that takes the box `b`, and the scale:
/// all paving and pools if that is at most half as large as without, else what the paper holds.
pub(crate) fn garden(
    p: &Project,
    all: &[Body],
    b: [Mm; 4],
    sheet: impl Fn(&[Mm; 4]) -> (f64, (f64, f64)),
) -> Option<Garden> {
    let seen = window(p, 0.0).filter(|_| !all.is_empty())?;
    let grow = |(a, b): Area, by: Mm| {
        (
            Point2::new(a.x - by, a.y - by),
            Point2::new(b.x + by, b.y + by),
        )
    };
    let own = (Point2::new(b[0], b[1]), Point2::new(b[2], b[3]));
    let laid = all.iter().filter(|x| {
        let kind = x.name.split('.').next();
        matches!(kind, Some("pool" | "paving"))
    });
    let laid = laid
        .filter_map(outline_of)
        .map(|r| grow(extent(r.iter()), 1500.0));
    let (c, e) = grow(own, 2000.0);
    let mut corners = vec![c, e];
    corners.extend(laid.flat_map(|(c, e)| [c, e]));
    let wish = common(extent(corners.iter()), seen)?;
    let flat = |(c, e): Area| [c.x, c.y, e.x, e.y];
    let (n, (w, h)) = sheet(&b);
    let (more, _) = sheet(&flat(wish));
    let (n, (c, e)) = match more <= 2.0 * n {
        true => (more, wish),
        false => (n, own),
    };
    // whole crowns: a tree cut in half looks like a mistake
    let mut near = extent([c, e, own.0, own.1].iter());
    for t in bimowl_geom::site::trees(p) {
        let crown = grow((t.at, t.at), 1.15 * t.crown());
        if common(near, crown).is_some_and(|(c, e)| e.x > c.x && e.y > c.y) {
            near = extent([near.0, near.1, crown.0, crown.1].iter());
        }
    }
    // then as much of the plot as the paper has room for
    let mid = Point2::new((c.x + e.x) / 2.0, (c.y + e.y) / 2.0);
    let paper = (
        Point2::new(mid.x - w * n / 2.0, mid.y - h * n / 2.0),
        Point2::new(mid.x + w * n / 2.0, mid.y + h * n / 2.0),
    );
    let (c, e) = common(seen, paper)?;
    // the building stands whole on the sheet, also over the edge of the plot
    let all = [c, e, own.0, own.1];
    let all = extent(all.iter());
    Some((flat(all), flat(common(near, all)?), n))
}

/// The parts of a line outside all of the outlines; what runs along an edge is not outside.
fn clear(a: Point2, b: Point2, rings: &[&[Point2]]) -> Vec<(Point2, Point2)> {
    let at = |t: f64| Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
    let long = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
    let mut cuts = vec![0.0, 1.0];
    let sides = |r: &[Point2]| -> Vec<(Point2, Point2)> {
        (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()])).collect()
    };
    for (c, d) in rings.iter().flat_map(|r| sides(r)) {
        let side =
            |o: Point2, e: Point2, q: Point2| (e.x - o.x) * (q.y - o.y) - (e.y - o.y) * (q.x - o.x);
        let (s, t) = (side(c, d, a), side(c, d, b));
        if (s - t).abs() > 1e-6 {
            cuts.push(s / (s - t));
        }
        // the ends of a side that lies on the line
        for q in [c, d] {
            if side(a, b, q).abs() / long < 1.0 {
                let along = (q.x - a.x) * (b.x - a.x) + (q.y - a.y) * (b.y - a.y);
                cuts.push(along / (long * long));
            }
        }
    }
    cuts.retain(|t| (0.0..=1.0).contains(t));
    cuts.sort_by(f64::total_cmp);
    let hidden = |q: Point2| {
        let near = |(c, d): (Point2, Point2)| {
            let l = (d.x - c.x).hypotenuse(d.y - c.y).max(1e-9);
            let t = ((q.x - c.x) * (d.x - c.x) + (q.y - c.y) * (d.y - c.y)) / l / l;
            let t = t.clamp(0.0, 1.0);
            (c.x + (d.x - c.x) * t - q.x).hypotenuse(c.y + (d.y - c.y) * t - q.y) < 1.0
        };
        let mut all = rings.iter();
        all.any(|r| labels::inside(r, q) || sides(r).into_iter().any(near))
    };
    let mut out: Vec<(Point2, Point2)> = Vec::new();
    let mut open = false;
    for w in cuts.windows(2).filter(|w| (w[1] - w[0]) * long > 1.0) {
        let free = !hidden(at((w[0] + w[1]) / 2.0));
        match out.last_mut() {
            Some(l) if free && open => l.1 = at(w[1]),
            _ if free => out.push((at(w[0]), at(w[1]))),
            _ => {}
        }
        open = free;
    }
    out
}

/// Draws an outline where nothing covers it, whole if nothing does.
fn ring(d: &mut Drawing, layer: &'static str, id: Option<&str>, r: &[Point2], over: &[&[Point2]]) {
    let sides = (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()]));
    let parts: Vec<_> = sides.clone().map(|(a, b)| clear(a, b, over)).collect();
    let same = |((a, b), v): (&(Point2, Point2), &Vec<(Point2, Point2)>)| v[..] == [(*a, *b)];
    if sides
        .clone()
        .collect::<Vec<_>>()
        .iter()
        .zip(&parts)
        .all(same)
    {
        d.push(layer, id, Shape::Polygon(r.to_vec()));
        return;
    }
    for (a, b) in parts.into_iter().flatten() {
        d.push(layer, id, Shape::Line(a, b));
    }
}

/// What stands in the rooms of the garden, of one level or of all.
fn furnished(p: &Project, g: &Geometry, level: Option<&str>, d: &mut Drawing) {
    let mut all: Vec<usize> = (bimowl_geom::furniture::garden(p, &g.items).into_iter())
        .filter(|i| level.is_none_or(|l| p.elements[*i].level == l))
        .collect();
    all.sort_unstable();
    for i in all {
        let it = &g.items[i];
        if it.kind != Kind::Piece {
            continue;
        }
        let of = p.elements[i].type_name().and_then(|n| p.types.piece(n));
        for x in crate::from_above(it, of) {
            d.push("L-FURN", Some(&it.id.to_string()), x);
        }
    }
}

/// A lamp of the garden: a circle with a cross, much larger than the thing.
fn lit(d: &mut Drawing, b: &Body) {
    let Some(outer) = outline(&b.solid.profile) else {
        return;
    };
    let (c, r) = (extent(outer.iter()), 180.0);
    let c = Point2::new(f64::midpoint(c.0.x, c.1.x), f64::midpoint(c.0.y, c.1.y));
    d.push("L-LITE", None, Shape::Circle(c, r));
    let s = r * std::f64::consts::FRAC_1_SQRT_2;
    for k in [1.0, -1.0] {
        let (a, b) = (
            Point2::new(c.x - s, c.y - s * k),
            Point2::new(c.x + s, c.y + s * k),
        );
        d.push("L-LITE", None, Shape::Line(a, b));
    }
}

/// Plot, streets, paving, pools and trees round a floor at `z`, with the arrows of the paving it shows;
/// `more`: with the neighbours, so far beyond; `taken`: where texts are.
fn draw(
    p: &Project,
    all: &[Body],
    floors: &[&[Point2]],
    more: Option<Mm>,
    z: (Mm, &dyn Fn(&Patch) -> bool),
    taken: &[Rect],
) -> Drawing {
    let mut d = Drawing::default();
    let (Some(plot), Some(seen)) = (p.plot(), window(p, more.unwrap_or(0.0))) else {
        return d;
    };
    d.push("C-PROP", None, Shape::Polygon(rect(plot).to_vec()));
    let gates = bimowl_geom::borders::swings(p);
    for g in &gates {
        let turn = |q: Point2| {
            let a = (q.y - g.hinge.y).arctangent2(q.x - g.hinge.x);
            a.to_degrees().round().rem_euclid(360.0)
        };
        let (a, b) = (turn(g.shut), turn(g.open));
        let (a, b) = if (b - a).rem_euclid(360.0) < 180.0 {
            (a, b)
        } else {
            (b, a)
        };
        let r = (g.shut.x - g.hinge.x).hypotenuse(g.shut.y - g.hinge.y);
        d.push("L-WALL", None, Shape::Line(g.hinge, g.open));
        d.push("L-WALL", None, Shape::Arc(g.hinge, r, a, b));
    }
    for b in all {
        let layer = match b.name.split('.').next() {
            Some("street") => "C-ROAD",
            Some("neighbour") if more.is_some() => "C-BLDG",
            Some("paving" | "steps" | "drive" | "ramp") => "L-PVMT",
            Some("terrace" | "fence") => "L-WALL",
            Some("hedge" | "bed") => "L-TREE",
            Some("light") => {
                lit(&mut d, b);
                continue;
            }
            // its walls and floor are under the rim and the water
            Some("pool") if !b.name.ends_with("basin") => "L-POOL",
            _ => continue,
        };
        let Profile::Polygon { outer, .. } = &b.solid.profile else {
            continue;
        };
        if ["L-PVMT", "L-POOL", "L-WALL", "L-TREE"].contains(&layer) {
            for r in parts(b, outer) {
                // a gate is drawn open, below
                if layer == "L-WALL" && gates.iter().any(|g| g.has(&r)) {
                    continue;
                }
                ring(&mut d, layer, None, &r, floors);
            }
            continue;
        }
        // cut off where the drawing ends, and open there
        let Some(part) = common(extent(outer.iter()), seen) else {
            continue;
        };
        let r = rect(part);
        let edge = |a: f64, b: f64| (a - b).abs() < 1.0;
        for i in 0..4 {
            let (a, b) = (r[i], r[(i + 1) % 4]);
            let x = |v: Mm| edge(a.x, v) && edge(b.x, v);
            let y = |v: Mm| edge(a.y, v) && edge(b.y, v);
            let end = x(seen.0.x) || x(seen.1.x) || y(seen.0.y) || y(seen.1.y);
            let own = outer.iter().any(|q| edge(q.x, a.x) && edge(q.x, b.x))
                || outer.iter().any(|q| edge(q.y, a.y) && edge(q.y, b.y));
            if own || !end {
                d.push(layer, None, Shape::Line(a, b));
            }
        }
    }
    for (a, mid, b, text) in arrows(p, z.0, z.1) {
        let l = (b.x - a.x).hypotenuse(b.y - a.y).max(1.0);
        let u = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
        let head = |s: Mm| Point2::new(b.x - u.x * 250.0 - u.y * s, b.y - u.y * 250.0 + u.x * s);
        for (a, b) in [(a, b), (b, head(100.0)), (b, head(-100.0))] {
            d.push("L-PVMT", None, Shape::Line(a, b));
        }
        let half = text.chars().count() as f64 * TEXT * 0.35 + 60.0;
        // west or south of it
        let at = match u.x.abs() > 0.5 {
            true => Point2::new(mid.x, mid.y - TEXT * 0.7),
            false => Point2::new(mid.x - half, mid.y),
        };
        // else on the other side, after its head or before its foot
        let off = if u.x.abs() > 0.5 { half } else { TEXT };
        let far = |q: Point2, s: f64| Point2::new(q.x + u.x * s * off, q.y + u.y * s * off);
        let across = Point2::new(a.x + b.x - at.x, a.y + b.y - at.y);
        let free = |q: &Point2| {
            let own = labels::text_box(*q, TEXT * 0.8, &text, 100.0);
            let inner = |r: &&[Point2]| own.corners().iter().any(|c| labels::inside(r, *c));
            !taken.iter().any(|t| t.meets(&own)) && !floors.iter().any(inner)
        };
        let spots = [at, across, far(b, 1.3), far(a, -1.3)];
        let at = spots.into_iter().find(free).unwrap_or(at);
        d.push("L-PVMT", None, Shape::Text(at, TEXT * 0.8, text));
    }
    for t in trees_at(p, z.0) {
        d.push("L-TREE", None, Shape::Circle(t.at, t.crown()));
        d.push("L-TREE", None, Shape::Circle(t.at, 0.03 * t.height));
    }
    d
}

/// Outlines of the balconies of `level` whose underside is over `z`.
fn balconies<'a>(
    p: &'a Project,
    g: &'a Geometry,
    level: &'a str,
    z: Mm,
) -> impl Iterator<Item = (String, &'a [Point2])> {
    let on = p.elements.iter().zip(&g.items);
    let on = on.filter(move |(e, _)| {
        e.level == level && matches!(&e.data, ElementData::Slab(s) if s.balcony)
    });
    on.flat_map(move |(_, it)| {
        let all = it.solids.iter().filter(move |s| s.z0 > z);
        all.filter_map(|s| Some((it.id.to_string(), outline(&s.profile)?)))
    })
}

/// What one draws of a body of the garden: each step and piece of a guard, a wall without what goes
/// through it, or its outline.
pub(crate) fn parts(b: &Body, whole: &[Point2]) -> Vec<Vec<Point2>> {
    let own = || b.pieces.iter().filter_map(|x| outline(&x.solid.profile));
    let apart = || own().map(<[Point2]>::to_vec).collect();
    match b.name.split('.').next() {
        _ if b.pieces.is_empty() => vec![whole.to_vec()],
        Some("steps" | "ramp") => apart(),
        // one rail, however many steps it goes along
        Some("terrace" | "hedge" | "fence" | "bed") => {
            bimowl_geom::poly::union(&own().collect::<Vec<_>>()).unwrap_or_else(apart)
        }
        _ => vec![whole.to_vec()],
    }
}

/// An arrow down each flight of steps and up each drive or ramp from paving: its foot, a place beside it for
/// its text, and its head.
fn arrows(
    p: &Project,
    z: Mm,
    shown: &dyn Fn(&Patch) -> bool,
) -> Vec<(Point2, Point2, Point2, String)> {
    let paving = p.site.patches.iter().filter(|x| shown(x));
    let all = paving.flat_map(|x| {
        let all = bimowl_geom::terraces::paths(p, x).into_iter();
        all.map(move |(kind, _, w)| (x, kind != Descent::Steps, w))
    });
    let all = all.filter(|(.., w)| w.reach() - w.sill > 1.0 && w.top != w.end);
    let all = all.map(|(x, drive, w)| {
        let v = [w.sill, (w.sill + w.reach()) / 2.0, w.reach()];
        let mut q = v.map(|v| w.point(w.width / 2.0, v));
        q[1] = w.point(-x.wall.unwrap_or(200.0), v[1]);
        // a drive points up as the ramps in a house do
        let down = say::word(&p.language, "DN").to_string();
        let up = drive != w.up();
        if up {
            q.reverse();
        }
        let up = say::say(&p.language, "UP {0}%", &[&format!("{:.0}", w.slope())]);
        (q[0], q[1], q[2], if drive { up } else { down })
    });
    all.filter(|(a, _, b, _)| under_cut(p, *a, z) || under_cut(p, *b, z))
        .collect()
}

/// Balconies of the storey above the ground floor `level`: they reach out over the garden.
pub(crate) fn over<'a>(
    p: &'a Project,
    g: &'a Geometry,
    level: &'a str,
) -> Vec<(String, &'a [Point2])> {
    match (p.level(level), p.level_above(level)) {
        (Some(lv), Some(up)) if open(p, g, level) => {
            balconies(p, g, &up.name, lv.elevation + CUT).collect()
        }
        _ => Vec::new(),
    }
}

/// Puts what lies outside under the plan of the ground floor; other plans stay as they are.
pub(crate) fn add(p: &Project, g: &Geometry, level: &str, d: &mut Drawing) {
    let all = around(p, g, level);
    if all.is_empty() {
        return;
    }
    let own: Vec<&[Point2]> = floors(p, g, level).collect();
    let z = p.level(level).map_or(0.0, |l| l.elevation);
    let taken = labels::taken(d, crate::svg::scale(d));
    let mut under = draw(p, &all, &own, None, (z, &shown(p, g, z)), &taken);
    furnished(p, g, Some(level), &mut under);
    // one over another of the same size is not drawn twice
    let mut shown = own.clone();
    shown.extend(balconies(p, g, level, Mm::MIN).map(|x| x.1));
    for (id, r) in over(p, g, level) {
        ring(&mut under, "A-OVHD", Some(&id), r, &shown);
    }
    give_way(&mut under, &taken);
    d.prims.splice(0..0, under.prims);
    d.within = true;
}

/// Leaves the lines of the garden out where texts and sizes of the plan stand.
fn give_way(d: &mut Drawing, taken: &[Rect]) {
    let boxes: Vec<[Point2; 4]> = taken.iter().map(Rect::corners).collect();
    let mut out: Vec<Prim> = Vec::new();
    for x in std::mem::take(&mut d.prims) {
        let sides: Vec<(Point2, Point2)> = match &x.shape {
            Shape::Line(a, b) => vec![(*a, *b)],
            Shape::Polygon(v) => (0..v.len()).map(|i| (v[i], v[(i + 1) % v.len()])).collect(),
            _ => Vec::new(),
        };
        let crossed = |b: &&[Point2; 4]| {
            let (c, e) = (b[0], b[2]);
            sides
                .iter()
                .any(|s| Rect(c.x, c.y, e.x, e.y).crossed(s.0, s.1))
        };
        let hit: Vec<&[Point2]> = boxes.iter().filter(crossed).map(|b| &b[..]).collect();
        if hit.is_empty() {
            out.push(x);
            continue;
        }
        for (a, b) in sides.iter().flat_map(|s| clear(s.0, s.1, &hit)) {
            out.push(Prim {
                shape: Shape::Line(a, b),
                ..x.clone()
            });
        }
    }
    d.prims = out;
}

/// The drawing with the garden cut off at the border and round the title block, as its sheet shows it.
pub fn trimmed(d: &Drawing) -> Drawing {
    let mut out = d.clone();
    if !d.within {
        return out;
    }
    let windows = crate::svg::windows(d);
    out.prims = Vec::new();
    for x in &d.prims {
        if !LAYERS.contains(&x.layer) || matches!(x.shape, Shape::Text(..)) {
            out.prims.push(x.clone());
            continue;
        }
        let parts = windows
            .iter()
            .flat_map(|w| crate::room::clipped(&x.shape, w));
        out.prims
            .extend(parts.map(|shape| Prim { shape, ..x.clone() }));
    }
    out
}

/// The site plan: the ground floor in its plot, streets, neighbours, pools, paving and trees, and how far
/// the building stands from the edges; a table of what it takes of the plot and what is `allowed`, and the
/// line up to which one may build. `None` without `site ground`.
pub fn site(p: &Project, g: &Geometry, allowed: &Allowed) -> Option<Drawing> {
    site_on(p, g, allowed, &crate::Paper::default())
}

pub(crate) fn site_on(
    p: &Project,
    g: &Geometry,
    allowed: &Allowed,
    paper: &crate::Paper,
) -> Option<Drawing> {
    let (a, b) = p.plot()?;
    let level = p.levels.iter().find(|l| on_ground(p, g, &l.name));
    let level = level.map(|l| l.name.as_str());
    let all = bodies(p, g);
    let own: Vec<&[Point2]> = level.map_or_else(Vec::new, |l| floors(p, g, l).collect());
    let mut d = draw(p, &all, &own, Some(BEYOND), (Mm::MAX, &|_| true), &[]);
    furnished(p, g, None, &mut d);
    d.paper = *paper;
    d.title = say::say(&p.language, "{0} site plan", &[&p.name]);
    d.language = p.language.clone();
    let mut walls: Vec<Point2> = Vec::new();
    if let Some(l) = level {
        walls = house(p, g, l, (&own, paper), &mut d)?;
    }
    limit((a, b), allowed, &mut d);
    let under = notes(p, &all, (a, b), &mut d);
    if let Some(under) = under {
        table(p, g, allowed, under, &mut d);
    }
    if !walls.is_empty() {
        let (c, e) = extent(walls.iter());
        chains(p, &all, (a, b), (c, e), &mut d);
    }
    Some(d)
}

/// The ground floor in its plot, without texts, sizes and furniture; gives back where its walls are.
fn house(
    p: &Project,
    g: &Geometry,
    l: &str,
    (own, paper): (&[&[Point2]], &crate::Paper),
    d: &mut Drawing,
) -> Option<Vec<Point2>> {
    let mut walls: Vec<Point2> = Vec::new();
    for (id, r) in over(p, g, l) {
        ring(d, "A-OVHD", Some(&id), r, own);
    }
    let plan = drawn(p, g, l, CUT, crate::For::Building, paper)?;
    for x in plan.prims {
        let kept = [
            "A-WALL",
            "A-WALL-HATCH",
            "A-WALL-PRJ",
            "S-COLS",
            "S-COLS-HATCH",
            "A-GLAZ",
            "A-DOOR",
            "A-PRKG",
        ];
        if !kept.contains(&x.layer) || matches!(x.shape, Shape::Text(..) | Shape::Dim(..)) {
            continue;
        }
        if let Shape::Hatch(r, _) = &x.shape {
            walls.extend(r);
        }
        d.prims.push(x);
    }
    d.arcs = plan.arcs;
    for r in own {
        d.push("S-SLAB-EDGE", None, Shape::Polygon(r.to_vec()));
        walls.extend(r.iter());
    }
    Some(walls)
}

/// The planting plan: a mark on every tree, hedge and bed, the list of what grows there and what the plot
/// is covered with. `None` where nothing is planted.
pub fn planting(p: &Project, g: &Geometry) -> Option<crate::lists::List> {
    let rows = plants::planted(p);
    if rows.is_empty() {
        return None;
    }
    let paper = crate::Paper::default();
    let on: Vec<&str> = (p.levels.iter().map(|l| l.name.as_str()))
        .filter(|l| on_ground(p, g, l))
        .collect();
    let all = bodies(p, g);
    let own: Vec<&[Point2]> = match on.first() {
        Some(l) => floors(p, g, l).collect(),
        None => Vec::new(),
    };
    let mut base = draw(p, &all, &own, None, (Mm::MAX, &|_| true), &[]);
    // lamps and how steep paving is are on the site plan
    let kept = |x: &Prim| x.layer != "L-LITE" && !matches!(x.shape, Shape::Text(..));
    base.prims.retain(kept);
    base.paper = paper;
    base.title = say::say(&p.language, "{0} planting", &[&p.name]);
    base.language = p.language.clone();
    if let Some(l) = on.first() {
        house(p, g, l, (&own, &paper), &mut base)?;
    }
    let cover = plants::cover(p, g, &on)?;
    // the list makes the sheet wider, and its letters follow the scale
    let mut n = crate::svg::scale(&base);
    let mut d = base.clone();
    for _ in 0..4 {
        d = base.clone();
        marked(p, &rows, &cover, n, &mut d);
        let own = crate::svg::scale(&d);
        if own == n {
            break;
        }
        n = own;
    }
    Some(crate::lists::List {
        name: "planting".into(),
        sheets: vec![d],
        csv: String::new(),
    })
}

/// How far a wall stands out over the floor on it.
const WALL: Mm = 400.0;

fn marked(p: &Project, rows: &[Planted], cover: &Cover, n: f64, d: &mut Drawing) {
    let say = |en: &str, with: &[&str]| say::say(&p.language, en, with);
    let Some((a, b)) = p.plot() else { return };
    let size = TEXT.max(1.25 * n);
    let tall = crate::svg::text_size(size, n) * n;
    let corner = |at: Point2, r: Mm| Rect(at.x - r, at.y - r, at.x + r, at.y + r);
    let trees = trees(p);
    let mut busy: Vec<Rect> = trees.iter().map(|t| corner(t.at, t.crown())).collect();
    // no mark of the garden in the house
    let walls = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Polygon(r) if x.layer == "S-SLAB-EDGE" => Some(extent(r.iter())),
        _ => None,
    });
    busy.extend(walls.map(|(c, e)| Rect(c.x - WALL, c.y - WALL, e.x + WALL, e.y + WALL)));
    // beds with two kinds of plants have both marks
    let mut strips: Vec<(&Vec<Point2>, String, bool)> = Vec::new();
    for r in rows {
        for q in &r.places {
            match strips.iter_mut().find(|x| x.0 == q) {
                Some(x) => x.1 += &format!(", {}", r.mark),
                None => strips.push((q, r.mark.clone(), r.what == "tree")),
            }
        }
    }
    let mid = Point2::new(f64::midpoint(a.x, b.x), f64::midpoint(a.y, b.y));
    for (q, text, tree) in strips {
        let boxed = |at: Point2| {
            let half = text.chars().count() as f64 * tall * 0.3 + 0.2 * tall;
            Rect(
                at.x - half,
                at.y - 0.7 * tall,
                at.x + half,
                at.y + 0.7 * tall,
            )
        };
        let at = match tree {
            true => {
                let high = trees
                    .iter()
                    .find(|t| t.at == q[0])
                    .map_or(0.0, |t| t.crown());
                // between its trunk and the edge of its crown, or under it
                let down = if high > 2.0 * tall {
                    high * 0.55
                } else {
                    high + tall
                };
                Point2::new(q[0].x, q[0].y - down)
            }
            false => {
                let (c, e) = extent(q.iter());
                let flat = e.x - c.x >= e.y - c.y;
                let thick = if flat { e.y - c.y } else { e.x - c.x };
                let half = text.chars().count() as f64 * tall * 0.3;
                let off = match thick > 1.8 * tall {
                    true => 0.0,
                    false => thick / 2.0 + if flat { tall } else { half + 0.5 * tall },
                };
                let on = |t: f64, k: f64| match flat {
                    true => Point2::new(c.x + (e.x - c.x) * t, f64::midpoint(c.y, e.y) + off * k),
                    false => Point2::new(f64::midpoint(c.x, e.x) + off * k, c.y + (e.y - c.y) * t),
                };
                // on the side of the middle of the plot first
                let at = on(0.5, 0.0);
                let k = if (flat && at.y > mid.y) || (!flat && at.x > mid.x) {
                    -1.0
                } else {
                    1.0
                };
                let places = [k, -k].into_iter();
                let mut places = places.flat_map(|k| [0.5, 0.35, 0.65, 0.2, 0.8].map(|t| on(t, k)));
                let free = |at: &Point2| {
                    let own = boxed(*at);
                    let inner = own.0 > a.x && own.1 > a.y && own.2 < b.x && own.3 < b.y;
                    inner && !busy.iter().any(|x| x.meets(&own))
                };
                places.find(free).unwrap_or(on(0.5, k))
            }
        };
        if !tree {
            busy.push(boxed(at));
        }
        d.push("A-ANNO", None, Shape::Text(at, size, text));
    }
    let r = |v: f64| say::decimal(&p.language, format!("{v:.1}"));
    let mut list = vec![vec![
        say("mark", &[]),
        say("plant", &[]),
        say("height m", &[]),
        say("number", &[]),
        say("length or area", &[]),
    ]];
    for x in rows {
        list.push(vec![
            x.mark.clone(),
            x.plant.clone().unwrap_or_else(|| say(x.what, &[])),
            r(x.height / 1000.0),
            x.count.map_or("-".into(), |n| n.to_string()),
            match x.what {
                "hedge" => format!("{} m", r(x.length)),
                "bed" => say("{0} m2", &[&r(x.area)]),
                _ => String::new(),
            },
        ]);
    }
    let far = window(p, 0.0).map_or(b, |w| w.1);
    let at = |top: Mm| Place {
        top,
        edge: far.x + 10.0 * n,
        left: false,
        size,
        tall,
    };
    let low = ruled(&list, &at(b.y), d);
    let all = [
        ("lawn", cover.lawn),
        ("paving", cover.paved),
        ("water", cover.water),
        ("beds and hedges", cover.planted),
        ("building", cover.house),
        ("plot", cover.plot),
    ];
    let all = all.iter().filter(|x| x.1 > 0.05);
    let all: Vec<_> = all
        .map(|(w, v)| vec![say(w, &[]), say("{0} m2", &[&r(*v)])])
        .collect();
    ruled(&all, &at(low - 2.0 * tall), d);
}

/// Where the table goes: its top, its near edge and whether that is the right one, and the size of text.
struct Place {
    top: Mm,
    edge: Mm,
    left: bool,
    size: Mm,
    tall: Mm,
}

/// The sides of the plot up to which one may build.
fn limit((a, b): Area, allowed: &Allowed, d: &mut Drawing) {
    let back = |l: Look| allowed.back[l as usize];
    let of = |l: Look| back(l).unwrap_or(0.0);
    let c = Point2::new(a.x + of(Look::West), a.y + of(Look::South));
    let e = Point2::new(b.x - of(Look::East), b.y - of(Look::North));
    if c.x >= e.x || c.y >= e.y {
        return;
    }
    let q = rect((c, e));
    for (l, i) in [
        (Look::South, 0),
        (Look::East, 1),
        (Look::North, 2),
        (Look::West, 3),
    ] {
        if back(l).is_some_and(|x| x > 0.0) {
            d.push("C-SETB", None, Shape::Line(q[i], q[(i + 1) % 4]));
        }
    }
}

/// What the building takes of the plot beside what is allowed, as a table with ruled lines.
fn table(p: &Project, g: &Geometry, allowed: &Allowed, at: Place, d: &mut Drawing) {
    let Some(x) = bimowl_areas::ratio::plot(p, g) else {
        return;
    };
    let say = |en: &str, with: &[&str]| say::say(&p.language, en, with);
    let r = |v: f64, n: usize| say::decimal(&p.language, format!("{v:.n$}"));
    let short = |v: f64| say::decimal(&p.language, format!("{}", (v * 1000.0).round() / 1000.0));
    let most = |v: Option<f64>, en: &str| v.map(|v| say(en, &[&short(v)]));
    let mut rows = vec![
        [
            say("plot", &[]),
            say("{0} m2", &[&r(x.plot, 1)]),
            String::new(),
        ],
        [
            say("covered", &[]),
            say("{0} m2, {1} %", &[&r(x.covered, 1), &r(x.coverage(), 1)]),
            most(allowed.coverage, "max {0} %").unwrap_or_default(),
        ],
        [
            say("floor area", &[]),
            say("{0} m2, ratio {1}", &[&r(x.counted(), 1), &r(x.ratio(), 2)]),
            most(allowed.ratio, "max {0}").unwrap_or_default(),
        ],
    ];
    for l in Look::ALL {
        let least = allowed.back[l as usize].map(|v| say("min {0} m", &[&short(v / 1000.0)]));
        rows.push([
            say(&format!("free {}", l.name()), &[]),
            say("{0} m", &[&r(x.free[l as usize] / 1000.0, 2)]),
            least.unwrap_or_default(),
        ]);
    }
    let asked = rows.iter().any(|r| !r[2].is_empty());
    let n = if asked { 3 } else { 2 };
    if asked {
        rows.insert(0, [String::new(), say("built", &[]), say("allowed", &[])]);
    }
    let rows: Vec<Vec<String>> = rows.iter().map(|r| r[..n].to_vec()).collect();
    ruled(&rows, &at, d);
}

/// Rows of text with ruled lines; gives back how low it reaches.
fn ruled(rows: &[Vec<String>], at: &Place, d: &mut Drawing) -> Mm {
    let wide = |i: usize| {
        let long = rows.iter().map(|r| r[i].chars().count()).max();
        (long.unwrap_or(0) as f64 * 0.6 + 2.0) * at.tall
    };
    let n = rows.first().map_or(0, Vec::len);
    let widths: Vec<Mm> = (0..n).map(wide).collect();
    let all: Mm = widths.iter().sum();
    let left = if at.left { at.edge - all } else { at.edge };
    let row = 1.8 * at.tall;
    let low = at.top - row * rows.len() as f64;
    let mut line = |a: Point2, b: Point2| d.push("A-ANNO", None, Shape::Line(a, b));
    for i in 0..=rows.len() {
        let y = at.top - row * i as f64;
        line(Point2::new(left, y), Point2::new(left + all, y));
    }
    let mut x = left;
    line(Point2::new(x, low), Point2::new(x, at.top));
    for w in &widths {
        x += w;
        line(Point2::new(x, low), Point2::new(x, at.top));
    }
    for (i, r) in rows.iter().enumerate() {
        let y = at.top - row * (i as f64 + 0.5);
        let mut x = left;
        for (t, w) in r.iter().zip(&widths) {
            if !t.is_empty() {
                let mid = Point2::new(x + w / 2.0, y);
                d.push("A-ANNO", None, Shape::Text(mid, at.size, t.clone()));
            }
            x += w;
        }
    }
    low
}

/// The height of paving that has one of its own, by the name of its body.
fn own_level(p: &Project, name: &str) -> Option<Mm> {
    let number: usize = name.strip_prefix("paving.")?.parse().ok()?;
    let mut paving = p.site.patches.iter().filter(|x| x.rim.is_none());
    paving.nth(number - 1)?.level
}

/// Names and sizes of streets, neighbours, paving and pools, the plot's area, and north.
fn notes(p: &Project, all: &[Body], (a, b): Area, d: &mut Drawing) -> Option<Place> {
    let seen = window(p, BEYOND)?;
    let say = |en: &str, with: &[&str]| say::say(&p.language, en, with);
    let m = |v: Mm| say::decimal(&p.language, crate::r1(v / 1000.0));
    let pools: Vec<Area> = all
        .iter()
        .filter(|x| x.name.starts_with("pool") && x.name.ends_with("rim"))
        .filter_map(|x| Some(extent(outline_of(x)?.iter())))
        .collect();
    let n = crate::svg::scale(d);
    // as large on paper as the names of rooms on a plan
    let size = TEXT.max(1.25 * n);
    let tall = crate::svg::text_size(size, n) * n;
    let wide = |t: &str| t.chars().count() as f64 * tall * 0.6;
    let edges: Vec<Mm> = d
        .prims
        .iter()
        .filter(|x| x.layer == "A-OVHD")
        .filter_map(|x| match &x.shape {
            Shape::Line(a, b) => Some(vec![a.y, b.y]),
            Shape::Polygon(r) => Some(r.iter().map(|q| q.y).collect()),
            _ => None,
        })
        .flatten()
        .collect();
    let crown = |t: bimowl_geom::site::Tree| {
        let r = t.crown();
        let (a, b) = (
            Point2::new(t.at.x - r, t.at.y - r),
            Point2::new(t.at.x + r, t.at.y + r),
        );
        (a, b)
    };
    let mut trees: Vec<Area> = bimowl_geom::site::trees(p).into_iter().map(crown).collect();
    let rows = all.iter().filter(|x| {
        let first = x.name.split('.').next();
        matches!(first, Some("hedge" | "fence" | "bed"))
    });
    trees.extend(rows.filter_map(|x| Some(extent(outline_of(x)?.iter()))));
    // tables, parasols and lamps, drawn by now
    let things = d
        .prims
        .iter()
        .filter(|x| ["L-FURN", "L-LITE"].contains(&x.layer));
    trees.extend(things.filter_map(|x| match &x.shape {
        Shape::Polygon(r) => Some(extent(r.iter())),
        Shape::Line(a, b) => Some(extent([*a, *b].iter())),
        Shape::Circle(c, r) => Some((Point2::new(c.x - r, c.y - r), Point2::new(c.x + r, c.y + r))),
        _ => None,
    }));
    let mut put = |at: Point2, t: String| d.push("A-ANNO", None, Shape::Text(at, size, t));
    for x in all {
        let Some(own) = outline_of(x).map(|r| extent(r.iter())) else {
            continue;
        };
        let Some((q, r)) = common(own, seen) else {
            continue;
        };
        let mid = Point2::new((q.x + r.x) / 2.0, (q.y + r.y) / 2.0);
        let (long, broad) = (m(own.1.x - own.0.x), m(own.1.y - own.0.y));
        let kind = x.name.split('.').next().unwrap_or_default();
        match kind {
            // under the middle, where trees and the way to the door are not in the way
            "street" => {
                let wide = (r.x - q.x).min(r.y - q.y);
                put(mid, say("street {0} m", &[&m(wide)]));
            }
            "neighbour" => {
                let own = Point2::new(
                    f64::midpoint(own.0.x, own.1.x),
                    f64::midpoint(own.0.y, own.1.y),
                );
                let high = x.solid.z1 - p.earth(own);
                let t = say("neighbour, {0} m high", &[&m(high)]);
                // clear of the plot, over the open end when only a strip of it is seen
                let half = wide(&t) / 2.0 + tall;
                let mut at = mid;
                if r.x <= a.x {
                    at.x = at.x.min(r.x - half);
                } else if q.x >= b.x {
                    at.x = at.x.max(q.x + half);
                }
                put(at, t);
            }
            "pool" if x.name.matches('.').count() == 1 => {
                let deep = (x.look == bimowl_geom::site::WATER)
                    .then(|| say(", {0} m deep", &[&m(x.solid.z1 - x.solid.z0)]));
                let pool = say("pool {0} x {1} m", &[&long, &broad]);
                put(mid, pool + &deep.unwrap_or_default());
            }
            "paving" => {
                let free = |at: &Point2| {
                    let off = |(c, e): &Area| {
                        at.x < c.x - tall
                            || at.x > e.x + tall
                            || at.y < c.y - tall
                            || at.y > e.y + tall
                    };
                    // nor on the edge of a balcony above
                    let clear = |y: &Mm| (at.y - y).abs() > tall;
                    pools.iter().all(off) && edges.iter().all(clear)
                };
                let own_z = own_level(p, &x.name)
                    .map(|z| say::decimal(&p.language, format!("{:+.2}", z / 1000.0)));
                // a place before a door has room for its level alone, if for that
                let small = own.1.y - own.0.y < 4.0 * tall;
                if let Some(z) = own_z.as_ref().filter(|_| small) {
                    if wide(z) < own.1.x - own.0.x + tall {
                        put(mid, z.clone());
                    }
                    continue;
                }
                let level = own_z.map(|z| say(", level {0} m", &[&z]));
                let level = level.unwrap_or_default();
                let t = say("paving {0} x {1} m", &[&long, &broad]) + &level;
                // the level on a line of its own where the paving is narrow
                let split = wide(&t) > own.1.x - own.0.x && !level.is_empty();
                let whole = say("paving {0} x {1} m", &[&long, &broad]);
                let whole = match wide(&whole) > own.1.x - own.0.x - tall {
                    true => format!("{long} x {broad} m"),
                    false => whole,
                };
                let (half, up) = match split {
                    true => (wide(&whole) / 2.0, 1.3 * tall),
                    false => (
                        wide(if level.is_empty() { &whole } else { &t }) / 2.0,
                        tall / 2.0,
                    ),
                };
                let shaded = |at: &Point2| {
                    let own = (
                        Point2::new(at.x - half, at.y - up),
                        Point2::new(at.x + half, at.y + up),
                    );
                    trees.iter().any(|x| common(*x, own).is_some())
                };
                let edge = up + 0.7 * tall;
                let (low, high) = ((q.y + edge).min(mid.y), (r.y - edge).max(mid.y));
                let (left, right) = ((q.x + half + tall / 2.0), (r.x - half - tall / 2.0));
                let mut places = vec![mid, Point2::new(mid.x, low), Point2::new(mid.x, high)];
                for y in [mid.y, (low + mid.y) / 2.0, (high + mid.y) / 2.0, low, high] {
                    let at = [mid.x, left.min(mid.x), right.max(mid.x)];
                    places.extend(at.map(|x| Point2::new(x, y)));
                }
                let open = places.iter().find(|q| free(q) && !shaded(q));
                let at = open.or_else(|| places.iter().find(|q| free(q)));
                let at = *at.unwrap_or(&mid);
                if split {
                    let line = 0.8 * tall;
                    put(Point2::new(at.x, at.y + line), whole);
                    let level = level.trim_start_matches([',', ' ']).to_string();
                    put(Point2::new(at.x, at.y - line), level);
                } else {
                    put(at, if level.is_empty() { whole } else { t });
                }
            }
            _ => {}
        }
    }
    let plot = (b.x - a.x) * (b.y - a.y) / 1e6;
    let long = say(
        "plot {0} m2",
        &[&say::decimal(&p.language, crate::r1(plot))],
    );
    let (half, up) = (wide(&long) / 2.0, 1.2 * tall);
    let (left, right) = (a.x + half + tall, b.x - half - tall);
    let places = [
        Point2::new(left, a.y + up),
        Point2::new(left, b.y - up),
        Point2::new(right, a.y + up),
        Point2::new(right, b.y - up),
    ];
    let inside = all.iter().filter(|x| {
        matches!(
            x.name.split('.').next(),
            Some("pool" | "paving" | "steps" | "drive" | "ramp")
        )
    });
    let mut taken: Vec<Area> = inside
        .filter_map(|x| Some(extent(outline_of(x)?.iter())))
        .collect();
    taken.extend(&trees);
    let clear = |at: &Point2, half: Mm| {
        let own = (
            Point2::new(at.x - half, at.y - tall),
            Point2::new(at.x + half, at.y + tall),
        );
        taken.iter().all(|x| common(*x, own).is_none())
    };
    let at = *places.iter().find(|q| clear(q, half)).unwrap_or(&places[0]);
    put(at, long);
    // the ground at the high and the low edge of the plot, and which way it falls
    if let Some((_, k)) = p.lie() {
        for high in [false, true] {
            let z = p.earth(if high { b } else { a });
            let t = say::decimal(&p.language, format!("{:+.2} m", z / 1000.0));
            let half = wide(&t) / 2.0;
            // along the edge, where nothing else is
            let on = |t: f64| {
                let (x, y) = (a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                match (k.x == 0.0, high) {
                    (true, false) => Point2::new(x, a.y + up),
                    (true, true) => Point2::new(x, b.y - up),
                    (false, false) => Point2::new(a.x + half + tall, y),
                    (false, true) => Point2::new(b.x - half - tall, y),
                }
            };
            let long = if k.x == 0.0 { b.x - a.x } else { b.y - a.y };
            let corner = 1.0 - (half + tall / 2.0) / long;
            let q = [0.5, 0.6, 0.65, 0.7, 0.4, 0.35, 0.3, corner].map(on);
            let q = *q.iter().find(|q| clear(q, half)).unwrap_or(&q[0]);
            put(q, t);
        }
    }
    // north: an arrow beside the plot, where the dimensions are not
    let r = 5.0 * tall;
    let left = beside(all, (a, b)).0;
    let place = Place {
        top: match p.site.place {
            Some(_) => seen.1.y - 2.0 * r - 2.0 * tall,
            None => seen.1.y,
        },
        edge: if left { seen.0.x - r } else { seen.1.x + r },
        left,
        size,
        tall,
    };
    if let Some(place) = &p.site.place {
        let (s, c) = place.north.to_radians().sine_cosine();
        let x = match left {
            true => seen.0.x - 2.0 * r,
            false => seen.1.x + 2.0 * r,
        };
        let o = Point2::new(x, seen.1.y - r);
        let to = |along: f64, side: f64| {
            Point2::new(o.x + s * along + c * side, o.y + c * along - s * side)
        };
        d.push("A-ANNO", None, Shape::Line(to(-r, 0.0), to(r, 0.0)));
        for side in [-1.0, 1.0] {
            let w = to(0.4 * r, side * 0.25 * r);
            d.push("A-ANNO", None, Shape::Line(w, to(r, 0.0)));
        }
        let at = to(r + 1.2 * tall, 0.0);
        d.push("A-ANNO", None, Shape::Text(at, size, say("N", &[])));
    }
    Some(place)
}

fn outline_of(x: &Body) -> Option<&[Point2]> {
    outline(&x.solid.profile)
}

/// How far streets and neighbours reach over each side of the plot: west, south, east, north.
fn reach(all: &[Body], (a, b): Area) -> [Mm; 4] {
    let mut out = [0.0; 4];
    let beyond = all
        .iter()
        .filter(|x| x.name.starts_with("street") || x.name.starts_with("neighbour"));
    for (c, e) in beyond.filter_map(|x| Some(extent(outline_of(x)?.iter()))) {
        // a corner of two streets lies over neither side
        let (wide, deep) = (c.x < b.x && e.x > a.x, c.y < b.y && e.y > a.y);
        let far = [a.x - c.x, a.y - c.y, e.x - b.x, e.y - b.y];
        let on = [e.x <= a.x, e.y <= a.y, c.x >= b.x, c.y >= b.y];
        for i in 0..4 {
            // what stands farther off is not on the sheet
            let near = [a.x - e.x, a.y - e.y, c.x - b.x, c.y - b.y][i] < BEYOND;
            if on[i] && near && [deep, wide][i % 2] {
                out[i] = far[i].max(out[i]);
            }
        }
    }
    out
}

/// Whether the dimensions go to the right of the plot and above it: where nothing lies beyond.
fn beside(all: &[Body], plot: Area) -> (bool, bool) {
    let r = reach(all, plot);
    (r[0] > 0.0 && r[2] <= 0.0, r[1] > 0.0 && r[3] <= 0.0)
}

/// From the edges of the plot to the building and its size, below and to the left (or across from
/// there, when a street or neighbour lies on that side only), and the whole.
fn chains(p: &Project, all: &[Body], (a, b): Area, (c, e): Area, d: &mut Drawing) {
    let Some(seen) = window(p, BEYOND) else {
        return;
    };
    let step = 8.0 * crate::svg::scale(d);
    let far = reach(all, (a, b));
    let (right, above) = beside(all, (a, b));
    let shown = [
        a.x - seen.0.x,
        a.y - seen.0.y,
        seen.1.x - b.x,
        seen.1.y - b.y,
    ];
    let past = |i: usize| match far[i] > 0.0 {
        true => shown[i],
        false => 0.0,
    };
    let row = |d: &mut Drawing, v: &[Mm], off: Mm, along: bool| {
        for w in v.windows(2).filter(|w| w[1] - w[0] > 1.0) {
            let (from, to, off) = match (along, along && above || !along && right) {
                (true, false) => (Point2::new(w[0], a.y), Point2::new(w[1], a.y), -off),
                (true, true) => (Point2::new(w[0], b.y), Point2::new(w[1], b.y), off),
                (false, false) => (Point2::new(a.x, w[0]), Point2::new(a.x, w[1]), off),
                (false, true) => (Point2::new(b.x, w[0]), Point2::new(b.x, w[1]), -off),
            };
            d.push("A-DIMS", None, Shape::Dim(from, to, off, Point2::default()));
        }
    };
    let (level, upright) = (
        past(if above { 3 } else { 1 }),
        past(if right { 2 } else { 0 }),
    );
    // and past the name of a neighbour there
    let n = crate::svg::scale(d);
    let one = say::say(&p.language, "neighbour, {0} m high", &["{"]);
    let one = one.split('{').next().unwrap_or_default();
    let names = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Text(at, size, t) if t.starts_with(one) => {
            let half = t.chars().count() as f64 * crate::svg::text_size(*size, n) * n * 0.3;
            let (x, y) = (at.x, at.y);
            let far = if right {
                x + half - b.x
            } else {
                a.x - x + half
            };
            (y > a.y && y < b.y && (x > b.x) == right).then_some(far)
        }
        _ => None,
    });
    let upright = names.fold(upright, f64::max);
    row(d, &[a.x, c.x, e.x, b.x], level + step, true);
    row(d, &[a.x, b.x], level + 2.0 * step, true);
    row(d, &[a.y, c.y, e.y, b.y], upright + step, false);
    row(d, &[a.y, b.y], upright + 2.0 * step, false);
}

/// A stair of the storey below that comes up in this floor, as it is seen in the well: its steps, cut
/// at the edge of the well and hidden by the flights of the floor itself.
pub(crate) struct Below {
    pub at: usize,
    pub steps: Vec<Vec<Point2>>,
    /// Nothing of this floor stands over it.
    pub whole: bool,
}

/// The holes in the floors of a level.
fn wells(p: &Project, g: &Geometry, level: &str) -> Vec<Vec<Point2>> {
    let on = p.elements.iter().zip(&g.items);
    let slabs =
        on.filter(|(e, it)| e.level == level && e.kind() == Kind::Slab && it.pitched.is_none());
    let solids = slabs.flat_map(|(_, it)| &it.solids);
    let holes = solids.filter_map(|s| match &s.profile {
        Profile::Polygon { holes, .. } => Some(holes),
        Profile::Circle { .. } => None,
    });
    holes.flatten().cloned().collect()
}

/// The guards of the flights one looks down on, as far as nothing of the floor itself hides them.
pub(crate) fn guards_below(
    p: &Project,
    g: &Geometry,
    level: &str,
    cut: Mm,
    below: &[Below],
) -> Vec<(String, Vec<Point2>)> {
    let Some(lv) = p.level(level).filter(|_| !below.is_empty()) else {
        return Vec::new();
    };
    // up a flight all of it, round a landing its hand rail
    let climbing = |e: &ElementData, it: &bimowl_geom::Item| -> Vec<Vec<Point2>> {
        if !matches!(e, ElementData::Railing(r) if r.foot.is_some()) {
            return Vec::new();
        }
        let ring = |q: &Profile| outline(q).map(<[Point2]>::to_vec);
        if let Some(r) = &it.pitched {
            return ring(&r.plan).into_iter().collect();
        }
        let top = it.solids.iter().map(|s| s.z1).fold(Mm::MIN, Mm::max);
        let rail = it.solids.iter().filter(|s| s.z1 > top - 1.0);
        rail.filter_map(|s| ring(&s.profile)).collect()
    };
    let wells = wells(p, g, level);
    let mut own: Vec<Vec<Point2>> = Vec::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        if e.level != level {
            continue;
        }
        own.extend(climbing(&e.data, it));
        if let ElementData::Stair(s) = &e.data {
            let seen = |x: &&bimowl_geom::Prism| s.back.is_some() || x.z0 < lv.elevation + cut;
            let steps = it.solids.iter().filter(seen);
            own.extend(steps.filter_map(|x| Some(outline(&x.profile)?.to_vec())));
        }
    }
    let from = |l: &str| below.iter().any(|b| p.elements[b.at].level == l);
    let mut out = Vec::new();
    for (e, it) in p.elements.iter().zip(&g.items) {
        if !from(&e.level) {
            continue;
        }
        let rings = climbing(&e.data, it);
        for (ring, w) in rings.iter().flat_map(|r| wells.iter().map(move |w| (r, w))) {
            let seen = bimowl_geom::poly::both(ring, w);
            let size = crate::area(&seen).abs();
            if seen.len() < 3 || size < 1e3 {
                continue;
            }
            let hid = own.iter().map(|o| bimowl_geom::poly::shared(o, &seen));
            if hid.sum::<Mm>() <= 0.2 * size {
                out.push((e.id().to_string(), seen));
            }
        }
    }
    out
}

pub(crate) fn below(p: &Project, g: &Geometry, level: &str, cut: Mm) -> Vec<Below> {
    let Some(lv) = p.level(level) else {
        return Vec::new();
    };
    let on = || p.elements.iter().zip(&g.items).enumerate();
    let wells = wells(p, g, level);
    let mut own: Vec<&[Point2]> = Vec::new();
    for (_, (e, it)) in on().filter(|(_, (e, _))| e.level == level) {
        if let ElementData::Stair(s) = &e.data {
            let seen = it
                .solids
                .iter()
                .filter(|x| s.back.is_some() || x.z0 < lv.elevation + cut);
            own.extend(seen.filter_map(|x| outline(&x.profile)));
        }
    }
    let mut out = Vec::new();
    for (i, (e, it)) in on().filter(|(_, (e, _))| e.level != level && e.kind() == Kind::Stair) {
        let top = it.solids.iter().map(|s| s.z1).fold(Mm::MIN, Mm::max);
        if (top - lv.elevation).abs() > 250.0 {
            continue;
        }
        debug_assert_ne!(e.level, level);
        let (mut steps, mut whole) = (Vec::new(), true);
        for s in it.solids.iter().filter_map(|s| outline(&s.profile)) {
            for w in &wells {
                let seen = bimowl_geom::poly::both(s, w);
                let size = crate::area(&seen).abs();
                if seen.len() < 3 || size < 1e4 {
                    continue;
                }
                let over: Mm = own
                    .iter()
                    .map(|o| bimowl_geom::poly::shared(o, &seen))
                    .sum();
                match over > 0.2 * size {
                    true => whole = false,
                    false => steps.push(seen),
                }
            }
        }
        if !steps.is_empty() {
            out.push(Below {
                at: i,
                steps,
                whole,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_drawn_outside_the_floors_only() {
        let q = |x: Mm, y: Mm| Point2::new(x, y);
        let floor = [q(0.0, 0.0), q(10.0, 0.0), q(10.0, 10.0), q(0.0, 10.0)];
        let len = |v: Vec<(Point2, Point2)>| -> Vec<Mm> {
            v.iter().map(|(a, b)| (b.x - a.x) + (b.y - a.y)).collect()
        };
        // through the floor, along its edge, past it
        assert_eq!(
            len(clear(q(-5.0, 5.0), q(20.0, 5.0), &[&floor])),
            [5.0, 10.0]
        );
        assert_eq!(
            len(clear(q(-5.0, 0.0), q(20.0, 0.0), &[&floor])),
            [5.0, 10.0]
        );
        assert_eq!(len(clear(q(-5.0, 11.0), q(20.0, 11.0), &[&floor])), [25.0]);
        assert_eq!(len(clear(q(1.0, 1.0), q(9.0, 1.0), &[&floor])), [0.0; 0]);
    }
}
