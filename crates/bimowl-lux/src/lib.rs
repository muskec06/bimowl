// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! How bright it is from place to place: a net of points at the height of a table, the light that comes
//! straight from each lamp by its candela, and what ceiling, walls and floor throw back to one another.
//! As in [`bimowl_light`] the floor lies at the height of the table; no furniture or daylight.

mod back;
mod curves;
mod glare;
mod room;

pub use back::{Closed, Lamp, Shine, Spot};
pub use curves::{Net, ROUND};

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::Geometry;

/// How far the points keep from walls.
pub const MARGIN: Mm = 500.0;

/// The light in one room.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// Its place in `Project::elements`.
    pub room: usize,
    /// Where it is so bright, in lux after some years.
    pub points: Vec<(Point2, f64)>,
    /// From one point to the next.
    pub step: Mm,
    /// So many of its lamps have no file and shine by the cosine.
    pub plain: u32,
    pub lamps: u32,
    /// How much they dazzle who sits with the back to the middle of a wall, the worst of them: the unified
    /// glare rating of the CIE. `None` where a lamp has no file or its file no size.
    pub glare: Option<f64>,
}

impl Field {
    pub fn least(&self) -> f64 {
        self.points
            .iter()
            .map(|x| x.1)
            .fold(f64::INFINITY, f64::min)
    }

    pub fn most(&self) -> f64 {
        self.points.iter().map(|x| x.1).fold(0.0, f64::max)
    }

    pub fn mean(&self) -> f64 {
        self.points.iter().map(|x| x.1).sum::<f64>() / self.points.len().max(1) as f64
    }

    /// The least by the mean: 1 is the same everywhere.
    pub fn even(&self) -> f64 {
        match self.mean() {
            m if m > 0.0 => self.least() / m,
            _ => 0.0,
        }
    }
}

/// The rooms with lamps in the order of the model, or only those `wanted` picks.
pub fn fields(p: &Project, g: &Geometry, wanted: impl Fn(usize) -> bool) -> Vec<Field> {
    let all = found(p, g, wanted, false);
    all.into_iter().map(|x| x.0).collect()
}

/// The rooms of [`bimowl_light::rooms`]; those whose lamps all have a file with the mean of their points.
pub fn rooms(p: &Project, g: &Geometry) -> Vec<bimowl_light::Room> {
    let mut all = bimowl_light::rooms(p, g);
    if p.types.photos.is_empty() {
        return all;
    }
    let known = |i: usize| {
        all.iter()
            .any(|r| r.room == i && r.plain == 0 && r.lights > 0)
    };
    let known = fields(p, g, known);
    for f in known.iter().filter(|f| f.plain == 0) {
        if let Some(r) = all.iter_mut().find(|r| r.room == f.room) {
            r.seen = Some(f.mean());
        }
    }
    all
}

/// The same with a finer net that goes nearer to the walls, for curves and colours.
pub fn nets(p: &Project, g: &Geometry, wanted: impl Fn(usize) -> bool) -> Vec<(Field, Net)> {
    let all = found(p, g, wanted, true);
    all.into_iter().filter_map(|x| Some((x.0, x.1?))).collect()
}

fn found(
    p: &Project,
    g: &Geometry,
    wanted: impl Fn(usize) -> bool,
    fine: bool,
) -> Vec<(Field, Option<Net>)> {
    let lit = bimowl_light::rooms(p, g);
    let lit: Vec<_> = lit.into_iter().filter(|r| wanted(r.room)).collect();
    if lit.is_empty() {
        return Vec::new();
    }
    let lights = bimowl_points::points(p, g).points;
    let lights: Vec<_> = lights.into_iter().filter(|x| x.sort == "light").collect();
    lit.iter()
        .filter_map(|r| room::field(p, g, r, &lights, fine))
        .collect()
}

/// W0607: `rule room light even` is not met; once for each use, the least even room.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let asked = |r: &bimowl_core::model::Rule| r.kind == Kind::Space && r.measure == "even";
    if !p.rules.iter().any(asked) {
        return Vec::new();
    }
    let least = |i: usize| match &p.elements[i].data {
        ElementData::Space(s) => p.least("even", &s.usage).map(|v| (s.usage.as_str(), v)),
        _ => None,
    };
    let mut worst: Vec<(&str, f64, Field, usize)> = Vec::new();
    for f in fields(p, g, |i| least(i).is_some()) {
        let Some((of, min)) = least(f.room).filter(|x| f.even() + 0.005 < x.1) else {
            continue;
        };
        match worst.iter_mut().find(|w| w.0 == of) {
            Some(w) => {
                w.3 += 1;
                if f.even() < w.2.even() {
                    w.2 = f;
                }
            }
            None => worst.push((of, min, f, 1)),
        }
    }
    let one = |(of, min, f, n): (&str, f64, Field, usize)| {
        let (file, line, col) = origins.get(f.room)?;
        let more = match n {
            1 => String::new(),
            n => format!(" (and {} more of {of})", n - 1),
        };
        let msg = format!(
            "light in {} is {:.2} even: {:.0} lx at least, {:.0} on the mean (min {min}{}){more}",
            p.elements[f.room].id(),
            f.even(),
            f.least(),
            f.mean(),
            p.by("room even", of)
        );
        let hint = format!(
            "more lamps of fewer lumens in even rows: `points {of}: SPOT x6`, or ones with a wider beam; `bimowl light <model> --points {}` shows where it is dark",
            p.elements[f.room].name
        );
        Some(Diagnostic::warning(file, *line, *col, "W0607", msg).with_hint(&hint))
    };
    worst.into_iter().filter_map(one).collect()
}

#[cfg(test)]
mod tests;
