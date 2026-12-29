// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Bodies inside an element that is one body for joins, clashes and volumes: the layers of a
//! wall or slab, and the ceiling of a room.

use crate::lining::{self, Lid};
use crate::roof::{Face, Foot};
use crate::{Item, Part, Prism, Profile, poly};
use bimowl_core::model::{
    Element, ElementData, Kind, Layer, Mm, Opening, OpeningHost, Point2, Project, Track, core,
};
use std::collections::BTreeMap;

/// Thickness of a ceiling: one board.
pub const CEILING: Mm = 12.5;

/// Where a layer lies: across a wall from its centre line, positive to the left, or below the
/// top of a slab, negative.
#[derive(Debug, Clone, PartialEq)]
pub struct Strip {
    pub material: String,
    pub core: bool,
    pub at: (Mm, Mm),
}

/// The strips of `layers` from `start` in direction `way` (1 or -1); sheets of one layer together.
pub(crate) fn strips(layers: &[Layer], start: Mm, way: Mm) -> Vec<Strip> {
    let heart = core(layers);
    let mut v = start;
    let mut out = Vec::new();
    for (i, l) in layers.iter().enumerate() {
        let end = v + way * l.total();
        // studs with wool between them are mostly wool
        let material = l.fill.as_ref().unwrap_or(&l.material);
        out.push(Strip {
            material: material.clone(),
            core: heart == Some(i),
            at: (v.min(end), v.max(end)),
        });
        v = end;
    }
    out
}

impl Item {
    /// The layers as bodies without the voids; `line` is the centre line of a wall. Empty for an
    /// element of one material.
    pub fn layer_bodies(&self, line: Option<&Track>) -> Vec<(&Strip, Prism)> {
        let mut out = Vec::new();
        for s in &self.solids {
            for l in &self.layers {
                let body = match (self.kind, line, &s.profile) {
                    (Kind::Slab, ..) => Prism {
                        profile: s.profile.clone(),
                        z0: s.z1 + l.at.0,
                        z1: s.z1 + l.at.1,
                    },
                    (_, Some(line), Profile::Polygon { outer, .. }) => {
                        let us = outer.iter().map(|q| line.local(*q).0);
                        let (u0, u1) =
                            us.fold((Mm::MAX, Mm::MIN), |(a, b), u| (a.min(u), b.max(u)));
                        Prism {
                            profile: Profile::poly(line.strip(l.at, u0, u1).0),
                            ..*s
                        }
                    }
                    _ => continue,
                };
                out.push((l, body));
            }
        }
        out
    }
}

/// The slabs of each level with their thickness, to see what is above a room.
pub struct Slabs<'a> {
    p: &'a Project,
    on: BTreeMap<&'a str, Vec<(&'a [Point2], Mm)>>,
    holes: BTreeMap<&'a str, Vec<&'a [Point2]>>,
}

impl<'a> Slabs<'a> {
    pub fn new(p: &'a Project, items: &'a [Item]) -> Self {
        Self::of(p, items, p.elements.iter().enumerate())
    }

    /// Only those over the rooms of `level`, for a single [`Self::headroom`].
    pub(crate) fn over(p: &'a Project, items: &'a [Item], level: &str) -> Self {
        let above = p.level_above(level);
        Self::of(
            p,
            items,
            above.into_iter().flat_map(|l| p.numbered_on(&l.name)),
        )
    }

    fn of(
        p: &'a Project,
        items: &'a [Item],
        elements: impl Iterator<Item = (usize, &'a Element)>,
    ) -> Self {
        let mut on: BTreeMap<&str, Vec<_>> = BTreeMap::new();
        let mut holes: BTreeMap<&str, Vec<&[Point2]>> = BTreeMap::new();
        for (i, e) in elements {
            let Some(it) = items.get(i) else {
                continue;
            };
            if let ElementData::Opening(Opening {
                host: OpeningHost::Slab { .. },
            }) = &e.data
                && let Some(Profile::Polygon { outer, .. }) = it.solids.first().map(|s| &s.profile)
            {
                holes.entry(&e.level).or_default().push(outer);
            }
            let (ElementData::Slab(s), None) = (&e.data, &it.pitched) else {
                continue;
            };
            let th = p.types.slab.get(&s.slab_type).map_or(0.0, |t| t.thickness);
            for body in &it.solids {
                if let Profile::Polygon { outer, .. } = &body.profile {
                    on.entry(&e.level).or_default().push((outer.as_slice(), th));
                }
            }
        }
        Slabs { p, on, holes }
    }

    /// The openings in the slab of `level` that lie within a room's outline.
    pub fn holes(&self, level: &str, ring: &[Point2]) -> Vec<Vec<Point2>> {
        let all = self.holes.get(level).into_iter().flatten();
        let hit = all.filter(|h| poly::covers(ring, h));
        hit.map(|h| h.to_vec()).collect()
    }

    /// Height from the floor of a room to the slab above its middle, or to the next level.
    pub fn headroom(&self, level: &str, room: &Item) -> Mm {
        let Some(body) = room.solids.first() else {
            return 0.0;
        };
        let ring = match &body.profile {
            Profile::Polygon { outer, .. } => outer.as_slice(),
            Profile::Circle { .. } => &[],
        };
        let n = ring.len().max(1) as f64;
        let mid = Point2::new(
            ring.iter().map(|q| q.x).sum::<Mm>() / n,
            ring.iter().map(|q| q.y).sum::<Mm>() / n,
        );
        let above = self.p.level_above(level);
        let above = above.and_then(|l| self.on.get(l.name.as_str()));
        let slab = above.and_then(|s| s.iter().find(|x| poly::inside(mid, x.0)));
        body.z1 - body.z0 - slab.map_or(0.0, |x| x.1)
    }
}

/// Hangs the ceilings of `finish` into rooms that came from somewhere else.
pub fn hang(p: &Project, g: &mut crate::Geometry) {
    for (i, part) in ceilings(p, &g.items, &g.lids) {
        g.items[i].parts.push(part);
    }
}

/// The ceilings that `finish` hangs in rooms, by element.
pub(crate) fn ceilings(p: &Project, items: &[Item], lids: &[Lid]) -> Vec<(usize, Part)> {
    let mut all = p.types.finishes.values().chain(p.types.rooms.values());
    if all.all(|f| f.ceiling.is_none()) {
        return Vec::new();
    }
    let slabs = Slabs::new(p, items);
    let mut out = Vec::new();
    for (i, (e, it)) in p.elements.iter().zip(items).enumerate() {
        let (ElementData::Space(_), Some(body)) = (&e.data, it.solids.first()) else {
            continue;
        };
        let finish = p.worn(e);
        let Some((f, material)) = finish.and_then(|f| Some((f, f.ceiling.as_ref()?))) else {
            continue;
        };
        let part = |solids, faces| Part {
            pane: true,
            glass: false,
            own: true,
            material: material.clone(),
            look: None,
            solids,
            faces,
            rakes: Vec::new(),
        };
        // under a slope it follows that
        if let Some(l) = lining::lining(p, items, lids, i, lining::deep(f.drop)) {
            let board = l.ceiling.into_iter().map(|f| Face {
                z: f.z + CEILING,
                foot: Foot::Under(CEILING),
                ..f
            });
            out.push((i, part(Vec::new(), board.collect())));
            continue;
        }
        let z = body.z0 + slabs.headroom(&e.level, it) - f.drop;
        // without a drop it is stuck to the slab
        let (z0, z1) = match f.drop >= CEILING {
            true => (z, z + CEILING),
            false => (z - CEILING, z),
        };
        if z0 > body.z0 {
            let mut profile = body.profile.clone();
            if let (Profile::Polygon { outer, holes }, Some(l)) =
                (&mut profile, p.level_above(&e.level))
            {
                holes.extend(slabs.holes(&l.name, outer));
            }
            let solids = vec![Prism { profile, z0, z1 }];
            out.push((i, part(solids, Vec::new())));
        }
    }
    out
}
