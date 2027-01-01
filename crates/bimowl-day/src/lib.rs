// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Daylight: what part of the light outside comes straight from the sky to places of a room at the height of a
//! table, on an overcast day. The sky is that of the CIE, three times as bright overhead as at the horizon;
//! it needs no weather. In the way stand the building itself and its neighbours; what of a window is frame
//! and what glass keeps back is taken off. Trees, curtains, furniture and light thrown back are left out.

use bimowl_core::math::Exact;
use bimowl_core::model::{Element, ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::{Geometry, furniture};
use bimowl_homes::sun::Shade;
use bimowl_homes::{Home, Light, measure};
use bimowl_light::TABLE;
use std::f64::consts::PI;

/// What clean glass of two panes lets through, seen from the front, and a year's dirt on it: bimowl's own.
pub const THROUGH: f64 = 0.7;
/// A window is looked at in pieces no larger than this, nor than a part of the way to it.
const PIECE: (Mm, Mm) = (75.0, 500.0);
const PART: f64 = 0.12;
/// Into so many parts each way is a piece cut at an edge.
const FINE: usize = 4;
/// Places are no farther apart than this, and less in a small room.
const APART: Mm = 1500.0;
/// A piece that takes less of what one sees than this is left out.
const LEAST: f64 = 2e-4;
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
    }
}

impl Pane {
    /// What part of the light outside on open ground comes through it to `at`, on a face that looks up.
    fn gives(&self, at: [f64; 3], stops: &dyn Fn([f64; 3], [f64; 3]) -> bool) -> f64 {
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
        // what one piece of a net of n by m gives, if nothing stood in its way, and whether it does
        let piece = |(i, j): (usize, usize), (n, m): (usize, usize)| {
            let part = |k: usize, n: usize| (k as f64 + 0.5) / n as f64 - 0.5;
            let (a, b) = (part(i, n) * self.size.0, part(j, m) * self.size.1);
            let to = [0, 1, 2].map(|k| self.at[k] + self.along[k] * a + self.up[k] * b);
            let d = [0, 1, 2].map(|k| to[k] - at[k]);
            let far = d[0].hypotenuse(d[1]).hypotenuse(d[2]).max(1.0);
            let d = d.map(|v| v / far);
            let through = dot(d, self.out);
            if d[2] <= 0.0 || through <= 0.0 {
                return (0.0, false);
            }
            let eye = if self.lies {
                [to[0], to[1], to[2] + 60.0]
            } else {
                at
            };
            let area = self.size.0 * self.size.1 / n as f64 / m as f64;
            // the sky there, (1 + 2 sin) / 3 of the zenith, on a face that looks up
            let gives = (1.0 + 2.0 * d[2]) / 3.0 * d[2] * area * through / (far * far);
            (gives, stops(eye, d))
        };
        let rough: Vec<(f64, bool)> = (0..n * m).map(|k| piece((k % n, k / n), (n, m))).collect();
        let mut sum = 0.0;
        for (k, (gives, shut)) in rough.iter().enumerate() {
            let (i, j) = (k % n, k / n);
            let other = |near: bool, at: usize| near && rough[at].1 != *shut;
            let edge = other(i > 0, k.wrapping_sub(1))
                || other(i + 1 < n, k + 1)
                || other(j > 0, k.wrapping_sub(n))
                || other(j + 1 < m, k + n);
            // where something begins to stand in the way one looks closer
            sum += match (edge, shut) {
                (true, _) => (0..FINE * FINE)
                    .map(|f| {
                        let at = (i * FINE + f % FINE, j * FINE + f / FINE);
                        piece(at, (n * FINE, m * FINE))
                    })
                    .filter(|x| !x.1)
                    .map(|x| x.0)
                    .sum(),
                (false, false) => *gives,
                (false, true) => 0.0,
            };
        }
        // on open ground such a sky gives 7/9 π of its zenith
        sum * self.share / (7.0 / 9.0 * PI)
    }
}

/// The rooms with a window to the open air, in the order of the model, or only those `wanted` picks.
pub fn days(p: &Project, g: &Geometry, wanted: impl Fn(usize) -> bool) -> Vec<Day> {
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
    let sizes = measure(p, g, &homes);
    let shade = Shade::new(p, g);
    let one = |(i, s): (usize, &bimowl_homes::Size)| {
        let lights: Vec<&Light> = s.lights.iter().filter(|l| l.glass).collect();
        let ring = furniture::clear(p, &g.items, &g.items[i]);
        if lights.is_empty() || ring.len() < 3 {
            return None;
        }
        let floor = p.level(&p.elements[i].level)?.elevation;
        let high = |l: &&&Light| if l.up > 0.0 { l.wide } else { l.z1 - l.z0 };
        let glass = lights.iter().map(|l| l.wide * high(&l) / 1e6).sum();
        let z = floor + TABLE;
        let panes: Vec<Pane> = lights.iter().map(|l| pane(p, l)).collect();
        let near: Vec<_> = lights.iter().map(|l| shade.near(&ring, z, l)).collect();
        let (points, step) = bimowl_lux::places(p, g, i, &ring, APART);
        let at = |q: Point2| {
            let give = panes.iter().zip(&near);
            let give = give.map(|(x, near)| x.gives([q.x, q.y, z], &|e, d| near.stops(e, d)));
            100.0 * give.sum::<f64>()
        };
        Some(Day {
            room: i,
            points: points.into_iter().map(|q| (q, at(q))).collect(),
            step,
            glass,
        })
    };
    let pairs = spaces.iter().copied().zip(&sizes);
    pairs.filter_map(one).collect()
}

#[cfg(test)]
mod tests;
