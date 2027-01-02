// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Bodies inside an element that is one body for joins, clashes and volumes: the layers of a
//! wall or slab, and the ceiling of a room.

use crate::lining::{self, Lid};
use crate::roof::{Face, Foot};
use crate::{Item, Part, Prism, Profile, poly};
use bimowl_core::math::Exact;
use bimowl_core::model::drain::clip;
use bimowl_core::model::{
    Border, Element, ElementData, Kind, Layer, Mm, Opening, OpeningHost, Point2, Project,
    RoomFinish, SlabType, Track, core,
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

/// Outline and type of a slab.
type Plate<'a> = (&'a [Point2], Option<&'a SlabType>);

/// The slabs of each level with their thickness, to see what is above a room.
pub struct Slabs<'a> {
    p: &'a Project,
    on: BTreeMap<&'a str, Vec<Plate<'a>>>,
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
        let mut on: BTreeMap<&str, Vec<Plate>> = BTreeMap::new();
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
            let th = p.types.slab.get(&s.slab_type);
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
        body.z1 - body.z0 - self.above(level, body).map_or(0.0, |x| x.thickness)
    }

    /// The type of the slab over the middle of a room.
    pub(crate) fn above(&self, level: &str, body: &Prism) -> Option<&'a SlabType> {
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
        above?.iter().find(|x| poly::inside(mid, x.0))?.1
    }
}

/// Hangs the ceilings of `finish` into rooms that came from somewhere else.
pub fn hang(p: &Project, g: &mut crate::Geometry) {
    for (i, part) in ceilings(p, &g.items, &g.lids) {
        g.items[i].parts.push(part);
    }
}

/// The lower edge of a ceiling as it hangs.
pub struct Edge {
    /// Where it ends towards the middle of the room: a ring, or a line along one side.
    pub line: Vec<Point2>,
    pub closed: bool,
    /// Its height over the zero, and how much higher the field in the middle hangs.
    pub low: Mm,
    pub high: Mm,
    /// With light in it: the back of the trough, and how high the lip before that is.
    pub trough: Option<(Vec<Point2>, Mm)>,
}

impl Edge {
    /// The pieces of such a line.
    pub fn pieces(&self, line: &[Point2]) -> Vec<(Point2, Point2)> {
        let n = line.len();
        let all = (0..n).map(|i| (line[i], line[(i + 1) % n]));
        all.take(if self.closed { n } else { n.saturating_sub(1) })
            .collect()
    }
}

/// The two places farthest from one another that both rings go through.
fn shared(a: &[Point2], b: &[Point2]) -> Option<Vec<Point2>> {
    let same = |p: &Point2, q: &Point2| (p.x - q.x).abs() < 1.0 && (p.y - q.y).abs() < 1.0;
    let both: Vec<Point2> = (a.iter().filter(|p| b.iter().any(|q| same(p, q))))
        .copied()
        .collect();
    let first = *both.first()?;
    let far = |o: Point2| {
        let by = |q: &&Point2| (q.x - o.x).hypotenuse(q.y - o.y);
        both.iter().max_by(|x, y| by(x).total_cmp(&by(y))).copied()
    };
    let one = far(first)?;
    let other = far(one)?;
    (!same(&one, &other)).then(|| vec![other, one])
}

/// The border of the ceiling `part` of a room.
pub fn border(part: &Part) -> Option<Edge> {
    let [field, band, lip @ ..] = &part.solids[..] else {
        return None;
    };
    let of = |s: &Prism| match &s.profile {
        Profile::Polygon { outer, holes } => Some((outer.clone(), holes.clone())),
        Profile::Circle { .. } => None,
    };
    let ((field_ring, _), (band_ring, holes)) = (of(field)?, of(band)?);
    let closed = holes.iter().any(|h| shared(h, &field_ring).is_some());
    let back = match closed {
        true => field_ring,
        false => shared(&field_ring, &band_ring)?,
    };
    let (mut back, mut trough) = (back, None);
    let line = match lip {
        [] => back,
        [lip] => {
            let (ring, holes) = of(lip)?;
            let line = match closed {
                true => holes.first()?.clone(),
                // its two long sides, from wall to wall
                false => {
                    let (a, b) = (back[0], back[1]);
                    let (dx, dy) = (b.x - a.x, b.y - a.y);
                    let long = dx.hypotenuse(dy).max(1.0);
                    let off =
                        |q: &&Point2| ((q.x - a.x) * dy - (q.y - a.y) * dx).abs() / long > 1.0;
                    let line = ring.iter().filter(off).copied().collect();
                    back = ring.iter().filter(|q| !off(q)).copied().collect();
                    line
                }
            };
            trough = Some((back, lip.z1 - lip.z0));
            line
        }
        _ => return None,
    };
    Some(Edge {
        line,
        closed,
        low: band.z0,
        high: field.z0 - band.z0,
        trough,
    })
}

/// How far the ceiling of a room hangs at a place that is so wide: the border only where all of it is over
/// that.
pub fn drop_at(f: &RoomFinish, it: &Item, q: Point2, by: Mm) -> Mm {
    let part = it.parts.first().filter(|x| border(x).is_some());
    let (Some(b), Some(part)) = (f.border, part) else {
        return f.drop;
    };
    let Profile::Polygon { outer, .. } = &part.solids[0].profile else {
        return f.drop;
    };
    let round = [(0.0, 0.0), (by, 0.0), (-by, 0.0), (0.0, by), (0.0, -by)];
    let mut round = round.iter().map(|d| Point2::new(q.x + d.0, q.y + d.1));
    match round.any(|q| poly::inside(q, outer)) {
        true => f.drop,
        false => b.drop,
    }
}

/// The trough of a border with light: its width, the most that stays open over the lip, and the strip in it.
const TROUGH: Mm = 120.0;
const GAP: Mm = 100.0;
const STRIP: (Mm, Mm, Mm) = (30.0, 20.0, 10.0);

type Rings = Vec<Vec<Point2>>;

/// Which of the holes of a ceiling lie in `ring` and which beside it; `None` where one lies across its edge.
fn sorted(holes: &[Vec<Point2>], ring: &[Point2]) -> Option<(Rings, Rings)> {
    let (mut within, mut beside) = (Vec::new(), Vec::new());
    for h in holes {
        let next = h.iter().cycle().skip(1);
        let mids = h.iter().zip(next);
        let mids = mids.map(|(a, b)| Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0));
        let all = h.iter().copied().chain(mids);
        match all.filter(|q| poly::inside(*q, ring)).count() {
            0 if !ring.iter().any(|q| poly::inside(*q, h)) => beside.push(h.clone()),
            n if n == 2 * h.len() => within.push(h.clone()),
            _ => return None,
        }
    }
    Some((within, beside))
}

/// The plans of a ceiling with a border: the field, the band, the lip and the strip of light.
struct Plans {
    field: Profile,
    band: Profile,
    lit: Option<(Profile, Profile)>,
}

fn plans(whole: &Profile, clear: &[Point2], b: &Border) -> Option<Plans> {
    let Profile::Polygon { outer, holes } = whole else {
        return None;
    };
    let of = |outer: Vec<Point2>, holes| {
        let good = outer.len() > 2 && poly::signed(&outer).abs() > 1.0;
        good.then_some(Profile::Polygon { outer, holes })
    };
    let strip = (STRIP.0, STRIP.0 + STRIP.1);
    let Some(side) = b.side else {
        let within = |d: Mm| poly::inset(clear, b.width - TROUGH + d);
        let edge = poly::inset(clear, b.width)?;
        let back = if b.cove { within(0.0)? } else { edge.clone() };
        let (of_field, of_band) = sorted(holes, &back)?;
        let lit = match b.cove {
            true => Some((
                of(back.clone(), vec![edge])?,
                of(within(strip.0)?, vec![within(strip.1)?])?,
            )),
            false => None,
        };
        let of_band = [vec![back.clone()], of_band].concat();
        return Some(Plans {
            field: of(back, of_field)?,
            band: of(outer.clone(), of_band)?,
            lit,
        });
    };
    // along one side everything beyond a line
    let far = |q: Point2| side.far(q);
    let most = clear.iter().map(|q| far(*q)).fold(Mm::MIN, Mm::max);
    let least = clear.iter().map(|q| far(*q)).fold(Mm::MAX, Mm::min);
    let edge = most - b.width;
    if edge < least + 100.0 {
        return None;
    }
    let between = |ring: &[Point2], from: Mm, to: Mm| {
        let part = clip(ring, |q| far(q) - from);
        clip(&part, |q| to - far(q))
    };
    let back = if b.cove { edge + TROUGH } else { edge };
    let field = between(outer, Mm::MIN / 4.0, back);
    let (of_field, of_band) = sorted(holes, &field)?;
    let lit = match b.cove {
        // from wall to wall
        true => Some((
            of(between(clear, edge, back), Vec::new())?,
            of(between(clear, back - strip.1, back - strip.0), Vec::new())?,
        )),
        false => None,
    };
    Some(Plans {
        field: of(field, of_field)?,
        band: of(between(outer, back, Mm::MAX / 4.0), of_band)?,
        lit,
    })
}

/// The outline of a room without the holes of the slab over it.
pub(crate) fn whole(p: &Project, slabs: &Slabs, level: &str, body: &Prism) -> Profile {
    let mut profile = body.profile.clone();
    if let (Profile::Polygon { outer, holes }, Some(l)) = (&mut profile, p.level_above(level)) {
        holes.extend(slabs.holes(&l.name, outer));
    }
    profile
}

/// The width next to that of `b` with which it has a place in the ceiling of a room: the least step
/// wider, or else narrower.
pub fn other_width(p: &Project, items: &[Item], room: usize, b: &Border) -> Option<Mm> {
    let (e, it) = (&p.elements[room], &items[room]);
    let body = it.solids.first()?;
    let profile = whole(p, &Slabs::new(p, items), &e.level, body);
    let clear = crate::furniture::clear(p, items, it);
    let fits = |width: &Mm| {
        plans(
            &profile,
            &clear,
            &Border {
                width: *width,
                ..*b
            },
        )
        .is_some()
    };
    let steps = |by: Mm| (1..).map(move |k| b.width + by * f64::from(k));
    let least = if b.cove { 200.0 } else { 100.0 };
    let mut wider = steps(50.0).take_while(|w| *w <= b.width + 1000.0);
    let mut narrower = steps(-50.0).take_while(|w| *w >= least);
    wider.find(&fits).or_else(|| narrower.find(&fits))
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
            let profile = whole(p, &slabs, &e.level, body);
            let edge = f.border.and_then(|b| {
                // from the faces of the walls
                let clear = crate::furniture::clear(p, items, it);
                let low = body.z0 + slabs.headroom(&e.level, it) - b.drop;
                let x = plans(&profile, &clear, &b).filter(|_| low > body.z0)?;
                let of = |profile, z0, z1| Prism { profile, z0, z1 };
                let mut solids = vec![of(x.field, z0, z1), of(x.band, low, z1)];
                let top = z0 - GAP.min((z0 - low) / 2.0);
                let light = x.lit.map(|(lip, strip)| {
                    solids.push(of(lip, low, top));
                    of(strip, top, top + STRIP.2)
                });
                Some((solids, light))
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
