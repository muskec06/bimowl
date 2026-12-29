// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pads, strips and rafts: under the slab of their level where there is one (pads and strips under
//! its beams too), else right under what
//! stands on them. Strips meet at corners as the walls over them do.

use crate::poly::shared;
use crate::{Prism, Profile, joins};
use bimowl_core::math::Exact;
use bimowl_core::model::{
    Base, Element, ElementData, Mm, Point2, Project, Section, Track, Types, Wall, WallPath,
    WallType,
};
use std::collections::BTreeMap;

/// A strip's walls stand between their floors; only that they are as high as each other matters.
const HIGH: Mm = 1000.0;

/// Outlines of every footing, by element.
type Plans = BTreeMap<usize, Vec<Vec<Point2>>>;

/// Section of the column on a pad, thickness of the wall on a strip, where the footing is deep: it
/// goes on down to it.
fn stem(p: &Project, e: &Element) -> Option<Section> {
    let ElementData::Footing(x) = &e.data else {
        return None;
    };
    let (kind, name) = x.under.as_ref().filter(|_| x.deep.is_some())?;
    let mut on = p.elements_on(&e.level);
    let on = on.find(|o| o.kind() == *kind && o.name == *name)?;
    match &on.data {
        ElementData::Column(c) => p.types.column.get(&c.column_type).map(|t| t.section),
        ElementData::Wall(w) => p.types.wall.get(&w.wall_type).map(|t| Section::Rect {
            width: t.thickness,
            depth: t.thickness,
        }),
        _ => None,
    }
}

/// The outlines of the strips; of the walls that go down to them, if `stems`.
fn strips(p: &Project, stems: bool) -> Plans {
    // walls as wide as the strips, and nothing else
    let mut types = Types::default();
    for (n, t) in &p.types.footing {
        types.wall.insert(
            n.clone(),
            WallType {
                thickness: t.width.unwrap_or(0.0),
                material: t.material.clone(),
                curtain: None,
                layers: Vec::new(),
            },
        );
    }
    let mut elements = Vec::new();
    let mut at = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Footing(x) = &e.data else {
            continue;
        };
        let Base::Strip(path) = &x.base else {
            continue;
        };
        let mut ty = x.footing_type.clone();
        if stems {
            let Some(Section::Rect { width, .. }) = stem(p, e) else {
                continue;
            };
            ty = format!("{width}");
            let like = WallType {
                thickness: width,
                material: String::new(),
                curtain: None,
                layers: Vec::new(),
            };
            types.wall.insert(ty.clone(), like);
        }
        at.push(i);
        elements.push(Element {
            data: ElementData::Wall(wall(&ty, path)),
            level: e.level.clone(),
            name: e.name.clone(),
            arcs: e.arcs.clone(),
        });
    }
    if at.is_empty() {
        return Plans::new();
    }
    let walls = Project {
        grid: p.grid.clone(),
        levels: p.levels.clone(),
        types,
        elements,
        ..Project::default()
    };
    let mut lines = BTreeMap::new();
    for (k, e) in walls.elements.iter().enumerate() {
        let ElementData::Wall(w) = &e.data else {
            continue;
        };
        let z = p.level(&e.level).map_or(0.0, |l| l.elevation);
        let th = walls.types.wall.get(&w.wall_type);
        let th = th.map_or(0.0, |t| t.thickness);
        if let Some(line) = p.wall_track(&w.path) {
            lines.insert(k, (line, th, (z, z + HIGH)));
        }
    }
    let spans = joins::spans(&walls, &lines, &|_, _| None);
    let raft = |e: &Element| match &e.data {
        ElementData::Footing(x) => match &x.base {
            Base::Raft(all) => Some(all.iter().filter_map(|a| p.grid.resolve(a)).collect()),
            _ => None,
        },
        _ => None,
    };
    let deep = |e: &Element| match &e.data {
        ElementData::Footing(x) => x.deep,
        _ => None,
    };
    let pads: Vec<(&str, Option<Mm>, Vec<Point2>)> = (p.elements.iter())
        .filter_map(|e| {
            let ring = match stems {
                true => post(p, e),
                false => pad(p, e).or_else(|| raft(e)),
            };
            Some((e.level.as_str(), deep(e), ring?))
        })
        .collect();
    let plan = |(k, (line, th, _)): (&usize, &joins::WallLine)| {
        let whole = || vec![(0.0, line.length())];
        let pieces = spans.get(k).map_or_else(whole, joins::Span::pieces);
        let half = th / 2.0;
        // a pad or a raft as wide as the strip takes its place
        let level = walls.elements[*k].level.as_str();
        let on = pads
            .iter()
            .filter(|x| x.0 == level && x.1 == deep(&p.elements[at[*k]]))
            .filter_map(|(_, _, ring)| {
                let at = ring.iter().map(|q| line.local(*q));
                let far = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
                let (u0, u1, v0, v1) = at.fold(far, |b, (u, v)| {
                    (b.0.min(u), b.1.max(u), b.2.min(v), b.3.max(v))
                });
                (v0 <= 1.0 - half && v1 >= half - 1.0).then_some((u0, u1))
            });
        let mut pieces = pieces;
        for (a, b) in on {
            let cut = |(s, e): (Mm, Mm)| [(s, e.min(a)), (s.max(b), e)];
            pieces = pieces.into_iter().flat_map(cut).collect();
            pieces.retain(|(s, e)| e - s > 1.0);
        }
        let of = pieces
            .into_iter()
            .map(|(a, b)| line.strip((-half, half), a, b).0);
        (at[*k], of.collect())
    };
    lines.iter().map(plan).collect()
}

/// Outline of a pad.
fn pad(p: &Project, e: &Element) -> Option<Vec<Point2>> {
    let size = p.types.footing.get(e.type_name()?);
    plate(p, e, size.and_then(|t| t.size).unwrap_or_default())
}

/// Outline of the column that goes down to a pad; a round one as its square.
fn post(p: &Project, e: &Element) -> Option<Vec<Point2>> {
    match stem(p, e)? {
        Section::Rect { width, depth } => plate(p, e, (width, depth)),
        Section::Circle { diameter } => plate(p, e, (diameter, diameter)),
    }
}

/// A rectangle where a pad is, turned as it is.
fn plate(p: &Project, e: &Element, (w, d): (Mm, Mm)) -> Option<Vec<Point2>> {
    let ElementData::Footing(x) = &e.data else {
        return None;
    };
    let Base::Pad { at, rotation } = &x.base else {
        return None;
    };
    let at = p.grid.resolve(at).unwrap_or_default();
    let (s, c) = rotation.to_radians().sine_cosine();
    let corner = |(a, b): (f64, f64)| {
        let (x, y) = (a * w / 2.0, b * d / 2.0);
        Point2::new(at.x + x * c - y * s, at.y + x * s + y * c)
    };
    let all = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    Some(all.map(corner).to_vec())
}

fn wall(ty: &str, path: &WallPath) -> Wall {
    Wall {
        wall_type: ty.to_string(),
        path: path.clone(),
        height: None,
        under: false,
        lean: 0.0,
        dormer: None,
    }
}

/// The solids of every footing, by element.
pub(crate) fn solids(p: &Project) -> BTreeMap<usize, Vec<Prism>> {
    let mut plans = strips(p, false);
    let stems = strips(p, true);
    let ring = |all: &[bimowl_core::model::Anchor]| {
        let at = all.iter().filter_map(|a| p.grid.resolve(a));
        crate::ccw(at.collect())
    };
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Footing(x) = &e.data else {
            continue;
        };
        match &x.base {
            Base::Pad { .. } => {
                plans.insert(i, pad(p, e).into_iter().collect());
            }
            Base::Raft(all) => {
                plans.insert(i, vec![ring(all)]);
            }
            Base::Strip(_) => {}
        }
    }
    let mut out = BTreeMap::new();
    for (i, plan) in plans {
        let e = &p.elements[i];
        let ElementData::Footing(x) = &e.data else {
            continue;
        };
        let floors = p.elements_on(&e.level).filter_map(|s| match &s.data {
            ElementData::Slab(s) => {
                let t = p.types.slab.get(&s.slab_type)?;
                let r = ring(&s.boundary);
                let over = |q: &Vec<Point2>| shared(q, &r) > 1.0;
                plan.iter().any(over).then_some(t.thickness)
            }
            _ => None,
        });
        let floor = floors.fold(0.0, f64::max);
        // the beams between pads lie on them; in a raft there is no need for any
        let beams = p.elements_on(&e.level).filter_map(|b| match &b.data {
            ElementData::Beam(b) if !matches!(x.base, Base::Raft(_)) => {
                let (w, d) = match p.types.beam.get(&b.beam_type)?.section {
                    Section::Rect { width, depth } => (width, depth),
                    Section::Circle { diameter } => (diameter, diameter),
                };
                let line = Track::bow(p.grid.resolve(&b.start)?, p.grid.resolve(&b.end)?, b.rise);
                let r = line.strip((-w / 2.0, w / 2.0), 0.0, line.length()).0;
                let over = |q: &Vec<Point2>| shared(q, &r) > 1.0;
                plan.iter().any(over).then_some(d - b.top_offset)
            }
            _ => None,
        });
        let floor = beams.fold(floor, f64::max);
        let top = p.level(&e.level).map_or(0.0, |l| l.elevation) - floor;
        let deep = p.types.footing.get(&x.footing_type);
        let deep = deep.map_or(0.0, |t| t.thickness);
        let level = p.level(&e.level).map_or(0.0, |l| l.elevation);
        // not up into the floor
        let low = x.deep.map_or(top - deep, |v| (level - v).min(top - deep));
        // the footing first, then what goes down to it
        let mut all: Vec<Prism> = (plan.into_iter())
            .map(|q| Prism {
                profile: Profile::poly(q),
                z0: low,
                z1: low + deep,
            })
            .collect();
        if low + deep < top - 1.0 {
            let round = match (&x.base, stem(p, e)) {
                (Base::Pad { at, .. }, Some(Section::Circle { diameter })) => {
                    let center = p.grid.resolve(at).unwrap_or_default();
                    let radius = diameter / 2.0;
                    Some(Profile::Circle { center, radius })
                }
                _ => None,
            };
            let more = match round {
                Some(r) => vec![r],
                None => {
                    let walls = stems.get(&i).into_iter().flatten().cloned();
                    walls.chain(post(p, e)).map(Profile::poly).collect()
                }
            };
            all.extend(more.into_iter().map(|profile| Prism {
                profile,
                z0: low + deep,
                z1: top,
            }));
        }
        out.insert(i, all);
    }
    out
}
