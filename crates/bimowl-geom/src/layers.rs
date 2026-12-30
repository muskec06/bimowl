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

/// The lower edge of a ceiling as it hangs.
pub struct Edge<'a> {
    /// Where it ends towards the middle of the room.
    pub ring: &'a [Point2],
    /// Its height over the zero, and how much higher the field in the middle hangs.
    pub low: Mm,
    pub high: Mm,
    /// With light in it: the back of the trough, and how high the lip before that is.
    pub trough: Option<(&'a [Point2], Mm)>,
}

/// The border of the ceiling `part` of a room.
pub fn border(part: &Part) -> Option<Edge<'_>> {
    let [field, band, lip @ ..] = &part.solids[..] else {
        return None;
    };
    let Profile::Polygon { outer, .. } = &field.profile else {
        return None;
    };
    let (low, high) = (band.z0, field.z0 - band.z0);
    let edge = |ring, trough| Edge {
        ring,
        low,
        high,
        trough,
    };
    match lip {
        [] => Some(edge(outer, None)),
        [lip] => match &lip.profile {
            Profile::Polygon { holes, .. } => {
                Some(edge(holes.first()?, Some((outer, lip.z1 - lip.z0))))
            }
            _ => None,
        },
        _ => None,
    }
}

/// The trough of a border with light: its width, the most that stays open over the lip, and the strip in it.
const TROUGH: Mm = 120.0;
const GAP: Mm = 100.0;
const STRIP: (Mm, Mm, Mm) = (30.0, 20.0, 10.0);

/// A ceiling as the field within `inner` and the band round it; `None` where a hole lies across the edge.
fn split(whole: &Profile, inner: Vec<Point2>) -> Option<(Profile, Profile)> {
    let Profile::Polygon { outer, holes } = whole else {
        return None;
    };
    let (mut of_field, mut of_band) = (Vec::new(), vec![inner.clone()]);
    for h in holes {
        let next = h.iter().cycle().skip(1);
        let mids = h.iter().zip(next);
        let mids = mids.map(|(a, b)| Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0));
        let within = h.iter().copied().chain(mids);
        let within = within.filter(|q| poly::inside(*q, &inner)).count();
        match within {
            0 if !inner.iter().any(|q| poly::inside(*q, h)) => of_band.push(h.clone()),
            n if n == 2 * h.len() => of_field.push(h.clone()),
            _ => return None,
        }
    }
    let of = |outer, holes| Profile::Polygon { outer, holes };
    Some((of(inner, of_field), of(outer.clone(), of_band)))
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
            let edge = f.border.and_then(|b| {
                // from the faces of the walls
                let clear = crate::furniture::clear(p, items, it);
                let low = body.z0 + slabs.headroom(&e.level, it) - b.drop;
                let ring = poly::inset(&clear, b.width).filter(|_| low > body.z0)?;
                let of = |profile, z0, z1| Prism { profile, z0, z1 };
                let between = |outer, hole| Profile::Polygon {
                    outer,
                    holes: vec![hole],
                };
                if !b.cove {
                    let (field, band) = split(&profile, ring)?;
                    return Some((vec![of(field, z0, z1), of(band, low, z1)], None));
                }
                let within = |d: Mm| poly::inset(&clear, b.width - TROUGH + d);
                let (field, band) = split(&profile, within(0.0)?)?;
                let top = z0 - GAP.min((z0 - low) / 2.0);
                let lip = between(within(0.0)?, ring);
                let strip = between(within(STRIP.0)?, within(STRIP.0 + STRIP.1)?);
                Some((
                    vec![of(field, z0, z1), of(band, low, z1), of(lip, low, top)],
                    Some(of(strip, top, top + STRIP.2)),
                ))
            });
            let (solids, strip) = edge.unwrap_or_else(|| (vec![Prism { profile, z0, z1 }], None));
            let light = strip.map(|s| Part {
                material: "light".into(),
                ..part(vec![s], Vec::new())
            });
            out.push((i, part(solids, Vec::new())));
            out.extend(light.map(|l| (i, l)));
        }
    }
    out
}
