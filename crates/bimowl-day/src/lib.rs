// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Daylight: what part of the light outside comes to places of a room at the height of a
//! table, on an overcast day. The sky is that of the CIE, three times as bright overhead as at the horizon;
//! it needs no weather. In the way stand the building itself and its neighbours; what of a window is frame
//! and what glass keeps back is taken off. Ceiling, walls, floor, the ground and houses throw light back.
//! Trees, curtains and furniture are left out.

use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{Element, ElementData, Kind, Mm, Point2, Project, Rule};
use bimowl_geom::layers::Slabs;
use bimowl_geom::{Geometry, furniture};
use bimowl_homes::sun::{Near, Shade};
use bimowl_homes::{Home, Light, Size, measure};
use bimowl_light::{Shape, TABLE};
use bimowl_lux::{Closed, Net, Spot};
use std::f64::consts::PI;

/// What clean glass of two panes lets through, seen from the front, and a year's dirt on it: bimowl's own.
pub const THROUGH: f64 = 0.7;
/// A window is looked at in pieces no larger than this, nor than a part of the way to it.
const PIECE: (Mm, Mm) = (75.0, 500.0);
const PART: f64 = 0.12;
/// The same from a piece of a wall, which shares what it has with the whole room.
const ROUGH: (Mm, Mm) = (300.0, 1500.0);
const ROUGH_PART: f64 = 0.35;
/// What a window looks at is kept in so many directions each way.
const WAYS: usize = 24;
/// Into so many parts each way is a piece cut at an edge.
const FINE: usize = 4;
/// Places are no farther apart than this, and less in a small room.
const APART: Mm = 1500.0;
/// Those of curves and colours, in a small room and in a large one, and so many along a room in between.
const ROWS: (Mm, Mm) = (250.0, 500.0);
const ALONG: f64 = 30.0;
/// Percent one draws a curve for.
pub const ROUND: [f64; 11] = [0.5, 1.0, 2.0, 3.0, 5.0, 7.5, 10.0, 15.0, 20.0, 30.0, 50.0];
/// A piece that takes less of what one sees than this is left out.
const LEAST: f64 = 2e-4;
const SPECK: f64 = 5e-4;
/// What an overcast sky gives open ground, for a zenith of 1.
const OPEN: f64 = 7.0 / 9.0 * PI;
/// What the ground gives back of the light on it, and a wall outside of that on open ground: it gives back
/// three tenths, and has about four tenths of the light. Bimowl's own.
const GROUND: f64 = 0.2;
const HOUSE: f64 = 0.12;
/// The same of what hangs over one, which has its light from the ground.
const UNDER: f64 = 0.05;
/// Percent from which a place counts as lit by day.
pub const LIT: f64 = 2.0;

/// The daylight of one room.
#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    /// Its place in `Project::elements`.
    pub room: usize,
    /// Percent of the light outside.
    pub points: Vec<(Point2, f64)>,
    pub step: Mm,
    /// m² of openings to the open air with a pane, frames included.
    pub glass: f64,
}

impl Day {
    /// The share at place `part` of all, from the darkest (0) to the brightest (1).
    fn ranked(&self, part: f64) -> f64 {
        let mut all: Vec<f64> = self.points.iter().map(|x| x.1).collect();
        all.sort_by(f64::total_cmp);
        let last = all.len().saturating_sub(1) as f64;
        all.get((last * part).round() as usize)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn least(&self) -> f64 {
        self.ranked(0.0)
    }

    /// Half of the room has more.
    pub fn median(&self) -> f64 {
        self.ranked(0.5)
    }

    /// The part of the room, 0 to 1, that has so many percent.
    pub fn over(&self, percent: f64) -> f64 {
        let n = self.points.iter().filter(|x| x.1 >= percent).count();
        n as f64 / self.points.len().max(1) as f64
    }
}

/// A piece of glass: its middle at the outer face, whose edges are those one sees the sky between, the two ways along it and the one out.
struct Pane {
    at: [f64; 3],
    along: [f64; 3],
    up: [f64; 3],
    out: [f64; 3],
    size: (Mm, Mm),
    /// What its frame and glass leave.
    share: f64,
    /// A skylight: looked at from over the roof, which is made of steps.
    lies: bool,
    /// From its inner face to `at`.
    deep: Mm,
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// What is left of a pane behind its frame, and how far down from its head the glass starts.
fn share(p: &Project, e: &Element, (wide, high): (Mm, Mm)) -> (f64, Mm) {
    let glass = |f: &bimowl_core::model::Frame, sill: bool| {
        (f.glass_area(wide, high, sill) / (wide * high)).clamp(0.0, 1.0)
    };
    match &e.data {
        ElementData::Window(w) => {
            let t = p.types.window.get(&w.window_type);
            (t.map_or(1.0, |t| glass(&t.frame, true)), 0.0)
        }
        ElementData::Door(d) => {
            let t = p.types.door.get(&d.door_type);
            (t.map_or(1.0, |t| glass(&t.frame, false)), 0.0)
        }
        ElementData::Wall(w) => match p
            .types
            .wall
            .get(&w.wall_type)
            .and_then(|t| t.curtain.as_ref())
        {
            Some(c) => {
                let clear = |w: &String| p.types.glass(w);
                let panels = match c.panels.len() {
                    0 => 1.0,
                    n => c.panels.iter().filter(|w| clear(w)).count() as f64 / n as f64,
                };
                (
                    (1.0 - c.mullion / c.every.max(1.0)).max(0.0) * panels,
                    c.spandrel,
                )
            }
            None => (1.0, 0.0),
        },
        _ => (1.0, 0.0),
    }
}

fn pane(p: &Project, l: &Light) -> Pane {
    let along = Point2::new(-l.out.y, l.out.x);
    let long = along.x.hypotenuse(along.y);
    let along = match long > 1e-9 {
        true => [along.x / long, along.y / long, 0.0],
        false => [1.0, 0.0, 0.0],
    };
    let out = [l.out.x, l.out.y, l.up];
    let up = [
        out[1] * along[2] - out[2] * along[1],
        out[2] * along[0] - out[0] * along[2],
        out[0] * along[1] - out[1] * along[0],
    ];
    let lies = l.up > 0.0;
    let high = if lies { l.wide } else { l.z1 - l.z0 };
    let (part, head) = share(p, &p.elements[l.item], (l.whole, high));
    let (z, high) = match lies {
        true => (l.z1, high),
        false => (f64::midpoint(l.z0, l.z1 - head), (high - head).max(0.0)),
    };
    Pane {
        at: [l.at.x + l.out.x * l.deep, l.at.y + l.out.y * l.deep, z],
        along,
        up: up.map(|v| if up[2] < 0.0 { -v } else { v }),
        out,
        size: (l.wide, high),
        share: part * THROUGH,
        lies,
        deep: l.deep,
    }
}

impl Pane {
    /// What part of the light outside on open ground comes through it to `at`, on a face that looks along
    /// `looks`: from the sky, from the ground and from what stands outside.
    fn gives(&self, at: [f64; 3], looks: [f64; 3], near: &Near) -> f64 {
        let way = [0, 1, 2].map(|k| self.at[k] - at[k]);
        let far = way[0].hypotenuse(way[1]).hypotenuse(way[2]);
        // a far sliver of glass: nothing one could read
        let most = self.size.0 * self.size.1 / (far * far);
        if most * self.share < LEAST {
            return 0.0;
        }
        let step = (far * PART).clamp(PIECE.0, PIECE.1);
        let count = |size: Mm| (size / step).ceil().max(1.0) as usize;
        let (n, m) = (count(self.size.0), count(self.size.1));
        // one piece of a net of n by m: what it takes of what the face sees, and how bright it is
        let piece = |(i, j): (usize, usize), (n, m): (usize, usize)| {
            let part = |k: usize, n: usize| (k as f64 + 0.5) / n as f64 - 0.5;
            let (a, b) = (part(i, n) * self.size.0, part(j, m) * self.size.1);
            let to = [0, 1, 2].map(|k| self.at[k] + self.along[k] * a + self.up[k] * b);
            let d = [0, 1, 2].map(|k| to[k] - at[k]);
            let far = d[0].hypotenuse(d[1]).hypotenuse(d[2]).max(1.0);
            let d = d.map(|v| v / far);
            let (through, falls) = (dot(d, self.out), dot(d, looks));
            if falls <= 1e-9 || through <= 1e-9 {
                return (0.0, 0.0, Seen::Sky);
            }
            let area = self.size.0 * self.size.1 / n as f64 / m as f64;
            let takes = falls * area * through / (far * far);
            // over the steps of a roof
            let over = if self.lies { 60.0 } else { 0.0 };
            let outer = [to[0], to[1], to[2] + over];
            let seen = match self.lies || near.stops(at, d, f64::MAX) {
                true if near.stops(outer, d, f64::MAX) => match near.under(outer, d) {
                    true => Seen::Under,
                    false => Seen::House,
                },
                true if !self.lies => Seen::Nothing,
                _ if d[2] > 0.0 => Seen::Sky,
                _ => Seen::Ground,
            };
            (takes * seen.bright(d[2]), takes, seen)
        };
        let rough: Vec<(f64, f64, Seen)> =
            (0..n * m).map(|k| piece((k % n, k / n), (n, m))).collect();
        let mut sum = 0.0;
        for (k, (gives, takes, seen)) in rough.iter().enumerate() {
            let (i, j) = (k % n, k / n);
            let other = |near: bool, at: usize| near && rough[at].2 != *seen;
            let edge = other(i > 0, k.wrapping_sub(1))
                || other(i + 1 < n, k + 1)
                || other(j > 0, k.wrapping_sub(n))
                || other(j + 1 < m, k + n);
            // where something begins to stand in the way one looks closer, unless it is next to nothing
            sum += match edge && takes * self.share > SPECK {
                true => (0..FINE * FINE)
                    .map(|f| {
                        let at = (i * FINE + f % FINE, j * FINE + f / FINE);
                        piece(at, (n * FINE, m * FINE)).0
                    })
                    .sum(),
                false => *gives,
            };
        }
        sum * self.share / OPEN
    }

    /// As [`Pane::gives`], for a piece of a wall, the ceiling or the floor: in large pieces, by what one sees
    /// from the middle of the window; the sides of the hole in the wall stand in the way.
    fn throws(&self, at: [f64; 3], looks: [f64; 3], view: &View) -> f64 {
        let way = [0, 1, 2].map(|k| self.at[k] - at[k]);
        let far = way[0].hypotenuse(way[1]).hypotenuse(way[2]);
        let (wide, high) = self.size;
        if dot(way, self.out) <= 0.0 || wide * high / (far * far) * self.share < LEAST {
            return 0.0;
        }
        let step = (far * ROUGH_PART).clamp(ROUGH.0, ROUGH.1);
        let count = |size: Mm| (size / step).ceil().max(1.0) as usize;
        let (n, m) = (count(wide), count(high));
        let area = wide * high / n as f64 / m as f64;
        let piece = |k: usize| {
            let part = |k: usize, n: usize| (k as f64 + 0.5) / n as f64 - 0.5;
            let (a, b) = (part(k % n, n) * wide, part(k / n, m) * high);
            let d = [0, 1, 2].map(|k| way[k] + self.along[k] * a + self.up[k] * b);
            let far2 = dot(d, d).max(1.0);
            let d = d.map(|v| v / far2.sqrt());
            let (through, falls) = (dot(d, self.out), dot(d, looks));
            if falls <= 1e-9 || through <= 1e-9 {
                return 0.0;
            }
            let (along, up) = (dot(d, self.along), dot(d, self.up));
            // where it comes through the inner face
            let (x, y) = (
                a - along / through * self.deep,
                b - up / through * self.deep,
            );
            if x.abs() > wide / 2.0 || y.abs() > high / 2.0 {
                return 0.0;
            }
            falls * area * through / far2 * view.at(along, up)
        };
        (0..n * m).map(piece).sum::<f64>() * self.share / OPEN
    }

    /// The part of a piece of wall at `on` that it takes, for what the wall gives back.
    fn covers(&self, on: &Spot, floor: Mm) -> f64 {
        let d = [
            on.at[0] - self.at[0],
            on.at[1] - self.at[1],
            on.at[2] + floor - self.at[2],
        ];
        let flat = dot(d, self.out).abs() < 900.0 && dot(on.looks, self.out) < -0.5;
        let in_it = dot(d, self.along).abs() < self.size.0 / 2.0
            && dot(d, self.up).abs() < self.size.1 / 2.0;
        f64::from(u8::from(flat && in_it && !self.lies))
    }
}

/// What one sees through a piece of a window.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Seen {
    Sky,
    Ground,
    /// A wall or roof outside.
    House,
    /// A roof or balcony from below.
    Under,
    /// Something in the room or the wall itself.
    Nothing,
}

impl Seen {
    /// By the zenith, `up` of a way of length 1.
    fn bright(self, up: f64) -> f64 {
        match self {
            Seen::Sky => (1.0 + 2.0 * up) / 3.0,
            Seen::Ground => GROUND * OPEN / PI,
            Seen::House => HOUSE * OPEN / PI,
            Seen::Under => UNDER * OPEN / PI,
            Seen::Nothing => 0.0,
        }
    }
}

/// How bright it is outside a window, from its middle, by how far a way leans along and up it.
struct View(Vec<f64>);

impl View {
    fn new(x: &Pane, near: &Near) -> View {
        let over = if x.lies { 60.0 } else { 0.0 };
        let eye = [x.at[0], x.at[1], x.at[2] + over];
        let lean = |k: usize| (k as f64 + 0.5) / WAYS as f64 * 2.0 - 1.0;
        let of = |k: usize| {
            let (a, b) = (lean(k % WAYS), lean(k / WAYS));
            let out = (1.0 - a * a - b * b).max(0.0).sqrt();
            let d = [0, 1, 2].map(|i| x.along[i] * a + x.up[i] * b + x.out[i] * out);
            let seen = match near.stops(eye, d, f64::MAX) {
                true if near.under(eye, d) => Seen::Under,
                true => Seen::House,
                _ if d[2] > 0.0 => Seen::Sky,
                _ => Seen::Ground,
            };
            seen.bright(d[2])
        };
        View((0..WAYS * WAYS).map(of).collect())
    }

    fn at(&self, along: f64, up: f64) -> f64 {
        let k = |v: f64| (((v + 1.0) / 2.0 * WAYS as f64) as usize).min(WAYS - 1);
        self.0[k(up) * WAYS + k(along)]
    }
}

/// The rooms `wanted` picks with what looks out of them, in the order of the model.
fn looking(p: &Project, g: &Geometry, wanted: impl Fn(usize) -> bool) -> Vec<(usize, Size)> {
    let spaces: Vec<usize> = (p.elements.iter().enumerate())
        .filter(|(i, e)| {
            matches!(&e.data, ElementData::Space(s) if !s.massing)
                && e.kind() == Kind::Space
                && wanted(*i)
        })
        .map(|x| x.0)
        .collect();
    // each room as a home of its own: what looks out of it is found the same way
    let own = |i: &usize| Home {
        name: p.elements[*i].name.clone(),
        levels: vec![p.elements[*i].level.clone()],
        kind: None,
        rooms: vec![*i],
        open: Vec::new(),
        mix: None,
    };
    let homes: Vec<Home> = spaces.iter().map(own).collect();
    if homes.is_empty() {
        return Vec::new();
    }
    spaces.into_iter().zip(measure(p, g, &homes)).collect()
}

/// The rooms with a window to the open air, in the order of the model, or only those `wanted` picks.
pub fn days(p: &Project, g: &Geometry, wanted: impl Fn(usize) -> bool) -> Vec<Day> {
    let all = found(p, g, wanted, false);
    all.into_iter().map(|x| x.0).collect()
}

/// The same with even rows of percent over each room, for curves and colours.
pub fn nets(p: &Project, g: &Geometry, wanted: impl Fn(usize) -> bool) -> Vec<(Day, Net)> {
    let all = found(p, g, wanted, true);
    all.into_iter().filter_map(|x| Some((x.0, x.1?))).collect()
}

fn found(
    p: &Project,
    g: &Geometry,
    wanted: impl Fn(usize) -> bool,
    rows: bool,
) -> Vec<(Day, Option<Net>)> {
    let sizes = looking(p, g, wanted);
    if sizes.is_empty() {
        return Vec::new();
    }
    let shade = Shade::new(p, g);
    let slabs = Slabs::new(p, &g.items);
    let one = |(i, s): &(usize, Size)| {
        let i = *i;
        let lights: Vec<&Light> = s.lights.iter().filter(|l| l.glass).collect();
        let mut ring = furniture::clear(p, &g.items, &g.items[i]);
        if lights.is_empty() || ring.len() < 3 {
            return None;
        }
        bimowl_lux::turn(&mut ring);
        let floor = p.level(&p.elements[i].level)?.elevation;
        let high = |l: &&&Light| if l.up > 0.0 { l.wide } else { l.z1 - l.z0 };
        let glass = lights.iter().map(|l| l.wide * high(&l) / 1e6).sum();
        let z = floor + TABLE;
        let panes: Vec<Pane> = lights.iter().map(|l| pane(p, l)).collect();
        let near: Vec<_> = lights.iter().map(|l| shade.near(&ring, z, l)).collect();
        let e = &p.elements[i];
        let drop = p.worn(e).map_or(0.0, |f| f.drop);
        let high = slabs.headroom(&e.level, &g.items[i]) - drop;
        let shape = Shape::of(p, e, &ring, high)?;
        let posts = bimowl_lux::posts(p, g, i, &ring);
        let (points, step) = bimowl_lux::places(p, g, i, &ring, APART);
        let falls = |on: &Spot| {
            let at = [on.at[0], on.at[1], on.at[2] + z];
            let give = panes.iter().zip(&near);
            100.0
                * give
                    .map(|(x, near)| x.gives(at, on.looks, near))
                    .sum::<f64>()
        };
        let views: Vec<View> = panes
            .iter()
            .zip(&near)
            .map(|(x, n)| View::new(x, n))
            .collect();
        let mut room = Closed::new(&ring, shape.over, shape.back, &posts);
        let first = |on: &Spot| {
            let at = [on.at[0], on.at[1], on.at[2] + z];
            let from = panes.iter().zip(&views).filter(|(x, _)| {
                let inner = [0, 1, 2].map(|k| x.at[k] - x.out[k] * (x.deep + 50.0));
                x.lies || room.sees(on.at, inner)
            });
            100.0 * from.map(|(x, v)| x.throws(at, on.looks, v)).sum::<f64>()
        };
        let first = room.spots().map(first).collect();
        room.open(first, |on| panes.iter().map(|x| x.covers(on, z)).sum());
        let at = |q: Point2| {
            let on = Spot {
                at: [q.x, q.y, 0.0],
                looks: [0.0, 0.0, 1.0],
            };
            falls(&on) + room.thrown(&on)
        };
        let net = rows.then(|| {
            let of = |f: fn(&Point2) -> Mm| {
                let all = ring.iter().map(f);
                let ends = (
                    all.clone().fold(f64::MAX, f64::min),
                    all.fold(f64::MIN, f64::max),
                );
                ends.1 - ends.0
            };
            let most = (of(|q| q.x).max(of(|q| q.y)) / ALONG).clamp(ROWS.0, ROWS.1);
            bimowl_lux::finer(&ring, &posts, most, at)
        });
        let day = Day {
            room: i,
            points: points.into_iter().map(|q| (q, at(q))).collect(),
            step,
            glass,
        };
        Some((day, net))
    };
    sizes.iter().filter_map(one).collect()
}

/// W0632: half of a room has less daylight than `rule room daylight min` asks; once for each use, the
/// darkest room.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let asked = |r: &Rule| r.kind == Kind::Space && r.measure == "daylight";
    if !p.rules.iter().any(asked) {
        return Vec::new();
    }
    let usage = |i: usize| match &p.elements[i].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    };
    let least = |i: usize| p.least("daylight", usage(i));
    let rooms: Vec<usize> = (0..p.elements.len())
        .filter(|i| matches!(&p.elements[*i].data, ElementData::Space(s) if !s.massing))
        .filter(|i| least(*i).is_some())
        .collect();
    let lit = days(p, g, |i| rooms.contains(&i));
    let has = |i: usize| lit.iter().find(|d| d.room == i);
    let mut dark: Vec<(usize, f64, usize)> = Vec::new();
    for i in rooms {
        let got = has(i).map_or(0.0, Day::median);
        if got >= least(i).unwrap_or_default() - 0.005 {
            continue;
        }
        match dark.iter_mut().find(|w| usage(w.0) == usage(i)) {
            Some(w) => {
                w.2 += 1;
                if got < w.1 {
                    (w.0, w.1) = (i, got);
                }
            }
            None => dark.push((i, got, 1)),
        }
    }
    let one = |(i, got, n): (usize, f64, usize)| {
        let need = least(i)?;
        let more = match n {
            1 => String::new(),
            n => format!(" (and {} more of {})", n - 1, usage(i)),
        };
        let id = p.elements[i].id();
        let by = p.by("room daylight", usage(i));
        let (msg, hint) = match has(i) {
            None => (
                format!(
                    "{id} has no window to the open air, half of it should have {need} % of the light outside{by}{more}"
                ),
                "a window or a door of glass in an outer wall, or a skylight in the roof"
                    .to_string(),
            ),
            Some(d) => {
                let glass = d.glass * (need / got.max(0.01) - 1.0);
                let add = match glass < 2.0 * d.glass {
                    true => format!(
                        "about {:.1} m2 more of windows beside the {:.1} there are",
                        (glass * 10.0).ceil() / 10.0,
                        d.glass
                    ),
                    false => {
                        "windows in another wall too, a skylight, or a room less deep".to_string()
                    }
                };
                (
                    format!(
                        "half of {id} has {got:.1} % of the light outside or less, min {need}{by}{more}"
                    ),
                    format!(
                        "{add}; high ones reach deeper; `bimowl light <model> --day {}` shows where it is dark",
                        p.elements[i].name
                    ),
                )
            }
        };
        let (file, line, col) = origins.get(i)?;
        Some(Diagnostic::warning(file, *line, *col, "W0632", msg).with_hint(&hint))
    };
    dark.into_iter().filter_map(one).collect()
}

pub mod lamps;
pub mod sun;
#[cfg(test)]
mod tests;
