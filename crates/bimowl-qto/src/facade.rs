// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The facade in numbers: what the outer walls show to each side, glass and cladding.
//!
//! A wall is outer where only one of its sides has a floor (as for `outside` looks). A curved wall
//! counts to every side it turns to. Floor and beam edges between the walls of two storeys are
//! not walls and not counted, nor are storeys mostly under the ground.

use crate::{Face, Measure, Row, panes};
use bimowl_core::model::{ElementData, Look, OpeningHost, Point2, Project, Track};
use bimowl_geom::{Geometry, Item, Profile, outward};
use std::collections::{BTreeMap, HashMap};

/// What a stretch of facade is made of (m²).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Skin {
    /// All of it, with windows, doors and openings.
    pub area: f64,
    pub glass: f64,
    /// Material or look to area; `frames` and `doors` are what is not glass in windows and doors,
    /// `mullions` the bars of curtain walls, `open` holes without a filling.
    pub solid: BTreeMap<String, f64>,
}

impl Skin {
    /// Share of glass, 0 to 1.
    pub fn share(&self) -> f64 {
        match self.area > 0.0 {
            true => self.glass / self.area,
            false => 0.0,
        }
    }

    fn put(&mut self, word: &str, area: f64) {
        if area.abs() > 1e-9 {
            *self.solid.entry(word.to_string()).or_default() += area;
        }
    }

    fn add(&mut self, other: &Skin) {
        self.area += other.area;
        self.glass += other.glass;
        for (w, a) in &other.solid {
            self.put(w, *a);
        }
    }
}

/// Skins by side and wall type, sides in the order of [`Look::ALL`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Facade {
    pub rows: Vec<(Look, String, Skin)>,
}

impl Facade {
    pub fn total(&self) -> Skin {
        self.sum(|_| true)
    }

    pub fn side(&self, side: Look) -> Skin {
        self.sum(|r| r.0 == side)
    }

    /// By wall type, in name order.
    pub fn types(&self) -> BTreeMap<&str, Skin> {
        let mut all: BTreeMap<&str, Skin> = BTreeMap::new();
        for (_, ty, skin) in &self.rows {
            all.entry(ty).or_default().add(skin);
        }
        all
    }

    fn sum(&self, of: impl Fn(&(Look, String, Skin)) -> bool) -> Skin {
        let mut all = Skin::default();
        self.rows
            .iter()
            .filter(|r| of(r))
            .for_each(|r| all.add(&r.2));
        all
    }
}

/// The side a wall faces at `u` along its line, by its outward normal.
fn side(line: &Track, u: f64, left: bool) -> usize {
    let d = line.at(u, 0.0).1;
    let n = if left {
        Point2::new(-d.y, d.x)
    } else {
        Point2::new(d.y, -d.x)
    };
    let to = |l: &Look| n.x * l.dir().x + n.y * l.dir().y;
    // the first of two as near, so that 45° does not depend on rounding
    (0..4).fold(0, |best, i| {
        let better = to(&Look::ALL[i]) > to(&Look::ALL[best]) + 1e-9;
        if better { i } else { best }
    })
}

/// Where along the line of its wall a thing in it stands.
fn middle(line: &Track, it: &Item) -> f64 {
    let Some(Profile::Polygon { outer, .. }) = it.solids.first().map(|s| &s.profile) else {
        return 0.0;
    };
    let us = outer.iter().map(|q| line.local(*q).0);
    us.sum::<f64>() / outer.len().max(1) as f64
}

/// `rows` are those of `takeoff(p, g)`, one per element.
pub fn facade(p: &Project, g: &Geometry, rows: &[Row]) -> Facade {
    let t = &p.types;
    let mut all: BTreeMap<(usize, &str), Skin> = BTreeMap::new();
    let mut walls: HashMap<(&str, &str), (Track, bool, &str)> = HashMap::new();
    let out = outward(p, g);
    let of = |r: &Row, m| r.get(m).unwrap_or(0.0);
    for (((e, it), row), left) in p.elements.iter().zip(&g.items).zip(rows).zip(out) {
        let (ElementData::Wall(w), Some(left)) = (&e.data, left) else {
            continue;
        };
        // a storey that is mostly under the ground at the middle of the wall
        let earth = match p.wall_track(&w.path) {
            Some(line) => p.earth_at(line.at(line.length() / 2.0, 0.0).0),
            None => p.earth(Point2::default()),
        };
        let foot = p.levels.iter().find(|l| l.name == e.level);
        let head = p.level_above(&e.level);
        if let (Some(a), Some(b)) = (foot, head)
            && (a.elevation + b.elevation) / 2.0 <= earth
        {
            continue;
        }
        let (Some(line), Some(ty)) = (p.wall_track(&w.path), t.wall.get(&w.wall_type)) else {
            continue;
        };
        // the air goes through a screen: what is behind it is the facade
        if t.screen(&e.data) {
            continue;
        }
        walls.insert((&e.level, &e.name), (line, left, &w.wall_type));
        let n = match line.arc {
            // pieces of about 5°, an even number for halves alike
            Some(arc) => (arc.turn().abs().to_degrees() / 10.0).ceil() as usize * 2,
            None => 1,
        };
        let material = match ty.layers.first() {
            Some(l) => l.material.as_str(),
            None => &ty.material,
        };
        for k in 0..n {
            let u = line.length() * (k as f64 + 0.5) / n as f64;
            let skin = all.entry((side(&line, u, left), &w.wall_type)).or_default();
            let area = of(row, Measure::GrossSideArea) / n as f64;
            skin.area += area;
            match (&ty.curtain, t.glass(material)) {
                (Some(_), _) => skin.put("mullions", area),
                (None, true) => skin.glass += area,
                (None, false) => skin.put(material, area),
            }
        }
        if ty.curtain.is_none() {
            continue;
        }
        for part in it.parts.iter().filter(|x| x.pane) {
            for solid in &part.solids {
                let one = bimowl_geom::Part {
                    solids: vec![solid.clone()],
                    ..part.clone()
                };
                let Profile::Polygon { outer, .. } = &solid.profile else {
                    continue;
                };
                let n = outer.len().max(1) as f64;
                let u = outer.iter().map(|q| line.local(*q).0).sum::<f64>() / n;
                let skin = all.entry((side(&line, u, left), &w.wall_type)).or_default();
                for (face, word, area) in panes(std::iter::once(&one)) {
                    let area = area * 1e-6;
                    skin.put("mullions", -area);
                    match face {
                        Face::Glass => skin.glass += area,
                        _ => skin.put(word, area),
                    }
                }
            }
        }
    }
    for ((e, it), row) in p.elements.iter().zip(&g.items).zip(rows) {
        let (wall, rest) = match &e.data {
            ElementData::Door(d) => (&d.wall, "doors"),
            ElementData::Window(w) => (&w.wall, "frames"),
            ElementData::Opening(o) => match &o.host {
                OpeningHost::Wall { wall, .. } => (wall, "open"),
                OpeningHost::Slab { .. } => continue,
            },
            _ => continue,
        };
        let Some((line, left, name)) = walls.get(&(e.level.as_str(), wall.as_str())) else {
            continue;
        };
        let Some(ty) = t.wall.get(*name) else {
            continue;
        };
        let at = side(line, middle(line, it), *left);
        let skin = all.entry((at, name)).or_default();
        let (area, glass) = (of(row, Measure::Area), of(row, Measure::GlassArea));
        let material = match ty.layers.first() {
            Some(l) => l.material.as_str(),
            None => &ty.material,
        };
        match (&ty.curtain, t.glass(material)) {
            (Some(_), _) => skin.put("mullions", -area),
            (None, true) => skin.glass -= area,
            (None, false) => skin.put(material, -area),
        }
        skin.glass += glass;
        skin.put(rest, area - glass);
    }
    let rows = all.into_iter().map(|((s, ty), mut skin)| {
        skin.solid.retain(|_, a| *a > 5e-4);
        (Look::ALL[s], ty.to_string(), skin)
    });
    Facade {
        rows: rows.collect(),
    }
}
